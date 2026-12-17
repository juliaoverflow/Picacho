//! The interface's secondary colors: a fixed set of hues that tell things
//! apart (inbox categories, people's initials, the Summary's widgets, the
//! sidebar's views), so the accent is left for what is chosen, current or
//! can be acted on.
//!
//! Each hue has an `ink` for text and icons (4.5:1 on the surfaces and on
//! its own tint), a `solid` for dots and bars (3:1 on the surfaces), and a
//! `tint` worked out from the palette's raised color. They live in
//! `Colors::hues` (a [`Palette`]), so a theme can give any of them
//! (`theme::Token::Hue*`): it gives the solid, and the ink is worked out
//! from it ([`Palette::settle`]).
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Hue {
    Green,
    Teal,
    Sky,
    Blue,
    Indigo,
    Violet,
    Pink,
    Red,
    Orange,
    Amber,
    Lime,
    Brown,
    Slate,
    Fuchsia,
}

/// The hues initials are drawn in, by a person's index: neighbours far
/// apart, red left out (it reads as an error).
const PEOPLE: [Hue; 9] = [
    Hue::Blue,
    Hue::Orange,
    Hue::Violet,
    Hue::Teal,
    Hue::Pink,
    Hue::Amber,
    Hue::Indigo,
    Hue::Green,
    Hue::Sky,
];

impl Hue {
    pub(super) const ALL: [Self; 14] = [
        Self::Green,
        Self::Teal,
        Self::Sky,
        Self::Blue,
        Self::Indigo,
        Self::Violet,
        Self::Pink,
        Self::Red,
        Self::Orange,
        Self::Amber,
        Self::Lime,
        Self::Brown,
        Self::Slate,
        Self::Fuchsia,
    ];

    /// Picacho's own (ink, solid) on light and on dark backgrounds.
    fn builtin(self, dark: bool) -> (u32, u32) {
        match (self, dark) {
            (Self::Green, false) => (0x1d6f45, 0x2f9a62),
            (Self::Green, true) => (0x86d7a8, 0x4cbf80),
            (Self::Teal, false) => (0x0d6b69, 0x1a9a92),
            (Self::Teal, true) => (0x72d3c9, 0x34b5a9),
            (Self::Sky, false) => (0x0b628c, 0x1a8ac2),
            (Self::Sky, true) => (0x84c9ee, 0x45a9e0),
            (Self::Blue, false) => (0x2a55ad, 0x3d6fd8),
            (Self::Blue, true) => (0x9dbaf6, 0x5f8df0),
            (Self::Indigo, false) => (0x4846ad, 0x5f62e0),
            (Self::Indigo, true) => (0xb0b2f6, 0x7f84f0),
            (Self::Violet, false) => (0x6b3fa8, 0x8a5ce0),
            (Self::Violet, true) => (0xc9adf4, 0xa07af0),
            (Self::Pink, false) => (0xa02c64, 0xd24c8a),
            (Self::Pink, true) => (0xf3a6ca, 0xe06ea6),
            (Self::Red, false) => (0xab2f34, 0xd74b4b),
            (Self::Red, true) => (0xf5a5a5, 0xe66a6a),
            (Self::Orange, false) => (0x9c4810, 0xc9631c),
            (Self::Orange, true) => (0xf6bb8e, 0xec8f45),
            (Self::Amber, false) => (0x80560a, 0xa87308),
            (Self::Amber, true) => (0xf0cd80, 0xd8a62a),
            (Self::Lime, false) => (0x4a6610, 0x5f8a12),
            (Self::Lime, true) => (0xc2e08a, 0x95c43a),
            (Self::Brown, false) => (0x7a4a2a, 0x9a6640),
            (Self::Brown, true) => (0xe0bc9c, 0xc08d62),
            (Self::Slate, false) => (0x45556b, 0x64748b),
            (Self::Slate, true) => (0xbcc8d8, 0x8a9bb3),
            (Self::Fuchsia, false) => (0x8e2a8b, 0xb53fb2),
            (Self::Fuchsia, true) => (0xf0a8ee, 0xd86ad6),
        }
    }

    /// Text and icons in this hue.
    pub(super) fn ink(self, c: Colors) -> u32 {
        c.hues.ink[self as usize]
    }

    /// Dots, bars and stripes in this hue.
    pub(super) fn solid(self, c: Colors) -> u32 {
        c.hues.solid[self as usize]
    }

    /// A background in this hue, for a chip, a badge or an icon's circle.
    pub(super) fn tint(self, c: Colors) -> u32 {
        tint_of(self.solid(c), c.raised, c.dark)
    }

    /// The hue for the `index`th person (see `avatar`, `person_index`).
    pub(super) fn person(index: usize) -> Self {
        PEOPLE[index % PEOPLE.len()]
    }
}

fn tint_of(solid: u32, raised: u32, dark: bool) -> u32 {
    theme::mix(raised, solid, if dark { 0.26 } else { 0.14 })
}

/// Every hue's ink and solid, by `Hue as usize`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Palette {
    pub(super) ink: [u32; Hue::ALL.len()],
    pub(super) solid: [u32; Hue::ALL.len()],
}

impl Palette {
    pub(super) fn builtin(dark: bool) -> Self {
        let pairs = Hue::ALL.map(|h| h.builtin(dark));
        Self {
            ink: pairs.map(|p| p.0),
            solid: pairs.map(|p| p.1),
        }
    }

    /// Works each hue's ink out again where a theme changed what it's
    /// drawn on or gave its solid (`given`): the solid itself where it
    /// reads, else moved toward `text` until it does.
    pub(super) fn settle(&mut self, given: impl Fn(Hue) -> bool, c: &Colors) {
        for hue in Hue::ALL {
            let i = hue as usize;
            let start = if given(hue) {
                self.solid[i]
            } else {
                self.ink[i]
            };
            let backs = [
                c.bg,
                c.surface,
                c.raised,
                tint_of(self.solid[i], c.raised, c.dark),
            ];
            self.ink[i] = readable(start, &backs, c.text);
        }
    }
}

/// `color`, or the least of it moved toward `toward` that reads at 4.5:1
/// on every one of `backs`.
fn readable(color: u32, backs: &[u32], toward: u32) -> u32 {
    let reads = |fore: u32| backs.iter().all(|&b| theme::contrast(fore, b) >= 4.5);
    (0..=20)
        .map(|step| theme::mix(color, toward, step as f32 / 20.))
        .find(|&c| reads(c))
        .unwrap_or(toward)
}

/// A person's index for `Hue::person`, the same for the same name or
/// address wherever it's drawn.
pub(super) fn person_index(key: &str) -> usize {
    key.trim()
        .bytes()
        .map(|b| b.to_ascii_lowercase())
        .fold(0usize, |h, b| h.wrapping_mul(31).wrapping_add(b as usize))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;

    #[test]
    fn every_hue_reads_on_picachos_own_palettes() {
        for dark in [false, true] {
            let c = Colors::builtin(dark, Accent::Green);
            for hue in Hue::ALL {
                let (ink, solid, tint) = (hue.ink(c), hue.solid(c), hue.tint(c));
                for back in [c.bg, c.surface, c.raised, tint] {
                    let ratio = theme::contrast(ink, back);
                    assert!(
                        ratio >= 4.5,
                        "{hue:?} ink on {back:06x}, dark {dark}: {ratio}"
                    );
                }
                for back in [c.bg, c.surface] {
                    let ratio = theme::contrast(solid, back);
                    assert!(ratio >= 3., "{hue:?} solid, dark {dark}: {ratio}");
                }
            }
        }
    }

    #[test]
    fn a_hue_a_theme_gives_is_made_to_read() {
        for dark in [false, true] {
            let mut c = Colors::builtin(dark, Accent::Green);
            // Too pale on light surfaces, too dark on dark ones.
            let given = if dark { 0x202060 } else { 0xc8d0ff };
            c.hues.solid[Hue::Blue as usize] = given;
            let mut hues = c.hues;
            hues.settle(|h| h == Hue::Blue, &c);
            c.hues = hues;
            assert_eq!(Hue::Blue.solid(c), given);
            for back in [c.bg, c.surface, c.raised, Hue::Blue.tint(c)] {
                assert!(
                    theme::contrast(Hue::Blue.ink(c), back) >= 4.5,
                    "dark {dark}"
                );
            }
            // The others keep Picacho's own.
            assert_eq!(
                c.hues.ink[Hue::Red as usize],
                Palette::builtin(dark).ink[Hue::Red as usize]
            );
        }
        // A solid that reads already is its own ink.
        let mut c = Colors::builtin(false, Accent::Green);
        c.hues.solid[Hue::Teal as usize] = 0x0d4d4b;
        let mut hues = c.hues;
        hues.settle(|h| h == Hue::Teal, &c);
        assert_eq!(hues.ink[Hue::Teal as usize], 0x0d4d4b);
    }

    #[test]
    fn neighbouring_people_differ() {
        for i in 0..PEOPLE.len() {
            assert_ne!(Hue::person(i), Hue::person(i + 1));
            assert_ne!(Hue::person(i), Hue::Red);
        }
    }
}
