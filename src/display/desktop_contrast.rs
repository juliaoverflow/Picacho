//! Whether a Linux or BSD desktop asks for more contrast, for emails'
//! `prefers-contrast` (see `motion::system_prefers_contrast`):
//!
//! - the desktop portal's `org.freedesktop.appearance` `contrast` setting,
//!   which any desktop may offer (GNOME's high contrast does), also inside
//!   Flatpak;
//! - KDE Plasma's color scheme, read from `kdeglobals` without starting a
//!   process: Plasma has no high-contrast switch of its own, so a scheme
//!   named for high contrast, or one whose window and view text stand out
//!   from their backgrounds about as far as black on white does, counts.

// The checks are stubbed out under test (`motion::system_prefers_contrast`).
#![cfg_attr(test, allow(dead_code))]

use std::io::Read;
use std::path::{Path, PathBuf};

/// The most read of one `kdeglobals` or color-scheme file. Plasma's own are a
/// few kilobytes; anything past this isn't a configuration file to trust.
const MAX_CONFIG_BYTES: u64 = 512 * 1024;

/// The longest color-scheme name looked up as a file name.
const MAX_SCHEME_NAME: usize = 128;

/// The WCAG contrast ratio (out of 21) that window and view text must both
/// reach for an unnamed color scheme to count as high contrast. Plasma's
/// usual schemes stay below it (Breeze Light's window is 13.3:1, Breeze
/// Dark's view 17.7:1); black on white, or near enough, is above.
const HIGH_CONTRAST_RATIO: f32 = 18.;

/// Whether this is a KDE Plasma session.
pub fn kde_session() -> bool {
    is_kde(
        std::env::var("XDG_CURRENT_DESKTOP").ok().as_deref(),
        std::env::var("KDE_FULL_SESSION").ok().as_deref(),
    )
}

fn is_kde(current_desktop: Option<&str>, full_session: Option<&str>) -> bool {
    current_desktop.is_some_and(|d| d.split(':').any(|d| d.eq_ignore_ascii_case("KDE")))
        || full_session.is_some_and(|v| v.eq_ignore_ascii_case("true"))
}

/// The groups of a KConfig file Picacho reads, each with its keys.
#[derive(Debug, Default)]
struct KdeColors {
    scheme: Option<String>,
    /// `[Colors:Window]` and `[Colors:View]`: background, then text.
    window: (Option<Rgb>, Option<Rgb>),
    view: (Option<Rgb>, Option<Rgb>),
}

impl KdeColors {
    /// Fills in what `self` lacks from `lower` (a file of lower precedence),
    /// taking no colors that belong to another scheme than `self`'s.
    fn or(mut self, lower: KdeColors) -> Self {
        let other_scheme = matches!((&self.scheme, &lower.scheme), (Some(a), Some(b)) if a != b);
        self.scheme = self.scheme.or(lower.scheme);
        if other_scheme {
            return self;
        }
        self.window.0 = self.window.0.or(lower.window.0);
        self.window.1 = self.window.1.or(lower.window.1);
        self.view.0 = self.view.0.or(lower.view.0);
        self.view.1 = self.view.1.or(lower.view.1);
        self
    }
    fn has_colors(&self) -> bool {
        self.window.0.is_some()
            && self.window.1.is_some()
            && self.view.0.is_some()
            && self.view.1.is_some()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Rgb(u8, u8, u8);

impl Rgb {
    /// KConfig's colors: `r,g,b` or `r,g,b,a` (0–255 each), or `#rrggbb`.
    fn parse(value: &str) -> Option<Self> {
        let value = value.trim();
        if let Some(hex) = value.strip_prefix('#') {
            if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
                return None;
            }
            let channel = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).ok();
            return Some(Self(channel(0)?, channel(2)?, channel(4)?));
        }
        let mut parts = value.split(',').map(|p| p.trim().parse::<u8>());
        let (r, g, b) = (
            parts.next()?.ok()?,
            parts.next()?.ok()?,
            parts.next()?.ok()?,
        );
        match parts.next() {
            None | Some(Ok(_)) if parts.next().is_none() => Some(Self(r, g, b)),
            _ => None,
        }
    }
    /// WCAG 2's relative luminance.
    fn luminance(self) -> f32 {
        let channel = |c: u8| {
            let c = f32::from(c) / 255.;
            if c <= 0.039_28 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(self.0) + 0.7152 * channel(self.1) + 0.0722 * channel(self.2)
    }
    /// WCAG 2's contrast ratio between two colors, 1 to 21.
    fn contrast(self, other: Self) -> f32 {
        let (a, b) = (self.luminance(), other.luminance());
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }
}

/// Reads a KConfig file's color-scheme name and window and view colors.
/// Localized keys (`Name[de]`) are skipped; KConfig's flags (`[$e]`, `[$i]`)
/// are dropped from keys and group headers.
fn parse_kconfig(text: &str) -> KdeColors {
    #[derive(Clone, Copy, PartialEq)]
    enum Group {
        General,
        Window,
        View,
        Other,
    }
    let mut colors = KdeColors::default();
    let mut group = Group::Other;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') {
            group = match group_name(line) {
                Some("General") => Group::General,
                Some("Colors:Window") => Group::Window,
                Some("Colors:View") => Group::View,
                _ => Group::Other,
            };
            continue;
        }
        if group == Group::Other {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let Some(key) = entry_key(key.trim()) else {
            continue;
        };
        let value = value.trim();
        match (group, key) {
            (Group::General, "ColorScheme") if !value.is_empty() => {
                colors.scheme = Some(value.to_owned());
            }
            (Group::Window, "BackgroundNormal") => colors.window.0 = Rgb::parse(value),
            (Group::Window, "ForegroundNormal") => colors.window.1 = Rgb::parse(value),
            (Group::View, "BackgroundNormal") => colors.view.0 = Rgb::parse(value),
            (Group::View, "ForegroundNormal") => colors.view.1 = Rgb::parse(value),
            _ => {}
        }
    }
    colors
}

/// A group header's name, `General` for `[General]` and `[General][$i]`;
/// nested groups (`[A][B]`) aren't any Picacho reads.
fn group_name(line: &str) -> Option<&str> {
    let mut rest = line;
    let mut name = None;
    while let Some(inner) = rest.strip_prefix('[') {
        let end = inner.find(']')?;
        let part = &inner[..end];
        rest = &inner[end + 1..];
        if part.starts_with('$') {
            continue;
        }
        if name.is_some() {
            return None;
        }
        name = Some(part);
    }
    rest.trim().is_empty().then_some(name).flatten()
}

/// A key without KConfig's flags (`Key[$e]`), or `None` for a localized one.
fn entry_key(key: &str) -> Option<&str> {
    let Some(start) = key.find('[') else {
        return Some(key);
    };
    let (name, mut flags) = key.split_at(start);
    while let Some(inner) = flags.strip_prefix('[') {
        let end = inner.find(']')?;
        if !inner.starts_with('$') {
            return None;
        }
        flags = &inner[end + 1..];
    }
    flags.is_empty().then_some(name.trim_end())
}

/// Whether a color scheme's name says it is a high-contrast one ("Breeze
/// High Contrast", "HighContrastDark"…).
fn named_high_contrast(name: &str) -> bool {
    let name: String = name
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_lowercase())
        .collect();
    [
        "highcontrast",
        "hicontrast",
        "increasedcontrast",
        "morecontrast",
    ]
    .iter()
    .any(|n| name.contains(n))
}

/// Whether these colors are a high-contrast scheme.
fn high_contrast(colors: &KdeColors) -> bool {
    if colors.scheme.as_deref().is_some_and(named_high_contrast) {
        return true;
    }
    let ratio = |(bg, fg): (Option<Rgb>, Option<Rgb>)| match (bg, fg) {
        (Some(bg), Some(fg)) => bg.contrast(fg),
        _ => 0.,
    };
    ratio(colors.window) >= HIGH_CONTRAST_RATIO && ratio(colors.view) >= HIGH_CONTRAST_RATIO
}

/// A file's text, if it is a regular file no larger than `MAX_CONFIG_BYTES`.
fn read_bounded(path: &Path) -> Option<String> {
    // Checked before opening too: opening a FIFO would wait for a writer.
    if !crate::sys::fs::metadata(path).ok()?.is_file() {
        return None;
    }
    let file = crate::sys::fs::File::open(path).ok()?;
    let meta = file.metadata().ok()?;
    if !meta.is_file() || meta.len() > MAX_CONFIG_BYTES {
        return None;
    }
    let mut bytes = Vec::with_capacity(usize::try_from(meta.len()).ok()?);
    // Bounded again: the file may grow while it is read.
    file.take(MAX_CONFIG_BYTES + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    if bytes.len() as u64 > MAX_CONFIG_BYTES {
        return None;
    }
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

/// A color scheme's file name, if `name` is safe to use as one: no folders,
/// nothing hidden, no control characters.
fn scheme_file_name(name: &str) -> Option<String> {
    let safe = !name.is_empty()
        && name.len() <= MAX_SCHEME_NAME
        && !name.starts_with('.')
        && !name.contains(['/', '\\'])
        && !name.chars().any(char::is_control);
    safe.then(|| format!("{name}.colors"))
}

/// The XDG folders: `home` (from `$home_var`, else `~/fallback`), then the
/// absolute entries of `$dirs_var` (else `default_dirs`).
fn xdg_dirs(home_var: &str, fallback: &str, dirs_var: &str, default_dirs: &str) -> Vec<PathBuf> {
    let home = std::env::var_os(home_var)
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(fallback)));
    let dirs = std::env::var(dirs_var)
        .ok()
        .filter(|d| !d.is_empty())
        .unwrap_or_else(|| default_dirs.to_owned());
    home.into_iter()
        .chain(
            dirs.split(':')
                .map(PathBuf::from)
                // Relative entries are to be ignored (XDG Base Directory spec).
                .filter(|p| p.is_absolute()),
        )
        .collect()
}

/// Whether KDE Plasma's color scheme is a high-contrast one: the user's
/// `kdeglobals`, then the system's, and where they don't hold the colors,
/// the scheme's own file.
pub fn kde_prefers_contrast() -> bool {
    let mut config = xdg_dirs("XDG_CONFIG_HOME", ".config", "XDG_CONFIG_DIRS", "/etc/xdg");
    // Inside Flatpak, `$XDG_CONFIG_HOME` is the sandbox's own; the host's
    // `kdeglobals` is shared read-only where it always is (the manifest's
    // `xdg-config/kdeglobals:ro`), after it in precedence.
    if std::env::var_os("FLATPAK_ID").is_some()
        && let Some(home) = std::env::var_os("HOME")
    {
        config.insert(config.len().min(1), PathBuf::from(home).join(".config"));
    }
    let colors = config
        .into_iter()
        .filter_map(|dir| read_bounded(&dir.join("kdeglobals")))
        .map(|text| parse_kconfig(&text))
        .fold(KdeColors::default(), KdeColors::or);
    if colors.has_colors() || colors.scheme.as_deref().is_some_and(named_high_contrast) {
        return high_contrast(&colors);
    }
    // No colors written (a fresh account, or set by a theme package): the
    // scheme's file has them. Without a scheme, Plasma's default is Breeze.
    let Some(file) = colors.scheme.as_deref().and_then(scheme_file_name) else {
        return false;
    };
    let scheme = xdg_dirs(
        "XDG_DATA_HOME",
        ".local/share",
        "XDG_DATA_DIRS",
        "/usr/local/share:/usr/share",
    )
    .into_iter()
    .find_map(|dir| read_bounded(&dir.join("color-schemes").join(&file)));
    scheme.is_some_and(|text| {
        // The file is the scheme `colors` names, whatever it calls itself.
        let scheme = KdeColors {
            scheme: None,
            ..parse_kconfig(&text)
        };
        high_contrast(&colors.or(scheme))
    })
}

/// The desktop portal's `org.freedesktop.appearance` `contrast`: `Some(true)`
/// for higher contrast, `Some(false)` for no preference, `None` where no
/// portal (or no portal offering it) answers.
#[cfg(all(any(target_os = "linux", target_os = "freebsd"), not(test)))]
pub fn portal_prefers_contrast() -> Option<bool> {
    use std::sync::Mutex;
    use std::time::Duration;
    use zbus::zvariant::{OwnedValue, Value};

    const DESTINATION: &str = "org.freedesktop.portal.Desktop";
    const PATH: &str = "/org/freedesktop/portal/desktop";
    const INTERFACE: &str = "org.freedesktop.portal.Settings";
    const KEY: (&str, &str) = ("org.freedesktop.appearance", "contrast");
    /// A portal being started by the bus answers within this, or not at all
    /// as far as this check is concerned.
    const TIMEOUT: Duration = Duration::from_secs(2);

    // One connection for the process, opened on first use and again after
    // it fails: the check runs each time the window comes to the front.
    static BUS: Mutex<Option<zbus::blocking::Connection>> = Mutex::new(None);

    let mut bus = BUS.lock().unwrap_or_else(|e| e.into_inner());
    if bus.is_none() {
        *bus = zbus::blocking::connection::Builder::session()
            .ok()?
            .method_timeout(TIMEOUT)
            .build()
            .ok();
    }
    let connection = bus.as_ref()?;
    let read = |method: &str| -> zbus::Result<OwnedValue> {
        connection
            .call_method(Some(DESTINATION), PATH, Some(INTERFACE), method, &KEY)?
            .body()
            .deserialize::<OwnedValue>()
    };
    // `ReadOne` is version 2's; earlier portals have only `Read`, whose
    // value comes wrapped in another variant.
    let value = match read("ReadOne") {
        Err(zbus::Error::MethodError(name, ..))
            if name.as_str() == "org.freedesktop.DBus.Error.UnknownMethod" =>
        {
            read("Read")
        }
        other => other,
    };
    let value = match value {
        Ok(value) => value,
        // The portal answered, without this setting (or there's no portal).
        Err(zbus::Error::MethodError(..)) => return None,
        Err(_) => {
            // The connection itself failed: open another next time.
            *bus = None;
            return None;
        }
    };
    let mut value: &Value = &value;
    // Unwrapped at most twice: `Read`'s variant in a variant.
    for _ in 0..2 {
        if let Value::Value(inner) = value {
            value = inner;
        }
    }
    // XDG Desktop Portal: 1 is higher contrast; any other value is to be
    // taken as no preference.
    match value {
        Value::U32(v) => Some(*v == 1),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kde_sessions() {
        assert!(is_kde(Some("KDE"), None));
        assert!(is_kde(Some("ubuntu:kde"), None));
        assert!(is_kde(None, Some("true")));
        assert!(!is_kde(Some("GNOME"), None));
        assert!(!is_kde(Some("XKDE"), Some("false")));
        assert!(!is_kde(None, None));
    }

    #[test]
    fn colors_parse() {
        assert_eq!(Rgb::parse("239,240,241"), Some(Rgb(239, 240, 241)));
        assert_eq!(Rgb::parse(" 1, 2 ,3,255 "), Some(Rgb(1, 2, 3)));
        assert_eq!(Rgb::parse("#0a0B0c"), Some(Rgb(10, 11, 12)));
        for bad in [
            "",
            "1,2",
            "1,2,256",
            "1,2,3,4,5",
            "#12345",
            "#gg0000",
            "#ffé00",
        ] {
            assert_eq!(Rgb::parse(bad), None, "{bad}");
        }
        let black_white = Rgb(0, 0, 0).contrast(Rgb(255, 255, 255));
        assert!((black_white - 21.).abs() < 0.01);
        assert!((Rgb(9, 9, 9).contrast(Rgb(9, 9, 9)) - 1.).abs() < 0.001);
    }

    #[test]
    fn headers_and_keys() {
        assert_eq!(group_name("[General]"), Some("General"));
        assert_eq!(group_name("[General][$i]"), Some("General"));
        assert_eq!(group_name("[Colors:View]"), Some("Colors:View"));
        assert_eq!(group_name("[A][B]"), None);
        assert_eq!(group_name("[General"), None);
        assert_eq!(group_name("[General] junk"), None);
        assert_eq!(entry_key("ColorScheme"), Some("ColorScheme"));
        assert_eq!(entry_key("ColorScheme[$e]"), Some("ColorScheme"));
        assert_eq!(entry_key("ColorScheme[$i][$e]"), Some("ColorScheme"));
        assert_eq!(entry_key("Name[de]"), None);
        assert_eq!(entry_key("Name[$e"), None);
    }

    const BREEZE_DARK: &str = "\
[Colors:View]
BackgroundNormal=20,22,24
ForegroundNormal=252,252,252

[Colors:Window]
BackgroundNormal=32,35,38
ForegroundNormal=252,252,252

[General]
ColorScheme=BreezeDark
";

    #[test]
    fn usual_schemes_are_not_high_contrast() {
        let colors = parse_kconfig(BREEZE_DARK);
        assert_eq!(colors.scheme.as_deref(), Some("BreezeDark"));
        assert_eq!(
            colors.window,
            (Some(Rgb(32, 35, 38)), Some(Rgb(252, 252, 252)))
        );
        assert!(colors.has_colors());
        assert!(!high_contrast(&colors));
        assert!(!high_contrast(&KdeColors::default()));
    }

    #[test]
    fn high_contrast_schemes() {
        let black_on_white = "\
[General]
ColorScheme=Mine
[Colors:Window]
BackgroundNormal=255,255,255
ForegroundNormal=0,0,0
[Colors:View]
BackgroundNormal=#ffffff
ForegroundNormal=#000000
";
        assert!(high_contrast(&parse_kconfig(black_on_white)));
        // Named so, whatever its colors.
        let named = BREEZE_DARK.replace(
            "ColorScheme=BreezeDark",
            "ColorScheme[$e]=Breeze High Contrast",
        );
        assert!(high_contrast(&parse_kconfig(&named)));
        assert!(named_high_contrast("HighContrastDark"));
        assert!(!named_high_contrast("Contrast Lover"));
        // Only window text that stands out isn't enough: the view's must too.
        let half = "\
[Colors:Window]
BackgroundNormal=0,0,0
ForegroundNormal=255,255,255
[Colors:View]
BackgroundNormal=20,22,24
ForegroundNormal=200,200,200
";
        assert!(!high_contrast(&parse_kconfig(half)));
    }

    #[test]
    fn other_groups_and_localized_keys_are_ignored() {
        let text = "\
[Colors:Button]
BackgroundNormal=0,0,0
[General]
ColorScheme[de]=HighContrast
# ColorScheme=HighContrast
[General][Sub]
ColorScheme=HighContrast
";
        let colors = parse_kconfig(text);
        assert_eq!(colors.scheme, None);
        assert_eq!(colors.window, (None, None));
    }

    #[test]
    fn precedence_fills_gaps() {
        let user = || parse_kconfig("[General]\nColorScheme=Mine\n");
        let system = BREEZE_DARK.replace("ColorScheme=BreezeDark", "");
        let merged = user().or(parse_kconfig(&system));
        assert_eq!(merged.scheme.as_deref(), Some("Mine"));
        assert!(merged.has_colors());
        // Another scheme's colors aren't this one's.
        let merged = user().or(parse_kconfig(BREEZE_DARK));
        assert_eq!(merged.scheme.as_deref(), Some("Mine"));
        assert!(!merged.has_colors());
        let merged = parse_kconfig(BREEZE_DARK).or(user());
        assert_eq!(merged.scheme.as_deref(), Some("BreezeDark"));
        assert!(merged.has_colors());
    }

    #[test]
    fn scheme_names_are_file_names() {
        assert_eq!(
            scheme_file_name("BreezeDark").as_deref(),
            Some("BreezeDark.colors")
        );
        assert_eq!(
            scheme_file_name("Breeze High Contrast").as_deref(),
            Some("Breeze High Contrast.colors")
        );
        for bad in ["", "../x", "a/b", ".hidden", "a\\b", "a\nb"] {
            assert_eq!(scheme_file_name(bad), None, "{bad:?}");
        }
        assert_eq!(scheme_file_name(&"x".repeat(MAX_SCHEME_NAME + 1)), None);
    }

    #[test]
    fn bounded_reads() {
        let dir = crate::sys::temp_dir().join(format!("picacho-contrast-{}", std::process::id()));
        crate::sys::fs::create_dir_all(&dir).unwrap();
        let small = dir.join("kdeglobals");
        crate::sys::fs::write(&small, BREEZE_DARK).unwrap();
        assert_eq!(read_bounded(&small).as_deref(), Some(BREEZE_DARK));
        let large = dir.join("large");
        crate::sys::fs::write(&large, vec![b'#'; MAX_CONFIG_BYTES as usize + 1]).unwrap();
        assert_eq!(read_bounded(&large), None);
        assert_eq!(read_bounded(&dir), None);
        assert_eq!(read_bounded(&dir.join("missing")), None);
        crate::sys::fs::remove_dir_all(&dir).unwrap();
    }
}
