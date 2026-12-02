//! Vector PDF export, print previews and native system printing of messages.
//!
//! Print, the print preview and Save as PDF lay messages out with Blitz
//! (the same HTML/CSS engine and system fonts the reader uses) and place
//! them on pages (`Laid`): each message's headers as the print options lay
//! them out, then its body, broken between lines of text where possible,
//! one message after another (or each on a page of its own), with page
//! numbers and a title at the foot of each page when chosen. The pages are
//! painted into a multi-page PDF through `PdfScene` (krilla), where every
//! script the system has fonts for is embedded (subset, copyable and
//! searchable) and formatting and inline/allowed images are kept, or into
//! pictures for the print preview.
use super::{
    document::{EmailDocument, Tone, to_straight_bgra},
    pdf_scene::{PdfScene, Resources},
};
#[cfg(test)]
use crate::manage::model::Mail;
use crate::manage::printing::{HeaderStyle, PrintItem, PrintOptions, escape_html};
#[cfg_attr(
    any(target_os = "android", target_os = "ios", windows),
    allow(unused_imports)
)]
use anyhow::{Context as _, Result};
use anyrender::{ImageRenderer as _, PaintScene as _, recording::RenderCommand};
use anyrender_vello_cpu::VelloCpuImageRenderer;
use krilla::{
    Document,
    geom::{PathBuilder, Transform},
    metadata::Metadata,
    page::PageSettings,
    paint::FillRule,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// 1 CSS pixel at 96 DPI in PDF points (72 pt/in).
const CSS_TO_PT: f32 = 0.75;
/// Safety cap on pages per message, for degenerate/malformed emails.
const MAX_PAGES: usize = 200;
/// Safety cap on pages altogether, however many messages are printed.
const MAX_TOTAL_PAGES: usize = 1000;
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
/// How long all messages together wait for their pictures to load: inline
/// ones, and remote ones where shown.
const PICTURE_WAIT: Duration = Duration::from_secs(15);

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

/// A message's headers rendered as their own clean HTML document, so the
/// email's CSS never leaks into or hides them; `None` when the options
/// show no headers. `rule` draws a line above them, apart from the
/// message before on the same page.
fn header_html(item: &PrintItem, options: &PrintOptions, rule: bool) -> Option<String> {
    let rows = item.header_rows(&options.fields);
    let subject = escape_html(item.subject(), false);
    let content = match options.header {
        HeaderStyle::None => return None,
        HeaderStyle::Full => {
            let mut rows_html = String::new();
            for (label, value) in rows {
                rows_html.push_str(&format!(
                    "<div class=\"row\"><span class=\"k\">{}:</span> <span class=\"v\">{}</span></div>",
                    escape_html(label, false),
                    escape_html(&value, false)
                ));
            }
            format!("<h1>{subject}</h1>{rows_html}")
        }
        HeaderStyle::Compact => {
            let line: Vec<String> = rows.iter().map(|(_, v)| escape_html(v, false)).collect();
            format!(
                "<h1 class=\"small\">{subject}</h1><div class=\"row\">{}</div>",
                line.join(" · ")
            )
        }
    };
    Some(format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><style>\
html,body{{margin:0;padding:0;background:#fff;color:#111;font-family:system-ui,-apple-system,'Segoe UI',sans-serif}}\
.hdr{{padding:0 0 10px 0;border-bottom:1px solid #d0d4da}}\
.rule{{border-top:1px solid #9aa0a6;padding-top:12px}}\
h1{{margin:0 0 8px 0;font-size:18px;line-height:1.3;font-weight:600;color:#111}}\
h1.small{{font-size:15px;margin:0 0 4px 0}}\
.row{{font-size:12px;line-height:1.5;color:#222;overflow-wrap:anywhere}}\
.k{{font-weight:600;color:#555}}\
</style></head><body><div class=\"hdr{}\">{content}</div></body></html>",
        if rule { " rule" } else { "" }
    ))
}

/// Plain-text email wrapped in HTML so Blitz lays it out with system font
/// fallback across every script.
fn plain_body_html(text: &str) -> String {
    format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><style>\
html,body{{margin:0;padding:0;background:#fff;color:#111;\
font-family:system-ui,-apple-system,'Segoe UI',sans-serif;font-size:13px;line-height:1.55}}\
.plain{{white-space:pre-wrap;overflow-wrap:break-word}}\
</style></head><body><div class=\"plain\">{}</div></body></html>",
        escape_html(text, false)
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

/// A slice of a laid-out document placed on a page.
#[derive(Clone, Copy, Debug)]
struct Placed {
    /// Which document (`Laid::docs`).
    doc: usize,
    /// The slice's top and height in the document, in CSS pixels.
    y: f32,
    h: f32,
    /// Where its top left goes on the page, in PDF points.
    x: f32,
    top: f32,
    /// PDF points per CSS pixel.
    scale: f32,
    /// What of it shows, in PDF points from (`x`, `top`).
    clip_w: f32,
    clip_h: f32,
}

/// A document laid out for printing.
struct Doc {
    doc: EmailDocument,
    /// The width it was laid out at, in CSS pixels.
    width: u32,
}

/// Messages laid out on pages, ready to be written as a PDF or drawn as
/// pictures for the print preview.
pub struct Laid {
    page: (f32, f32),
    docs: Vec<Doc>,
    pages: Vec<Vec<Placed>>,
    title: String,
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
    pub fn new(
        items: &[PrintItem],
        options: &PrintOptions,
        printer: Option<(f32, f32)>,
        cancel: Option<&AtomicBool>,
    ) -> Result<Self> {
        anyhow::ensure!(!items.is_empty(), t!("print-nothing-to-print"));
        let cancelled = || cancel.is_some_and(|c| c.load(Ordering::Relaxed));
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
        let deadline = Instant::now() + PICTURE_WAIT;

        let mut docs: Vec<Doc> = Vec::new();
        let mut pages: Vec<Vec<Placed>> = vec![Vec::new()];
        let mut truncated = false;
        // From the top of the current page's printed area, in PDF points.
        let mut cursor = 0.0_f32;
        fn new_page(pages: &mut Vec<Vec<Placed>>, cursor: &mut f32) {
            if pages.last().is_some_and(|p| !p.is_empty()) {
                pages.push(Vec::new());
            }
            *cursor = 0.;
        }
        'messages: for (i, item) in items.iter().enumerate() {
            if cancelled() {
                return Err(Cancelled.into());
            }
            if pages.len() >= MAX_TOTAL_PAGES {
                truncated = true;
                break;
            }
            if i > 0 {
                if options.new_page_each {
                    new_page(&mut pages, &mut cursor);
                } else {
                    cursor += MESSAGE_GAP;
                }
            }

            // The body, laid out first: whether its start fits below the
            // headers decides where they go.
            let m = &item.mail;
            let (body_html, inline) = match (&m.html, &m.body) {
                (Some(html), _) if !html.trim().is_empty() => (html.clone(), m.inline.clone()),
                (_, Some(text)) => (plain_body_html(text), Default::default()),
                _ => (plain_body_html(&m.snippet), Default::default()),
            };
            let mut body = EmailDocument::with_parts(&body_html, inline, !item.remote, Tone::Light);
            body.set_screen(screen, 1.);
            body.layout(css_width);
            // Let inline images (cid:/data:) decode, and remote images
            // arrive when allowed, within what's left of the wait.
            let wait = if item.remote {
                Duration::from_secs(5)
            } else {
                Duration::from_millis(500)
            }
            .min(deadline.saturating_duration_since(Instant::now()));
            body.wait_settled(css_width, wait);
            let body_h = body.layout(css_width).max(1.);
            let body_w = body.laid_width();
            let body_scale = (print_w / body_w as f32).min(unit);
            if cancelled() {
                return Err(Cancelled.into());
            }

            let rule = i > 0 && !options.new_page_each;
            if let Some(html) = header_html(item, &options, rule) {
                let mut header =
                    EmailDocument::with_parts(&html, Default::default(), true, Tone::Light);
                header.set_screen(screen, 1.);
                let header_h = header.layout(css_width);
                let header_w = header.laid_width();
                let scale = (print_w / header_w as f32).min(unit);
                let pt_h = (header_h * scale).min(content_h * 0.45);
                let start = (body_h * body_scale).min(MIN_BODY_START);
                if cursor > 0. && cursor + pt_h + start > content_h {
                    new_page(&mut pages, &mut cursor);
                }
                docs.push(Doc {
                    doc: header,
                    width: header_w,
                });
                if let Some(page) = pages.last_mut() {
                    page.push(Placed {
                        doc: docs.len() - 1,
                        y: 0.,
                        h: pt_h / scale,
                        x: margin,
                        top: margin + cursor,
                        scale,
                        clip_w: print_w,
                        clip_h: pt_h,
                    });
                }
                cursor += pt_h + HEADER_GAP;
            } else if cursor > 0. && cursor + (body_h * body_scale).min(MIN_BODY_START) > content_h
            {
                new_page(&mut pages, &mut cursor);
            }

            docs.push(Doc {
                doc: body,
                width: body_w,
            });
            let index = docs.len() - 1;
            let mut y = 0.0_f32;
            let mut own_pages = 0usize;
            while body_h - y > 0.5 {
                let avail = content_h - cursor;
                if avail < MIN_SLICE {
                    new_page(&mut pages, &mut cursor);
                    continue;
                }
                let remaining = body_h - y;
                let max_slice = avail / body_scale;
                let slice = if remaining > max_slice + 1. {
                    let mut probe = anyrender::Scene::new();
                    docs[index].doc.paint_into(
                        &mut probe,
                        body_w,
                        max_slice.ceil().max(1.) as u32,
                        y,
                    );
                    choose_break(&probe, max_slice)
                } else {
                    remaining
                };
                if let Some(page) = pages.last_mut() {
                    page.push(Placed {
                        doc: index,
                        y,
                        h: slice,
                        x: margin,
                        top: margin + cursor,
                        scale: body_scale,
                        clip_w: print_w,
                        clip_h: (slice * body_scale).min(avail),
                    });
                }
                y += slice;
                cursor += slice * body_scale;
                if body_h - y > 0.5 {
                    own_pages += 1;
                    if own_pages >= MAX_PAGES || pages.len() >= MAX_TOTAL_PAGES {
                        truncated = true;
                        if pages.len() >= MAX_TOTAL_PAGES {
                            break 'messages;
                        }
                        break;
                    }
                    new_page(&mut pages, &mut cursor);
                }
            }
        }
        if pages.last().is_some_and(Vec::is_empty) && pages.len() > 1 {
            pages.pop();
        }

        let title = crate::manage::printing::title(items);
        if options.has_footer() {
            let count = pages.len();
            let printed = chrono::Local::now();
            let left = if options.footer_title {
                format!(
                    "{title} · {}",
                    crate::i18n::dates::format(&printed, t!("dates-full"))
                )
            } else {
                String::new()
            };
            let rows: Vec<(String, String)> = (1..=count)
                .map(|page| {
                    let right = if options.page_numbers {
                        t!("print-page-of", page = page, count = count)
                    } else {
                        String::new()
                    };
                    (left.clone(), right)
                })
                .collect();
            let footer_width = (print_w / CSS_TO_PT).round().max(160.) as u32;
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
            docs.push(Doc { doc: footer, width });
            let index = docs.len() - 1;
            for (i, page) in pages.iter_mut().enumerate() {
                page.push(Placed {
                    doc: index,
                    y: i as f32 * FOOTER_ROW,
                    h: FOOTER_ROW,
                    x: margin,
                    top: page_h - margin - FOOTER_PT,
                    scale,
                    clip_w: print_w,
                    clip_h: FOOTER_PT,
                });
            }
        }
        Ok(Self {
            page: (page_w, page_h),
            docs,
            pages,
            title,
            truncated,
        })
    }

    /// How many pages there are.
    pub fn page_count(&self) -> usize {
        self.pages.len()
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
    pub fn pdf(&mut self) -> Result<Vec<u8>> {
        let mut pdf = Document::new();
        let metadata = Metadata::new()
            .title(self.title.clone())
            .creator("Picacho".to_owned());
        pdf.set_metadata(metadata);
        let page_settings = PageSettings::from_wh(self.page.0, self.page.1)
            .ok_or_else(|| anyhow::anyhow!(t!("html-print-invalid-pdf-page-size")))?;
        let mut resources = Resources::default();
        for placed in &self.pages {
            let mut page = pdf.start_page_with(page_settings.clone());
            let mut surface = page.surface();
            for p in placed {
                let Some(clip) = clip_rect(p.x, p.top, p.clip_w, p.clip_h) else {
                    continue;
                };
                let doc = &mut self.docs[p.doc];
                surface.push_clip_path(&clip, &FillRule::NonZero);
                surface.push_transform(&Transform::from_translate(p.x, p.top));
                surface.push_transform(&Transform::from_scale(p.scale, p.scale));
                let mut scene = PdfScene::new(&mut surface, &mut resources);
                doc.doc
                    .paint_into(&mut scene, doc.width, p.h.ceil().max(1.) as u32, p.y);
                scene.finish();
                surface.pop();
                surface.pop();
                surface.pop();
            }
            surface.finish();
            page.finish();
        }
        pdf.finish().map_err(|e| {
            anyhow::anyhow!(t!("html-print-couldnt-build-pdf", e = format!("{:?}", e)))
        })
    }

    /// Page `index` drawn as a picture `px_per_pt` pixels per PDF point:
    /// (width, height, straight BGRA pixels). `None` past the last page.
    pub fn picture(&mut self, index: usize, px_per_pt: f32) -> Option<(u32, u32, Vec<u8>)> {
        let placed = self.pages.get(index)?.clone();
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
        for p in placed {
            let doc = &mut self.docs[p.doc];
            let mut slice = anyrender::Scene::new();
            doc.doc
                .paint_into(&mut slice, doc.width, p.h.ceil().max(1.) as u32, p.y);
            let clip = kurbo::Rect::new(
                p.x as f64,
                p.top as f64,
                (p.x + p.clip_w) as f64,
                (p.top + p.clip_h) as f64,
            );
            scene.push_clip_layer(peniko::Fill::NonZero, kurbo::Affine::IDENTITY, &clip);
            scene.append_scene(
                slice,
                kurbo::Affine::translate((p.x as f64, p.top as f64))
                    * kurbo::Affine::scale(p.scale as f64),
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

/// Renders `items` as `options` say into a multi-page vector PDF, on the
/// paper chosen there, else `printer`'s, else this locale's.
pub fn messages_pdf(
    items: &[PrintItem],
    options: &PrintOptions,
    printer: Option<(f32, f32)>,
) -> Result<Vec<u8>> {
    Laid::new(items, options, printer, None)?.pdf()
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
    let parent = std::env::temp_dir().join(format!("picacho-{user}"));
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut dir = parent.join("print");
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt as _;
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&dir)?;
        // A folder that was already there keeps whoever made it and its
        // permissions: in a temporary folder all users share, another user
        // could have made it first, open to them. Then a fresh folder of a
        // name nobody could know ahead is used (made new, or not at all).
        if !private_dir(&parent) || !private_dir(&dir) {
            dir = std::env::temp_dir()
                .join(format!("picacho-{user}-{}", uuid::Uuid::new_v4().simple()));
            std::fs::DirBuilder::new().mode(0o700).create(&dir)?;
        }
    }
    #[cfg(not(unix))]
    std::fs::create_dir_all(&dir)?;
    if let Ok(old) = std::fs::read_dir(&dir) {
        for entry in old.flatten() {
            let stale = entry
                .metadata()
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.elapsed().ok())
                .is_some_and(|age| age > PRINT_FILES_KEPT);
            if stale {
                let _ = std::fs::remove_dir_all(entry.path());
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
    std::fs::create_dir_all(&sub)?;
    let path = sub.join(name);
    std::fs::write(&path, pdf_bytes)?;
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
    std::fs::symlink_metadata(dir)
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
    let mut name = String::with_capacity(title.len().min(LONGEST_JOB_NAME * 4));
    let mut space = false;
    for c in title.chars() {
        let blank = c.is_whitespace()
            || c.is_control()
            || matches!(c, '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{206F}' | '\u{FEFF}');
        if blank {
            space = !name.is_empty();
            continue;
        }
        if space {
            name.push(' ');
            space = false;
        }
        name.push(c);
        if name.chars().count() >= LONGEST_JOB_NAME {
            break;
        }
    }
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
    #[cfg(target_os = "android")]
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

    let file = std::fs::File::open(path)?;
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
        let base = std::env::temp_dir().join(format!(
            "picacho-print-test-{}",
            uuid::Uuid::new_v4().simple()
        ));
        std::fs::create_dir(&base).unwrap();
        std::fs::set_permissions(&base, std::fs::Permissions::from_mode(0o700)).unwrap();
        assert!(private_dir(&base));
        std::fs::set_permissions(&base, std::fs::Permissions::from_mode(0o777)).unwrap();
        assert!(!private_dir(&base));
        std::fs::set_permissions(&base, std::fs::Permissions::from_mode(0o700)).unwrap();
        let link = base.with_extension("link");
        std::os::unix::fs::symlink(&base, &link).unwrap();
        assert!(!private_dir(&link));
        let _ = std::fs::remove_file(&link);
        let _ = std::fs::remove_dir_all(&base);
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
            html: Some(
                "<html><body><h2 style=\"color:#1a5fb4\">Formatted heading</h2>\
                 <p>日本語テスト · Кириллица · Ελληνικά · العربية</p>\
                 <img src=\"cid:dot@test\" width=\"24\" height=\"24\"></body></html>"
                    .into(),
            ),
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
            body: Some("Hello".into()),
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
                body: Some("A short note.".into()),
                ..Mail::default()
            },
            from: "ana@example.org".into(),
            date: "Nov 24, 2026".into(),
            remote: false,
        }
    }

    /// Short messages share a page, or start one each when chosen.
    #[test]
    fn several_messages_share_pages_or_start_their_own() -> Result<()> {
        let items = [short("One"), short("Two"), short("Three")];
        let together = Laid::new(&items, &PrintOptions::default(), None, None)?;
        assert_eq!(together.page_count(), 1);
        let apart = PrintOptions {
            new_page_each: true,
            ..PrintOptions::default()
        };
        let mut laid = Laid::new(&items, &apart, None, None)?;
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
        let mut laid = Laid::new(&[short("Picture")], &options, None, None)?;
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
            body: Some(body),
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
}
