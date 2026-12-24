use super::*;
use std::prelude::v1::test;

/// A TrueType font of 1,000 units an em with a glyph for each of `glyphs`:
/// a character, its width and whether it draws a box.
pub(in crate::display) fn font(family: &str, glyphs: &[(char, u16, bool)]) -> Vec<u8> {
    let be = |values: &[u16]| -> Vec<u8> { values.iter().flat_map(|v| v.to_be_bytes()).collect() };
    let count = glyphs.len() as u16 + 1;
    let mut boxed = be(&[1, 0, 0, 500, 700, 3, 0]);
    boxed.extend([1, 1, 1, 1]);
    boxed.extend(be(&[0, 500, 0, (-500i16) as u16, 0, 0, 700, 0]));

    let (mut glyf, mut loca, mut hmtx) = (Vec::new(), vec![0u8; 4], be(&[600, 0]));
    loca.extend(0u32.to_be_bytes());
    for (_, width, drawn) in glyphs {
        if *drawn {
            glyf.extend(&boxed);
            glyf.resize(glyf.len().next_multiple_of(4), 0);
        }
        loca.extend((glyf.len() as u32).to_be_bytes());
        hmtx.extend(be(&[*width, 0]));
    }
    let mut cmap = be(&[0, 1, 3, 10, 0, 12, 12, 0]);
    let groups = glyphs.len() as u32;
    for value in [16 + 12 * groups, 0, groups] {
        cmap.extend(value.to_be_bytes());
    }
    let mut sorted: Vec<_> = glyphs.iter().zip(1u32..).collect();
    sorted.sort_by_key(|((c, ..), _)| *c);
    for ((c, ..), glyph) in sorted {
        for value in [u32::from(*c), u32::from(*c), glyph] {
            cmap.extend(value.to_be_bytes());
        }
    }
    let name: Vec<u8> = family.encode_utf16().flat_map(u16::to_be_bytes).collect();
    // The family's and the PostScript name, which fontdb wants.
    let len = name.len() as u16;
    let mut names = be(&[0, 2, 30, 3, 1, 0x409, 1, len, 0, 3, 1, 0x409, 6, len, 0]);
    names.extend(name);
    let mut head = be(&[1, 0, 1, 0, 0, 0, 0x5F0F, 0x3CF5, 0, 1000]);
    head.extend([0; 16]);
    head.extend(be(&[0, 0, 500, 700, 0, 8, 2, 1, 0]));
    let mut hhea = be(&[1, 0, 800, (-200i16) as u16, 0, 1000]);
    hhea.extend([0; 22]);
    hhea.extend(be(&[count]));
    let mut maxp = be(&[1, 0, count]);
    maxp.extend([0; 26]);

    let tables: [(&[u8; 4], Vec<u8>); 8] = [
        (b"cmap", cmap),
        (b"glyf", glyf),
        (b"head", head),
        (b"hhea", hhea),
        (b"hmtx", hmtx),
        (b"loca", loca),
        (b"maxp", maxp),
        (b"name", names),
    ];
    let mut out = be(&[1, 0, tables.len() as u16, 128, 3, 0]);
    let mut at = 12 + 16 * tables.len();
    let mut data = Vec::new();
    for (tag, table) in tables {
        out.extend(tag);
        for value in [0, at as u32, table.len() as u32] {
            out.extend(value.to_be_bytes());
        }
        data.extend(&table);
        data.resize(data.len().next_multiple_of(4), 0);
        at = 12 + 16 * 8 + data.len();
    }
    out.extend(data);
    out
}

const TEXT: &str = " 0123456789AEMZaemz";

/// A font that writes text.
fn letters(family: &str) -> Vec<u8> {
    let glyphs: Vec<_> = TEXT.chars().map(|c| (c, 500, c != ' ')).collect();
    font(family, &glyphs)
}

/// An emoji font: digits for keycaps alone, and a space as wide as an emoji.
fn emoji(family: &str) -> Vec<u8> {
    let mut glyphs: Vec<_> = ('0'..='9').map(|c| (c, 0, false)).collect();
    glyphs.extend([(' ', 1245, false), ('😀', 1245, true)]);
    font(family, &glyphs)
}

/// A font for Arabic, without Latin letters.
fn arabic(family: &str) -> Vec<u8> {
    font(family, &[(' ', 300, false), ('ا', 400, true)])
}

#[test]
fn fonts_that_would_spoil_text_are_told() {
    assert_eq!(text_glyphs_in(&letters("A"), 0), TextGlyphs::All);
    assert_eq!(text_glyphs_in(&emoji("A"), 0), TextGlyphs::Spoiled);
    assert_eq!(text_glyphs_in(&arabic("A"), 0), TextGlyphs::Some);
    // Digits with a width, but nothing to see.
    let blank: Vec<_> = ('0'..='9').map(|c| (c, 1000, false)).collect();
    assert_eq!(text_glyphs_in(&font("A", &blank), 0), TextGlyphs::Spoiled);
    assert_eq!(text_glyphs_in(b"not a font", 0), TextGlyphs::Some);
}

fn only(files: Vec<Vec<u8>>) -> (blitz_dom::FontContext, Vec<FamilyId>) {
    let mut fonts = blitz_dom::FontContext {
        source_cache: SourceCache::new_shared(),
        collection: Collection::new(CollectionOptions {
            shared: false,
            system_fonts: false,
        }),
    };
    let ids = files
        .into_iter()
        .map(|file| {
            let added = fonts
                .collection
                .register_fonts(Blob::new(Arc::new(file)), None);
            added[0].0
        })
        .collect();
    (fonts, ids)
}

#[test]
fn an_emoji_font_goes_after_the_first_that_writes_text() {
    let order = |files: Vec<Vec<u8>>| {
        let (mut fonts, ids) = only(files);
        let generic = GenericFamily::Serif;
        fonts
            .collection
            .set_generic_families(generic, ids.iter().copied());
        put_text_families_first(&mut fonts);
        let now: Vec<usize> = fonts
            .collection
            .generic_families(generic)
            .map(|id| ids.iter().position(|i| *i == id).unwrap())
            .collect();
        now
    };
    // Here the list is replaced, where a system's would follow.
    assert_eq!(order(vec![emoji("E"), letters("L")]), [1]);
    assert_eq!(order(vec![emoji("E"), arabic("A"), letters("L")]), [1, 2]);
    // Nothing to correct, or nothing to correct it with.
    assert_eq!(order(vec![letters("L"), emoji("E")]), [0, 1]);
    assert_eq!(
        order(vec![arabic("A"), letters("L"), emoji("E")]),
        [0, 1, 2]
    );
    assert_eq!(order(vec![emoji("E"), arabic("A")]), [0, 1]);
}

/// Whatever this computer's fonts are set to.
#[test]
fn digits_are_written_in_the_systems_default_fonts() {
    let mut fonts = fonts();
    for generic in TEXT_FAMILIES {
        let families: Vec<_> = fonts.collection.generic_families(generic).collect();
        let glyphs: Vec<_> = families
            .iter()
            .map(|f| text_glyphs(&mut fonts, *f))
            .collect();
        let Some(all) = glyphs.iter().position(|g| *g == TextGlyphs::All) else {
            continue;
        };
        assert!(!glyphs[..all].contains(&TextGlyphs::Spoiled), "{generic:?}");
    }
}

#[test]
fn svg_text_isnt_set_in_an_emoji_font() {
    let mut db = Database::new();
    db.load_font_data(emoji("Smileys"));
    db.load_font_data(letters("Letters"));
    db.set_sans_serif_family("Smileys");
    db.set_serif_family("Letters");
    db.set_monospace_family("Smileys");
    correct_svg_defaults(&mut db, |generic| {
        assert_ne!(generic, GenericFamily::Serif);
        (generic == GenericFamily::SansSerif).then(|| "Letters".to_owned())
    });
    assert_eq!(db.family_name(&Family::SansSerif), "Letters");
    assert_eq!(db.family_name(&Family::Serif), "Letters");
    // No other to take.
    assert_eq!(db.family_name(&Family::Monospace), "Smileys");
}

/// However an email asks for its font: digits have a width of their own,
/// and a space is no wider than two of them.
#[test]
fn mail_shows_digits_in_whatever_font_it_asks_for() {
    if fonts().collection.family_names().count() < 2 {
        return;
    }
    let styles = [
        "",
        "font-family: serif",
        "font-family: sans-serif",
        "font-family: monospace",
        "font-family: system-ui",
        "font-family: Unheard Of",
        "font-family: Unheard Of, sans-serif",
    ];
    for style in styles {
        let html = format!(
            "<span id=a style='{style}'>0123456789</span><br><span id=b style='{style}'>1&nbsp;1</span>"
        );
        let mut email = super::super::document::EmailDocument::new(&html, false);
        email.layout(600);
        let width = |id: &str| {
            let id = email.doc.get_element_by_id(id).unwrap();
            email.doc.get_client_bounding_rect(id).unwrap().width
        };
        let (digits, spaced) = (width("a"), width("b"));
        assert!(digits > 40., "{style}: {digits}");
        assert!(spaced < digits / 10. * 4., "{style}: {spaced} {digits}");
    }
}

#[test]
fn a_chosen_emoji_font_is_found_before_the_systems_and_spoils_no_text() {
    let (mut fonts, ids) = only(vec![
        letters("Letters"),
        font("Signs", &[('©', 500, true), ('😀', 500, true)]),
        emoji("System Emoji"),
    ]);
    let generic = GenericFamily::SansSerif;
    fonts
        .collection
        .set_generic_families(generic, ids.into_iter());
    let chosen = FontData::new(Blob::new(Arc::new(emoji("Chosen"))), 0);
    put_emoji(&mut fonts, &chosen);
    let order: Vec<FamilyId> = fonts.collection.generic_families(generic).collect();
    let names: Vec<String> = order
        .into_iter()
        .map(|id| fonts.collection.family_name(id).unwrap().to_owned())
        .collect();
    assert_eq!(
        names,
        [
            "Picacho Emoji",
            "Letters",
            "Picacho Emoji Extras",
            "Signs",
            "Picacho Emoji All",
            "System Emoji"
        ]
    );
    // What comes before the letters has nothing to write them with.
    let mut covers = |name: &str, c: char| {
        let mut covered = false;
        let mut query = fonts.collection.query(&mut fonts.source_cache);
        query.set_families([name]);
        query.matches_with(|font| {
            covered |= font.in_unicode_range(c);
            fontique::QueryStatus::Continue
        });
        covered
    };
    assert!(covers("Picacho Emoji", '😀') && covers("Picacho Emoji", '❤'));
    assert!(!TEXT.chars().any(|c| covers("Picacho Emoji", c)));
    assert!(!covers("Picacho Emoji", '©') && !covers("Picacho Emoji", '↗'));
    assert!(covers("Picacho Emoji Extras", '1') && !covers("Picacho Emoji Extras", '↗'));
    // An email naming a system's emoji font gets the chosen one.
    let named = fonts.collection.family_by_name("apple color emoji");
    let data = named.unwrap().default_font().unwrap().load(None).unwrap();
    assert_eq!(data.as_ref(), chosen.data.as_ref());
}
