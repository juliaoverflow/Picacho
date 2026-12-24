//! GPUI's text system with emoji in the chosen font (`super::current`).
//!
//! The system's text system lays out each line as it would; the emoji's
//! glyphs in it are then replaced with the chosen font's, and what follows
//! them moves by the difference in width. So bidirectional order, wrapping
//! and everything else about the text stays the system's.
use super::face::{Face, Glyph, Picture};
use crate::manage::reactions;
use gpui::{
    Bounds, DevicePixels, Font, FontId, FontMetrics, FontRun, GlyphId, Hsla, LineLayout,
    MissingGlyphSink, Pixels, PlatformTextSystem, RenderGlyphParams, Result, SUBPIXEL_VARIANTS_X,
    ShapedGlyph, ShapedGlyphs, ShapedRun, Size, TextRenderingMode, point, px, size,
};
use std::borrow::Cow;
use std::collections::HashMap;
use std::ops::Range;
use std::sync::{Arc, Mutex, PoisonError};
use unicode_segmentation::UnicodeSegmentation as _;

pub(super) struct EmojiTextSystem {
    inner: Arc<dyn PlatformTextSystem>,
    /// Pictures made to measure them, until GPUI asks for them right after.
    measured: Mutex<HashMap<RenderGlyphParams, Picture>>,
}

/// An emoji in a line: its bytes, and the glyphs that draw it.
struct Emoji {
    text: Range<usize>,
    glyphs: Arc<[Glyph]>,
}

impl EmojiTextSystem {
    pub(super) fn new(inner: Arc<dyn PlatformTextSystem>) -> Self {
        Self {
            inner,
            measured: Mutex::default(),
        }
    }

    /// What `face` draws of `text`: its emoji, and symbols (which only a
    /// font such as Sillymoji Extended has) the text's own font lacks.
    fn emoji_in(&self, face: &Face, text: &str, runs: &[FontRun]) -> Vec<Emoji> {
        let mut found = Vec::new();
        let mut run = 0;
        let mut run_end = runs.first().map_or(0, |r| r.len);
        for (at, cluster) in text.grapheme_indices(true) {
            let Some(first) = cluster.chars().next() else {
                continue;
            };
            if cluster.len() == 1 {
                continue;
            }
            while run_end <= at && run + 1 < runs.len() {
                run += 1;
                run_end += runs[run].len;
            }
            let wanted = match reactions::presentation(cluster) {
                Some(emoji) => emoji,
                None => runs.get(run).is_some_and(|run| {
                    face.glyph(first).is_some()
                        && self.inner.glyph_for_char(run.font_id, first).is_none()
                }),
            };
            let glyphs = wanted.then(|| face.sequence(cluster)).flatten();
            // A symbol is taken only in color: a text font chosen for its
            // emoji mustn't draw other scripts too.
            if let Some(glyphs) = glyphs
                && (reactions::presentation(cluster).is_some() || glyphs.iter().all(|g| g.color))
            {
                found.push(Emoji {
                    text: at..at + cluster.len(),
                    glyphs,
                });
            }
        }
        found
    }

    fn picture(face: &Face, params: &RenderGlyphParams) -> Option<Picture> {
        let shift = f32::from(params.subpixel_variant.x) / f32::from(SUBPIXEL_VARIANTS_X);
        face.picture(
            params.glyph_id.0,
            f32::from(params.font_size) * params.scale_factor,
            shift,
        )
    }
}

/// `line` with each of `emoji` (in the text's order) drawn by `font`.
fn replace(line: LineLayout, font: FontId, emoji: &[Emoji]) -> LineLayout {
    let em = f32::from(line.font_size);
    let emoji_at = |index: usize| {
        let after = emoji.partition_point(|e| e.text.start <= index);
        let at = after.checked_sub(1)?;
        emoji[at].text.contains(&index).then_some(at)
    };
    // Where each glyph is, left to right, and which emoji it draws.
    let mut places: Vec<(f32, Option<usize>)> = line
        .runs
        .iter()
        .flat_map(|run| run.glyphs.iter())
        .map(|g| (f32::from(g.position.x), emoji_at(g.index)))
        .collect();
    places.sort_by(|a, b| a.0.total_cmp(&b.0));
    // Each emoji's start, as laid out, and how much wider it becomes.
    let mut starts: Vec<Option<f32>> = vec![None; emoji.len()];
    let mut wider: Vec<(f32, f32)> = Vec::new();
    for (i, (x, at)) in places.iter().enumerate() {
        let Some(at) = *at else { continue };
        if starts[at].is_some() {
            continue;
        }
        starts[at] = Some(*x);
        let end = places[i..]
            .iter()
            .find(|(_, other)| *other != Some(at))
            .map_or(f32::from(line.width), |(x, _)| *x);
        let width: f32 = emoji[at].glyphs.iter().map(|g| g.advance * em).sum();
        wider.push((*x, width - (end - x)));
    }
    let moved = |x: f32| -> f32 {
        x + wider
            .iter()
            .take_while(|(start, _)| *start < x)
            .map(|(_, by)| by)
            .sum::<f32>()
    };

    let mut runs: Vec<ShapedRun> = Vec::new();
    let mut push = |font_id: FontId, glyph: ShapedGlyph| match runs.last_mut() {
        Some(run) if run.font_id == font_id => run.glyphs.push(glyph),
        _ => runs.push(ShapedRun {
            font_id,
            glyphs: ShapedGlyphs::from_vec(vec![glyph]),
        }),
    };
    let mut drawn = vec![false; emoji.len()];
    for run in &line.runs {
        for glyph in run.glyphs.iter() {
            let Some(at) = emoji_at(glyph.index) else {
                let mut glyph = glyph.clone();
                glyph.position.x = px(moved(f32::from(glyph.position.x)));
                push(run.font_id, glyph);
                continue;
            };
            if std::mem::replace(&mut drawn[at], true) {
                continue;
            }
            let start = moved(starts[at].unwrap_or(f32::from(glyph.position.x)));
            for g in emoji[at].glyphs.iter() {
                push(
                    font,
                    ShapedGlyph {
                        id: GlyphId(g.id),
                        position: point(px(start + g.x * em), px(-g.y * em)),
                        index: emoji[at].text.start,
                        is_emoji: g.color,
                    },
                );
            }
        }
    }
    LineLayout {
        width: px(f32::from(line.width) + wider.iter().map(|(_, by)| by).sum::<f32>()),
        runs,
        ..line
    }
}

impl PlatformTextSystem for EmojiTextSystem {
    fn add_fonts(&self, fonts: Vec<Cow<'static, [u8]>>) -> Result<()> {
        // None: only GPUI's cache is to be emptied (`super::refresh`).
        if fonts.is_empty() {
            return Ok(());
        }
        self.inner.add_fonts(fonts)
    }
    fn set_missing_glyph_sink(&self, sink: Option<Arc<dyn MissingGlyphSink>>) {
        self.inner.set_missing_glyph_sink(sink)
    }
    fn all_font_names(&self) -> Vec<String> {
        self.inner.all_font_names()
    }
    fn font_id(&self, descriptor: &Font) -> Result<FontId> {
        self.inner.font_id(descriptor)
    }
    fn prewarm_fonts(&self, font_ids: &[FontId]) {
        self.inner.prewarm_fonts(font_ids)
    }
    fn font_metrics(&self, font_id: FontId) -> FontMetrics {
        let Some(face) = super::face(font_id) else {
            return self.inner.font_metrics(font_id);
        };
        let m = face.metrics().unwrap_or_default();
        let underline = m.underline.unwrap_or_default();
        let (ascent, descent) = (m.ascent, m.descent);
        FontMetrics {
            units_per_em: face.units_per_em() as u32,
            ascent,
            descent,
            line_gap: m.leading,
            underline_position: underline.offset,
            underline_thickness: underline.thickness,
            cap_height: m.cap_height.unwrap_or(ascent),
            x_height: m.x_height.unwrap_or(ascent),
            bounding_box: Bounds {
                origin: point(0., descent),
                size: size(m.max_width.unwrap_or(ascent), ascent - descent),
            },
        }
    }
    fn typographic_bounds(&self, font_id: FontId, glyph_id: GlyphId) -> Result<Bounds<f32>> {
        let Some(face) = super::face(font_id) else {
            return self.inner.typographic_bounds(font_id, glyph_id);
        };
        Ok(Bounds {
            origin: point(0., 0.),
            size: size(face.advance(glyph_id.0), face.units_per_em()),
        })
    }
    fn advance(&self, font_id: FontId, glyph_id: GlyphId) -> Result<Size<f32>> {
        let Some(face) = super::face(font_id) else {
            return self.inner.advance(font_id, glyph_id);
        };
        Ok(size(face.advance(glyph_id.0), 0.))
    }
    fn glyph_for_char(&self, font_id: FontId, ch: char) -> Option<GlyphId> {
        match super::face(font_id) {
            Some(face) => face.glyph(ch).map(GlyphId),
            None => self.inner.glyph_for_char(font_id, ch),
        }
    }
    fn glyph_raster_bounds(&self, params: &RenderGlyphParams) -> Result<Bounds<DevicePixels>> {
        let Some(face) = super::face(params.font_id) else {
            return self.inner.glyph_raster_bounds(params);
        };
        let Some(picture) = Self::picture(&face, params) else {
            return Ok(Bounds::default());
        };
        let bounds = Bounds {
            origin: point(DevicePixels(picture.left), DevicePixels(picture.top)),
            size: size(
                DevicePixels(picture.width as i32),
                DevicePixels(picture.height as i32),
            ),
        };
        self.measured
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(params.clone(), picture);
        Ok(bounds)
    }
    fn rasterize_glyph(
        &self,
        params: &RenderGlyphParams,
        raster_bounds: Bounds<DevicePixels>,
    ) -> Result<(Size<DevicePixels>, Vec<u8>)> {
        let Some(face) = super::face(params.font_id) else {
            return self.inner.rasterize_glyph(params, raster_bounds);
        };
        let measured = self
            .measured
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(params);
        let picture = measured
            .or_else(|| Self::picture(&face, params))
            .ok_or_else(|| anyhow::anyhow!("the glyph draws nothing"))?;
        let mut pixels = picture.pixels;
        if params.is_emoji {
            // GPUI's atlas takes straight BGRA.
            crate::display::html::to_straight_bgra(&mut pixels);
        } else {
            // A mask of the text's color: a byte a pixel, or one for each
            // subpixel.
            let bytes = if params.subpixel_rendering { 4 } else { 1 };
            pixels = pixels
                .as_chunks::<4>()
                .0
                .iter()
                .flat_map(|p| std::iter::repeat_n(p[3], bytes))
                .collect();
        }
        let drawn = size(
            DevicePixels(picture.width as i32),
            DevicePixels(picture.height as i32),
        );
        Ok((drawn, pixels))
    }
    fn layout_line(&self, text: &str, font_size: Pixels, runs: &[FontRun]) -> LineLayout {
        let line = self.inner.layout_line(text, font_size, runs);
        if text.is_ascii() {
            return line;
        }
        let Some((id, face)) = super::current() else {
            return line;
        };
        let emoji = self.emoji_in(&face, text, runs);
        if emoji.is_empty() {
            return line;
        }
        replace(line, id, &emoji)
    }
    fn recommended_rendering_mode(&self, font_id: FontId, font_size: Pixels) -> TextRenderingMode {
        if super::face(font_id).is_some() {
            return TextRenderingMode::Grayscale;
        }
        self.inner.recommended_rendering_mode(font_id, font_size)
    }
    fn glyph_dilation_for_color(&self, color: Hsla) -> u8 {
        self.inner.glyph_dilation_for_color(color)
    }
}

#[cfg(test)]
pub(super) fn replaced(
    line: LineLayout,
    font: FontId,
    emoji: Vec<(Range<usize>, Arc<[Glyph]>)>,
) -> LineLayout {
    let emoji: Vec<Emoji> = emoji
        .into_iter()
        .map(|(text, glyphs)| Emoji { text, glyphs })
        .collect();
    replace(line, font, &emoji)
}
