//! The message list's order: by date (newest or oldest first), or by
//! sender, recipient, subject, size, unread, starred, attachments or
//! priority, either way round.
//!
//! The choice is a setting (`sort`), shared by Settings Sync. It is read
//! leniently: older versions wrote `newest` and `oldest`, which still mean
//! the date; a date order is still written that way, so a version that
//! knows only those keeps reading it; anything unreadable is newest first.
//!
//! Sorting is stable over the list's own order, which is newest first:
//! messages that tie (the same sender, both unread…) stay newest first
//! whichever way the list runs. Messages with nothing to sort by (no
//! sender, no subject) go last either way, as do placeholders for mail
//! not listed yet, which have nothing at all.
//!
//! By sender, recipient, subject or size, a single IMAP folder whose
//! server sorts so (SORT, RFC 5256; by a name, SORT=DISPLAY, RFC 5957) is
//! listed in the server's order (`ServerRanks`): it places every message
//! the folder has, rows not listed yet too (which scrolling to them then
//! fills), and orders names as other mail apps on the account do. Mail
//! with nothing to sort by still goes last, and mail the server didn't
//! place (arrived since it was asked) follows, ordered here, until it is
//! asked again.
use super::ListEntry;
use super::verdicts::Rank;
use crate::manage::conversation::{same_subject, subject_stem};
use crate::manage::model::Mail;
use crate::sync::transport::SortBy;
use std::cmp::Ordering;
use std::collections::HashMap;

/// Each message's place in the server's order for one mailbox, by UID,
/// for one generation of the mailbox (its UIDVALIDITY).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct ServerRanks {
    /// The ids of the generation's messages start with this
    /// (`account:mailbox:validity:`).
    prefix: String,
    /// The mailbox on the server.
    remote: String,
    account: String,
    ranks: HashMap<u32, u32>,
    /// Places by message id, where the server orders by id (JMAP).
    by_id: Option<HashMap<Box<str>, u32>>,
}

impl ServerRanks {
    /// The order `uids` gives, for the messages whose ids start with
    /// `prefix`, of `account`'s mailbox `remote`; where the server
    /// ordered by id (`ids`, row ids; JMAP), that order instead.
    pub(super) fn new(
        account: &str,
        prefix: String,
        remote: String,
        uids: &[u32],
        ids: &[String],
    ) -> Self {
        let mut ranks = HashMap::with_capacity(uids.len());
        for (place, uid) in (0u32..).zip(uids) {
            ranks.entry(*uid).or_insert(place);
        }
        let by_id = (uids.is_empty() && !ids.is_empty()).then(|| {
            let mut by_id = HashMap::with_capacity(ids.len());
            for (place, id) in (0u32..).zip(ids) {
                by_id.entry(id.as_str().into()).or_insert(place);
            }
            by_id
        });
        Self {
            prefix,
            remote,
            account: account.to_owned(),
            ranks,
            by_id,
        }
    }

    /// `m`'s place, where the server placed it: a placeholder's too.
    fn rank(&self, m: &ListEntry) -> Option<u32> {
        if !m.id.starts_with(&self.prefix) {
            return None;
        }
        match &self.by_id {
            Some(by_id) => by_id.get(&*m.id).copied(),
            None => self.ranks.get(&m.uid).copied(),
        }
    }

    /// Whether `m` is mail of the ordered mailbox the server didn't place:
    /// it came since, or the mailbox began a new generation.
    pub(super) fn misses(&self, m: &ListEntry) -> bool {
        (m.uid != 0 || self.by_id.is_some())
            && m.account() == self.account
            && m.remote_folder() == self.remote
            && self.rank(m).is_none()
    }
}

/// What the list is sorted by.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(super) enum SortField {
    #[default]
    Date,
    Sender,
    Recipient,
    Subject,
    Size,
    Unread,
    Starred,
    Attachments,
    Priority,
}

impl SortField {
    /// Sorted by text (a name or subject): by `text_ranks`.
    pub(super) fn by_text(self) -> bool {
        matches!(self, Self::Sender | Self::Recipient | Self::Subject)
    }
    /// Every field, in the order the menu offers them.
    pub(super) const ALL: [Self; 9] = [
        Self::Date,
        Self::Sender,
        Self::Recipient,
        Self::Subject,
        Self::Size,
        Self::Unread,
        Self::Starred,
        Self::Attachments,
        Self::Priority,
    ];

    /// Its name in the setting.
    fn key(self) -> &'static str {
        match self {
            Self::Date => "date",
            Self::Sender => "sender",
            Self::Recipient => "recipient",
            Self::Subject => "subject",
            Self::Size => "size",
            Self::Unread => "unread",
            Self::Starred => "starred",
            Self::Attachments => "attachments",
            Self::Priority => "priority",
        }
    }

    fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|f| f.key() == key)
    }

    /// Its name in the menu.
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Date => t!("list-sort-date"),
            Self::Sender => t!("list-sort-sender"),
            Self::Recipient => t!("list-sort-recipient"),
            Self::Subject => t!("list-sort-subject"),
            Self::Size => t!("list-sort-size"),
            Self::Unread => t!("list-sort-unread"),
            Self::Starred => t!("list-sort-starred"),
            Self::Attachments => t!("list-sort-attachments"),
            Self::Priority => t!("list-sort-priority"),
        }
    }

    /// The way round it's wanted first: names from A, everything else
    /// from the most (newest, largest, unread, starred, highest priority).
    pub(super) fn descending_first(self) -> bool {
        !matches!(self, Self::Sender | Self::Recipient | Self::Subject)
    }

    /// The menu's words for each way round: (descending, ascending).
    pub(super) fn direction_labels(self) -> (&'static str, &'static str) {
        match self {
            Self::Date => (t!("ui-newest-first"), t!("ui-oldest-first")),
            Self::Sender | Self::Recipient | Self::Subject => {
                (t!("list-sort-z-to-a"), t!("list-sort-a-to-z"))
            }
            Self::Size => (
                t!("list-sort-largest-first"),
                t!("list-sort-smallest-first"),
            ),
            Self::Unread => (t!("list-sort-unread-first"), t!("list-sort-read-first")),
            Self::Starred => (
                t!("list-sort-starred-first"),
                t!("list-sort-unstarred-first"),
            ),
            Self::Attachments => (
                t!("list-sort-with-attachments-first"),
                t!("list-sort-without-attachments-first"),
            ),
            Self::Priority => (
                t!("list-sort-highest-priority-first"),
                t!("list-sort-lowest-priority-first"),
            ),
        }
    }
}

/// How the message list is ordered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ListSort {
    pub(super) field: SortField,
    /// Newest, largest, unread… first; Z to A for names.
    pub(super) descending: bool,
}

impl Default for ListSort {
    fn default() -> Self {
        Self {
            field: SortField::Date,
            descending: true,
        }
    }
}

/// The longest setting value read; anything longer is not one of ours.
const MAX_PREFERENCE: usize = 32;

impl ListSort {
    /// Sorted by `field`, the way round it's wanted first.
    pub(super) fn by(field: SortField) -> Self {
        Self {
            field,
            descending: field.descending_first(),
        }
    }

    /// The order a saved setting names: `newest` and `oldest` (as every
    /// version writes the date's), or `field:asc` / `field:desc`. Newest
    /// first where it's missing or unreadable.
    pub(super) fn parse(saved: Option<&str>) -> Self {
        let Some(saved) = saved.map(str::trim).filter(|s| s.len() <= MAX_PREFERENCE) else {
            return Self::default();
        };
        match saved {
            "newest" => return Self::default(),
            "oldest" => {
                return Self {
                    field: SortField::Date,
                    descending: false,
                };
            }
            _ => {}
        }
        let (field, direction) = saved.split_once(':').unwrap_or((saved, ""));
        let Some(field) = SortField::from_key(&field.to_ascii_lowercase()) else {
            return Self::default();
        };
        let descending = match direction.to_ascii_lowercase().as_str() {
            "asc" => false,
            "desc" => true,
            _ => field.descending_first(),
        };
        Self { field, descending }
    }

    /// The setting's value for it.
    pub(super) fn preference(self) -> String {
        match (self.field, self.descending) {
            (SortField::Date, true) => "newest".into(),
            (SortField::Date, false) => "oldest".into(),
            (field, descending) => {
                format!(
                    "{}:{}",
                    field.key(),
                    if descending { "desc" } else { "asc" }
                )
            }
        }
    }

    /// Newest first: the list as it comes.
    pub(super) fn is_default(self) -> bool {
        self == Self::default()
    }

    /// The direction's words in the menu, for this field.
    pub(super) fn direction_label(self) -> &'static str {
        let (desc, asc) = self.field.direction_labels();
        if self.descending { desc } else { asc }
    }

    /// `apply_with` without a server's order, for messages held whole.
    #[cfg(test)]
    pub(super) fn apply(
        self,
        messages: &[impl crate::manage::model::Listing],
        rows: &mut Vec<usize>,
        open: Option<&str>,
    ) {
        self.apply_held(messages, rows, open, None);
    }

    /// `apply_with`, for messages held whole.
    #[cfg(test)]
    pub(super) fn apply_held(
        self,
        messages: &[impl crate::manage::model::Listing],
        rows: &mut Vec<usize>,
        open: Option<&str>,
        server: Option<&ServerRanks>,
    ) {
        let entries: Vec<ListEntry> = messages.iter().map(|m| ListEntry::of(m)).collect();
        let ranks: Vec<u32> = if self.field.by_text() {
            text_ranks(self.field, messages)
        } else {
            vec![Rank::NONE; messages.len()]
        };
        self.apply_with(&entries, &|i| ranks[i], rows, open, server);
    }

    /// The server's order that stands for this one, where one can.
    pub(super) fn server_sort(self) -> Option<SortBy> {
        match self.field {
            SortField::Sender => Some(SortBy::Sender),
            SortField::Recipient => Some(SortBy::Recipient),
            SortField::Subject => Some(SortBy::Subject),
            SortField::Size => Some(SortBy::Size),
            _ => None,
        }
    }

    /// Orders `rows` (indexes into `entries`, newest first) as chosen;
    /// `rank` gives each row's place by text (`text_ranks`), where sorted
    /// by a name or subject. The message `open` (an id), read by opening
    /// it, keeps its place among unread mail while it is open, rather than
    /// jumping away. The server's order where it gave one (`ranks`, asked
    /// for this field and direction): the messages it placed (placeholders
    /// too) in its order, then the rest ordered here, those with nothing
    /// to sort by last.
    pub(super) fn apply_with(
        self,
        entries: &[ListEntry],
        rank: &dyn Fn(usize) -> u32,
        rows: &mut Vec<usize>,
        open: Option<&str>,
        ranks: Option<&ServerRanks>,
    ) {
        let key = |i: usize| {
            let m = &entries[i];
            Key::of(self.field, m, rank(i), open == Some(&*m.id))
        };
        if let Some(ranks) = ranks.filter(|_| self.server_sort().is_some()) {
            let text = !matches!(self.field, SortField::Size);
            let mut keyed: Vec<(usize, Result<u32, Key>)> = rows
                .iter()
                .map(|&i| {
                    let m = &entries[i];
                    let key = match ranks.rank(m) {
                        // No name or subject: last, as anywhere else (the
                        // server sorts empty ones first).
                        Some(place) if text && !m.pending() => match key(i) {
                            Key::Text(Rank::NONE) => Err(Key::Text(Rank::NONE)),
                            _ => Ok(place),
                        },
                        Some(place) => Ok(place),
                        None => Err(key(i)),
                    };
                    (i, key)
                })
                .collect();
            let descending = self.descending;
            keyed.sort_by(|(_, a), (_, b)| match (a, b) {
                (Ok(a), Ok(b)) => a.cmp(b),
                (Ok(_), Err(_)) => Ordering::Less,
                (Err(_), Ok(_)) => Ordering::Greater,
                (Err(a), Err(b)) => a.compare(b, descending),
            });
            rows.clear();
            rows.extend(keyed.into_iter().map(|(i, _)| i));
            return;
        }
        if self.field == SortField::Date {
            if !self.descending {
                rows.reverse();
            }
            return;
        }
        let mut keyed: Vec<(usize, Key)> = rows.iter().map(|&i| (i, key(i))).collect();
        let descending = self.descending;
        // Stable: ties keep the list's newest-first order.
        keyed.sort_by(|(_, a), (_, b)| a.compare(b, descending));
        rows.clear();
        rows.extend(keyed.into_iter().map(|(i, _)| i));
    }
}

/// Each of `messages`' place in the order by `field`'s text (a name or
/// subject), the same for the same text: what `ListSort::apply_with` sorts
/// by. Those with no text (and placeholders) are `Rank::NONE`.
pub(super) fn text_ranks(
    field: SortField,
    messages: &[impl crate::manage::model::Listing],
) -> Vec<u32> {
    ranks_of(messages.iter().map(|m| text_key_of(field, m)).collect())
}

/// `m`'s text to sort by for `field` (`text_ranks`): `None` where it has
/// none, is a placeholder, or the field isn't one of text.
pub(super) fn text_key_of(field: SortField, m: &Mail) -> Option<String> {
    text_of(field, m).filter(|t| !t.is_empty())
}

/// The places of `keys` (`text_key_of`) in their order, the same for the
/// same text; `Rank::NONE` for none.
pub(super) fn ranks_of(keys: Vec<Option<String>>) -> Vec<u32> {
    let mut order: Vec<usize> = (0..keys.len()).filter(|&i| keys[i].is_some()).collect();
    order.sort_by(|&a, &b| keys[a].cmp(&keys[b]));
    let mut ranks = vec![Rank::NONE; keys.len()];
    let mut place = 0u32;
    for (n, &i) in order.iter().enumerate() {
        if n > 0 && keys[order[n - 1]] != keys[i] {
            place += 1;
        }
        ranks[i] = place;
    }
    ranks
}

/// `m`'s text to sort by for `field`: `None` for a placeholder or a field
/// not sorted by text.
fn text_of(field: SortField, m: &Mail) -> Option<String> {
    if m.pending {
        return None;
    }
    Some(match field {
        SortField::Sender => text_key(if m.sender.trim().is_empty() {
            &m.from
        } else {
            &m.sender
        }),
        SortField::Recipient => text_key(&first_recipient(&m.to)),
        SortField::Subject => subject_key(&m.subject),
        _ => return None,
    })
}

/// What one message is sorted by.
#[derive(Debug, PartialEq, Eq)]
enum Key {
    /// A placeholder: nothing known, always last.
    Pending,
    /// A name or subject, by its place among the list's (`text_ranks`);
    /// `Rank::NONE`, no text, goes last.
    Text(u32),
    Number(u64),
}

impl Key {
    /// `m`'s key, `rank` being its place by text; `open` when it's the
    /// message open now.
    fn of(field: SortField, m: &ListEntry, rank: u32, open: bool) -> Self {
        if m.pending() {
            return Self::Pending;
        }
        match field {
            SortField::Date => Self::Number(u64::try_from(m.date).unwrap_or(0)),
            SortField::Sender | SortField::Recipient | SortField::Subject => Self::Text(rank),
            SortField::Size => Self::Number(u64::from(m.size)),
            SortField::Unread => Self::Number(u64::from(m.unread() || open)),
            SortField::Starred => Self::Number(u64::from(m.starred())),
            SortField::Attachments => Self::Number(u64::from(m.has_attachments())),
            SortField::Priority => Self::Number(u64::from(m.priority())),
        }
    }

    /// The order of two keys of one field, `descending` or not; empty
    /// text and placeholders last either way.
    fn compare(&self, other: &Self, descending: bool) -> Ordering {
        let turn = |o: Ordering| if descending { o.reverse() } else { o };
        match (self, other) {
            (Self::Pending, Self::Pending) => Ordering::Equal,
            (Self::Pending, _) => Ordering::Greater,
            (_, Self::Pending) => Ordering::Less,
            (Self::Text(a), Self::Text(b)) => match (*a == Rank::NONE, *b == Rank::NONE) {
                (true, true) => Ordering::Equal,
                (true, false) => Ordering::Greater,
                (false, true) => Ordering::Less,
                (false, false) => turn(a.cmp(b)),
            },
            (Self::Number(a), Self::Number(b)) => turn(a.cmp(b)),
            // One field gives one kind of key; never reached.
            (Self::Text(_), Self::Number(_)) => Ordering::Less,
            (Self::Number(_), Self::Text(_)) => Ordering::Greater,
        }
    }
}

/// The longest stretch of a name or subject that decides its place: past
/// it, two are taken as the same (and stay newest first). Keeps a huge
/// header from costing more than any other.
const MAX_KEY: usize = 128;

/// How much of an address list is read for its first recipient.
const MAX_LIST: usize = 2048;

/// A name as it sorts: without the quotes and brackets around it
/// (`"Ana"`, `'Bo'`, `<cy@…>`), lowercased.
fn text_key(text: &str) -> String {
    text.trim_matches(|c: char| {
        c.is_whitespace()
            || matches!(
                c,
                '"' | '\''
                    | '<'
                    | '>'
                    | '('
                    | ')'
                    | '['
                    | ']'
                    | '`'
                    | '«'
                    | '»'
                    | '“'
                    | '”'
                    | '‘'
                    | '’'
            )
    })
    .chars()
    .take(MAX_KEY)
    .flat_map(char::to_lowercase)
    .collect()
}

/// A subject as it sorts: without its "Re:" and "Fwd:" prefixes, so a
/// reply sorts with what it answers.
fn subject_key(subject: &str) -> String {
    let short = subject
        .char_indices()
        .nth(MAX_KEY + 32)
        .map_or(subject, |(i, _)| &subject[..i]);
    let stem = subject_stem(short);
    // What's shown for none, as the parser writes it or in the language.
    if same_subject(stem, "(no subject)") || same_subject(stem, t!("ui-no-subject")) {
        return String::new();
    }
    // Lowercased and trimmed; brackets kept ("[list] …").
    if stem.is_ascii() {
        stem[..stem.len().min(MAX_KEY)].to_ascii_lowercase()
    } else {
        stem.to_lowercase().chars().take(MAX_KEY).collect()
    }
}

/// The first recipient's name (or address, where it has none) of an
/// address list such as To.
fn first_recipient(list: &str) -> String {
    let list = list.trim();
    if list.is_empty() {
        return String::new();
    }
    // The first recipient is near the start: a list of thousands isn't
    // parsed whole for it. Cut where a recipient ends, so what's left
    // still parses.
    let list = if list.len() > MAX_LIST {
        let mut end = MAX_LIST;
        while !list.is_char_boundary(end) {
            end -= 1;
        }
        let head = &list[..end];
        head.rfind(',').map_or(head, |comma| &head[..comma])
    } else {
        list
    };
    let first = mailparse::addrparse(list).ok().and_then(|parsed| {
        parsed.iter().find_map(|a| match a {
            mailparse::MailAddr::Single(s) => Some(s.clone()),
            mailparse::MailAddr::Group(g) => g.addrs.first().cloned(),
        })
    });
    match first {
        Some(s) => s
            .display_name
            .filter(|n| !n.trim().is_empty())
            .unwrap_or(s.addr),
        // Unparsable: as written, up to the first comma.
        None => list.split(',').next().unwrap_or(list).to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manage::model::Priority;
    use std::prelude::v1::test;

    fn mail(id: &str, date: i64) -> Mail {
        Mail {
            id: id.into(),
            date,
            ..Mail::default()
        }
    }

    fn order(sort: ListSort, messages: &[impl crate::manage::model::Listing]) -> Vec<&str> {
        // The list comes newest first.
        let mut rows: Vec<usize> = (0..messages.len()).collect();
        rows.sort_by(|&a, &b| Mail::newest_first(&messages[a], &messages[b]));
        sort.apply(messages, &mut rows, None);
        rows.iter().map(|&i| messages[i].id.as_str()).collect()
    }

    #[test]
    fn the_setting_reads_old_and_new_values_and_falls_back_to_newest() {
        assert_eq!(ListSort::parse(None), ListSort::default());
        assert_eq!(ListSort::parse(Some("newest")), ListSort::default());
        assert_eq!(
            ListSort::parse(Some("oldest")),
            ListSort {
                field: SortField::Date,
                descending: false
            }
        );
        assert_eq!(
            ListSort::parse(Some("sender:asc")),
            ListSort {
                field: SortField::Sender,
                descending: false
            }
        );
        assert_eq!(
            ListSort::parse(Some(" SIZE:DESC ")),
            ListSort {
                field: SortField::Size,
                descending: true
            }
        );
        // A field without a direction: the way it's wanted first.
        assert_eq!(
            ListSort::parse(Some("subject")),
            ListSort::by(SortField::Subject)
        );
        for junk in ["", "bogus", "sender:sideways:x", &"a".repeat(10_000)] {
            let parsed = ListSort::parse(Some(junk));
            assert!(
                parsed == ListSort::default() || parsed.field == SortField::Sender,
                "{junk:.20}"
            );
        }
        assert_eq!(ListSort::parse(Some("bogus")), ListSort::default());
        // Every order survives being saved and read back.
        for field in SortField::ALL {
            for descending in [true, false] {
                let sort = ListSort { field, descending };
                assert_eq!(ListSort::parse(Some(&sort.preference())), sort);
            }
        }
        // The date's is written as older versions read it.
        assert_eq!(ListSort::default().preference(), "newest");
    }

    #[test]
    fn dates_run_either_way() {
        let messages = [mail("a", 1), mail("b", 3), mail("c", 2)];
        assert_eq!(
            order(ListSort::default(), &crate::manage::model::refs(&messages)),
            ["b", "c", "a"]
        );
        let oldest = ListSort {
            field: SortField::Date,
            descending: false,
        };
        assert_eq!(
            order(oldest, &crate::manage::model::refs(&messages)),
            ["a", "c", "b"]
        );
    }

    #[test]
    fn names_sort_without_case_or_quotes_and_empty_ones_last() {
        let mut messages = vec![
            mail("bo", 4),
            mail("ana", 3),
            mail("none", 5),
            mail("cy", 2),
            mail("ana2", 1),
        ];
        messages[0].sender = "bo".into();
        messages[1].sender = "\"Ana\"".into();
        messages[2].from = String::new().into();
        messages[3].sender = String::new().into();
        messages[3].from = "Cy@example.org".into();
        messages[4].sender = "ana".into();
        let az = ListSort::by(SortField::Sender);
        assert!(!az.descending);
        // The two Anas tie: newest first.
        assert_eq!(
            order(az, &crate::manage::model::refs(&messages)),
            ["ana", "ana2", "bo", "cy", "none"]
        );
        let za = ListSort {
            descending: true,
            ..az
        };
        assert_eq!(
            order(za, &crate::manage::model::refs(&messages)),
            ["cy", "bo", "ana", "ana2", "none"]
        );
    }

    #[test]
    fn recipients_sort_by_the_first_ones_name() {
        let mut messages = vec![mail("z", 3), mail("a", 2), mail("bare", 1)];
        messages[0].to = "Zoe <z@example.org>, Al <al@example.org>".into();
        messages[1].to = "\"Ann, Admin\" <ann@example.org>".into();
        messages[2].to = "m@example.org".into();
        assert_eq!(
            order(
                ListSort::by(SortField::Recipient),
                &crate::manage::model::refs(&messages)
            ),
            ["a", "bare", "z"]
        );
        // A list of thousands: only its start is read.
        let many: Vec<String> = (0..5000)
            .map(|n| format!("P{n} <p{n}@example.org>"))
            .collect();
        assert_eq!(first_recipient(&many.join(", ")), "P0");
        assert_eq!(
            first_recipient("é".repeat(4000).as_str()).chars().count(),
            1024
        );
    }

    #[test]
    fn subjects_sort_without_reply_prefixes() {
        let mut messages = vec![mail("re", 3), mail("plain", 2), mail("none", 4)];
        messages[0].subject = "Re: Apples".into();
        messages[1].subject = "Bananas".into();
        messages[2].subject = t!("ui-no-subject").into();
        assert_eq!(
            order(
                ListSort::by(SortField::Subject),
                &crate::manage::model::refs(&messages)
            ),
            ["re", "plain", "none"]
        );
    }

    #[test]
    fn numbers_and_marks_sort_most_first_and_ties_stay_newest_first() {
        let mut messages = vec![mail("a", 4), mail("b", 3), mail("c", 2), mail("d", 1)];
        messages[0].size = 10;
        messages[1].size = 300;
        messages[2].size = 20;
        messages[3].size = 300;
        assert_eq!(
            order(
                ListSort::by(SortField::Size),
                &crate::manage::model::refs(&messages)
            ),
            ["b", "d", "c", "a"]
        );
        let smallest = ListSort {
            field: SortField::Size,
            descending: false,
        };
        assert_eq!(
            order(smallest, &crate::manage::model::refs(&messages)),
            ["a", "c", "b", "d"]
        );

        messages[2].unread = true;
        messages[3].unread = true;
        assert_eq!(
            order(
                ListSort::by(SortField::Unread),
                &crate::manage::model::refs(&messages)
            ),
            ["c", "d", "a", "b"]
        );
        messages[1].starred = true;
        assert_eq!(
            order(
                ListSort::by(SortField::Starred),
                &crate::manage::model::refs(&messages)
            ),
            ["b", "a", "c", "d"]
        );
        messages[3].has_attachments = true;
        assert_eq!(
            order(
                ListSort::by(SortField::Attachments),
                &crate::manage::model::refs(&messages)
            ),
            ["d", "a", "b", "c"]
        );
        messages[0].set_priority(Priority::Low);
        messages[2].set_priority(Priority::High);
        assert_eq!(
            order(
                ListSort::by(SortField::Priority),
                &crate::manage::model::refs(&messages)
            ),
            ["c", "b", "d", "a"]
        );
        let lowest = ListSort {
            field: SortField::Priority,
            descending: false,
        };
        assert_eq!(
            order(lowest, &crate::manage::model::refs(&messages)),
            ["a", "b", "d", "c"]
        );
    }

    #[test]
    fn the_open_message_keeps_its_place_among_unread_mail() {
        let mut messages = vec![mail("read", 3), mail("open", 2), mail("unread", 1)];
        messages[2].unread = true;
        let sort = ListSort::by(SortField::Unread);
        let mut rows = vec![0, 1, 2];
        sort.apply(
            &crate::manage::model::refs(&messages),
            &mut rows,
            Some("open"),
        );
        assert_eq!(rows, [1, 2, 0]);
    }

    #[test]
    fn placeholders_go_last_whichever_way() {
        let mut messages = vec![mail("p", 9), mail("big", 2), mail("small", 1)];
        messages[0].pending = true;
        messages[1].size = 50;
        messages[2].size = 5;
        assert_eq!(
            order(
                ListSort::by(SortField::Size),
                &crate::manage::model::refs(&messages)
            ),
            ["big", "small", "p"]
        );
        let smallest = ListSort {
            field: SortField::Size,
            descending: false,
        };
        assert_eq!(
            order(smallest, &crate::manage::model::refs(&messages)),
            ["small", "big", "p"]
        );
    }

    #[test]
    fn the_servers_order_comes_first_placeholders_too_then_the_rest_ordered_here() {
        let at = |validity: u32, uid: u32, date: i64, sender: &str| Mail {
            id: format!("acct:INBOX:{validity}:{uid}"),
            account: "acct".into(),
            remote_folder: "INBOX".into(),
            uid,
            date,
            sender: sender.into(),
            from: sender.into(),
            ..Mail::default()
        };
        let mut messages = vec![
            at(7, 1, 5, "Zed"),
            at(7, 2, 4, "Émile"),
            at(7, 3, 3, "Bo"),
            // Came after the server was asked: ordered here, after.
            at(7, 4, 9, "Al"),
            at(7, 5, 8, "Cy"),
            // Not listed yet, but placed by the server.
            at(7, 6, 0, ""),
            // The mailbox's previous generation: not placed.
            at(6, 2, 1, "Aaron"),
            // Placed by the server, first, but without a name: last.
            at(7, 8, 2, ""),
            // Another mailbox's placeholder: last.
            mail("placeholder", 10),
        ];
        messages[5].pending = true;
        messages[8].pending = true;
        // The server orders Émile among the Es, as people read the name.
        let ranks = ServerRanks::new(
            "acct",
            "acct:INBOX:7:".into(),
            "INBOX".into(),
            &[8, 3, 6, 2, 1, 2],
            &[],
        );
        let label = |m: &Mail| -> String {
            if m.pending {
                format!("…{}", m.uid)
            } else if m.sender.is_empty() {
                "(none)".into()
            } else {
                m.sender.to_string()
            }
        };
        let order = |sort: ListSort| -> Vec<String> {
            let mut rows: Vec<usize> = (0..messages.len()).collect();
            rows.sort_by(|&a, &b| Mail::newest_first(&messages[a], &messages[b]));
            sort.apply_held(
                &crate::manage::model::refs(&messages),
                &mut rows,
                None,
                Some(&ranks),
            );
            rows.iter().map(|&i| label(&messages[i])).collect()
        };
        assert_eq!(
            order(ListSort::by(SortField::Sender)),
            [
                "Bo", "…6", "Émile", "Zed", "Aaron", "Al", "Cy", "(none)", "…0"
            ]
        );
        assert!(!ranks.misses(&ListEntry::of(&messages[0])));
        assert!(!ranks.misses(&ListEntry::of(&messages[5])));
        assert!(ranks.misses(&ListEntry::of(&messages[3])));
        assert!(ranks.misses(&ListEntry::of(&messages[6])));
        assert!(!ranks.misses(&ListEntry::of(&messages[8])));
        // By size, nothing is ever empty: the server's order whole.
        assert_eq!(
            order(ListSort::by(SortField::Size))[..4],
            ["(none)", "Bo", "…6", "Émile"]
        );
        // A field the server can't sort by keeps its own order.
        let mut by_unread: Vec<usize> = (0..messages.len()).collect();
        ListSort::by(SortField::Unread).apply_held(
            &crate::manage::model::refs(&messages),
            &mut by_unread,
            None,
            Some(&ranks),
        );
        let mut plain: Vec<usize> = (0..messages.len()).collect();
        ListSort::by(SortField::Unread).apply(
            &crate::manage::model::refs(&messages),
            &mut plain,
            None,
        );
        assert_eq!(by_unread, plain);
        assert_eq!(ListSort::by(SortField::Unread).server_sort(), None);
        assert_eq!(
            ListSort::by(SortField::Subject).server_sort(),
            Some(SortBy::Subject)
        );
    }

    #[test]
    fn a_jmap_servers_order_places_messages_by_id() {
        let jmap = |id: &str, date: i64, subject: &str| Mail {
            id: format!("acct:jmap:{id}"),
            account: "acct".into(),
            remote_folder: "Inbox".into(),
            date,
            subject: subject.into(),
            ..Mail::default()
        };
        let messages = vec![
            jmap("M1", 3, "beta"),
            jmap("M2", 2, "Alpha"),
            jmap("M3", 1, "gamma"),
            // Came after the server was asked.
            jmap("M4", 9, "Aardvark"),
        ];
        // The server's own order, which needn't be the one here.
        let ids: Vec<String> = ["M3", "M1", "M2"]
            .iter()
            .map(|id| format!("acct:jmap:{id}"))
            .collect();
        let ranks = ServerRanks::new("acct", "acct:jmap:".into(), "Inbox".into(), &[], &ids);
        let mut rows: Vec<usize> = (0..messages.len()).collect();
        rows.sort_by(|&a, &b| Mail::newest_first(&messages[a], &messages[b]));
        ListSort::by(SortField::Subject).apply_held(
            &crate::manage::model::refs(&messages),
            &mut rows,
            None,
            Some(&ranks),
        );
        let order: Vec<&str> = rows.iter().map(|&i| &*messages[i].subject).collect();
        assert_eq!(order, ["gamma", "beta", "Alpha", "Aardvark"]);
        assert!(!ranks.misses(&ListEntry::of(&messages[0])));
        assert!(ranks.misses(&ListEntry::of(&messages[3])), "not placed");
    }

    #[test]
    fn every_field_has_words_for_both_ways() {
        for field in SortField::ALL {
            let (desc, asc) = field.direction_labels();
            assert!(!field.label().is_empty() && !desc.is_empty() && !asc.is_empty());
            assert_ne!(desc, asc);
        }
    }
}
