//! Colors for labels: IMAP keywords, Gmail's labels, Outlook's categories
//! and JMAP keywords, whatever the account calls them.
//!
//! A label is colored by its name, the same in every account (as
//! Thunderbird's tags are), compared without regard to case: IMAP keywords
//! are case-insensitive (RFC 3501 §2.3.2), and "Work" in one account is
//! "work" in another. Gmail's names are compared as shown, decoded from
//! modified UTF-7, which the window does before asking (`color_of`).
//!
//! The colored labels are kept in order: a message with several takes the
//! color of the first (`first_color`), in the list's row tint and stripe.
//! Thunderbird's five tags (keywords `$label1` … `$label5`) come colored
//! as Thunderbird colors them, so mail tagged there looks the same here.
//!
//! Saved as one Store preference, shared by Settings Sync with the
//! Organizing group. It is read leniently and within bounds (`MAX_SAVED`,
//! `MAX_LABELS`, `MAX_NAME`): a synced copy from another computer, or a
//! later version's, never fails to load or grows without limit.
use super::store::Store;
use serde::Serialize;
use serde_json::Value;
use std::borrow::Cow;
use std::collections::HashMap;

pub const PREFERENCE: &str = "label-colors";
/// The most labels given colors.
pub const MAX_LABELS: usize = 200;
/// The longest label name kept, in bytes (longer names are no one's labels).
pub const MAX_NAME: usize = 200;
/// The largest saved setting read, in bytes; anything larger is not ours,
/// and is set aside for the defaults rather than parsed.
const MAX_SAVED: usize = 64 * 1024;

/// A color offered for labels: its name's key (`label-colors-color-…` in
/// the interface) and its RGB.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Swatch {
    pub key: &'static str,
    pub color: u32,
}

/// The colors offered, in the order shown: each distinct from the others,
/// and readable both as a tint on light and dark rows and as a dot.
pub const PALETTE: [Swatch; 12] = [
    Swatch {
        key: "red",
        color: 0xe5484d,
    },
    Swatch {
        key: "orange",
        color: 0xf76b15,
    },
    Swatch {
        key: "amber",
        color: 0xe2a336,
    },
    Swatch {
        key: "lime",
        color: 0x8db600,
    },
    Swatch {
        key: "green",
        color: 0x30a46c,
    },
    Swatch {
        key: "teal",
        color: 0x12a594,
    },
    Swatch {
        key: "cyan",
        color: 0x00a2c7,
    },
    Swatch {
        key: "blue",
        color: 0x3e63dd,
    },
    Swatch {
        key: "purple",
        color: 0x8e4ec6,
    },
    Swatch {
        key: "pink",
        color: 0xd6409f,
    },
    Swatch {
        key: "brown",
        color: 0xa07553,
    },
    Swatch {
        key: "gray",
        color: 0x8b8d98,
    },
];

/// Thunderbird's tags: their keywords and the colors Thunderbird gives
/// them (Important, Work, Personal, To Do, Later).
pub const THUNDERBIRD_TAGS: [(&str, u32); 5] = [
    ("$label1", 0xff0000),
    ("$label2", 0xff9900),
    ("$label3", 0x009900),
    ("$label4", 0x3333ff),
    ("$label5", 0x993399),
];

/// Which of Thunderbird's tags `label` is (0 for Important … 4 for Later),
/// so the window can show its name rather than its keyword.
pub fn thunderbird_tag(label: &str) -> Option<usize> {
    THUNDERBIRD_TAGS
        .iter()
        .position(|(k, _)| k.eq_ignore_ascii_case(label))
}

/// One colored label.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LabelColor {
    /// As first given its color (Gmail's decoded).
    pub label: String,
    /// RGB.
    pub color: u32,
}

/// Why a label can't be given a color.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// No name.
    Empty,
    /// Longer than `MAX_NAME`.
    TooLong,
    /// Holds control characters (line breaks, tabs…), which no label has.
    Control,
    /// `MAX_LABELS` already have colors.
    Full,
}

/// The labels given colors, in order, and how the message list shows them.
#[derive(Clone, Debug)]
pub struct LabelColors {
    entries: Vec<LabelColor>,
    /// Rows of messages with a colored label are tinted with its color,
    /// and striped with it down their left edge.
    pub tint_rows: bool,
    /// Rows show their messages' labels as chips after the subject (the
    /// table, in its Labels column).
    pub show_in_list: bool,
    /// Each entry's place by its `key`, for the rows' lookups.
    index: HashMap<String, usize>,
}

impl PartialEq for LabelColors {
    fn eq(&self, other: &Self) -> bool {
        self.entries == other.entries
            && self.tint_rows == other.tint_rows
            && self.show_in_list == other.show_in_list
    }
}
impl Eq for LabelColors {}

impl Default for LabelColors {
    fn default() -> Self {
        Self::new(
            THUNDERBIRD_TAGS
                .iter()
                .map(|&(label, color)| LabelColor {
                    label: label.to_owned(),
                    color,
                })
                .collect(),
            true,
            true,
        )
    }
}

/// How a label is compared: case folded. Borrowed where it already is
/// (most labels are lowercase ASCII keywords), so the rows' lookups don't
/// allocate.
fn key(label: &str) -> Cow<'_, str> {
    if label
        .bytes()
        .any(|b| b.is_ascii_uppercase() || !b.is_ascii())
    {
        Cow::Owned(label.to_lowercase())
    } else {
        Cow::Borrowed(label)
    }
}

/// `label` as kept: trimmed, and checked.
fn checked(label: &str) -> Result<&str, Refused> {
    let label = label.trim();
    if label.is_empty() {
        Err(Refused::Empty)
    } else if label.len() > MAX_NAME {
        Err(Refused::TooLong)
    } else if label.chars().any(char::is_control) {
        Err(Refused::Control)
    } else {
        Ok(label)
    }
}

/// `#RGB` or `#RRGGBB` (the `#` optional, either case) as a color.
pub fn parse_hex(text: &str) -> Option<u32> {
    let text = text.trim();
    let hex = text.strip_prefix('#').unwrap_or(text);
    if !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    match hex.len() {
        6 => u32::from_str_radix(hex, 16).ok(),
        3 => {
            let short = u32::from_str_radix(hex, 16).ok()?;
            // Each digit doubled: #f80 is #ff8800.
            let (r, g, b) = ((short >> 8) & 0xf, (short >> 4) & 0xf, short & 0xf);
            Some(((r * 0x11) << 16) | ((g * 0x11) << 8) | (b * 0x11))
        }
        _ => None,
    }
}

/// A color as `#rrggbb`.
pub fn hex(color: u32) -> String {
    format!("#{:06x}", color & 0xff_ffff)
}

/// The saved form.
#[derive(Serialize)]
struct Saved<'a> {
    labels: Vec<SavedLabel<'a>>,
    tint_rows: bool,
    show_in_list: bool,
}
#[derive(Serialize)]
struct SavedLabel<'a> {
    label: &'a str,
    color: String,
}

impl LabelColors {
    fn new(entries: Vec<LabelColor>, tint_rows: bool, show_in_list: bool) -> Self {
        let mut colors = Self {
            entries,
            tint_rows,
            show_in_list,
            index: HashMap::new(),
        };
        colors.reindex();
        colors
    }

    fn reindex(&mut self) {
        self.index.clear();
        for (i, e) in self.entries.iter().enumerate() {
            self.index.insert(key(&e.label).into_owned(), i);
        }
    }

    pub fn load(store: &Store) -> Self {
        store
            .preference(PREFERENCE)
            .map(|json| Self::read(&json))
            .unwrap_or_default()
    }

    pub fn save(&self, store: &Store) {
        store.set_preference_soon(PREFERENCE, &self.to_json());
    }

    /// The setting as saved.
    pub fn to_json(&self) -> String {
        let saved = Saved {
            labels: self
                .entries
                .iter()
                .map(|e| SavedLabel {
                    label: &e.label,
                    color: hex(e.color),
                })
                .collect(),
            tint_rows: self.tint_rows,
            show_in_list: self.show_in_list,
        };
        // Strings and booleans only: this can't fail.
        serde_json::to_string(&saved).unwrap_or_default()
    }

    /// Reads a saved setting leniently: what isn't understood is left out
    /// (an entry without a name or color, a duplicate, a name `set` would
    /// refuse), switches that aren't booleans keep their defaults, and only
    /// the first `MAX_LABELS` entries are kept. Anything but an object, or
    /// larger than `MAX_SAVED`, is the defaults.
    pub fn read(json: &str) -> Self {
        let defaults = Self::default();
        if json.len() > MAX_SAVED {
            return defaults;
        }
        let Ok(Value::Object(saved)) = serde_json::from_str::<Value>(json) else {
            return defaults;
        };
        let flag =
            |name: &str, default: bool| saved.get(name).and_then(Value::as_bool).unwrap_or(default);
        let tint_rows = flag("tint_rows", defaults.tint_rows);
        let show_in_list = flag("show_in_list", defaults.show_in_list);
        let entries = match saved.get("labels") {
            Some(Value::Array(list)) => {
                let mut entries: Vec<LabelColor> = Vec::new();
                let mut seen = std::collections::HashSet::new();
                for item in list {
                    if entries.len() >= MAX_LABELS {
                        break;
                    }
                    let Some(label) = item.get("label").and_then(Value::as_str) else {
                        continue;
                    };
                    let Some(color) = item
                        .get("color")
                        .and_then(Value::as_str)
                        .and_then(parse_hex)
                    else {
                        continue;
                    };
                    let Ok(label) = checked(label) else {
                        continue;
                    };
                    if seen.insert(key(label).into_owned()) {
                        entries.push(LabelColor {
                            label: label.to_owned(),
                            color,
                        });
                    }
                }
                entries
            }
            // Saved without its list (a switch flipped, nothing colored
            // yet): Thunderbird's tags, as before.
            None => defaults.entries.clone(),
            Some(_) => Vec::new(),
        };
        Self::new(entries, tint_rows, show_in_list)
    }

    /// The colored labels, first to last.
    pub fn entries(&self) -> &[LabelColor] {
        &self.entries
    }

    /// The place among the colored labels of `label` (as shown), if colored.
    pub fn rank(&self, label: &str) -> Option<usize> {
        if self.entries.is_empty() {
            return None;
        }
        self.index.get(key(label).as_ref()).copied()
    }

    /// `label`'s color (as shown), if it has one.
    pub fn color_of(&self, label: &str) -> Option<u32> {
        self.rank(label).map(|i| self.entries[i].color)
    }

    /// The color of the first of `labels` (as shown) in the list's order:
    /// the color a message with them takes.
    pub fn first_color<S: AsRef<str>>(&self, labels: impl IntoIterator<Item = S>) -> Option<u32> {
        if self.entries.is_empty() {
            return None;
        }
        labels
            .into_iter()
            .filter_map(|l| self.rank(l.as_ref()))
            .min()
            .map(|i| self.entries[i].color)
    }

    /// Gives `label` (as shown) `color`: a label already colored keeps its
    /// place, a new one goes last. Whether anything changed.
    pub fn set(&mut self, label: &str, color: u32) -> Result<bool, Refused> {
        let label = checked(label)?;
        let color = color & 0xff_ffff;
        if let Some(i) = self.rank(label) {
            let changed = self.entries[i].color != color;
            self.entries[i].color = color;
            return Ok(changed);
        }
        if self.entries.len() >= MAX_LABELS {
            return Err(Refused::Full);
        }
        self.index
            .insert(key(label).into_owned(), self.entries.len());
        self.entries.push(LabelColor {
            label: label.to_owned(),
            color,
        });
        Ok(true)
    }

    /// Takes `label`'s color away. Whether it had one.
    pub fn remove(&mut self, label: &str) -> bool {
        let Some(i) = self.rank(label.trim()) else {
            return false;
        };
        self.entries.remove(i);
        self.reindex();
        true
    }

    /// Moves `label` one place earlier (`by` < 0) or later (`by` > 0)
    /// among the colored labels. Whether it moved.
    pub fn shift(&mut self, label: &str, by: isize) -> bool {
        let Some(i) = self.rank(label) else {
            return false;
        };
        let Some(j) = i.checked_add_signed(by.signum()) else {
            return false;
        };
        if j >= self.entries.len() {
            return false;
        }
        self.entries.swap(i, j);
        self.index
            .insert(key(&self.entries[i].label).into_owned(), i);
        self.index
            .insert(key(&self.entries[j].label).into_owned(), j);
        true
    }

    /// The color a newly colored label gets: the first of the palette's
    /// not in use, else the palette's in turn.
    pub fn next_color(&self) -> u32 {
        PALETTE
            .iter()
            .map(|s| s.color)
            .find(|c| !self.entries.iter().any(|e| e.color == *c))
            .unwrap_or(PALETTE[self.entries.len() % PALETTE.len()].color)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thunderbirds_tags_come_colored() {
        let colors = LabelColors::default();
        assert_eq!(colors.color_of("$label1"), Some(0xff0000));
        // Keywords are case-insensitive.
        assert_eq!(colors.color_of("$Label4"), Some(0x3333ff));
        assert_eq!(thunderbird_tag("$LABEL5"), Some(4));
        assert_eq!(thunderbird_tag("Work"), None);
        assert!(colors.tint_rows && colors.show_in_list);
    }

    #[test]
    fn labels_are_colored_by_name_whatever_the_case() {
        let mut colors = LabelColors::new(vec![], true, true);
        assert_eq!(colors.set("  Work ", 0x123456), Ok(true));
        assert_eq!(colors.color_of("work"), Some(0x123456));
        assert_eq!(colors.color_of("WORK"), Some(0x123456));
        // Unicode folds too.
        assert_eq!(colors.set("Été", 0xabcdef), Ok(true));
        assert_eq!(colors.color_of("ÉTÉ"), Some(0xabcdef));
        // Setting again recolors in place rather than adding.
        assert_eq!(colors.set("WORK", 0x654321), Ok(true));
        assert_eq!(colors.set("work", 0x654321), Ok(false));
        assert_eq!(colors.entries().len(), 2);
        assert_eq!(colors.entries()[0].label, "Work");
        assert_eq!(colors.color_of("Home"), None);
    }

    #[test]
    fn the_first_colored_label_in_order_wins() {
        let mut colors = LabelColors::new(vec![], true, true);
        colors.set("A", 1).unwrap();
        colors.set("B", 2).unwrap();
        colors.set("C", 3).unwrap();
        assert_eq!(colors.first_color(["c", "b", "x"]), Some(2));
        assert_eq!(colors.first_color(["x", "y"]), None);
        assert!(colors.shift("C", -1));
        assert_eq!(colors.first_color(["c", "b"]), Some(3));
        assert!(colors.shift("c", -5), "moves one place at a time");
        assert_eq!(
            colors
                .entries()
                .iter()
                .map(|e| e.label.as_str())
                .collect::<Vec<_>>(),
            ["C", "A", "B"]
        );
        assert!(!colors.shift("C", -1), "already first");
        assert!(!colors.shift("B", 1), "already last");
        assert!(!colors.shift("Z", 1));
        assert!(colors.remove("a"));
        assert!(!colors.remove("a"));
        assert_eq!(colors.rank("B"), Some(1));
        assert_eq!(colors.color_of("b"), Some(2));
    }

    #[test]
    fn names_no_label_has_are_refused() {
        let mut colors = LabelColors::new(vec![], true, true);
        assert_eq!(colors.set("   ", 1), Err(Refused::Empty));
        assert_eq!(colors.set("a\nb", 1), Err(Refused::Control));
        assert_eq!(
            colors.set(&"x".repeat(MAX_NAME + 1), 1),
            Err(Refused::TooLong)
        );
        for i in 0..MAX_LABELS {
            colors.set(&format!("l{i}"), 1).unwrap();
        }
        assert_eq!(colors.set("one more", 1), Err(Refused::Full));
        // An existing one can still be recolored.
        assert_eq!(colors.set("l0", 2), Ok(true));
        // Colors keep to 24 bits.
        colors.set("l1", 0xff12_3456).unwrap();
        assert_eq!(colors.color_of("l1"), Some(0x12_3456));
    }

    #[test]
    fn hex_colors_are_read_short_and_long() {
        assert_eq!(parse_hex("#ff8800"), Some(0xff8800));
        assert_eq!(parse_hex(" FF8800 "), Some(0xff8800));
        assert_eq!(parse_hex("#f80"), Some(0xff8800));
        assert_eq!(parse_hex("#ff880"), None);
        assert_eq!(parse_hex("#gg8800"), None);
        assert_eq!(parse_hex("+12345"), None);
        assert_eq!(parse_hex("#ff8800aa"), None);
        assert_eq!(parse_hex(""), None);
        assert_eq!(hex(0x0a0b0c), "#0a0b0c");
    }

    #[test]
    fn the_setting_round_trips() {
        let mut colors = LabelColors::default();
        colors.set("Work", 0x3e63dd).unwrap();
        colors.remove("$label2");
        colors.tint_rows = false;
        let read = LabelColors::read(&colors.to_json());
        assert_eq!(read, colors);
        assert_eq!(read.color_of("work"), Some(0x3e63dd));
        assert_eq!(read.color_of("$label2"), None);
    }

    #[test]
    fn saved_settings_are_read_leniently_and_within_bounds() {
        // Not ours at all: the defaults.
        assert_eq!(LabelColors::read("[1,2]"), LabelColors::default());
        assert_eq!(LabelColors::read("not json"), LabelColors::default());
        let huge = format!(
            "{{\"labels\":[{}]}}",
            vec![r##"{"label":"x","color":"#000000"}"##; 4000].join(",")
        );
        assert!(huge.len() > MAX_SAVED);
        assert_eq!(LabelColors::read(&huge), LabelColors::default());
        // Bad entries are skipped, duplicates kept once, the switches'
        // wrong types left at their defaults.
        let read = LabelColors::read(
            r##"{"labels":[
                {"label":"Work","color":"#112233"},
                {"label":"work","color":"#445566"},
                {"label":"","color":"#112233"},
                {"label":"Bad","color":"red"},
                {"color":"#112233"},
                7,
                {"label":"Home","color":"#abc","later":true}
            ],"tint_rows":"no","show_in_list":false,"future":1}"##,
        );
        assert_eq!(
            read.entries(),
            [
                LabelColor {
                    label: "Work".into(),
                    color: 0x112233
                },
                LabelColor {
                    label: "Home".into(),
                    color: 0xaabbcc
                }
            ]
        );
        assert!(read.tint_rows);
        assert!(!read.show_in_list);
        // At most MAX_LABELS entries are kept.
        let many = format!(
            "{{\"labels\":[{}]}}",
            (0..MAX_LABELS + 20)
                .map(|i| format!(r##"{{"label":"l{i}","color":"#000000"}}"##))
                .collect::<Vec<_>>()
                .join(",")
        );
        assert_eq!(LabelColors::read(&many).entries().len(), MAX_LABELS);
        // A list taken away on purpose stays empty; one never saved is
        // Thunderbird's tags.
        assert!(LabelColors::read(r#"{"labels":[]}"#).entries().is_empty());
        assert_eq!(
            LabelColors::read(r#"{"tint_rows":false}"#).entries().len(),
            THUNDERBIRD_TAGS.len()
        );
    }

    #[test]
    fn new_labels_take_unused_palette_colors_first() {
        let mut colors = LabelColors::new(vec![], true, true);
        assert_eq!(colors.next_color(), PALETTE[0].color);
        colors.set("a", PALETTE[0].color).unwrap();
        colors.set("b", PALETTE[2].color).unwrap();
        assert_eq!(colors.next_color(), PALETTE[1].color);
        for (i, s) in PALETTE.iter().enumerate() {
            colors.set(&format!("p{i}"), s.color).unwrap();
        }
        // All in use: in turn.
        let n = colors.entries().len();
        assert_eq!(colors.next_color(), PALETTE[n % PALETTE.len()].color);
    }

    #[test]
    fn the_palettes_colors_are_distinct() {
        let mut seen = std::collections::HashSet::new();
        for s in PALETTE {
            assert!(seen.insert(s.color), "{}", s.key);
            assert!(seen.len() <= PALETTE.len());
        }
    }
}
