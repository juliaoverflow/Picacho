//! The message keywords of RFC 9979 that a mail app reads or sets, kept on
//! each message (`Mail::keywords`) as the server had them, and what they
//! mean here.
//!
//! - `$MailFlagBit0`–`2` (§3): the color of a starred message's flag, set
//!   only on starred mail and cleared with the star.
//! - `$muted` and `$followed` (§7.2, §7.6): a muted or watched
//!   conversation, set on every message of it; followed wins over muted.
//! - `$memo` and `$hasmemo` (§5): a note-to-self kept as a message, shown
//!   as the annotated message's note rather than as mail.
//! - `$canunsubscribe` and `$unsubscribed` (§6): the server checked the
//!   one-click unsubscribe; someone tried to unsubscribe.
//! - `$autosent`, `$imported`, `$istrusted`, `$maskedemail` (§7): shown in
//!   the reader.
//! - `$new` and `$notify` (§7.7, §7.8): emphasized in the list and
//!   announced, until the message is opened.
//!
//! `$hasattachment` and `$hasnoattachment` (§4) aren't kept: they set
//! `Mail::has_attachments` (`attachment_hint`).
//!
//! Keywords are case-insensitive (RFC 9051 §2.3.2); JMAP spells them in
//! lower case (RFC 8621 §4.1.1).
use serde::{Deserialize, Serialize};

/// A set of the RFC 9979 keywords a message carries.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Keywords(u16);

impl Keywords {
    pub const NONE: Self = Self(0);
    pub const ALL: Self = Self((1 << 15) - 1);
    pub const FLAG_BIT0: Self = Self(1);
    pub const FLAG_BIT1: Self = Self(1 << 1);
    pub const FLAG_BIT2: Self = Self(1 << 2);
    pub const MUTED: Self = Self(1 << 3);
    pub const FOLLOWED: Self = Self(1 << 4);
    pub const MEMO: Self = Self(1 << 5);
    pub const HAS_MEMO: Self = Self(1 << 6);
    pub const CAN_UNSUBSCRIBE: Self = Self(1 << 7);
    pub const UNSUBSCRIBED: Self = Self(1 << 8);
    pub const AUTOSENT: Self = Self(1 << 9);
    pub const IMPORTED: Self = Self(1 << 10);
    pub const IS_TRUSTED: Self = Self(1 << 11);
    pub const MASKED_EMAIL: Self = Self(1 << 12);
    pub const NEW: Self = Self(1 << 13);
    pub const NOTIFY: Self = Self(1 << 14);
    /// The three flag color bits.
    pub const FLAG_COLOR: Self = Self(0b111);
    /// What Picacho sets on messages itself.
    pub const SET_HERE: Self =
        Self(Self::FLAG_COLOR.0 | Self::MUTED.0 | Self::FOLLOWED.0 | Self::UNSUBSCRIBED.0);
    /// What opening a message clears (§7.7, §7.8).
    pub const CLEARED_ON_OPEN: Self = Self(Self::NEW.0 | Self::NOTIFY.0);

    /// Each keyword, as IMAP spells it (RFC 9979 §9.1).
    const NAMES: [(Self, &'static str); 15] = [
        (Self::FLAG_BIT0, "$MailFlagBit0"),
        (Self::FLAG_BIT1, "$MailFlagBit1"),
        (Self::FLAG_BIT2, "$MailFlagBit2"),
        (Self::MUTED, "$muted"),
        (Self::FOLLOWED, "$followed"),
        (Self::MEMO, "$memo"),
        (Self::HAS_MEMO, "$hasmemo"),
        (Self::CAN_UNSUBSCRIBE, "$canunsubscribe"),
        (Self::UNSUBSCRIBED, "$unsubscribed"),
        (Self::AUTOSENT, "$autosent"),
        (Self::IMPORTED, "$imported"),
        (Self::IS_TRUSTED, "$istrusted"),
        (Self::MASKED_EMAIL, "$maskedemail"),
        (Self::NEW, "$new"),
        (Self::NOTIFY, "$notify"),
    ];

    pub const fn bits(self) -> u16 {
        self.0
    }
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }
    /// `is_empty`, for serde's `skip_serializing_if`.
    pub fn absent(k: &Self) -> bool {
        k.is_empty()
    }
    pub const fn contains(self, other: Self) -> bool {
        other.0 != 0 && self.0 & other.0 == other.0
    }
    pub const fn intersects(self, other: Self) -> bool {
        self.0 & other.0 != 0
    }
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
    pub const fn intersection(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }
    pub const fn without(self, other: Self) -> Self {
        Self(self.0 & !other.0)
    }
    /// The keyword `name` stands for, in any case.
    pub fn of(name: &str) -> Option<Self> {
        Self::NAMES
            .iter()
            .find(|(_, n)| n.eq_ignore_ascii_case(name))
            .map(|(k, _)| *k)
    }
    /// The keywords among `names` (a message's IMAP flags or JMAP keywords).
    pub fn from_names<'a>(names: impl IntoIterator<Item = &'a str>) -> Self {
        names
            .into_iter()
            .filter_map(Self::of)
            .fold(Self::NONE, Self::union)
    }
    /// The keywords in this set, as IMAP spells them.
    pub fn names(self) -> impl Iterator<Item = &'static str> {
        Self::NAMES
            .into_iter()
            .filter(move |(k, _)| self.contains(*k))
            .map(|(_, n)| n)
    }
    /// The keywords in this set as JMAP spells them (lower case).
    pub fn jmap_names(self) -> impl Iterator<Item = String> {
        self.names().map(str::to_ascii_lowercase)
    }
    /// Whether `name` is one of RFC 9979's keywords, those kept here and
    /// the attachment ones: never a label a person set.
    pub fn registered(name: &str) -> bool {
        Self::of(name).is_some() || attachment_keyword(name).is_some()
    }

    /// Muted and not followed: followed wins (§7.6).
    pub fn muted(self) -> bool {
        self.contains(Self::MUTED) && !self.contains(Self::FOLLOWED)
    }
    pub fn followed(self) -> bool {
        self.contains(Self::FOLLOWED)
    }
    /// The flag's color, for a starred message (§3.1: ignored otherwise);
    /// `None` where the bits say none (all three set).
    pub fn flag_color(self, starred: bool) -> Option<FlagColor> {
        if !starred {
            return None;
        }
        FlagColor::from_bits(self.0 & Self::FLAG_COLOR.0)
    }
}

/// `$hasattachment` (true) or `$hasnoattachment` (false), any case.
fn attachment_keyword(name: &str) -> Option<bool> {
    if name.eq_ignore_ascii_case("$hasattachment") {
        Some(true)
    } else if name.eq_ignore_ascii_case("$hasnoattachment") {
        Some(false)
    } else {
        None
    }
}

/// What `$hasattachment` and `$hasnoattachment` among `names` say (§4):
/// `None` where neither is set, or both are (they exclude each other).
pub fn attachment_hint<'a>(names: impl IntoIterator<Item = &'a str>) -> Option<bool> {
    let (mut has, mut has_not) = (false, false);
    for name in names {
        match attachment_keyword(name) {
            Some(true) => has = true,
            Some(false) => has_not = true,
            None => {}
        }
    }
    match (has, has_not) {
        (true, false) => Some(true),
        (false, true) => Some(false),
        _ => None,
    }
}

/// A flag's color (RFC 9979 §3.1, Table 1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FlagColor {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Purple,
    Gray,
}

impl FlagColor {
    pub const ALL: [Self; 7] = [
        Self::Red,
        Self::Orange,
        Self::Yellow,
        Self::Green,
        Self::Blue,
        Self::Purple,
        Self::Gray,
    ];
    fn from_bits(bits: u16) -> Option<Self> {
        Self::ALL.get(usize::from(bits)).copied()
    }
    /// The bits that say this color (red is none set).
    pub fn keywords(self) -> Keywords {
        Keywords(self as u16)
    }
    /// What the color is called, for the menu and screen readers (the
    /// alternative to color §3.2 asks for).
    pub fn label(self) -> &'static str {
        match self {
            Self::Red => t!("keywords-flag-red"),
            Self::Orange => t!("keywords-flag-orange"),
            Self::Yellow => t!("keywords-flag-yellow"),
            Self::Green => t!("keywords-flag-green"),
            Self::Blue => t!("keywords-flag-blue"),
            Self::Purple => t!("keywords-flag-purple"),
            Self::Gray => t!("keywords-flag-gray"),
        }
    }
}

/// Whether `a`'s server keeps the keywords set here: IMAP (but Gmail's,
/// where a keyword is a label), JMAP and zero-access mail.
pub fn kept_by(a: &crate::manage::model::Account) -> bool {
    use crate::manage::model::Provider;
    (a.imap() && a.provider != Provider::Gmail) || a.provider == Provider::Jmap || a.zero_access()
}

/// The keywords a cached message has after its server's flags are read
/// again: the server's (`server`), and of those set here, the ones its
/// mailbox doesn't keep (`kept` has those it does) and so never shows.
pub(crate) fn merged(server: Keywords, cached: Keywords, kept: Keywords) -> Keywords {
    server.union(cached.intersection(Keywords::SET_HERE).without(kept))
}

/// The IMAP STORE that unstars a message: `\Flagged`, with its color's
/// keywords (§3.2) where the server keeps keywords (`kept`).
pub(crate) fn unflag(kept: bool) -> String {
    if !kept {
        return "-FLAGS.SILENT (\\Flagged)".into();
    }
    format!(
        "-FLAGS.SILENT (\\Flagged {})",
        Keywords::FLAG_COLOR.names().collect::<Vec<_>>().join(" ")
    )
}

/// The IMAP STOREs that add `add` and remove `remove`: keywords are added
/// only where the mailbox keeps them (`kept`, by its PERMANENTFLAGS).
pub(crate) fn stores(add: Keywords, remove: Keywords, kept: Keywords) -> Vec<String> {
    let add = add.intersection(kept);
    let list = |k: Keywords| k.names().collect::<Vec<_>>().join(" ");
    let mut out = Vec::new();
    if !remove.is_empty() {
        out.push(format!("-FLAGS.SILENT ({})", list(remove)));
    }
    if !add.is_empty() {
        out.push(format!("+FLAGS.SILENT ({})", list(add)));
    }
    out
}

/// A JMAP patch's keyword changes: `add` set, `remove` and, unstarring,
/// the flag's color cleared.
pub(crate) fn jmap_patch(add: Keywords, remove: Keywords) -> Vec<(String, bool)> {
    remove
        .jmap_names()
        .map(|k| (k, false))
        .chain(add.jmap_names().map(|k| (k, true)))
        .collect()
}

/// What an IMAP FETCH row's flags say of the RFC 9979 keywords: kept on
/// the message, and its attachments where the server says (§4).
pub(crate) fn read_row(m: &mut crate::manage::model::Mail, row: &crate::sync::transport::Row) {
    read(m, row.keywords(), row.attachment_hint());
}

/// Keeps `keywords` on `m`, with what they say beyond themselves: whether
/// it has attachments (`attachment`, §4), and that the server checked its
/// one-click unsubscribe (§6.1), where its List-Unsubscribe gives an
/// https address to post to (RFC 8058).
pub(crate) fn read(
    m: &mut crate::manage::model::Mail,
    keywords: Keywords,
    attachment: Option<bool>,
) {
    m.set_keywords(keywords);
    if let Some(has) = attachment {
        m.has_attachments = has;
    }
    if keywords.contains(Keywords::CAN_UNSUBSCRIBE) && m.list_unsubscribe.contains("<https://") {
        m.one_click = true;
    }
}

/// RFC 9979 §8's mailbox name attributes Picacho acts on, which servers
/// send with a backslash over IMAP (`\Snoozed`) and as roles over JMAP
/// (`snoozed`). A `Scheduled` mailbox (§8.2) is listed as any folder is.
pub mod attributes {
    /// Where snoozed mail waits (§8.1).
    pub const SNOOZED: &str = "Snoozed";
    /// Where memos are kept (§8.3); its contents are never listed as mail.
    pub const MEMOS: &str = "Memos";
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keywords_are_read_in_any_case_and_written_as_registered() {
        let k = Keywords::from_names(["$MUTED", "$Followed", "$mailflagbit1", "Work", "\\Seen"]);
        assert_eq!(
            k,
            Keywords::MUTED
                .union(Keywords::FOLLOWED)
                .union(Keywords::FLAG_BIT1)
        );
        assert_eq!(
            k.names().collect::<Vec<_>>(),
            ["$MailFlagBit1", "$muted", "$followed"]
        );
        assert_eq!(
            k.jmap_names().collect::<Vec<_>>(),
            ["$mailflagbit1", "$muted", "$followed"]
        );
        assert!(!k.muted(), "followed wins");
        assert!(k.followed());
        assert!(Keywords::registered("$HasAttachment"));
        assert!(Keywords::registered("$istrusted"));
        assert!(!Keywords::registered("$label1"));
    }

    #[test]
    fn flag_colors_follow_table_1() {
        let colors: Vec<_> = (0..8u16)
            .map(|bits| Keywords(bits).flag_color(true))
            .collect();
        assert_eq!(
            colors,
            [
                Some(FlagColor::Red),
                Some(FlagColor::Orange),
                Some(FlagColor::Yellow),
                Some(FlagColor::Green),
                Some(FlagColor::Blue),
                Some(FlagColor::Purple),
                Some(FlagColor::Gray),
                None
            ]
        );
        assert_eq!(FlagColor::Purple.keywords(), Keywords(0b101));
        assert_eq!(Keywords::FLAG_BIT0.flag_color(false), None, "unstarred");
    }

    #[test]
    fn attachment_keywords_exclude_each_other() {
        assert_eq!(attachment_hint(["$HasAttachment"]), Some(true));
        assert_eq!(attachment_hint(["$hasnoattachment"]), Some(false));
        assert_eq!(
            attachment_hint(["$hasattachment", "$hasnoattachment"]),
            None
        );
        assert_eq!(attachment_hint(["\\Seen"]), None);
    }
}
