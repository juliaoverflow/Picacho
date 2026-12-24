//! An emoji font: which glyphs draw an emoji sequence, and their pictures.
use anyrender::{ImageRenderer as _, PaintScene as _};
use anyrender_vello_cpu::VelloCpuImageRenderer;
use peniko::{Blob, FontData, kurbo};
use skrifa::{GlyphId, MetadataProvider as _, instance::LocationRef, instance::Size};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

/// The most sequences whose glyphs are remembered.
const MOST_SEQUENCES: usize = 4096;
/// The largest side of a glyph's picture, in pixels.
const MOST_PIXELS: f32 = 4096.;

/// A glyph of a sequence, its lengths in ems.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Glyph {
    pub id: u32,
    /// Where it is from the sequence's start, y up.
    pub x: f32,
    pub y: f32,
    pub advance: f32,
    /// Whether it has colors of its own; otherwise it takes the text's.
    pub color: bool,
}

/// A glyph's picture, cropped to what it draws.
pub(super) struct Picture {
    /// Its top left from the glyph's origin, y down.
    pub left: i32,
    pub top: i32,
    pub width: u32,
    pub height: u32,
    /// RGBA, premultiplied.
    pub pixels: Vec<u8>,
}

/// The glyphs of each sequence asked for, or that the font lacks it.
type Sequences = HashMap<Box<str>, Option<Arc<[Glyph]>>>;

pub(crate) struct Face {
    font: FontData,
    shaping: harfrust::Font,
    units_per_em: f32,
    sequences: Mutex<Sequences>,
}

impl Face {
    /// The font in `font`, if it can be read and has emoji.
    pub(crate) fn new(font: FontData) -> Option<Self> {
        let units_per_em = {
            let font = skrifa::FontRef::from_index(font.data.as_ref(), font.index).ok()?;
            font.charmap().map('😀').filter(|g| g.to_u32() != 0)?;
            font.metrics(Size::unscaled(), LocationRef::default())
                .units_per_em
        };
        let (data, _) = font.data.clone().into_raw_parts();
        Some(Self {
            shaping: harfrust::Font::new(data, font.index)?,
            units_per_em: f32::from(units_per_em.max(1)),
            sequences: Mutex::default(),
            font,
        })
    }

    pub(crate) fn from_bytes(bytes: Vec<u8>) -> Option<Self> {
        Self::new(FontData::new(Blob::new(Arc::new(bytes)), 0))
    }

    pub(crate) fn font(&self) -> &FontData {
        &self.font
    }

    fn read(&self) -> Option<skrifa::FontRef<'_>> {
        skrifa::FontRef::from_index(self.font.data.as_ref(), self.font.index).ok()
    }

    pub(super) fn units_per_em(&self) -> f32 {
        self.units_per_em
    }

    pub(super) fn metrics(&self) -> Option<skrifa::metrics::Metrics> {
        Some(
            self.read()?
                .metrics(Size::unscaled(), LocationRef::default()),
        )
    }

    /// A glyph's width, in the font's units.
    pub(super) fn advance(&self, glyph: u32) -> f32 {
        self.read()
            .and_then(|font| {
                font.glyph_metrics(Size::unscaled(), LocationRef::default())
                    .advance_width(GlyphId::new(glyph))
            })
            .unwrap_or_default()
    }

    pub(super) fn glyph(&self, c: char) -> Option<u32> {
        let glyph = self.read()?.charmap().map(c)?.to_u32();
        (glyph != 0).then_some(glyph)
    }

    /// The glyphs drawing `sequence`, a grapheme cluster, if the font has
    /// all of it.
    pub(super) fn sequence(&self, sequence: &str) -> Option<Arc<[Glyph]>> {
        // Asked of every character of scripts it has none of: those aren't
        // worth remembering.
        self.glyph(sequence.chars().next()?)?;
        let mut known = self
            .sequences
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if let Some(found) = known.get(sequence) {
            return found.clone();
        }
        if known.len() >= MOST_SEQUENCES {
            known.clear();
        }
        let found = self.shape(sequence);
        known.insert(sequence.into(), found.clone());
        found
    }

    fn shape(&self, sequence: &str) -> Option<Arc<[Glyph]>> {
        let mut buffer = harfrust::Buffer::new();
        buffer.push_str(sequence);
        buffer.guess_segment_properties();
        buffer.set_direction(harfrust::Direction::LeftToRight);
        harfrust::shape(
            &harfrust::ShaperFont::new(&self.shaping),
            &mut buffer,
            harfrust::ShapeOptions::new(),
        )
        .ok()?;
        let font = self.read()?;
        let (colors, strikes) = (font.color_glyphs(), font.bitmap_strikes());
        let em = self.units_per_em;
        let mut pen = (0., 0.);
        let mut glyphs = Vec::new();
        for (info, at) in buffer.glyph_infos().iter().zip(buffer.glyph_positions()) {
            let id = info.glyph_id;
            if id == 0 {
                return None;
            }
            let glyph = GlyphId::new(id);
            let advance = at.x_advance as f32 / em;
            let color = colors.get(glyph).is_some()
                || strikes.glyph_for_size(Size::unscaled(), glyph).is_some();
            // A joiner or selector the font has no use for is left as a
            // space without a width.
            if advance != 0. || color {
                glyphs.push(Glyph {
                    id,
                    x: pen.0 + at.x_offset as f32 / em,
                    y: pen.1 + at.y_offset as f32 / em,
                    advance,
                    color,
                });
            }
            pen.0 += advance;
            pen.1 += at.y_advance as f32 / em;
        }
        (!glyphs.is_empty()).then(|| glyphs.into())
    }

    /// `glyph` drawn `size` pixels an em, its origin `shift` of a pixel to
    /// the right. None when it draws nothing.
    pub(super) fn picture(&self, glyph: u32, size: f32, shift: f32) -> Option<Picture> {
        if !(size > 0. && size.is_finite()) {
            return None;
        }
        // Room past the glyph's cell, for one that draws outside it.
        let (left, top) = ((size * 0.5).ceil() + 1., (size * 1.5).ceil() + 1.);
        let width = left * 2. + (self.advance(glyph) / self.units_per_em * size).ceil();
        let height = top + (size * 0.75).ceil();
        if width > MOST_PIXELS || height > MOST_PIXELS {
            return None;
        }
        let (width, height) = (width as u32, height as u32);
        let mut pixels = Vec::new();
        VelloCpuImageRenderer::new(width, height).render_to_vec(
            |scene| {
                scene.draw_glyphs(
                    &self.font,
                    size,
                    anyrender::GlyphPixelSnap::None,
                    &[],
                    kurbo::Vec2::ZERO,
                    peniko::Fill::NonZero,
                    peniko::Color::BLACK,
                    1.,
                    kurbo::Affine::translate((f64::from(left + shift), f64::from(top))),
                    None,
                    std::iter::once(anyrender::Glyph {
                        id: glyph,
                        x: 0.,
                        y: 0.,
                    }),
                    anyrender::AntiAliasing::Enabled,
                );
            },
            &mut pixels,
        );
        crop(&pixels, width, left as i32, top as i32)
    }
}

/// `pixels` without the transparent edges around what they show; the
/// glyph's origin is at `left`, `top` in them.
fn crop(pixels: &[u8], width: u32, left: i32, top: i32) -> Option<Picture> {
    let lines = || pixels.as_chunks::<4>().0.chunks_exact(width as usize);
    let shown = |pixel: &[u8; 4]| pixel[3] != 0;
    let first = lines().position(|line| line.iter().any(shown))?;
    let last = lines().rposition(|line| line.iter().any(shown))?;
    let start = lines().filter_map(|l| l.iter().position(shown)).min()?;
    let end = lines().filter_map(|l| l.iter().rposition(shown)).max()?;
    let kept = lines()
        .skip(first)
        .take(last - first + 1)
        .flat_map(|line| line[start..=end].as_flattened())
        .copied()
        .collect();
    Some(Picture {
        left: start as i32 - left,
        top: first as i32 - top,
        width: (end - start + 1) as u32,
        height: (last - first + 1) as u32,
        pixels: kept,
    })
}
