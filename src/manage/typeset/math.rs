//! LaTeX math drawn as pictures for the HTML sent: what every mail app
//! shows (Gmail and Outlook drop MathML and SVG), each set by mathra in
//! its built-in STIX Two Math and rasterized here with resvg, at twice
//! the size it's shown for sharp text on dense screens.
//!
//! An equation's LaTeX goes with its picture as its description (`alt`),
//! what apps that block pictures show and screen readers read, and stays
//! in the plain-text version as written.
//!
//! The LaTeX is the sender's, but may be quoted from someone else's mail:
//! each equation's length, their number, the pictures' size and the time
//! taken are bounded, and the typesetting runs on a thread of its own with
//! a large stack (mathra recurses, to a nesting it limits itself), whose
//! panic leaves the equations as text rather than failing the send.

use std::time::Duration;
use web_time::Instant;

/// The longest equation drawn, in bytes of LaTeX.
pub const MAX_TEX: usize = 4 * 1024;
/// The most equations one message has drawn; those after stay as text.
pub const MAX_FORMULAS: usize = 128;
/// How long one message's equations may take altogether.
pub const MESSAGE_TIME: Duration = Duration::from_secs(10);
/// The CSS pixels of an em: the size equations are shown at (the
/// message's text is 14px; math fonts read small beside it).
pub const EM_PX: f32 = 16.;
/// Pixels drawn per CSS pixel, at most.
const SCALE: f32 = 2.;
/// The largest picture drawn: no side over this many pixels, nor more
/// pixels than `MAX_PIXELS` (16 MB to draw), else drawn smaller or, even
/// at one pixel per CSS pixel too large, left as text.
const MAX_SIDE: u32 = 4096;
const MAX_PIXELS: u64 = 4 * 1024 * 1024;
/// The stack the typesetting thread runs on.
const STACK: usize = 32 * 1024 * 1024;
/// The ink: the message's text color.
const INK: &str = "#1f2328";

/// An equation to draw.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Formula {
    pub tex: String,
    /// Set apart on a line of its own (`$$…$$`, `\[…\]`), rather than in
    /// the text (`$…$`, `\(…\)`).
    pub display: bool,
}

/// An equation drawn.
#[derive(Clone, Debug, PartialEq)]
pub struct Drawn {
    pub png: Vec<u8>,
    /// Its size where shown, in CSS pixels.
    pub width: u32,
    pub height: u32,
    /// How far below the text's baseline its bottom goes, in CSS pixels
    /// (its CSS `vertical-align`, negated).
    pub depth: f32,
}

/// Each of `formulas` drawn, in order: `None` for one that can't be (not
/// LaTeX mathra reads, too long or too large, past the limits).
pub fn draw_all(formulas: &[Formula]) -> Vec<Option<Drawn>> {
    if formulas.is_empty() {
        return Vec::new();
    }
    let owned: Vec<Formula> = formulas.to_vec();
    let worker = crate::sys::thread::Builder::new()
        .name("typeset-math".into())
        .stack_size(STACK)
        .spawn(move || {
            let started = Instant::now();
            let mut done: Vec<(Formula, Option<Drawn>)> = Vec::new();
            owned
                .iter()
                .enumerate()
                .map(|(i, f)| {
                    if i >= MAX_FORMULAS || started.elapsed() > MESSAGE_TIME {
                        return None;
                    }
                    // The same equation twice is drawn once.
                    if let Some((_, d)) = done.iter().find(|(g, _)| g == f) {
                        return d.clone();
                    }
                    let drawn = std::panic::catch_unwind(|| draw(f)).ok().flatten();
                    done.push((f.clone(), drawn.clone()));
                    drawn
                })
                .collect::<Vec<_>>()
        });
    match worker.map(|w| w.join()) {
        Ok(Ok(drawn)) => drawn,
        _ => vec![None; formulas.len()],
    }
}

/// One equation drawn, on the current thread.
pub fn draw(f: &Formula) -> Option<Drawn> {
    let tex = f.tex.trim();
    if tex.is_empty() || tex.len() > MAX_TEX {
        return None;
    }
    let options = mathra::Options {
        display: f.display,
        strict: false,
        // No emoji or other fonts: a character the math font lacks is a box.
        fallback_fonts: Vec::new(),
        ..Default::default()
    };
    let out = mathra::convert(tex, &options).ok()?;
    rasterize(&out.svg)
}

/// An attribute of the SVG's root element.
fn root_attr<'a>(svg: &'a str, name: &str) -> Option<&'a str> {
    let start = svg.find("<svg")?;
    let root = &svg[start..start + svg[start..].find('>')?];
    let key = format!(" {name}=\"");
    let at = root.find(&key)? + key.len();
    root[at..].split_once('"').map(|(v, _)| v)
}

fn em(value: &str) -> Option<f32> {
    value
        .trim()
        .strip_suffix("em")?
        .trim()
        .parse::<f32>()
        .ok()
        .filter(|v| v.is_finite())
}

/// `svg` without its elements `tag` (and what's in them).
fn without(svg: &str, tag: &str) -> String {
    let open = format!("<{tag}");
    let close = format!("</{tag}>");
    let mut out = String::with_capacity(svg.len());
    let mut rest = svg;
    while let Some(start) = rest.find(&open) {
        // `<title` mustn't take `<titlefoo`: the next character ends the name.
        let after = rest[start + open.len()..].chars().next();
        if !matches!(after, Some(' ' | '>' | '/' | '\t' | '\n' | '\r')) {
            out.push_str(&rest[..start + open.len()]);
            rest = &rest[start + open.len()..];
            continue;
        }
        out.push_str(&rest[..start]);
        let tail = &rest[start..];
        let self_closing = tail.find('>').is_some_and(|gt| tail[..gt].ends_with('/'));
        rest = if self_closing {
            &tail[tail.find('>').map_or(tail.len(), |gt| gt + 1)..]
        } else {
            match tail.find(&close) {
                Some(end) => &tail[end + close.len()..],
                None => "",
            }
        };
    }
    out.push_str(rest);
    out
}

/// An SVG mathra wrote, as a PNG on white: white rather than clear, so
/// the dark ink reads in mail apps' dark modes too, which leave pictures
/// as they are.
pub fn rasterize(svg: &str) -> Option<Drawn> {
    let width_em = em(root_attr(svg, "width")?)?;
    let height_em = em(root_attr(svg, "height")?)?;
    if width_em <= 0. || height_em <= 0. {
        return None;
    }
    let depth_em = root_attr(svg, "style")
        .and_then(|s| {
            s.split(';').find_map(|d| {
                let (n, v) = d.split_once(':')?;
                (n.trim() == "vertical-align").then(|| em(v)).flatten()
            })
        })
        .map_or(0., |v| -v);
    let css_w = (width_em * EM_PX).ceil();
    let css_h = (height_em * EM_PX).ceil();
    // The scale that fits the limits, down to one pixel per CSS pixel.
    let fits = |s: f32| {
        let (w, h) = ((css_w * s).ceil() as u64, (css_h * s).ceil() as u64);
        w <= MAX_SIDE as u64 && h <= MAX_SIDE as u64 && w * h <= MAX_PIXELS
    };
    let scale = [SCALE, 1.5, 1.].into_iter().find(|s| fits(*s))?;
    let (pw, ph) = ((css_w * scale).ceil() as u32, (css_h * scale).ceil() as u32);
    // The glyphs are outlines: the text layer (for selecting in a browser),
    // the style sheet, the metadata and the title aren't drawn.
    let mut prepared = svg.to_owned();
    for tag in ["style", "text", "metadata", "title", "desc"] {
        prepared = without(&prepared, tag);
    }
    let prepared = prepared.replacen("<svg", &format!("<svg color=\"{INK}\""), 1);
    // usvg reads `em` at this font size.
    const FONT_SIZE: f32 = 12.;
    let options = resvg::usvg::Options {
        font_size: FONT_SIZE,
        resources_dir: None,
        ..Default::default()
    };
    let resolvers = resvg::usvg::Resolvers {
        image_href: resvg::usvg::ImageHrefResolver {
            resolve_data: Box::new(|_, _, _, _| None),
            resolve_string: Box::new(|_, _, _| None),
        },
        ..Default::default()
    };
    let tree = resvg::usvg::Tree::from_str(&prepared, &options, &resolvers).ok()?;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(pw, ph)?;
    pixmap.fill(resvg::tiny_skia::Color::WHITE);
    let s = EM_PX * scale / FONT_SIZE;
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(s, s),
        &mut pixmap.as_mut(),
    );
    let png = pixmap.encode_png().ok()?;
    Some(Drawn {
        png,
        width: css_w as u32,
        height: css_h as u32,
        depth: (depth_em * EM_PX * 10.).round() / 10.,
    })
}
