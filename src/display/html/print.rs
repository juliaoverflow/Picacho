//! Vector PDF export, print previews and native system printing of messages.
//!
//! Print, the print preview and Save as PDF lay messages out with Blitz
//! (the same HTML/CSS engine and system fonts the reader uses) and place
//! them on pages (`Laid`): each message's headers as the print options lay
//! them out, then its body, broken between lines of text where possible,
//! one message after another (or each on a page of its own), with page
//! numbers and a title at the foot of each page when chosen. A whole
//! conversation or a selection is laid out this way into one document:
//! several messages begin with a contents page (what was printed, when it
//! was sent and by whom, and each message with the page it starts on,
//! linked to it), each is numbered in its headers, and the PDF has a
//! bookmark for each and its document information (title, people, date).
//!
//! Messages come from a `PrintSource` one at a time: each is read whole,
//! laid out, and its pages recorded (`anyrender::Scene`, vector commands
//! sharing the email's decoded pictures) before the next is read, and its
//! Blitz document is let go of then. So however many messages are printed,
//! one message's document is held at a time, and what pages hold is kept
//! within `MAX_RECORDED`. Past the most pages (`MAX_PAGES` for one
//! message, `MAX_TOTAL_PAGES` in all), what's left out is said so on the
//! pages themselves, so a printed record is never silently incomplete.
//!
//! The recorded pages are painted into a multi-page PDF through
//! `PdfScene` (krilla), where every script the system has fonts for is
//! embedded (subset, copyable and searchable) and formatting and
//! inline/allowed images are kept; as PDF/A-2b when archival PDF is chosen
//! and the pages allow it; or into pictures for the print preview, which
//! keeps only the pages it shows (`Control::keep`).
use super::{
    document::{EmailDocument, Tone, to_straight_bgra},
    pdf_scene::{PdfScene, Resources},
};
#[cfg(test)]
use crate::manage::model::Mail;
use crate::manage::printing::{
    self, HeaderStyle, PrintItem, PrintOptions, PrintSource, escape_html,
};
#[cfg_attr(
    any(target_os = "android", target_os = "ios", windows),
    allow(unused_imports)
)]
use anyhow::{Context as _, Result};
use anyrender::{ImageRenderer as _, PaintScene as _, recording::RenderCommand};
use anyrender_vello_cpu::VelloCpuImageRenderer;
use chrono::{Datelike as _, Timelike as _};
use krilla::{
    Document, SerializeSettings,
    annotation::{Annotation, LinkAnnotation, Target},
    configure::{Archival, ConfigurationBuilder},
    destination::XyzDestination,
    geom::{PathBuilder, Point, Rect, Transform},
    metadata::{DateTime, Metadata},
    outline::{Outline, OutlineNode},
    page::PageSettings,
    paint::FillRule,
};
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;
use web_time::Instant;

/// 1 CSS pixel at 96 DPI in PDF points (72 pt/in).
const CSS_TO_PT: f32 = 0.75;
/// Safety cap on pages per message, for degenerate/malformed emails.
pub const MAX_PAGES: usize = 500;
/// Safety cap on pages altogether, however many messages are printed.
pub const MAX_TOTAL_PAGES: usize = 5000;
/// The most bytes the recorded pages may hold while laying out (each
/// picture counted once, however often drawn); past it, the messages left
/// are left out, and the pages say so.
/// Less on a phone, whose system ends the app for memory well before.
const MAX_RECORDED: usize = if cfg!(any(target_os = "android", target_os = "ios")) {
    128 * 1024 * 1024
} else {
    512 * 1024 * 1024
};
/// The footer's height and the space above it, in PDF points.
const FOOTER_PT: f32 = 12.;
const FOOTER_GAP: f32 = 8.;
/// Space between a message's headers and its body, and between messages
/// sharing a page, in PDF points.
const HEADER_GAP: f32 = 12.;
const MESSAGE_GAP: f32 = 22.;
/// The least of a body worth starting on a page below its headers, and the
/// least room a slice of a body is placed in, in PDF points.
const MIN_BODY_START: f32 = 40.;
const MIN_SLICE: f32 = 24.;
/// How long all messages together wait for their pictures to load (inline
/// ones, and remote ones where shown): this, and `PICTURE_WAIT_EACH` more
/// for each message, up to `PICTURE_WAIT_MOST`.
const PICTURE_WAIT: Duration = Duration::from_secs(15);
const PICTURE_WAIT_EACH: Duration = Duration::from_secs(1);
const PICTURE_WAIT_MOST: Duration = Duration::from_secs(300);
/// The least a message showing pictures of its own waits for them to
/// decode, whatever is left of the wait for all.
const INLINE_WAIT_LEAST: Duration = Duration::from_millis(200);
/// Footer rows laid out in one document.
const FOOTER_ROWS_PER_DOC: usize = 256;
/// How many times the contents are laid out to settle their own length
/// (the page numbers they list follow it).
const CONTENTS_PASSES: usize = 4;
/// The longest bookmark or link description, in characters.
const LONGEST_LABEL: usize = 200;

/// Standard paper size in PDF points: US Letter for North America, A4 elsewhere.
fn page_size() -> (f32, f32) {
    let letter = sys_locale::get_locale().is_some_and(|loc| {
        let upper = loc.to_ascii_uppercase();
        upper.ends_with("-US")
            || upper.ends_with("_US")
            || upper.ends_with("-CA")
            || upper.ends_with("_CA")
            || upper.ends_with("-MX")
            || upper.ends_with("_MX")
    });
    if letter {
        (612., 792.)
    } else {
        (595.28, 841.89)
    }
}

/// The smallest and largest paper laid out on, in PDF points (2 in, 200 in).
const PAPER_RANGE: std::ops::RangeInclusive<f32> = 144.0..=14_400.0;

/// The page laid out on, in PDF points: the paper chosen, or else the
/// printer's (`printer`, when it says and its size can be laid out on),
/// or else this locale's; turned as the options say.
fn paper_for(options: &PrintOptions, printer: Option<(f32, f32)>) -> (f32, f32) {
    let valid = |p: &(f32, f32)| PAPER_RANGE.contains(&p.0) && PAPER_RANGE.contains(&p.1);
    let chosen = options.paper.size();
    let (w, h) = chosen.unwrap_or_else(|| printer.filter(valid).unwrap_or_else(page_size));
    // Turned for landscape; a paper chosen by name stands upright otherwise
    // (a printer's paper stays as the printer has it).
    let turn = if options.landscape {
        w < h
    } else {
        chosen.is_some() && w > h
    };
    if turn { (h, w) } else { (w, h) }
}

/// The styles every document of Picacho's own on the pages starts with.
const BASE_CSS: &str = "html,body{margin:0;padding:0;background:#fff;color:#111;\
font-family:system-ui,-apple-system,'Segoe UI',sans-serif}";

/// A message's headers rendered as their own clean HTML document, so the
/// email's CSS never leaks into or hides them; `None` when the options
/// show no headers and there's nothing to say about the message. `rule`
/// draws a line above them, apart from the message before on the same
/// page; `sequence` says where the message stands among several.
fn header_html(
    item: &PrintItem,
    options: &PrintOptions,
    rule: bool,
    sequence: Option<&str>,
) -> Option<String> {
    let rows = item.header_rows(&options.fields);
    let subject = escape_html(item.subject(), false);
    let seq = sequence
        .map(|s| format!("<div class=\"seq\">{}</div>", escape_html(s, false)))
        .unwrap_or_default();
    let note = if item.incomplete {
        format!(
            "<div class=\"note\">{}</div>",
            escape_html(t!("print-only-the-preview"), false)
        )
    } else {
        String::new()
    };
    let content = match options.header {
        HeaderStyle::None if note.is_empty() => return None,
        HeaderStyle::None => note,
        HeaderStyle::Full => {
            let mut rows_html = String::new();
            for (label, value) in rows {
                rows_html.push_str(&format!(
                    "<div class=\"row\"><span class=\"k\">{}:</span> <span class=\"v\">{}</span></div>",
                    escape_html(label, false),
                    escape_html(&value, false)
                ));
            }
            format!("{seq}<h1>{subject}</h1>{rows_html}{note}")
        }
        HeaderStyle::Compact => {
            let line: Vec<String> = rows.iter().map(|(_, v)| escape_html(v, false)).collect();
            format!(
                "{seq}<h1 class=\"small\">{subject}</h1><div class=\"row\">{}</div>{note}",
                line.join(" · ")
            )
        }
    };
    Some(format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><style>{BASE_CSS}\
.hdr{{padding:0 0 10px 0;border-bottom:1px solid #d0d4da}}\
.rule{{border-top:1px solid #9aa0a6;padding-top:12px}}\
h1{{margin:0 0 8px 0;font-size:18px;line-height:1.3;font-weight:600;color:#111}}\
h1.small{{font-size:15px;margin:0 0 4px 0}}\
.row{{font-size:12px;line-height:1.5;color:#222;overflow-wrap:anywhere}}\
.k{{font-weight:600;color:#555}}\
.seq{{font-size:11px;line-height:1.4;color:#5f6368;margin:0 0 4px 0}}\
.note{{font-size:12px;line-height:1.5;color:#a50e0e;margin:4px 0 0 0}}\
</style></head><body><div class=\"hdr{}\">{content}</div></body></html>",
        if rule { " rule" } else { "" }
    ))
}

/// Plain-text email wrapped in HTML so Blitz lays it out with system font
/// fallback across every script.
fn plain_body_html(text: &str) -> String {
    format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><style>{BASE_CSS}\
html,body{{font-size:13px;line-height:1.55}}\
.plain{{white-space:pre-wrap;overflow-wrap:break-word}}\
</style></head><body><div class=\"plain\">{}</div></body></html>",
        escape_html(text, false)
    )
}

/// A notice on the pages themselves: what of the messages was left out.
fn notice_html(text: &str) -> String {
    format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><style>{BASE_CSS}\
.n{{margin:6px 0;padding:8px 10px;border:1px solid #e8a5a0;background:#fdf1f0;\
color:#8a1c12;font-size:12px;line-height:1.5;overflow-wrap:anywhere}}\
</style></head><body><div class=\"n\">{}</div></body></html>",
        escape_html(text, false)
    )
}

/// A message as the contents list it: its date, sender and subject, and
/// which page (of the messages' own, from 0) it starts on.
struct ContentsRow {
    date: String,
    from: String,
    subject: String,
    page: usize,
}

/// The contents page: what is printed (`title`, `summary`, `people`, when
/// it was printed) and a row for each message, with the page it starts on
/// counted after `offset` pages of contents. Row `i` has the id `m{i+1}`.
fn contents_html(
    title: &str,
    summary: &str,
    people: Option<&str>,
    printed: &str,
    rows: &[ContentsRow],
    offset: usize,
) -> String {
    let mut body = String::with_capacity(rows.len() * 160 + 1024);
    body.push_str(&format!(
        "<h1>{}</h1><div class=\"meta\">{}</div>",
        escape_html(title, false),
        escape_html(summary, false)
    ));
    if let Some(people) = people {
        body.push_str(&format!(
            "<div class=\"meta\">{}</div>",
            escape_html(people, false)
        ));
    }
    body.push_str(&format!(
        "<div class=\"meta\">{}</div>",
        escape_html(printed, false)
    ));
    body.push_str(&format!(
        "<div class=\"r head\"><span class=\"n\">#</span><span class=\"d\">{}</span>\
<span class=\"f\">{}</span><span class=\"s\">{}</span><span class=\"p\">{}</span></div>",
        escape_html(t!("html-print-date"), false),
        escape_html(t!("html-print-from"), false),
        escape_html(t!("print-subject"), false),
        escape_html(t!("print-page"), false),
    ));
    for (i, row) in rows.iter().enumerate() {
        body.push_str(&format!(
            "<div class=\"r\" id=\"m{}\"><span class=\"n\">{}</span><span class=\"d\">{}</span>\
<span class=\"f\">{}</span><span class=\"s\">{}</span><span class=\"p\">{}</span></div>",
            i + 1,
            i + 1,
            escape_html(&row.date, false),
            escape_html(&row.from, false),
            escape_html(&row.subject, false),
            offset + row.page + 1
        ));
    }
    format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><style>{BASE_CSS}\
h1{{margin:0 0 8px 0;font-size:20px;line-height:1.3;font-weight:600;overflow-wrap:anywhere}}\
.meta{{font-size:12px;line-height:1.5;color:#333;margin:0 0 2px 0;overflow-wrap:anywhere}}\
.r{{display:flex;gap:8px;padding:3px 0;border-bottom:1px solid #e3e6ea;font-size:11px;line-height:1.4}}\
.head{{margin-top:14px;font-weight:600;color:#555;border-bottom:1px solid #9aa0a6}}\
.n{{flex:0 0 30px;text-align:right;color:#5f6368}}\
.d{{flex:0 0 130px;overflow-wrap:anywhere}}\
.f{{flex:0 0 160px;min-width:0;overflow-wrap:anywhere}}\
.s{{flex:1 1 auto;min-width:0;overflow-wrap:anywhere}}\
.p{{flex:0 0 40px;text-align:right}}\
</style></head><body>{body}</body></html>"
    )
}

/// Height of a footer row, in CSS pixels.
const FOOTER_ROW: f32 = FOOTER_PT / CSS_TO_PT;

/// Every page's footer as one document, a row each (`FOOTER_ROW` tall):
/// (left, right) text.
fn footer_html(rows: &[(String, String)]) -> String {
    let mut body = String::with_capacity(rows.len() * 96);
    for (left, right) in rows {
        body.push_str(&format!(
            "<div class=\"r\"><span class=\"l\">{}</span><span class=\"p\">{}</span></div>",
            escape_html(left, false),
            escape_html(right, false)
        ));
    }
    format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><style>\
html,body{{margin:0;padding:0;background:#fff;color:#5f6368;\
font-family:system-ui,-apple-system,'Segoe UI',sans-serif;font-size:10px}}\
.r{{height:{FOOTER_ROW}px;line-height:{FOOTER_ROW}px;overflow:hidden;display:flex;gap:12px;white-space:nowrap}}\
.l{{flex:1 1 auto;min-width:0;overflow:hidden;text-overflow:ellipsis}}\
.p{{flex:0 0 auto}}\
</style></head><body>{body}</body></html>"
    )
}

/// `text` as one clean line of at most `most` characters: without control
/// or invisible formatting characters (which could make it read as
/// something else), runs of space as one.
fn clean_line(text: &str, most: usize) -> String {
    let mut line = String::with_capacity(text.len().min(most * 4));
    let mut space = false;
    let mut count = 0usize;
    for c in text.chars() {
        let blank = c.is_whitespace()
            || c.is_control()
            || matches!(c, '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{206F}' | '\u{FEFF}');
        if blank {
            space = !line.is_empty();
            continue;
        }
        if count >= most {
            break;
        }
        if space {
            line.push(' ');
            space = false;
            count += 1;
            if count >= most {
                break;
            }
        }
        line.push(c);
        count += 1;
    }
    line
}

/// A sender as the reader names them ("Ana <ana@example.org>"): the name
/// alone where there is one.
fn sender_name(from: &str) -> &str {
    let from = from.trim();
    match from.find('<') {
        Some(at) if at > 0 => from[..at].trim().trim_matches('"').trim(),
        _ => from,
    }
}

/// A message's bookmark: its number, subject, sender and date.
fn bookmark(item: &PrintItem, index: usize) -> String {
    let mut label = format!("{}. {}", index + 1, item.subject());
    let from = sender_name(&item.from);
    if !from.is_empty() {
        label.push_str(" — ");
        label.push_str(from);
    }
    if !item.date.trim().is_empty() {
        label.push_str(", ");
        label.push_str(item.date.trim());
    }
    clean_line(&label, LONGEST_LABEL)
}

/// Rectangular clip path for a PDF surface region.
fn clip_rect(x: f32, y: f32, w: f32, h: f32) -> Option<krilla::geom::Path> {
    let mut b = PathBuilder::new();
    b.move_to(x, y);
    b.line_to(x + w, y);
    b.line_to(x + w, y + h);
    b.line_to(x, y + h);
    b.close();
    b.finish()
}

/// Finds a clean vertical break point at or slightly above `max_slice_h` (in
/// document CSS pixels, relative to the slice's top) so lines of text are not
/// sliced horizontally across two pages.
fn choose_break(scene: &anyrender::Scene, max_slice_h: f32) -> f32 {
    let min_slice = (max_slice_h * 0.65).max(1.);
    let mut cut = max_slice_h;
    for cmd in &scene.commands {
        let RenderCommand::GlyphRun(run) = cmd else {
            continue;
        };
        if run.glyphs.is_empty() || run.font_size <= 0. {
            continue;
        }
        let mut min_y = f64::INFINITY;
        let mut max_y = f64::NEG_INFINITY;
        for g in &run.glyphs {
            let p = run.transform * kurbo::Point::new(g.x as f64, g.y as f64);
            min_y = min_y.min(p.y);
            max_y = max_y.max(p.y);
        }
        // Approximate ascent/descent around the baseline.
        let top = (min_y as f32) - run.font_size * 0.9;
        let bottom = (max_y as f32) + run.font_size * 0.3;
        if top < cut && bottom > cut && top >= min_slice {
            cut = (top - 2.).max(min_slice);
        }
    }
    cut.max(1.)
}

/// A slice of a laid-out document, recorded, placed on a page.
#[derive(Clone)]
struct Slice {
    /// What it shows, in the document's CSS pixels from the slice's top.
    scene: anyrender::Scene,
    /// Where its top left goes on the page, in PDF points.
    x: f32,
    top: f32,
    /// PDF points per CSS pixel.
    scale: f32,
    /// What of it shows, in PDF points from (`x`, `top`).
    clip_w: f32,
    clip_h: f32,
}

/// Where a slice of a document went: its page (among those it was placed
/// on), its top and height in the document (CSS pixels), and its top on
/// the page (PDF points) and scale.
#[derive(Clone, Copy, Debug)]
struct Put {
    page: usize,
    y: f32,
    h: f32,
    top: f32,
    scale: f32,
}

/// How much the recorded pages hold, roughly, in bytes; each picture and font
/// counted once (by its data's identity), however often it's drawn.
#[derive(Default)]
struct Budget {
    bytes: usize,
    pictures: HashSet<u64>,
}
impl Budget {
    fn add(&mut self, scene: &anyrender::Scene) {
        self.bytes = self
            .bytes
            .saturating_add(scene_bytes(scene, &mut self.pictures));
    }
    fn over(&self) -> bool {
        self.bytes > MAX_RECORDED
    }
}

/// What a paint holds beyond its command: a picture's pixels, the first
/// time it's seen; a pattern's scene.
fn paint_bytes(paint: &anyrender::Paint, pictures: &mut HashSet<u64>) -> usize {
    match paint {
        anyrender::Paint::Image(brush) => {
            let data = &brush.image.data;
            if pictures.insert(data.id()) {
                data.len()
            } else {
                0
            }
        }
        anyrender::Paint::Pattern(pattern) if pictures.insert(pattern.id()) => {
            scene_bytes(pattern.scene(), pictures)
        }
        _ => 0,
    }
}

/// Roughly how many bytes `scene` holds (see `Budget`).
fn scene_bytes(scene: &anyrender::Scene, pictures: &mut HashSet<u64>) -> usize {
    use std::mem::{size_of, size_of_val};
    let mut bytes = size_of::<anyrender::Scene>();
    for cmd in &scene.commands {
        bytes += size_of::<RenderCommand>();
        bytes += match cmd {
            RenderCommand::GlyphRun(run) => {
                // The font it's set in, kept alive by the recording (a
                // message's web fonts too, once its document is gone):
                // once, like a picture.
                let font = &run.font_data.data;
                let font = if pictures.insert(font.id()) {
                    font.len()
                } else {
                    0
                };
                run.glyphs.len() * size_of::<anyrender::Glyph>()
                    + run.normalized_coords.len() * 2
                    + font
                    + paint_bytes(&run.brush, pictures)
            }
            RenderCommand::Fill(fill) => {
                size_of_val(fill.shape.elements()) + paint_bytes(&fill.brush, pictures)
            }
            RenderCommand::Stroke(stroke) => {
                size_of_val(stroke.shape.elements())
                    + stroke.style.dash_pattern.len() * 8
                    + paint_bytes(&stroke.brush, pictures)
            }
            RenderCommand::PushLayer(layer) => size_of_val(layer.clip.elements()) + 256,
            RenderCommand::PushClipLayer(clip) => size_of_val(clip.clip.elements()),
            RenderCommand::PushMaskLayer(mask) => size_of_val(mask.clip.elements()),
            RenderCommand::PopLayer | RenderCommand::BoxShadow(_) => 0,
        };
    }
    bytes
}

/// A document laid out for printing.
struct Doc {
    doc: EmailDocument,
    /// The width it was laid out at, in CSS pixels.
    width: u32,
}

/// The printed area of a page, in PDF points.
#[derive(Clone, Copy)]
struct Area {
    margin: f32,
    print_w: f32,
    /// The height content goes in, above the footer.
    content_h: f32,
}

/// Pages being filled from the top down: those kept recorded, the rest
/// only counted (the print preview keeps the pages it shows).
struct Pages {
    area: Area,
    /// The most pages begun.
    most: usize,
    /// The recorded slices of the first `keep` pages.
    kept: Vec<Vec<Slice>>,
    keep: usize,
    /// Pages begun, the current one included.
    count: usize,
    /// Something is on the current page.
    used: bool,
    /// From the top of the current page's printed area, in PDF points.
    cursor: f32,
}
impl Pages {
    fn new(area: Area, keep: usize, most: usize) -> Self {
        Self {
            area,
            most: most.max(1),
            kept: if keep > 0 {
                vec![Vec::new()]
            } else {
                Vec::new()
            },
            keep,
            count: 1,
            used: false,
            cursor: 0.,
        }
    }
    fn current(&self) -> usize {
        self.count - 1
    }
    /// Goes on to a new page, unless the current one is still empty.
    fn new_page(&mut self) {
        if self.used {
            self.count += 1;
            if self.count <= self.keep {
                self.kept.push(Vec::new());
            }
        }
        self.used = false;
        self.cursor = 0.;
    }
    /// Places `h` CSS pixels of `doc` from its `y` at the cursor, `scale`
    /// PDF points per pixel, showing `clip_h` points of it; recorded when
    /// the page is kept. The cursor stays where it was.
    fn put(
        &mut self,
        doc: &mut Doc,
        y: f32,
        h: f32,
        scale: f32,
        clip_h: f32,
        budget: &mut Budget,
    ) -> Put {
        let page = self.current();
        let top = self.area.margin + self.cursor;
        if let Some(slices) = self.kept.get_mut(page) {
            let mut scene = anyrender::Scene::new();
            doc.doc
                .paint_into(&mut scene, doc.width, h.ceil().max(1.) as u32, y);
            budget.add(&scene);
            slices.push(Slice {
                scene,
                x: self.area.margin,
                top,
                scale,
                clip_w: self.area.print_w,
                clip_h,
            });
        }
        self.used = true;
        Put {
            page,
            y,
            h,
            top,
            scale,
        }
    }
    /// Places all `doc_h` CSS pixels of `doc` from the cursor, broken
    /// between lines of text across pages, on at most `most` pages past
    /// the one it starts on. Says where its slices went, and whether it
    /// was cut short (by `most`, by the most pages in all, or by what the
    /// pages may hold).
    fn flow(
        &mut self,
        doc: &mut Doc,
        doc_h: f32,
        scale: f32,
        most: usize,
        budget: &mut Budget,
    ) -> (Vec<Put>, bool) {
        let mut puts = Vec::new();
        let mut y = 0.0_f32;
        let mut own = 0usize;
        while doc_h - y > 0.5 {
            let avail = self.area.content_h - self.cursor;
            if avail < MIN_SLICE {
                self.new_page();
                continue;
            }
            let remaining = doc_h - y;
            let max_slice = avail / scale;
            let slice = if remaining > max_slice + 1. {
                let mut probe = anyrender::Scene::new();
                doc.doc
                    .paint_into(&mut probe, doc.width, max_slice.ceil().max(1.) as u32, y);
                choose_break(&probe, max_slice)
            } else {
                remaining
            };
            puts.push(self.put(doc, y, slice, scale, (slice * scale).min(avail), budget));
            y += slice;
            self.cursor += slice * scale;
            if doc_h - y > 0.5 {
                own += 1;
                if own >= most || self.count >= self.most || budget.over() {
                    return (puts, true);
                }
                self.new_page();
            }
        }
        (puts, false)
    }
    /// Lets go of a last page nothing was put on.
    fn finish(&mut self) {
        if !self.used && self.count > 1 {
            self.count -= 1;
            self.kept.truncate(self.count);
        }
    }
}

/// A link from a place on one page to a place on another, in PDF points.
#[derive(Clone, Debug)]
struct Link {
    page: usize,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    target_page: usize,
    target_top: f32,
    /// What it leads to, for screen readers.
    alt: String,
}

/// Where a message starts: its page (among the messages' own), its top
/// on it (PDF points), its index among those printed, and its bookmark.
struct Mark {
    index: usize,
    page: usize,
    top: f32,
    label: String,
}

/// The most pages laid out: for one message, and in all.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub per_message: usize,
    pub total: usize,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            per_message: MAX_PAGES,
            total: MAX_TOTAL_PAGES,
        }
    }
}

/// How a layout is run: stopped as soon as `cancel` is set; `progress`
/// set to how many messages were laid out; only the first `keep` pages
/// recorded (all when `None`), the rest only counted; within `limits`.
#[derive(Clone, Copy, Default)]
pub struct Control<'a> {
    pub cancel: Option<&'a AtomicBool>,
    pub progress: Option<&'a AtomicUsize>,
    pub keep: Option<usize>,
    pub limits: Limits,
}

/// Messages laid out on pages, ready to be written as a PDF or drawn as
/// pictures for the print preview.
pub struct Laid {
    page: (f32, f32),
    /// The pages recorded (all of them, unless `Control::keep` said fewer).
    pages: Vec<Vec<Slice>>,
    /// How many pages there are.
    total: usize,
    title: String,
    /// What is printed, in a line: how many messages, and when sent.
    summary: String,
    /// Who the messages are from.
    authors: Vec<String>,
    /// Bookmarks: (text, page, top on it).
    outline: Vec<(String, usize, f32)>,
    links: Vec<Link>,
    /// Some messages were left out or cut short: too many pages.
    truncated: bool,
}

/// The error a layout stopped by its `cancel` flag returns.
#[derive(Debug)]
pub struct Cancelled;
impl std::fmt::Display for Cancelled {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("cancelled")
    }
}
impl std::error::Error for Cancelled {}

impl Laid {
    /// Lays `items` out as `options` say, on the paper chosen there, else
    /// `printer`'s (the printer's paper, in PDF points), else this
    /// locale's. Stops with `Cancelled` as soon as `cancel` is set.
    #[cfg(test)]
    pub fn new(
        items: &[PrintItem],
        options: &PrintOptions,
        printer: Option<(f32, f32)>,
        cancel: Option<&AtomicBool>,
    ) -> Result<Self> {
        Self::layout(
            &items,
            options,
            printer,
            Control {
                cancel,
                ..Control::default()
            },
        )
    }

    /// Lays the messages of `source` out as `options` say (see `new`),
    /// reading each whole only while it is laid out, as `control` says.
    pub fn layout(
        source: &dyn PrintSource,
        options: &PrintOptions,
        printer: Option<(f32, f32)>,
        control: Control,
    ) -> Result<Self> {
        anyhow::ensure!(!source.is_empty(), t!("print-nothing-to-print"));
        let count = source.len();
        let cancelled = || control.cancel.is_some_and(|c| c.load(Ordering::Relaxed));
        let options = options.normalized();
        let (page_w, page_h) = paper_for(&options, printer);
        // At least an inch of either side is printed on.
        let margin = options
            .margins
            .points()
            .min((page_w.min(page_h) - 72.) / 2.)
            .max(0.);
        let print_w = page_w - 2. * margin;
        let print_h = page_h - 2. * margin;
        let footer_space = if options.has_footer() {
            FOOTER_PT + FOOTER_GAP
        } else {
            0.
        };
        let content_h = (print_h - footer_space).max(MIN_SLICE * 2.);
        let zoom = options.scale as f32 / 100.;
        let unit = CSS_TO_PT * zoom;
        let css_width = (print_w / unit).round().max(160.) as u32;
        let screen = (content_h / unit).round().max(1.) as u32;
        let area = Area {
            margin,
            print_w,
            content_h,
        };
        let keep = control.keep.unwrap_or(usize::MAX);
        let wait_all = PICTURE_WAIT_EACH
            .checked_mul(u32::try_from(count).unwrap_or(u32::MAX))
            .and_then(|each| PICTURE_WAIT.checked_add(each))
            .unwrap_or(PICTURE_WAIT_MOST)
            .min(PICTURE_WAIT_MOST);
        let deadline = Instant::now() + wait_all;
        // A document of Picacho's own, laid out at the content's width.
        let own_doc = |html: &str| -> (Doc, f32, f32) {
            let mut doc = EmailDocument::with_parts(html, Default::default(), true, Tone::Light);
            doc.set_screen(screen, 1.);
            let h = doc.layout(css_width).max(1.);
            let width = doc.laid_width();
            let scale = (print_w / width as f32).min(unit);
            (Doc { doc, width }, h, scale)
        };

        let limits = control.limits;
        let mut budget = Budget::default();
        let mut body = Pages::new(area, keep, limits.total);
        let mut marks: Vec<Mark> = Vec::new();
        let mut truncated = false;
        let mut left_out = 0usize;
        // Puts a notice on the pages, below what's there.
        let notice = |pages: &mut Pages, budget: &mut Budget, text: &str| {
            let (mut doc, h, scale) = own_doc(&notice_html(text));
            if pages.cursor > 0. && pages.cursor + (h * scale).min(MIN_BODY_START) > content_h {
                pages.new_page();
            }
            pages.flow(&mut doc, h, scale, 2, budget);
        };
        if let Some(note) = source.note() {
            notice(&mut body, &mut budget, note);
        }
        for i in 0..count {
            if cancelled() {
                return Err(Cancelled.into());
            }
            if let Some(progress) = control.progress {
                progress.store(i, Ordering::Relaxed);
            }
            if body.count >= limits.total || budget.over() {
                truncated = true;
                left_out = count - i;
                break;
            }
            let Some(item) = source.whole(i) else {
                continue;
            };
            if !marks.is_empty() || body.used {
                if options.new_page_each && !marks.is_empty() {
                    body.new_page();
                } else {
                    body.cursor += MESSAGE_GAP;
                }
            }

            // The body, laid out first: whether its start fits below the
            // headers decides where they go.
            let m = &item.mail;
            let (body_html, inline) = match (m.html.as_ref(), m.body.as_ref()) {
                (Some(html), _) if !html.trim().is_empty() => (html.clone(), m.inline.clone()),
                (_, Some(text)) => (plain_body_html(text), Default::default()),
                _ => (plain_body_html(&m.snippet), Default::default()),
            };
            let pictures_of_its_own = crate::manage::model::InlineParts::wanted_by(&body_html);
            // Remote pictures by the message's account's network.
            let route = crate::sync::proxy::scope(&m.account);
            let mut doc = EmailDocument::with_policy(
                &body_html,
                inline,
                !item.remote,
                Tone::Light,
                item.trackers.clone(),
            );
            drop(route);
            drop(body_html);
            doc.set_screen(screen, 1.);
            doc.layout(css_width);
            // Let inline images (cid:/data:) decode, and remote images
            // arrive when allowed, within what's left of the wait.
            let wait = if item.remote {
                Duration::from_secs(5)
            } else {
                Duration::from_millis(500)
            }
            .min(deadline.saturating_duration_since(Instant::now()))
            .max(if pictures_of_its_own {
                INLINE_WAIT_LEAST
            } else {
                Duration::ZERO
            });
            doc.wait_settled(css_width, wait);
            let body_h = doc.layout(css_width).max(1.);
            let body_w = doc.laid_width();
            let body_scale = (print_w / body_w as f32).min(unit);
            let mut body_doc = Doc { doc, width: body_w };
            if cancelled() {
                return Err(Cancelled.into());
            }

            let rule = !marks.is_empty() && !options.new_page_each;
            let sequence = printing::sequence(i, count);
            let start = (body_h * body_scale).min(MIN_BODY_START);
            let label = bookmark(&item, i);
            if let Some(html) = header_html(&item, &options, rule, sequence.as_deref()) {
                let (mut header, header_h, scale) = own_doc(&html);
                let pt_h = (header_h * scale).min(content_h * 0.45);
                if body.cursor > 0. && body.cursor + pt_h + start > content_h {
                    body.new_page();
                }
                marks.push(Mark {
                    index: i,
                    page: body.current(),
                    top: margin + body.cursor,
                    label,
                });
                body.put(&mut header, 0., pt_h / scale, scale, pt_h, &mut budget);
                body.cursor += pt_h + HEADER_GAP;
            } else {
                if body.cursor > 0. && body.cursor + start > content_h {
                    body.new_page();
                }
                marks.push(Mark {
                    index: i,
                    page: body.current(),
                    top: margin + body.cursor,
                    label,
                });
            }
            let (_, cut) = body.flow(
                &mut body_doc,
                body_h,
                body_scale,
                limits.per_message.max(1),
                &mut budget,
            );
            // Its document is let go of before the next is read.
            drop(body_doc);
            drop(item);
            if cut {
                truncated = true;
                notice(&mut body, &mut budget, t!("print-message-cut-short"));
                if body.count >= limits.total || budget.over() {
                    left_out = count - i - 1;
                    break;
                }
            }
        }
        if let Some(progress) = control.progress {
            progress.store(count, Ordering::Relaxed);
        }
        if left_out > 0 {
            let text = t!(
                "print-messages-left-out",
                count = left_out,
                pages = limits.total
            );
            if !marks.is_empty() {
                body.cursor += MESSAGE_GAP;
            }
            notice(&mut body, &mut budget, &text);
        }
        body.finish();

        let title = printing::title_of(source);
        let summary = printing::summary_line(source);
        let printed = chrono::Local::now();
        let printed_text = crate::i18n::dates::format(&printed, t!("dates-full"));

        // The contents, before the messages: laid out again until the
        // page numbers they list allow for their own length.
        let mut links = Vec::new();
        let contents = if options.contents && marks.len() > 1 {
            if cancelled() {
                return Err(Cancelled.into());
            }
            let rows: Vec<ContentsRow> = marks
                .iter()
                .map(|mark| {
                    let item = source.listed(mark.index);
                    ContentsRow {
                        date: item.map(|i| clean_line(&i.date, 80)).unwrap_or_default(),
                        from: item.map(|i| clean_line(&i.from, 160)).unwrap_or_default(),
                        subject: item
                            .map(|i| clean_line(i.subject(), 400))
                            .unwrap_or_default(),
                        page: mark.page,
                    }
                })
                .collect();
            let (people, more) = printing::senders(source, printing::CONTENTS_PEOPLE);
            let people = (!people.is_empty()).then(|| printing::people_line(&people, more));
            let printed_line = t!("print-printed-on", date = printed_text.clone());
            let mut offset = 1usize;
            let mut laid = None;
            for pass in 0..CONTENTS_PASSES {
                let html = contents_html(
                    &title,
                    &summary,
                    people.as_deref(),
                    &printed_line,
                    &rows,
                    offset,
                );
                let (mut doc, h, scale) = own_doc(&html);
                let before = budget.bytes;
                let mut pages = Pages::new(area, keep, MAX_TOTAL_PAGES);
                let (puts, _) = pages.flow(&mut doc, h, scale, MAX_PAGES, &mut budget);
                pages.finish();
                if pages.count == offset || pass + 1 == CONTENTS_PASSES {
                    laid = Some((pages, puts, doc));
                    break;
                }
                budget.bytes = before;
                offset = pages.count;
            }
            laid.map(|(pages, puts, doc)| {
                // Each row links to where its message starts.
                for (r, mark) in marks.iter().enumerate() {
                    let Some((row_top, row_bottom)) = doc.doc.fragment_box(&format!("m{}", r + 1))
                    else {
                        continue;
                    };
                    for put in &puts {
                        let from = row_top.max(put.y);
                        let to = row_bottom.min(put.y + put.h);
                        if to - from < 0.5 {
                            continue;
                        }
                        links.push(Link {
                            page: put.page,
                            x: margin,
                            y: put.top + (from - put.y) * put.scale,
                            w: print_w,
                            h: (to - from) * put.scale,
                            target_page: pages.count + mark.page,
                            target_top: mark.top,
                            alt: mark.label.clone(),
                        });
                    }
                }
                pages
            })
        } else {
            None
        };
        let before = contents.as_ref().map_or(0, |c| c.count);
        let total = before + body.count;
        let mut pages = contents.map(|c| c.kept).unwrap_or_default();
        let room = keep.saturating_sub(pages.len());
        body.kept.truncate(room);
        pages.append(&mut body.kept);

        let mut outline = Vec::new();
        if count > 1 {
            if before > 0 {
                outline.push((t!("print-contents").to_owned(), 0, margin));
            }
            for mark in &marks {
                outline.push((mark.label.clone(), before + mark.page, mark.top));
            }
        }

        if options.has_footer() && !pages.is_empty() {
            let left = if options.footer_title {
                format!("{title} · {printed_text}")
            } else {
                String::new()
            };
            let footer_width = (print_w / CSS_TO_PT).round().max(160.) as u32;
            let shown = pages.len();
            for first in (0..shown).step_by(FOOTER_ROWS_PER_DOC) {
                if cancelled() {
                    return Err(Cancelled.into());
                }
                let last = (first + FOOTER_ROWS_PER_DOC).min(shown);
                let rows: Vec<(String, String)> = (first..last)
                    .map(|page| {
                        let right = if options.page_numbers {
                            t!("print-page-of", page = page + 1, count = total)
                        } else {
                            String::new()
                        };
                        (left.clone(), right)
                    })
                    .collect();
                let mut footer = EmailDocument::with_parts(
                    &footer_html(&rows),
                    Default::default(),
                    true,
                    Tone::Light,
                );
                footer.set_screen(FOOTER_ROW.ceil() as u32, 1.);
                footer.layout(footer_width);
                let width = footer.laid_width();
                let scale = (print_w / width as f32).min(CSS_TO_PT);
                for (row, page) in (first..last).enumerate() {
                    let mut scene = anyrender::Scene::new();
                    footer.paint_into(
                        &mut scene,
                        width,
                        FOOTER_ROW.ceil() as u32,
                        row as f32 * FOOTER_ROW,
                    );
                    budget.add(&scene);
                    pages[page].push(Slice {
                        scene,
                        x: margin,
                        top: page_h - margin - FOOTER_PT,
                        scale,
                        clip_w: print_w,
                        clip_h: FOOTER_PT,
                    });
                }
            }
        }
        Ok(Self {
            page: (page_w, page_h),
            pages,
            total,
            title,
            summary,
            authors: printing::senders(source, 50)
                .0
                .iter()
                .map(|a| clean_line(a, LONGEST_LABEL))
                .collect(),
            outline,
            links,
            truncated,
        })
    }

    /// How many pages there are.
    pub fn page_count(&self) -> usize {
        self.total
    }

    /// The page's size, in PDF points.
    pub fn page_size(&self) -> (f32, f32) {
        self.page
    }

    /// Whether messages were left out or cut short, past the most pages
    /// printed at once.
    pub fn truncated(&self) -> bool {
        self.truncated
    }

    /// The pages as a vector PDF.
    #[cfg(test)]
    pub fn pdf(&self) -> Result<Vec<u8>> {
        self.write(false).map(|w| w.0)
    }

    /// The pages as a vector PDF: PDF/A-2b when `archival` and the pages
    /// allow it, otherwise an ordinary PDF. Archival pages draw what PDF/A
    /// can't embed another way (see `pdf_scene::Resources::archival`), so
    /// only what krilla still refuses (an unreadable font, past PDF's
    /// sizes) makes it ordinary. Says which it is, and how many glyphs
    /// were drawn as outlines for it.
    pub fn pdf_for(&self, archival: bool) -> Result<Written> {
        if archival {
            match self.write(true) {
                Ok((bytes, outlined)) => {
                    return Ok(Written {
                        bytes,
                        archival: true,
                        outlined,
                    });
                }
                // Why isn't logged: krilla's reasons quote the text.
                Err(_) => eprintln!("[print] the pages can't be PDF/A: an ordinary PDF is written"),
            }
        }
        Ok(Written {
            bytes: self.write(false)?.0,
            archival: false,
            outlined: 0,
        })
    }

    /// The document's information: its title, what it holds, who wrote
    /// it, when it was made, and in what language.
    fn metadata(&self) -> Metadata {
        let now = chrono::Local::now();
        let offset = now.offset().local_minus_utc();
        let date = DateTime::new(u16::try_from(now.year()).unwrap_or(1970))
            .month(now.month() as u8)
            .day(now.day() as u8)
            .hour(now.hour() as u8)
            .minute(now.minute() as u8)
            .second(now.second().min(59) as u8)
            .utc_offset_hour((offset / 3600) as i8)
            .utc_offset_minute(((offset.abs() % 3600) / 60) as u8);
        let mut metadata = Metadata::new()
            .title(clean_line(&self.title, 1000))
            .description(clean_line(&self.summary, 1000))
            .creator(format!("Picacho {}", env!("CARGO_PKG_VERSION")))
            .creation_date(date)
            .language(crate::i18n::language().to_owned());
        if !self.authors.is_empty() {
            metadata = metadata.authors(self.authors.clone());
        }
        metadata
    }

    /// The PDF, and how many glyphs were drawn as outlines.
    fn write(&self, archival: bool) -> Result<(Vec<u8>, usize)> {
        // A layout that kept only some pages (the preview's) can't be one.
        anyhow::ensure!(
            self.pages.len() == self.total,
            t!("html-print-couldnt-build-pdf", e = "partial layout")
        );
        let settings = if archival {
            SerializeSettings {
                configuration: ConfigurationBuilder::new()
                    .with_archival_validator(Archival::A2_B)
                    .finish()
                    .map_err(|e| anyhow::anyhow!("{e:?}"))?,
                ..SerializeSettings::default()
            }
        } else {
            SerializeSettings::default()
        };
        let mut pdf = Document::new_with(settings);
        pdf.set_metadata(self.metadata());
        let page_settings = PageSettings::from_wh(self.page.0, self.page.1)
            .ok_or_else(|| anyhow::anyhow!(t!("html-print-invalid-pdf-page-size")))?;
        let mut resources = if archival {
            Resources::archival()
        } else {
            Resources::default()
        };
        for (index, slices) in self.pages.iter().enumerate() {
            let mut page = pdf.start_page_with(page_settings.clone());
            let mut surface = page.surface();
            for s in slices {
                let Some(clip) = clip_rect(s.x, s.top, s.clip_w, s.clip_h) else {
                    continue;
                };
                surface.push_clip_path(&clip, &FillRule::NonZero);
                surface.push_transform(&Transform::from_translate(s.x, s.top));
                surface.push_transform(&Transform::from_scale(s.scale, s.scale));
                let mut scene = PdfScene::new(&mut surface, &mut resources);
                s.scene.replay(&mut scene, kurbo::Affine::IDENTITY);
                scene.finish();
                surface.pop();
                surface.pop();
                surface.pop();
            }
            surface.finish();
            for link in self.links.iter().filter(|l| l.page == index) {
                if link.target_page >= self.total {
                    continue;
                }
                let Some(rect) = Rect::from_xywh(link.x, link.y, link.w, link.h) else {
                    continue;
                };
                let target =
                    XyzDestination::new(link.target_page, Point::from_xy(0., link.target_top));
                page.add_annotation(Annotation::new_link(
                    LinkAnnotation::new(rect, Target::Destination(target.into())),
                    Some(link.alt.clone()),
                ));
            }
            page.finish();
        }
        if !self.outline.is_empty() {
            let mut outline = Outline::new();
            for (text, page, top) in &self.outline {
                if *page >= self.total {
                    continue;
                }
                outline.push_child(OutlineNode::new(
                    text.clone(),
                    XyzDestination::new(*page, Point::from_xy(0., *top)),
                ));
            }
            pdf.set_outline(outline);
        }
        // The images and fonts converted for the pages go before the PDF
        // is written out.
        let outlined = resources.outlined();
        drop(resources);
        let bytes = pdf.finish().map_err(|e| {
            anyhow::anyhow!(t!("html-print-couldnt-build-pdf", e = format!("{:?}", e)))
        })?;
        Ok((bytes, outlined))
    }

    /// Page `index` drawn as a picture `px_per_pt` pixels per PDF point:
    /// (width, height, straight BGRA pixels). `None` past the last page
    /// kept.
    pub fn picture(&self, index: usize, px_per_pt: f32) -> Option<(u32, u32, Vec<u8>)> {
        let slices = self.pages.get(index)?;
        let px_per_pt = px_per_pt.clamp(0.05, 8.);
        let width = (self.page.0 * px_per_pt).ceil().max(1.) as u32;
        let height = (self.page.1 * px_per_pt).ceil().max(1.) as u32;
        let mut scene = anyrender::Scene::new();
        scene.fill(
            peniko::Fill::NonZero,
            kurbo::Affine::IDENTITY,
            peniko::Color::WHITE,
            None,
            &kurbo::Rect::new(0., 0., self.page.0 as f64, self.page.1 as f64),
            anyrender::AntiAliasing::Enabled,
        );
        for s in slices {
            let clip = kurbo::Rect::new(
                s.x as f64,
                s.top as f64,
                (s.x + s.clip_w) as f64,
                (s.top + s.clip_h) as f64,
            );
            scene.push_clip_layer(peniko::Fill::NonZero, kurbo::Affine::IDENTITY, &clip);
            s.scene.replay(
                &mut scene,
                kurbo::Affine::translate((s.x as f64, s.top as f64))
                    * kurbo::Affine::scale(s.scale as f64),
            );
            scene.pop_layer();
        }
        let mut renderer = VelloCpuImageRenderer::new(width, height);
        let mut pixels = Vec::new();
        renderer.render_to_vec(
            |painter| painter.append_scene(scene, kurbo::Affine::scale(px_per_pt as f64)),
            &mut pixels,
        );
        to_straight_bgra(&mut pixels);
        Some((width, height, pixels))
    }
}

/// A PDF written: its bytes, whether it is PDF/A-2b, and how many glyphs
/// were drawn as outlines (not searchable) to make it so.
pub struct Written {
    pub bytes: Vec<u8>,
    pub archival: bool,
    pub outlined: usize,
}

/// A PDF made of messages, and what became of them.
pub struct Exported {
    pub bytes: Vec<u8>,
    /// Messages were left out or cut short, past the most pages.
    pub truncated: bool,
    /// It was written as PDF/A-2b.
    pub archival: bool,
    /// Glyphs drawn as outlines to make it PDF/A (their fonts may not be
    /// embedded): that text can't be searched.
    pub outlined: usize,
}

/// Renders `items` as `options` say into a multi-page vector PDF, on the
/// paper chosen there, else `printer`'s, else this locale's.
#[cfg(test)]
pub fn messages_pdf(
    items: &[PrintItem],
    options: &PrintOptions,
    printer: Option<(f32, f32)>,
) -> Result<Vec<u8>> {
    source_pdf(&items, options, printer, Control::default()).map(|e| e.bytes)
}

/// Renders the messages of `source` as `options` say into one multi-page
/// vector PDF (see `messages_pdf`), each read whole only while it is laid
/// out; PDF/A-2b when `options.archival` and the pages allow it.
/// `control.keep` is not taken: every page is written.
pub fn source_pdf(
    source: &dyn PrintSource,
    options: &PrintOptions,
    printer: Option<(f32, f32)>,
    control: Control,
) -> Result<Exported> {
    let laid = Laid::layout(
        source,
        options,
        printer,
        Control {
            keep: None,
            ..control
        },
    )?;
    let written = laid.pdf_for(options.archival)?;
    Ok(Exported {
        bytes: written.bytes,
        truncated: laid.truncated(),
        archival: written.archival,
        outlined: written.outlined,
    })
}

/// Renders `m` (its headers, HTML or plain-text body, inline images, and
/// remote images when `remote` is true) into a multi-page vector PDF with
/// the default print options, on this locale's paper (US Letter or A4).
#[cfg(test)]
pub fn message_pdf(m: &Mail, from: &str, date: &str, remote: bool) -> Result<Vec<u8>> {
    message_pdf_on(m, from, date, remote, page_size())
}

/// `message_pdf` on paper of `paper` (width, height) in PDF points, as a
/// printer has it: this locale's paper when that size can't be laid out on.
#[cfg(test)]
pub fn message_pdf_on(
    m: &Mail,
    from: &str,
    date: &str,
    remote: bool,
    paper: (f32, f32),
) -> Result<Vec<u8>> {
    let item = PrintItem {
        mail: m.clone(),
        from: from.to_owned(),
        date: date.to_owned(),
        remote,
        trackers: crate::manage::spy_pixels::built_in(),
        incomplete: false,
    };
    messages_pdf(&[item], &PrintOptions::default(), Some(paper))
}

/// How long a PDF written for printing is kept: long enough for a print
/// dialog or viewer to read it, then it is removed with the next print.
#[cfg_attr(
    any(target_os = "android", target_os = "ios", windows),
    allow(dead_code)
)]
const PRINT_FILES_KEPT: Duration = Duration::from_secs(60 * 60);

/// Writes `pdf_bytes` to a private file under the user's temporary folder for
/// handing to a system print API, first removing ones older than
/// `PRINT_FILES_KEPT` (they hold the text of mail). Windows prints from
/// memory, and writes none.
#[cfg_attr(
    any(target_os = "android", target_os = "ios", windows),
    allow(dead_code)
)]
fn temp_pdf(title: &str, pdf_bytes: &[u8]) -> Result<std::path::PathBuf> {
    let user: String = std::env::var("USER")
        .or_else(|_| std::env::var("USERNAME"))
        .unwrap_or_else(|_| "user".into())
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect();
    let parent = crate::sys::temp_dir().join(format!("picacho-{user}"));
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut dir = parent.join("print");
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt as _;
        crate::sys::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&dir)?;
        // A folder that was already there keeps whoever made it and its
        // permissions: in a temporary folder all users share, another user
        // could have made it first, open to them. Then a fresh folder of a
        // name nobody could know ahead is used (made new, or not at all).
        if !private_dir(&parent) || !private_dir(&dir) {
            dir = crate::sys::temp_dir()
                .join(format!("picacho-{user}-{}", uuid::Uuid::new_v4().simple()));
            crate::sys::fs::DirBuilder::new().mode(0o700).create(&dir)?;
        }
    }
    #[cfg(not(unix))]
    crate::sys::fs::create_dir_all(&dir)?;
    if let Ok(old) = crate::sys::fs::read_dir(&dir) {
        for entry in old.flatten() {
            let stale = entry
                .metadata()
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.elapsed().ok())
                .is_some_and(|age| age > PRINT_FILES_KEPT);
            if stale {
                let _ = crate::sys::fs::remove_dir_all(entry.path());
            }
        }
    }
    let name = crate::manage::backend::opened::safe_file_name(&format!(
        "{}.pdf",
        if title.trim().is_empty() {
            t!("html-print-message")
        } else {
            title.trim()
        }
    ));
    let sub = dir.join(uuid::Uuid::new_v4().simple().to_string());
    crate::sys::fs::create_dir_all(&sub)?;
    let path = sub.join(name);
    crate::sys::fs::write(&path, pdf_bytes)?;
    Ok(path)
}

/// Whether `dir` is a folder (not a link to one) of this user's that no
/// other user can read, write or enter.
#[cfg(unix)]
#[cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
fn private_dir(dir: &std::path::Path) -> bool {
    use std::os::unix::fs::MetadataExt as _;
    unsafe extern "C" {
        fn geteuid() -> u32;
    }
    // SAFETY: geteuid takes nothing and can't fail.
    let me = unsafe { geteuid() };
    crate::sys::fs::symlink_metadata(dir)
        .is_ok_and(|m| m.is_dir() && m.uid() == me && m.mode() & 0o077 == 0)
}

/// How a message was handed over for printing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// macOS prints through `print_pdf_macos`, without these.
#[cfg_attr(
    any(target_os = "android", target_os = "ios", target_os = "macos", windows),
    allow(dead_code)
)]
pub enum Printed {
    /// The system's print dialog was shown (and printed, or was cancelled).
    Dialog,
    /// No print dialog could be shown here: the PDF was opened in the
    /// system's PDF viewer, to print from there.
    Viewer,
}

/// Whether Print can be offered here: always on computers; on phones and
/// tablets, when the system has printing (Android's print framework is an
/// optional feature; iOS says whether AirPrint is there).
pub fn printing_available() -> bool {
    #[cfg(target_os = "android")]
    {
        crate::android::print_available()
    }
    #[cfg(target_os = "ios")]
    {
        crate::ios::print_available()
    }
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        true
    }
}

/// The longest print job name handed to a phone's print dialog, in
/// characters: it shows on one line, and in the print queue.
#[cfg(any(target_os = "android", target_os = "ios", test))]
const LONGEST_JOB_NAME: usize = 200;

/// The print job's name for `title` (the subject): one line, without
/// control or invisible formatting characters (which could make it read
/// as something else), no longer than `LONGEST_JOB_NAME`; "Message" for
/// none.
#[cfg(any(target_os = "android", target_os = "ios", test))]
fn job_name(title: &str) -> String {
    let name = clean_line(title, LONGEST_JOB_NAME);
    if name.is_empty() {
        t!("html-print-message").to_string()
    } else {
        name
    }
}

/// `points` (PDF points, 1/72 in) in thousandths of an inch, as Android's
/// print framework measures paper; 0 for nonsense.
#[cfg(any(target_os = "android", test))]
fn mils(points: f32) -> i32 {
    if points.is_finite() && points > 0. {
        (points * 1000. / 72.).round().min(i32::MAX as f32) as i32
    } else {
        0
    }
}

/// The size of the pages `messages_pdf` lays out with `options` (and no
/// printer's paper), in PDF points: what a phone's print dialog starts on.
#[cfg_attr(any(windows, target_os = "macos"), allow(dead_code))]
pub fn page_for(options: &PrintOptions) -> (f32, f32) {
    paper_for(options, None)
}

/// Prints a generated PDF through the operating system's print dialog
/// (never via a web browser, and never straight to a printer unasked).
/// `page` is the PDF's page size, in PDF points.
///
/// - Linux: xdg-desktop-portal's Print dialog (`ashpd::desktop::print`);
///   with no portal running, the PDF opens in the system's PDF viewer.
/// - Windows: `super::print_windows`, which shows Windows' own print
///   dialog and prints through Windows' print system, with no other app.
/// - macOS: `print_pdf_macos`, on the main thread, shows AppKit's dialog;
///   this function only opens the PDF there.
/// - Android: the print framework's dialog (`PrintManager`, through
///   `android::print_pdf`), starting on the PDF's paper.
/// - iOS: `UIPrintInteractionController`'s dialog (`ios::print_pdf`).
///
/// On phones it returns once the dialog shows; the system's print queue
/// reports on the job from there.
#[allow(unused_variables)]
#[cfg_attr(any(windows, target_os = "macos"), allow(dead_code))]
pub fn print_pdf(pdf_bytes: &[u8], title: &str, page: (f32, f32)) -> Result<Printed> {
    #[cfg(all(unix, not(any(target_os = "android", target_os = "ios"))))]
    {
        let path = temp_pdf(title, pdf_bytes)?;
        #[cfg(not(target_os = "macos"))]
        if futures::executor::block_on(linux_portal_print(&path, title)).is_ok() {
            return Ok(Printed::Dialog);
        }
        open::that(&path).with_context(|| t!("html-print-couldnt-open-the-pdf-to-print"))?;
        Ok(Printed::Viewer)
    }
    #[cfg(windows)]
    {
        anyhow::bail!(t!("html-print-printing-isnt-available-on-this-device"))
    }
    #[cfg(any(target_os = "android", target_family = "wasm"))]
    {
        let job = job_name(title);
        let file_name = crate::manage::backend::opened::safe_file_name(&format!("{job}.pdf"));
        crate::android::print_pdf(pdf_bytes, &job, &file_name, (mils(page.0), mils(page.1)))?;
        Ok(Printed::Dialog)
    }
    #[cfg(target_os = "ios")]
    {
        crate::ios::print_pdf(pdf_bytes, &job_name(title), page.0 > page.1)?;
        Ok(Printed::Dialog)
    }
}

/// macOS: shows the native macOS Print dialog for `pdf_bytes` on the main
/// thread using PDFKit's `PDFDocument` and `NSPrintOperation`. Falls back to
/// opening the PDF in Preview if PDFKit isn't available.
#[cfg(target_os = "macos")]
pub fn print_pdf_macos(pdf_bytes: &[u8], title: &str) -> Result<()> {
    use objc2::rc::{Allocated, Retained, autoreleasepool};
    use objc2::runtime::{AnyClass, AnyObject};
    use objc2::{MainThreadMarker, msg_send};
    use objc2_app_kit::{NSPrintInfo, NSPrintOperation};
    use objc2_foundation::NSData;

    let ran = autoreleasepool(|_| -> Option<bool> {
        let mtm = MainThreadMarker::new()?;
        // PDFKit.framework loaded (once, and kept loaded) so `PDFDocument`
        // is registered.
        static PDFKIT: std::sync::OnceLock<Option<libloading::Library>> =
            std::sync::OnceLock::new();
        PDFKIT.get_or_init(|| unsafe {
            libloading::Library::new("/System/Library/Frameworks/PDFKit.framework/PDFKit").ok()
        });
        let cls = AnyClass::get(c"PDFDocument")?;
        let data = NSData::with_bytes(pdf_bytes);
        let doc: Option<Retained<AnyObject>> = unsafe {
            // `init…` takes the allocation itself (objc2 0.6's method
            // families), not a raw pointer.
            let alloc: Allocated<AnyObject> = msg_send![cls, alloc];
            msg_send![alloc, initWithData: &*data]
        };
        let doc = doc?;
        let info = NSPrintInfo::sharedPrintInfo();
        // PDFPrintScalingMode::kPDFPrintPageScaleDownToFit = 1
        let op: Option<Retained<NSPrintOperation>> = unsafe {
            msg_send![
                &*doc,
                printOperationForPrintInfo: &*info,
                scalingMode: 1isize,
                autoRotate: true
            ]
        };
        let op = op?;
        op.setShowsPrintPanel(true);
        op.setShowsProgressPanel(true);
        let _ = mtm;
        Some(op.runOperation())
    });
    if ran.is_some() {
        return Ok(());
    }
    let path = temp_pdf(title, pdf_bytes)?;
    std::process::Command::new("/usr/bin/open")
        .arg("-a")
        .arg("Preview")
        .arg(&path)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .with_context(|| t!("html-print-couldnt-open-the-pdf-for-printing"))?;
    Ok(())
}

#[cfg(all(
    unix,
    not(any(target_os = "macos", target_os = "android", target_os = "ios"))
))]
async fn linux_portal_print(path: &std::path::Path, title: &str) -> Result<()> {
    use ashpd::desktop::print::{PreparePrintOptions, PrintOptions, PrintProxy};
    use std::os::fd::AsFd as _;

    let file = crate::sys::fs::File::open(path)?;
    let title = if title.trim().is_empty() {
        t!("html-print-print-message")
    } else {
        title
    };
    let proxy = PrintProxy::new().await?;
    let pre = match proxy
        .prepare_print(
            None,
            title,
            Default::default(),
            Default::default(),
            PreparePrintOptions::default().set_modal(true),
        )
        .await?
        .response()
    {
        Ok(p) => p,
        Err(ashpd::Error::Response(ashpd::desktop::ResponseError::Cancelled)) => return Ok(()),
        Err(e) => return Err(e.into()),
    };
    match proxy
        .print(
            None,
            title,
            &file.as_fd(),
            PrintOptions::default().set_token(pre.token).set_modal(true),
        )
        .await?
        .response()
    {
        Ok(()) | Err(ashpd::Error::Response(ashpd::desktop::ResponseError::Cancelled)) => Ok(()),
        Err(e) => Err(e.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manage::model::InlineParts;
    use std::sync::Arc;

    /// Only a folder of this user's, closed to others and not a link, is
    /// taken for printed mail.
    #[cfg(unix)]
    #[test]
    fn print_folders_must_be_private() {
        use std::os::unix::fs::PermissionsExt as _;
        let base = crate::sys::temp_dir().join(format!(
            "picacho-print-test-{}",
            uuid::Uuid::new_v4().simple()
        ));
        crate::sys::fs::create_dir(&base).unwrap();
        crate::sys::fs::set_permissions(&base, crate::sys::fs::Permissions::from_mode(0o700))
            .unwrap();
        assert!(private_dir(&base));
        crate::sys::fs::set_permissions(&base, crate::sys::fs::Permissions::from_mode(0o777))
            .unwrap();
        assert!(!private_dir(&base));
        crate::sys::fs::set_permissions(&base, crate::sys::fs::Permissions::from_mode(0o700))
            .unwrap();
        let link = base.with_extension("link");
        std::os::unix::fs::symlink(&base, &link).unwrap();
        assert!(!private_dir(&link));
        let _ = crate::sys::fs::remove_file(&link);
        let _ = crate::sys::fs::remove_dir_all(&base);
    }

    #[test]
    fn html_with_unicode_and_inline_image_makes_valid_vector_pdf() -> Result<()> {
        // Minimal 1x1 red PNG as a cid: inline image.
        use image::ImageEncoder as _;
        let mut png = Vec::new();
        image::codecs::png::PngEncoder::new(&mut png).write_image(
            &[220, 40, 40, 255],
            1,
            1,
            image::ExtendedColorType::Rgba8,
        )?;
        let mut inline = InlineParts::default();
        inline.insert("dot@test", png);
        let m = Mail {
            subject: "Привет · こんにちは · مرحبا — ✓".into(),
            from: "ana@example.org".into(),
            to: "bo@example.org".into(),
            html: crate::manage::model::OptText::from(Some(
                "<html><body><h2 style=\"color:#1a5fb4\">Formatted heading</h2>\
                 <p>日本語テスト · Кириллица · Ελληνικά · العربية</p>\
                 <img src=\"cid:dot@test\" width=\"24\" height=\"24\"></body></html>"
                    .into(),
            )),
            inline: Arc::new(inline),
            ..Mail::default()
        };
        let pdf = message_pdf(&m, "Ana <ana@example.org>", "Nov 24, 2026", false)?;
        assert!(pdf.starts_with(b"%PDF-"));
        assert!(pdf.windows(5).any(|w| w == b"%%EOF"));
        // Embedded font subset and image XObject are present (not plain Type1 Helvetica).
        assert!(
            pdf.windows(b"/FontFile2".len()).any(|w| w == b"/FontFile2")
                || pdf.windows(b"/FontFile3".len()).any(|w| w == b"/FontFile3")
        );
        assert!(
            pdf.windows(b"/Subtype/Image".len())
                .any(|w| w == b"/Subtype/Image")
                || pdf
                    .windows(b"/Subtype /Image".len())
                    .any(|w| w == b"/Subtype /Image")
        );
        Ok(())
    }

    /// Laid out on a printer's paper (here A4, turned), pages are that size;
    /// a size no paper has falls back to the locale's.
    #[test]
    fn pages_take_the_printers_paper() -> Result<()> {
        let m = Mail {
            subject: "Wide".into(),
            body: "Hello".into(),
            ..Mail::default()
        };
        let media_box = |pdf: &[u8]| -> Vec<f32> {
            let text = String::from_utf8_lossy(pdf);
            let at = text.find("/MediaBox").expect("a MediaBox");
            let rest = &text[at + "/MediaBox".len()..];
            let inside = &rest[rest.find('[').unwrap() + 1..rest.find(']').unwrap()];
            inside
                .split_whitespace()
                .map(|n| n.parse().unwrap())
                .collect()
        };
        let pdf = message_pdf_on(
            &m,
            "ana@example.org",
            "Nov 24, 2026",
            false,
            (841.89, 595.28),
        )?;
        let b = media_box(&pdf);
        assert!(
            (b[2] - b[0] - 841.89).abs() < 0.5 && (b[3] - b[1] - 595.28).abs() < 0.5,
            "{b:?}"
        );
        let pdf = message_pdf_on(&m, "ana@example.org", "Nov 24, 2026", false, (0., f32::NAN))?;
        let b = media_box(&pdf);
        let (w, h) = page_size();
        assert!(
            (b[2] - b[0] - w).abs() < 0.5 && (b[3] - b[1] - h).abs() < 0.5,
            "{b:?}"
        );
        Ok(())
    }

    fn short(subject: &str) -> PrintItem {
        PrintItem {
            mail: Mail {
                subject: subject.into(),
                to: "bo@example.org".into(),
                body: "A short note.".into(),
                ..Mail::default()
            },
            from: "ana@example.org".into(),
            date: "Nov 24, 2026".into(),
            remote: false,
            trackers: crate::manage::spy_pixels::built_in(),
            incomplete: false,
        }
    }

    /// Short messages share a page, or start one each when chosen.
    #[test]
    fn several_messages_share_pages_or_start_their_own() -> Result<()> {
        let items = [short("One"), short("Two"), short("Three")];
        let plain = PrintOptions {
            contents: false,
            ..PrintOptions::default()
        };
        let together = Laid::new(&items, &plain, None, None)?;
        assert_eq!(together.page_count(), 1);
        // A contents page first, when chosen (as it is unless unchosen).
        let contents = Laid::new(&items, &PrintOptions::default(), None, None)?;
        assert_eq!(contents.page_count(), 2);
        let apart = PrintOptions {
            new_page_each: true,
            ..plain
        };
        let laid = Laid::new(&items, &apart, None, None)?;
        assert_eq!(laid.page_count(), 3);
        assert!(!laid.truncated());
        let pdf = laid.pdf()?;
        assert!(pdf.starts_with(b"%PDF-"));
        assert!(Laid::new(&[], &apart, None, None).is_err());
        Ok(())
    }

    /// Paper chosen by name, turned for landscape, whatever the printer has.
    #[test]
    fn chosen_paper_and_orientation_win() {
        let legal = PrintOptions {
            paper: crate::manage::printing::Paper::Legal,
            ..PrintOptions::default()
        };
        assert_eq!(paper_for(&legal, Some((841.89, 595.28))), (612., 1008.));
        let turned = PrintOptions {
            landscape: true,
            ..legal
        };
        assert_eq!(paper_for(&turned, None), (1008., 612.));
        let auto = PrintOptions::default();
        assert_eq!(paper_for(&auto, Some((841.89, 595.28))), (841.89, 595.28));
        let auto_turned = PrintOptions {
            landscape: true,
            ..auto
        };
        assert_eq!(
            paper_for(&auto_turned, Some((595.28, 841.89))),
            (841.89, 595.28)
        );
    }

    /// The preview's pictures are the page's size and show the message.
    #[test]
    fn pages_draw_as_pictures() -> Result<()> {
        let options = PrintOptions {
            paper: crate::manage::printing::Paper::A5,
            ..PrintOptions::default()
        };
        let laid = Laid::new(&[short("Picture")], &options, None, None)?;
        let (w, h, pixels) = laid.picture(0, 0.5).expect("a page");
        assert_eq!(
            (w, h),
            (
                (419.53_f32 * 0.5).ceil() as u32,
                (595.28_f32 * 0.5).ceil() as u32
            )
        );
        assert_eq!(pixels.len(), (w * h * 4) as usize);
        // Text is drawn: not every pixel is white.
        assert!(pixels.as_chunks::<4>().0.iter().any(|p| p[0] < 128));
        assert!(laid.picture(1, 0.5).is_none());
        Ok(())
    }

    /// A layout made stale stops as soon as it's told to.
    #[test]
    fn a_cancelled_layout_stops() {
        let cancel = AtomicBool::new(true);
        let result = Laid::new(&[short("x")], &PrintOptions::default(), None, Some(&cancel));
        assert!(result.is_err_and(|e| e.is::<Cancelled>()));
    }

    #[test]
    fn long_message_paginates_across_multiple_pages() -> Result<()> {
        let mut body = String::new();
        for i in 1..=140 {
            body.push_str(&format!(
                "Line {i}: The quick brown fox jumps over the lazy dog.\n"
            ));
        }
        let m = Mail {
            subject: "Long report".into(),
            from: "ana@example.org".into(),
            body: Some(body).into(),
            ..Mail::default()
        };
        let pdf = message_pdf(&m, "ana@example.org", "Nov 24, 2026", false)?;
        assert!(pdf.starts_with(b"%PDF-"));
        let count_pages = |needle: &[u8]| {
            pdf.windows(needle.len() + 1)
                .filter(|w| w.starts_with(needle) && w[needle.len()] != b's')
                .count()
        };
        let pages = count_pages(b"/Type/Page") + count_pages(b"/Type /Page");
        assert!(pages >= 2, "expected multiple pages, got {pages}");
        Ok(())
    }

    #[test]
    fn job_names_are_one_clean_bounded_line() {
        assert_eq!(job_name("  Lunch\non\tFriday  "), "Lunch on Friday");
        // Bidirectional overrides and invisible characters could make the
        // name read as something else in the print queue.
        assert_eq!(job_name("invoice\u{202E}fdp.exe"), "invoice fdp.exe");
        assert_eq!(job_name("a\u{200B}b\u{FEFF}"), "a b");
        assert_eq!(
            job_name(" \u{0007}\r\n "),
            t!("html-print-message").to_string()
        );
        assert_eq!(job_name(""), t!("html-print-message").to_string());
        let long = "é".repeat(LONGEST_JOB_NAME * 3);
        assert_eq!(job_name(&long).chars().count(), LONGEST_JOB_NAME);
        assert_eq!(job_name("Ünïcödé 日本語"), "Ünïcödé 日本語");
    }

    #[test]
    fn paper_is_measured_in_mils_for_android() {
        // A4 and US Letter, as Android's print framework names them.
        assert_eq!(mils(595.28), 8268);
        assert_eq!(mils(841.89), 11693);
        assert_eq!((mils(612.), mils(792.)), (8500, 11000));
        assert_eq!(mils(0.), 0);
        assert_eq!(mils(-3.), 0);
        assert_eq!(mils(f32::NAN), 0);
        assert_eq!(mils(f32::INFINITY), 0);
        assert_eq!(mils(f32::MAX), i32::MAX);
    }

    #[test]
    fn a_phones_dialog_starts_on_the_pages_paper() {
        let options = PrintOptions {
            paper: crate::manage::printing::Paper::Letter,
            landscape: true,
            ..PrintOptions::default()
        };
        assert_eq!(page_for(&options), (792., 612.));
        let laid = Laid::new(&[short("x")], &options, None, None).unwrap();
        assert_eq!(laid.page_size(), page_for(&options));
        assert!(printing_available());
    }

    /// The phones' code is built for them alone: its parts across Rust,
    /// Java and Swift are checked here to agree.
    #[test]
    fn phones_print_through_the_systems_dialog() {
        const ANDROID: &str = include_str!("../../android.rs");
        const JAVA: &str =
            include_str!("../../../android/app/src/main/java/tech/pinal/picacho/PrintFile.java");
        const IOS: &str = include_str!("../../ios.rs");
        const SWIFT: &str = include_str!("../../../packaging/ios/Print.swift");
        const PROJECT: &str = include_str!("../../../packaging/ios/project.yml");
        const PRINT: &str = include_str!("print.rs");

        // No phone bails out unconditionally any more.
        let body = &PRINT[PRINT.find("pub fn print_pdf(").unwrap()..];
        let body = &body[..body.find("\n}\n").unwrap()];
        assert!(body.contains("crate::android::print_pdf("));
        assert!(body.contains("crate::ios::print_pdf("));

        // Android: the class, its methods and its answers.
        assert!(ANDROID.contains("jni_str!(\"tech/pinal/picacho/PrintFile\")"));
        assert!(JAVA.contains("public static boolean available(Context context)"));
        assert!(JAVA.contains(
            "public static int print(Context context, String path, String name, String title,\n            int widthMils, int heightMils)"
        ));
        assert!(ANDROID.contains(
            "\"(Landroid/content/Context;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;II)I\""
        ));
        for (name, value) in [("SHOWN", 0), ("NO_ACTIVITY", 1), ("UNAVAILABLE", 2)] {
            assert!(
                JAVA.contains(&format!("static final int {name} = {value};")),
                "{name}"
            );
            assert!(
                ANDROID.contains(&format!("pub const {name}: i32 = {value};")),
                "{name}"
            );
        }
        assert!(JAVA.contains("manager.print(title, adapter, attributes)"));
        assert!(JAVA.contains("PageRange.ALL_PAGES"));

        // iOS: the functions Swift implements, and their answers.
        for name in ["picacho_ios_print_available", "picacho_ios_print"] {
            assert!(SWIFT.contains(&format!("@_cdecl(\"{name}\")")), "{name}");
            assert!(IOS.contains(&format!("fn {name}(")), "{name}");
        }
        for (rust, swift, value) in [
            ("SHOWN", "shown", 0),
            ("UNAVAILABLE", "unavailable", 1),
            ("NO_WINDOW", "noWindow", 2),
            ("UNPRINTABLE", "unprintable", 3),
        ] {
            assert!(
                IOS.contains(&format!("pub const {rust}: i32 = {value};")),
                "{rust}"
            );
            assert!(
                SWIFT.contains(&format!("static let {swift}: Int32 = {value}")),
                "{swift}"
            );
        }
        assert!(SWIFT.contains("UIPrintInteractionController.shared"));
        assert!(PROJECT.contains("- Print.swift"));
    }

    fn has(pdf: &[u8], needle: &str) -> bool {
        pdf.windows(needle.len()).any(|w| w == needle.as_bytes())
    }

    fn page_objects(pdf: &[u8]) -> usize {
        let count = |needle: &[u8]| {
            pdf.windows(needle.len() + 1)
                .filter(|w| w.starts_with(needle) && w[needle.len()] != b's')
                .count()
        };
        count(b"/Type/Page") + count(b"/Type /Page")
    }

    fn reply(n: usize, lines: usize) -> PrintItem {
        let mut body = String::new();
        for line in 1..=lines {
            body.push_str(&format!(
                "Reply {n}, line {line}: the figures as discussed.\n"
            ));
        }
        PrintItem {
            mail: Mail {
                subject: if n == 1 {
                    "Audit findings".into()
                } else {
                    "Re: Audit findings".into()
                },
                from: format!("p{n}@example.org").into(),
                to: "audit@example.org".into(),
                message_id: format!("<audit-{n}@example.org>"),
                date: 1_790_000_000 + n as i64 * 3600,
                body: Some(body).into(),
                ..Mail::default()
            },
            from: format!("Person {n} <p{n}@example.org>"),
            date: format!("Sep {n}, 2026"),
            remote: false,
            trackers: crate::manage::spy_pixels::built_in(),
            incomplete: false,
        }
    }

    /// A conversation as one PDF: a contents page first, a bookmark for
    /// each message, links from the contents to each, its information.
    #[test]
    fn a_conversation_becomes_one_document_with_contents_and_bookmarks() -> Result<()> {
        let items: Vec<PrintItem> = (1..=4).map(|n| reply(n, 6)).collect();
        let plain = PrintOptions {
            contents: false,
            ..PrintOptions::default()
        };
        let without = Laid::new(&items, &plain, None, None)?;
        let with = Laid::new(&items, &PrintOptions::default(), None, None)?;
        assert_eq!(with.page_count(), without.page_count() + 1);
        // Contents, then the four messages.
        assert_eq!(with.outline.len(), 5);
        assert_eq!(with.outline[0].1, 0);
        assert!(
            with.outline[1]
                .0
                .starts_with("1. Audit findings — Person 1, Sep 1, 2026")
        );
        assert!(with.outline[1..].iter().all(|(_, page, _)| *page >= 1));
        // Each row of the contents leads to its message's page.
        let targets: HashSet<(usize, u32)> = with
            .links
            .iter()
            .map(|l| (l.target_page, l.target_top as u32))
            .collect();
        assert_eq!(targets.len(), 4);
        assert!(with.links.iter().all(|l| l.page == 0 && l.h > 0.));
        let pdf = with.pdf()?;
        assert!(pdf.starts_with(b"%PDF-"));
        assert_eq!(page_objects(&pdf), with.page_count());
        assert!(has(&pdf, "/Outlines"));
        assert!(has(&pdf, "/Link"));
        assert!(has(&pdf, "/Dest"));
        // Searchable: the text's fonts map back to characters.
        assert!(has(&pdf, "/ToUnicode"));
        // The document says what it is.
        assert!(has(&pdf, "Audit findings"));
        assert!(has(&pdf, "Picacho"));
        // One message: no contents, no bookmarks.
        let one = Laid::new(&items[..1], &PrintOptions::default(), None, None)?;
        assert!(one.outline.is_empty() && one.links.is_empty());
        Ok(())
    }

    /// Messages are read whole one at a time, in order, each once.
    #[test]
    fn messages_are_read_whole_one_at_a_time() -> Result<()> {
        struct Watched {
            items: Vec<PrintItem>,
            read: std::sync::Mutex<Vec<usize>>,
        }
        impl PrintSource for Watched {
            fn len(&self) -> usize {
                self.items.len()
            }
            fn listed(&self, i: usize) -> Option<&PrintItem> {
                self.items.get(i)
            }
            fn whole(&self, i: usize) -> Option<PrintItem> {
                self.read.lock().unwrap().push(i);
                self.items.get(i).cloned()
            }
        }
        let watched = Watched {
            items: (1..=3).map(|n| reply(n, 3)).collect(),
            read: Default::default(),
        };
        let progress = AtomicUsize::new(0);
        let exported = source_pdf(
            &watched,
            &PrintOptions::default(),
            None,
            Control {
                progress: Some(&progress),
                ..Control::default()
            },
        )?;
        assert_eq!(*watched.read.lock().unwrap(), [0, 1, 2]);
        assert_eq!(progress.load(Ordering::Relaxed), 3);
        assert!(exported.bytes.starts_with(b"%PDF-") && !exported.truncated);
        Ok(())
    }

    /// The preview keeps only the pages it shows, but counts them all; such
    /// a layout isn't written as a PDF.
    #[test]
    fn a_preview_keeps_only_the_pages_it_shows() -> Result<()> {
        let items: Vec<PrintItem> = (1..=3).map(|n| reply(n, 90)).collect();
        let full = Laid::new(&items, &PrintOptions::default(), None, None)?;
        assert!(full.page_count() > 3);
        let kept = Laid::layout(
            &items.as_slice(),
            &PrintOptions::default(),
            None,
            Control {
                keep: Some(2),
                ..Control::default()
            },
        )?;
        assert_eq!(kept.page_count(), full.page_count());
        assert_eq!(kept.pages.len(), 2);
        assert!(kept.picture(1, 0.2).is_some());
        assert!(kept.picture(2, 0.2).is_none());
        assert!(kept.pdf().is_err());
        Ok(())
    }

    /// Past the most pages, a message is cut short and later ones left
    /// out, and the pages say so.
    #[test]
    fn whats_left_out_is_said_on_the_pages() -> Result<()> {
        let items: Vec<PrintItem> = (1..=3).map(|n| reply(n, 150)).collect();
        let options = PrintOptions {
            contents: false,
            ..PrintOptions::default()
        };
        let limited = Laid::layout(
            &items.as_slice(),
            &options,
            None,
            Control {
                limits: Limits {
                    per_message: 1,
                    total: 2,
                },
                ..Control::default()
            },
        )?;
        assert!(limited.truncated());
        // The first message cut short after a page, its notice, then the
        // second's start, the rest left out with a notice: a few pages.
        assert!(limited.page_count() <= 4, "{}", limited.page_count());
        let pdf = limited.pdf()?;
        assert_eq!(page_objects(&pdf), limited.page_count());
        let whole = Laid::new(&items, &options, None, None)?;
        assert!(!whole.truncated());
        assert!(whole.page_count() > limited.page_count());
        Ok(())
    }

    /// An archival PDF says it is PDF/A where its pages allow; otherwise
    /// an ordinary one is written.
    #[test]
    fn archival_pdfs_are_pdf_a_or_said_not_to_be() -> Result<()> {
        let items: Vec<PrintItem> = (1..=2).map(|n| reply(n, 3)).collect();
        let laid = Laid::new(&items, &PrintOptions::default(), None, None)?;
        let written = laid.pdf_for(true)?;
        assert!(written.bytes.starts_with(b"%PDF-"));
        if written.archival {
            assert!(has(&written.bytes, "pdfaid"));
        }
        let plain = laid.pdf_for(false)?;
        assert!(!plain.archival && !has(&plain.bytes, "pdfaid"));
        Ok(())
    }

    #[test]
    fn bookmarks_and_labels_are_clean_bounded_lines() {
        assert_eq!(clean_line("  a\u{202E}b \n c ", 50), "a b c");
        assert_eq!(clean_line(&"x".repeat(500), 10).len(), 10);
        assert_eq!(clean_line("ab cd", 3), "ab ");
        assert_eq!(sender_name("\"Ana Gómez\" <ana@example.org>"), "Ana Gómez");
        assert_eq!(sender_name("<ana@example.org>"), "<ana@example.org>");
        assert_eq!(sender_name("ana@example.org"), "ana@example.org");
        let mut item = reply(2, 1);
        item.mail.subject = "Re: Totals\r\nBcc: evil@example.org".into();
        let label = bookmark(&item, 1);
        assert!(label.starts_with("2. Re: Totals Bcc: evil@example.org — Person 2"));
        assert!(!label.contains('\n'));
    }

    /// What recorded pages hold counts each picture once.
    #[test]
    fn recorded_pictures_count_once() {
        let image = peniko::ImageData {
            data: peniko::Blob::new(std::sync::Arc::new(vec![0u8; 4096])),
            format: peniko::ImageFormat::Rgba8,
            alpha_type: peniko::ImageAlphaType::Alpha,
            width: 32,
            height: 32,
        };
        let mut scene = anyrender::Scene::new();
        let rect = kurbo::Rect::new(0., 0., 32., 32.);
        for _ in 0..3 {
            scene.fill(
                peniko::Fill::NonZero,
                kurbo::Affine::IDENTITY,
                peniko::ImageBrush::new(image.clone()).as_ref(),
                None,
                &rect,
                anyrender::AntiAliasing::Enabled,
            );
        }
        let mut budget = Budget::default();
        budget.add(&scene);
        assert!(
            budget.bytes >= 4096 && budget.bytes < 2 * 4096,
            "{}",
            budget.bytes
        );
        budget.add(&scene);
        assert!(budget.bytes < 2 * 4096 + 4096);
        assert!(!budget.over());
    }

    /// Photographs (embedded as JPEG) and characters no font has (drawn as
    /// a box) no longer keep a saved PDF from being PDF/A.
    #[test]
    fn photos_and_missing_characters_stay_archival() -> Result<()> {
        use image::ImageEncoder as _;
        // An opaque, noisy 200x200 picture: written as a JPEG.
        let mut pixels = Vec::with_capacity(200 * 200 * 4);
        for i in 0..200 * 200u32 {
            pixels.extend_from_slice(&[(i * 7) as u8, (i * 13) as u8, (i / 200) as u8, 255]);
        }
        let mut png = Vec::new();
        image::codecs::png::PngEncoder::new(&mut png).write_image(
            &pixels,
            200,
            200,
            image::ExtendedColorType::Rgba8,
        )?;
        let mut inline = InlineParts::default();
        inline.insert("photo@test", png);
        let item = PrintItem {
            mail: Mail {
                subject: "Site photo".into(),
                // U+0378 is unassigned: no font has it.
                html: crate::manage::model::OptText::from(Some(
                    "<html><body><p>Before \u{0378} after</p>\
                     <img src=\"cid:photo@test\" width=\"200\" height=\"200\"></body></html>"
                        .into(),
                )),
                inline: Arc::new(inline),
                ..Mail::default()
            },
            from: "ana@example.org".into(),
            date: "Nov 24, 2026".into(),
            remote: false,
            trackers: crate::manage::spy_pixels::built_in(),
            incomplete: false,
        };
        let laid = Laid::new(&[item], &PrintOptions::default(), None, None)?;
        let ordinary = laid.pdf_for(false)?;
        assert!(has(&ordinary.bytes, "/Interpolate true"));
        let written = laid.pdf_for(true)?;
        assert!(written.archival, "not PDF/A");
        assert!(has(&written.bytes, "pdfaid"));
        assert!(!has(&written.bytes, "/Interpolate true"));
        assert_eq!(written.outlined, 0);
        Ok(())
    }

    /// A source's note (a conversation its server couldn't complete) is
    /// on the first page, above the messages.
    #[test]
    fn a_sources_note_heads_the_document() -> Result<()> {
        struct Noted(Vec<PrintItem>);
        impl PrintSource for Noted {
            fn len(&self) -> usize {
                self.0.len()
            }
            fn listed(&self, i: usize) -> Option<&PrintItem> {
                self.0.get(i)
            }
            fn note(&self) -> Option<&str> {
                Some("Only some of it.")
            }
        }
        let items: Vec<PrintItem> = (1..=2).map(|n| reply(n, 2)).collect();
        let options = PrintOptions {
            contents: false,
            ..PrintOptions::default()
        };
        let plain = Laid::layout(&items.as_slice(), &options, None, Control::default())?;
        let noted = Laid::layout(&Noted(items.clone()), &options, None, Control::default())?;
        assert_eq!(noted.pages[0].len(), plain.pages[0].len() + 1);
        // Above the first message's headers.
        let first = &noted.pages[0];
        assert!(first[0].top < first[1].top);
        assert_eq!(noted.outline[0].2, first[1].top);
        let mut text = Vec::new();
        printing::write_messages_text(&Noted(items.clone()), &options, &mut text)?;
        assert!(String::from_utf8(text)?.starts_with("(Only some of it.)"));
        let mut html = Vec::new();
        printing::write_messages_html(&Noted(items), &options, &mut html)?;
        assert!(String::from_utf8(html)?.contains("Only some of it."));
        Ok(())
    }
}
