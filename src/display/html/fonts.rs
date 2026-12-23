//! The fonts mail is laid out with, the system's default families corrected
//! where they can't write ordinary text.
use fontique::{Blob, Collection, CollectionOptions, FamilyId, GenericFamily, SourceCache};
use resvg::usvg::fontdb::{Database, Family, Query};
use skrifa::{
    MetadataProvider as _,
    instance::{LocationRef, Size},
    outline::{DrawSettings, OutlinePen},
};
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
    FONTS.lock().unwrap_or_else(|e| e.into_inner()).clone()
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
mod tests;
