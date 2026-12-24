//! Themes: the person's own colors, corner radii and fonts, laid over the
//! built-in look.
//!
//! The interface draws everything from a few design tokens: the color roles
//! of [`Colors`] (background, surfaces, text, the accent, the status colors
//! and the hues things are told apart by, `hue_green` … `hue_fuchsia`), the five corner radii (`radius_xs` … `radius_xl`) and two font
//! families. A theme is a JSON file in the themes folder (`dir_for`) that
//! overrides any of them; whatever it leaves out keeps Picacho's own value:
//!
//! ```json
//! {
//!   "name": "Harbor",
//!   "light": { "bg": "#f3f1ec", "text": "#1f2a33", "accent": "#1f6f8b" },
//!   "dark": { "bg": "#14191d", "text": "#e6edf2", "accent": "#7cc4dc" },
//!   "radius": { "md": 6, "lg": 8 },
//!   "font": { "family": "Inter", "mono": "JetBrains Mono", "emoji": "system" }
//! }
//! ```
//!
//! Colors a theme doesn't give are worked out from the ones it does where
//! they belong together ([`resolve`]): a new background brings its own
//! surfaces, border and quiet text; a new accent its hover, its soft tint and
//! the text drawn on it. So three colors make a whole palette, and a theme
//! that only changes the accent keeps working with every other token.
//!
//! The chosen theme (preference [`PREFERENCE`]) is applied by
//! `MailApp::apply_theme`, which makes it the *active* theme here: views read
//! it through `Colors::new`, the radius functions and [`ui_font`], all on the
//! main thread. Files are reloaded when they change, and Settings has a
//! picker and an editor that writes them.
use super::*;
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The preference naming the chosen theme (its file name without `.json`);
/// empty for Picacho's own look.
pub(super) const PREFERENCE: &str = "custom-theme";
/// The preference the home screen widgets read their accent from when a
/// theme changes it (`manage::widgets`): four hex colors, comma-separated.
pub(super) const WIDGET_ACCENT_PREFERENCE: &str = crate::manage::widgets::THEME_ACCENT_PREFERENCE;
/// The largest corner radius a theme can give, in points.
pub(super) const MAX_RADIUS: f32 = 32.;
/// How often the themes folder is checked for edits.
#[cfg_attr(any(test, target_os = "android", target_os = "ios"), allow(dead_code))]
pub(super) const WATCH_INTERVAL: Duration = Duration::from_millis(1500);

const WHITE: u32 = 0xffffff;
const BLACK: u32 = 0x000000;

/// A color role of [`Colors`], named in theme files as its `key`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Token {
    Bg,
    Surface,
    Raised,
    Text,
    Muted,
    Border,
    Accent,
    AccentHover,
    OnAccent,
    Soft,
    Danger,
    Warning,
    Success,
    OnStatus,
    HueGreen,
    HueTeal,
    HueSky,
    HueBlue,
    HueIndigo,
    HueViolet,
    HuePink,
    HueRed,
    HueOrange,
    HueAmber,
    HueLime,
    HueBrown,
    HueSlate,
    HueFuchsia,
}
impl Token {
    pub(super) const ALL: [Self; 28] = [
        Self::Bg,
        Self::Surface,
        Self::Raised,
        Self::Text,
        Self::Muted,
        Self::Border,
        Self::Accent,
        Self::AccentHover,
        Self::OnAccent,
        Self::Soft,
        Self::Danger,
        Self::Warning,
        Self::Success,
        Self::OnStatus,
        Self::HueGreen,
        Self::HueTeal,
        Self::HueSky,
        Self::HueBlue,
        Self::HueIndigo,
        Self::HueViolet,
        Self::HuePink,
        Self::HueRed,
        Self::HueOrange,
        Self::HueAmber,
        Self::HueLime,
        Self::HueBrown,
        Self::HueSlate,
        Self::HueFuchsia,
    ];
    /// The colors things are told apart by, in the editor's order.
    pub(super) const HUES: [Self; 14] = [
        Self::HueGreen,
        Self::HueTeal,
        Self::HueSky,
        Self::HueBlue,
        Self::HueIndigo,
        Self::HueViolet,
        Self::HuePink,
        Self::HueRed,
        Self::HueOrange,
        Self::HueAmber,
        Self::HueLime,
        Self::HueBrown,
        Self::HueSlate,
        Self::HueFuchsia,
    ];
    /// The hue it gives, if it's one.
    pub(super) fn hue(self) -> Option<Hue> {
        Some(match self {
            Self::HueGreen => Hue::Green,
            Self::HueTeal => Hue::Teal,
            Self::HueSky => Hue::Sky,
            Self::HueBlue => Hue::Blue,
            Self::HueIndigo => Hue::Indigo,
            Self::HueViolet => Hue::Violet,
            Self::HuePink => Hue::Pink,
            Self::HueRed => Hue::Red,
            Self::HueOrange => Hue::Orange,
            Self::HueAmber => Hue::Amber,
            Self::HueLime => Hue::Lime,
            Self::HueBrown => Hue::Brown,
            Self::HueSlate => Hue::Slate,
            Self::HueFuchsia => Hue::Fuchsia,
            _ => return None,
        })
    }
    /// Its name in theme files.
    pub(super) fn key(self) -> &'static str {
        match self {
            Self::Bg => "bg",
            Self::Surface => "surface",
            Self::Raised => "raised",
            Self::Text => "text",
            Self::Muted => "muted",
            Self::Border => "border",
            Self::Accent => "accent",
            Self::AccentHover => "accent_hover",
            Self::OnAccent => "on_accent",
            Self::Soft => "soft",
            Self::Danger => "danger",
            Self::Warning => "warning",
            Self::Success => "success",
            Self::OnStatus => "on_status",
            Self::HueGreen => "hue_green",
            Self::HueTeal => "hue_teal",
            Self::HueSky => "hue_sky",
            Self::HueBlue => "hue_blue",
            Self::HueIndigo => "hue_indigo",
            Self::HueViolet => "hue_violet",
            Self::HuePink => "hue_pink",
            Self::HueRed => "hue_red",
            Self::HueOrange => "hue_orange",
            Self::HueAmber => "hue_amber",
            Self::HueLime => "hue_lime",
            Self::HueBrown => "hue_brown",
            Self::HueSlate => "hue_slate",
            Self::HueFuchsia => "hue_fuchsia",
        }
    }
    /// Its name in the theme editor.
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Bg => t!("theme-token-bg"),
            Self::Surface => t!("theme-token-surface"),
            Self::Raised => t!("theme-token-raised"),
            Self::Text => t!("theme-token-text"),
            Self::Muted => t!("theme-token-muted"),
            Self::Border => t!("theme-token-border"),
            Self::Accent => t!("theme-token-accent"),
            Self::AccentHover => t!("theme-token-accent-hover"),
            Self::OnAccent => t!("theme-token-on-accent"),
            Self::Soft => t!("theme-token-soft"),
            Self::Danger => t!("theme-token-danger"),
            Self::Warning => t!("theme-token-warning"),
            Self::Success => t!("theme-token-success"),
            Self::OnStatus => t!("theme-token-on-status"),
            Self::HueGreen => t!("theme-token-hue-green"),
            Self::HueTeal => t!("theme-token-hue-teal"),
            Self::HueSky => t!("theme-token-hue-sky"),
            Self::HueBlue => t!("theme-token-hue-blue"),
            Self::HueIndigo => t!("theme-token-hue-indigo"),
            Self::HueViolet => t!("theme-token-hue-violet"),
            Self::HuePink => t!("theme-token-hue-pink"),
            Self::HueRed => t!("theme-token-hue-red"),
            Self::HueOrange => t!("theme-token-hue-orange"),
            Self::HueAmber => t!("theme-token-hue-amber"),
            Self::HueLime => t!("theme-token-hue-lime"),
            Self::HueBrown => t!("theme-token-hue-brown"),
            Self::HueSlate => t!("theme-token-hue-slate"),
            Self::HueFuchsia => t!("theme-token-hue-fuchsia"),
        }
    }
    pub(super) fn get(self, c: &Colors) -> u32 {
        match self {
            Self::Bg => c.bg,
            Self::Surface => c.surface,
            Self::Raised => c.raised,
            Self::Text => c.text,
            Self::Muted => c.muted,
            Self::Border => c.border,
            Self::Accent => c.accent,
            Self::AccentHover => c.accent_hover,
            Self::OnAccent => c.on_accent,
            Self::Soft => c.soft,
            Self::Danger => c.danger,
            Self::Warning => c.warning,
            Self::Success => c.success,
            Self::OnStatus => c.on_status,
            hue => c.hues.solid[hue.hue().map_or(0, |h| h as usize)],
        }
    }
    pub(super) fn set(self, c: &mut Colors, value: u32) {
        let slot = match self {
            Self::Bg => &mut c.bg,
            Self::Surface => &mut c.surface,
            Self::Raised => &mut c.raised,
            Self::Text => &mut c.text,
            Self::Muted => &mut c.muted,
            Self::Border => &mut c.border,
            Self::Accent => &mut c.accent,
            Self::AccentHover => &mut c.accent_hover,
            Self::OnAccent => &mut c.on_accent,
            Self::Soft => &mut c.soft,
            Self::Danger => &mut c.danger,
            Self::Warning => &mut c.warning,
            Self::Success => &mut c.success,
            Self::OnStatus => &mut c.on_status,
            hue => &mut c.hues.solid[hue.hue().map_or(0, |h| h as usize)],
        };
        *slot = value & 0xffffff;
    }
}

/// One of the five corner radii (see `radius_xs` … `radius_xl`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Radius {
    Xs,
    Sm,
    Md,
    Lg,
    Xl,
}
impl Radius {
    pub(super) const ALL: [Self; 5] = [Self::Xs, Self::Sm, Self::Md, Self::Lg, Self::Xl];
    /// Picacho's own size.
    pub(super) fn builtin(self) -> f32 {
        match self {
            Self::Xs => 4.,
            Self::Sm => 7.,
            Self::Md => 10.,
            Self::Lg => 14.,
            Self::Xl => 18.,
        }
    }
    pub(super) fn key(self) -> &'static str {
        match self {
            Self::Xs => "xs",
            Self::Sm => "sm",
            Self::Md => "md",
            Self::Lg => "lg",
            Self::Xl => "xl",
        }
    }
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Xs => t!("theme-radius-xs"),
            Self::Sm => t!("theme-radius-sm"),
            Self::Md => t!("theme-radius-md"),
            Self::Lg => t!("theme-radius-lg"),
            Self::Xl => t!("theme-radius-xl"),
        }
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// A color as theme files write it: `#rrggbb` (or `#rgb`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Hex(pub u32);
impl Hex {
    pub(super) fn parse(text: &str) -> Option<Self> {
        let digits = text.trim().strip_prefix('#')?;
        if !digits.chars().all(|ch| ch.is_ascii_hexdigit()) {
            return None;
        }
        match digits.len() {
            6 => u32::from_str_radix(digits, 16).ok().map(Self),
            3 => {
                let v = u32::from_str_radix(digits, 16).ok()?;
                let (r, g, b) = ((v >> 8) & 0xf, (v >> 4) & 0xf, v & 0xf);
                Some(Self(((r * 0x11) << 16) | ((g * 0x11) << 8) | (b * 0x11)))
            }
            _ => None,
        }
    }
}
impl std::fmt::Display for Hex {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "#{:06x}", self.0 & 0xffffff)
    }
}
impl Serialize for Hex {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}
impl<'de> Deserialize<'de> for Hex {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let text = String::deserialize(d)?;
        Hex::parse(&text).ok_or_else(|| {
            serde::de::Error::custom(format!("\"{text}\" is not a color like \"#1f6f8b\""))
        })
    }
}

/// The font families a theme gives.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Fonts {
    /// The interface's text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub family: Option<String>,
    /// Code, fingerprints and other fixed-width text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mono: Option<String>,
    /// Emoji, here and in mail (`emoji_fonts::Choice::named`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub emoji: Option<String>,
}
impl Fonts {
    fn is_empty(&self) -> bool {
        self.family.is_none() && self.mono.is_none() && self.emoji.is_none()
    }
}

/// A theme file: everything in it is optional.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ThemeFile {
    #[serde(default)]
    pub name: String,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub light: BTreeMap<Token, Hex>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub dark: BTreeMap<Token, Hex>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub radius: BTreeMap<Radius, f32>,
    #[serde(default, skip_serializing_if = "Fonts::is_empty")]
    pub font: Fonts,
}
impl ThemeFile {
    /// Reads a theme file's text, saying what is wrong with it if anything.
    pub(super) fn parse(text: &str) -> Result<Self, String> {
        let file: Self = serde_json::from_str(text).map_err(|e| explain(&e))?;
        file.validate()?;
        Ok(file)
    }
    pub(super) fn validate(&self) -> Result<(), String> {
        for (r, value) in &self.radius {
            if !value.is_finite() || !(0. ..=MAX_RADIUS).contains(value) {
                return Err(t!(
                    "theme-error-radius",
                    size = r.key(),
                    max = MAX_RADIUS as i64
                )
                .to_owned());
            }
        }
        let fonts = [&self.font.family, &self.font.mono, &self.font.emoji];
        for family in fonts.into_iter().flatten() {
            if family.trim().is_empty() || family.chars().any(char::is_control) {
                return Err(t!("theme-error-font").to_owned());
            }
        }
        Ok(())
    }
    pub(super) fn to_json(&self) -> String {
        let mut text = serde_json::to_string_pretty(self).unwrap_or_default();
        text.push('\n');
        text
    }
    pub(super) fn colors(&self, dark: bool) -> &BTreeMap<Token, Hex> {
        if dark { &self.dark } else { &self.light }
    }
    pub(super) fn colors_mut(&mut self, dark: bool) -> &mut BTreeMap<Token, Hex> {
        if dark {
            &mut self.dark
        } else {
            &mut self.light
        }
    }
    /// Its name, or `fallback` (its file's) when it gives none.
    pub(super) fn display_name<'a>(&'a self, fallback: &'a str) -> &'a str {
        let name = self.name.trim();
        if name.is_empty() { fallback } else { name }
    }
}

/// What is wrong with a theme file, worded for people rather than as
/// serde's message, with the line it is on.
fn explain(e: &serde_json::Error) -> String {
    let message = e.to_string();
    // serde ends its messages with where: drop it, the line is given below.
    let message = message
        .rsplit_once(" at line ")
        .map_or(message.as_str(), |(m, _)| m);
    let quoted = |prefix: &str| {
        let rest = message.split_once(prefix)?.1;
        Some(rest.split_once('`')?.0.to_owned())
    };
    let line = e.line() as i64;
    if let Some(name) = quoted("unknown variant `") {
        if message.contains("`bg`") {
            t!("theme-error-unknown-color", name = name, line = line)
        } else {
            t!("theme-error-unknown-radius", name = name, line = line)
        }
    } else if let Some(name) = quoted("unknown field `") {
        t!("theme-error-unknown-setting", name = name, line = line)
    } else if e.is_syntax() || e.is_eof() {
        t!("theme-error-syntax", line = line)
    } else {
        t!("theme-error-at-line", error = message, line = line)
    }
}

/// `a` moved `t` (0 to 1) of the way to `b`, channel by channel.
pub(super) fn mix(a: u32, b: u32, t: f32) -> u32 {
    let channel = |shift: u32| {
        let (x, y) = (((a >> shift) & 0xff) as f32, ((b >> shift) & 0xff) as f32);
        ((x + (y - x) * t).round().clamp(0., 255.) as u32) << shift
    };
    channel(16) | channel(8) | channel(0)
}

/// The relative luminance of an sRGB color (WCAG 2).
fn luminance(c: u32) -> f32 {
    let linear = |shift: u32| {
        let v = ((c >> shift) & 0xff) as f32 / 255.;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(16) + 0.7152 * linear(8) + 0.0722 * linear(0)
}

/// The contrast ratio between two colors, 1 to 21 (WCAG 2).
pub(super) fn contrast(a: u32, b: u32) -> f32 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// Whichever of `light` and `dark` reads better on every one of `backs`.
fn legible_on(backs: &[u32], light: u32, dark: u32) -> u32 {
    let worst = |fore: u32| {
        backs
            .iter()
            .map(|&b| contrast(fore, b))
            .fold(f32::INFINITY, f32::min)
    };
    if worst(light) >= worst(dark) {
        light
    } else {
        dark
    }
}

/// `base` with the theme's colors `given` laid over it, and the colors that
/// belong with them worked out where the theme doesn't give them too.
pub(super) fn resolve(base: Colors, given: &BTreeMap<Token, Hex>, dark: bool) -> Colors {
    use Token::*;
    let mut c = base;
    for (token, hex) in given {
        token.set(&mut c, hex.0);
    }
    let has = |t: Token| given.contains_key(&t);
    // Surfaces lift off the background toward white, as Picacho's own do:
    // a light theme's a long way (they are nearly white already), a dark
    // theme's a little.
    if has(Bg) {
        if !has(Surface) {
            c.surface = mix(c.bg, WHITE, if dark { 0.04 } else { 0.35 });
        }
        if !has(Raised) {
            c.raised = mix(c.bg, WHITE, if dark { 0.07 } else { 0.6 });
        }
    }
    if has(Bg) || has(Text) {
        if !has(Border) {
            c.border = mix(c.bg, c.text, if dark { 0.16 } else { 0.12 });
        }
        if !has(Muted) {
            c.muted = mix(c.text, c.bg, 0.3);
        }
    }
    if has(Accent) {
        if !has(AccentHover) {
            c.accent_hover = mix(c.accent, WHITE, if dark { 0.18 } else { 0.06 });
        }
        if !has(OnAccent) {
            c.on_accent = legible_on(
                &[c.accent, c.accent_hover],
                WHITE,
                mix(c.accent, BLACK, 0.85),
            );
        }
    }
    if (has(Accent) || has(Bg)) && !has(Soft) {
        c.soft = mix(c.bg, c.accent, if dark { 0.2 } else { 0.14 });
    }
    if (has(Danger) || has(Success)) && !has(OnStatus) {
        c.on_status = legible_on(&[c.danger, c.success], WHITE, mix(c.bg, BLACK, 0.3));
    }
    let mut hues = c.hues;
    hues.settle(|h| given.keys().any(|t| t.hue() == Some(h)), &c);
    c.hues = hues;
    c
}

/// A pair of colors drawn one on the other that reads poorly.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct ContrastIssue {
    pub fore: Token,
    pub back: Token,
    pub ratio: f32,
    pub needed: f32,
}

/// The pairs the interface draws one on the other, and the contrast each
/// needs: 4.5:1 for text (WCAG AA), 3:1 for the warning color and the hues,
/// which mark rather than spell out (a hue's text is worked out to read).
const PAIRS: [(Token, Token, f32); 12] = [
    (Token::Text, Token::Bg, 4.5),
    (Token::Text, Token::Surface, 4.5),
    (Token::Text, Token::Raised, 4.5),
    (Token::Text, Token::Soft, 4.5),
    (Token::Muted, Token::Bg, 4.5),
    (Token::Muted, Token::Surface, 4.5),
    (Token::Accent, Token::Surface, 4.5),
    (Token::OnAccent, Token::Accent, 4.5),
    (Token::Danger, Token::Surface, 4.5),
    (Token::OnStatus, Token::Danger, 4.5),
    (Token::OnStatus, Token::Success, 4.5),
    (Token::Warning, Token::Surface, 3.),
];

/// The pairs of `c` that read too poorly.
pub(super) fn contrast_issues(c: &Colors) -> Vec<ContrastIssue> {
    let hues = Token::HUES.map(|h| (h, Token::Surface, 3.));
    PAIRS
        .iter()
        .chain(&hues)
        .filter_map(|&(fore, back, needed)| {
            let ratio = contrast(fore.get(c), back.get(c));
            // A hundredth of slack: ratios are worked out from rounded colors.
            (ratio + 0.01 < needed).then_some(ContrastIssue {
                fore,
                back,
                ratio,
                needed,
            })
        })
        .collect()
}

/// The theme in use, and what it resolved to.
struct Active {
    theme: Option<Rc<ThemeFile>>,
    radii: [f32; 5],
    ui_font: SharedString,
    mono_font: Option<SharedString>,
    /// Families the theme names that aren't installed (left out: GPUI
    /// panics on a font it can't find).
    missing_fonts: Vec<String>,
}
impl Default for Active {
    fn default() -> Self {
        Self {
            theme: None,
            radii: Radius::ALL.map(Radius::builtin),
            ui_font: SYSTEM_FONT.into(),
            mono_font: None,
            missing_fonts: Vec::new(),
        }
    }
}
/// The interface's font when a theme doesn't give one.
pub(super) const SYSTEM_FONT: &str = crate::display::UI_FONT;
/// Families GPUI resolves itself rather than finding them installed.
const GENERIC_FONTS: [&str; 2] = [SYSTEM_FONT, "monospace"];

thread_local! {
    static ACTIVE: RefCell<Active> = RefCell::new(Active::default());
    /// The installed font families, read the first time a theme names one.
    static INSTALLED: RefCell<Option<Vec<String>>> = const { RefCell::new(None) };
}

/// Makes `theme` the one views draw with (None: Picacho's own look).
/// `installed` lists the font families on this computer; it is only asked
/// for when the theme names fonts.
pub(super) fn set_active(theme: Option<ThemeFile>, installed: impl FnOnce() -> Vec<String>) {
    let mut active = Active::default();
    if let Some(theme) = theme {
        for (r, value) in &theme.radius {
            active.radii[r.index()] = value.clamp(0., MAX_RADIUS);
        }
        let families = [&theme.font.family, &theme.font.mono];
        if families.iter().any(|f| f.is_some()) {
            let found = INSTALLED.with(|cache| {
                let mut cache = cache.borrow_mut();
                let list = cache.get_or_insert_with(installed);
                families.map(|family| {
                    let family = family.as_deref()?.trim();
                    let name = find_font(list, family);
                    if name.is_none() {
                        active.missing_fonts.push(family.to_owned());
                    }
                    name
                })
            });
            let [ui, mono] = found;
            if let Some(ui) = ui {
                active.ui_font = ui.into();
            }
            active.mono_font = mono.map(SharedString::from);
        }
        active.theme = Some(Rc::new(theme));
    }
    ACTIVE.with(|a| *a.borrow_mut() = active);
}

/// `family` as it is installed (matched without regard to case), or a
/// family GPUI resolves itself.
fn find_font(installed: &[String], family: &str) -> Option<String> {
    GENERIC_FONTS
        .iter()
        .find(|g| g.eq_ignore_ascii_case(family))
        .map(|g| (*g).to_owned())
        .or_else(|| {
            installed
                .iter()
                .find(|f| f.eq_ignore_ascii_case(family))
                .cloned()
        })
}

/// The installed font families people can choose for a theme: sorted,
/// each once, without the system's hidden ones (named with a leading dot).
/// Read once, like those themes name.
pub(super) fn installed_fonts(installed: impl FnOnce() -> Vec<String>) -> Vec<String> {
    let mut fonts =
        INSTALLED.with(|cache| cache.borrow_mut().get_or_insert_with(installed).clone());
    fonts.retain(|f| !f.trim().is_empty() && !f.starts_with('.'));
    fonts.sort_by_key(|f| f.to_lowercase());
    fonts.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
    fonts
}

/// Forgets the installed fonts read so far, so the next theme naming a
/// font reads them again (Settings → Reload, after installing one).
pub(super) fn forget_installed_fonts() {
    INSTALLED.with(|cache| *cache.borrow_mut() = None);
}

/// The theme views draw with, if any.
pub(super) fn active() -> Option<Rc<ThemeFile>> {
    ACTIVE.with(|a| a.borrow().theme.clone())
}

/// `base`, Picacho's own palette, with the active theme laid over it.
pub(super) fn overlay(base: Colors, dark: bool) -> Colors {
    ACTIVE.with(|a| match &a.borrow().theme {
        Some(theme) => resolve(base, theme.colors(dark), dark),
        None => base,
    })
}

/// A corner radius, in points.
pub(super) fn radius(r: Radius) -> f32 {
    ACTIVE.with(|a| a.borrow().radii[r.index()])
}

/// The interface's font family.
pub(super) fn ui_font() -> SharedString {
    ACTIVE.with(|a| a.borrow().ui_font.clone())
}

/// The fixed-width family the theme gives, if any (views keep their own
/// otherwise).
pub(super) fn mono_font() -> Option<SharedString> {
    ACTIVE.with(|a| a.borrow().mono_font.clone())
}

/// Font families the active theme names that aren't installed.
pub(super) fn missing_fonts() -> Vec<String> {
    ACTIVE.with(|a| a.borrow().missing_fonts.clone())
}

/// gpui-component's own fonts and radii, as they were before a theme
/// changed them: its `Theme::change` sets them only from its configs, so
/// turning a theme off puts these back.
#[derive(Clone)]
struct ComponentLook {
    font_family: SharedString,
    mono_font_family: SharedString,
    radius: Pixels,
    radius_lg: Pixels,
}
thread_local! {
    static COMPONENT_LOOK: RefCell<Option<ComponentLook>> = const { RefCell::new(None) };
}

/// Gives gpui-component's controls (text fields, tooltips, pickers) the
/// active theme's fonts and radii: its radii in proportion to ours, so
/// without a theme they keep their own.
pub(super) fn style_components(t: &mut gpui_component::Theme) {
    let look = COMPONENT_LOOK.with(|look| {
        look.borrow_mut()
            .get_or_insert_with(|| ComponentLook {
                font_family: t.font_family.clone(),
                mono_font_family: t.mono_font_family.clone(),
                radius: t.radius,
                radius_lg: t.radius_lg,
            })
            .clone()
    });
    ACTIVE.with(|a| {
        let a = a.borrow();
        t.font_family = if a.ui_font == SYSTEM_FONT {
            look.font_family
        } else {
            a.ui_font.clone()
        };
        t.mono_font_family = a.mono_font.clone().unwrap_or(look.mono_font_family);
        let scale = |r: Radius| a.radii[r.index()] / r.builtin();
        t.radius = look.radius * scale(Radius::Md);
        t.radius_lg = look.radius_lg * scale(Radius::Lg);
    });
}

/// A theme file in the themes folder.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Stored {
    /// Its file name without `.json`: what the preference names.
    pub id: String,
    pub file: ThemeFile,
}
impl Stored {
    pub(super) fn name(&self) -> &str {
        self.file.display_name(&self.id)
    }
}

/// What the themes folder held when last read: each file's name, time and
/// size, to see when it changes.
pub(super) type Stamp = Vec<(String, Option<web_time::SystemTime>, u64)>;

/// The themes folder's themes.
#[derive(Clone, Debug, Default)]
pub(super) struct Library {
    pub dir: PathBuf,
    /// In name order.
    pub themes: Vec<Stored>,
    /// Files that couldn't be read: their name and what is wrong.
    pub errors: Vec<(String, String)>,
    pub stamp: Stamp,
}
impl Library {
    /// Reads every `.json` file in `dir` (none when there is no `dir`).
    pub(super) fn load(dir: &Path) -> Self {
        let mut library = Self {
            dir: dir.to_owned(),
            stamp: stamp(dir),
            ..Self::default()
        };
        for (name, ..) in &library.stamp {
            let Some(id) = name.strip_suffix(".json") else {
                continue;
            };
            match crate::sys::fs::read_to_string(dir.join(name))
                .map_err(|e| e.to_string())
                .and_then(|text| ThemeFile::parse(&text))
            {
                Ok(file) => library.themes.push(Stored {
                    id: id.to_owned(),
                    file,
                }),
                Err(e) => library.errors.push((name.clone(), e)),
            }
        }
        library
            .themes
            .sort_by_cached_key(|t| (t.name().to_lowercase(), t.id.clone()));
        library
    }
    pub(super) fn get(&self, id: &str) -> Option<&Stored> {
        self.themes.iter().find(|t| t.id == id)
    }
    /// Whether the folder changed since it was read (desktops' theme editor).
    #[cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
    pub(super) fn changed(&self) -> bool {
        stamp(&self.dir) != self.stamp
    }
    /// A file name (without `.json`) for a new theme called `name`: its
    /// letters and digits, lowercase, joined by dashes, numbered when taken.
    pub(super) fn new_id(&self, name: &str) -> String {
        let mut slug = String::new();
        for ch in name.trim().chars().flat_map(char::to_lowercase) {
            if ch.is_alphanumeric() {
                slug.push(ch);
            } else if !slug.ends_with('-') && !slug.is_empty() {
                slug.push('-');
            }
        }
        let slug = slug.trim_end_matches('-');
        let slug = if slug.is_empty() { "theme" } else { slug };
        let taken = |id: &str| {
            self.themes.iter().any(|t| t.id == id)
                || self.errors.iter().any(|(n, _)| n == &format!("{id}.json"))
        };
        if !taken(slug) {
            return slug.to_owned();
        }
        (2..)
            .map(|n| format!("{slug}-{n}"))
            .find(|id| !taken(id))
            .unwrap_or_default()
    }
}

/// The `.json` files in `dir`, sorted by name.
fn stamp(dir: &Path) -> Stamp {
    let Ok(entries) = crate::sys::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut stamp: Stamp = entries
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_str()?.to_owned();
            if !name.ends_with(".json") || name.starts_with('.') {
                return None;
            }
            let meta = e.metadata().ok()?;
            meta.is_file()
                .then(|| (name, meta.modified().ok(), meta.len()))
        })
        .collect();
    stamp.sort();
    stamp
}

/// Whether `id` can name a file in the themes folder (and nothing outside it).
fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && !id.starts_with('.')
        && id
            .chars()
            .all(|ch| ch.is_alphanumeric() || ch == '-' || ch == '_' || ch == ' ')
}

/// Writes `file` as theme `id` in `dir`, whole: it is written beside and
/// then moved into place, so the folder's watcher never reads half of it.
pub(super) fn save(dir: &Path, id: &str, file: &ThemeFile) -> std::io::Result<()> {
    if !valid_id(id) {
        return Err(std::io::Error::other(t!("theme-error-file-name")));
    }
    crate::sys::fs::create_dir_all(dir)?;
    let partial = dir.join(format!(".{id}.json.partial"));
    crate::sys::fs::write(&partial, file.to_json())?;
    crate::sys::fs::rename(&partial, dir.join(format!("{id}.json")))
}

/// Deletes theme `id`'s file from `dir`.
pub(super) fn delete(dir: &Path, id: &str) -> std::io::Result<()> {
    if !valid_id(id) {
        return Err(std::io::Error::other(t!("theme-error-file-name")));
    }
    crate::sys::fs::remove_file(dir.join(format!("{id}.json")))
}

/// The themes folder for the data directory `data`: in Picacho's settings
/// folder (see `paths::config_dir`) beside `shortcuts.txt` on computers, in the data directory on
/// phones (which have no settings folder of their own) and in tests.
pub(super) fn dir_for(data: &Path) -> PathBuf {
    #[cfg(any(test, target_os = "android", target_os = "ios"))]
    return data.join("themes");
    #[allow(unreachable_code)]
    crate::manage::paths::config_dir()
        .map(|dir| dir.join("themes"))
        .unwrap_or_else(|| data.join("themes"))
}

/// A GPUI color as a theme token's `0xrrggbb` (its alpha dropped).
pub(super) fn from_hsla(color: Hsla) -> u32 {
    let rgba = Rgba::from(color);
    let byte = |v: f32| (v.clamp(0., 1.) * 255.).round() as u32;
    byte(rgba.r) << 16 | byte(rgba.g) << 8 | byte(rgba.b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;

    fn builtin(dark: bool) -> Colors {
        Colors::builtin(dark, Accent::Green)
    }

    #[test]
    fn hex_reads_both_lengths_and_refuses_the_rest() {
        assert_eq!(Hex::parse("#1f6f8b"), Some(Hex(0x1f6f8b)));
        assert_eq!(Hex::parse(" #ABC "), Some(Hex(0xaabbcc)));
        for bad in ["1f6f8b", "#1f6f8", "#gggggg", "#1f6f8b00", "", "#"] {
            assert_eq!(Hex::parse(bad), None, "{bad}");
        }
        assert_eq!(Hex(0x0a0b0c).to_string(), "#0a0b0c");
    }

    #[test]
    fn theme_files_round_trip_and_name_their_mistakes() {
        let text = r##"{
            "name": "Harbor",
            "light": { "bg": "#f3f1ec", "accent": "#1f6f8b" },
            "dark": { "on_status": "#000" },
            "radius": { "md": 6, "xl": 0 },
            "font": { "mono": "monospace" }
        }"##;
        let file = ThemeFile::parse(text).unwrap();
        assert_eq!(file.light[&Token::Accent], Hex(0x1f6f8b));
        assert_eq!(file.dark[&Token::OnStatus], Hex(0));
        assert_eq!(file.radius[&Radius::Md], 6.);
        assert_eq!(ThemeFile::parse(&file.to_json()).unwrap(), file);
        // An empty theme is a theme: everything stays Picacho's.
        assert_eq!(ThemeFile::parse("{}").unwrap(), ThemeFile::default());

        let unknown_token = ThemeFile::parse(r##"{ "light": { "backgrnd": "#fff" } }"##);
        let unknown_token = unknown_token.unwrap_err();
        assert!(unknown_token.contains("backgrnd"), "{unknown_token}");
        assert!(
            !unknown_token.contains("expected one of"),
            "{unknown_token}"
        );
        let unknown_size = ThemeFile::parse(r##"{ "radius": { "xxl": 4 } }"##).unwrap_err();
        assert!(unknown_size.contains("xxl") && !unknown_size.contains("color"));
        assert!(
            ThemeFile::parse("{ \"name\": ")
                .unwrap_err()
                .contains("line 1")
        );
        let unknown_field = ThemeFile::parse(r##"{ "colours": {} }"##);
        assert!(unknown_field.unwrap_err().contains("colours"));
        let bad_color = ThemeFile::parse(r##"{ "dark": { "bg": "navy" } }"##);
        assert!(bad_color.unwrap_err().contains("navy"));
        assert!(ThemeFile::parse(r##"{ "radius": { "lg": 99 } }"##).is_err());
        assert!(ThemeFile::parse(r##"{ "radius": { "lg": -1 } }"##).is_err());
        assert!(ThemeFile::parse(r##"{ "font": { "family": "  " } }"##).is_err());
    }

    #[test]
    fn picachos_own_palettes_read_well_with_every_accent() {
        for accent in Accent::ALL {
            for dark in [false, true] {
                let c = Colors::builtin(dark, accent);
                assert_eq!(contrast_issues(&c), vec![], "{accent:?}, dark: {dark}");
            }
        }
    }

    #[test]
    fn a_few_colors_make_a_whole_palette() {
        for dark in [false, true] {
            let mut given = BTreeMap::new();
            let (bg, text, accent) = if dark {
                (0x14191d, 0xe6edf2, 0x7cc4dc)
            } else {
                (0xf3f1ec, 0x1f2a33, 0x1f6f8b)
            };
            given.insert(Token::Bg, Hex(bg));
            given.insert(Token::Text, Hex(text));
            given.insert(Token::Accent, Hex(accent));
            let base = builtin(dark);
            let c = resolve(base, &given, dark);
            assert_eq!((c.bg, c.text, c.accent), (bg, text, accent));
            // Everything that goes with them followed.
            for token in [
                Token::Surface,
                Token::Raised,
                Token::Muted,
                Token::Border,
                Token::AccentHover,
                Token::Soft,
            ] {
                assert_ne!(token.get(&c), token.get(&base), "{token:?}, dark: {dark}");
            }
            // And still reads well.
            assert_eq!(contrast_issues(&c), vec![], "dark: {dark}");
            // Colors that don't go with them are left alone.
            assert_eq!(c.danger, base.danger);
            assert_eq!(c.on_status, base.on_status);
        }
    }

    #[test]
    fn colors_a_theme_gives_are_kept_as_given() {
        let mut given = BTreeMap::new();
        given.insert(Token::Accent, Hex(0x1f6f8b));
        given.insert(Token::Soft, Hex(0x123456));
        given.insert(Token::OnAccent, Hex(0xfefefe));
        let c = resolve(builtin(false), &given, false);
        assert_eq!((c.soft, c.on_accent), (0x123456, 0xfefefe));
        // A pale accent gets dark text on it.
        let mut pale = BTreeMap::new();
        pale.insert(Token::Accent, Hex(0xf0e68c));
        let c = resolve(builtin(false), &pale, false);
        assert!(contrast(c.on_accent, c.accent) >= 4.5);
        assert_ne!(c.on_accent, WHITE);
    }

    #[test]
    fn a_theme_gives_the_hues_things_are_told_apart_by() {
        let file = ThemeFile::parse(r##"{ "light": { "hue_promotions": "#fff" } }"##).unwrap_err();
        assert!(file.contains("hue_promotions"), "{file}");
        let file = ThemeFile::parse(r##"{ "dark": { "hue_pink": "#ff5fa2" } }"##).unwrap();
        let c = resolve(builtin(true), file.colors(true), true);
        assert_eq!(Hue::Pink.solid(c), 0xff5fa2);
        assert!(contrast(Hue::Pink.ink(c), c.surface) >= 4.5);
        assert_eq!(Hue::Blue.solid(c), Hue::Blue.solid(builtin(true)));
        // A hue that barely shows is pointed out.
        let mut faint = BTreeMap::new();
        faint.insert(Token::HueAmber, Hex(0xf0f0e8));
        let c = resolve(builtin(false), &faint, false);
        assert!(
            contrast_issues(&c)
                .iter()
                .any(|i| i.fore == Token::HueAmber)
        );
        // Text in it still reads.
        assert!(contrast(Hue::Amber.ink(c), c.surface) >= 4.5);
    }

    #[test]
    fn poor_contrast_is_found() {
        let mut c = builtin(false);
        c.text = 0xcccccc;
        let issues = contrast_issues(&c);
        assert!(
            issues
                .iter()
                .any(|i| i.fore == Token::Text && i.back == Token::Bg && i.ratio < 2.)
        );
        assert_eq!(contrast(BLACK, WHITE).round(), 21.);
    }

    #[test]
    fn the_active_theme_reaches_colors_radii_and_fonts() {
        set_active(None, Vec::new);
        assert_eq!(radius(Radius::Md), 10.);
        assert_eq!(ui_font(), SYSTEM_FONT);
        let base = builtin(true);
        assert_eq!(overlay(base, true).bg, base.bg);

        let mut theme = ThemeFile::default();
        theme.dark.insert(Token::Bg, Hex(0x000000));
        theme.radius.insert(Radius::Md, 3.);
        theme.font.family = Some("inter".into());
        theme.font.mono = Some("Not Installed Mono".into());
        set_active(Some(theme), || vec!["Inter".into(), "Fira Code".into()]);
        assert_eq!(overlay(base, true).bg, 0x000000);
        // Only the dark palette was given.
        assert_eq!(overlay(builtin(false), false), builtin(false));
        assert_eq!(radius(Radius::Md), 3.);
        assert_eq!(radius(Radius::Lg), 14.);
        // Found under its installed name; one that isn't installed is left out.
        assert_eq!(ui_font(), "Inter");
        assert_eq!(mono_font(), None);
        assert_eq!(missing_fonts(), vec!["Not Installed Mono".to_owned()]);

        set_active(None, Vec::new);
        assert_eq!(radius(Radius::Md), 10.);
        assert!(active().is_none());
        forget_installed_fonts();
    }

    #[test]
    fn the_library_reads_saves_and_names_files() {
        let dir = crate::sys::temp_dir().join(format!(
            "picacho-theme-library-{}-{:?}",
            std::process::id(),
            crate::sys::thread::current().id()
        ));
        let _ = crate::sys::fs::remove_dir_all(&dir);
        // No folder yet: no themes, and nothing to complain about.
        let library = Library::load(&dir);
        assert!(library.themes.is_empty() && library.errors.is_empty());
        assert_eq!(library.new_id("Harbor at Dusk!"), "harbor-at-dusk");
        assert_eq!(library.new_id("  "), "theme");

        let mut file = ThemeFile {
            name: "Zinc".into(),
            ..ThemeFile::default()
        };
        file.light.insert(Token::Accent, Hex(0x445566));
        save(&dir, "zinc", &file).unwrap();
        save(&dir, "aurora", &ThemeFile::default()).unwrap();
        crate::sys::fs::write(dir.join("broken.json"), "{ not json").unwrap();
        crate::sys::fs::write(dir.join("notes.txt"), "not a theme").unwrap();
        assert!(library.changed());

        let library = Library::load(&dir);
        let ids: Vec<_> = library.themes.iter().map(|t| t.id.as_str()).collect();
        // In name order; a theme without a name goes by its file's.
        assert_eq!(ids, ["aurora", "zinc"]);
        assert_eq!(library.get("aurora").unwrap().name(), "aurora");
        assert_eq!(library.get("zinc").unwrap().file, file);
        assert_eq!(library.errors.len(), 1);
        assert_eq!(library.errors[0].0, "broken.json");
        assert!(!library.changed());
        assert_eq!(library.new_id("Zinc"), "zinc-2");
        assert_eq!(library.new_id("broken"), "broken-2");

        delete(&dir, "zinc").unwrap();
        assert!(library.changed());
        assert!(Library::load(&dir).get("zinc").is_none());
        // Nothing outside the folder can be named.
        assert!(save(&dir, "../escape", &file).is_err());
        assert!(delete(&dir, "../aurora").is_err());
        let _ = crate::sys::fs::remove_dir_all(&dir);
    }

    #[test]
    fn picker_colors_become_tokens() {
        assert_eq!(from_hsla(rgb(0x1f6f8b).into()), 0x1f6f8b);
        assert_eq!(from_hsla(hsla(0., 0., 1., 0.5)), WHITE);
    }
}
