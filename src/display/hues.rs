//! The interface's secondary colors: a fixed set of hues that tell things
//! apart (inbox categories, people's initials, the Summary's widgets, the
//! sidebar's views), so the accent is left for what is chosen, current or
//! can be acted on.
//!
//! Each hue has an `ink` for text and icons (4.5:1 on the surfaces and on
//! its own tint), a `solid` for dots and bars (3:1 on the surfaces), and a
//! `tint` worked out from the palette's raised color, so a theme's
//! background carries through.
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
    #[cfg(test)]
    pub(super) const ALL: [Self; 10] = [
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
    ];

    /// (ink, solid) on light and on dark backgrounds.
    fn pair(self, dark: bool) -> (u32, u32) {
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
        }
    }

    /// Text and icons in this hue.
    pub(super) fn ink(self, c: Colors) -> u32 {
        self.pair(c.dark).0
    }

    /// Dots, bars and stripes in this hue.
    pub(super) fn solid(self, c: Colors) -> u32 {
        self.pair(c.dark).1
    }

    /// A background in this hue, for a chip, a badge or an icon's circle.
    pub(super) fn tint(self, c: Colors) -> u32 {
        theme::mix(c.raised, self.solid(c), if c.dark { 0.26 } else { 0.14 })
    }

    /// The hue for the `index`th person (see `avatar`, `person_index`).
    pub(super) fn person(index: usize) -> Self {
        PEOPLE[index % PEOPLE.len()]
    }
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
    fn neighbouring_people_differ() {
        for i in 0..PEOPLE.len() {
            assert_ne!(Hue::person(i), Hue::person(i + 1));
            assert_ne!(Hue::person(i), Hue::Red);
        }
    }
}
