//! An anyrender scene that writes PDF (with krilla): what Blitz paints of
//! an email becomes vector paths, text in the email's own fonts (embedded,
//! subset, and mapped back to characters so the PDF's text can be copied
//! and searched) and images, rather than pixels.
//!
//! Coordinates arrive in the document's CSS pixels; the page's transform
//! (pushed first, popped last) maps them to the page. Each command's own
//! transform is applied to its geometry, so clips, which krilla keeps until
//! popped, need no transform of their own on the stack.
use anyrender::{
    AntiAliasing, BoxShadowGeometry, BoxShadowKind, Glyph, MaskMode, NonUniformRoundedRect,
    NormalizedCoord, Paint, PaintRef, PaintScene, RenderContext,
};
use krilla::color::rgb;
use krilla::geom::{Path, PathBuilder, Size, Transform};
use krilla::num::NormalizedF32;
use krilla::paint::{
    Fill, FillRule, LinearGradient, RadialGradient, SpreadMethod, Stop, Stroke, StrokeDash,
    SweepGradient,
};
use krilla::surface::Surface;
use kurbo::{Affine, PathEl, Rect, Shape};
use peniko::{BlendMode, Color, Extend, FontData, ImageBrushRef, StyleRef};
use std::collections::HashMap;
use std::sync::Arc;

/// Fonts and images already given to the PDF, by their data's identity, so
/// each is embedded once however often it's drawn.
#[derive(Default)]
pub(super) struct Resources {
    fonts: HashMap<(u64, u32, Vec<NormalizedCoord>), Option<PdfFont>>,
    images: HashMap<u64, Option<krilla::image::Image>>,
    /// Drawn for PDF/A: images aren't interpolated, a glyph no font has
    /// (`.notdef`) is drawn as the box it shows rather than embedded, and
    /// text in a font whose license forbids embedding as outlines.
    archival: bool,
    /// How many glyphs were drawn as outlines (not searchable) for that.
    outlined: usize,
}

impl Resources {
    /// Resources for a PDF/A document (see `archival`).
    pub(super) fn archival() -> Self {
        Self {
            archival: true,
            ..Self::default()
        }
    }

    /// How many glyphs were drawn as outlines, their text not searchable:
    /// their font's license forbids embedding it in an archival PDF.
    pub(super) fn outlined(&self) -> usize {
        self.outlined
    }
}

/// A font as the PDF has it, and the characters its glyphs stand for:
/// one each (`chars`), or several for ligatures the character map doesn't
/// name (`ligatures`).
#[derive(Clone)]
struct PdfFont {
    font: krilla::text::Font,
    chars: Arc<HashMap<u32, char>>,
    ligatures: Arc<HashMap<u32, Box<str>>>,
    /// Its license allows embedding for printing and viewing only where
    /// its owner agrees ("Restricted License embedding", OpenType's
    /// fsType 2), which PDF/A takes as not at all.
    restricted: bool,
    /// Its data, for drawing its glyphs as outlines.
    data: FontData,
}

/// Whether `c` is in one of Unicode's Private Use Areas, whose meaning
/// is each font's own.
fn private_use(c: char) -> bool {
    matches!(c, '\u{E000}'..='\u{F8FF}' | '\u{F0000}'..='\u{FFFFD}' | '\u{100000}'..='\u{10FFFD}')
}

/// The most substitutions read from a font for `substituted_text`: a
/// font (an email's own web font among them) can't make that take long.
const MOST_SUBSTITUTIONS: usize = 200_000;
/// The most lookups read from a font's substitutions.
const MOST_LOOKUPS: usize = 4096;

/// Characters for glyphs the character map doesn't name: those OpenType's
/// substitutions put in place of glyphs it does (contextual and stylistic
/// alternates, case-sensitive punctuation, figures' and small capitals'
/// forms) stand for the same character, and ligatures for their
/// components' characters. So text shaped with them is searched and
/// copied as it reads (a colon between figures, "(" before one), rather
/// than left out of the PDF's text.
fn substituted_text(
    font: &skrifa::FontRef,
    chars: &mut HashMap<u32, char>,
    ligatures: &mut HashMap<u32, Box<str>>,
) {
    use skrifa::raw::TableProvider as _;
    use skrifa::raw::tables::gsub::{
        AlternateSubst, LigatureSubst, SingleSubst, SubstitutionSubtables,
    };
    let Ok(gsub) = font.gsub() else {
        return;
    };
    let Ok(list) = gsub.lookup_list() else {
        return;
    };
    let mut budget = MOST_SUBSTITUTIONS;
    // A substitution's glyph may itself be substituted by a later lookup:
    // a few passes follow such chains.
    for _ in 0..3 {
        let mut changed = false;
        // `to` stands for what `from` does, if it has nothing of its own.
        fn single(from: u32, to: u32, chars: &mut HashMap<u32, char>) -> bool {
            if !chars.contains_key(&to)
                && let Some(c) = chars.get(&from).copied()
            {
                chars.insert(to, c);
                return true;
            }
            false
        }
        for lookup in list.lookups().iter().take(MOST_LOOKUPS).flatten() {
            let Ok(subtables) = lookup.subtables() else {
                continue;
            };
            match subtables {
                SubstitutionSubtables::Single(tables) => {
                    for table in tables.iter().flatten() {
                        match table {
                            SingleSubst::Format1(t) => {
                                let Ok(coverage) = t.coverage() else {
                                    continue;
                                };
                                let delta = i32::from(t.delta_glyph_id());
                                for g in coverage.iter() {
                                    budget = budget.saturating_sub(1);
                                    if budget == 0 {
                                        return;
                                    }
                                    let from = g.to_u32();
                                    let to = (from as i32 + delta).rem_euclid(65536) as u32;
                                    changed |= single(from, to, chars);
                                }
                            }
                            SingleSubst::Format2(t) => {
                                let Ok(coverage) = t.coverage() else {
                                    continue;
                                };
                                for (g, to) in coverage.iter().zip(t.substitute_glyph_ids()) {
                                    budget = budget.saturating_sub(1);
                                    if budget == 0 {
                                        return;
                                    }
                                    changed |= single(g.to_u32(), to.get().to_u32(), chars);
                                }
                            }
                            // Formats 3 and 4 (and the others' format 2) are
                            // for fonts past 65,536 glyphs: left out.
                            _ => {}
                        }
                    }
                }
                SubstitutionSubtables::Alternate(tables) => {
                    for table in tables.iter().flatten() {
                        let AlternateSubst::Format1(table) = table else {
                            continue;
                        };
                        let Ok(coverage) = table.coverage() else {
                            continue;
                        };
                        for (g, set) in coverage.iter().zip(table.alternate_sets().iter()) {
                            let Ok(set) = set else {
                                continue;
                            };
                            for to in set.alternate_glyph_ids() {
                                budget = budget.saturating_sub(1);
                                if budget == 0 {
                                    return;
                                }
                                changed |= single(g.to_u32(), to.get().to_u32(), chars);
                            }
                        }
                    }
                }
                SubstitutionSubtables::Ligature(tables) => {
                    for table in tables.iter().flatten() {
                        let LigatureSubst::Format1(table) = table else {
                            continue;
                        };
                        let Ok(coverage) = table.coverage() else {
                            continue;
                        };
                        for (g, set) in coverage.iter().zip(table.ligature_sets().iter()) {
                            let Ok(set) = set else {
                                continue;
                            };
                            for ligature in set.ligatures().iter().flatten() {
                                budget = budget.saturating_sub(1);
                                if budget == 0 {
                                    return;
                                }
                                let glyph = ligature.ligature_glyph().to_u32();
                                if chars.contains_key(&glyph) || ligatures.contains_key(&glyph) {
                                    continue;
                                }
                                let components = ligature.component_glyph_ids();
                                // Ligatures of a few characters, each named.
                                if components.len() > 8 {
                                    continue;
                                }
                                let text: Option<String> = std::iter::once(g.to_u32())
                                    .chain(components.iter().map(|c| c.get().to_u32()))
                                    .map(|c| chars.get(&c).copied())
                                    .collect();
                                if let Some(text) = text {
                                    ligatures.insert(glyph, text.into_boxed_str());
                                    changed = true;
                                }
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        if !changed {
            break;
        }
    }
}

impl Resources {
    fn font(&mut self, data: &FontData, coords: &[NormalizedCoord]) -> Option<PdfFont> {
        let key = (data.data.id(), data.index, coords.to_vec());
        self.fonts
            .entry(key)
            .or_insert_with(|| {
                let bytes: Arc<dyn AsRef<[u8]> + Send + Sync> = Arc::new(data.data.clone());
                let font_ref = skrifa::FontRef::from_index(data.data.as_ref(), data.index).ok()?;
                // The lowest character for each glyph.
                // Characters of the Private Use Areas only where nothing
                // else names the glyph: fonts give their alternates such
                // codes (U+E081 for a capital-height "("), which search
                // can't find, besides the substitution that gives them
                // their character.
                let mut chars = HashMap::new();
                let mut private = HashMap::new();
                for (code, glyph) in skrifa::MetadataProvider::charmap(&font_ref).mappings() {
                    if let Some(c) = char::from_u32(code) {
                        let map = if private_use(c) {
                            &mut private
                        } else {
                            &mut chars
                        };
                        map.entry(glyph.to_u32()).or_insert(c);
                    }
                }
                let mut ligatures = HashMap::new();
                substituted_text(&font_ref, &mut chars, &mut ligatures);
                let restricted = {
                    use skrifa::raw::TableProvider as _;
                    font_ref.os2().is_ok_and(|os2| os2.fs_type() & 0xF == 2)
                };
                for (glyph, c) in private {
                    if !ligatures.contains_key(&glyph) {
                        chars.entry(glyph).or_insert(c);
                    }
                }
                let font = if coords.iter().any(|c| *c != 0) {
                    // Normalized coordinates back to the axes' own values.
                    let axes = skrifa::MetadataProvider::axes(&font_ref);
                    let settings: Vec<(krilla::text::Tag, f32)> = axes
                        .iter()
                        .zip(coords)
                        .map(|(axis, &n)| {
                            let n = n as f32 / 16384.;
                            let value = if n < 0. {
                                axis.default_value() + n * (axis.default_value() - axis.min_value())
                            } else {
                                axis.default_value() + n * (axis.max_value() - axis.default_value())
                            };
                            (krilla::text::Tag::new(&axis.tag().to_be_bytes()), value)
                        })
                        .collect();
                    krilla::text::Font::new_variable(bytes.into(), data.index, &settings)?
                } else {
                    krilla::text::Font::new(bytes.into(), data.index)?
                };
                Some(PdfFont {
                    font,
                    chars: Arc::new(chars),
                    ligatures: Arc::new(ligatures),
                    restricted,
                    data: data.clone(),
                })
            })
            .clone()
    }

    fn image(&mut self, image: &peniko::ImageData) -> Option<krilla::image::Image> {
        // PDF/A forbids asking viewers to smooth images.
        let interpolate = !self.archival;
        self.images
            .entry(image.data.id())
            .or_insert_with(|| pdf_image(image, interpolate))
            .clone()
    }
}

/// An image for the PDF: photographs (opaque, and not small) as JPEG,
/// smoothed by viewers where `interpolate`; the rest losslessly with
/// their transparency.
fn pdf_image(image: &peniko::ImageData, interpolate: bool) -> Option<krilla::image::Image> {
    let (w, h) = (image.width, image.height);
    let bytes = image.data.as_ref();
    if w == 0 || h == 0 || bytes.len() < (w as usize) * (h as usize) * 4 {
        return None;
    }
    let pixels = bytes[..(w as usize) * (h as usize) * 4].as_chunks::<4>().0;
    let bgra = image.format == peniko::ImageFormat::Bgra8;
    // Alpha is the fourth byte in either order; opaque pixels are the same
    // premultiplied or not. A photograph goes straight to RGB, without an
    // RGBA copy of it first.
    let opaque = pixels.iter().all(|p| p[3] == 255);
    if opaque && w as u64 * h as u64 >= 128 * 128 {
        let rgb: Vec<u8> = pixels
            .iter()
            .flat_map(|p| {
                if bgra {
                    [p[2], p[1], p[0]]
                } else {
                    [p[0], p[1], p[2]]
                }
            })
            .collect();
        let mut jpeg = Vec::new();
        let encoded = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 88).encode(
            &rgb,
            w,
            h,
            image::ExtendedColorType::Rgb8,
        );
        drop(rgb);
        if encoded.is_ok()
            && let Ok(img) = krilla::image::Image::from_jpeg(jpeg.into(), interpolate)
        {
            return Some(img);
        }
    }
    let mut rgba = pixels.as_flattened().to_vec();
    for px in rgba.as_chunks_mut::<4>().0 {
        if bgra {
            px.swap(0, 2);
        }
        if image.alpha_type == peniko::ImageAlphaType::AlphaPremultiplied
            && px[3] > 0
            && px[3] < 255
        {
            let a = px[3] as u32;
            for c in &mut px[..3] {
                *c = ((*c as u32 * 255 + a / 2) / a).min(255) as u8;
            }
        }
    }
    Some(krilla::image::Image::from_rgba8(rgba, w, h))
}

/// The krilla transform of a kurbo one.
fn transform(a: Affine) -> Transform {
    let [sx, ky, kx, sy, tx, ty] = a.as_coeffs().map(|v| v as f32);
    Transform::from_row(sx, ky, kx, sy, tx, ty)
}

/// `shape` as a PDF path, through `a`.
fn path(shape: &impl Shape, a: Affine) -> Option<Path> {
    let mut b = PathBuilder::new();
    let p = |pt: kurbo::Point| {
        let pt = a * pt;
        (pt.x as f32, pt.y as f32)
    };
    for el in shape.path_elements(0.1) {
        match el {
            PathEl::MoveTo(a0) => {
                let (x, y) = p(a0);
                b.move_to(x, y)
            }
            PathEl::LineTo(a0) => {
                let (x, y) = p(a0);
                b.line_to(x, y)
            }
            PathEl::QuadTo(a0, a1) => {
                let ((x1, y1), (x, y)) = (p(a0), p(a1));
                b.quad_to(x1, y1, x, y)
            }
            PathEl::CurveTo(a0, a1, a2) => {
                let ((x1, y1), (x2, y2), (x, y)) = (p(a0), p(a1), p(a2));
                b.cubic_to(x1, y1, x2, y2, x, y)
            }
            PathEl::ClosePath => b.close(),
        }
    }
    b.finish()
}

fn unit(v: f32) -> NormalizedF32 {
    NormalizedF32::new(v.clamp(0., 1.)).unwrap_or(NormalizedF32::ONE)
}

/// A color as the PDF's RGB, and its opacity.
fn color(c: Color) -> (rgb::Color, f32) {
    let [r, g, b, a] = c.to_rgba8().to_u8_array();
    (rgb::Color::new(r, g, b), a as f32 / 255.)
}

fn spread(extend: Extend) -> SpreadMethod {
    match extend {
        Extend::Pad => SpreadMethod::Pad,
        Extend::Repeat => SpreadMethod::Repeat,
        Extend::Reflect => SpreadMethod::Reflect,
    }
}

/// A brush as a PDF paint and its opacity; images aren't paints here (they
/// are drawn), nor are custom paints, which nothing in an email makes.
fn paint(
    brush: &PaintRef<'_>,
    brush_transform: Option<Affine>,
    alpha: f32,
) -> Option<(krilla::paint::Paint, f32)> {
    match brush {
        Paint::Solid(c) => {
            let (c, a) = color(*c);
            Some((c.into(), a * alpha))
        }
        Paint::Gradient(g) => {
            let stops: Vec<Stop> = g
                .stops
                .iter()
                .map(|s| {
                    let (c, a) = color(s.color.to_alpha_color::<peniko::color::Srgb>());
                    Stop {
                        offset: unit(s.offset),
                        color: c.into(),
                        opacity: unit(a),
                    }
                })
                .collect();
            let t = transform(brush_transform.unwrap_or(Affine::IDENTITY));
            let paint: krilla::paint::Paint = match &g.kind {
                peniko::GradientKind::Linear(l) => LinearGradient {
                    x1: l.start.x as f32,
                    y1: l.start.y as f32,
                    x2: l.end.x as f32,
                    y2: l.end.y as f32,
                    transform: t,
                    spread_method: spread(g.extend),
                    stops,
                    anti_alias: true,
                }
                .into(),
                peniko::GradientKind::Radial(r) => RadialGradient {
                    fx: r.start_center.x as f32,
                    fy: r.start_center.y as f32,
                    fr: r.start_radius,
                    cx: r.end_center.x as f32,
                    cy: r.end_center.y as f32,
                    cr: r.end_radius,
                    transform: t,
                    spread_method: spread(g.extend),
                    stops,
                    anti_alias: true,
                }
                .into(),
                peniko::GradientKind::Sweep(s) => SweepGradient {
                    cx: s.center.x as f32,
                    cy: s.center.y as f32,
                    start_angle: s.start_angle.to_degrees(),
                    end_angle: s.end_angle.to_degrees(),
                    transform: t,
                    spread_method: spread(g.extend),
                    stops,
                    anti_alias: true,
                }
                .into(),
            };
            Some((paint, alpha))
        }
        _ => None,
    }
}

fn fill_rule(f: peniko::Fill) -> FillRule {
    match f {
        peniko::Fill::NonZero => FillRule::NonZero,
        peniko::Fill::EvenOdd => FillRule::EvenOdd,
    }
}

fn pdf_stroke(s: &kurbo::Stroke, paint: krilla::paint::Paint, opacity: f32) -> Stroke {
    use krilla::paint::{LineCap, LineJoin};
    Stroke {
        paint,
        width: s.width as f32,
        miter_limit: s.miter_limit as f32,
        line_cap: match s.start_cap {
            kurbo::Cap::Butt => LineCap::Butt,
            kurbo::Cap::Square => LineCap::Square,
            kurbo::Cap::Round => LineCap::Round,
        },
        line_join: match s.join {
            kurbo::Join::Bevel => LineJoin::Bevel,
            kurbo::Join::Miter => LineJoin::Miter,
            kurbo::Join::Round => LineJoin::Round,
        },
        opacity: unit(opacity),
        dash: (!s.dash_pattern.is_empty()).then(|| StrokeDash {
            array: s.dash_pattern.iter().map(|d| *d as f32).collect(),
            offset: s.dash_offset as f32,
        }),
    }
}

fn blend(mode: BlendMode) -> krilla::blend::BlendMode {
    use krilla::blend::BlendMode as B;
    use peniko::Mix;
    match mode.mix {
        Mix::Multiply => B::Multiply,
        Mix::Screen => B::Screen,
        Mix::Overlay => B::Overlay,
        Mix::Darken => B::Darken,
        Mix::Lighten => B::Lighten,
        Mix::ColorDodge => B::ColorDodge,
        Mix::ColorBurn => B::ColorBurn,
        Mix::HardLight => B::HardLight,
        Mix::SoftLight => B::SoftLight,
        Mix::Difference => B::Difference,
        Mix::Exclusion => B::Exclusion,
        Mix::Hue => B::Hue,
        Mix::Saturation => B::Saturation,
        Mix::Color => B::Color,
        Mix::Luminosity => B::Luminosity,
        _ => B::Normal,
    }
}

/// A glyph placed by krilla: its id, advance and offset (in ems), and the
/// characters it stands for in the run's text.
struct Placed {
    id: u32,
    range: std::ops::Range<usize>,
    advance: f32,
    y_offset: f32,
}
impl krilla::text::Glyph for Placed {
    fn glyph_id(&self) -> krilla::text::GlyphId {
        krilla::text::GlyphId::new(self.id)
    }
    fn text_range(&self) -> std::ops::Range<usize> {
        self.range.clone()
    }
    fn x_advance(&self, size: f32) -> f32 {
        self.advance * size
    }
    fn x_offset(&self, _: f32) -> f32 {
        0.
    }
    fn y_offset(&self, size: f32) -> f32 {
        self.y_offset * size
    }
    fn y_advance(&self, _: f32) -> f32 {
        0.
    }
    fn location(&self) -> Option<krilla::surface::Location> {
        None
    }
}

/// One page's surface, taking Blitz's painting.
pub(super) struct PdfScene<'s, 'p> {
    pub(super) surface: &'s mut Surface<'p>,
    pub(super) resources: &'s mut Resources,
    /// How many of krilla's pushes each open layer made.
    layers: Vec<usize>,
    /// Which open layers are mask layers. PDF masks aren't drawn: their
    /// content is left out, and the clip that bounds them kept.
    masks: Vec<bool>,
}

impl<'s, 'p> PdfScene<'s, 'p> {
    pub(super) fn new(surface: &'s mut Surface<'p>, resources: &'s mut Resources) -> Self {
        Self {
            surface,
            resources,
            layers: Vec::new(),
            masks: Vec::new(),
        }
    }

    /// Whether drawing is inside a mask layer, so left out.
    fn masked(&self) -> bool {
        self.masks.iter().any(|m| *m)
    }

    /// Pops what layers left open.
    pub(super) fn finish(mut self) {
        while self.layers.pop().is_some_and(|n| {
            for _ in 0..n {
                self.surface.pop();
            }
            true
        }) {}
    }

    /// Draws `glyphs` of `font` as filled (or stroked) outlines rather
    /// than text, in `run`'s space.
    #[allow(clippy::too_many_arguments)]
    fn outline_glyphs(
        &mut self,
        font: &FontData,
        font_size: f32,
        coords: &[NormalizedCoord],
        glyphs: &[Glyph],
        run: Affine,
        style: StyleRef<'_>,
        paint: krilla::paint::Paint,
        opacity: f32,
    ) {
        use skrifa::MetadataProvider as _;
        use skrifa::outline::{DrawSettings, OutlinePen};
        /// Collects an outline, y down, placed at a glyph's origin.
        struct Pen<'a> {
            path: &'a mut kurbo::BezPath,
            x: f64,
            y: f64,
        }
        impl Pen<'_> {
            fn at(&self, x: f32, y: f32) -> kurbo::Point {
                kurbo::Point::new(self.x + x as f64, self.y - y as f64)
            }
        }
        impl OutlinePen for Pen<'_> {
            fn move_to(&mut self, x: f32, y: f32) {
                let p = self.at(x, y);
                self.path.move_to(p);
            }
            fn line_to(&mut self, x: f32, y: f32) {
                let p = self.at(x, y);
                self.path.line_to(p);
            }
            fn quad_to(&mut self, cx0: f32, cy0: f32, x: f32, y: f32) {
                let (c, p) = (self.at(cx0, cy0), self.at(x, y));
                self.path.quad_to(c, p);
            }
            fn curve_to(&mut self, cx0: f32, cy0: f32, cx1: f32, cy1: f32, x: f32, y: f32) {
                let (c0, c1, p) = (self.at(cx0, cy0), self.at(cx1, cy1), self.at(x, y));
                self.path.curve_to(c0, c1, p);
            }
            fn close(&mut self) {
                self.path.close_path();
            }
        }
        let Ok(font_ref) = skrifa::FontRef::from_index(font.data.as_ref(), font.index) else {
            return;
        };
        let location: Vec<skrifa::instance::NormalizedCoord> = coords
            .iter()
            .map(|c| skrifa::instance::NormalizedCoord::from_bits(*c))
            .collect();
        let outlines = font_ref.outline_glyphs();
        let mut shape = kurbo::BezPath::new();
        for g in glyphs {
            let Some(outline) = outlines.get(skrifa::GlyphId::new(g.id)) else {
                continue;
            };
            let settings = DrawSettings::unhinted(
                skrifa::instance::Size::new(font_size),
                skrifa::instance::LocationRef::new(&location),
            );
            let mut pen = Pen {
                path: &mut shape,
                x: g.x as f64,
                y: g.y as f64,
            };
            let _ = outline.draw(settings, &mut pen);
        }
        let Some(p) = path(&shape, run) else {
            return;
        };
        match style {
            StyleRef::Fill(_) => {
                self.surface.set_stroke(None);
                self.surface.set_fill(Some(Fill {
                    paint,
                    opacity: unit(opacity),
                    rule: FillRule::NonZero,
                }));
            }
            StyleRef::Stroke(s) => {
                self.surface.set_fill(None);
                self.surface.set_stroke(Some(pdf_stroke(s, paint, opacity)));
            }
        }
        self.surface.draw_path(&p);
        self.surface.set_fill(None);
        self.surface.set_stroke(None);
    }

    fn draw_image(
        &mut self,
        image: ImageBrushRef<'_>,
        transform: Affine,
        brush_transform: Option<Affine>,
        shape: &impl Shape,
    ) {
        let data = image.image;
        let Some(pdf) = self.resources.image(data) else {
            return;
        };
        let Some(clip) = path(shape, transform) else {
            return;
        };
        let Some(size) = Size::from_wh(data.width as f32, data.height as f32) else {
            return;
        };
        self.surface.push_clip_path(&clip, &FillRule::NonZero);
        let alpha = image.sampler.alpha;
        if alpha < 1. {
            self.surface.push_opacity(unit(alpha));
        }
        let base = transform * brush_transform.unwrap_or(Affine::IDENTITY);
        // Repeated backgrounds: a tile for each place the shape shows.
        let tiled = image.sampler.x_extend != Extend::Pad || image.sampler.y_extend != Extend::Pad;
        let mut offsets = vec![(0., 0.)];
        if tiled && let Some(inverse) = Some(base.inverse()) {
            let area = (inverse * shape.bounding_box().to_path(0.1)).bounding_box();
            let (w, h) = (data.width as f64, data.height as f64);
            let xs: Vec<f64> = if image.sampler.x_extend != Extend::Pad {
                let first = (area.x0 / w).floor() as i64;
                let last = (area.x1 / w).ceil() as i64;
                (first..last).take(400).map(|i| i as f64 * w).collect()
            } else {
                vec![0.]
            };
            let ys: Vec<f64> = if image.sampler.y_extend != Extend::Pad {
                let first = (area.y0 / h).floor() as i64;
                let last = (area.y1 / h).ceil() as i64;
                (first..last).take(400).map(|i| i as f64 * h).collect()
            } else {
                vec![0.]
            };
            offsets = ys
                .iter()
                .flat_map(|y| xs.iter().map(move |x| (*x, *y)))
                .take(2000)
                .collect();
        }
        for (x, y) in offsets {
            self.surface
                .push_transform(&transform_of(base * Affine::translate((x, y))));
            self.surface.draw_image(pdf.clone(), size);
            self.surface.pop();
        }
        if alpha < 1. {
            self.surface.pop();
        }
        self.surface.pop();
    }
}

fn transform_of(a: Affine) -> Transform {
    transform(a)
}

impl RenderContext for PdfScene<'_, '_> {}

impl PaintScene for PdfScene<'_, '_> {
    fn reset(&mut self) {}

    fn push_layer(
        &mut self,
        fill: peniko::Fill,
        blend_mode: impl Into<BlendMode>,
        alpha: f32,
        transform: Affine,
        clip: &impl Shape,
        _filter: Option<Arc<anyrender::Filter>>,
        _backdrop_filter: Option<Arc<anyrender::Filter>>,
    ) {
        let mut pushed = 0;
        if let Some(clip) = path(clip, transform) {
            self.surface.push_clip_path(&clip, &fill_rule(fill));
            pushed += 1;
        }
        let mode = blend(blend_mode.into());
        if mode != krilla::blend::BlendMode::Normal {
            self.surface.push_blend_mode(mode);
            pushed += 1;
        }
        if alpha < 1. {
            self.surface.push_opacity(unit(alpha));
            pushed += 1;
        }
        self.layers.push(pushed);
        self.masks.push(false);
    }

    fn push_mask_layer(
        &mut self,
        fill: peniko::Fill,
        _mode: MaskMode,
        transform: Affine,
        clip: &impl Shape,
    ) {
        self.push_clip_layer(fill, transform, clip);
        if let Some(mask) = self.masks.last_mut() {
            *mask = true;
        }
    }

    fn push_clip_layer(&mut self, fill: peniko::Fill, transform: Affine, clip: &impl Shape) {
        let pushed = match path(clip, transform) {
            Some(clip) => {
                self.surface.push_clip_path(&clip, &fill_rule(fill));
                1
            }
            // An empty clip shows nothing: clipped to nothing.
            None => match path(&Rect::new(0., 0., 0.001, 0.001), Affine::IDENTITY) {
                Some(nothing) => {
                    self.surface.push_clip_path(&nothing, &FillRule::NonZero);
                    1
                }
                None => 0,
            },
        };
        self.layers.push(pushed);
        self.masks.push(false);
    }

    fn pop_layer(&mut self) {
        self.masks.pop();
        if let Some(n) = self.layers.pop() {
            for _ in 0..n {
                self.surface.pop();
            }
        }
    }

    fn stroke<'a>(
        &mut self,
        style: &kurbo::Stroke,
        transform: Affine,
        brush: impl Into<PaintRef<'a>>,
        brush_transform: Option<Affine>,
        shape: &impl Shape,
        _anti_aliasing: AntiAliasing,
    ) {
        if self.masked() {
            return;
        }
        let brush = brush.into();
        let Some((paint, opacity)) = paint(&brush, brush_transform, 1.) else {
            return;
        };
        let Some(p) = path(shape, Affine::IDENTITY) else {
            return;
        };
        self.surface.push_transform(&transform_of(transform));
        self.surface.set_fill(None);
        self.surface
            .set_stroke(Some(pdf_stroke(style, paint, opacity)));
        self.surface.draw_path(&p);
        self.surface.set_stroke(None);
        self.surface.pop();
    }

    fn fill<'a>(
        &mut self,
        style: peniko::Fill,
        transform: Affine,
        brush: impl Into<PaintRef<'a>>,
        brush_transform: Option<Affine>,
        shape: &impl Shape,
        _anti_aliasing: AntiAliasing,
    ) {
        if self.masked() {
            return;
        }
        let brush = brush.into();
        if let Paint::Image(image) = brush {
            self.draw_image(image, transform, brush_transform, shape);
            return;
        }
        let Some((paint, opacity)) = paint(&brush, brush_transform, 1.) else {
            return;
        };
        if opacity <= 0. {
            return;
        }
        let Some(p) = path(shape, Affine::IDENTITY) else {
            return;
        };
        self.surface.push_transform(&transform_of(transform));
        self.surface.set_stroke(None);
        self.surface.set_fill(Some(Fill {
            paint,
            opacity: unit(opacity),
            rule: fill_rule(style),
        }));
        self.surface.draw_path(&p);
        self.surface.set_fill(None);
        self.surface.pop();
    }

    fn draw_glyphs<'a, 's: 'a>(
        &'s mut self,
        font: &'a FontData,
        font_size: f32,
        _hint: anyrender::GlyphPixelSnap,
        normalized_coords: &'a [NormalizedCoord],
        embolden: kurbo::Vec2,
        style: impl Into<StyleRef<'a>>,
        brush: impl Into<PaintRef<'a>>,
        brush_alpha: f32,
        transform: Affine,
        glyph_transform: Option<Affine>,
        glyphs: impl Iterator<Item = Glyph> + Clone,
        _anti_aliasing: AntiAliasing,
    ) {
        if self.masked() {
            return;
        }
        let glyphs: Vec<Glyph> = glyphs.collect();
        let (Some(first), true) = (glyphs.first().copied(), font_size > 0.) else {
            return;
        };
        let Some(pdf_font) = self.resources.font(font, normalized_coords) else {
            return;
        };
        let brush = brush.into();
        let Some((paint, opacity)) = paint(&brush, None, brush_alpha) else {
            return;
        };
        if opacity <= 0. {
            return;
        }
        // A glyph transform (synthetic italics' skew) about the baseline.
        let origin = Affine::translate((first.x as f64, first.y as f64));
        let run = match glyph_transform {
            Some(g) => transform * origin * g * origin.inverse(),
            None => transform,
        };
        let style = style.into();
        let archival = self.resources.archival;
        // PDF/A: a font that may not be embedded is drawn as outlines.
        if archival && pdf_font.restricted {
            self.resources.outlined += glyphs.len();
            self.outline_glyphs(
                &pdf_font.data,
                font_size,
                normalized_coords,
                &glyphs,
                run,
                style,
                paint,
                opacity,
            );
            return;
        }
        // PDF/A: a glyph no font has (`.notdef`) is drawn as its box.
        let missing = |g: &Glyph| archival && g.id == 0;
        let shown: Vec<Glyph> = glyphs.iter().copied().filter(|g| !missing(g)).collect();
        for (i, g) in glyphs.iter().enumerate().filter(|(_, g)| missing(g)) {
            let width = glyphs
                .get(i + 1)
                .map(|n| n.x - g.x)
                .filter(|w| *w > font_size * 0.2)
                .unwrap_or(font_size * 0.6);
            let inset = font_size * 0.08;
            let rect = kurbo::Rect::new(
                (g.x + inset) as f64,
                (g.y - font_size * 0.72) as f64,
                (g.x + width - inset).max(g.x + inset * 2.) as f64,
                g.y as f64,
            );
            if let Some(p) = path(&rect, run) {
                let scale = run.determinant().abs().sqrt() as f32;
                self.surface.set_fill(None);
                self.surface.set_stroke(Some(Stroke {
                    paint: paint.clone(),
                    width: (font_size * 0.06 * scale).max(0.1),
                    opacity: unit(opacity),
                    ..Stroke::default()
                }));
                self.surface.draw_path(&p);
                self.surface.set_stroke(None);
            }
        }
        let Some(start) = shown.first().copied() else {
            return;
        };
        // The run's text, a character for each glyph that has one.
        let mut text = String::new();
        let mut placed = Vec::with_capacity(shown.len());
        for (i, g) in shown.iter().enumerate() {
            let at = text.len();
            if let Some(c) = pdf_font.chars.get(&g.id) {
                text.push(*c);
            } else if let Some(s) = pdf_font.ligatures.get(&g.id) {
                text.push_str(s);
            }
            let next_x = shown.get(i + 1).map(|n| n.x).unwrap_or(g.x);
            placed.push(Placed {
                id: g.id,
                range: at..text.len(),
                advance: (next_x - g.x) / font_size,
                y_offset: (start.y - g.y) / font_size,
            });
        }
        let bold = embolden.x.max(embolden.y) as f32;
        let fill = || Fill {
            paint: paint.clone(),
            opacity: unit(opacity),
            rule: FillRule::NonZero,
        };
        match style {
            StyleRef::Fill(_) => {
                self.surface.set_fill(Some(fill()));
                // Synthetic bold: an outline as wide as it's emboldened.
                self.surface.set_stroke((bold > 0.).then(|| Stroke {
                    paint: paint.clone(),
                    width: bold * 2.,
                    opacity: unit(opacity),
                    ..Stroke::default()
                }));
            }
            StyleRef::Stroke(s) => {
                self.surface.set_fill(None);
                self.surface
                    .set_stroke(Some(pdf_stroke(s, paint.clone(), opacity)));
            }
        }
        self.surface.push_transform(&transform_of(run));
        self.surface.draw_glyphs(
            krilla::geom::Point::from_xy(start.x, start.y),
            &placed,
            pdf_font.font.clone(),
            &text,
            font_size,
            false,
        );
        self.surface.pop();
        self.surface.set_fill(None);
        self.surface.set_stroke(None);
    }

    fn draw_box_shadow(
        &mut self,
        transform: Affine,
        box_shape: &NonUniformRoundedRect,
        offset: kurbo::Vec2,
        spread: f64,
        std_dev: f64,
        brush: Color,
        kind: BoxShadowKind,
    ) {
        if self.masked() {
            return;
        }
        // No blur in PDF: rings fading out over the blur's reach, each the
        // shadow spread further, clipped as the shadow is.
        let steps = if std_dev > 0.5 { 6 } else { 1 };
        let reach = std_dev * 2.;
        let ring = brush.multiply_alpha(1. / steps as f32);
        for i in 0..steps {
            let grow = reach * (1. - i as f64 / steps as f64);
            BoxShadowGeometry::new(box_shape, offset, spread + grow, 0., kind)
                .draw_unblurred(self, transform, ring);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::display::html::document::{EmailDocument, Tone};
    use anyrender::recording::RenderCommand;

    #[test]
    fn private_use_areas_are_told_apart() {
        assert!(private_use('\u{E081}'));
        assert!(private_use('\u{F8FF}'));
        assert!(private_use('\u{F0000}'));
        assert!(private_use('\u{10FFFD}'));
        assert!(!private_use('('));
        assert!(!private_use('–'));
        assert!(!private_use('日'));
    }

    /// Every glyph of text shaped with alternates (punctuation between
    /// figures, before them) stands for a character search can find,
    /// whatever the system's interface font.
    #[test]
    fn shaped_punctuation_keeps_its_characters() {
        let mut doc = EmailDocument::with_parts(
            "<!doctype html><html><head><style>html,body{font-family:system-ui,\
             -apple-system,'Segoe UI',sans-serif}</style></head>\
             <body>Totals (6 items) at 8:24 – 9:30 [Q3] {ok}</body></html>",
            Default::default(),
            true,
            Tone::Light,
        );
        doc.set_screen(200, 1.);
        doc.layout(800);
        let mut scene = anyrender::Scene::new();
        doc.paint_into(&mut scene, 800, 100, 0.);
        let mut resources = Resources::default();
        let mut text = String::new();
        for cmd in &scene.commands {
            let RenderCommand::GlyphRun(run) = cmd else {
                continue;
            };
            let Some(font) = resources.font(&run.font_data, &run.normalized_coords) else {
                continue;
            };
            for g in &run.glyphs {
                if let Some(c) = font.chars.get(&g.id) {
                    assert!(!private_use(*c), "glyph {} reads as {c:?}", g.id);
                    text.push(*c);
                } else if let Some(s) = font.ligatures.get(&g.id) {
                    text.push_str(s);
                }
            }
        }
        let squeezed: String = text.split_whitespace().collect();
        if squeezed.is_empty() {
            // No system font to shape with here.
            return;
        }
        assert_eq!(squeezed, "Totals(6items)at8:24–9:30[Q3]{ok}");
    }

    /// Text in a font whose license forbids embedding is drawn as outlines
    /// in an archival PDF, which stays PDF/A.
    #[test]
    fn restricted_fonts_are_outlined_in_archival_pdfs() {
        let mut doc = EmailDocument::with_parts(
            "<!doctype html><html><body>Restricted words</body></html>",
            Default::default(),
            true,
            Tone::Light,
        );
        doc.set_screen(200, 1.);
        doc.layout(600);
        let mut scene = anyrender::Scene::new();
        doc.paint_into(&mut scene, 600, 100, 0.);
        let mut resources = Resources::archival();
        let mut any = false;
        for cmd in &scene.commands {
            if let RenderCommand::GlyphRun(run) = cmd {
                resources.font(&run.font_data, &run.normalized_coords);
                any = true;
            }
        }
        if !any {
            // No system font to shape with here.
            return;
        }
        for font in resources.fonts.values_mut().flatten() {
            font.restricted = true;
        }
        let settings = krilla::SerializeSettings {
            configuration: krilla::configure::ConfigurationBuilder::new()
                .with_archival_validator(krilla::configure::Archival::A2_B)
                .finish()
                .unwrap(),
            ..Default::default()
        };
        let mut pdf = krilla::Document::new_with(settings);
        pdf.set_metadata(
            krilla::metadata::Metadata::new()
                .title("t".into())
                .creation_date(krilla::metadata::DateTime::new(2026)),
        );
        {
            let mut page = pdf.start_page();
            let mut surface = page.surface();
            let mut painter = PdfScene::new(&mut surface, &mut resources);
            scene.replay(&mut painter, Affine::IDENTITY);
            painter.finish();
            surface.finish();
            page.finish();
        }
        assert!(resources.outlined() > 0);
        let bytes = pdf.finish().expect("PDF/A");
        assert!(bytes.starts_with(b"%PDF-"));
        // No font of its own was embedded.
        assert!(!bytes.windows(9).any(|w| w == b"/FontFile"));
    }
}
