//! The picture of an unread count, for Windows' taskbar overlay
//! (`taskbar`): white digits on a red disc (a pill for "99+"), drawn at the
//! size the taskbar asks for. Windows takes an icon, not text, and a font
//! found at run time could be missing a digit or draw it too thin at 16
//! pixels; these monoline digits are Picacho's own, so every count reads
//! the same everywhere.
use resvg::tiny_skia::{
    Color, FillRule, LineCap, LineJoin, Paint, PathBuilder, Pixmap, Stroke, Transform,
};

/// The digits' box, in glyph units: 4 wide, 7 tall (`+` is narrower).
const DIGIT_WIDTH: f32 = 4.0;
const PLUS_WIDTH: f32 = 3.2;
const HEIGHT: f32 = 7.0;
/// Between two characters, in glyph units; closer for three or more.
const GAP: f32 = 1.9;
const NARROW_GAP: f32 = 1.3;
/// The digits' line, in glyph units, and at least this many pixels (thinner
/// lines fade into the red at 16 pixels).
const LINE: f32 = 1.45;
const THINNEST_LINE: f32 = 1.3;
/// Kappa: a quarter circle's control points, as a fraction of its radius.
const K: f32 = 0.552_284_8;
/// The largest picture drawn, in pixels: the taskbar's overlays are small
/// icons (16 pixels at 100%, 32 at 200%); anything larger is a mistake.
pub(super) const MAX_SIZE: u32 = 128;

/// What the overlay says for `count` unread messages: nothing for none, the
/// number up to 99, and "99+" beyond (three characters are all a 16-pixel
/// icon fits legibly).
pub(super) fn label(count: usize) -> Option<String> {
    match count {
        0 => None,
        1..=99 => Some(count.to_string()),
        _ => Some("99+".to_owned()),
    }
}

/// `label` drawn `size` pixels square (clamped to 1..=`MAX_SIZE`), as RGBA
/// with straight (not premultiplied) alpha, row by row from the top: what
/// a 32-bit icon holds. Characters other than digits and `+` are skipped.
pub(super) fn overlay(label: &str, size: u32) -> Vec<u8> {
    let size = size.clamp(1, MAX_SIZE);
    let Some(mut pixmap) = Pixmap::new(size, size) else {
        return vec![0; (size * size * 4) as usize];
    };
    let chars: Vec<char> = label
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '+')
        .take(4)
        .collect();
    let s = size as f32;
    // The disc for one or two characters; a pill, as wide as the icon and
    // shorter, for more.
    let (shape_height, inner_width, inner_height) = if chars.len() <= 2 {
        (s, s * 0.74, s * 0.48)
    } else {
        let h = (s * 0.8).max(1.0);
        (h, s - h * 0.42, h * 0.62)
    };
    let top = s - shape_height;
    let ring = (s / 16.0).max(1.0);
    let radius = shape_height / 2.0;
    let shape = if chars.len() <= 2 {
        PathBuilder::from_circle(s / 2.0, s / 2.0, radius - ring / 2.0)
    } else {
        pill(ring / 2.0, top + ring / 2.0, s - ring, shape_height - ring)
    };
    if let Some(shape) = shape {
        let mut red = Paint::default();
        red.set_color(Color::from_rgba8(0xC4, 0x2B, 0x1C, 0xFF));
        red.anti_alias = true;
        pixmap.fill_path(&shape, &red, FillRule::Winding, Transform::identity(), None);
        // A light ring keeps the disc apart from the icon under it.
        let mut white = Paint::default();
        white.set_color(Color::from_rgba8(0xFF, 0xFF, 0xFF, 0xE6));
        white.anti_alias = true;
        let edge = Stroke {
            width: ring,
            ..Stroke::default()
        };
        pixmap.stroke_path(&shape, &white, &edge, Transform::identity(), None);
    }
    if !chars.is_empty() {
        let gap = if chars.len() <= 2 { GAP } else { NARROW_GAP };
        let width: f32 = chars
            .iter()
            .map(|c| if *c == '+' { PLUS_WIDTH } else { DIGIT_WIDTH })
            .sum::<f32>()
            + gap * (chars.len() - 1) as f32;
        // Fitted with its line's width, which reaches past the box.
        let scale = (inner_width / (width + LINE)).min(inner_height / (HEIGHT + LINE));
        let line = LINE.max(THINNEST_LINE / scale);
        let x0 = (s - width * scale) / 2.0;
        let y0 = top + (shape_height - HEIGHT * scale) / 2.0;
        let mut builder = PathBuilder::new();
        let mut x = 0.0;
        for c in &chars {
            glyph(&mut builder, *c, x);
            x += if *c == '+' { PLUS_WIDTH } else { DIGIT_WIDTH } + gap;
        }
        if let Some(path) = builder.finish() {
            let mut white = Paint::default();
            white.set_color(Color::WHITE);
            white.anti_alias = true;
            let stroke = Stroke {
                width: line,
                line_cap: LineCap::Round,
                line_join: LineJoin::Round,
                ..Stroke::default()
            };
            let transform = Transform::from_row(scale, 0.0, 0.0, scale, x0, y0);
            pixmap.stroke_path(&path, &white, &stroke, transform, None);
        }
    }
    pixmap
        .pixels()
        .iter()
        .flat_map(|p| {
            let c = p.demultiply();
            [c.red(), c.green(), c.blue(), c.alpha()]
        })
        .collect()
}

/// A horizontal pill: a rectangle with fully rounded ends.
fn pill(x: f32, y: f32, width: f32, height: f32) -> Option<resvg::tiny_skia::Path> {
    let r = (height / 2.0).min(width / 2.0);
    let mut b = PathBuilder::new();
    b.move_to(x + r, y);
    b.line_to(x + width - r, y);
    quarter(&mut b, (x + width - r, y + r), r, 0);
    quarter(&mut b, (x + width - r, y + r), r, 1);
    b.line_to(x + r, y + height);
    quarter(&mut b, (x + r, y + r), r, 2);
    quarter(&mut b, (x + r, y + r), r, 3);
    b.close();
    b.finish()
}

/// A clockwise quarter circle (y down) around `center` with radius `r`,
/// from the current point: `turn` 0 goes from the top to the right, 1 from
/// the right to the bottom, 2 from the bottom to the left, 3 from the left
/// to the top.
fn quarter(b: &mut PathBuilder, center: (f32, f32), r: f32, turn: u8) {
    let (cx, cy) = center;
    let k = K * r;
    match turn {
        0 => b.cubic_to(cx + k, cy - r, cx + r, cy - k, cx + r, cy),
        1 => b.cubic_to(cx + r, cy + k, cx + k, cy + r, cx, cy + r),
        2 => b.cubic_to(cx - k, cy + r, cx - r, cy + k, cx - r, cy),
        _ => b.cubic_to(cx - r, cy - k, cx - k, cy - r, cx, cy - r),
    }
}

/// An ellipse's outline around (`cx`, `cy`), as a closed subpath.
fn ellipse(b: &mut PathBuilder, cx: f32, cy: f32, rx: f32, ry: f32) {
    let (kx, ky) = (K * rx, K * ry);
    b.move_to(cx, cy - ry);
    b.cubic_to(cx + kx, cy - ry, cx + rx, cy - ky, cx + rx, cy);
    b.cubic_to(cx + rx, cy + ky, cx + kx, cy + ry, cx, cy + ry);
    b.cubic_to(cx - kx, cy + ry, cx - rx, cy + ky, cx - rx, cy);
    b.cubic_to(cx - rx, cy - ky, cx - kx, cy - ry, cx, cy - ry);
    b.close();
}

/// Adds character `c`'s centerline to `b`, its box's left edge at `x`
/// (glyph units; y down, 0 at the top).
fn glyph(b: &mut PathBuilder, c: char, x: f32) {
    let m = |b: &mut PathBuilder, px: f32, py: f32| b.move_to(x + px, py);
    let l = |b: &mut PathBuilder, px: f32, py: f32| b.line_to(x + px, py);
    let cu = |b: &mut PathBuilder, p: [f32; 6]| {
        b.cubic_to(x + p[0], p[1], x + p[2], p[3], x + p[4], p[5]);
    };
    match c {
        '0' => ellipse(b, x + 2.0, 3.5, 2.0, 3.5),
        '1' => {
            m(b, 0.7, 1.5);
            l(b, 2.5, 0.0);
            l(b, 2.5, 7.0);
        }
        '2' => {
            m(b, 0.1, 1.6);
            cu(b, [0.4, 0.6, 1.1, 0.0, 2.0, 0.0]);
            cu(b, [3.2, 0.0, 4.0, 0.8, 4.0, 1.9]);
            cu(b, [4.0, 3.6, 0.0, 5.0, 0.0, 7.0]);
            l(b, 4.0, 7.0);
        }
        '3' => {
            m(b, 0.2, 1.1);
            cu(b, [0.6, 0.4, 1.2, 0.0, 2.0, 0.0]);
            cu(b, [3.1, 0.0, 3.9, 0.8, 3.9, 1.8]);
            cu(b, [3.9, 2.8, 3.1, 3.5, 1.8, 3.5]);
            cu(b, [3.2, 3.5, 4.1, 4.3, 4.1, 5.25]);
            cu(b, [4.1, 6.3, 3.1, 7.0, 2.0, 7.0]);
            cu(b, [1.1, 7.0, 0.4, 6.6, 0.0, 5.9]);
        }
        '4' => {
            m(b, 3.0, 7.0);
            l(b, 3.0, 0.0);
            l(b, 0.0, 4.8);
            l(b, 4.2, 4.8);
        }
        '5' => {
            m(b, 3.8, 0.0);
            l(b, 0.5, 0.0);
            l(b, 0.2, 3.2);
            cu(b, [0.7, 2.8, 1.3, 2.6, 2.0, 2.6]);
            cu(b, [3.2, 2.6, 4.0, 3.5, 4.0, 4.8]);
            cu(b, [4.0, 6.1, 3.1, 7.0, 2.0, 7.0]);
            cu(b, [1.1, 7.0, 0.4, 6.6, 0.0, 5.9]);
        }
        '6' => {
            m(b, 3.6, 0.6);
            cu(b, [3.1, 0.2, 2.6, 0.0, 2.0, 0.0]);
            cu(b, [0.9, 0.0, 0.0, 1.4, 0.0, 4.6]);
            ellipse(b, x + 2.0, 4.9, 2.0, 2.1);
        }
        '7' => {
            m(b, 0.0, 0.0);
            l(b, 4.0, 0.0);
            l(b, 1.4, 7.0);
        }
        '8' => {
            ellipse(b, x + 2.0, 1.7, 1.7, 1.7);
            ellipse(b, x + 2.0, 5.1, 2.0, 1.9);
        }
        '9' => {
            ellipse(b, x + 2.0, 2.1, 2.0, 2.1);
            m(b, 4.0, 2.4);
            cu(b, [4.0, 5.6, 3.1, 7.0, 2.0, 7.0]);
            cu(b, [1.4, 7.0, 0.9, 6.8, 0.4, 6.4]);
        }
        '+' => {
            m(b, 0.0, 3.5);
            l(b, PLUS_WIDTH, 3.5);
            m(b, PLUS_WIDTH / 2.0, 3.5 - PLUS_WIDTH / 2.0);
            l(b, PLUS_WIDTH / 2.0, 3.5 + PLUS_WIDTH / 2.0);
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(rgba: &[u8], size: u32, x: u32, y: u32) -> [u8; 4] {
        let i = ((y * size + x) * 4) as usize;
        [rgba[i], rgba[i + 1], rgba[i + 2], rgba[i + 3]]
    }

    #[test]
    fn counts_read_up_to_ninety_nine_then_ninety_nine_plus() {
        assert_eq!(label(0), None);
        assert_eq!(label(1).as_deref(), Some("1"));
        assert_eq!(label(99).as_deref(), Some("99"));
        assert_eq!(label(100).as_deref(), Some("99+"));
        assert_eq!(label(usize::MAX).as_deref(), Some("99+"));
    }

    #[test]
    fn the_overlay_is_a_red_disc_with_white_digits_and_clear_corners() {
        for size in [16, 20, 24, 32, 48] {
            for text in ["1", "7", "42", "99+"] {
                let rgba = overlay(text, size);
                assert_eq!(rgba.len(), (size * size * 4) as usize);
                // The corners stay clear: the icon under it shows there.
                assert_eq!(at(&rgba, size, 0, 0)[3], 0, "{text} at {size}px");
                assert_eq!(at(&rgba, size, size - 1, 0)[3], 0, "{text} at {size}px");
                let pixels: Vec<[u8; 4]> = rgba.as_chunks::<4>().0.to_vec();
                let red = pixels
                    .iter()
                    .filter(|p| p[3] == 255 && p[0] > 150 && p[1] < 80 && p[2] < 80)
                    .count();
                // White, or mostly (the digits' edges are smoothed into
                // the red).
                let white = pixels
                    .iter()
                    .filter(|p| p[3] > 200 && p[1] > 170 && p[2] > 170)
                    .count();
                let area = (size * size) as usize;
                assert!(red > area / 5, "{text} at {size}px: {red} red");
                assert!(white > area / 25, "{text} at {size}px: {white} white");
            }
        }
    }

    #[test]
    fn different_counts_look_different() {
        let pictures: Vec<Vec<u8>> = (0..10)
            .map(|d| overlay(&d.to_string(), 32))
            .chain([overlay("99+", 32), overlay("10", 32)])
            .collect();
        for (i, a) in pictures.iter().enumerate() {
            for b in &pictures[i + 1..] {
                assert_ne!(a, b);
            }
        }
    }

    #[test]
    fn sizes_and_labels_out_of_range_are_bounded() {
        assert_eq!(overlay("5", 0).len(), 4);
        assert_eq!(
            overlay("5", u32::MAX).len(),
            (MAX_SIZE * MAX_SIZE * 4) as usize
        );
        // Unknown characters are skipped, and the label cut short.
        let long = "1".repeat(10_000);
        assert_eq!(overlay(&long, 16).len(), 16 * 16 * 4);
        assert_eq!(overlay("a<b>", 16).len(), 16 * 16 * 4);
    }
}
