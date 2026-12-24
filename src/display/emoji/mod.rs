//! Emoji drawn in the font chosen in Settings → Appearance → Emoji, the
//! same on every system: Picacho shapes and paints them itself (`face`)
//! inside GPUI's text system (`text_system`), as the systems' own don't all
//! draw COLRv1 fonts, Sillymoji's kind. Emails' text finds the font by
//! itself (`html::set_emoji_font`).
mod face;
#[cfg(not(target_family = "wasm"))]
mod platform;
#[cfg_attr(target_family = "wasm", allow(dead_code))]
mod text_system;

pub(crate) use face::Face;
#[cfg(not(target_family = "wasm"))]
pub use platform::platform;

use gpui::FontId;
use std::sync::{Arc, PoisonError, RwLock};

/// The first of the font ids given to emoji fonts, past any the system's
/// text system counts to.
const FIRST_ID: usize = 1 << 30;

#[derive(Default)]
struct Fonts {
    /// Every font chosen while Picacho runs, a font's id its place here:
    /// lines laid out with an earlier one may still be painted.
    faces: Vec<Arc<Face>>,
    current: Option<usize>,
}

static FONTS: RwLock<Fonts> = RwLock::new(Fonts {
    faces: Vec::new(),
    current: None,
});

/// Draws emoji in `face` from now on (None: as the system does), in the
/// interface and in emails opened from here. Lines already laid out change
/// once GPUI forgets them (`refresh`).
pub(crate) fn set(face: Option<Arc<Face>>) {
    crate::display::html::set_emoji_font(face.as_ref().map(|f| f.font().clone()));
    let mut fonts = FONTS.write().unwrap_or_else(PoisonError::into_inner);
    fonts.current = face.map(|face| {
        let same = |f: &Arc<Face>| {
            let (known, new) = (f.font(), face.font());
            known.index == new.index && known.data.as_ref() == new.data.as_ref()
        };
        fonts.faces.iter().position(same).unwrap_or_else(|| {
            fonts.faces.push(face);
            fonts.faces.len() - 1
        })
    });
}

/// Lays out every line again, with the font `set` last.
pub(crate) fn refresh(cx: &mut gpui::App) {
    // Adding fonts, even none, is what empties GPUI's cache of lines.
    if let Err(e) = cx.text_system().add_fonts(Vec::new()) {
        eprintln!("Picacho: couldn't lay out text again: {e:#}");
    }
    cx.refresh_windows();
}

fn current() -> Option<(FontId, Arc<Face>)> {
    let fonts = FONTS.read().unwrap_or_else(PoisonError::into_inner);
    let at = fonts.current?;
    Some((FontId(FIRST_ID + at), fonts.faces.get(at)?.clone()))
}

fn face(id: FontId) -> Option<Arc<Face>> {
    let at = id.0.checked_sub(FIRST_ID)?;
    let fonts = FONTS.read().unwrap_or_else(PoisonError::into_inner);
    fonts.faces.get(at).cloned()
}

#[cfg(test)]
mod tests;
