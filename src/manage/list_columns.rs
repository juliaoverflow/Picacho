//! The message list's table view: which columns it shows, in what order and
//! how wide (`Organizing::view`, `Organizing::columns`).
//!
//! Saved inside the `organizing` preference, which Settings Sync shares
//! with other versions of Picacho. Both are read leniently, so a version
//! that adds a column (or another view) never makes an older one lose its
//! rules: an unknown view is the cards, an unknown column is skipped, and
//! widths out of range are brought back into it.
use serde::{Deserialize, Deserializer, Serialize};

/// How the message list shows its messages.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ListView {
    /// A card per message: sender, subject and (when comfortable) a preview,
    /// as tall as `Density` says.
    #[default]
    Cards,
    /// A row per message across columns that can be resized, reordered,
    /// shown and hidden, and sorted by.
    Table,
}

impl<'de> Deserialize<'de> for ListView {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        // Anything but "table" (a later view, a wrong type) is the cards.
        let raw = Option::<Lenient>::deserialize(d)?;
        Ok(match raw {
            Some(Lenient::Text(s)) if s == "table" => Self::Table,
            _ => Self::Cards,
        })
    }
}

/// What one column of the table shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ColumnKind {
    /// A checkbox selecting the row.
    Select,
    /// A dot on unread messages.
    Unread,
    /// The star, clicked to star or unstar.
    Star,
    /// A paperclip on messages with attachments.
    Attachment,
    /// An arrow for high or low priority.
    Priority,
    /// The sender.
    From,
    /// The recipients.
    To,
    /// The subject, with the row's marks (pinned, muted, the conversation's
    /// size…).
    Subject,
    /// Its labels (IMAP keywords, Gmail's labels…), in their colors.
    Labels,
    /// When it was sent.
    Date,
    /// Its size.
    Size,
    /// The account it belongs to (unified views and searches list several).
    Account,
    /// The mailbox it is in.
    Folder,
}

impl ColumnKind {
    /// Every column, in the order a new one takes its place among those
    /// shown.
    pub const ALL: [Self; 13] = [
        Self::Select,
        Self::Star,
        Self::Unread,
        Self::Attachment,
        Self::Priority,
        Self::From,
        Self::To,
        Self::Subject,
        Self::Labels,
        Self::Date,
        Self::Size,
        Self::Account,
        Self::Folder,
    ];

    /// Its name in the setting.
    pub fn key(self) -> &'static str {
        match self {
            Self::Select => "select",
            Self::Unread => "unread",
            Self::Star => "star",
            Self::Attachment => "attachment",
            Self::Priority => "priority",
            Self::From => "from",
            Self::To => "to",
            Self::Subject => "subject",
            Self::Labels => "labels",
            Self::Date => "date",
            Self::Size => "size",
            Self::Account => "account",
            Self::Folder => "folder",
        }
    }

    fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.key() == key)
    }

    /// A column showing only an icon: as wide as the icon, never resized.
    pub fn is_icon(self) -> bool {
        matches!(
            self,
            Self::Select | Self::Unread | Self::Star | Self::Attachment | Self::Priority
        )
    }

    /// Its width when first shown.
    pub fn default_width(self) -> u16 {
        match self {
            Self::Select | Self::Unread | Self::Star | Self::Attachment | Self::Priority => {
                ICON_WIDTH
            }
            Self::From | Self::To => 180,
            Self::Subject => 320,
            Self::Labels => 160,
            Self::Date => 130,
            Self::Size => 72,
            Self::Account => 140,
            Self::Folder => 120,
        }
    }

    /// The narrowest it can be made.
    pub fn min_width(self) -> u16 {
        if self.is_icon() {
            ICON_WIDTH
        } else {
            MIN_WIDTH
        }
    }

    /// The widest it can be made.
    pub fn max_width(self) -> u16 {
        if self.is_icon() {
            ICON_WIDTH
        } else {
            MAX_WIDTH
        }
    }

    /// `width` brought within the column's bounds.
    pub fn clamp(self, width: f32) -> u16 {
        if !width.is_finite() {
            return self.default_width();
        }
        // Within u16 once clamped: the cast can't truncate.
        width
            .round()
            .clamp(f32::from(self.min_width()), f32::from(self.max_width())) as u16
    }
}

/// An icon column's width.
pub const ICON_WIDTH: u16 = 28;
/// The narrowest a text column gets.
pub const MIN_WIDTH: u16 = 48;
/// The widest a column gets.
pub const MAX_WIDTH: u16 = 1600;
/// The most columns read from the setting (there are only so many kinds;
/// anything past that is not ours).
const MAX_READ: usize = 64;

/// One shown column.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Column {
    pub kind: ColumnKind,
    /// Its width in pixels. The flexible column (`Columns::flexible`)
    /// takes the room left over, and is never narrower than this.
    pub width: u16,
}

impl Column {
    pub fn new(kind: ColumnKind) -> Self {
        Self {
            kind,
            width: kind.default_width(),
        }
    }
}

/// The table's columns, in the order shown: each kind at most once, at
/// least one that shows text.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct Columns(Vec<Column>);

impl Default for Columns {
    fn default() -> Self {
        Self(
            [
                ColumnKind::Select,
                ColumnKind::Star,
                ColumnKind::Unread,
                ColumnKind::Attachment,
                ColumnKind::From,
                ColumnKind::Subject,
                ColumnKind::Date,
            ]
            .into_iter()
            .map(Column::new)
            .collect(),
        )
    }
}

/// A value read without failing: what the setting's entries may hold.
#[derive(Deserialize)]
#[serde(untagged)]
enum Lenient {
    Text(String),
    Number(f64),
    Other(serde::de::IgnoredAny),
}

/// A saved column, before it's checked.
#[derive(Deserialize)]
struct RawColumn {
    #[serde(default)]
    kind: Option<Lenient>,
    #[serde(default)]
    width: Option<Lenient>,
}

impl<'de> Deserialize<'de> for Columns {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        d.deserialize_any(ColumnsVisitor)
    }
}

/// An entry of the saved list: a column, or anything else (skipped).
#[derive(Deserialize)]
#[serde(untagged)]
enum Entry {
    Column(RawColumn),
    Other(serde::de::IgnoredAny),
}

/// Reads the saved list one entry at a time: the first `MAX_READ`, the
/// rest skipped without being kept. Anything but a list is the default.
struct ColumnsVisitor;

impl<'de> serde::de::Visitor<'de> for ColumnsVisitor {
    type Value = Columns;

    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("a list of columns")
    }

    fn visit_seq<A: serde::de::SeqAccess<'de>>(self, mut seq: A) -> Result<Columns, A::Error> {
        let mut columns = Columns(Vec::new());
        let mut read = 0;
        while read < MAX_READ {
            let Some(entry) = seq.next_element::<Entry>()? else {
                break;
            };
            read += 1;
            if let Entry::Column(raw) = entry {
                columns.add(raw);
            }
        }
        while seq.next_element::<serde::de::IgnoredAny>()?.is_some() {}
        if !columns.0.iter().any(|c| !c.kind.is_icon()) {
            return Ok(Columns::default());
        }
        Ok(columns)
    }

    fn visit_map<A: serde::de::MapAccess<'de>>(self, mut map: A) -> Result<Columns, A::Error> {
        while map
            .next_entry::<serde::de::IgnoredAny, serde::de::IgnoredAny>()?
            .is_some()
        {}
        Ok(Columns::default())
    }

    fn visit_bool<E>(self, _: bool) -> Result<Columns, E> {
        Ok(Columns::default())
    }

    fn visit_i64<E>(self, _: i64) -> Result<Columns, E> {
        Ok(Columns::default())
    }

    fn visit_u64<E>(self, _: u64) -> Result<Columns, E> {
        Ok(Columns::default())
    }

    fn visit_f64<E>(self, _: f64) -> Result<Columns, E> {
        Ok(Columns::default())
    }

    fn visit_str<E>(self, _: &str) -> Result<Columns, E> {
        Ok(Columns::default())
    }

    fn visit_unit<E>(self) -> Result<Columns, E> {
        Ok(Columns::default())
    }

    fn visit_none<E>(self) -> Result<Columns, E> {
        Ok(Columns::default())
    }
}

impl Columns {
    /// Adds a saved column, if it's one this version knows and not shown
    /// already, its width brought within bounds.
    fn add(&mut self, raw: RawColumn) {
        let Some(Lenient::Text(key)) = raw.kind else {
            return;
        };
        let Some(kind) = ColumnKind::from_key(&key) else {
            return;
        };
        if self.shows(kind) {
            return;
        }
        let width = match raw.width {
            // Within f32's range once clamped as f64.
            Some(Lenient::Number(w)) => kind.clamp(w.clamp(0., f64::from(MAX_WIDTH)) as f32),
            _ => kind.default_width(),
        };
        self.0.push(Column { kind, width });
    }

    /// The columns shown, in order.
    pub fn list(&self) -> &[Column] {
        &self.0
    }

    pub fn shows(&self, kind: ColumnKind) -> bool {
        self.0.iter().any(|c| c.kind == kind)
    }

    pub fn get(&self, kind: ColumnKind) -> Option<Column> {
        self.0.iter().copied().find(|c| c.kind == kind)
    }

    fn position(&self, kind: ColumnKind) -> Option<usize> {
        self.0.iter().position(|c| c.kind == kind)
    }

    /// The column that takes the room the others leave: the subject, or
    /// without it the last text column.
    pub fn flexible(&self) -> Option<ColumnKind> {
        if self.shows(ColumnKind::Subject) {
            return Some(ColumnKind::Subject);
        }
        self.0
            .iter()
            .rev()
            .find(|c| !c.kind.is_icon())
            .map(|c| c.kind)
    }

    /// Whether `kind` can be hidden: the last text column can't.
    pub fn can_hide(&self, kind: ColumnKind) -> bool {
        self.shows(kind)
            && (kind.is_icon() || self.0.iter().any(|c| c.kind != kind && !c.kind.is_icon()))
    }

    /// Shows `kind`, or hides it when shown. A column shown again goes where
    /// `ColumnKind::ALL` puts it among those shown, at its default width.
    /// Returns whether anything changed.
    pub fn toggle(&mut self, kind: ColumnKind) -> bool {
        if let Some(i) = self.position(kind) {
            if !self.can_hide(kind) {
                return false;
            }
            self.0.remove(i);
            return true;
        }
        let rank = |k: ColumnKind| ColumnKind::ALL.iter().position(|&a| a == k);
        let at = self
            .0
            .iter()
            .rposition(|c| rank(c.kind) < rank(kind))
            .map_or(0, |i| i + 1);
        self.0.insert(at, Column::new(kind));
        true
    }

    /// Moves `kind` to `to` (a place among the columns shown, clamped).
    /// Returns whether it moved.
    pub fn move_to(&mut self, kind: ColumnKind, to: usize) -> bool {
        let Some(from) = self.position(kind) else {
            return false;
        };
        let to = to.min(self.0.len() - 1);
        if from == to {
            return false;
        }
        let column = self.0.remove(from);
        self.0.insert(to, column);
        true
    }

    /// Moves `kind` to where `target` is, as dropping one column's header
    /// on another's does: before it from the right, after it from the left.
    pub fn move_onto(&mut self, kind: ColumnKind, target: ColumnKind) -> bool {
        match self.position(target) {
            Some(to) => self.move_to(kind, to),
            None => false,
        }
    }

    /// Moves `kind` one place left (`-1`) or right (`1`).
    pub fn shift(&mut self, kind: ColumnKind, by: isize) -> bool {
        let Some(from) = self.position(kind) else {
            return false;
        };
        match from.checked_add_signed(by) {
            Some(to) if to < self.0.len() => self.move_to(kind, to),
            _ => false,
        }
    }

    /// Sets `kind`'s width, within its bounds. Returns whether it changed.
    pub fn set_width(&mut self, kind: ColumnKind, width: f32) -> bool {
        let Some(column) = self.0.iter_mut().find(|c| c.kind == kind) else {
            return false;
        };
        let width = kind.clamp(width);
        let changed = column.width != width;
        column.width = width;
        changed
    }

    /// Every column's width together (the flexible column's smallest): the
    /// narrowest the table's rows can be without clipping.
    pub fn total_width(&self) -> u32 {
        self.0.iter().map(|c| u32::from(c.width)).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(c: &Columns) -> Vec<ColumnKind> {
        c.list().iter().map(|c| c.kind).collect()
    }

    fn read(json: &str) -> Columns {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn saved_columns_are_read_leniently() {
        let c = read(
            r#"[{"kind":"subject","width":400},{"kind":"later","width":10},
                {"kind":"date","width":"wide"},{"kind":"subject","width":9},
                {"kind":"from","width":1e30},{"kind":"star","width":300},3,null]"#,
        );
        assert_eq!(
            c.list(),
            [
                Column {
                    kind: ColumnKind::Subject,
                    width: 400
                },
                Column::new(ColumnKind::Date),
                Column {
                    kind: ColumnKind::From,
                    width: MAX_WIDTH
                },
                Column {
                    kind: ColumnKind::Star,
                    width: ICON_WIDTH
                },
            ]
        );
        // Nothing usable, or only icons: the default columns.
        assert_eq!(read("{}"), Columns::default());
        assert_eq!(read("[]"), Columns::default());
        assert_eq!(read(r#"[{"kind":"star"}]"#), Columns::default());
        assert_eq!(read(r#""columns""#), Columns::default());
        // Only so many entries are read; the rest are skipped.
        let many = format!("[{}{{\"kind\":\"size\"}}]", "1,".repeat(MAX_READ));
        assert_eq!(read(&many), Columns::default());
        let round = serde_json::to_string(&c).unwrap();
        assert_eq!(read(&round), c);
    }

    #[test]
    fn the_view_is_read_leniently() {
        let view = |json: &str| serde_json::from_str::<ListView>(json).unwrap();
        assert_eq!(view(r#""table""#), ListView::Table);
        assert_eq!(view(r#""cards""#), ListView::Cards);
        assert_eq!(view(r#""gallery""#), ListView::Cards);
        assert_eq!(view("7"), ListView::Cards);
        assert_eq!(view("null"), ListView::Cards);
        assert_eq!(
            serde_json::to_string(&ListView::Table).unwrap(),
            r#""table""#
        );
    }

    #[test]
    fn hidden_columns_come_back_in_their_place() {
        let mut c = Columns::default();
        assert!(c.toggle(ColumnKind::Star));
        assert!(!c.shows(ColumnKind::Star));
        assert!(c.toggle(ColumnKind::Star));
        assert_eq!(kinds(&c)[1], ColumnKind::Star);
        assert!(c.toggle(ColumnKind::Size));
        assert_eq!(kinds(&c).last(), Some(&ColumnKind::Size));
        assert!(c.toggle(ColumnKind::To));
        let to = kinds(&c).iter().position(|&k| k == ColumnKind::To).unwrap();
        assert_eq!(kinds(&c)[to - 1], ColumnKind::From);
        // A column ranked before every shown one goes first.
        let mut only = read(r#"[{"kind":"date"}]"#);
        only.toggle(ColumnKind::Select);
        assert_eq!(kinds(&only), [ColumnKind::Select, ColumnKind::Date]);
    }

    #[test]
    fn the_last_text_column_stays() {
        let mut c = read(r#"[{"kind":"star"},{"kind":"subject"},{"kind":"date"}]"#);
        assert!(c.toggle(ColumnKind::Subject));
        assert_eq!(c.flexible(), Some(ColumnKind::Date));
        assert!(!c.can_hide(ColumnKind::Date));
        assert!(!c.toggle(ColumnKind::Date));
        assert!(c.can_hide(ColumnKind::Star));
        assert!(!c.can_hide(ColumnKind::Size));
    }

    #[test]
    fn columns_move_and_resize_within_bounds() {
        let mut c = Columns::default();
        assert!(c.move_onto(ColumnKind::Date, ColumnKind::Select));
        assert_eq!(kinds(&c)[0], ColumnKind::Date);
        assert!(!c.shift(ColumnKind::Date, -1));
        assert!(c.shift(ColumnKind::Date, 1));
        assert_eq!(kinds(&c)[1], ColumnKind::Date);
        assert!(c.move_to(ColumnKind::Date, 99));
        assert_eq!(kinds(&c).last(), Some(&ColumnKind::Date));
        assert!(!c.shift(ColumnKind::Date, 1));
        assert!(!c.move_onto(ColumnKind::Date, ColumnKind::Size));

        assert!(c.set_width(ColumnKind::From, 5.));
        assert_eq!(c.get(ColumnKind::From).unwrap().width, MIN_WIDTH);
        assert!(c.set_width(ColumnKind::From, f32::INFINITY));
        assert_eq!(c.get(ColumnKind::From).unwrap().width, 180);
        assert!(!c.set_width(ColumnKind::Star, 200.));
        assert!(!c.set_width(ColumnKind::Size, 200.));
        assert_eq!(c.flexible(), Some(ColumnKind::Subject));
    }
}
