//! CSS, as far as it decides whether a reader sees an element's text
//! (`text::sanitize_html`): mail that hides instructions for machines hides
//! them with styles, so a message's own style sheets and inline styles are
//! applied as a mail client applies them, and text no reader would see is
//! left out.
//!
//! - The cascade: the browser's defaults that matter (`[hidden]`, links'
//!   colour, `<mark>`), HTML's presentational attributes (`bgcolor`,
//!   `<font color>`, `<body text>`), then author rules by cascade layer,
//!   specificity and order, inline styles, animations' end states
//!   (`@keyframes` with `forwards`, or `backwards` with a long delay), and
//!   `!important` declarations (layers reversed), as CSS orders them.
//!   Custom properties (`--x`, `var()`, `@property`'s initial values) are
//!   inherited and substituted.
//! - Selectors: compounds of type, `*`, `#id`, `.class` and attribute
//!   selectors (every operator), the four combinators, structural
//!   pseudo-classes (`:nth-child(An+B of S)`, `:first-of-type`, `:root`,
//!   `:empty`…), `:is`/`:where`/`:not`/`:has`, `:lang`, `:dir`, `:link`,
//!   form states from attributes, CSS nesting (`&`) and escapes. States a
//!   message at rest isn't in (`:hover`, `:focus`, `:visited`…) never
//!   match; what can't be told here (`:invalid`, a vendor's own) counts as
//!   matching, as does everything past the matching budget
//!   (`MATCH_BUDGET`): uncertain styles hide rather than show. A selector
//!   a browser would refuse (an unknown pseudo-class) is ignored, as it
//!   ignores it.
//! - At-rules: `@media` is evaluated for two screens (`SCREENS`: a phone
//!   and a computer); text counts as seen where either would show it.
//!   `@supports`, `@layer`, `@container`, `@scope`, nested rules, `@import`
//!   of `data:` style sheets and `<style media>` are read; style sheets on
//!   the web (`<link rel=stylesheet>`, `@import url(https:…)`) are never
//!   loaded, and are counted (`Styles::remote`) so a reader knows hiding
//!   done there wasn't seen.
//! - What hides: `display: none`, `content-visibility: hidden`, opacity
//!   (with `filter: opacity()`, multiplied down the tree), a box of at
//!   most `TINY_BOX` px that doesn't show what overflows, being moved more
//!   than `FAR_PX` off the page (positions, margins, `text-indent`,
//!   `translate`), clipping to nothing (`clip`, `clip-path`), scaling to
//!   nothing (`transform`, `scale`, inline elements too); and for text, `visibility`, sizes
//!   under `TINY_PX` (relative sizes, `font`'s shorthand), and a colour
//!   (with its alpha and the opacity above it) whose contrast with what's
//!   behind it is under `MIN_CONTRAST` (`-webkit-text-fill-color` too).
//!   Text over a picture can't be judged without the picture, which is
//!   never loaded: it is kept.
//!
//! Everything is bounded: the style sheets read (`MAX_SHEET_BYTES`), the
//! rules kept (`MAX_RULES`), declarations, values, custom properties and
//! their substitution, nesting, and the work matching selectors does.
use html5ever::Attribute;
use markup5ever_rcdom::{Handle, Node, NodeData};
use std::cmp::Reverse;
use std::collections::HashMap;
use std::rc::Rc;

/// The screens a message is read on (`SCREENS`).
pub const ENVS: usize = 2;
/// Which of the screens something applies to: a bit each.
type Mask = u8;
const EVERYWHERE: Mask = (1 << ENVS) - 1;

/// A screen a message is read on, as media queries ask about it.
#[derive(Clone, Copy, Debug)]
struct Screen {
    width: f32,
    height: f32,
    hover: bool,
    fine: bool,
    /// Device pixels per CSS pixel.
    ratio: f32,
}

/// A phone's and a computer's.
const SCREENS: [Screen; ENVS] = [
    Screen {
        width: 390.0,
        height: 844.0,
        hover: false,
        fine: false,
        ratio: 3.0,
    },
    Screen {
        width: 1280.0,
        height: 800.0,
        hover: true,
        fine: true,
        ratio: 2.0,
    },
];

/// Style sheet text read, in bytes, `data:` imports included.
const MAX_SHEET_BYTES: usize = 512 * 1024;
/// Rules kept from a message's style sheets.
const MAX_RULES: usize = 4096;
/// Declarations kept of one block.
const MAX_DECLARATIONS: usize = 256;
/// The longest value read, in bytes.
const MAX_VALUE: usize = 4096;
/// Custom properties an element carries at most (the newest kept).
const MAX_VARS: usize = 256;
/// How deep `var()`s are followed, and blocks and `:is()`s nest.
const MAX_NESTING: usize = 16;
/// Selector matching's work for a whole message: past it, what a selector
/// needs beyond the element itself counts as matching.
const MATCH_BUDGET: usize = 4_000_000;
/// Text smaller than this, in px, isn't read.
pub const TINY_PX: f32 = 2.0;
/// A box no larger than this, in px, that doesn't show what overflows it,
/// shows nothing readable.
const TINY_BOX: f32 = 4.0;
/// Moved this far off the page (px), nothing of an element is seen.
const FAR_PX: f32 = 400.0;
/// Colours of less contrast than this (WCAG's ratio) can't be told apart.
const MIN_CONTRAST: f32 = 1.1;
/// Below this opacity nothing is seen.
const MIN_OPACITY: f32 = 0.02;

// ---------------------------------------------------------------------
// Colours and lengths
// ---------------------------------------------------------------------

/// A colour, as a style gives it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Paint {
    /// Red, green, blue and alpha.
    Rgba([u8; 4]),
    /// Something not worked out here (a picture, `color-mix()`): it decides
    /// nothing.
    Unknown,
}

impl Paint {
    const BLACK: Paint = Paint::Rgba([0, 0, 0, 255]);
    const WHITE: Paint = Paint::Rgba([255, 255, 255, 255]);
    const CLEAR: Paint = Paint::Rgba([0, 0, 0, 0]);

    fn rgb(rgb: u32) -> Paint {
        let [_, r, g, b] = rgb.to_be_bytes();
        Paint::Rgba([r, g, b, 255])
    }
}

/// CSS's named colours.
const NAMED: &[(&str, u32)] = &[
    ("aliceblue", 0xf0f8ff),
    ("antiquewhite", 0xfaebd7),
    ("aqua", 0x00ffff),
    ("aquamarine", 0x7fffd4),
    ("azure", 0xf0ffff),
    ("beige", 0xf5f5dc),
    ("bisque", 0xffe4c4),
    ("black", 0x000000),
    ("blanchedalmond", 0xffebcd),
    ("blue", 0x0000ff),
    ("blueviolet", 0x8a2be2),
    ("brown", 0xa52a2a),
    ("burlywood", 0xdeb887),
    ("cadetblue", 0x5f9ea0),
    ("chartreuse", 0x7fff00),
    ("chocolate", 0xd2691e),
    ("coral", 0xff7f50),
    ("cornflowerblue", 0x6495ed),
    ("cornsilk", 0xfff8dc),
    ("crimson", 0xdc143c),
    ("cyan", 0x00ffff),
    ("darkblue", 0x00008b),
    ("darkcyan", 0x008b8b),
    ("darkgoldenrod", 0xb8860b),
    ("darkgray", 0xa9a9a9),
    ("darkgreen", 0x006400),
    ("darkgrey", 0xa9a9a9),
    ("darkkhaki", 0xbdb76b),
    ("darkmagenta", 0x8b008b),
    ("darkolivegreen", 0x556b2f),
    ("darkorange", 0xff8c00),
    ("darkorchid", 0x9932cc),
    ("darkred", 0x8b0000),
    ("darksalmon", 0xe9967a),
    ("darkseagreen", 0x8fbc8f),
    ("darkslateblue", 0x483d8b),
    ("darkslategray", 0x2f4f4f),
    ("darkslategrey", 0x2f4f4f),
    ("darkturquoise", 0x00ced1),
    ("darkviolet", 0x9400d3),
    ("deeppink", 0xff1493),
    ("deepskyblue", 0x00bfff),
    ("dimgray", 0x696969),
    ("dimgrey", 0x696969),
    ("dodgerblue", 0x1e90ff),
    ("firebrick", 0xb22222),
    ("floralwhite", 0xfffaf0),
    ("forestgreen", 0x228b22),
    ("fuchsia", 0xff00ff),
    ("gainsboro", 0xdcdcdc),
    ("ghostwhite", 0xf8f8ff),
    ("gold", 0xffd700),
    ("goldenrod", 0xdaa520),
    ("gray", 0x808080),
    ("green", 0x008000),
    ("greenyellow", 0xadff2f),
    ("grey", 0x808080),
    ("honeydew", 0xf0fff0),
    ("hotpink", 0xff69b4),
    ("indianred", 0xcd5c5c),
    ("indigo", 0x4b0082),
    ("ivory", 0xfffff0),
    ("khaki", 0xf0e68c),
    ("lavender", 0xe6e6fa),
    ("lavenderblush", 0xfff0f5),
    ("lawngreen", 0x7cfc00),
    ("lemonchiffon", 0xfffacd),
    ("lightblue", 0xadd8e6),
    ("lightcoral", 0xf08080),
    ("lightcyan", 0xe0ffff),
    ("lightgoldenrodyellow", 0xfafad2),
    ("lightgray", 0xd3d3d3),
    ("lightgreen", 0x90ee90),
    ("lightgrey", 0xd3d3d3),
    ("lightpink", 0xffb6c1),
    ("lightsalmon", 0xffa07a),
    ("lightseagreen", 0x20b2aa),
    ("lightskyblue", 0x87cefa),
    ("lightslategray", 0x778899),
    ("lightslategrey", 0x778899),
    ("lightsteelblue", 0xb0c4de),
    ("lightyellow", 0xffffe0),
    ("lime", 0x00ff00),
    ("limegreen", 0x32cd32),
    ("linen", 0xfaf0e6),
    ("magenta", 0xff00ff),
    ("maroon", 0x800000),
    ("mediumaquamarine", 0x66cdaa),
    ("mediumblue", 0x0000cd),
    ("mediumorchid", 0xba55d3),
    ("mediumpurple", 0x9370db),
    ("mediumseagreen", 0x3cb371),
    ("mediumslateblue", 0x7b68ee),
    ("mediumspringgreen", 0x00fa9a),
    ("mediumturquoise", 0x48d1cc),
    ("mediumvioletred", 0xc71585),
    ("midnightblue", 0x191970),
    ("mintcream", 0xf5fffa),
    ("mistyrose", 0xffe4e1),
    ("moccasin", 0xffe4b5),
    ("navajowhite", 0xffdead),
    ("navy", 0x000080),
    ("oldlace", 0xfdf5e6),
    ("olive", 0x808000),
    ("olivedrab", 0x6b8e23),
    ("orange", 0xffa500),
    ("orangered", 0xff4500),
    ("orchid", 0xda70d6),
    ("palegoldenrod", 0xeee8aa),
    ("palegreen", 0x98fb98),
    ("paleturquoise", 0xafeeee),
    ("palevioletred", 0xdb7093),
    ("papayawhip", 0xffefd5),
    ("peachpuff", 0xffdab9),
    ("peru", 0xcd853f),
    ("pink", 0xffc0cb),
    ("plum", 0xdda0dd),
    ("powderblue", 0xb0e0e6),
    ("purple", 0x800080),
    ("rebeccapurple", 0x663399),
    ("red", 0xff0000),
    ("rosybrown", 0xbc8f8f),
    ("royalblue", 0x4169e1),
    ("saddlebrown", 0x8b4513),
    ("salmon", 0xfa8072),
    ("sandybrown", 0xf4a460),
    ("seagreen", 0x2e8b57),
    ("seashell", 0xfff5ee),
    ("sienna", 0xa0522d),
    ("silver", 0xc0c0c0),
    ("skyblue", 0x87ceeb),
    ("slateblue", 0x6a5acd),
    ("slategray", 0x708090),
    ("slategrey", 0x708090),
    ("snow", 0xfffafa),
    ("springgreen", 0x00ff7f),
    ("steelblue", 0x4682b4),
    ("tan", 0xd2b48c),
    ("teal", 0x008080),
    ("thistle", 0xd8bfd8),
    ("tomato", 0xff6347),
    ("turquoise", 0x40e0d0),
    ("violet", 0xee82ee),
    ("wheat", 0xf5deb3),
    ("white", 0xffffff),
    ("whitesmoke", 0xf5f5f5),
    ("yellow", 0xffff00),
    ("yellowgreen", 0x9acd32),
    // System colours, as a light page draws them.
    ("canvas", 0xffffff),
    ("canvastext", 0x000000),
    ("linktext", 0x0000ee),
    ("visitedtext", 0x551a8b),
    ("activetext", 0xff0000),
    ("buttonface", 0xf0f0f0),
    ("buttontext", 0x000000),
    ("buttonborder", 0x767676),
    ("field", 0xffffff),
    ("fieldtext", 0x000000),
    ("graytext", 0x6d6d6d),
    ("highlight", 0x3399ff),
    ("highlighttext", 0xffffff),
    ("mark", 0xffff00),
    ("marktext", 0x000000),
    ("window", 0xffffff),
    ("windowtext", 0x000000),
];

/// The numbers in a colour function's arguments (`rgb(1 2 3 / 50%)`).
fn arguments(inside: &str) -> Vec<&str> {
    inside
        .split([',', ' ', '/', '\t', '\n'])
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .collect()
}

/// An alpha: a number from 0 to 1, or a percentage.
fn alpha(value: &str) -> Option<f32> {
    let a = match value.strip_suffix('%') {
        Some(pct) => pct.parse::<f32>().ok()? / 100.0,
        None => value.parse::<f32>().ok()?,
    };
    a.is_finite().then(|| a.clamp(0.0, 1.0))
}

/// A colour named, written as hex or as `rgb()`, `rgba()`, `hsl()` or
/// `hsla()`; `None` for what leaves the colour as it was (`inherit`,
/// `currentcolor`), `Unknown` for one not worked out here.
pub fn paint(value: &str) -> Option<Paint> {
    let v = value.trim().to_ascii_lowercase();
    let v = v.as_str();
    match v {
        "" | "inherit" | "unset" | "revert" | "revert-layer" | "currentcolor" => return None,
        "initial" => return Some(Paint::BLACK),
        "transparent" => return Some(Paint::CLEAR),
        _ => {}
    }
    if let Some(hex) = v.strip_prefix('#') {
        let digit = |i: usize, len: usize| u8::from_str_radix(hex.get(i..i + len)?, 16).ok();
        let short = |i: usize| digit(i, 1).map(|d| d * 17);
        return Some(match hex.len() {
            3 | 4 => match (short(0), short(1), short(2), short(3)) {
                (Some(r), Some(g), Some(b), a) if hex.len() == 3 || a.is_some() => {
                    Paint::Rgba([r, g, b, a.unwrap_or(255)])
                }
                _ => Paint::Unknown,
            },
            6 | 8 => match (digit(0, 2), digit(2, 2), digit(4, 2), digit(6, 2)) {
                (Some(r), Some(g), Some(b), a) if hex.len() == 6 || a.is_some() => {
                    Paint::Rgba([r, g, b, a.unwrap_or(255)])
                }
                _ => Paint::Unknown,
            },
            _ => Paint::Unknown,
        });
    }
    let function = |name: &str| {
        v.strip_prefix(name)
            .and_then(|rest| rest.strip_prefix('('))
            .and_then(|rest| rest.strip_suffix(')'))
    };
    if let Some(inside) = function("rgba").or_else(|| function("rgb")) {
        let parts = arguments(inside);
        let channel = |p: &str| -> Option<u8> {
            let n = match p.strip_suffix('%') {
                Some(pct) => pct.parse::<f32>().ok()? * 2.55,
                None => p.parse::<f32>().ok()?,
            };
            n.is_finite().then(|| n.clamp(0.0, 255.0).round() as u8)
        };
        let a = match parts.get(3) {
            Some(a) => alpha(a),
            None => Some(1.0),
        };
        return Some(
            match (
                parts.first().and_then(|p| channel(p)),
                parts.get(1).and_then(|p| channel(p)),
                parts.get(2).and_then(|p| channel(p)),
                a,
            ) {
                (Some(r), Some(g), Some(b), Some(a)) if parts.len() <= 4 => {
                    Paint::Rgba([r, g, b, (a * 255.0).round() as u8])
                }
                _ => Paint::Unknown,
            },
        );
    }
    if let Some(inside) = function("hsla").or_else(|| function("hsl")) {
        let parts = arguments(inside);
        let hue = parts.first().and_then(|h| {
            let (n, unit) = split_number(h)?;
            Some(match unit {
                "" | "deg" => n,
                "rad" => n.to_degrees(),
                "grad" => n * 0.9,
                "turn" => n * 360.0,
                _ => return None,
            })
        });
        let part = |i: usize| {
            parts
                .get(i)
                .and_then(|p| p.trim_end_matches('%').parse::<f32>().ok())
                .filter(|n| n.is_finite())
                .map(|n| (n / 100.0).clamp(0.0, 1.0))
        };
        let a = match parts.get(3) {
            Some(a) => alpha(a),
            None => Some(1.0),
        };
        return Some(match (hue, part(1), part(2), a) {
            (Some(h), Some(s), Some(l), Some(a)) if h.is_finite() && parts.len() <= 4 => {
                let [r, g, b] = hsl_to_rgb(h, s, l);
                Paint::Rgba([r, g, b, (a * 255.0).round() as u8])
            }
            _ => Paint::Unknown,
        });
    }
    Some(
        NAMED
            .iter()
            .find(|(name, _)| *name == v)
            .map_or(Paint::Unknown, |(_, rgb)| Paint::rgb(*rgb)),
    )
}

/// `paint` for an HTML attribute (`bgcolor="fff"`), which may leave out
/// the `#`.
fn attribute_paint(value: &str) -> Option<Paint> {
    let v = value.trim();
    let hex = (v.len() == 3 || v.len() == 6) && v.bytes().all(|b| b.is_ascii_hexdigit());
    if hex {
        paint(&format!("#{v}"))
    } else {
        paint(v)
    }
}

/// HSL (hue in degrees, saturation and lightness 0 to 1) as RGB.
fn hsl_to_rgb(h: f32, s: f32, l: f32) -> [u8; 3] {
    let h = h.rem_euclid(360.0) / 360.0;
    let q = if l < 0.5 {
        l * (1.0 + s)
    } else {
        l + s - l * s
    };
    let p = 2.0 * l - q;
    let channel = |t: f32| {
        let t = t.rem_euclid(1.0);
        let v = if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        };
        (v * 255.0).round().clamp(0.0, 255.0) as u8
    };
    [channel(h + 1.0 / 3.0), channel(h), channel(h - 1.0 / 3.0)]
}

/// WCAG's relative luminance of a colour.
fn luminance([r, g, b]: [u8; 3]) -> f32 {
    let linear = |c: u8| {
        let c = f32::from(c) / 255.0;
        if c <= 0.03928 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b)
}

/// WCAG's contrast ratio of two colours, from 1 (the same) to 21.
pub fn contrast(a: [u8; 3], b: [u8; 3]) -> f32 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// `fg` drawn at `alpha` over `bg`.
fn blend(fg: [u8; 3], alpha: f32, bg: [u8; 3]) -> [u8; 3] {
    let mix = |f: u8, b: u8| {
        (f32::from(f) * alpha + f32::from(b) * (1.0 - alpha))
            .round()
            .clamp(0.0, 255.0) as u8
    };
    [mix(fg[0], bg[0]), mix(fg[1], bg[1]), mix(fg[2], bg[2])]
}

/// A number and its unit (`-12.5px` → -12.5, "px").
fn split_number(value: &str) -> Option<(f32, &str)> {
    let value = value.trim();
    let mut end = 0;
    for (i, c) in value.char_indices() {
        let sign = (c == '-' || c == '+') && (i == 0 || value[..i].ends_with(['e', 'E']));
        let exponent = (c == 'e' || c == 'E')
            && i > 0
            && value[i + 1..]
                .chars()
                .next()
                .is_some_and(|n| n.is_ascii_digit() || n == '-' || n == '+');
        if c.is_ascii_digit() || c == '.' || sign || exponent {
            end = i + 1;
        } else {
            break;
        }
    }
    let n: f32 = value[..end].parse().ok()?;
    n.is_finite().then(|| (n, value[end..].trim()))
}

/// What lengths are measured against.
#[derive(Clone, Copy, Debug)]
pub struct Measure {
    /// The element's font size (em), in px.
    pub font: f32,
    screen: Screen,
    /// What a percentage is of, in px, where that's known.
    pub percent_of: Option<f32>,
}

impl Measure {
    /// On screen `env`, with `font` px text and percentages of `percent_of`.
    pub fn on(env: usize, font: f32, percent_of: Option<f32>) -> Self {
        Self {
            font,
            screen: SCREENS[env.min(ENVS - 1)],
            percent_of,
        }
    }

    fn unit(&self, n: f32, unit: &str) -> Option<f32> {
        let (w, h) = (self.screen.width, self.screen.height);
        Some(match unit {
            "" if n == 0.0 => 0.0,
            "px" => n,
            "pt" => n * 4.0 / 3.0,
            "pc" => n * 16.0,
            "in" => n * 96.0,
            "cm" => n * 96.0 / 2.54,
            "mm" => n * 96.0 / 25.4,
            "q" => n * 96.0 / 101.6,
            "em" => n * self.font,
            "rem" => n * 16.0,
            "ex" | "ch" | "cap" | "ic" => n * self.font / 2.0,
            "lh" => n * self.font * 1.2,
            "rlh" => n * 19.2,
            "vw" | "svw" | "lvw" | "dvw" => n * w / 100.0,
            "vh" | "svh" | "lvh" | "dvh" => n * h / 100.0,
            "vmin" | "svmin" | "lvmin" | "dvmin" => n * w.min(h) / 100.0,
            "vmax" | "svmax" | "lvmax" | "dvmax" => n * w.max(h) / 100.0,
            "%" => n * self.percent_of? / 100.0,
            _ => return None,
        })
    }
}

/// A length in CSS pixels: units, percentages where `measure` knows what
/// of, and `calc()`, `min()`, `max()` and `clamp()` of them; `None` for
/// what isn't one (`auto`).
pub fn length(value: &str, measure: &Measure) -> Option<f32> {
    let mut calc = Calc {
        text: value.trim().as_bytes(),
        at: 0,
        measure,
        depth: 0,
    };
    let n = calc.sum()?;
    calc.space();
    // A number without a unit is no length, but 0.
    let unitless = !value.bytes().any(|b| b.is_ascii_alphabetic() || b == b'%');
    (calc.at == calc.text.len() && n.is_finite() && !(unitless && n != 0.0)).then_some(n)
}

/// `length`'s reader of calculations.
struct Calc<'a> {
    text: &'a [u8],
    at: usize,
    measure: &'a Measure,
    depth: usize,
}

impl Calc<'_> {
    fn space(&mut self) {
        while self.text.get(self.at).is_some_and(u8::is_ascii_whitespace) {
            self.at += 1;
        }
    }

    fn eat(&mut self, byte: u8) -> bool {
        self.space();
        let found = self.text.get(self.at) == Some(&byte);
        self.at += usize::from(found);
        found
    }

    fn sum(&mut self) -> Option<f32> {
        let mut n = self.product()?;
        loop {
            self.space();
            match self.text.get(self.at) {
                Some(b'+') => {
                    self.at += 1;
                    n += self.product()?;
                }
                Some(b'-')
                    if self
                        .text
                        .get(self.at + 1)
                        .is_some_and(u8::is_ascii_whitespace) =>
                {
                    self.at += 1;
                    n -= self.product()?;
                }
                _ => return Some(n),
            }
        }
    }

    fn product(&mut self) -> Option<f32> {
        let mut n = self.factor()?;
        loop {
            if self.eat(b'*') {
                n *= self.factor()?;
            } else if self.eat(b'/') {
                let d = self.factor()?;
                if d == 0.0 {
                    return None;
                }
                n /= d;
            } else {
                return Some(n);
            }
        }
    }

    fn factor(&mut self) -> Option<f32> {
        self.space();
        self.depth += 1;
        if self.depth > MAX_NESTING * 4 {
            return None;
        }
        let rest = std::str::from_utf8(&self.text[self.at..]).ok()?;
        let n = if self.eat(b'(') {
            let n = self.sum()?;
            self.eat(b')').then_some(n)?
        } else if let Some(name) = ["calc(", "min(", "max(", "clamp("]
            .iter()
            .find(|f| rest.starts_with(**f))
        {
            self.at += name.len();
            let mut args = vec![self.sum()?];
            while self.eat(b',') {
                args.push(self.sum()?);
            }
            if !self.eat(b')') {
                return None;
            }
            match (*name, args.as_slice()) {
                ("calc(", [n]) => *n,
                ("min(", args) => args.iter().copied().fold(f32::INFINITY, f32::min),
                ("max(", args) => args.iter().copied().fold(f32::NEG_INFINITY, f32::max),
                ("clamp(", [low, n, high]) => n.min(*high).max(*low),
                _ => return None,
            }
        } else if self.eat(b'-') {
            -self.factor()?
        } else {
            // A number then its unit, stopping before an operator.
            let end = rest
                .find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '.' | '%')))
                .unwrap_or(rest.len());
            let (n, unit) = split_number(&rest[..end])?;
            self.at += end;
            match unit {
                "" => n,
                unit => self.measure.unit(n, unit)?,
            }
        };
        self.depth -= 1;
        Some(n)
    }
}

/// A duration in seconds (`2s`, `150ms`).
fn seconds(token: &str) -> Option<f32> {
    let (n, unit) = split_number(token)?;
    match unit {
        "s" => Some(n),
        "ms" => Some(n / 1000.0),
        _ => None,
    }
}

// ---------------------------------------------------------------------
// Style sheets: statements, declarations and at-rules
// ---------------------------------------------------------------------

/// `css` without comments and HTML's comment markers.
fn uncommented(css: &str) -> String {
    let mut plain = String::with_capacity(css.len());
    let mut rest = css;
    while let Some(at) = rest.find("/*") {
        plain.push_str(&rest[..at]);
        plain.push(' ');
        rest = rest[at + 2..]
            .find("*/")
            .map_or("", |end| &rest[at + 2 + end + 2..]);
    }
    plain.push_str(rest);
    plain.replace("<!--", " ").replace("-->", " ")
}

/// A statement of a style sheet or block: a declaration or at-rule ended
/// by `;` (`block` `None`), or a rule or at-rule with its block.
struct Statement<'a> {
    prelude: &'a str,
    block: Option<&'a str>,
}

/// `text`'s statements, at most `MAX_RULES * 4`, quotes and nested blocks
/// respected. Linear in `text`'s length.
fn statements(text: &str) -> Vec<Statement<'_>> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut start = 0;
    let mut i = 0;
    let mut quote: Option<u8> = None;
    let mut parens = 0usize;
    while i < bytes.len() && out.len() < MAX_RULES * 4 {
        let b = bytes[i];
        if let Some(q) = quote {
            if b == b'\\' {
                i += 1;
            } else if b == q {
                quote = None;
            }
            i += 1;
            continue;
        }
        match b {
            b'"' | b'\'' => quote = Some(b),
            b'\\' => i += 1,
            b'(' => parens += 1,
            b')' => parens = parens.saturating_sub(1),
            b';' if parens == 0 => {
                out.push(Statement {
                    prelude: &text[start..i],
                    block: None,
                });
                start = i + 1;
            }
            b'}' => start = i + 1,
            b'{' => {
                let close = matching_brace(bytes, i);
                out.push(Statement {
                    prelude: &text[start..i],
                    block: Some(&text[i + 1..close.min(bytes.len())]),
                });
                i = close;
                start = i + 1;
                parens = 0;
            }
            _ => {}
        }
        i += 1;
    }
    if start < bytes.len() && !text[start..].trim().is_empty() && out.len() < MAX_RULES * 4 {
        out.push(Statement {
            prelude: &text[start..],
            block: None,
        });
    }
    out.retain(|s| !s.prelude.trim().is_empty() || s.block.is_some());
    out
}

/// Where the block opened at `open` (a `{`) closes: its `}`, or the end.
fn matching_brace(bytes: &[u8], open: usize) -> usize {
    let mut depth = 0usize;
    let mut quote: Option<u8> = None;
    let mut i = open;
    while i < bytes.len() {
        let b = bytes[i];
        if let Some(q) = quote {
            if b == b'\\' {
                i += 1;
            } else if b == q {
                quote = None;
            }
        } else {
            match b {
                b'"' | b'\'' => quote = Some(b),
                b'\\' => i += 1,
                b'{' => depth += 1,
                b'}' => {
                    depth -= 1;
                    if depth == 0 {
                        return i;
                    }
                }
                _ => {}
            }
        }
        i += 1;
    }
    bytes.len()
}

/// A declaration: a property, lowercase, and its value.
#[derive(Clone, Debug, PartialEq)]
pub struct Decl {
    name: Box<str>,
    value: Box<str>,
    important: bool,
}

/// The properties read: what can hide an element or its text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Prop {
    Display,
    Visibility,
    Opacity,
    Filter,
    FontSize,
    Color,
    TextFill,
    BackgroundColor,
    BackgroundImage,
    BackgroundClip,
    Height,
    MaxHeight,
    Width,
    MaxWidth,
    OverflowX,
    OverflowY,
    Position,
    Left,
    Top,
    Right,
    Bottom,
    MarginLeft,
    MarginTop,
    TextIndent,
    Clip,
    ClipPath,
    Transform,
    Scale,
    Translate,
    ContentVisibility,
    AnimationName,
    AnimationFillMode,
    AnimationDuration,
    AnimationDelay,
}

const PROPS: usize = 34;

impl Prop {
    fn named(name: &str) -> Option<Prop> {
        Some(match name {
            "display" => Prop::Display,
            "visibility" => Prop::Visibility,
            "opacity" => Prop::Opacity,
            "filter" | "-webkit-filter" => Prop::Filter,
            "font-size" => Prop::FontSize,
            "color" => Prop::Color,
            "-webkit-text-fill-color" => Prop::TextFill,
            "background-color" => Prop::BackgroundColor,
            "background-image" => Prop::BackgroundImage,
            "background-clip" | "-webkit-background-clip" => Prop::BackgroundClip,
            "height" => Prop::Height,
            "max-height" => Prop::MaxHeight,
            "width" => Prop::Width,
            "max-width" => Prop::MaxWidth,
            "overflow-x" => Prop::OverflowX,
            "overflow-y" => Prop::OverflowY,
            "position" => Prop::Position,
            "left" => Prop::Left,
            "top" => Prop::Top,
            "right" => Prop::Right,
            "bottom" => Prop::Bottom,
            "margin-left" => Prop::MarginLeft,
            "margin-top" => Prop::MarginTop,
            "text-indent" => Prop::TextIndent,
            "clip" => Prop::Clip,
            "clip-path" | "-webkit-clip-path" => Prop::ClipPath,
            "transform" | "-webkit-transform" => Prop::Transform,
            "scale" => Prop::Scale,
            "translate" => Prop::Translate,
            "content-visibility" => Prop::ContentVisibility,
            "animation-name" | "-webkit-animation-name" => Prop::AnimationName,
            "animation-fill-mode" | "-webkit-animation-fill-mode" => Prop::AnimationFillMode,
            "animation-duration" | "-webkit-animation-duration" => Prop::AnimationDuration,
            "animation-delay" | "-webkit-animation-delay" => Prop::AnimationDelay,
            _ => return None,
        })
    }
}

/// Shorthands read: they set some of `Prop`'s.
const SHORTHANDS: &[&str] = &[
    "background",
    "font",
    "margin",
    "inset",
    "overflow",
    "animation",
    "-webkit-animation",
];

/// The declarations of `block` that are read (`Prop`, `SHORTHANDS`,
/// custom properties), at most `MAX_DECLARATIONS`.
fn declarations(block: &str) -> Vec<Decl> {
    statements(block)
        .into_iter()
        .filter(|s| s.block.is_none())
        .filter_map(|s| declaration(s.prelude))
        .take(MAX_DECLARATIONS)
        .collect()
}

/// `text` (`color: red !important`) as a declaration, when it is one read.
fn declaration(text: &str) -> Option<Decl> {
    let (name, value) = text.split_once(':')?;
    let name = name.trim().to_ascii_lowercase();
    let custom = name.starts_with("--") && name.len() > 2;
    if !(custom || Prop::named(&name).is_some() || SHORTHANDS.contains(&name.as_str())) {
        return None;
    }
    let mut value = value.trim().to_ascii_lowercase();
    let mut important = false;
    if let Some(at) = value.rfind('!')
        && value[at + 1..].trim() == "important"
    {
        important = true;
        value.truncate(at);
        value = value.trim_end().to_owned();
    }
    (value.len() <= MAX_VALUE && (custom || !value.is_empty())).then(|| Decl {
        name: name.into(),
        value: value.into(),
        important,
    })
}

/// The address `url(…)` or a quoted string in `text` gives.
fn url_in(text: &str) -> Option<String> {
    let text = text.trim();
    let inner = if let Some(rest) = text.strip_prefix("url(") {
        rest.rsplit_once(')')?.0.trim()
    } else {
        text
    };
    let inner = inner
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .or_else(|| inner.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')))
        .unwrap_or(inner);
    (!inner.is_empty()).then(|| inner.to_owned())
}

/// The style sheet a `data:` address holds (percent-encoded or base64),
/// at most `most` bytes; `None` for any other address, which is never
/// loaded.
fn data_sheet(address: &str, most: usize) -> Option<String> {
    use base64::Engine as _;
    let rest = address.trim().strip_prefix("data:")?;
    let (kind, data) = rest.split_once(',')?;
    let kind = kind.to_ascii_lowercase();
    if !(kind.is_empty() || kind.starts_with("text/css") || kind == ";base64") {
        return None;
    }
    let bytes = if kind.ends_with(";base64") {
        let data: String = data.chars().filter(|c| !c.is_whitespace()).collect();
        base64::engine::general_purpose::STANDARD
            .decode(data.get(..data.len().min(most * 4 / 3 + 4))?)
            .ok()?
    } else {
        percent_encoding::percent_decode_str(data).collect()
    };
    let text = String::from_utf8_lossy(&bytes[..bytes.len().min(most)]).into_owned();
    Some(text)
}

// ---------------------------------------------------------------------
// Media queries and @supports
// ---------------------------------------------------------------------

/// Which screens a media query list (`screen and (max-width: 600px),
/// print`) applies to. An empty list applies everywhere; what a query asks
/// that isn't known here makes it false, as CSS has it.
fn media_mask(query: &str) -> Mask {
    let query = query.trim().to_ascii_lowercase();
    if query.is_empty() {
        return EVERYWHERE;
    }
    let mut mask = 0;
    for env in 0..ENVS {
        if split_top(&query, ',').iter().any(|q| media_query(q, env)) {
            mask |= 1 << env;
        }
    }
    mask
}

/// `text` split at `separator` outside parentheses and quotes.
fn split_top(text: &str, separator: char) -> Vec<&str> {
    let mut out = Vec::new();
    let mut depth = 0usize;
    let mut quote = None;
    let mut start = 0;
    let mut escaped = false;
    for (i, c) in text.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match (quote, c) {
            (_, '\\') => escaped = true,
            (Some(q), c) if c == q => quote = None,
            (Some(_), _) => {}
            (None, '"' | '\'') => quote = Some(c),
            (None, '(' | '[') => depth += 1,
            (None, ')' | ']') => depth = depth.saturating_sub(1),
            (None, c) if c == separator && depth == 0 => {
                out.push(&text[start..i]);
                start = i + c.len_utf8();
            }
            _ => {}
        }
    }
    out.push(&text[start..]);
    out
}

/// One media query, on screen `env`.
fn media_query(query: &str, env: usize) -> bool {
    let query = query.trim();
    let (negated, rest) = match query.strip_prefix("not ") {
        Some(rest) => (true, rest.trim_start()),
        None => (
            false,
            query.strip_prefix("only ").unwrap_or(query).trim_start(),
        ),
    };
    let result = if rest.starts_with('(') {
        condition(rest, env, &feature)
    } else {
        let (kind, after) = match rest.find(char::is_whitespace) {
            Some(at) => (&rest[..at], rest[at..].trim_start()),
            None => (rest, ""),
        };
        let kind_ok = match kind {
            "all" | "screen" => Some(true),
            "print" | "speech" | "tty" | "tv" | "projection" | "handheld" | "braille"
            | "embossed" | "aural" => Some(false),
            _ => None,
        };
        match (kind_ok, after.strip_prefix("and")) {
            (None, _) => None,
            (Some(ok), _) if after.is_empty() => Some(ok),
            (Some(ok), Some(cond)) => condition(cond.trim_start(), env, &feature).map(|c| ok && c),
            (Some(_), None) => None,
        }
    };
    match result {
        Some(r) => r != negated,
        // Unknown: false, `not` or not.
        None => false,
    }
}

/// A condition (`(a) and (b)`, `not (a)`, `(a) or (b)`), its parenthesized
/// parts read by `leaf`: true, false, or unknown.
fn condition(text: &str, env: usize, leaf: &dyn Fn(&str, usize) -> Option<bool>) -> Option<bool> {
    let text = text.trim();
    if let Some(rest) = text.strip_prefix("not")
        && rest.starts_with(|c: char| c.is_whitespace() || c == '(')
    {
        return condition(rest, env, leaf).map(|r| !r);
    }
    let mut parts: Vec<(&str, &str)> = Vec::new();
    let mut rest = text;
    let mut joiner = "";
    loop {
        rest = rest.trim_start();
        if !rest.starts_with('(') {
            // A function (`selector(…)`) or anything else: as one part.
            let end = rest
                .find(" and ")
                .or_else(|| rest.find(" or "))
                .unwrap_or(rest.len());
            parts.push((joiner, &rest[..end]));
            rest = &rest[end..];
        } else {
            let close = closing_paren(rest)?;
            parts.push((joiner, &rest[..=close]));
            rest = &rest[close + 1..];
        }
        rest = rest.trim_start();
        if rest.is_empty() {
            break;
        }
        joiner = if let Some(r) = rest.strip_prefix("and") {
            rest = r;
            "and"
        } else {
            rest = rest.strip_prefix("or")?;
            "or"
        };
    }
    let mut result: Option<Option<bool>> = None;
    for (joiner, part) in parts {
        let inner = part
            .strip_prefix('(')
            .and_then(|p| p.strip_suffix(')'))
            .map(str::trim);
        let value = match inner {
            Some(inner)
                if inner.starts_with('(')
                    || inner.starts_with("not ")
                    || inner.starts_with("not(") =>
            {
                condition(inner, env, leaf)
            }
            Some(inner) => leaf(inner, env),
            None => leaf(part, env),
        };
        result = Some(match (result, joiner) {
            (None, _) => value,
            (Some(a), "and") => match (a, value) {
                (Some(false), _) | (_, Some(false)) => Some(false),
                (Some(true), Some(true)) => Some(true),
                _ => None,
            },
            (Some(a), _) => match (a, value) {
                (Some(true), _) | (_, Some(true)) => Some(true),
                (Some(false), Some(false)) => Some(false),
                _ => None,
            },
        });
    }
    result.flatten()
}

/// Where the parenthesis `text` opens with closes.
fn closing_paren(text: &str) -> Option<usize> {
    let mut depth = 0usize;
    for (i, c) in text.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
    }
    None
}

/// What a media feature is on screen `env`: a number (px for lengths), or
/// a keyword.
enum Feature {
    Number(f32),
    Word(&'static str),
}

fn feature_value(name: &str, env: usize) -> Option<Feature> {
    let s = SCREENS[env];
    use Feature::{Number, Word};
    Some(match name {
        "width" | "device-width" => Number(s.width),
        "height" | "device-height" => Number(s.height),
        "aspect-ratio" | "device-aspect-ratio" => Number(s.width / s.height),
        "orientation" => Word(if s.height >= s.width {
            "portrait"
        } else {
            "landscape"
        }),
        "resolution" | "-webkit-device-pixel-ratio" | "device-pixel-ratio" => Number(s.ratio),
        "color" => Number(8.0),
        "color-index" | "monochrome" | "grid" => Number(0.0),
        "color-gamut" => Word("srgb"),
        "prefers-color-scheme" => Word("light"),
        "prefers-reduced-motion"
        | "prefers-contrast"
        | "prefers-reduced-transparency"
        | "prefers-reduced-data" => Word("no-preference"),
        "forced-colors" | "inverted-colors" | "scripting" => Word("none"),
        "hover" | "any-hover" => Word(if s.hover { "hover" } else { "none" }),
        "pointer" | "any-pointer" => Word(if s.fine { "fine" } else { "coarse" }),
        "update" => Word("fast"),
        "display-mode" => Word("browser"),
        "dynamic-range" | "video-dynamic-range" => Word("standard"),
        "overflow-block" | "overflow-inline" => Word("scroll"),
        _ => return None,
    })
}

/// A media feature's value as written, for `name`: px, a ratio, a
/// resolution in dppx, or a number.
fn feature_number(name: &str, value: &str) -> Option<f32> {
    let value = value.trim();
    if name.ends_with("aspect-ratio") {
        let (w, h) = value.split_once('/').unwrap_or((value, "1"));
        let (w, h): (f32, f32) = (w.trim().parse().ok()?, h.trim().parse().ok()?);
        return (h != 0.0).then(|| w / h);
    }
    if name.contains("resolution") || name.contains("pixel-ratio") {
        let (n, unit) = split_number(value)?;
        return Some(match unit {
            "" | "x" | "dppx" => n,
            "dpi" => n / 96.0,
            "dpcm" => n * 2.54 / 96.0,
            _ => return None,
        });
    }
    length(value, &Measure::on(0, 16.0, None)).or_else(|| value.parse().ok())
}

/// A media feature (`max-width: 600px`, `hover`, `width >= 600px`,
/// `400px < width < 800px`), on screen `env`.
fn feature(text: &str, env: usize) -> Option<bool> {
    let text = text.trim();
    let compare = |actual: f32, op: &str, wanted: f32| match op {
        "<" => actual < wanted,
        "<=" => actual <= wanted + 0.001,
        ">" => actual > wanted,
        ">=" => actual + 0.001 >= wanted,
        _ => (actual - wanted).abs() < 0.001,
    };
    if let Some((name, value)) = text.split_once(':') {
        let name = name.trim();
        let name = name.strip_prefix("-webkit-").unwrap_or(name);
        let value = value.trim();
        let (bound, base) = match (name.strip_prefix("min-"), name.strip_prefix("max-")) {
            (Some(base), _) => (">=", base),
            (_, Some(base)) => ("<=", base),
            _ => ("=", name),
        };
        return match feature_value(base, env)? {
            Feature::Number(actual) => Some(compare(actual, bound, feature_number(base, value)?)),
            Feature::Word(word) => Some(bound == "=" && word == value),
        };
    }
    if text.contains(['<', '>', '=']) {
        // Range syntax: `width >= 600px`, `600px <= width`, `a < width < b`.
        let mut tokens: Vec<String> = Vec::new();
        let mut current = String::new();
        let mut chars = text.chars().peekable();
        while let Some(c) = chars.next() {
            if matches!(c, '<' | '>' | '=') {
                if !current.trim().is_empty() {
                    tokens.push(current.trim().to_owned());
                }
                current.clear();
                let mut op = c.to_string();
                if chars.peek() == Some(&'=') {
                    op.push('=');
                    chars.next();
                }
                tokens.push(op);
            } else {
                current.push(c);
            }
        }
        if !current.trim().is_empty() {
            tokens.push(current.trim().to_owned());
        }
        let flip = |op: &str| {
            match op {
                "<" => ">",
                "<=" => ">=",
                ">" => "<",
                ">=" => "<=",
                other => other,
            }
            .to_owned()
        };
        let named = |t: &str| matches!(feature_value(t, env), Some(Feature::Number(_)));
        return match tokens.as_slice() {
            [a, op, b] if named(a) => {
                let Feature::Number(actual) = feature_value(a, env)? else {
                    return None;
                };
                Some(compare(actual, op, feature_number(a, b)?))
            }
            [a, op, b] if named(b) => {
                let Feature::Number(actual) = feature_value(b, env)? else {
                    return None;
                };
                Some(compare(actual, &flip(op), feature_number(b, a)?))
            }
            [a, op1, name, op2, b] if named(name) => {
                let Feature::Number(actual) = feature_value(name, env)? else {
                    return None;
                };
                Some(
                    compare(actual, &flip(op1), feature_number(name, a)?)
                        && compare(actual, op2, feature_number(name, b)?),
                )
            }
            _ => None,
        };
    }
    // A feature alone: true unless it is none or zero.
    Some(match feature_value(text, env)? {
        Feature::Number(n) => n != 0.0,
        Feature::Word(word) => word != "none",
    })
}

/// Whether an `@supports` condition holds: every declaration and
/// selector is taken to be supported (mail clients' engines take what's
/// written for them); `not`, `and` and `or` as written.
fn supports(text: &str) -> bool {
    let leaf = |part: &str, _: usize| -> Option<bool> {
        let part = part.trim();
        if part.starts_with("selector(") {
            let inner = part.strip_prefix("selector(")?.strip_suffix(')')?;
            return Some(parse_selector_list(inner, None).is_some());
        }
        if part.starts_with("font-tech(") || part.starts_with("font-format(") {
            return Some(true);
        }
        Some(part.contains(':'))
    };
    condition(&text.to_ascii_lowercase(), 0, &leaf).unwrap_or(false)
}

// ---------------------------------------------------------------------
// Selectors
// ---------------------------------------------------------------------

/// An attribute selector's operator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AttrOp {
    Exists,
    Equals,
    Word,
    Dash,
    Prefix,
    Suffix,
    Contains,
}

/// A pseudo-class.
#[derive(Clone, Debug, PartialEq)]
enum Pseudo {
    /// A state a message at rest isn't in (`:hover`).
    Never,
    /// Always true (`:defined`).
    Always,
    /// Can't be told here (`:invalid`): counts as matching.
    Maybe,
    Root,
    Empty,
    Link,
    Checked,
    Disabled,
    Enabled,
    Required,
    Optional,
    Nth {
        a: i32,
        b: i32,
        last: bool,
        of_type: bool,
        of: Option<Vec<Complex>>,
    },
    /// `:is()`, `:where()` (`zero`: no specificity), `:matches()`.
    Is(Vec<Complex>, bool),
    Not(Vec<Complex>),
    Has(Vec<Complex>),
    Lang(Box<str>),
    Dir(bool),
}

/// A simple selector.
#[derive(Clone, Debug, PartialEq)]
enum Simple {
    Universal,
    Tag(Box<str>),
    Id(Box<str>),
    Class(Box<str>),
    Attr {
        name: Box<str>,
        op: AttrOp,
        value: Box<str>,
    },
    Pseudo(Pseudo),
    /// What `:has()` is about.
    Anchor,
}

/// How two compounds are related.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Comb {
    Descendant,
    Child,
    Next,
    Later,
}

/// A complex selector: compounds, and the combinators between them.
#[derive(Clone, Debug, PartialEq)]
pub struct Complex {
    compounds: Vec<Vec<Simple>>,
    combs: Vec<Comb>,
}

/// Specificity: ids, classes (attributes, pseudo-classes), types.
type Spec = (u16, u16, u16);

fn add(a: Spec, b: Spec) -> Spec {
    (
        a.0.saturating_add(b.0),
        a.1.saturating_add(b.1),
        a.2.saturating_add(b.2),
    )
}

impl Complex {
    fn specificity(&self) -> Spec {
        self.compounds
            .iter()
            .flatten()
            .map(simple_specificity)
            .fold((0, 0, 0), add)
    }
}

fn list_specificity(list: &[Complex]) -> Spec {
    list.iter()
        .map(Complex::specificity)
        .max()
        .unwrap_or((0, 0, 0))
}

fn simple_specificity(s: &Simple) -> Spec {
    match s {
        Simple::Universal | Simple::Anchor => (0, 0, 0),
        Simple::Tag(_) => (0, 0, 1),
        Simple::Id(_) => (1, 0, 0),
        Simple::Class(_) | Simple::Attr { .. } => (0, 1, 0),
        Simple::Pseudo(Pseudo::Is(_, true)) => (0, 0, 0),
        Simple::Pseudo(Pseudo::Is(list, false) | Pseudo::Not(list) | Pseudo::Has(list)) => {
            list_specificity(list)
        }
        Simple::Pseudo(Pseudo::Nth { of: Some(of), .. }) => add((0, 1, 0), list_specificity(of)),
        Simple::Pseudo(_) => (0, 1, 0),
    }
}

/// Reads selectors, lowercase, with escapes decoded.
struct SelectorParser<'a> {
    text: Vec<char>,
    at: usize,
    /// The selectors `&` stands for (CSS nesting).
    nest: Option<&'a [Complex]>,
    depth: usize,
}

/// `text` as a selector list; `None` when any of it is one a browser would
/// refuse, or names a pseudo-element (which styles no element). `nest` is
/// what `&` stands for in a nested rule: one without `&` is relative to it.
pub fn parse_selector_list(text: &str, nest: Option<&[Complex]>) -> Option<Vec<Complex>> {
    parse_list_at(text, nest, 0, false)
}

fn parse_list_at(
    text: &str,
    nest: Option<&[Complex]>,
    depth: usize,
    relative: bool,
) -> Option<Vec<Complex>> {
    if depth > MAX_NESTING {
        return None;
    }
    split_top(text, ',')
        .into_iter()
        .map(|part| {
            let mut parser = SelectorParser {
                text: part.trim().to_lowercase().chars().collect(),
                at: 0,
                nest,
                depth,
            };
            let complex = parser.complex(relative || (nest.is_some() && depth == 0))?;
            (parser.at == parser.text.len()).then_some(complex)
        })
        .collect()
}

/// `text` as a forgiving selector list (`:is()`, `:where()`): what can't
/// be read is left out.
fn parse_forgiving(text: &str, nest: Option<&[Complex]>, depth: usize) -> Option<Vec<Complex>> {
    if depth > MAX_NESTING {
        return None;
    }
    Some(
        split_top(text, ',')
            .into_iter()
            .filter_map(|part| parse_list_at(part, nest, depth, false))
            .flatten()
            .collect(),
    )
}

impl SelectorParser<'_> {
    fn peek(&self) -> Option<char> {
        self.text.get(self.at).copied()
    }

    fn space(&mut self) -> bool {
        let start = self.at;
        while self.peek().is_some_and(char::is_whitespace) {
            self.at += 1;
        }
        self.at > start
    }

    /// A complex selector; `relative` lets it start with a combinator
    /// (`:has(> a)`, nested rules), relative to the anchor or `&`.
    fn complex(&mut self, relative: bool) -> Option<Complex> {
        self.space();
        let mut compounds = Vec::new();
        let mut combs = Vec::new();
        let lead = self.combinator();
        if let Some(lead) = lead {
            if !relative {
                return None;
            }
            compounds.push(self.anchor());
            combs.push(lead);
        }
        loop {
            let compound = self.compound()?;
            compounds.push(compound);
            let had_space = self.space();
            match self.peek() {
                None | Some(')') => break,
                _ => {}
            }
            let comb = match self.combinator() {
                Some(c) => c,
                None if had_space => Comb::Descendant,
                None => return None,
            };
            combs.push(comb);
        }
        // A nested rule without `&` is relative to its parent.
        if self.nest.is_some() && self.depth == 0 && lead.is_none() && !self.has_ampersand() {
            compounds.insert(0, self.anchor());
            combs.insert(0, Comb::Descendant);
        }
        Some(Complex { compounds, combs })
    }

    fn has_ampersand(&self) -> bool {
        self.text.contains(&'&')
    }

    /// The compound a relative selector is relative to: the anchor of
    /// `:has()`, or `&`'s selectors in a nested rule.
    fn anchor(&self) -> Vec<Simple> {
        match self.nest {
            Some(nest) if self.depth == 0 => vec![Simple::Pseudo(Pseudo::Is(nest.to_vec(), false))],
            _ => vec![Simple::Anchor],
        }
    }

    fn combinator(&mut self) -> Option<Comb> {
        self.space();
        let comb = match self.peek()? {
            '>' => Comb::Child,
            '+' => Comb::Next,
            '~' => Comb::Later,
            _ => return None,
        };
        self.at += 1;
        self.space();
        Some(comb)
    }

    /// An identifier, escapes decoded (`\31 23`, `\.`).
    fn ident(&mut self) -> Option<String> {
        let mut out = String::new();
        while let Some(c) = self.peek() {
            if c == '\\' {
                self.at += 1;
                let mut hex = String::new();
                while hex.len() < 6 && self.peek().is_some_and(|c| c.is_ascii_hexdigit()) {
                    hex.push(self.peek()?);
                    self.at += 1;
                }
                if hex.is_empty() {
                    out.push(self.peek()?);
                    self.at += 1;
                } else {
                    let code = u32::from_str_radix(&hex, 16).ok()?;
                    out.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                    if self.peek().is_some_and(char::is_whitespace) {
                        self.at += 1;
                    }
                }
            } else if c.is_alphanumeric() || c == '-' || c == '_' || !c.is_ascii() {
                out.push(c);
                self.at += 1;
            } else {
                break;
            }
        }
        (!out.is_empty()).then_some(out)
    }

    /// The text up to the parenthesis closing the one just read.
    fn arguments(&mut self) -> Option<String> {
        let start = self.at;
        let mut depth = 1usize;
        while let Some(c) = self.peek() {
            self.at += 1;
            match c {
                '\\' => self.at += 1,
                '(' => depth += 1,
                ')' => {
                    depth -= 1;
                    if depth == 0 {
                        return Some(self.text[start..self.at - 1].iter().collect());
                    }
                }
                _ => {}
            }
        }
        None
    }

    fn compound(&mut self) -> Option<Vec<Simple>> {
        let mut out = Vec::new();
        loop {
            match self.peek() {
                Some('*') => {
                    self.at += 1;
                    if self.peek() == Some('|') {
                        self.at += 1;
                        continue;
                    }
                    out.push(Simple::Universal);
                }
                Some('&') => {
                    self.at += 1;
                    out.push(Simple::Pseudo(Pseudo::Is(self.nest?.to_vec(), false)));
                }
                Some('#') => {
                    self.at += 1;
                    out.push(Simple::Id(self.ident()?.into()));
                }
                Some('.') => {
                    self.at += 1;
                    out.push(Simple::Class(self.ident()?.into()));
                }
                Some('[') => {
                    self.at += 1;
                    out.push(self.attribute()?);
                }
                Some(':') => {
                    self.at += 1;
                    if self.peek() == Some(':') {
                        // A pseudo-element: styles no element.
                        return None;
                    }
                    out.push(Simple::Pseudo(self.pseudo()?));
                }
                Some('|') => {
                    self.at += 1;
                }
                Some(c) if c.is_alphanumeric() || c == '\\' || c == '_' || c == '-' => {
                    let name = self.ident()?;
                    if self.peek() == Some('|') {
                        // A namespace prefix.
                        self.at += 1;
                        continue;
                    }
                    out.push(Simple::Tag(name.into()));
                }
                _ => break,
            }
        }
        (!out.is_empty()).then_some(out)
    }

    fn attribute(&mut self) -> Option<Simple> {
        self.space();
        let mut name = self.ident().or_else(|| {
            (self.peek() == Some('*')).then(|| {
                self.at += 1;
                String::new()
            })
        })?;
        if self.peek() == Some('|') && self.text.get(self.at + 1) != Some(&'=') {
            self.at += 1;
            name = self.ident()?;
        }
        self.space();
        let op = match (self.peek(), self.text.get(self.at + 1)) {
            (Some(']'), _) => {
                self.at += 1;
                return Some(Simple::Attr {
                    name: name.into(),
                    op: AttrOp::Exists,
                    value: "".into(),
                });
            }
            (Some('='), _) => AttrOp::Equals,
            (Some('~'), Some('=')) => AttrOp::Word,
            (Some('|'), Some('=')) => AttrOp::Dash,
            (Some('^'), Some('=')) => AttrOp::Prefix,
            (Some('$'), Some('=')) => AttrOp::Suffix,
            (Some('*'), Some('=')) => AttrOp::Contains,
            _ => return None,
        };
        self.at += if op == AttrOp::Equals { 1 } else { 2 };
        self.space();
        let value = match self.peek()? {
            q @ ('"' | '\'') => {
                self.at += 1;
                let mut value = String::new();
                loop {
                    let c = self.peek()?;
                    self.at += 1;
                    if c == '\\' {
                        value.push(self.peek()?);
                        self.at += 1;
                    } else if c == q {
                        break;
                    } else {
                        value.push(c);
                    }
                }
                value
            }
            _ => self.ident()?,
        };
        self.space();
        if matches!(self.peek(), Some('i' | 's')) {
            self.at += 1;
            self.space();
        }
        if self.peek() != Some(']') {
            return None;
        }
        self.at += 1;
        Some(Simple::Attr {
            name: name.into(),
            op,
            value: value.into(),
        })
    }

    fn pseudo(&mut self) -> Option<Pseudo> {
        let name = self.ident()?;
        let args = if self.peek() == Some('(') {
            self.at += 1;
            Some(self.arguments()?)
        } else {
            None
        };
        let depth = self.depth + 1;
        let nest = self.nest;
        let list = |text: &str| parse_list_at(text, nest, depth, false);
        Some(match (name.as_str(), args.as_deref()) {
            (
                "hover"
                | "active"
                | "focus"
                | "focus-visible"
                | "focus-within"
                | "target"
                | "target-within"
                | "visited"
                | "current"
                | "past"
                | "future"
                | "playing"
                | "paused"
                | "fullscreen"
                | "modal"
                | "picture-in-picture"
                | "popover-open"
                | "user-invalid"
                | "user-valid"
                | "autofill"
                | "-webkit-autofill"
                | "indeterminate"
                | "drop"
                | "host"
                | "-webkit-full-screen"
                | "-moz-focusring",
                None,
            ) => Pseudo::Never,
            ("host" | "host-context" | "state", Some(_)) => Pseudo::Never,
            ("defined", None) => Pseudo::Always,
            (
                "placeholder-shown" | "default" | "valid" | "invalid" | "in-range" | "out-of-range"
                | "read-only" | "read-write" | "blank" | "local-link" | "open" | "closed" | "muted"
                | "volume-locked" | "seeking" | "stalled" | "buffering",
                None,
            ) => Pseudo::Maybe,
            ("root", None) => Pseudo::Root,
            ("scope", None) => match self.nest {
                Some(_) => Pseudo::Is(self.nest?.to_vec(), false),
                None => Pseudo::Root,
            },
            ("empty", None) => Pseudo::Empty,
            ("link" | "any-link", None) => Pseudo::Link,
            ("checked", None) => Pseudo::Checked,
            ("disabled", None) => Pseudo::Disabled,
            ("enabled", None) => Pseudo::Enabled,
            ("required", None) => Pseudo::Required,
            ("optional", None) => Pseudo::Optional,
            ("first-child", None) => nth(0, 1, false, false),
            ("last-child", None) => nth(0, 1, true, false),
            ("first-of-type", None) => nth(0, 1, false, true),
            ("last-of-type", None) => nth(0, 1, true, true),
            ("only-child", None) => Pseudo::Is(
                vec![Complex {
                    compounds: vec![vec![
                        Simple::Pseudo(nth(0, 1, false, false)),
                        Simple::Pseudo(nth(0, 1, true, false)),
                    ]],
                    combs: Vec::new(),
                }],
                false,
            ),
            ("only-of-type", None) => Pseudo::Is(
                vec![Complex {
                    compounds: vec![vec![
                        Simple::Pseudo(nth(0, 1, false, true)),
                        Simple::Pseudo(nth(0, 1, true, true)),
                    ]],
                    combs: Vec::new(),
                }],
                false,
            ),
            (
                which @ ("nth-child" | "nth-last-child" | "nth-of-type" | "nth-last-of-type"),
                Some(args),
            ) => {
                let (formula, of) = match args.split_once(" of ") {
                    Some((f, s)) if which.ends_with("child") => (f, Some(list(s)?)),
                    _ => (args, None),
                };
                let (a, b) = an_plus_b(formula)?;
                Pseudo::Nth {
                    a,
                    b,
                    last: which.contains("last"),
                    of_type: which.ends_with("of-type"),
                    of,
                }
            }
            ("is" | "matches" | "-webkit-any" | "-moz-any", Some(args)) => {
                Pseudo::Is(parse_forgiving(args, nest, depth)?, false)
            }
            ("where", Some(args)) => Pseudo::Is(parse_forgiving(args, nest, depth)?, true),
            ("not", Some(args)) => Pseudo::Not(list(args)?),
            ("has", Some(args)) => Pseudo::Has(
                split_top(args, ',')
                    .into_iter()
                    .map(|part| {
                        let mut parser = SelectorParser {
                            text: part.trim().to_lowercase().chars().collect(),
                            at: 0,
                            nest: None,
                            depth,
                        };
                        let mut complex = parser.complex(true)?;
                        if complex.compounds.first() != Some(&vec![Simple::Anchor]) {
                            complex.compounds.insert(0, vec![Simple::Anchor]);
                            complex.combs.insert(0, Comb::Descendant);
                        }
                        (parser.at == parser.text.len()).then_some(complex)
                    })
                    .collect::<Option<Vec<_>>>()?,
            ),
            ("lang", Some(args)) => Pseudo::Lang(
                args.trim()
                    .trim_matches(|c| c == '"' || c == '\'')
                    .to_owned()
                    .into(),
            ),
            ("dir", Some(args)) => match args.trim() {
                "rtl" => Pseudo::Dir(true),
                "ltr" => Pseudo::Dir(false),
                _ => return None,
            },
            // Pseudo-elements written with one colon.
            ("before" | "after" | "first-line" | "first-letter", None) => return None,
            // A vendor's own: its engine may know it.
            (vendor, _) if vendor.starts_with("-webkit-") || vendor.starts_with("-moz-") => {
                Pseudo::Maybe
            }
            // Anything else: a browser refuses the selector.
            _ => return None,
        })
    }
}

fn nth(a: i32, b: i32, last: bool, of_type: bool) -> Pseudo {
    Pseudo::Nth {
        a,
        b,
        last,
        of_type,
        of: None,
    }
}

/// `odd`, `even`, `3`, `2n+1`, `-n+3`, `n`.
fn an_plus_b(text: &str) -> Option<(i32, i32)> {
    let t: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    match t.as_str() {
        "odd" => return Some((2, 1)),
        "even" => return Some((2, 0)),
        _ => {}
    }
    match t.find('n') {
        None => Some((0, t.parse().ok()?)),
        Some(at) => {
            let a = match &t[..at] {
                "" | "+" => 1,
                "-" => -1,
                a => a.parse().ok()?,
            };
            let b = match &t[at + 1..] {
                "" => 0,
                b => b.parse().ok()?,
            };
            Some((a, b))
        }
    }
}

// ---------------------------------------------------------------------
// Matching
// ---------------------------------------------------------------------

/// Whether a selector matches: certainly, not, or can't be told (which
/// counts as matching).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Match {
    No,
    Maybe,
    Yes,
}

impl From<bool> for Match {
    fn from(b: bool) -> Self {
        if b { Match::Yes } else { Match::No }
    }
}

fn negate(m: Match) -> Match {
    match m {
        Match::Yes => Match::No,
        Match::No => Match::Yes,
        Match::Maybe => Match::Maybe,
    }
}

/// `node`'s parent, element or document.
fn parent(node: &Node) -> Option<Handle> {
    let weak = node.parent.take();
    let up = weak.as_ref().and_then(std::rc::Weak::upgrade);
    node.parent.set(weak);
    up
}

/// `node`'s parent element.
fn parent_element(node: &Node) -> Option<Handle> {
    parent(node).filter(|p| matches!(p.data, NodeData::Element { .. }))
}

fn tag_of(node: &Node) -> &str {
    match &node.data {
        NodeData::Element { name, .. } => &name.local,
        _ => "",
    }
}

fn attr<'a>(attrs: &'a [Attribute], name: &str) -> Option<&'a str> {
    attrs
        .iter()
        .find(|a| (*a.name.local).eq_ignore_ascii_case(name))
        .map(|a| &*a.value)
}

/// What matches selectors against a document, with what it learned of
/// its elements' siblings, within `MATCH_BUDGET`.
struct Matcher {
    budget: usize,
    /// Each element's siblings (its parent's element children) and its
    /// place among them, learned a parent at a time.
    siblings: HashMap<*const Node, (Rc<Vec<Handle>>, usize)>,
}

impl Matcher {
    fn new() -> Self {
        Self {
            budget: MATCH_BUDGET,
            siblings: HashMap::new(),
        }
    }

    fn spend(&mut self) -> bool {
        if self.budget == 0 {
            return false;
        }
        self.budget -= 1;
        true
    }

    fn siblings_of(&mut self, node: &Handle) -> Option<(Rc<Vec<Handle>>, usize)> {
        let key = Rc::as_ptr(node);
        if let Some(found) = self.siblings.get(&key) {
            return Some(found.clone());
        }
        let up = parent(node)?;
        let kids: Rc<Vec<Handle>> = Rc::new(
            up.children
                .borrow()
                .iter()
                .filter(|c| matches!(c.data, NodeData::Element { .. }))
                .cloned()
                .collect(),
        );
        for (i, kid) in kids.iter().enumerate() {
            self.siblings.insert(Rc::as_ptr(kid), (kids.clone(), i));
        }
        self.siblings.get(&key).cloned()
    }

    fn complex(&mut self, c: &Complex, node: &Handle, anchor: Option<&Handle>) -> Match {
        if c.compounds.is_empty() {
            return Match::No;
        }
        self.at(c, c.compounds.len() - 1, node, anchor)
    }

    fn list(&mut self, list: &[Complex], node: &Handle, anchor: Option<&Handle>) -> Match {
        let mut best = Match::No;
        for c in list {
            best = best.max(self.complex(c, node, anchor));
            if best == Match::Yes {
                break;
            }
        }
        best
    }

    /// Whether compound `i` of `c` and those before it match from `node`.
    fn at(&mut self, c: &Complex, i: usize, node: &Handle, anchor: Option<&Handle>) -> Match {
        self.spend();
        let here = self.compound(&c.compounds[i], node, anchor);
        if here == Match::No || i == 0 {
            return here;
        }
        if self.budget == 0 {
            return here.min(Match::Maybe);
        }
        let rest = match c.combs[i - 1] {
            Comb::Child => {
                parent_element(node).map_or(Match::No, |p| self.at(c, i - 1, &p, anchor))
            }
            Comb::Descendant => {
                let mut best = Match::No;
                let mut up = parent_element(node);
                while let Some(p) = up {
                    if !self.spend() {
                        best = best.max(Match::Maybe);
                        break;
                    }
                    best = best.max(self.at(c, i - 1, &p, anchor));
                    if best == Match::Yes {
                        break;
                    }
                    up = parent_element(&p);
                }
                best
            }
            Comb::Next | Comb::Later => match self.siblings_of(node) {
                Some((kids, place)) => {
                    let mut best = Match::No;
                    let before = &kids[..place];
                    let candidates: Vec<&Handle> = if c.combs[i - 1] == Comb::Next {
                        before.last().into_iter().collect()
                    } else {
                        before.iter().rev().collect()
                    };
                    for s in candidates {
                        if !self.spend() {
                            best = best.max(Match::Maybe);
                            break;
                        }
                        best = best.max(self.at(c, i - 1, s, anchor));
                        if best == Match::Yes {
                            break;
                        }
                    }
                    best
                }
                None => Match::No,
            },
        };
        here.min(rest)
    }

    fn compound(&mut self, compound: &[Simple], node: &Handle, anchor: Option<&Handle>) -> Match {
        let NodeData::Element { name, attrs, .. } = &node.data else {
            return Match::No;
        };
        let tag: &str = &name.local;
        let attrs = attrs.borrow();
        let mut result = Match::Yes;
        for simple in compound {
            let m = match simple {
                Simple::Universal => Match::Yes,
                Simple::Tag(t) => tag.eq_ignore_ascii_case(t).into(),
                Simple::Id(id) => attr(&attrs, "id")
                    .is_some_and(|v| v.trim().eq_ignore_ascii_case(id))
                    .into(),
                Simple::Class(c) => attr(&attrs, "class")
                    .is_some_and(|v| {
                        v.split_ascii_whitespace()
                            .any(|x| x.eq_ignore_ascii_case(c))
                    })
                    .into(),
                Simple::Attr { name, op, value } => {
                    attribute_matches(&attrs, name, *op, value).into()
                }
                Simple::Anchor => anchor.is_some_and(|a| Rc::ptr_eq(a, node)).into(),
                Simple::Pseudo(p) => self.pseudo(p, node, tag, &attrs, anchor),
            };
            result = result.min(m);
            if result == Match::No {
                break;
            }
        }
        result
    }

    fn pseudo(
        &mut self,
        p: &Pseudo,
        node: &Handle,
        tag: &str,
        attrs: &[Attribute],
        anchor: Option<&Handle>,
    ) -> Match {
        let has = |name: &str| attr(attrs, name).is_some();
        let form = matches!(
            tag,
            "button" | "input" | "select" | "textarea" | "optgroup" | "option" | "fieldset"
        );
        match p {
            Pseudo::Never => Match::No,
            Pseudo::Always => Match::Yes,
            Pseudo::Maybe => Match::Maybe,
            Pseudo::Root => parent(node)
                .is_some_and(|p| matches!(p.data, NodeData::Document))
                .into(),
            Pseudo::Empty => node
                .children
                .borrow()
                .iter()
                .all(|c| {
                    matches!(
                        c.data,
                        NodeData::Comment { .. } | NodeData::ProcessingInstruction { .. }
                    )
                })
                .into(),
            Pseudo::Link => (matches!(tag, "a" | "area") && has("href")).into(),
            Pseudo::Checked => {
                ((tag == "input" && has("checked")) || (tag == "option" && has("selected"))).into()
            }
            Pseudo::Disabled => (form && has("disabled")).into(),
            Pseudo::Enabled => (form && !has("disabled")).into(),
            Pseudo::Required => {
                (matches!(tag, "input" | "select" | "textarea") && has("required")).into()
            }
            Pseudo::Optional => {
                (matches!(tag, "input" | "select" | "textarea") && !has("required")).into()
            }
            Pseudo::Nth {
                a,
                b,
                last,
                of_type,
                of,
            } => {
                if self.budget == 0 {
                    return Match::Maybe;
                }
                let Some((kids, place)) = self.siblings_of(node) else {
                    return Match::No;
                };
                let mut position = 0i64;
                let mut uncertain = false;
                let range: Box<dyn Iterator<Item = &Handle>> = if *last {
                    Box::new(kids[place..].iter())
                } else {
                    Box::new(kids[..=place].iter().rev())
                };
                for kid in range {
                    if *of_type && !tag_of(kid).eq_ignore_ascii_case(tag) {
                        continue;
                    }
                    if let Some(of) = of {
                        if !self.spend() {
                            return Match::Maybe;
                        }
                        match self.list(of, kid, anchor) {
                            Match::No => continue,
                            Match::Maybe => uncertain = true,
                            Match::Yes => {}
                        }
                    }
                    position += 1;
                }
                if let Some(of) = of
                    && self.list(of, node, anchor) == Match::No
                {
                    return Match::No;
                }
                let (a, b) = (i64::from(*a), i64::from(*b));
                let fits = if a == 0 {
                    position == b
                } else {
                    (position - b) % a == 0 && (position - b) / a >= 0
                };
                match (fits, uncertain) {
                    (true, false) => Match::Yes,
                    (_, true) => Match::Maybe,
                    (false, false) => Match::No,
                }
            }
            Pseudo::Is(list, _) => self.list(list, node, anchor),
            Pseudo::Not(list) => negate(self.list(list, node, anchor)),
            Pseudo::Has(list) => self.has(list, node),
            Pseudo::Lang(wanted) => {
                let mut at = Some(node.clone());
                while let Some(n) = at {
                    let lang = match &n.data {
                        NodeData::Element { attrs, .. } => {
                            let attrs = attrs.borrow();
                            attr(&attrs, "lang")
                                .or_else(|| attr(&attrs, "xml:lang"))
                                .map(str::to_ascii_lowercase)
                        }
                        _ => None,
                    };
                    if let Some(lang) = lang {
                        let wanted = wanted.as_ref();
                        return (wanted == "*"
                            || lang == wanted
                            || lang
                                .strip_prefix(wanted)
                                .is_some_and(|r| r.starts_with('-')))
                        .into();
                    }
                    at = parent_element(&n);
                }
                Match::No
            }
            Pseudo::Dir(rtl) => {
                let mut at = Some(node.clone());
                while let Some(n) = at {
                    let dir = match &n.data {
                        NodeData::Element { attrs, .. } => {
                            attr(&attrs.borrow(), "dir").map(str::to_ascii_lowercase)
                        }
                        _ => None,
                    };
                    if let Some(dir) = dir {
                        return match dir.as_str() {
                            "rtl" => (*rtl).into(),
                            "ltr" => (!*rtl).into(),
                            _ => Match::Maybe,
                        };
                    }
                    at = parent_element(&n);
                }
                (!*rtl).into()
            }
        }
    }

    /// `:has(list)` for `node`: a relative selector of `list` matching an
    /// element it starts from (descendants, or later siblings and theirs).
    fn has(&mut self, list: &[Complex], node: &Handle) -> Match {
        let mut best = Match::No;
        for rel in list {
            let lead = rel.combs.first().copied().unwrap_or(Comb::Descendant);
            let mut starts: Vec<Handle> = match lead {
                Comb::Descendant | Comb::Child => node
                    .children
                    .borrow()
                    .iter()
                    .filter(|c| matches!(c.data, NodeData::Element { .. }))
                    .cloned()
                    .collect(),
                Comb::Next | Comb::Later => match self.siblings_of(node) {
                    Some((kids, place)) => {
                        let after = &kids[place + 1..];
                        if lead == Comb::Next {
                            after.first().cloned().into_iter().collect()
                        } else {
                            after.to_vec()
                        }
                    }
                    None => Vec::new(),
                },
            };
            let deep = lead == Comb::Descendant || rel.compounds.len() > 2;
            while let Some(candidate) = starts.pop() {
                if !self.spend() {
                    return best.max(Match::Maybe);
                }
                best = best.max(self.complex(rel, &candidate, Some(node)));
                if best == Match::Yes {
                    return best;
                }
                if deep {
                    starts.extend(
                        candidate
                            .children
                            .borrow()
                            .iter()
                            .filter(|c| matches!(c.data, NodeData::Element { .. }))
                            .cloned(),
                    );
                }
            }
        }
        best
    }
}

fn attribute_matches(attrs: &[Attribute], name: &str, op: AttrOp, wanted: &str) -> bool {
    let Some(value) = attr(attrs, name) else {
        return false;
    };
    let value = value.to_lowercase();
    let wanted = wanted.to_lowercase();
    match op {
        AttrOp::Exists => true,
        AttrOp::Equals => value == wanted,
        AttrOp::Word => !wanted.is_empty() && value.split_ascii_whitespace().any(|w| w == wanted),
        AttrOp::Dash => value == wanted || value.starts_with(&format!("{wanted}-")),
        AttrOp::Prefix => !wanted.is_empty() && value.starts_with(&wanted),
        AttrOp::Suffix => !wanted.is_empty() && value.ends_with(&wanted),
        AttrOp::Contains => !wanted.is_empty() && value.contains(&wanted),
    }
}

// ---------------------------------------------------------------------
// The cascade
// ---------------------------------------------------------------------

/// An animation's first and last frames' declarations.
type Frames = (Rc<[Decl]>, Rc<[Decl]>);

/// A rule of a message's style sheets.
#[derive(Clone, Debug)]
struct Rule {
    selector: Complex,
    spec: Spec,
    order: u32,
    /// Its cascade layer's place: unlayered rules after every layer.
    layer: u16,
    mask: Mask,
    decls: Rc<[Decl]>,
}

const UNLAYERED: u16 = u16::MAX;

/// A message's style sheets, read (`Styles::of`), and what applies them to
/// its elements.
pub struct Styles {
    rules: Vec<Rule>,
    by_id: HashMap<Box<str>, Vec<usize>>,
    by_class: HashMap<Box<str>, Vec<usize>>,
    by_tag: HashMap<Box<str>, Vec<usize>>,
    anywhere: Vec<usize>,
    /// `@keyframes`: their first and last frames' declarations.
    keyframes: HashMap<Box<str>, Frames>,
    /// `@property`'s initial values.
    initial: Vec<(Box<str>, Box<str>)>,
    layers: Vec<String>,
    /// Style sheets on the web, never loaded.
    remote: usize,
    read: usize,
    order: u32,
    matcher: Matcher,
}

/// Where a block of a style sheet applies.
#[derive(Clone)]
struct Context {
    mask: Mask,
    layer: u16,
    depth: usize,
}

impl Styles {
    /// The style sheets in `document` (every `<style>`, as `media` says,
    /// and `data:` ones `<link>` or `@import` names), read to
    /// `MAX_SHEET_BYTES` in all; those on the web are counted.
    pub fn of(document: &Handle) -> Self {
        let mut styles = Styles {
            rules: Vec::new(),
            by_id: HashMap::new(),
            by_class: HashMap::new(),
            by_tag: HashMap::new(),
            anywhere: Vec::new(),
            keyframes: HashMap::new(),
            initial: Vec::new(),
            layers: Vec::new(),
            remote: 0,
            read: 0,
            order: 0,
            matcher: Matcher::new(),
        };
        let mut stack = vec![document.clone()];
        while let Some(node) = stack.pop() {
            if let NodeData::Element { name, attrs, .. } = &node.data {
                let attrs = attrs.borrow();
                let media = media_mask(attr(&attrs, "media").unwrap_or_default());
                match &*name.local {
                    "style" => {
                        let mut css = String::new();
                        for child in node.children.borrow().iter() {
                            if let NodeData::Text { contents } = &child.data {
                                css.push_str(&contents.borrow());
                            }
                        }
                        styles.sheet(&css, media, UNLAYERED);
                        continue;
                    }
                    "link"
                        if attr(&attrs, "rel").is_some_and(|r| {
                            r.to_ascii_lowercase()
                                .split_ascii_whitespace()
                                .any(|w| w == "stylesheet")
                        }) =>
                    {
                        let href = attr(&attrs, "href").unwrap_or_default().to_owned();
                        styles.import(&href, media, UNLAYERED);
                    }
                    _ => {}
                }
            }
            stack.extend(node.children.borrow().iter().rev().cloned());
        }
        styles
    }

    /// Style sheets on the web the message names, never loaded.
    pub fn remote(&self) -> usize {
        self.remote
    }

    /// Reads style sheet `css` where `mask` applies, in `layer`.
    fn sheet(&mut self, css: &str, mask: Mask, layer: u16) {
        let room = MAX_SHEET_BYTES.saturating_sub(self.read);
        if room == 0 || mask == 0 {
            return;
        }
        let mut end = css.len().min(room);
        while !css.is_char_boundary(end) {
            end -= 1;
        }
        self.read += end;
        let css = uncommented(&css[..end]);
        self.block(
            &css,
            &Context {
                mask,
                layer,
                depth: 0,
            },
        );
    }

    /// A style sheet at `address`: read where it's a `data:` one, counted
    /// where it's on the web.
    fn import(&mut self, address: &str, mask: Mask, layer: u16) {
        let address = address.trim();
        if address.is_empty() {
            return;
        }
        let room = MAX_SHEET_BYTES.saturating_sub(self.read);
        match data_sheet(address, room) {
            Some(css) => self.sheet(&css, mask, layer),
            None => self.remote += 1,
        }
    }

    fn layer_named(&mut self, name: &str) -> u16 {
        if let Some(i) = self.layers.iter().position(|l| l == name) {
            return i as u16;
        }
        self.layers.push(name.to_owned());
        (self.layers.len() - 1).min(usize::from(UNLAYERED) - 1) as u16
    }

    /// The statements of a style sheet or at-rule's block.
    fn block(&mut self, css: &str, cx: &Context) {
        if cx.depth > MAX_NESTING {
            return;
        }
        for statement in statements(css) {
            if self.rules.len() >= MAX_RULES {
                return;
            }
            let prelude = statement.prelude.trim();
            if let Some(at) = prelude.strip_prefix('@') {
                self.at_rule(at, statement.block, cx, None);
            } else if let Some(block) = statement.block
                && let Some(selectors) = parse_selector_list(prelude, None)
            {
                self.rule(&selectors, block, cx);
            }
        }
    }

    /// An at-rule (`media screen` and its block), at the top level or, with
    /// `parent`, inside a rule whose selectors it is.
    fn at_rule(&mut self, at: &str, block: Option<&str>, cx: &Context, parent: Option<&[Complex]>) {
        let (name, rest) =
            match at.find(|c: char| c.is_whitespace() || c == '(' || c == '"' || c == '\'') {
                Some(i) => (&at[..i], at[i..].trim()),
                None => (at, ""),
            };
        let name = name.to_ascii_lowercase();
        let inner = |cx: &Context, styles: &mut Styles, block: &str| match parent {
            Some(parent) => styles.rule(parent, block, cx),
            None => styles.block(block, cx),
        };
        let deeper = Context {
            depth: cx.depth + 1,
            ..cx.clone()
        };
        match (name.as_str(), block) {
            ("media", Some(block)) => {
                let mask = cx.mask & media_mask(rest);
                if mask != 0 {
                    inner(&Context { mask, ..deeper }, self, block);
                }
            }
            ("supports", Some(block)) => {
                if supports(rest) {
                    inner(&deeper, self, block);
                }
            }
            ("container" | "document" | "-moz-document" | "scope", Some(block)) => {
                if name == "scope" && parent.is_none() {
                    self.scope(rest, block, &deeper);
                } else {
                    inner(&deeper, self, block);
                }
            }
            ("layer", Some(block)) => {
                let layer = if rest.is_empty() {
                    let anonymous = format!("\u{0}{}", self.layers.len());
                    self.layer_named(&anonymous)
                } else {
                    self.layer_named(rest)
                };
                inner(&Context { layer, ..deeper }, self, block);
            }
            ("layer", None) => {
                for name in rest.split(',') {
                    self.layer_named(name.trim());
                }
            }
            ("import", None) => {
                let (address, conditions) = if rest.starts_with("url(") {
                    match closing_paren(&rest[3..]) {
                        Some(close) => (&rest[..close + 4], &rest[close + 4..]),
                        None => return,
                    }
                } else if let Some(q) = rest.chars().next().filter(|c| *c == '"' || *c == '\'') {
                    match rest[1..].find(q) {
                        Some(end) => (&rest[..end + 2], &rest[end + 2..]),
                        None => return,
                    }
                } else {
                    return;
                };
                let mut conditions = conditions.trim();
                let mut layer = cx.layer;
                if let Some(after) = conditions.strip_prefix("layer") {
                    let (named, after) =
                        match after.strip_prefix('(').and_then(|a| a.split_once(')')) {
                            Some((named, after)) => (named.trim().to_owned(), after),
                            None => (format!("\u{0}{}", self.layers.len()), after),
                        };
                    layer = self.layer_named(&named);
                    conditions = after.trim();
                }
                if conditions.starts_with("supports(") {
                    let Some(close) = closing_paren(&conditions[8..]) else {
                        return;
                    };
                    if !supports(&conditions[9..close + 8]) {
                        return;
                    }
                    conditions = conditions[close + 9..].trim();
                }
                if let Some(address) = url_in(address) {
                    self.import(&address, cx.mask & media_mask(conditions), layer);
                }
            }
            ("keyframes" | "-webkit-keyframes", Some(block)) => {
                let name = rest
                    .trim_matches(|c| c == '"' || c == '\'')
                    .to_ascii_lowercase();
                let mut first: Vec<Decl> = Vec::new();
                let mut last: Vec<Decl> = Vec::new();
                for frame in statements(block) {
                    let Some(frame_block) = frame.block else {
                        continue;
                    };
                    let decls = declarations(frame_block);
                    for selector in frame.prelude.split(',') {
                        match selector.trim().to_ascii_lowercase().as_str() {
                            "from" | "0%" => first.extend(decls.iter().cloned()),
                            "to" | "100%" => last.extend(decls.iter().cloned()),
                            _ => {}
                        }
                    }
                }
                if !name.is_empty() {
                    self.keyframes
                        .insert(name.into(), (first.into(), last.into()));
                }
            }
            ("property", Some(block)) => {
                let name = rest.trim().to_ascii_lowercase();
                for statement in statements(block) {
                    if let Some((property, value)) = statement.prelude.split_once(':')
                        && property.trim().eq_ignore_ascii_case("initial-value")
                        && name.starts_with("--")
                        && self.initial.len() < MAX_VARS
                    {
                        let value = value.trim().to_ascii_lowercase();
                        if value.len() <= MAX_VALUE {
                            self.initial.push((name.clone().into(), value.into()));
                        }
                    }
                }
            }
            // `@font-face`, `@page`, `@charset`, `@namespace`, `@starting-style`…
            _ => {}
        }
    }

    /// `@scope (start) to (end)`: its rules apply inside `start` (its
    /// limit `end` isn't kept to: they apply further, which hides more).
    fn scope(&mut self, prelude: &str, block: &str, cx: &Context) {
        let start = prelude
            .starts_with('(')
            .then(|| closing_paren(prelude).map(|close| &prelude[1..close]))
            .flatten();
        let roots = match start {
            Some(start) => match parse_selector_list(start, None) {
                Some(roots) => roots,
                None => return,
            },
            None => {
                self.block(block, cx);
                return;
            }
        };
        for statement in statements(block) {
            if let Some(rule_block) = statement.block {
                let prelude = statement.prelude.trim();
                if prelude.starts_with('@') {
                    continue;
                }
                if let Some(selectors) = parse_selector_list(prelude, Some(&roots)) {
                    self.rule(&selectors, rule_block, cx);
                }
            }
        }
    }

    /// A rule: `selectors` with `block`'s declarations, and the rules and
    /// at-rules nested in it.
    fn rule(&mut self, selectors: &[Complex], block: &str, cx: &Context) {
        if cx.depth > MAX_NESTING {
            return;
        }
        let decls: Rc<[Decl]> = declarations(block).into();
        if !decls.is_empty() {
            for selector in selectors {
                if self.rules.len() >= MAX_RULES {
                    break;
                }
                let i = self.rules.len();
                let key = selector.compounds.last().and_then(|last| {
                    last.iter()
                        .find_map(|s| match s {
                            Simple::Id(id) => Some((0, id.clone())),
                            _ => None,
                        })
                        .or_else(|| {
                            last.iter().find_map(|s| match s {
                                Simple::Class(c) => Some((1, c.clone())),
                                _ => None,
                            })
                        })
                        .or_else(|| {
                            last.iter().find_map(|s| match s {
                                Simple::Tag(t) => Some((2, t.clone())),
                                _ => None,
                            })
                        })
                });
                match key {
                    Some((0, id)) => self.by_id.entry(id).or_default().push(i),
                    Some((1, class)) => self.by_class.entry(class).or_default().push(i),
                    Some((_, tag)) => self.by_tag.entry(tag).or_default().push(i),
                    None => self.anywhere.push(i),
                }
                self.order += 1;
                self.rules.push(Rule {
                    selector: selector.clone(),
                    spec: selector.specificity(),
                    order: self.order,
                    layer: cx.layer,
                    mask: cx.mask,
                    decls: decls.clone(),
                });
            }
        }
        let deeper = Context {
            depth: cx.depth + 1,
            ..cx.clone()
        };
        for statement in statements(block) {
            let Some(inner) = statement.block else {
                continue;
            };
            let prelude = statement.prelude.trim();
            if let Some(at) = prelude.strip_prefix('@') {
                self.at_rule(at, Some(inner), &deeper, Some(selectors));
            } else if let Some(nested) = parse_selector_list(prelude, Some(selectors)) {
                self.rule(&nested, inner, &deeper);
            }
        }
    }

    /// The rules that may apply to `node` (an element), in cascade order:
    /// by layer, specificity and order.
    fn matching(&mut self, node: &Handle, tag: &str, attrs: &[Attribute]) -> Vec<usize> {
        if self.rules.is_empty() {
            return Vec::new();
        }
        let mut found: Vec<usize> = self.anywhere.clone();
        if let Some(id) = attr(attrs, "id") {
            found.extend(
                self.by_id
                    .get(id.trim().to_lowercase().as_str())
                    .into_iter()
                    .flatten(),
            );
        }
        if let Some(classes) = attr(attrs, "class") {
            for class in classes.split_ascii_whitespace() {
                found.extend(
                    self.by_class
                        .get(class.to_lowercase().as_str())
                        .into_iter()
                        .flatten(),
                );
            }
        }
        found.extend(
            self.by_tag
                .get(tag.to_ascii_lowercase().as_str())
                .into_iter()
                .flatten(),
        );
        found.sort_unstable();
        found.dedup();
        let rules = &self.rules;
        let matcher = &mut self.matcher;
        let mut matched: Vec<usize> = found
            .into_iter()
            .filter(|&i| matcher.complex(&rules[i].selector, node, None) != Match::No)
            .collect();
        matched.sort_by_key(|&i| (rules[i].layer, rules[i].spec, rules[i].order));
        matched
    }

    /// How `node` (an element, `tag` with `attrs`) is drawn on each screen,
    /// inside an element drawn as `parent`.
    pub fn element(
        &mut self,
        node: &Handle,
        tag: &str,
        attrs: &[Attribute],
        parent: &[Ink; ENVS],
    ) -> [Ink; ENVS] {
        if parent.iter().all(|p| p.gone) {
            return parent.clone();
        }
        let matched = self.matching(node, tag, attrs);
        let inline: Vec<Decl> = attr(attrs, "style")
            .map(|style| {
                declarations(&uncommented(
                    &style.chars().take(MAX_VALUE * 4).collect::<String>(),
                ))
            })
            .unwrap_or_default();
        let defaults = defaults(tag, attrs);
        std::array::from_fn(|env| {
            if parent[env].gone {
                return parent[env].clone();
            }
            let bit = 1 << env;
            let rules: Vec<&Rule> = matched
                .iter()
                .map(|&i| &self.rules[i])
                .filter(|r| r.mask & bit != 0)
                .collect();
            let mut important: Vec<&Rule> = rules.clone();
            important.sort_by_key(|r| (Reverse(r.layer), r.spec, r.order));
            // In cascade order: defaults and HTML's attributes, the rules,
            // the inline style; then `!important` ones.
            let normal = defaults
                .iter()
                .chain(
                    rules
                        .iter()
                        .flat_map(|r| r.decls.iter())
                        .filter(|d| !d.important),
                )
                .chain(inline.iter().filter(|d| !d.important));
            let strong = important
                .iter()
                .flat_map(|r| r.decls.iter())
                .filter(|d| d.important)
                .chain(inline.iter().filter(|d| d.important));
            let ordered: Vec<&Decl> = normal.collect();
            let strong: Vec<&Decl> = strong.collect();
            self.compute(tag, &ordered, &strong, &parent[env], env)
        })
    }

    /// The ink inside an element whose declarations are `normal` then
    /// `strong` (`!important`), in cascade order, on screen `env`.
    fn compute(
        &self,
        tag: &str,
        normal: &[&Decl],
        strong: &[&Decl],
        parent: &Ink,
        env: usize,
    ) -> Ink {
        // Custom properties first, inherited.
        let mut vars = parent.vars.clone();
        let custom: Vec<&&Decl> = normal
            .iter()
            .chain(strong.iter())
            .filter(|d| d.name.starts_with("--"))
            .collect();
        if !custom.is_empty() {
            let mut own: Vec<(Box<str>, Box<str>)> = (*vars).clone();
            for d in custom {
                own.retain(|(name, _)| *name != d.name);
                own.push((d.name.clone(), d.value.clone()));
            }
            if own.len() > MAX_VARS {
                own.drain(..own.len() - MAX_VARS);
            }
            vars = Rc::new(own);
        }
        let mut values = Values::default();
        for d in normal {
            values.apply(d, &vars);
        }
        let mut strong_values = Values::default();
        for d in strong {
            strong_values.apply(d, &vars);
        }
        // An animation's end state, over the normal declarations and under
        // the important ones.
        let get = |p: Prop| strong_values.get(p).or_else(|| values.get(p));
        let frames = self.animation(
            get(Prop::AnimationName),
            get(Prop::AnimationFillMode),
            get(Prop::AnimationDelay),
            get(Prop::AnimationDuration),
        );
        for frame in frames {
            for d in frame.iter() {
                values.apply(d, &vars);
            }
        }
        values.overlay(strong_values);
        values.ink(tag, parent, env, vars)
    }

    /// The frames of the animations named (`names`, with their fill modes,
    /// delays and durations, each comma-separated) that hold an element at
    /// rest: the last frame of one filling `forwards` (or `both`) once it
    /// ends, and the first of one filling `backwards` through a delay of
    /// ten seconds or more.
    fn animation(
        &self,
        names: Option<&str>,
        fills: Option<&str>,
        delays: Option<&str>,
        durations: Option<&str>,
    ) -> Vec<Rc<[Decl]>> {
        let Some(names) = names else {
            return Vec::new();
        };
        let list = |v: Option<&str>| -> Vec<String> {
            v.map(|v| v.split(',').map(|s| s.trim().to_owned()).collect())
                .unwrap_or_default()
        };
        let (fills, delays, durations) = (list(fills), list(delays), list(durations));
        let mut out = Vec::new();
        for (i, name) in names.split(',').map(str::trim).enumerate() {
            let Some((first, last)) = self.keyframes.get(name) else {
                continue;
            };
            let pick = |l: &[String]| -> String {
                if l.is_empty() {
                    String::new()
                } else {
                    l[i % l.len()].clone()
                }
            };
            let fill = pick(&fills);
            let delay = seconds(&pick(&delays)).unwrap_or(0.0);
            let duration = seconds(&pick(&durations)).unwrap_or(0.0);
            if matches!(fill.as_str(), "backwards" | "both") && delay >= 10.0 {
                out.push(first.clone());
            }
            if matches!(fill.as_str(), "forwards" | "both") && duration.is_finite() {
                out.push(last.clone());
            }
        }
        out
    }

    /// The ink before any element: black text on white, the custom
    /// properties `@property` gives initial values.
    pub fn root(&self) -> [Ink; ENVS] {
        let ink = Ink {
            vars: Rc::new(self.initial.clone()),
            ..Ink::default()
        };
        std::array::from_fn(|_| ink.clone())
    }
}

/// The browser's defaults that matter, and HTML's presentational
/// attributes, for an element: before every rule.
fn defaults(tag: &str, attrs: &[Attribute]) -> Vec<Decl> {
    let decl = |name: &str, value: String| Decl {
        name: name.into(),
        value: value.into(),
        important: false,
    };
    let mut out = Vec::new();
    match tag {
        "a" if attr(attrs, "href").is_some() => out.push(decl("color", "#0000ee".into())),
        "mark" => {
            out.push(decl("background-color", "yellow".into()));
            out.push(decl("color", "black".into()));
        }
        "small" | "sub" | "sup" => out.push(decl("font-size", "smaller".into())),
        "big" => out.push(decl("font-size", "larger".into())),
        _ => {}
    }
    if attr(attrs, "hidden").is_some() {
        out.push(decl("display", "none".into()));
    }
    if let Some(p) = attr(attrs, "bgcolor").and_then(attribute_paint) {
        let value = match p {
            Paint::Rgba([r, g, b, a]) => format!("rgba({r},{g},{b},{})", f32::from(a) / 255.0),
            Paint::Unknown => "unknown".into(),
        };
        out.push(decl("background-color", value));
    }
    if attr(attrs, "background").is_some_and(|b| !b.trim().is_empty()) {
        out.push(decl("background-image", "url(picture)".into()));
    }
    let colour = match tag {
        "font" => attr(attrs, "color"),
        "body" => attr(attrs, "text"),
        _ => None,
    };
    if let Some(p) = colour.and_then(attribute_paint) {
        let value = match p {
            Paint::Rgba([r, g, b, a]) => format!("rgba({r},{g},{b},{})", f32::from(a) / 255.0),
            Paint::Unknown => "unknown".into(),
        };
        out.push(decl("color", value));
    }
    if tag == "font"
        && let Some(size) = attr(attrs, "size")
    {
        let size = size.trim();
        let base: i32 = 3;
        let n = match (size.strip_prefix('+'), size.strip_prefix('-')) {
            (Some(up), _) => up.parse::<i32>().ok().map(|n| base + n),
            (_, Some(down)) => down.parse::<i32>().ok().map(|n| base - n),
            _ => size.parse::<i32>().ok(),
        };
        if let Some(n) = n {
            let px = [10, 13, 16, 18, 24, 32, 48][(n.clamp(1, 7) - 1) as usize];
            out.push(decl("font-size", format!("{px}px")));
        }
    }
    out
}

/// The values the cascade settled on for an element: the last declared of
/// each property, `var()`s substituted and shorthands spread.
struct Values {
    props: [Option<String>; PROPS],
}

impl Default for Values {
    fn default() -> Self {
        Self {
            props: std::array::from_fn(|_| None),
        }
    }
}

impl Values {
    fn set(&mut self, p: Prop, value: impl Into<String>) {
        self.props[p as usize] = Some(value.into());
    }

    /// Its value of `p`, unless unset.
    fn get(&self, p: Prop) -> Option<&str> {
        self.props[p as usize].as_deref().filter(|v| {
            !matches!(
                *v,
                "unset" | "initial" | "inherit" | "revert" | "revert-layer"
            )
        })
    }

    /// `other`'s values over its own.
    fn overlay(&mut self, other: Values) {
        for (mine, theirs) in self.props.iter_mut().zip(other.props) {
            if theirs.is_some() {
                *mine = theirs;
            }
        }
    }

    fn apply(&mut self, d: &Decl, vars: &[(Box<str>, Box<str>)]) {
        if d.name.starts_with("--") {
            return;
        }
        // Invalid once substituted: as if unset, still winning the cascade.
        let value = substitute(&d.value, vars, 0).unwrap_or_else(|| "unset".to_owned());
        let tokens: Vec<&str> = split_top(&value, ' ')
            .into_iter()
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .collect();
        match &*d.name {
            "background" => {
                let picture = [
                    "url(",
                    "gradient(",
                    "image-set(",
                    "image(",
                    "element(",
                    "cross-fade(",
                ]
                .iter()
                .any(|f| value.contains(f));
                self.set(
                    Prop::BackgroundImage,
                    if picture { "url(picture)" } else { "none" },
                );
                let colour = tokens
                    .iter()
                    .rev()
                    .find(|t| !t.starts_with("url(") && matches!(paint(t), Some(Paint::Rgba(_))))
                    .map_or("transparent", |t| t);
                self.set(Prop::BackgroundColor, colour);
                let clip = if tokens.contains(&"text") {
                    "text"
                } else {
                    "border-box"
                };
                self.set(Prop::BackgroundClip, clip);
            }
            "font" => {
                if let Some(size) = font_size_in(&tokens) {
                    self.set(Prop::FontSize, size);
                }
            }
            "margin" => {
                let pick = |i: usize| tokens.get(i).copied();
                if let Some(top) = pick(0) {
                    self.set(Prop::MarginTop, top);
                    let left = pick(3).or(pick(1)).unwrap_or(top);
                    self.set(Prop::MarginLeft, left);
                }
            }
            "inset" => {
                let pick = |i: usize| tokens.get(i).copied();
                if let Some(top) = pick(0) {
                    let right = pick(1).unwrap_or(top);
                    let bottom = pick(2).unwrap_or(top);
                    let left = pick(3).unwrap_or(right);
                    self.set(Prop::Top, top);
                    self.set(Prop::Right, right);
                    self.set(Prop::Bottom, bottom);
                    self.set(Prop::Left, left);
                }
            }
            "overflow" => {
                if let Some(x) = tokens.first() {
                    self.set(Prop::OverflowX, *x);
                    self.set(Prop::OverflowY, *tokens.get(1).unwrap_or(x));
                }
            }
            "animation" | "-webkit-animation" => {
                let mut names = Vec::new();
                let mut fills = Vec::new();
                let mut delays = Vec::new();
                let mut durations = Vec::new();
                for one in split_top(&value, ',') {
                    let mut name = "none".to_owned();
                    let mut fill = "none".to_owned();
                    let mut times = Vec::new();
                    for token in one.split_whitespace() {
                        if seconds(token).is_some() {
                            times.push(token.to_owned());
                        } else if matches!(token, "forwards" | "backwards" | "both") {
                            fill = token.to_owned();
                        } else if !matches!(
                            token,
                            "none"
                                | "infinite"
                                | "normal"
                                | "reverse"
                                | "alternate"
                                | "alternate-reverse"
                                | "running"
                                | "paused"
                                | "linear"
                                | "ease"
                                | "ease-in"
                                | "ease-out"
                                | "ease-in-out"
                                | "step-start"
                                | "step-end"
                        ) && token.parse::<f32>().is_err()
                            && !token.contains('(')
                        {
                            name = token.to_owned();
                        }
                    }
                    names.push(name);
                    fills.push(fill);
                    durations.push(times.first().cloned().unwrap_or_else(|| "0s".into()));
                    delays.push(times.get(1).cloned().unwrap_or_else(|| "0s".into()));
                }
                self.set(Prop::AnimationName, names.join(","));
                self.set(Prop::AnimationFillMode, fills.join(","));
                self.set(Prop::AnimationDuration, durations.join(","));
                self.set(Prop::AnimationDelay, delays.join(","));
            }
            name => {
                if let Some(p) = Prop::named(name) {
                    self.set(p, value);
                }
            }
        }
    }

    /// The ink inside the element, on screen `env`, inside `parent`'s.
    fn ink(&self, tag: &str, parent: &Ink, env: usize, vars: Rc<Vec<(Box<str>, Box<str>)>>) -> Ink {
        let screen = SCREENS[env];
        let mut ink = Ink {
            vars,
            ..parent.clone()
        };
        // Text: its size, colour and visibility, inherited.
        if let Some(size) = self.get(Prop::FontSize) {
            ink.font_px = match size {
                "xx-small" => 9.0,
                "x-small" => 10.0,
                "small" => 13.0,
                "medium" => 16.0,
                "large" => 18.0,
                "x-large" => 24.0,
                "xx-large" => 32.0,
                "xxx-large" => 48.0,
                "smaller" => parent.font_px * 0.83,
                "larger" => parent.font_px * 1.2,
                other => length(
                    other,
                    &Measure::on(env, parent.font_px, Some(parent.font_px)),
                )
                .map_or(parent.font_px, |px| px.max(0.0)),
            };
        }
        if let Some(c) = self.get(Prop::Color) {
            if let Some(p) = paint(c) {
                ink.color = p;
            }
        } else if self.props[Prop::Color as usize].as_deref() == Some("initial") {
            ink.color = Paint::BLACK;
        }
        if let Some(fill) = self.get(Prop::TextFill) {
            ink.fill = paint(fill);
        }
        let measure = Measure::on(env, ink.font_px, Some(screen.width));
        let vertical = Measure::on(env, ink.font_px, Some(screen.height));
        let px = |p: Prop, m: &Measure| self.get(p).and_then(|v| length(v, m));
        // What's behind the text.
        let picture = self.get(Prop::BackgroundImage).is_some_and(|v| v != "none");
        if self
            .get(Prop::BackgroundClip)
            .is_some_and(|c| c.contains("text"))
            && picture
        {
            // Text painted with the picture (gradient text).
            ink.fill = Some(Paint::Unknown);
        }
        if picture {
            ink.background = Paint::Unknown;
        } else if let Some(bg) = self.get(Prop::BackgroundColor) {
            let p = if bg == "currentcolor" {
                Some(ink.color)
            } else {
                paint(bg)
            };
            match (p, parent.background) {
                (Some(Paint::Rgba([r, g, b, 255])), _) => {
                    ink.background = Paint::Rgba([r, g, b, 255]);
                }
                (Some(Paint::Rgba([_, _, _, 0])), _) | (None, _) => {}
                (Some(Paint::Rgba([r, g, b, a])), Paint::Rgba([br, bgg, bb, _])) => {
                    let [r, g, b] = blend([r, g, b], f32::from(a) / 255.0, [br, bgg, bb]);
                    ink.background = Paint::Rgba([r, g, b, 255]);
                }
                _ => ink.background = Paint::Unknown,
            }
        }
        if let Some(v) = self.get(Prop::Visibility) {
            ink.invisible = matches!(v, "hidden" | "collapse");
        }
        // Opacity, multiplied down the tree.
        let mut opacity = self
            .get(Prop::Opacity)
            .and_then(|o| alpha(o.trim()))
            .unwrap_or(1.0);
        if let Some(filter) = self.get(Prop::Filter) {
            for part in filter.split(')') {
                if let Some(arg) = part.trim().strip_prefix("opacity(") {
                    opacity *= alpha(arg.trim()).unwrap_or(1.0);
                }
            }
        }
        ink.opacity = parent.opacity * opacity;
        // What hides the element and everything in it.
        let position = self.get(Prop::Position).unwrap_or("static");
        let out_of_flow = matches!(position, "absolute" | "fixed");
        let display = self.get(Prop::Display);
        let inline = match display {
            Some(d) => d.split_whitespace().next() == Some("inline") || d == "contents",
            None => INLINE.contains(&tag),
        } && !out_of_flow;
        let far_left = |v: Option<f32>| v.is_some_and(|px| px <= -FAR_PX);
        let overflow_x = self.get(Prop::OverflowX).unwrap_or("visible");
        let overflow_y = self.get(Prop::OverflowY).unwrap_or("visible");
        let shows_x = overflow_x == "visible" && overflow_y == "visible";
        let shows_y = overflow_y == "visible" && overflow_x == "visible";
        let tiny = |v: Option<f32>| v.is_some_and(|px| px <= TINY_BOX);
        let zero_box = !inline
            && ((!shows_y
                && (tiny(px(Prop::Height, &vertical)) || tiny(px(Prop::MaxHeight, &vertical))))
                || (!shows_x
                    && (tiny(px(Prop::Width, &measure)) || tiny(px(Prop::MaxWidth, &measure)))));
        let positioned = matches!(position, "absolute" | "fixed" | "relative");
        let moved = positioned
            && (far_left(px(Prop::Left, &measure))
                || far_left(px(Prop::Top, &vertical))
                || px(Prop::Right, &measure).is_some_and(|r| r >= screen.width + FAR_PX)
                || px(Prop::Bottom, &vertical).is_some_and(|b| b >= screen.height + FAR_PX));
        let margins = far_left(px(Prop::MarginLeft, &measure))
            || (!inline && far_left(px(Prop::MarginTop, &vertical)));
        let indent = !inline
            && (far_left(px(Prop::TextIndent, &measure))
                || (!shows_x
                    && px(Prop::TextIndent, &measure).is_some_and(|i| i >= screen.width + FAR_PX)));
        let clipped = out_of_flow
            && self
                .get(Prop::Clip)
                .is_some_and(|c| clip_hides(c, &measure));
        let clip_path = self
            .get(Prop::ClipPath)
            .is_some_and(|c| clip_path_hides(c, &measure));
        // Browsers ignore transforms on inline elements, but mail clients
        // that rewrite markup may not: uncertain, so they hide here too.
        let transformed = self
            .get(Prop::Transform)
            .is_some_and(|t| transform_hides(t, &measure))
            || self.get(Prop::Scale).is_some_and(|s| {
                s.split_whitespace()
                    .any(|f| f.trim_end_matches('%').parse::<f32>() == Ok(0.0))
            })
            || self.get(Prop::Translate).is_some_and(|t| {
                let parts: Vec<&str> = t.split_whitespace().collect();
                parts
                    .first()
                    .and_then(|x| length(x, &measure))
                    .is_some_and(|x| x <= -FAR_PX)
                    || parts
                        .get(1)
                        .and_then(|y| length(y, &vertical))
                        .is_some_and(|y| y <= -FAR_PX)
            });
        ink.gone = parent.gone
            || display == Some("none")
            || self.get(Prop::ContentVisibility) == Some("hidden")
            || ink.opacity < MIN_OPACITY
            || zero_box
            || moved
            || margins
            || indent
            || clipped
            || clip_path
            || transformed;
        ink
    }
}

/// Elements laid out inline unless a style says otherwise.
const INLINE: &[&str] = &[
    "a", "abbr", "acronym", "b", "bdi", "bdo", "big", "br", "cite", "code", "data", "dfn", "em",
    "font", "i", "kbd", "label", "mark", "q", "s", "samp", "small", "span", "strike", "strong",
    "sub", "sup", "time", "tt", "u", "var", "wbr", "del", "ins",
];

/// The size in `font`'s shorthand (`bold 0/0 a`, `12px/1.4 arial`).
fn font_size_in(tokens: &[&str]) -> Option<String> {
    tokens.iter().find_map(|t| {
        let size = t.split('/').next().unwrap_or(t);
        let keyword = matches!(
            size,
            "xx-small"
                | "x-small"
                | "small"
                | "medium"
                | "large"
                | "x-large"
                | "xx-large"
                | "xxx-large"
                | "smaller"
                | "larger"
        );
        let measured = size == "0"
            || size.ends_with('%')
            || split_number(size).is_some_and(|(_, unit)| !unit.is_empty())
            || size.starts_with("calc(")
            || size.starts_with("min(")
            || size.starts_with("max(")
            || size.starts_with("clamp(");
        (keyword || measured).then(|| size.to_owned())
    })
}

/// `value` with its `var(--name, fallback)`s replaced by `vars`' values
/// (the last of a name), followed `MAX_NESTING` deep and kept to
/// `MAX_VALUE * 4` bytes; `None` where one has no value and no fallback.
fn substitute(value: &str, vars: &[(Box<str>, Box<str>)], depth: usize) -> Option<String> {
    if !value.contains("var(") {
        return Some(value.to_owned());
    }
    if depth > MAX_NESTING {
        return None;
    }
    let mut out = String::new();
    let mut rest = value;
    while let Some(at) = rest.find("var(") {
        out.push_str(&rest[..at]);
        let inside = &rest[at + 3..];
        let close = closing_paren(inside)?;
        let args = &inside[1..close];
        let (name, fallback) = match split_top(args, ',').as_slice() {
            [name] => (name.trim(), None),
            [name, ..] => (name.trim(), args.split_once(',').map(|(_, f)| f.trim())),
            [] => return None,
        };
        let found = vars
            .iter()
            .rev()
            .find(|(n, _)| &**n == name)
            .map(|(_, v)| v.to_string())
            .filter(|v| !v.trim().is_empty());
        let replaced = match (found, fallback) {
            (Some(v), _) => substitute(&v, vars, depth + 1)?,
            (None, Some(f)) => substitute(f, vars, depth + 1)?,
            (None, None) => return None,
        };
        out.push_str(&replaced);
        if out.len() > MAX_VALUE * 4 {
            return None;
        }
        rest = &inside[close + 1..];
    }
    out.push_str(rest);
    Some(out)
}

/// Whether `clip: rect(…)` leaves nothing.
fn clip_hides(value: &str, m: &Measure) -> bool {
    let Some(inside) = value
        .strip_prefix("rect(")
        .and_then(|v| v.strip_suffix(')'))
    else {
        return false;
    };
    let edges: Vec<Option<f32>> = inside
        .split([',', ' '])
        .filter(|p| !p.is_empty())
        .map(|p| if p == "auto" { None } else { length(p, m) })
        .collect();
    match edges.as_slice() {
        [top, right, bottom, left] => {
            let height = matches!((top, bottom), (Some(t), Some(b)) if b - t <= TINY_BOX);
            let width = matches!((left, right), (Some(l), Some(r)) if r - l <= TINY_BOX);
            height || width
        }
        _ => false,
    }
}

/// Whether a `clip-path` leaves nothing: an inset of half or more from
/// opposite sides, a circle or ellipse of no size, a polygon of one point.
fn clip_path_hides(value: &str, m: &Measure) -> bool {
    let squeezed = value.trim();
    let percent = |p: &str| {
        p.trim()
            .strip_suffix('%')
            .and_then(|n| n.trim().parse::<f32>().ok())
    };
    if let Some(inside) = squeezed
        .strip_prefix("inset(")
        .and_then(|v| v.split(')').next())
    {
        let parts: Vec<&str> = inside
            .split_whitespace()
            .take_while(|p| *p != "round")
            .collect();
        let pct: Vec<Option<f32>> = parts.iter().map(|p| percent(p)).collect();
        let pick = |i: usize| match pct.len() {
            1 => pct[0],
            2 => pct[i % 2],
            3 => [pct[0], pct[1], pct[2], pct[1]][i],
            _ => pct.get(i).copied().flatten(),
        };
        let full =
            |a: Option<f32>, b: Option<f32>| matches!((a, b), (Some(a), Some(b)) if a + b >= 100.0);
        return full(pick(0), pick(2)) || full(pick(1), pick(3));
    }
    for shape in ["circle(", "ellipse("] {
        if let Some(inside) = squeezed
            .strip_prefix(shape)
            .and_then(|v| v.split(')').next())
        {
            let radii: Vec<&str> = inside
                .split_whitespace()
                .take_while(|p| *p != "at")
                .collect();
            return !radii.is_empty()
                && radii
                    .iter()
                    .any(|r| length(r, m).is_some_and(|px| px <= 0.0) || percent(r) == Some(0.0));
        }
    }
    if let Some(inside) = squeezed
        .strip_prefix("polygon(")
        .and_then(|v| v.strip_suffix(')'))
    {
        let points: Vec<String> = inside
            .split(',')
            .map(|p| p.split_whitespace().collect::<Vec<_>>().join(" "))
            .filter(|p| !p.contains("nonzero") && !p.contains("evenodd"))
            .collect();
        return !points.is_empty() && points.iter().all(|p| *p == points[0]);
    }
    false
}

/// Whether a `transform` leaves nothing: scaled to nothing, moved more than
/// `FAR_PX` off the page, or a matrix of no area.
fn transform_hides(value: &str, m: &Measure) -> bool {
    let mut rest = value;
    while let Some(open) = rest.find('(') {
        let name = rest[..open].trim().trim_start_matches(',');
        let Some(close) = rest[open..].find(')') else {
            break;
        };
        let args: Vec<&str> = rest[open + 1..open + close]
            .split([',', ' '])
            .filter(|a| !a.is_empty())
            .collect();
        let number = |i: usize| {
            args.get(i)
                .and_then(|a| a.trim_end_matches('%').parse::<f32>().ok())
        };
        let far = |i: usize| {
            args.get(i)
                .and_then(|a| length(a, m))
                .is_some_and(|px| px <= -FAR_PX)
        };
        let hides = match name {
            "scale" => number(0) == Some(0.0) || number(1) == Some(0.0),
            "scalex" | "scaley" | "scale3d" => args.iter().any(|a| a.parse::<f32>() == Ok(0.0)),
            "translate" => far(0) || far(1),
            "translatex" | "translatey" | "translate3d" => {
                far(0) || (name == "translate3d" && far(1))
            }
            "matrix" => {
                let (a, b, c, d) = (number(0), number(1), number(2), number(3));
                matches!((a, b, c, d), (Some(a), Some(b), Some(c), Some(d)) if (a * d - b * c).abs() < 1e-6)
            }
            _ => false,
        };
        if hides {
            return true;
        }
        rest = &rest[open + close + 1..];
    }
    false
}

/// How text inside an element is drawn on one screen.
#[derive(Clone, Debug)]
pub struct Ink {
    /// The element (or one around it) isn't drawn at all.
    pub gone: bool,
    color: Paint,
    /// `-webkit-text-fill-color`, drawn instead of `color`.
    fill: Option<Paint>,
    /// What's behind the text: an opaque colour, or `Unknown` (a picture).
    background: Paint,
    font_px: f32,
    invisible: bool,
    /// The opacities of the elements around it, multiplied.
    opacity: f32,
    vars: Rc<Vec<(Box<str>, Box<str>)>>,
}

impl Default for Ink {
    /// Black text on white, as mail is shown unless it says otherwise.
    fn default() -> Self {
        Self {
            gone: false,
            color: Paint::BLACK,
            fill: None,
            background: Paint::WHITE,
            font_px: 16.0,
            invisible: false,
            opacity: 1.0,
            vars: Rc::new(Vec::new()),
        }
    }
}

impl Ink {
    /// Whether text drawn so isn't seen: not drawn, invisible, too small,
    /// transparent, or too close to what's behind it in colour (its alpha
    /// and the opacity above it blended in).
    pub fn text_hidden(&self) -> bool {
        if self.gone || self.invisible || self.font_px < TINY_PX {
            return true;
        }
        let fg = self.fill.unwrap_or(self.color);
        let Paint::Rgba([r, g, b, a]) = fg else {
            return false;
        };
        let alpha = f32::from(a) / 255.0 * self.opacity;
        if alpha < MIN_OPACITY {
            return true;
        }
        match self.background {
            Paint::Rgba([br, bg, bb, _]) => {
                let back = [br, bg, bb];
                let seen = blend([r, g, b], alpha, back);
                let distance: u32 = seen
                    .iter()
                    .zip(back)
                    .map(|(x, y)| u32::from(x.abs_diff(y)))
                    .sum();
                distance <= 30 || contrast(seen, back) < MIN_CONTRAST
            }
            Paint::Unknown => false,
        }
    }
}

/// Whether text is hidden on every screen.
pub fn text_hidden_everywhere(inks: &[Ink; ENVS]) -> bool {
    inks.iter().all(Ink::text_hidden)
}

/// Whether an element isn't drawn on any screen.
pub fn gone_everywhere(inks: &[Ink; ENVS]) -> bool {
    inks.iter().all(|i| i.gone)
}

#[cfg(test)]
#[path = "css_tests.rs"]
mod tests;
