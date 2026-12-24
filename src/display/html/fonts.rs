//! The fonts mail is laid out with, the system's default families corrected
//! where they can't write ordinary text.
use crate::manage::reactions;
use fontique::{
    Blob, Collection, CollectionOptions, FallbackKey, FamilyId, FontInfoOverride, GenericFamily,
    Script, SourceCache, UnicodeRangeSet,
};
use peniko::FontData;
use resvg::usvg::fontdb::{Database, Family, Query};
use skrifa::{
    MetadataProvider as _,
    instance::{LocationRef, Size},
    outline::{DrawSettings, OutlinePen},
};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, LazyLock, Mutex};

/// Found and loaded once, for every email.
///
/// Left to itself, Blitz gives each document a font collection of its own:
/// every opened email scanned the system's fonts and loaded the files it
/// used again, some 80 ms before its first paint even for a short email.
/// Each document gets a copy of this one instead: the system's fonts and
/// the loaded font files are shared, while fonts an email brings itself
/// (`@font-face`) stay in its own copy, unseen by other emails.
static FONTS: LazyLock<Mutex<blitz_dom::FontContext>> = LazyLock::new(|| {
    let mut fonts = blitz_dom::FontContext {
        source_cache: SourceCache::new_shared(),
        collection: Collection::new(CollectionOptions {
            shared: false,
            system_fonts: true,
        }),
    };
    // As Blitz does for a collection of its own: list markers' font.
    fonts
        .collection
        .register_fonts(Blob::new(Arc::new(blitz_dom::BULLET_FONT) as _), None);
    // A web page has no system fonts to offer: the ones Picacho brings
    // stand in for every generic family (other scripts and emoji fall
    // back to them too, as far as they reach).
    #[cfg(target_family = "wasm")]
    {
        let mut families = Vec::new();
        for font in crate::web::page::FONTS {
            for (family, _) in fonts
                .collection
                .register_fonts(Blob::new(Arc::new(*font) as _), None)
            {
                if !families.contains(&family) {
                    families.push(family);
                }
            }
        }
        for generic in GenericFamily::all() {
            fonts
                .collection
                .set_generic_families(*generic, families.iter().copied());
        }
    }
    if cfg!(any(target_os = "linux", target_os = "freebsd")) {
        put_text_families_first(&mut fonts);
    }
    Mutex::new(fonts)
});

pub(super) fn fonts() -> blitz_dom::FontContext {
    let emoji = EMOJI.lock().unwrap_or_else(|e| e.into_inner()).clone();
    emoji.unwrap_or_else(system_fonts)
}

/// `fonts`, with the system's emoji.
fn system_fonts() -> blitz_dom::FontContext {
    FONTS.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// `FONTS` with the emoji font chosen in Settings, if it isn't the system's.
static EMOJI: Mutex<Option<blitz_dom::FontContext>> = Mutex::new(None);
/// Counts the emoji fonts set: an email opened with another is opened again.
static EMOJI_SET: AtomicU64 = AtomicU64::new(0);

pub(super) fn emoji_set() -> u64 {
    EMOJI_SET.load(Ordering::Relaxed)
}

/// Draws the emoji of emails opened from now on in `font`, or in the
/// system's.
pub(in crate::display) fn set_emoji_font(font: Option<FontData>) {
    let mut chosen = EMOJI.lock().unwrap_or_else(|e| e.into_inner());
    if chosen.is_none() && font.is_none() {
        return;
    }
    *chosen = font.map(|font| {
        let mut fonts = system_fonts();
        put_emoji(&mut fonts, &font);
        fonts
    });
    EMOJI_SET.fetch_add(1, Ordering::Relaxed);
}

/// What systems and mail call their emoji fonts. Emails name them, as in
/// `font-family: Arial, "Apple Color Emoji", "Segoe UI Emoji"`.
const EMOJI_FAMILIES: [&str; 7] = [
    "Apple Color Emoji",
    "Segoe UI Emoji",
    "Noto Color Emoji",
    "Twemoji Mozilla",
    "Twitter Color Emoji",
    "EmojiOne Color",
    "Android Emoji",
];

/// Has every family find emoji in `font` before the system's emoji fonts.
///
/// A family's first font with a character draws it, and an emoji font has
/// more than emoji: digits (for keycaps) and symbols usually written as
/// text (©, ↗). So it's added three times: `front`, before all others, for
/// characters that are emoji whether or not a selector says so; `extras`,
/// after the first font that writes text, for keycaps and what isn't emoji
/// at all (Sillymoji Extended's chess pieces); and `all` where the system's
/// emoji fonts are.
fn put_emoji(fonts: &mut blitz_dom::FontContext, font: &FontData) {
    let shown = UnicodeRangeSet::new([
        // Joiner, selectors, tags (in flags).
        0x200D..=0x200D,
        0xFE00..=0xFE0F,
        0xE0020..=0xE007F,
        // Weather, hearts, hands and the like, but not the signs beside
        // them (☑ ✔ ✖ ✳ ✴ ❇) nor card suits and planets' signs.
        0x2600..=0x2604,
        0x2614..=0x2615,
        0x2618..=0x2618,
        0x261D..=0x261D,
        0x2620..=0x2620,
        0x2639..=0x263A,
        0x2648..=0x2653,
        0x267F..=0x267F,
        0x2693..=0x2693,
        0x26A1..=0x26A1,
        0x26AA..=0x26AB,
        0x26BD..=0x26BE,
        0x26C4..=0x26C5,
        0x26CE..=0x26CE,
        0x26D4..=0x26D4,
        0x26EA..=0x26EA,
        0x26F0..=0x26FD,
        0x2705..=0x2705,
        0x2708..=0x270D,
        0x2728..=0x2728,
        0x274C..=0x274C,
        0x274E..=0x274E,
        0x2753..=0x2755,
        0x2757..=0x2757,
        0x2763..=0x2764,
        0x2795..=0x2797,
        0x27B0..=0x27B0,
        0x27BF..=0x27BF,
        0x231A..=0x231B,
        0x23E9..=0x23EC,
        0x23F0..=0x23F0,
        0x23F3..=0x23F3,
        0x25FD..=0x25FE,
        0x2B1B..=0x2B1C,
        0x2B50..=0x2B50,
        0x2B55..=0x2B55,
        0x1F000..=0x1FAFF,
    ]);
    let extra = UnicodeRangeSet::new(
        [0x23..=0x23, 0x2A..=0x2A, 0x30..=0x39, 0x20E3..=0x20E3]
            .into_iter()
            .chain(symbols(font).into_iter().map(|c| c..=c)),
    );
    let mut add = |name: &str, range: Option<&UnicodeRangeSet>| {
        fonts
            .collection
            .register_fonts(
                font.data.clone(),
                Some(FontInfoOverride {
                    family_name: Some(name),
                    unicode_range: range,
                    ..Default::default()
                }),
            )
            .first()
            .map(|(family, _)| *family)
    };
    for name in EMOJI_FAMILIES {
        add(name, None);
    }
    let (Some(front), Some(extras), Some(all)) = (
        add("Picacho Emoji", Some(&shown)),
        add("Picacho Emoji Extras", Some(&extra)),
        add("Picacho Emoji All", None),
    ) else {
        return;
    };
    fonts
        .collection
        .set_generic_families(GenericFamily::Emoji, [all].into_iter());
    for generic in TEXT_FAMILIES {
        let families: Vec<FamilyId> = fonts.collection.generic_families(generic).collect();
        let text = families
            .iter()
            .position(|family| text_glyphs(fonts, *family) == TextGlyphs::All);
        let Some(text) = text else { continue };
        let emoji = families
            .iter()
            .skip(text + 1)
            .position(|family| {
                fonts
                    .collection
                    .family_name(*family)
                    .is_some_and(|name| name.to_lowercase().contains("moji"))
            })
            .map_or(families.len(), |after| text + 1 + after);
        let ordered = [front]
            .into_iter()
            .chain(families[..=text].iter().copied())
            .chain([extras])
            .chain(families[text + 1..emoji].iter().copied())
            .chain([all])
            .chain(families[emoji..].iter().copied());
        fonts.collection.set_generic_families(generic, ordered);
    }
    // For text in a named font alone, and for symbols no other font has.
    for script in [b"Zyyy", b"Latn", b"Runr", b"Brai", b"Egyp", b"Sgnw"] {
        let key = FallbackKey::new(Script::from_bytes(*script), None);
        let families: Vec<FamilyId> = fonts.collection.fallback_families(key).collect();
        fonts
            .collection
            .set_fallbacks(key, families.into_iter().chain([all]));
    }
}

/// The characters `font` has in color that aren't emoji. In color, as a text
/// font chosen for its emoji mustn't write other scripts too.
fn symbols(font: &FontData) -> Vec<u32> {
    let Ok(font) = skrifa::FontRef::from_index(font.data.as_ref(), font.index) else {
        return Vec::new();
    };
    let (colors, strikes) = (font.color_glyphs(), font.bitmap_strikes());
    font.charmap()
        .mappings()
        .filter(|(c, glyph)| {
            let emoji = char::from_u32(*c)
                .and_then(|c| reactions::presentation(c.encode_utf8(&mut [0; 4])))
                .is_some();
            !emoji
                && *c > 0x7F
                && (colors.get(*glyph).is_some()
                    || strikes.glyph_for_size(Size::unscaled(), *glyph).is_some())
        })
        .map(|(c, _)| c)
        .collect()
}

/// The installed family called `name` (in any case), as a font file's
/// bytes and its place in them.
pub(in crate::display) fn installed_font(name: &str) -> Option<FontData> {
    let mut fonts = system_fonts();
    fonts
        .collection
        .family_by_name(name)
        .and_then(|family| {
            let font = family.default_font()?;
            let data = font.load(Some(&mut fonts.source_cache))?;
            Some(FontData::new(data, font.index()))
        })
        .or_else(|| font_file(name))
}

/// The installed font files, by the names in them.
static FILES: LazyLock<Database> = LazyLock::new(|| {
    let mut db = Database::new();
    db.load_system_fonts();
    db
});

/// The family called `name` from its own file: Fontconfig can be set to
/// give another font for it, as people do to replace their emoji font.
fn font_file(name: &str) -> Option<FontData> {
    let named = |face: &&resvg::usvg::fontdb::FaceInfo| {
        face.families
            .iter()
            .any(|(f, _)| f.eq_ignore_ascii_case(name))
    };
    let face = FILES
        .faces()
        .filter(named)
        .min_by_key(|face| face.weight.0.abs_diff(400))?;
    FILES.with_face_data(face.id, |data, index| {
        FontData::new(Blob::new(Arc::new(data.to_vec())), index)
    })
}

/// The installed families that have emoji, by name. Reads every installed
/// font: run off the main thread.
pub(in crate::display) fn emoji_families() -> Vec<String> {
    let mut fonts = system_fonts();
    let mut names: Vec<String> = fonts.collection.family_names().map(str::to_owned).collect();
    let files = FILES.faces().filter_map(|face| face.families.first());
    names.extend(files.map(|(name, _)| name.clone()));
    names.sort_by_key(|name| name.to_lowercase());
    names.dedup();
    names.retain(|name| {
        !name.starts_with('.')
            && installed_font(name).is_some_and(|font| {
                skrifa::FontRef::from_index(font.data.as_ref(), font.index)
                    .is_ok_and(|f| f.charmap().map('😀').is_some_and(|g| g.to_u32() != 0))
            })
    });
    names
}

/// The families text is asked for by. Not `Emoji`, whose font needn't have
/// letters.
const TEXT_FAMILIES: [GenericFamily; 11] = [
    GenericFamily::SansSerif,
    GenericFamily::Serif,
    GenericFamily::Monospace,
    GenericFamily::SystemUi,
    GenericFamily::UiSansSerif,
    GenericFamily::UiSerif,
    GenericFamily::UiMonospace,
    GenericFamily::UiRounded,
    GenericFamily::Cursive,
    GenericFamily::Fantasy,
    GenericFamily::Math,
];

/// Fontconfig can be set to try an emoji font before any other, so that
/// emoji in text come from it. Such a font often has the digits, without a
/// shape or width, for keycaps (1️⃣), and a space as wide as an emoji: text
/// lost its digits. Those that come before the first family that can write
/// text go after it; as no other family moves, emoji still find that font.
fn put_text_families_first(fonts: &mut blitz_dom::FontContext) {
    for generic in TEXT_FAMILIES {
        let families: Vec<FamilyId> = fonts.collection.generic_families(generic).collect();
        let (mut first, mut spoiled) = (Vec::new(), false);
        for family in families {
            match text_glyphs(fonts, family) {
                TextGlyphs::Spoiled => spoiled = true,
                TextGlyphs::Some => first.push(family),
                TextGlyphs::All => {
                    first.push(family);
                    if spoiled {
                        // Goes before the system's own list, which stays.
                        fonts
                            .collection
                            .set_generic_families(generic, first.into_iter());
                    }
                    break;
                }
            }
        }
    }
}

/// The system's fonts for an SVG's text, its default families corrected as
/// mail's are. (fontdb reads Fontconfig's aliases itself, and takes the
/// first family each names.)
pub(in crate::display) fn svg_fonts() -> Database {
    let mut db = Database::new();
    db.load_system_fonts();
    if cfg!(any(target_os = "linux", target_os = "freebsd")) {
        let mut fonts = fonts();
        correct_svg_defaults(&mut db, |generic| {
            let families: Vec<FamilyId> = fonts.collection.generic_families(generic).collect();
            let found = families
                .into_iter()
                .find(|family| text_glyphs(&mut fonts, *family) == TextGlyphs::All)?;
            fonts.collection.family_name(found).map(str::to_owned)
        });
    }
    db
}

/// Has `better` name the family for each default of `db` that would spoil
/// text.
fn correct_svg_defaults(
    db: &mut Database,
    mut better: impl FnMut(GenericFamily) -> Option<String>,
) {
    for (family, generic) in [
        (Family::SansSerif, GenericFamily::SansSerif),
        (Family::Serif, GenericFamily::Serif),
        (Family::Monospace, GenericFamily::Monospace),
        (Family::Cursive, GenericFamily::Cursive),
        (Family::Fantasy, GenericFamily::Fantasy),
    ] {
        let spoiled = db
            .query(&Query {
                families: &[family],
                ..Query::default()
            })
            .and_then(|face| db.with_face_data(face, text_glyphs_in))
            .is_some_and(|glyphs| glyphs == TextGlyphs::Spoiled);
        let Some(name) = spoiled.then(|| better(generic)).flatten() else {
            continue;
        };
        match family {
            Family::SansSerif => db.set_sans_serif_family(name),
            Family::Serif => db.set_serif_family(name),
            Family::Monospace => db.set_monospace_family(name),
            Family::Cursive => db.set_cursive_family(name),
            Family::Fantasy => db.set_fantasy_family(name),
            Family::Name(_) => {}
        }
    }
}

/// Which of the characters any text needs a font has.
#[derive(Debug, PartialEq)]
enum TextGlyphs {
    All,
    /// None or not all, as a font for another script: a later family writes
    /// the rest.
    Some,
    /// It has some that can't be read as text, and would be taken for it.
    Spoiled,
}

fn text_glyphs(fonts: &mut blitz_dom::FontContext, family: FamilyId) -> TextGlyphs {
    fonts
        .collection
        .family(family)
        .and_then(|family| {
            let font = family.default_font()?;
            let data = font.load(Some(&mut fonts.source_cache))?;
            Some(text_glyphs_in(data.as_ref(), font.index()))
        })
        .unwrap_or(TextGlyphs::Some)
}

fn text_glyphs_in(data: &[u8], index: u32) -> TextGlyphs {
    let Ok(font) = skrifa::FontRef::from_index(data, index) else {
        return TextGlyphs::Some;
    };
    let widths = font.glyph_metrics(Size::unscaled(), LocationRef::default());
    let em = f32::from(
        font.metrics(Size::unscaled(), LocationRef::default())
            .units_per_em,
    );
    let (characters, outlines) = (font.charmap(), font.outline_glyphs());
    let mut found = TextGlyphs::All;
    for c in " 0123456789AEMZaemz".chars() {
        let Some(glyph) = characters.map(c).filter(|glyph| glyph.to_u32() != 0) else {
            found = TextGlyphs::Some;
            continue;
        };
        let wide = widths
            .advance_width(glyph)
            .is_some_and(|width| width > 0. && width <= em);
        let drawn = || {
            let mut ink = Ink(false);
            outlines.get(glyph).is_some_and(|outline| {
                outline
                    .draw(
                        DrawSettings::unhinted(Size::unscaled(), LocationRef::default()),
                        &mut ink,
                    )
                    .is_ok()
            }) && ink.0
        };
        if !wide || (c != ' ' && !drawn()) {
            return TextGlyphs::Spoiled;
        }
    }
    found
}

/// Whether an outline draws anything.
struct Ink(bool);

impl OutlinePen for Ink {
    fn move_to(&mut self, _: f32, _: f32) {}
    fn line_to(&mut self, _: f32, _: f32) {
        self.0 = true;
    }
    fn quad_to(&mut self, _: f32, _: f32, _: f32, _: f32) {
        self.0 = true;
    }
    fn curve_to(&mut self, _: f32, _: f32, _: f32, _: f32, _: f32, _: f32) {
        self.0 = true;
    }
    fn close(&mut self) {}
}

#[cfg(test)]
#[path = "fonts_tests.rs"]
pub(super) mod tests;
