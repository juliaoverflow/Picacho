//! Marking up a picture attached to a draft before it's sent: crop,
//! highlight, arrows and redaction (`apply`), and taking out what a
//! picture says about itself (`strip_details`).
//!
//! Marks are placed in fractions of the picture as shown (its orientation
//! applied), so the composer's preview, scaled to fit, and the picture
//! itself agree. `apply` decodes the picture, draws the marks in the order
//! made, crops last and encodes a new file: nothing of the original file
//! is copied, so a redacted area is gone from it, as is any metadata,
//! the EXIF thumbnail (which would still show what was blacked out) and
//! frames after the first of an animation.
//!
//! `strip_details` leaves the pixels alone: it drops a JPEG's, PNG's or
//! WebP's EXIF (GPS among it), XMP, IPTC and comments, keeping colour
//! profiles. A JPEG whose EXIF turns it is turned and encoded again
//! instead, or it would show sideways without its EXIF.
use anyhow::{Context as _, Result};
use image::{DynamicImage, ImageFormat, Rgba, RgbaImage};

/// An area of the picture, in fractions of its width and height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Area {
    /// The area between two corners, within the picture.
    pub fn between(a: (f32, f32), b: (f32, f32)) -> Area {
        let (x0, x1) = (a.0.min(b.0).clamp(0., 1.), a.0.max(b.0).clamp(0., 1.));
        let (y0, y1) = (a.1.min(b.1).clamp(0., 1.), a.1.max(b.1).clamp(0., 1.));
        Area {
            x: x0,
            y: y0,
            w: x1 - x0,
            h: y1 - y0,
        }
    }

    /// Its pixels in a picture `w` by `h`: every pixel it touches, so a
    /// redaction's edge never leaves part of a character.
    fn pixels(&self, w: u32, h: u32) -> (u32, u32, u32, u32) {
        let x0 = ((self.x * w as f32).floor().max(0.) as u32).min(w);
        let y0 = ((self.y * h as f32).floor().max(0.) as u32).min(h);
        let x1 = (((self.x + self.w) * w as f32).ceil().max(0.) as u32).clamp(x0, w);
        let y1 = (((self.y + self.h) * h as f32).ceil().max(0.) as u32).clamp(y0, h);
        (x0, y0, x1, y1)
    }

    /// Too small to mean anything: a click rather than a drag.
    pub fn is_tiny(&self) -> bool {
        self.w < 0.005 || self.h < 0.005
    }
}

/// One step of marking up, in the order made.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mark {
    /// Blacked out for good.
    Redact(Area),
    /// Coloured like a highlighter pen: the colour multiplied in, so text
    /// stays readable.
    Highlight(Area),
    /// A line with a head at `to`.
    Arrow { from: (f32, f32), to: (f32, f32) },
    /// What's kept of the picture; the last one counts.
    Crop(Area),
}

/// The highlighter's colour.
pub const HIGHLIGHT: [u8; 3] = [255, 221, 0];
/// The arrows' colour.
pub const ARROW: [u8; 3] = [226, 35, 35];

/// The largest picture opened, a side.
const MOST_SIDE: u32 = 16_000;
/// The most memory a picture is decoded into.
const MOST_ALLOC: u64 = if cfg!(any(target_os = "android", target_os = "ios")) {
    256 << 20
} else {
    1 << 30
};
/// A JPEG written again, turned or marked up.
const JPEG_QUALITY: u8 = 92;

/// Whether a file named `name` can be marked up.
pub fn editable(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    [
        ".png", ".jpg", ".jpeg", ".webp", ".gif", ".bmp", ".tif", ".tiff",
    ]
    .iter()
    .any(|e| lower.ends_with(e))
}

/// `name` with the extension of what `apply` wrote, where it changed
/// (a GIF becomes a PNG).
pub fn edited_name(name: &str, extension: &str) -> String {
    let (stem, old) = match name.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() => (stem, ext),
        _ => (name, ""),
    };
    let same = old.eq_ignore_ascii_case(extension)
        || (extension == "jpg" && old.eq_ignore_ascii_case("jpeg"));
    if same {
        name.to_owned()
    } else {
        format!("{stem}.{extension}")
    }
}

/// `bytes` decoded, turned as its EXIF says, with its format.
fn open(bytes: &[u8]) -> Result<(DynamicImage, ImageFormat)> {
    use image::ImageDecoder as _;
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MOST_SIDE);
    limits.max_image_height = Some(MOST_SIDE);
    limits.max_alloc = Some(MOST_ALLOC);
    reader.limits(limits);
    let format = reader.format().context(t!("image-edit-unreadable"))?;
    let mut decoder = reader.into_decoder().context(t!("image-edit-unreadable"))?;
    let orientation = decoder
        .orientation()
        .unwrap_or(image::metadata::Orientation::NoTransforms);
    let mut picture = DynamicImage::from_decoder(decoder).context(t!("image-edit-unreadable"))?;
    picture.apply_orientation(orientation);
    Ok((picture, format))
}

/// What the editor shows: the picture turned and at most `max` pixels a
/// side, as PNG, and its whole size.
pub fn preview(bytes: &[u8], max: u32) -> Result<(Vec<u8>, (u32, u32))> {
    let (picture, _) = open(bytes)?;
    let size = (picture.width(), picture.height());
    let shown = if size.0.max(size.1) > max {
        picture.resize(max, max, image::imageops::FilterType::Triangle)
    } else {
        picture
    };
    let mut out = Vec::new();
    shown
        .to_rgba8()
        .write_to(&mut std::io::Cursor::new(&mut out), ImageFormat::Png)?;
    Ok((out, size))
}

/// A picture marked up: its file's bytes and their extension.
#[derive(Debug)]
pub struct Edited {
    pub bytes: Vec<u8>,
    pub extension: &'static str,
}

/// `bytes` with `marks` drawn, cropped, as a new file: a JPEG stays a
/// JPEG and a WebP a (lossless) WebP; anything else becomes a PNG.
pub fn apply(bytes: &[u8], marks: &[Mark]) -> Result<Edited> {
    let (picture, format) = open(bytes)?;
    let mut canvas = picture.to_rgba8();
    drop(picture);
    draw(&mut canvas, marks);
    let crop = marks.iter().rev().find_map(|m| match m {
        Mark::Crop(a) => Some(*a),
        _ => None,
    });
    if let Some(area) = crop {
        let (x0, y0, x1, y1) = area.pixels(canvas.width(), canvas.height());
        if x1 > x0 && y1 > y0 {
            canvas = image::imageops::crop_imm(&canvas, x0, y0, x1 - x0, y1 - y0).to_image();
        }
    }
    encode(canvas, format)
}

/// Draws every mark but crops on `canvas`, in order.
pub fn draw(canvas: &mut RgbaImage, marks: &[Mark]) {
    let (w, h) = canvas.dimensions();
    for mark in marks {
        match *mark {
            Mark::Redact(area) => {
                let (x0, y0, x1, y1) = area.pixels(w, h);
                for y in y0..y1 {
                    for x in x0..x1 {
                        canvas.put_pixel(x, y, Rgba([0, 0, 0, 255]));
                    }
                }
            }
            Mark::Highlight(area) => {
                let (x0, y0, x1, y1) = area.pixels(w, h);
                for y in y0..y1 {
                    for x in x0..x1 {
                        let p = canvas.get_pixel_mut(x, y);
                        // A transparent pixel shows the highlighter's own colour.
                        let a = p[3] as u32;
                        for (c, tint) in p.0.iter_mut().zip(HIGHLIGHT) {
                            let under = (*c as u32 * a + 255 * (255 - a)) / 255;
                            *c = (under * tint as u32 / 255) as u8;
                        }
                        p[3] = 255;
                    }
                }
            }
            Mark::Arrow { from, to } => arrow(canvas, from, to),
            Mark::Crop(_) => {}
        }
    }
}

/// The arrow's line width on a picture `w` by `h`.
pub fn arrow_width(w: u32, h: u32) -> f32 {
    (w.min(h) as f32 * 0.008).max(3.)
}

/// The three points of an arrow's head at `to`, coming from `from`, for a
/// line `width` wide (in the units the points are in).
pub fn arrow_head(from: (f32, f32), to: (f32, f32), width: f32) -> [(f32, f32); 3] {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let len = (dx * dx + dy * dy).sqrt().max(f32::EPSILON);
    let (ux, uy) = (dx / len, dy / len);
    let size = (width * 4.5).min(len * 0.6).max(width * 1.5);
    let back = (to.0 - ux * size, to.1 - uy * size);
    let half = size * 0.55;
    [
        to,
        (back.0 - uy * half, back.1 + ux * half),
        (back.0 + uy * half, back.1 - ux * half),
    ]
}

/// Draws an arrow (anti-aliased) over `canvas`, from fractions `from` to
/// `to`: drawn on a layer the size of its bounds, then laid over.
fn arrow(canvas: &mut RgbaImage, from: (f32, f32), to: (f32, f32)) {
    use resvg::tiny_skia::{
        Color, FillRule, LineCap, Paint, PathBuilder, Pixmap, Stroke, Transform,
    };
    let (w, h) = canvas.dimensions();
    let width = arrow_width(w, h);
    let from = (from.0 * w as f32, from.1 * h as f32);
    let to = (to.0 * w as f32, to.1 * h as f32);
    let head = arrow_head(from, to, width);
    let pad = width * 6.;
    let left = (from.0.min(to.0) - pad).floor().max(0.);
    let top = (from.1.min(to.1) - pad).floor().max(0.);
    let right = (from.0.max(to.0) + pad).ceil().min(w as f32);
    let bottom = (from.1.max(to.1) + pad).ceil().min(h as f32);
    if right <= left || bottom <= top {
        return;
    }
    let Some(mut layer) = Pixmap::new((right - left) as u32, (bottom - top) as u32) else {
        return;
    };
    let mut paint = Paint::default();
    paint.set_color(Color::from_rgba8(ARROW[0], ARROW[1], ARROW[2], 255));
    paint.anti_alias = true;
    let shift = Transform::from_translate(-left, -top);
    // The line stops inside the head, so its round end doesn't poke out.
    let base = ((head[1].0 + head[2].0) / 2., (head[1].1 + head[2].1) / 2.);
    let end = (
        base.0 + (to.0 - base.0) * 0.3,
        base.1 + (to.1 - base.1) * 0.3,
    );
    let mut line = PathBuilder::new();
    line.move_to(from.0, from.1);
    line.line_to(end.0, end.1);
    if let Some(path) = line.finish() {
        let stroke = Stroke {
            width,
            line_cap: LineCap::Round,
            ..Stroke::default()
        };
        layer.stroke_path(&path, &paint, &stroke, shift, None);
    }
    let mut tip = PathBuilder::new();
    tip.move_to(head[0].0, head[0].1);
    tip.line_to(head[1].0, head[1].1);
    tip.line_to(head[2].0, head[2].1);
    tip.close();
    if let Some(path) = tip.finish() {
        layer.fill_path(&path, &paint, FillRule::Winding, shift, None);
    }
    let (left, top) = (left as u32, top as u32);
    for (i, px) in layer.pixels().iter().enumerate() {
        let a = px.alpha() as u32;
        if a == 0 {
            continue;
        }
        let x = left + (i as u32 % layer.width());
        let y = top + (i as u32 / layer.width());
        let under = canvas.get_pixel_mut(x, y);
        // The layer is premultiplied: source over.
        let src = [px.red(), px.green(), px.blue()];
        for c in 0..3 {
            under[c] = (src[c] as u32 + under[c] as u32 * (255 - a) / 255).min(255) as u8;
        }
        under[3] = (a + under[3] as u32 * (255 - a) / 255).min(255) as u8;
    }
}

/// `canvas` as a new file in (or near) `format`.
fn encode(canvas: RgbaImage, format: ImageFormat) -> Result<Edited> {
    let mut out = Vec::new();
    let opaque = canvas.pixels().all(|p| p[3] == 255);
    let extension = match format {
        ImageFormat::Jpeg => {
            let rgb = DynamicImage::ImageRgba8(canvas).to_rgb8();
            let encoder =
                image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, JPEG_QUALITY);
            rgb.write_with_encoder(encoder)?;
            "jpg"
        }
        ImageFormat::WebP => {
            let encoder = image::codecs::webp::WebPEncoder::new_lossless(&mut out);
            if opaque {
                DynamicImage::ImageRgba8(canvas)
                    .to_rgb8()
                    .write_with_encoder(encoder)?;
            } else {
                canvas.write_with_encoder(encoder)?;
            }
            "webp"
        }
        _ => {
            let encoder = image::codecs::png::PngEncoder::new_with_quality(
                &mut out,
                image::codecs::png::CompressionType::Default,
                image::codecs::png::FilterType::Adaptive,
            );
            if opaque {
                DynamicImage::ImageRgba8(canvas)
                    .to_rgb8()
                    .write_with_encoder(encoder)?;
            } else {
                canvas.write_with_encoder(encoder)?;
            }
            "png"
        }
    };
    Ok(Edited {
        bytes: out,
        extension,
    })
}

/// `bytes` without its metadata (see the module's comment), or `None`
/// when it has none to take out or isn't a JPEG, PNG or WebP.
pub fn strip_details(bytes: &[u8]) -> Option<Vec<u8>> {
    let out = if bytes.starts_with(&[0xFF, 0xD8]) {
        if turned(bytes) {
            let (picture, _) = open(bytes).ok()?;
            let mut out = Vec::new();
            let encoder =
                image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, JPEG_QUALITY);
            picture.to_rgb8().write_with_encoder(encoder).ok()?;
            return Some(out);
        }
        strip_jpeg(bytes)?
    } else if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        strip_png(bytes)?
    } else if bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        strip_webp(bytes)?
    } else {
        return None;
    };
    (out.len() < bytes.len()).then_some(out)
}

/// Whether a JPEG's EXIF turns or flips it.
fn turned(bytes: &[u8]) -> bool {
    use image::ImageDecoder as _;
    image::codecs::jpeg::JpegDecoder::new(std::io::Cursor::new(bytes))
        .ok()
        .and_then(|mut d| d.orientation().ok())
        .is_some_and(|o| o != image::metadata::Orientation::NoTransforms)
}

/// A JPEG's segments but its metadata, up to its end: APP1 (EXIF, XMP),
/// APP3–APP13 (IPTC among them), APP15, comments, an APP2 that isn't a
/// colour profile (the pictures MPF lists after the end go too).
fn strip_jpeg(bytes: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(bytes.len());
    out.extend_from_slice(&bytes[..2]);
    let mut at = 2;
    loop {
        // Fill bytes before a marker.
        while bytes.get(at) == Some(&0xFF) && bytes.get(at + 1) == Some(&0xFF) {
            at += 1;
        }
        if bytes.get(at) != Some(&0xFF) {
            return None;
        }
        let marker = *bytes.get(at + 1)?;
        match marker {
            0xD9 => {
                out.extend_from_slice(&[0xFF, 0xD9]);
                return Some(out);
            }
            0x01 | 0xD0..=0xD7 => {
                out.extend_from_slice(&bytes[at..at + 2]);
                at += 2;
                continue;
            }
            _ => {}
        }
        let len = u16::from_be_bytes([*bytes.get(at + 2)?, *bytes.get(at + 3)?]) as usize;
        if len < 2 {
            return None;
        }
        let end = at.checked_add(2 + len)?;
        let segment = bytes.get(at..end)?;
        let payload = &segment[4..];
        let dropped = match marker {
            0xE1 | 0xE3..=0xED | 0xEF | 0xFE => true,
            0xE2 => !payload.starts_with(b"ICC_PROFILE\0"),
            _ => false,
        };
        if !dropped {
            out.extend_from_slice(segment);
        }
        at = end;
        if marker == 0xDA {
            // The scan's data, to the next marker that isn't a stuffed
            // byte or a restart.
            let start = at;
            loop {
                let ff = at + memchr::memchr(0xFF, bytes.get(at..)?)?;
                match bytes.get(ff + 1)? {
                    0x00 | 0xD0..=0xD7 => at = ff + 2,
                    0xFF => at = ff + 1,
                    _ => {
                        out.extend_from_slice(&bytes[start..ff]);
                        at = ff;
                        break;
                    }
                }
            }
        }
    }
}

/// A PNG's chunks but its text, EXIF and time, up to IEND.
fn strip_png(bytes: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(bytes.len());
    out.extend_from_slice(&bytes[..8]);
    let mut at = 8;
    loop {
        let len = u32::from_be_bytes(bytes.get(at..at + 4)?.try_into().ok()?) as usize;
        let kind = bytes.get(at + 4..at + 8)?;
        let end = at.checked_add(12)?.checked_add(len)?;
        let chunk = bytes.get(at..end)?;
        if !matches!(kind, b"eXIf" | b"tEXt" | b"zTXt" | b"iTXt" | b"tIME") {
            out.extend_from_slice(chunk);
        }
        if kind == b"IEND" {
            return Some(out);
        }
        at = end;
    }
}

/// A WebP's chunks but EXIF and XMP, their flags cleared.
fn strip_webp(bytes: &[u8]) -> Option<Vec<u8>> {
    let mut chunks = Vec::with_capacity(bytes.len());
    let mut at = 12;
    while at + 8 <= bytes.len() {
        let kind = &bytes[at..at + 4];
        let len = u32::from_le_bytes(bytes[at + 4..at + 8].try_into().ok()?) as usize;
        let end = at.checked_add(8)?.checked_add(len)?;
        let padded = end.checked_add(len % 2)?.min(bytes.len());
        let chunk = bytes.get(at..padded)?;
        match kind {
            b"EXIF" | b"XMP " => {}
            b"VP8X" => {
                let mut chunk = chunk.to_vec();
                // The flags: ICC, alpha, EXIF (8), XMP (4), animation.
                if let Some(flags) = chunk.get_mut(8) {
                    *flags &= !(0x08 | 0x04);
                }
                chunks.extend_from_slice(&chunk);
            }
            _ => chunks.extend_from_slice(chunk),
        }
        at = padded;
    }
    let size = u32::try_from(chunks.len() + 4).ok()?;
    let mut out = Vec::with_capacity(chunks.len() + 12);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&size.to_le_bytes());
    out.extend_from_slice(b"WEBP");
    out.extend_from_slice(&chunks);
    Some(out)
}

#[cfg(test)]
#[path = "image_edit_tests.rs"]
mod tests;
