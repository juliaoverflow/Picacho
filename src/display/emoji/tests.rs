use super::face::{Face, Glyph};
use super::text_system::replaced;
use crate::display::html::test_font;
use gpui::{FontId, GlyphId, LineLayout, ShapedGlyph, ShapedGlyphs, ShapedRun, point, px};
use std::sync::Arc;

const EMOJI: FontId = FontId(9);

/// An emoji `advance` ems wide.
fn drawn(advance: f32) -> Arc<[Glyph]> {
    [Glyph {
        id: 7,
        x: 0.,
        y: 0.,
        advance,
        color: true,
    }]
    .into()
}

/// A line of 10 px text, as laid out: each glyph's byte and place.
fn line(runs: &[(usize, &[(usize, f32)])], width: f32, len: usize) -> LineLayout {
    let runs = runs.iter().map(|(font, glyphs)| ShapedRun {
        font_id: FontId(*font),
        glyphs: ShapedGlyphs::from_vec(
            glyphs
                .iter()
                .map(|(index, x)| ShapedGlyph {
                    id: GlyphId(1),
                    position: point(px(*x), px(0.)),
                    index: *index,
                    is_emoji: false,
                })
                .collect(),
        ),
    });
    LineLayout {
        font_size: px(10.),
        width: px(width),
        runs: runs.collect(),
        len,
        ..Default::default()
    }
}

/// Each glyph's font, byte and place, and the line's width.
fn places(line: &LineLayout) -> (Vec<(usize, usize, f32)>, f32) {
    let glyphs = line.runs.iter().flat_map(|run| {
        let font = run.font_id.0;
        run.glyphs
            .iter()
            .map(move |g| (font, g.index, f32::from(g.position.x)))
    });
    (glyphs.collect(), f32::from(line.width))
}

#[test]
fn text_after_an_emoji_moves_by_its_change_in_width() {
    // "a😀b🎉c", its emoji 10 px wide, then 12 and 8.
    let before = line(
        &[
            (0, &[(0, 0.)]),
            (1, &[(1, 5.)]),
            (0, &[(5, 15.)]),
            (1, &[(6, 20.)]),
            (0, &[(10, 30.)]),
        ],
        35.,
        11,
    );
    let after = replaced(before, EMOJI, vec![(1..5, drawn(1.2)), (6..10, drawn(0.8))]);
    let expected = vec![
        (0, 0, 0.),
        (9, 1, 5.),
        (0, 5, 17.),
        (9, 6, 22.),
        (0, 10, 30.),
    ];
    assert_eq!(places(&after), (expected, 35.));
}

#[test]
fn a_sequence_the_system_drew_in_pieces_becomes_one_glyph() {
    // A ZWJ sequence of 11 bytes in two glyphs, at the end of the line.
    let before = line(&[(0, &[(0, 0.)]), (1, &[(1, 5.), (8, 15.)])], 25., 12);
    let after = replaced(before, EMOJI, vec![(1..12, drawn(1.))]);
    assert_eq!(places(&after), (vec![(0, 0, 0.), (9, 1, 5.)], 15.));
}

#[test]
fn right_to_left_text_keeps_its_order() {
    // Two letters of two bytes either side of an emoji, drawn last first.
    let before = line(
        &[(0, &[(6, 0.)]), (1, &[(2, 5.)]), (0, &[(0, 15.)])],
        20.,
        8,
    );
    let after = replaced(before, EMOJI, vec![(2..6, drawn(2.))]);
    assert_eq!(
        places(&after),
        (vec![(0, 6, 0.), (9, 2, 5.), (0, 0, 25.)], 30.)
    );
}

#[test]
fn a_font_without_emoji_is_refused() {
    assert!(Face::from_bytes(test_font("Letters", &[('a', 500, true)])).is_none());
    assert!(Face::from_bytes(b"not a font".to_vec()).is_none());
}

#[test]
fn emoji_are_found_and_painted_where_the_font_puts_them() {
    let font = test_font("Emoji", &[('1', 0, false), ('😀', 1245, true)]);
    let face = Face::from_bytes(font).unwrap();
    let glyphs = face.sequence("😀").unwrap();
    assert_eq!(glyphs.len(), 1);
    assert!((glyphs[0].advance - 1.245).abs() < 0.001);
    assert!(!glyphs[0].color);
    // Neither one it lacks, nor a keycap it can't put together.
    assert!(face.sequence("🎉").is_none());
    assert!(face.sequence("1\u{FE0F}\u{20E3}").is_none());
    // The test font's box: half an em wide, seven tenths tall.
    let picture = face.picture(glyphs[0].id, 100., 0.).unwrap();
    assert_eq!((picture.left, picture.top), (0, -70));
    assert_eq!((picture.width, picture.height), (50, 70));
    assert_eq!(picture.pixels.len(), 50 * 70 * 4);
    // Nothing to paint of a blank glyph.
    assert!(face.picture(face.glyph('1').unwrap(), 100., 0.).is_none());
}
