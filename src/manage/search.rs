//! The message list's search: words and `field:value` terms, all of which a
//! message must match unless `OR` says otherwise.
//!
//! - `from:ana` — the sender's name or address.
//! - `reply-to:list@example.com` — where replies go (`replyto:` too).
//! - `to:` (To or Cc), `cc:`, `subject:`.
//! - `bcc:` — blind-copied recipients, which only the sender's own copy
//!   (Sent, Drafts) still names.
//! - `body:invoice` — words in the message's text, not its subject or
//!   people: looked up in the local full-text index's text (its preview
//!   where the text isn't here), or asked of the server.
//! - `filename:pdf` — an attachment whose file name has it, or whose type
//!   is it (`application/pdf`; `attachment:` too). Known once a message is
//!   downloaded; a server is asked for the rest.
//! - `is:unread`, `is:read`, `is:starred`, `is:unstarred`.
//! - `has:attachment`.
//! - `is:signed` — signed (S/MIME or OpenPGP: multipart/signed, or S/MIME's
//!   signed-data); `is:verified` — an S/MIME signature the server checked
//!   (JMAP's `hasVerifiedSmime`, RFC 9219 §4.2), which only such a server
//!   can tell.
//! - `is:expired` — past the time its sender said it loses its validity
//!   (Expires, RFC 10080). Servers are asked for mail with the header, and
//!   what they find is checked here.
//! - `has:otp` — a sign-in or verification code (`has:code`, `has:2fa`).
//! - `has:package-update` — where a package is (`has:package`,
//!   `has:shipping`).
//! - `has:receipt` — a receipt or a refund's (`has:receipts`,
//!   `has:invoice`, `has:purchase`). Which mail is which kind is in
//!   `mail_kinds`.
//! - `has:voice-message`, `has:fax`, `has:pager`, `has:multimedia` — what
//!   its sender says it is (Message-Context, RFC 3458; `has:voicemail`,
//!   `has:sms`, `has:mms` too). Servers that search headers are asked.
//! - `category:promotions` — mail the inbox sorts into a category
//!   (`primary`, `transactions`, `updates`, `promotions`, `social`,
//!   `forums`; see `categories`).
//! - `newer:7d`, `older:1y` — received within, or longer ago than, so many
//!   hours (`h`), days (`d`), weeks (`w`), months (`m`) or years (`y`)
//!   (`newer_than:`, `older_than:` too).
//! - `after:2026-03-01`, `before:2026-04-01` — received on or after a date,
//!   or before it (the date itself left out), by this computer's time zone.
//!   `YYYY-MM-DD`, `YYYY/MM/DD`, a month (`2026-03`, from its first day), a
//!   year (`2026`), `today` or `yesterday` (`since:` is `after:`).
//!   `on:2026-03-05` is that day (`on:2026-03` that month, `date:` too).
//! - `larger:5M`, `smaller:100K` — bigger, or smaller, than so many bytes
//!   (`K`, `M`, `G`: 1024s; `KB`, `MB`, `GB` too). `size:5M` is `larger:`,
//!   as in Gmail; `size:<1M`, `size:>=2M` compare either way.
//! - `folder:Projects`, `in:sent` — mail in a folder: a standard one by its
//!   name (`inbox`, `sent`, `drafts`, `archive`, `spam`, `trash`,
//!   `starred`; `anywhere` is all of them), or a server folder or label by
//!   its name or its last part (`folder:2024` for `Projects/2024`). `in:`
//!   names an inbox category first, where one is meant.
//! - `account:work@example.com` — mail of an account, by its address, name
//!   or nickname (any part of them).
//! - A leading `-` (or `NOT`) excludes (`-from:noreply`); quotes keep
//!   spaces in a value or phrase (`from:"Ana López"`, `"weekly report"`).
//! - `OR` (in capitals, or `|`) matches either side: `from:ana OR from:bo`.
//!   It binds tighter than the implicit AND between terms, as in Gmail:
//!   `report from:ana OR from:bo` is `report (from:ana OR from:bo)`.
//!   `AND` may be written, and changes nothing.
//! - Parentheses group: `(from:ana OR from:bo) -is:read`,
//!   `-(category:social OR category:promotions)`. A field before them
//!   applies to each word inside: `from:(ana OR bo)`.
//!
//! With Local AI's search by meaning on (`semantic`), mail close in
//! meaning to the search's words counts as holding them
//! (`TextHits::add_similar`), as long as it matches the rest of the search.
//!
//! Matching ignores case. Anything not understood as a term (`http://x`,
//! `from:` with nothing after it) is searched for as written. A search
//! keeps its first `MAX_TERMS` terms, nested at most `MAX_DEPTH` deep;
//! parentheses deeper than that are read as text.
use super::categories::{Category, Sorter};
use super::mail_kinds::Kinds;
use super::model::{Account, Folder, Mail};
use chrono::TimeZone as _;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// The most terms a search keeps: past them, typing narrows nothing more
/// (and asks servers nothing longer).
const MAX_TERMS: usize = 128;
/// The deepest parentheses nest; deeper ones are read as text.
const MAX_DEPTH: usize = 16;
/// The most words the local full-text index is asked about one at a time
/// (`Search::look_up_text`): those in an `OR`, or excluded in a group.
const MAX_LOOKUPS: usize = 32;

#[derive(Clone, Debug, PartialEq, Eq)]
enum Field {
    /// Sender, address, subject or preview.
    Any,
    From,
    ReplyTo,
    To,
    Cc,
    /// Blind-copied recipients (only the sender's own copy names them).
    Bcc,
    Subject,
    /// The message's text: not its subject, people or attachments.
    Body,
    /// An attachment's file name (or its type, `pdf` for application/pdf).
    Filename,
    /// A label (IMAP keyword or Gmail label) on it.
    Label,
    Unread,
    Read,
    Starred,
    Unstarred,
    Attachment,
    /// Signed: S/MIME or OpenPGP.
    Signed,
    /// An S/MIME signature its server verified (RFC 9219).
    Verified,
    /// Past its Expires (RFC 10080), by this computer's clock.
    Expired,
    /// The kind of message its sender says it is (Message-Context, RFC
    /// 3458): `value`, as the header writes it.
    Context,
    /// A sign-in or verification code.
    Code,
    /// News of where a package is.
    Package,
    /// A receipt, or a refund's.
    Receipt,
    /// Received within the last `value` seconds.
    Newer,
    /// Received longer ago than `value` seconds.
    Older,
    /// Received before the time `value` (Unix seconds): a day's start.
    Before,
    /// Received at the time `value` (Unix seconds) or later.
    After,
    /// Put in its folder before the time `value` (Unix seconds): its save
    /// date (SAVEDATE, RFC 8514), else when it arrived.
    SavedBefore,
    /// Put in its folder at the time `value` (Unix seconds) or later.
    SavedAfter,
    /// Bigger than `value` bytes.
    Larger,
    /// Smaller than `value` bytes.
    Smaller,
    /// In the server's conversation `value` (as `Mail::thread_id` keeps
    /// it: "oid:…" or "gm:…"), case kept.
    Thread,
    /// Sorted into an inbox category (`value` is its key).
    Category,
    /// In a folder (or under a label) named `value`.
    Folder,
    /// Of an account: its address, name or nickname has `value` in it.
    Account,
}

impl Field {
    /// Whether it is a kind of mail worked out from the cache
    /// (`Store::mail_kinds`), which a server's search can't tell.
    fn kind(&self) -> bool {
        matches!(self, Self::Code | Self::Package | Self::Receipt)
    }
    /// Whether only this computer can tell (the kinds of mail, inbox
    /// categories, the folder and account it is listed under), or the
    /// server's own verdict needs checking on what a search found
    /// (`is:verified`: one that can't verify finds signed mail): checked
    /// here on what a server's search finds.
    fn local(&self) -> bool {
        self.kind()
            || matches!(
                self,
                Self::Category | Self::Verified | Self::Expired | Self::Folder | Self::Account
            )
    }
    /// Whether a message listed from a server may tell whether it matches:
    /// not its words (only the preview is here), nor a signature no server
    /// said anything about. Its text and files' names, only where they came
    /// with it (`told`).
    fn checkable(&self) -> bool {
        !matches!(self, Self::Any | Self::Signed)
    }
    /// Whether `m` itself tells whether it matches: its text (`body:`) and
    /// its files' names (`filename:`) only once it was read beyond its
    /// headers, as a listing doesn't have them.
    fn told(&self, m: &Mail) -> bool {
        match self {
            Self::Body => m.body.is_some(),
            Self::Filename => m.body.is_some() || m.html.is_some() || !m.attachments().is_empty(),
            _ => true,
        }
    }
    /// Whether what a message list keeps of every message, without its
    /// row, tells: its marks, date, size, folder, labels and account
    /// (`Search::matches_listed`).
    fn listed(&self) -> bool {
        matches!(
            self,
            Self::Unread
                | Self::Read
                | Self::Starred
                | Self::Unstarred
                | Self::Attachment
                | Self::Newer
                | Self::Older
                | Self::After
                | Self::Before
                | Self::SavedAfter
                | Self::SavedBefore
                | Self::Larger
                | Self::Smaller
                | Self::Folder
                | Self::Label
                | Self::Account
        )
    }
    /// Whether it looks for its value in a field of the message that its
    /// stored JSON holds as it is (`Term::absent_from_json`).
    fn in_json(&self) -> bool {
        matches!(
            self,
            Self::Any
                | Self::From
                | Self::ReplyTo
                | Self::To
                | Self::Cc
                | Self::Bcc
                | Self::Subject
                | Self::Body
                | Self::Filename
        )
    }
    /// Whether it asks of a message's contents, which mail downloaded only
    /// in part (its headers and preview) doesn't have here: words, its
    /// text, its files' names. Asked of the servers for such mail
    /// (`Search::text_query`).
    fn contents(&self) -> bool {
        matches!(self, Self::Any | Self::Body | Self::Filename)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Term {
    field: Field,
    /// Lowercase (but `thread:`'s); empty for flag terms (`is:`, `has:`);
    /// a number for times and sizes.
    value: String,
    /// Typed in quotes: a phrase, written in quotes again for a server
    /// (`"from:x"` stays words, not an operator).
    phrase: bool,
}

impl Term {
    fn new(field: Field, value: impl Into<String>) -> Self {
        Self {
            field,
            value: value.into(),
            phrase: false,
        }
    }
    /// The value as a number (times, sizes); 0 if it isn't one.
    fn number(&self) -> i64 {
        self.value.parse().unwrap_or(0)
    }
}

/// A search, as a tree: terms, joined by AND and OR, and negated.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Node {
    Term(Term),
    Not(Box<Node>),
    /// All of them (none: everything matches).
    And(Vec<Node>),
    /// Any of them (never empty).
    Or(Vec<Node>),
}

impl Default for Node {
    fn default() -> Self {
        Self::And(Vec::new())
    }
}

impl Node {
    fn not(node: Node) -> Node {
        match node {
            Node::Not(inner) => *inner,
            other => Node::Not(Box::new(other)),
        }
    }
    /// All of `nodes`, nested ANDs flattened; one alone is itself.
    fn and(nodes: Vec<Node>) -> Option<Node> {
        let mut flat = Vec::with_capacity(nodes.len());
        for n in nodes {
            match n {
                Node::And(inner) => flat.extend(inner),
                other => flat.push(other),
            }
        }
        match flat.len() {
            0 => None,
            1 => flat.pop(),
            _ => Some(Node::And(flat)),
        }
    }
    /// Any of `nodes`, nested ORs flattened; one alone is itself.
    fn or(nodes: Vec<Node>) -> Option<Node> {
        let mut flat = Vec::with_capacity(nodes.len());
        for n in nodes {
            match n {
                Node::Or(inner) => flat.extend(inner),
                other => flat.push(other),
            }
        }
        match flat.len() {
            0 => None,
            1 => flat.pop(),
            _ => Some(Node::Or(flat)),
        }
    }
    fn any_term(&self, f: &dyn Fn(&Term) -> bool) -> bool {
        match self {
            Node::Term(t) => f(t),
            Node::Not(n) => n.any_term(f),
            Node::And(ns) | Node::Or(ns) => ns.iter().any(|n| n.any_term(f)),
        }
    }
}

/// An account as `account:` finds it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct AccountKey {
    id: String,
    /// Its address, name and nickname, lowercase.
    names: Vec<String>,
}

/// A parsed search. The empty search matches everything.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Search {
    root: Node,
    /// Which mail is code mail, a package update or a receipt, as worked
    /// out from the cache; without it (or for mail not looked at), its
    /// subject, preview and sender decide.
    kinds: Option<Arc<Kinds>>,
    /// How the inbox is sorted into categories, for `category:`; without
    /// it, as it is sorted at first.
    sorter: Option<Arc<Sorter>>,
    /// The accounts `account:` picks among; without them, it names an
    /// account by its id.
    accounts: Option<Arc<[AccountKey]>>,
}

/// The fields the search understands, for hints: (operator, what it finds).
pub const OPERATORS: &[(&str, &str)] = &[
    ("from:", "Sender name or address"),
    ("reply-to:", "Where replies go"),
    ("to:", "Recipients, copied too"),
    ("bcc:", "Blind-copied recipients of your own mail"),
    ("subject:", "Subject"),
    ("body:", "Words in the message's text"),
    ("filename:", "Attachment file name or type (pdf)"),
    ("label:", "Mail with a label"),
    ("is:unread", "Unread mail"),
    ("is:starred", "Starred mail"),
    ("has:attachment", "Mail with attachments"),
    ("is:signed", "Signed mail"),
    ("is:verified", "Signatures your server verified"),
    ("is:expired", "Mail past the date its sender gave"),
    ("has:otp", "Sign-in and verification codes"),
    ("has:package-update", "News of where a package is"),
    ("has:receipt", "Receipts and refunds"),
    ("has:voice-message", "Voice mail, as its sender marked it"),
    ("has:fax", "Faxes, as their sender marked them"),
    ("category:", "An inbox category (primary, social…)"),
    ("folder:", "Mail in a folder (sent, trash, Projects…)"),
    ("account:", "Mail of an account, by address or name"),
    ("newer:", "Received within a time (7d, 2w, 3m, 1y)"),
    ("older:", "Received longer ago (7d, 2w, 3m, 1y)"),
    ("after:", "Received on or after a date (2026-03-01)"),
    ("before:", "Received before a date (2026-04-01)"),
    (
        "saved-after:",
        "Put in its folder on or after a date (2026-03-01)",
    ),
    (
        "saved-before:",
        "Put in its folder before a date (2026-04-01)",
    ),
    ("larger:", "Bigger than a size (5M, 200K)"),
    ("smaller:", "Smaller than a size (5M, 200K)"),
];
/// What a server's search can do beyond IMAP4rev1's, for `imap_criteria`.
#[derive(Clone, Copy, Debug, Default)]
pub struct ImapSearch {
    /// WITHIN (RFC 5032): YOUNGER and OLDER, in seconds, by the server's
    /// clock; otherwise SINCE and BEFORE by date.
    pub within: bool,
    /// SEARCH=FUZZY (RFC 6203): words match approximately (typos, word
    /// forms), as people expect of a search box.
    pub fuzzy: bool,
    /// OBJECTID (RFC 8474 §6): THREADID is a search key.
    pub objectid: bool,
    /// Gmail's X-GM-EXT-1: X-GM-THRID is a search key.
    pub gmail: bool,
    /// SAVEDATE (RFC 8514 §4): SAVEDBEFORE and SAVEDSINCE are search keys.
    pub savedate: bool,
}

/// The language a server is asked in, for what it can't be asked to be
/// checked on what it found (`Search::keeps`).
#[derive(Clone, Copy, Debug)]
pub enum Dialect {
    /// IMAP SEARCH criteria (`Search::imap_criteria_with`).
    Imap(ImapSearch),
    /// JMAP filter conditions (`Search::jmap_conditions`).
    Jmap,
    /// Gmail's search box (`Search::gmail_raw`), over IMAP or its API.
    Gmail,
    /// Microsoft's KQL (`Search::kql`): Graph's `$search`, EWS's AQS.
    Kql,
    /// The search's own words and phrases alone (`Search::text_query`),
    /// for a server asked about mail whose text isn't here.
    Words,
}

impl Dialect {
    /// Whether the server is asked for `t` (exactly, or for more of it
    /// that is narrowed down here). What it is asked more widely for than
    /// it can check (an attachment's name over IMAP and JMAP, the text in
    /// Gmail) isn't: that is checked here where the message tells it.
    fn expresses(self, t: &Term) -> bool {
        use Field::*;
        match self {
            Dialect::Imap(can) => match t.field {
                Category | Folder | Account | Filename => false,
                Thread => thread_criterion(&t.value, can).is_some(),
                SavedBefore | SavedAfter => can.savedate,
                _ => true,
            },
            // JMAP keeps no save date (`receivedAt` is when it arrived).
            Dialect::Jmap => !matches!(
                t.field,
                Thread | Category | Folder | Account | Filename | SavedBefore | SavedAfter
            ),
            Dialect::Gmail => matches!(
                t.field,
                Any | From
                    | To
                    | Cc
                    | Bcc
                    | Subject
                    | Filename
                    | Label
                    | Unread
                    | Read
                    | Starred
                    | Unstarred
                    | Attachment
                    | Newer
                    | Older
                    | Before
                    | After
                    | Larger
                    | Smaller
            ),
            Dialect::Kql => matches!(
                t.field,
                Any | From | To | Cc | Bcc | Subject | Body | Filename
            ),
            Dialect::Words => t.field.contents(),
        }
    }
}

/// A length of time such as `7d`, `2w`, `3m`, `1y` (or `7`, days), in
/// seconds.
fn age(text: &str) -> Option<i64> {
    let text = text.trim();
    let (number, unit) = match text.find(|c: char| !c.is_ascii_digit()) {
        Some(i) => (&text[..i], &text[i..]),
        None => (text, "d"),
    };
    let n: i64 = number.parse().ok().filter(|n| *n > 0 && *n < 100_000)?;
    let day = 86_400;
    Some(
        n * match unit {
            "h" => 3600,
            "d" => day,
            "w" => 7 * day,
            "m" => 30 * day,
            "y" => 365 * day,
            _ => return None,
        },
    )
}

/// A size such as `5M`, `200k`, `1.5mb` or `1000` (bytes), in bytes, at
/// most `u32::MAX` (a message's size is kept in 32 bits, as IMAP's is).
fn bytes(text: &str) -> Option<i64> {
    let text = text.trim();
    let split = text
        .find(|c: char| !(c.is_ascii_digit() || c == '.'))
        .unwrap_or(text.len());
    let (number, unit) = (&text[..split], text[split..].trim().to_ascii_lowercase());
    if number.is_empty() || number.len() > 20 {
        return None;
    }
    let n: f64 = number.parse().ok().filter(|n: &f64| n.is_finite())?;
    let unit: f64 = match unit.as_str() {
        "" | "b" => 1.,
        "k" | "kb" | "kib" => 1024.,
        "m" | "mb" | "mib" => 1024. * 1024.,
        "g" | "gb" | "gib" => 1024. * 1024. * 1024.,
        _ => return None,
    };
    Some((n * unit).round().clamp(0., f64::from(u32::MAX)) as i64)
}

/// The days a date names: its first, and the first after it. `2026-03-05`
/// (or with `/` or `.`) is a day, `2026-03` a month, `2026` a year;
/// `today` and `yesterday` are what they say, here.
fn days(text: &str) -> Option<(chrono::NaiveDate, chrono::NaiveDate)> {
    use chrono::{Datelike as _, Days, Months, NaiveDate};
    let text = text.trim();
    let today = chrono::Local::now().date_naive();
    let one = |d: NaiveDate| Some((d, d.checked_add_days(Days::new(1))?));
    match text {
        "today" => return one(today),
        "yesterday" => return one(today.checked_sub_days(Days::new(1))?),
        _ => {}
    }
    let parts: Vec<&str> = text.split(['-', '/', '.']).collect();
    let number = |s: &str, len: std::ops::RangeInclusive<usize>| -> Option<u32> {
        (len.contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit()))
            .then(|| s.parse().ok())
            .flatten()
    };
    let year = number(parts.first()?, 4..=4).filter(|y| (1970..=9999).contains(y))? as i32;
    match parts[1..] {
        [] => {
            let start = NaiveDate::from_ymd_opt(year, 1, 1)?;
            Some((start, start.with_year(year + 1)?))
        }
        [month] => {
            let start = NaiveDate::from_ymd_opt(year, number(month, 1..=2)?, 1)?;
            Some((start, start.checked_add_months(Months::new(1))?))
        }
        [month, day] => one(NaiveDate::from_ymd_opt(
            year,
            number(month, 1..=2)?,
            number(day, 1..=2)?,
        )?),
        _ => None,
    }
}

/// When `day` begins here, in Unix seconds (where a clock change skips
/// midnight, the day's first moment).
fn day_start(day: chrono::NaiveDate) -> i64 {
    let midnight = day.and_time(chrono::NaiveTime::MIN);
    chrono::Local
        .from_local_datetime(&midnight)
        .earliest()
        .map(|t| t.timestamp())
        .unwrap_or_else(|| midnight.and_utc().timestamp())
}

/// IMAP's date (`7-Nov-2026`) of the moment `at` (Unix seconds), here.
fn imap_day(at: i64) -> String {
    chrono::Local
        .timestamp_opt(at, 0)
        .earliest()
        .map(|t| t.date_naive())
        .unwrap_or_default()
        .format("%-d-%b-%Y")
        .to_string()
}

/// IMAP's date (`7-Nov-2026`) of `seconds` ago.
fn imap_date(seconds_ago: i64) -> String {
    let t = chrono::Utc::now() - chrono::Duration::seconds(seconds_ago);
    t.format("%-d-%b-%Y").to_string()
}

/// RFC 3339 in UTC (JMAP's UTCDate) of the moment `at` (Unix seconds).
fn utc_date(at: i64) -> String {
    chrono::DateTime::from_timestamp(at, 0)
        .unwrap_or_default()
        .format("%Y-%m-%dT%H:%M:%SZ")
        .to_string()
}

/// The moment `seconds` ago, in Unix seconds.
fn ago(seconds: i64) -> i64 {
    chrono::Utc::now().timestamp().saturating_sub(seconds)
}

impl Search {
    pub fn parse(query: &str) -> Self {
        let tokens = tokens(query);
        let mut parser = Parser {
            tokens: &tokens,
            at: 0,
            terms: 0,
        };
        let mut parts = Vec::new();
        while parser.at < tokens.len() {
            if let Some(node) = parser.or(None, 0) {
                parts.push(node);
            }
            // A closing parenthesis with nothing open (tokens never make
            // one; kept safe all the same).
            if matches!(parser.tokens.get(parser.at), Some(Token::Close)) {
                parser.at += 1;
            }
        }
        Self {
            root: Node::and(parts).unwrap_or_default(),
            ..Self::default()
        }
    }
    /// The search, telling code mail, package updates and receipts by
    /// `kinds`.
    pub fn with_kinds(mut self, kinds: Option<Arc<Kinds>>) -> Self {
        self.kinds = kinds;
        self
    }
    /// Whether it asks for code mail, package updates or receipts, which
    /// are worked out from the cache (`Store::mail_kinds`).
    pub fn wants_kinds(&self) -> bool {
        self.root.any_term(&|t| t.field.kind())
    }
    /// Whether a server conversation is asked for (`thread:`), which
    /// only IMAP's THREADID or X-GM-THRID finds on the server.
    pub fn wants_thread(&self) -> bool {
        self.root.any_term(&|t| t.field == Field::Thread)
    }
    /// The search, telling inbox categories by `sorter`.
    pub fn with_sorter(mut self, sorter: Option<Arc<Sorter>>) -> Self {
        self.sorter = sorter;
        self
    }
    /// Whether it asks for an inbox category (`category:`).
    pub fn wants_categories(&self) -> bool {
        self.root.any_term(&|t| t.field == Field::Category)
    }
    /// The search, telling `account:` which account is which.
    pub fn with_accounts(mut self, accounts: &[Account]) -> Self {
        self.accounts = Some(
            accounts
                .iter()
                .map(|a| AccountKey {
                    id: a.id.clone(),
                    names: [&a.email, &a.name, &a.nickname, &a.id]
                        .into_iter()
                        .filter(|n| !n.is_empty())
                        .map(|n| n.to_lowercase())
                        .collect(),
                })
                .collect(),
        );
        self
    }
    /// Whether mail of the account `a` could match: its server is worth
    /// asking (`account:` may rule the account out).
    pub fn may_match_account(&self, a: &Account) -> bool {
        if !self.root.any_term(&|t| t.field == Field::Account) {
            return true;
        }
        let search = match &self.accounts {
            Some(_) => std::borrow::Cow::Borrowed(self),
            None => std::borrow::Cow::Owned(self.clone().with_accounts(std::slice::from_ref(a))),
        };
        let probe = Mail {
            account: a.id.as_str().into(),
            ..Mail::default()
        };
        search.eval(&search.root, &probe, &|t| t.field == Field::Account) != Some(false)
    }
    pub fn matches(&self, m: &Mail) -> bool {
        self.test(&self.root, m)
    }
    /// Whether `m` matches, words and phrases found in its text by the
    /// local full-text index (or by a server, for mail not downloaded)
    /// counting as well as those its preview shows: `hits`, from
    /// `look_up_text`. Words in an `OR` or a group count too, as do
    /// `body:` terms found in its text.
    pub fn matches_with_text(&self, m: &Mail, hits: Option<&TextHits>) -> bool {
        let Some(hits) = hits else {
            return self.matches(m);
        };
        if (hits.whole.contains(&m.id) || hits.similar.contains(&m.id))
            && self.matches_besides_text(m)
        {
            return true;
        }
        self.test_by(&self.root, &|t| {
            t.matches(m, self)
                || match t.field {
                    Field::Any => hits.holds(&t.value, &m.id),
                    Field::Body => hits.in_text(&t.value, &m.id),
                    _ => false,
                }
        })
    }
    /// Whether `m` matches, its words looked for in its text too, where
    /// the row has it: for mail whose server can't search what it says
    /// (Tuta's, end-to-end encrypted), decrypted here to be searched.
    pub fn matches_in_text(&self, m: &Mail) -> bool {
        let Some(body) = m.body.as_deref() else {
            return self.matches(m);
        };
        self.test_by(&self.root, &|t| {
            t.matches(m, self) || (t.field == Field::Any && holds_text(body, &t.value))
        })
    }
    /// Whether `m` matches `node`, everything known.
    fn test(&self, node: &Node, m: &Mail) -> bool {
        self.test_by(node, &|t| t.matches(m, self))
    }
    /// Whether `node` holds, each term's answer given by `leaf`.
    fn test_by(&self, node: &Node, leaf: &dyn Fn(&Term) -> bool) -> bool {
        match node {
            Node::Term(t) => leaf(t),
            Node::Not(n) => !self.test_by(n, leaf),
            Node::And(ns) => ns.iter().all(|n| self.test_by(n, leaf)),
            Node::Or(ns) => ns.iter().any(|n| self.test_by(n, leaf)),
        }
    }
    /// Words and phrases looked up one at a time in the local full-text
    /// index: those searched for anywhere but not by all of the search
    /// (in an `OR`, or excluded within a group), each once, at most
    /// `MAX_LOOKUPS`.
    fn other_words(&self) -> Vec<String> {
        fn walk(node: &Node, top: &[String], out: &mut Vec<String>) {
            match node {
                Node::Term(t) => {
                    if t.field == Field::Any
                        && !t.value.is_empty()
                        && !top.contains(&t.value)
                        && !out.contains(&t.value)
                        && out.len() < MAX_LOOKUPS
                    {
                        out.push(t.value.clone());
                    }
                }
                Node::Not(n) => walk(n, top, out),
                Node::And(ns) | Node::Or(ns) => ns.iter().for_each(|n| walk(n, top, out)),
            }
        }
        let (with, without) = self.text_terms();
        let top: Vec<String> = with.into_iter().chain(without).collect();
        let mut out = Vec::new();
        for n in self
            .conjuncts()
            .iter()
            .filter(|n| Self::text_conjunct(n).is_none())
        {
            walk(n, &top, &mut out);
        }
        out
    }
    /// What `body:` terms look for, each once, for the local full-text
    /// index's text: those of two letters or more (one finds most of the
    /// mail; its preview decides instead), at most `budget`.
    fn body_words(&self, budget: usize) -> Vec<String> {
        fn walk(node: &Node, budget: usize, out: &mut Vec<String>) {
            match node {
                Node::Term(t) => {
                    if t.field == Field::Body
                        && t.value.chars().filter(|c| c.is_alphanumeric()).count() >= 2
                        && !out.contains(&t.value)
                        && out.len() < budget
                    {
                        out.push(t.value.clone());
                    }
                }
                Node::Not(n) => walk(n, budget, out),
                Node::And(ns) | Node::Or(ns) => ns.iter().for_each(|n| walk(n, budget, out)),
            }
        }
        let mut out = Vec::new();
        walk(&self.root, budget, &mut out);
        out
    }
    /// Whether it looks at what mail says, rather than only who wrote it,
    /// to whom, when, where it is and its marks: words (matched in the
    /// preview and the text), `body:`, attachments' names, and the kinds of
    /// mail worked out from the text (`is:code`, `is:package`,
    /// `is:receipt`). What programs given only messages' metadata can't ask
    /// (`automation::Scope::ReadMetadata`), since whether a message matched
    /// would tell them what it says.
    pub fn reads_contents(&self) -> bool {
        self.root.any_term(&|t| {
            matches!(t.field, Field::Any | Field::Body | Field::Filename) || t.field.kind()
        })
    }
    /// Whether the local full-text index is worth asking: some word to
    /// look up, two letters or more with those all of the search needs,
    /// or a message's text or files' names asked for (which servers are
    /// asked for too, for mail whose contents aren't here).
    pub fn wants_text_lookup(&self) -> bool {
        let with = self.text_terms().0;
        let base = letters(&with);
        base >= 2
            || self
                .other_words()
                .iter()
                .any(|w| base + w.chars().count() >= 2)
            || self
                .root
                .any_term(&|t| matches!(t.field, Field::Body | Field::Filename))
    }
    /// Asks the local full-text index (`look`: the words a message must
    /// hold, and those it mustn't, to the ids of those that do) about the
    /// search's words: once for those all of the search needs, and once
    /// more for each other word (`other_words`) together with them. Then
    /// `body` (a phrase to the ids of messages whose text holds it) about
    /// each `body:` term, at most `MAX_LOOKUPS` lookups in all.
    pub fn look_up_text(
        &self,
        look: &mut TextLookup<'_>,
        body: &mut BodyLookup<'_>,
    ) -> anyhow::Result<TextHits> {
        let (with, without) = self.text_terms();
        let mut hits = TextHits::default();
        let others = self.other_words();
        for word in self.body_words(MAX_LOOKUPS.saturating_sub(others.len())) {
            let found = body(&word)?;
            hits.in_body.insert(word, found);
        }
        if letters(&with) >= 2 {
            hits.all.extend(look(&with, &without)?);
        }
        for word in others {
            let mut asked = with.clone();
            asked.push(word.clone());
            if letters(&asked) < 2 {
                continue;
            }
            let found: HashSet<String> = look(&asked, &without)?.into_iter().collect();
            // Each holds every word all of the search needs, too.
            hits.all.extend(found.iter().cloned());
            hits.by_word.insert(word, found);
        }
        hits.required = with;
        Ok(hits)
    }
    /// A folder all of the search's mail must be in (`folder:sent`,
    /// `in:Projects`, `in:anywhere` for All Mail): where to look for it,
    /// when the list shows another.
    pub fn required_folder(&self) -> Option<FolderName> {
        self.conjuncts().iter().find_map(|n| match n {
            Node::Term(t) if t.field == Field::Folder => Some(match standard_folder(&t.value) {
                Some(Some(folder)) => FolderName::Standard(folder),
                Some(None) => FolderName::Standard(Folder::All),
                None => FolderName::Named(t.value.clone()),
            }),
            _ => None,
        })
    }
    /// The server conversation the whole search is (`thread:…` alone, as
    /// `thread_query` writes it), case kept: its server can be asked for
    /// the conversation itself (`Backend::search_server`), rather than
    /// for every message narrowed down here.
    pub fn thread_only(&self) -> Option<&str> {
        match &self.root {
            Node::Term(t) if t.field == Field::Thread && !t.value.is_empty() => Some(&t.value),
            _ => None,
        }
    }
    /// The earliest a message all of the search needs could have come
    /// (`after:`, `newer:`, `on:`), in Unix seconds: a server asked for
    /// everything can be asked for mail since then.
    pub fn received_since(&self) -> Option<i64> {
        self.conjuncts()
            .iter()
            .flat_map(|n| match n {
                // `on:` is an AND of its own.
                Node::And(ns) => ns.iter().collect::<Vec<_>>(),
                other => vec![other],
            })
            .filter_map(|n| match n {
                Node::Term(t) if t.field == Field::After => Some(t.number()),
                Node::Term(t) if t.field == Field::Newer => Some(ago(t.number())),
                _ => None,
            })
            .max()
    }
    /// Whether a message matches, as far as what a message list keeps of
    /// every message tells (its marks, date, size, folder, labels and
    /// account): `None` where the rest of the search decides. `m` need
    /// hold only those. Words found by the full-text index or a server
    /// (`matches_with_text`) don't change the answer where there is one.
    pub fn matches_listed(&self, m: &Mail) -> Option<bool> {
        self.eval(&self.root, m, &|t| t.field.listed())
    }
    /// Whether a message whose stored JSON is `data` may match, before it's
    /// parsed: false only where the search can't hold without text that is
    /// nowhere in it (`Term::absent_from_json`). Words and `body:` found in
    /// its text by the full-text index, or by a server, aren't in its
    /// JSON: ask only of mail neither found.
    pub fn may_match_json(&self, data: &str) -> bool {
        self.eval_by(&self.root, &|t| t.absent_from_json(data).then_some(false)) != Some(false)
    }
    /// Whether `m` matches `node`, where only the terms `known` says can be
    /// told are: `None` where the rest decide.
    fn eval(&self, node: &Node, m: &Mail, known: &dyn Fn(&Term) -> bool) -> Option<bool> {
        self.eval_by(node, &|t| known(t).then(|| t.matches(m, self)))
    }
    /// Whether `node` holds, each term's answer given by `leaf` (`None`
    /// where unknown): `None` where the unknown ones decide.
    fn eval_by(&self, node: &Node, leaf: &dyn Fn(&Term) -> Option<bool>) -> Option<bool> {
        match node {
            Node::Term(t) => leaf(t),
            Node::Not(n) => self.eval_by(n, leaf).map(|b| !b),
            Node::And(ns) => {
                let mut unknown = false;
                for n in ns {
                    match self.eval_by(n, leaf) {
                        Some(false) => return Some(false),
                        None => unknown = true,
                        Some(true) => {}
                    }
                }
                (!unknown).then_some(true)
            }
            Node::Or(ns) => {
                let mut unknown = false;
                for n in ns {
                    match self.eval_by(n, leaf) {
                        Some(true) => return Some(true),
                        None => unknown = true,
                        Some(false) => {}
                    }
                }
                (!unknown).then_some(false)
            }
        }
    }
    /// What all of the search must hold: its top-level terms and groups.
    fn conjuncts(&self) -> &[Node] {
        match &self.root {
            Node::And(ns) => ns,
            other => std::slice::from_ref(other),
        }
    }
    /// A word or phrase searched for anywhere, all of the search needing
    /// it (or its absence): (the word, whether excluded).
    fn text_conjunct(node: &Node) -> Option<(&str, bool)> {
        match node {
            Node::Term(t) if t.field == Field::Any => Some((t.value.as_str(), false)),
            Node::Not(n) => match &**n {
                Node::Term(t) if t.field == Field::Any => Some((t.value.as_str(), true)),
                _ => None,
            },
            _ => None,
        }
    }
    /// The words and phrases searched for anywhere (not `field:` terms,
    /// nor those in an `OR`), for the local full-text index: those a
    /// message must hold, and those it mustn't (`-word`).
    pub fn text_terms(&self) -> (Vec<String>, Vec<String>) {
        let mut with = Vec::new();
        let mut without = Vec::new();
        for (word, negated) in self.conjuncts().iter().filter_map(Self::text_conjunct) {
            if negated {
                without.push(word.to_owned());
            } else {
                with.push(word.to_owned());
            }
        }
        (with, without)
    }
    /// The words and phrases all of the search needs, those a message's
    /// stored JSON writes as they are (JSON escapes quotes, backslashes and
    /// control characters): a message matches only if the full-text index
    /// found them in it, or its JSON holds each of them (`holds_text`),
    /// since a word matches anywhere in its subject, people and preview.
    /// What can be passed over unread when looking through every message.
    pub fn words_in_json(&self) -> Vec<String> {
        self.text_terms()
            .0
            .into_iter()
            .filter(|w| {
                !w.is_empty() && !w.chars().any(|c| matches!(c, '"' | '\\') || c.is_control())
            })
            .collect()
    }
    /// Whether `m` matches all of the search but its words and phrases
    /// (the parts of it made of nothing else, `text_query`): for mail a
    /// server found them in, whose text isn't here.
    pub fn matches_besides_text(&self, m: &Mail) -> bool {
        self.conjuncts()
            .iter()
            .filter(|n| !only_words(n))
            .all(|n| self.test(n, m))
    }
    /// The search's words and phrases alone, with their `OR`s, groups and
    /// `-` (the parts of the search made of nothing else), written as a
    /// query: what a server is asked for, for mail whose text isn't here
    /// to search. `body:` and `filename:` terms count as words: such mail's
    /// text and files' names aren't here either. Empty when it has none.
    pub fn text_query(&self) -> String {
        self.conjuncts()
            .iter()
            .filter(|n| only_words(n))
            .filter_map(|n| text_node(n, Dialect::Words, true))
            .map(|(p, _)| p)
            .collect::<Vec<_>>()
            .join(" ")
    }
    /// Whether a message is the kinds of mail asked for (`has:otp`,
    /// `has:package-update`, `has:receipt`), in the categories, folders
    /// and accounts asked for: what a server's search can't tell, checked
    /// on what it found. The rest is taken as the server found it.
    pub fn matches_kinds(&self, m: &Mail) -> bool {
        self.eval(&self.root, m, &|t| t.field.local()) != Some(false)
    }
    /// Whether a message a server found in `dialect` matches what the
    /// server wasn't asked (and what only this computer tells,
    /// `matches_kinds`), as far as the message shows: the rest is taken as
    /// the server found it.
    pub fn keeps(&self, m: &Mail, dialect: Dialect) -> bool {
        self.eval(&self.root, m, &|t| {
            self.checked_here(t, dialect) && t.field.told(m)
        }) != Some(false)
    }
    /// Whether `keeps` may leave out some of what a server asked in
    /// `dialect` finds: then more of it is worth looking through.
    pub fn narrows(&self, dialect: Dialect) -> bool {
        self.root.any_term(&|t| self.checked_here(t, dialect))
    }
    /// Whether `t` is checked here on what a server asked in `dialect`
    /// found: what only this computer tells, or what the server wasn't
    /// asked, where the message shows it.
    fn checked_here(&self, t: &Term, dialect: Dialect) -> bool {
        t.field.checkable()
            && (t.field != Field::Account || self.accounts.is_some())
            && (t.field.local() || !dialect.expresses(t))
    }
    /// The search as IMAP SEARCH criteria, for asking the server to search
    /// the whole mailbox. `string` makes a search string (quoted, or a
    /// literal for text the session can't quote). Words search the whole
    /// message (TEXT), as server-side search does.
    #[cfg(test)]
    pub fn imap_criteria(
        &self,
        string: &dyn Fn(&str) -> anyhow::Result<String>,
    ) -> anyhow::Result<String> {
        self.imap_criteria_with(string, ImapSearch::default())
    }
    /// As `imap_criteria`, with what the server can do beyond IMAP4rev1.
    /// What the server can't be asked (`Dialect::expresses`) is left out:
    /// it finds more, narrowed down here (`keeps`).
    pub fn imap_criteria_with(
        &self,
        string: &dyn Fn(&str) -> anyhow::Result<String>,
        can: ImapSearch,
    ) -> anyhow::Result<String> {
        let parts = self
            .conjuncts()
            .iter()
            .map(|n| imap_node(n, string, can))
            .collect::<anyhow::Result<Vec<_>>>()?;
        let parts: Vec<String> = parts.into_iter().flatten().map(|(p, _)| p).collect();
        Ok(if parts.is_empty() {
            "ALL".into()
        } else {
            parts.join(" ")
        })
    }
    /// The search as JMAP filter conditions (RFC 8621 §4.4.1), all of which
    /// a message must match. Words search the whole message (`text`).
    /// `smime_verify`: the server verifies S/MIME signatures and filters
    /// by them (RFC 9219 §4.2). What JMAP can't ask is left out, as for
    /// `imap_criteria_with`.
    pub fn jmap_conditions(&self, smime_verify: bool) -> Vec<serde_json::Value> {
        self.conjuncts()
            .iter()
            .filter_map(|n| jmap_node(n, smime_verify))
            .map(|(c, _)| c)
            .collect()
    }
    /// The search in Gmail's own search syntax (X-GM-RAW, or the API's
    /// `q`), what Gmail can't be asked left out (`keeps` narrows it down);
    /// `None` when that is everything. Words that aren't terms here
    /// (`is:important`, `has:drive`) go as written, for Gmail to read.
    pub fn gmail_raw(&self) -> Option<String> {
        let parts: Vec<String> = self
            .conjuncts()
            .iter()
            .filter_map(|n| text_node(n, Dialect::Gmail, true))
            .map(|(p, _)| p)
            .collect();
        (!parts.is_empty()).then(|| parts.join(" "))
    }
    /// The search in KQL, as Microsoft Graph's `$search` and Exchange's
    /// AQS read it; what they can't be asked left out, as for `gmail_raw`.
    pub fn kql(&self) -> Option<String> {
        let parts: Vec<String> = self
            .conjuncts()
            .iter()
            .filter_map(|n| text_node(n, Dialect::Kql, true))
            .map(|(p, _)| p)
            .collect();
        (!parts.is_empty()).then(|| parts.join(" AND "))
    }
}

/// How many letters `words` have between them.
fn letters(words: &[String]) -> usize {
    words.iter().map(|w| w.chars().count()).sum()
}

/// Whether `node` is made of words and phrases alone (no `field:` but
/// `body:` and `filename:`, which ask of the contents as words do).
fn only_words(node: &Node) -> bool {
    match node {
        Node::Term(t) => t.field.contents() && !t.value.is_empty(),
        Node::Not(n) => only_words(n),
        Node::And(ns) | Node::Or(ns) => ns.iter().all(only_words),
    }
}

/// Asks the local full-text index for the ids of messages whose text holds
/// every one of the first words and none of the second.
pub type TextLookup<'a> = dyn FnMut(&[String], &[String]) -> anyhow::Result<Vec<String>> + 'a;

/// Asks the local full-text index for the ids of messages whose text (not
/// their subjects, people or attachments) holds a phrase.
pub type BodyLookup<'a> = dyn FnMut(&str) -> anyhow::Result<HashSet<String>> + 'a;

/// What the local full-text index found for a search's words
/// (`Search::look_up_text`), and what servers found for them
/// (`add_found`), for `Search::matches_with_text`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TextHits {
    /// The words all of the search needs (`Search::text_terms`).
    required: Vec<String>,
    /// Messages whose text holds all of `required` (and none of what all
    /// of it excludes).
    all: HashSet<String>,
    /// For each other word, messages whose text holds it as well.
    by_word: HashMap<String, HashSet<String>>,
    /// For each `body:` term, messages whose text (alone) holds it.
    in_body: HashMap<String, HashSet<String>>,
    /// Messages a server found for the search's words (`text_query`).
    whole: HashSet<String>,
    /// Messages close in meaning to the search's words (`semantic`).
    similar: HashSet<String>,
}

impl TextHits {
    /// Whether the text of message `id` was found to hold `word`.
    fn holds(&self, word: &str, id: &str) -> bool {
        match self.by_word.get(word) {
            Some(ids) => ids.contains(id),
            None => self.required.iter().any(|w| w == word) && self.all.contains(id),
        }
    }
    /// Whether the text of message `id` (not its subject or people) was
    /// found to hold what `body:` asked for.
    fn in_text(&self, phrase: &str, id: &str) -> bool {
        self.in_body.get(phrase).is_some_and(|ids| ids.contains(id))
    }
    /// The only messages that can match, where the search needs words of
    /// its own (looked up, two letters or more): those whose text holds
    /// them all, and those close in meaning to them. `None` where it needs
    /// none, and any message may match.
    pub fn candidates(&self) -> Option<HashSet<String>> {
        (letters(&self.required) >= 2 && self.whole.is_empty())
            .then(|| self.all.union(&self.similar).cloned().collect())
    }
    /// Whether anything of the search was found for message `id`: by the
    /// index (any word, a `body:` phrase), a server, or meaning. Such a
    /// message may match whatever its stored JSON holds (`words_in_json`).
    pub fn mentions(&self, id: &str) -> bool {
        self.all.contains(id)
            || self.whole.contains(id)
            || self.similar.contains(id)
            || self.by_word.values().any(|ids| ids.contains(id))
            || self.in_body.values().any(|ids| ids.contains(id))
    }
    /// Messages a server found for the search's words (`text_query`).
    pub fn add_found(&mut self, ids: impl IntoIterator<Item = String>) {
        self.whole.extend(ids);
    }
    /// Messages close in meaning to the search's words (`semantic::search`):
    /// they match as those a server found do, the rest of the search
    /// deciding.
    pub fn add_similar(&mut self, ids: impl IntoIterator<Item = String>) {
        self.similar.extend(ids);
    }
    /// The messages found by meaning, where the words alone didn't find
    /// them, for the search's note.
    pub fn similar_only(&self) -> usize {
        self.similar
            .iter()
            .filter(|id| !self.all.contains(*id) && !self.whole.contains(*id))
            .count()
    }
    /// What `earlier` found as well (the index is looked in again as more
    /// of it is filled in; what was found stays).
    pub fn merge(&mut self, earlier: &TextHits) {
        if self.required.is_empty() {
            self.required = earlier.required.clone();
        }
        self.all.extend(earlier.all.iter().cloned());
        self.whole.extend(earlier.whole.iter().cloned());
        self.similar.extend(earlier.similar.iter().cloned());
        for (word, ids) in &earlier.by_word {
            self.by_word
                .entry(word.clone())
                .or_default()
                .extend(ids.iter().cloned());
        }
        for (phrase, ids) in &earlier.in_body {
            self.in_body
                .entry(phrase.clone())
                .or_default()
                .extend(ids.iter().cloned());
        }
    }
}

/// A folder a search names (`Search::required_folder`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FolderName {
    /// A standard folder (`Folder::All` for `in:anywhere`).
    Standard(Folder),
    /// A server folder or label, by its name or its last part, lowercase.
    Named(String),
}

impl FolderName {
    /// Whether the server folder `remote` is the one named.
    pub fn names(&self, remote: &str) -> bool {
        match self {
            FolderName::Standard(_) => false,
            FolderName::Named(name) => folder_named(remote, name),
        }
    }
}

/// Whether the folder (or label) `name`, as a server names it, is `value`
/// (lowercase): its whole name or its last part, ignoring case.
fn folder_named(name: &str, value: &str) -> bool {
    let same = |name: &str| {
        let last = name.rsplit(['/', '.', '\\']).next().unwrap_or(name);
        if name.is_ascii() {
            name.eq_ignore_ascii_case(value) || last.eq_ignore_ascii_case(value)
        } else {
            name.to_lowercase() == value || last.to_lowercase() == value
        }
    };
    // Most names need no decoding (no `&`, RFC 3501 §5.1.3): compared
    // without a copy, for each message searched.
    if name.contains('&') {
        same(&crate::sync::transport::decode_name(name))
    } else {
        same(name)
    }
}

/// The longest server conversation id a `thread:` search is written for.
const MAX_THREAD_ID: usize = 512;

/// The search for the server conversation `thread` (as `Mail::thread_id`
/// keeps it), which `Search::thread_only` reads back: `None` for an id
/// a search can't hold as one word (spaces, quotes, parentheses, control
/// characters), or IMAP THREAD's ("t:…"), which only this computer knows.
pub fn thread_query(thread: &str) -> Option<String> {
    let usable = !thread.is_empty()
        && thread.len() <= MAX_THREAD_ID
        && !thread.starts_with("t:")
        && !thread.starts_with('-')
        && thread
            .chars()
            .all(|c| !c.is_whitespace() && !c.is_control() && !"\"()|".contains(c));
    usable.then(|| format!("thread:{thread}"))
}

/// `text` as one word of a query: in double quotes (any inside dropped)
/// where it has spaces, quotes, parentheses or `|`, or is empty.
fn quoted(text: &str) -> String {
    if text.is_empty() || text.contains(|c: char| c.is_whitespace() || "\"()|".contains(c)) {
        format!("\"{}\"", text.replace('"', ""))
    } else {
        text.to_owned()
    }
}

/// What a server is asked for a part of the search, and whether that
/// finds exactly its mail (`true`) or more of it, narrowed down here
/// (`false`): only what is exact may be negated, as the server would
/// otherwise leave out mail that matches.
type Asked<T> = (T, bool);

/// IMAP criteria for `node`: `None` where nothing can be asked (all mail,
/// narrowed down here). An OR with a side that can't be asked can't be
/// either (the server would miss that side's mail); nor can a negation of
/// what is asked more widely than it matches (a group with a side left
/// out, subjects for code mail, any attachment for a file's name).
fn imap_node(
    node: &Node,
    string: &dyn Fn(&str) -> anyhow::Result<String>,
    can: ImapSearch,
) -> anyhow::Result<Option<Asked<String>>> {
    Ok(match node {
        Node::Term(t) => imap_term(t, string, can)?,
        Node::Not(n) => match imap_node(n, string, can)? {
            Some((p, true)) => Some((format!("NOT ({p})"), true)),
            _ => None,
        },
        Node::And(ns) => {
            let mut parts = Vec::new();
            let mut exact = true;
            for n in ns {
                match imap_node(n, string, can)? {
                    Some((p, e)) => {
                        exact &= e;
                        parts.push(p);
                    }
                    // Left out: the rest finds more than all of it.
                    None => exact = false,
                }
            }
            match parts.len() {
                0 => None,
                1 => parts.pop().map(|p| (p, exact)),
                // A search key of its own: a parenthesized list.
                _ => Some((format!("({})", parts.join(" ")), exact)),
            }
        }
        Node::Or(ns) => {
            let mut parts = Vec::new();
            let mut exact = true;
            for n in ns {
                let Some((part, e)) = imap_node(n, string, can)? else {
                    return Ok(None);
                };
                exact &= e;
                parts.push(part);
            }
            // OR takes two keys; more nest (`OR a OR b c`).
            let mut out = parts.pop();
            while let Some(left) = parts.pop() {
                out = out.map(|right| format!("OR {left} {right}"));
            }
            out.map(|p| (p, exact))
        }
    })
}

/// When a message was put in its folder: its save date (SAVEDATE), else
/// when it arrived, as RFC 8514 §4 has servers answer without one.
fn saved_at(m: &Mail) -> i64 {
    match m.saved() {
        0 => m.date,
        saved => saved,
    }
}

/// IMAP criteria for one term; `None` where IMAP can't ask it.
fn imap_term(
    t: &Term,
    string: &dyn Fn(&str) -> anyhow::Result<String>,
    can: ImapSearch,
) -> anyhow::Result<Option<Asked<String>>> {
    let v = || string(&t.value);
    // WITHIN's interval is a positive nz-number (RFC 5032 §3).
    let seconds = || t.number().clamp(1, i64::from(u32::MAX));
    // IMAP's numbers are 32-bit (RFC 3501 §4.2).
    let size = || t.number().clamp(0, i64::from(u32::MAX));
    let wider = |p: String| Ok(Some((p, false)));
    Ok(Some((
        match t.field {
            // No server sorts mail, lists it under folders or accounts as
            // this computer does: what it finds is narrowed down here.
            Field::Category | Field::Folder | Field::Account => return Ok(None),
            // A server's own conversation: THREADID (RFC 8474 §6) or Gmail's
            // X-GM-THRID, where the id is that kind; elsewhere there is no
            // such key, and the term narrows nothing there.
            Field::Thread => return Ok(thread_criterion(&t.value, can).map(|p| (p, true))),
            Field::Any if can.fuzzy => format!("FUZZY (TEXT {})", v()?),
            Field::Any => format!("TEXT {}", v()?),
            Field::Body if can.fuzzy => format!("FUZZY (BODY {})", v()?),
            Field::Body => format!("BODY {}", v()?),
            Field::Newer if can.within => format!("YOUNGER {}", seconds()),
            Field::Older if can.within => format!("OLDER {}", seconds()),
            // By date: SINCE takes the whole day, BEFORE excludes it.
            Field::Newer => format!("SINCE {}", imap_date(seconds())),
            Field::Older => format!("BEFORE {}", imap_date(seconds())),
            Field::Before => format!("BEFORE {}", imap_day(t.number())),
            Field::After => format!("SINCE {}", imap_day(t.number())),
            // RFC 8514 §4: a mailbox that keeps no save dates answers by
            // INTERNALDATE, as `matches` does without one.
            Field::SavedBefore if can.savedate => format!("SAVEDBEFORE {}", imap_day(t.number())),
            Field::SavedAfter if can.savedate => format!("SAVEDSINCE {}", imap_day(t.number())),
            Field::SavedBefore | Field::SavedAfter => return Ok(None),
            Field::Larger => format!("LARGER {}", size()),
            Field::Smaller => format!("SMALLER {}", size()),
            Field::From => format!("FROM {}", v()?),
            Field::ReplyTo => format!("HEADER Reply-To {}", v()?),
            Field::To => format!("OR TO {} CC {}", v()?, v()?),
            Field::Cc => format!("CC {}", v()?),
            Field::Bcc => format!("BCC {}", v()?),
            Field::Subject => format!("SUBJECT {}", v()?),
            Field::Label => match crate::sync::transport::keyword(&t.value) {
                Ok(keyword) => format!("KEYWORD {keyword}"),
                // Not a keyword this server could have.
                Err(_) => return wider(format!("TEXT {}", v()?)),
            },
            Field::Unread => "UNSEEN".into(),
            Field::Read => "SEEN".into(),
            Field::Starred => "FLAGGED".into(),
            Field::Unstarred => "UNFLAGGED".into(),
            Field::Attachment => "HEADER Content-Type \"multipart/mixed\"".into(),
            // IMAP can't search files' names (RFC 9051 §6.4.4): mail that
            // may have files at all (multipart, or of a type other than
            // text), narrowed down here where the files are known.
            Field::Filename => {
                return wider(
                    "OR HEADER Content-Type \"multipart/\" NOT HEADER Content-Type \"text/\""
                        .into(),
                );
            }
            Field::Signed => {
                "OR HEADER Content-Type \"multipart/signed\" HEADER Content-Type \"signed-data\""
                    .into()
            }
            // No IMAP server verifies: signed mail, narrowed down to what a
            // server verified here (`matches_kinds`).
            Field::Verified => {
                return wider(
                    "OR HEADER Content-Type \"multipart/signed\" HEADER Content-Type \"signed-data\""
                        .into(),
                );
            }
            // Mail with the header; its date is compared here.
            Field::Expired => return wider("HEADER Expires \"\"".into()),
            Field::Context => format!("HEADER Message-Context {}", v()?),
            // Servers know no such thing: mail whose subject may be it,
            // narrowed down locally (`matches_kinds`).
            Field::Code => return wider(any_subject(CODE_SUBJECT_WORDS, string)?),
            Field::Package => return wider(any_subject(PACKAGE_SUBJECT_WORDS, string)?),
            Field::Receipt => return wider(any_subject(RECEIPT_SUBJECT_WORDS, string)?),
        },
        true,
    )))
}

/// A JMAP condition for `node`, as `imap_node`.
fn jmap_node(node: &Node, smime_verify: bool) -> Option<Asked<serde_json::Value>> {
    use serde_json::json;
    match node {
        Node::Term(t) => jmap_term(t, smime_verify),
        Node::Not(n) => match jmap_node(n, smime_verify)? {
            (c, true) => Some((json!({ "operator": "NOT", "conditions": [c] }), true)),
            _ => None,
        },
        Node::And(ns) => {
            let mut exact = true;
            let mut conditions = Vec::with_capacity(ns.len());
            for n in ns {
                match jmap_node(n, smime_verify) {
                    Some((c, e)) => {
                        exact &= e;
                        conditions.push(c);
                    }
                    None => exact = false,
                }
            }
            match conditions.len() {
                0 => None,
                1 => conditions.pop().map(|c| (c, exact)),
                _ => Some((
                    json!({ "operator": "AND", "conditions": conditions }),
                    exact,
                )),
            }
        }
        Node::Or(ns) => {
            let mut exact = true;
            let mut conditions = Vec::with_capacity(ns.len());
            for n in ns {
                let (c, e) = jmap_node(n, smime_verify)?;
                exact &= e;
                conditions.push(c);
            }
            Some((json!({ "operator": "OR", "conditions": conditions }), exact))
        }
    }
}

/// A JMAP condition for one term; `None` where JMAP can't ask it.
fn jmap_term(t: &Term, smime_verify: bool) -> Option<Asked<serde_json::Value>> {
    use serde_json::json;
    let v = &t.value;
    let wider = |c: serde_json::Value| Some((c, false));
    Some((
        match t.field {
            // JMAP's filter has no conversation (RFC 8621 §4.4.1), nor this
            // computer's categories, folders or accounts; those terms are
            // matched here, on what is found.
            Field::Thread | Field::Category | Field::Folder | Field::Account => return None,
            // Nor a save date: matched here too.
            Field::SavedBefore | Field::SavedAfter => return None,
            Field::Any => json!({ "text": v }),
            Field::Body => json!({ "body": v }),
            Field::From => json!({ "from": v }),
            Field::ReplyTo => json!({ "header": ["Reply-To", v] }),
            Field::To => json!({ "operator": "OR", "conditions": [{ "to": v }, { "cc": v }] }),
            Field::Cc => json!({ "cc": v }),
            Field::Bcc => json!({ "bcc": v }),
            Field::Subject => json!({ "subject": v }),
            Field::Label => json!({ "hasKeyword": v }),
            Field::Unread => json!({ "notKeyword": "$seen" }),
            Field::Read => json!({ "hasKeyword": "$seen" }),
            Field::Starred => json!({ "hasKeyword": "$flagged" }),
            Field::Unstarred => json!({ "notKeyword": "$flagged" }),
            Field::Attachment => json!({ "hasAttachment": true }),
            // RFC 8621 has no condition for a file's name: mail with
            // attachments, narrowed down here where they are known.
            Field::Filename => return wider(json!({ "hasAttachment": true })),
            // By the Content-Type: `hasSmime` also finds S/MIME mail that
            // isn't signed (RFC 9219 §4.2, "unknown").
            Field::Signed => signed_header(),
            Field::Verified if smime_verify => json!({ "hasVerifiedSmime": true }),
            // A server that doesn't verify: signed mail, narrowed down here
            // (`matches_kinds`), where nothing is.
            Field::Verified => return wider(signed_header()),
            // RFC 8621 §4.4.1: mail with the header; its date is compared here.
            Field::Expired => return wider(json!({ "header": ["Expires"] })),
            Field::Context => json!({ "header": ["Message-Context", v] }),
            Field::Newer => json!({ "after": utc_date(ago(t.number())) }),
            Field::Older => json!({ "before": utc_date(ago(t.number())) }),
            Field::After => json!({ "after": utc_date(t.number()) }),
            Field::Before => json!({ "before": utc_date(t.number()) }),
            // minSize is "at least", maxSize "less than" (RFC 8621 §4.4.1).
            Field::Larger => json!({ "minSize": t.number().saturating_add(1) }),
            Field::Smaller => json!({ "maxSize": t.number() }),
            Field::Code | Field::Package | Field::Receipt => {
                let words = match t.field {
                    Field::Code => CODE_SUBJECT_WORDS,
                    Field::Package => PACKAGE_SUBJECT_WORDS,
                    _ => RECEIPT_SUBJECT_WORDS,
                };
                let conditions: Vec<_> = words.iter().map(|w| json!({ "subject": w })).collect();
                return wider(json!({ "operator": "OR", "conditions": conditions }));
            }
        },
        true,
    ))
}

/// `node` in Gmail's or KQL's syntax (`dialect`), as `imap_node`.
/// `top`: a part of the whole search, which needs no parentheses.
fn text_node(node: &Node, dialect: Dialect, top: bool) -> Option<Asked<String>> {
    let kql = matches!(dialect, Dialect::Kql);
    match node {
        Node::Term(t) => text_term(t, dialect),
        Node::Not(n) => {
            let (inner, exact) = text_node(n, dialect, false)?;
            if !exact {
                return None;
            }
            let term = matches!(**n, Node::Term(_));
            // Groups (and `to:`'s OR) come in parentheses already; a word
            // may begin with one of its own.
            let grouped =
                inner.starts_with('(') && !matches!(&**n, Node::Term(t) if t.field == Field::Any);
            Some((
                if kql {
                    format!("NOT {inner}")
                } else if let Some(positive) = inner.strip_prefix('-').filter(|_| term) {
                    // `-is:starred` (is:unstarred) negated.
                    positive.to_owned()
                } else if term || grouped {
                    format!("-{inner}")
                } else {
                    format!("-({inner})")
                },
                true,
            ))
        }
        Node::And(ns) => {
            let mut exact = true;
            let mut parts = Vec::with_capacity(ns.len());
            for n in ns {
                match text_node(n, dialect, false) {
                    Some((p, e)) => {
                        exact &= e;
                        parts.push(p);
                    }
                    None => exact = false,
                }
            }
            let joined = parts.join(if kql { " AND " } else { " " });
            match parts.len() {
                0 => None,
                1 => parts.pop().map(|p| (p, exact)),
                _ if top => Some((joined, exact)),
                _ => Some((format!("({joined})"), exact)),
            }
        }
        Node::Or(ns) => {
            let mut exact = true;
            let mut parts = Vec::with_capacity(ns.len());
            for n in ns {
                let (p, e) = text_node(n, dialect, false)?;
                exact &= e;
                parts.push(p);
            }
            Some((format!("({})", parts.join(" OR ")), exact))
        }
    }
}

/// One term in Gmail's, KQL's or the words' syntax; `None` where it
/// can't be asked.
fn text_term(t: &Term, dialect: Dialect) -> Option<Asked<String>> {
    // A phrase stays one (`"from:x"`, `"-y"`); a word such as Gmail's
    // `is:important` goes as typed.
    let v = if t.phrase {
        format!("\"{}\"", t.value.replace('"', ""))
    } else {
        quoted(&t.value)
    };
    let exact = |p: String| Some((p, true));
    match dialect {
        Dialect::Imap(_) | Dialect::Jmap => None,
        // Read back by `Search::parse`, for another server's own syntax.
        Dialect::Words => match t.field {
            Field::Any => exact(v),
            Field::Body => exact(format!("body:{v}")),
            Field::Filename => exact(format!("filename:{v}")),
            _ => None,
        },
        // Microsoft Graph's `$search` and Exchange's AQS: `attachment:` is
        // the files' names.
        Dialect::Kql => match t.field {
            Field::Any => exact(v),
            Field::From => exact(format!("from:{v}")),
            Field::To => exact(format!("(to:{v} OR cc:{v})")),
            Field::Cc => exact(format!("cc:{v}")),
            Field::Bcc => exact(format!("bcc:{v}")),
            Field::Subject => exact(format!("subject:{v}")),
            Field::Body => exact(format!("body:{v}")),
            Field::Filename => exact(format!("attachment:{v}")),
            _ => None,
        },
        Dialect::Gmail => exact(match t.field {
            Field::Any => v,
            Field::From => format!("from:{v}"),
            Field::To => format!("(to:{v} OR cc:{v})"),
            Field::Cc => format!("cc:{v}"),
            Field::Bcc => format!("bcc:{v}"),
            Field::Subject => format!("subject:{v}"),
            Field::Filename => format!("filename:{v}"),
            // Gmail has no operator for the text alone: the words, which
            // it finds in the text and elsewhere, narrowed down here where
            // the text is (`Dialect::expresses`).
            Field::Body => return Some((v, false)),
            Field::Label => format!("label:{v}"),
            Field::Unread => "is:unread".into(),
            Field::Read => "is:read".into(),
            Field::Starred => "is:starred".into(),
            Field::Unstarred => "-is:starred".into(),
            Field::Attachment => "has:attachment".into(),
            // Gmail takes a time in Unix seconds as well as a date.
            Field::Newer => format!("after:{}", ago(t.number())),
            Field::Older => format!("before:{}", ago(t.number())),
            Field::After => format!("after:{}", t.number()),
            Field::Before => format!("before:{}", t.number()),
            Field::Larger => format!("larger:{}", t.number().max(0)),
            Field::Smaller => format!("smaller:{}", t.number().max(0)),
            _ => return None,
        }),
    }
}

/// A JMAP condition for signed mail (RFC 8621 §4.4.1 `header`): a
/// Content-Type of multipart/signed, or S/MIME's signed-data.
fn signed_header() -> serde_json::Value {
    serde_json::json!({ "operator": "OR", "conditions": [
        { "header": ["Content-Type", "multipart/signed"] },
        { "header": ["Content-Type", "signed-data"] },
    ] })
}

/// Words in the subject of code mail, of package updates and of receipts,
/// for a server's search: what it finds is narrowed down locally.
const CODE_SUBJECT_WORDS: &[&str] = &[
    "code", "verif", "passcode", "one-time", "sign in", "sign-in", "login", "log in", "2fa", "otp",
];
const PACKAGE_SUBJECT_WORDS: &[&str] = &[
    "shipped",
    "delivered",
    "delivery",
    "tracking",
    "package",
    "parcel",
    "shipment",
    "in transit",
    "on its way",
    "on the way",
    "arriving",
];
const RECEIPT_SUBJECT_WORDS: &[&str] = &[
    "receipt", "invoice", "order", "purchase", "payment", "paid", "refund", "rechnung", "quittung",
    "factura", "recibo", "facture", "reçu", "fattura", "ricevuta",
];

/// The IMAP search key for the server conversation `thread` (as
/// `Mail::thread_id` writes it), where the server has one for that kind.
fn thread_criterion(thread: &str, can: ImapSearch) -> Option<String> {
    if let Some(id) = thread.strip_prefix("oid:") {
        // RFC 8474 §4: objectid is 1–255 of A-Z a-z 0-9 _ -.
        let valid = (1..=255).contains(&id.len())
            && id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
        return (can.objectid && valid).then(|| format!("THREADID {id}"));
    }
    if let Some(id) = thread.strip_prefix("gm:") {
        let valid = !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit());
        return (can.gmail && valid).then(|| format!("X-GM-THRID {id}"));
    }
    None
}

/// IMAP criteria for a subject with any of `words`: ORs, nested, as IMAP
/// takes two at a time.
fn any_subject(
    words: &[&str],
    string: &dyn Fn(&str) -> anyhow::Result<String>,
) -> anyhow::Result<String> {
    let mut out = format!("SUBJECT {}", string(words[0])?);
    for w in &words[1..] {
        out = format!("OR ({out}) SUBJECT {}", string(w)?);
    }
    Ok(out)
}

/// A standard folder by a name people use for it: `Some(None)` for every
/// folder (`anywhere`).
fn standard_folder(name: &str) -> Option<Option<Folder>> {
    Some(Some(match name {
        "inbox" => Folder::Inbox,
        "starred" | "flagged" => Folder::Starred,
        "sent" | "sent mail" | "sent items" | "sent messages" => Folder::Sent,
        "drafts" | "draft" => Folder::Drafts,
        "archive" | "archived" | "archives" => Folder::Archive,
        "spam" | "junk" | "junk mail" | "junk e-mail" => Folder::Junk,
        "trash" | "bin" | "deleted" | "deleted items" | "deleted messages" => Folder::Trash,
        "anywhere" | "any" | "all" | "all mail" | "everywhere" => return Some(None),
        _ => return None,
    }))
}

impl Term {
    fn matches(&self, m: &Mail, search: &Search) -> bool {
        let kinds = search.kinds.as_deref();
        let has = |s: &str| holds_text(s, &self.value);
        match self.field {
            Field::Any => [&*m.sender, &*m.from, &*m.subject, &*m.snippet]
                .iter()
                .any(|s| has(s)),
            Field::From => has(&m.from) || has(&m.sender),
            Field::ReplyTo => has(&m.reply_to),
            Field::To => has(&m.to) || has(m.cc()),
            Field::Cc => has(m.cc()),
            Field::Bcc => has(m.bcc()),
            Field::Subject => has(&m.subject),
            // The text where it is here; else what its preview shows of it
            // (the full-text index's text counts too, `matches_with_text`).
            Field::Body => match m.body.as_ref() {
                Some(body) => has(body) || has(&m.snippet),
                None => has(&m.snippet),
            },
            Field::Filename => m.attachments().iter().any(|a| {
                has(&a.name)
                    || a.mime
                        .rsplit_once('/')
                        .is_some_and(|(_, sub)| sub.eq_ignore_ascii_case(&self.value))
            }),
            Field::Label => m
                .labels()
                .iter()
                .any(|l| has(l) || has(&crate::sync::transport::decode_name(l))),
            Field::Unread => m.unread,
            Field::Read => !m.unread,
            Field::Starred => m.starred,
            Field::Unstarred => !m.starred,
            Field::Attachment => m.has_attachments(),
            // What the server said of its S/MIME signature (RFC 9219 §4.1;
            // other values are "unknown" or failed).
            Field::Signed => {
                let status = m.smime_status();
                status.starts_with("signed") || status.starts_with("encrypted+signed")
            }
            Field::Verified => {
                matches!(
                    m.smime_status(),
                    "signed/verified" | "encrypted+signed/verified"
                )
            }
            Field::Expired => m.expired(chrono::Utc::now().timestamp()),
            Field::Context => m.context().header_value() == Some(self.value.as_str()),
            Field::Code => Kinds::code(kinds, m),
            Field::Package => Kinds::package(kinds, m),
            Field::Receipt => Kinds::receipt(kinds, m),
            Field::Thread => m.thread_id() == self.value,
            Field::Category => {
                let Some(wanted) = Category::parse(&self.value) else {
                    return false;
                };
                let sorter = search.sorter.clone().unwrap_or_default();
                // Its own category, or the tab it shows under (Primary
                // holds those without a tab).
                let category = sorter.category(m);
                category == wanted || sorter.prefs.fold(category) == wanted
            }
            Field::Newer => m.date >= ago(self.number()),
            Field::Older => m.date < ago(self.number()),
            Field::After => m.date >= self.number(),
            Field::Before => m.date < self.number(),
            Field::SavedAfter => saved_at(m) >= self.number(),
            Field::SavedBefore => saved_at(m) < self.number(),
            Field::Larger => i64::from(m.size) > self.number(),
            Field::Smaller => i64::from(m.size) < self.number(),
            Field::Folder => self.in_folder(m),
            Field::Account => match &search.accounts {
                Some(accounts) => accounts
                    .iter()
                    .find(|a| a.id == m.account)
                    .is_some_and(|a| a.names.iter().any(|n| n.contains(&self.value))),
                None => m.account.eq_ignore_ascii_case(&self.value),
            },
        }
    }
    /// Whether a message whose stored JSON is `data` can't match this term
    /// as it's parsed: it looks for text in a field the JSON holds as it
    /// is, and the text is nowhere in it. JSON escapes quotes, backslashes
    /// and control characters: text with any of them is never ruled out.
    fn absent_from_json(&self, data: &str) -> bool {
        self.field.in_json()
            && !self.value.is_empty()
            && !self
                .value
                .chars()
                .any(|c| matches!(c, '"' | '\\') || c.is_control())
            && !holds_text(data, &self.value)
    }
    /// Whether `m` is in the folder (or under the label) this names.
    fn in_folder(&self, m: &Mail) -> bool {
        match standard_folder(&self.value) {
            Some(None) => return true,
            Some(Some(Folder::Starred)) => return m.starred,
            Some(Some(folder)) if m.folder == folder => return true,
            _ => {}
        }
        let named = |name: &str| folder_named(name, &self.value);
        (!m.remote_folder.is_empty() && named(&m.remote_folder))
            || m.labels().iter().any(|l| named(l))
    }
}

/// Whether `text` has `lower` (a term's lowercase value) anywhere in it,
/// case aside: as every term matches a message's fields. Most text is
/// ASCII: compared without a lowercase copy of it.
pub fn holds_text(text: &str, lower: &str) -> bool {
    if text.is_ascii() && lower.is_ascii() {
        contains_ignoring_ascii_case(text, lower)
    } else {
        text.to_lowercase().contains(lower)
    }
}

/// Whether `text` has `lower` (lowercase) in it, ignoring ASCII case.
fn contains_ignoring_ascii_case(text: &str, lower: &str) -> bool {
    let (text, lower) = (text.as_bytes(), lower.as_bytes());
    lower.is_empty()
        || text.windows(lower.len()).any(|w| {
            w.iter()
                .zip(lower)
                .all(|(a, b)| a.to_ascii_lowercase() == *b)
        })
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Token {
    /// A word, and whether it began with a quote (which keeps `"from:x"`
    /// a plain phrase, and `"OR"` a word).
    Word(String, bool),
    /// `(`, `-(` (negated), or `from:(` (each word inside a `from:`).
    Open {
        negated: bool,
        field: Option<String>,
    },
    Close,
    Or,
    And,
    Not,
}

/// Splits on whitespace outside double quotes, and on parentheses that
/// open a group (at a word's start, after `-` or `field:`) and close one.
/// Parentheses elsewhere (`:)`, `f(x)`), or nested past `MAX_DEPTH`, are
/// part of their word.
fn tokens(query: &str) -> Vec<Token> {
    fn flush(out: &mut Vec<Token>, current: &mut String, quoted: &mut bool) {
        if !current.is_empty() || *quoted {
            let word = std::mem::take(current);
            out.push(match word.as_str() {
                "OR" | "|" if !*quoted => Token::Or,
                "AND" | "&" if !*quoted => Token::And,
                "NOT" if !*quoted => Token::Not,
                _ => Token::Word(word, *quoted),
            });
        }
        *quoted = false;
    }
    let mut out = Vec::new();
    let mut current = String::new();
    let mut quoted = false;
    let mut in_quotes = false;
    let mut depth = 0usize;
    for ch in query.chars() {
        match ch {
            '"' => {
                in_quotes = !in_quotes;
                quoted |= current.is_empty();
            }
            '(' if !in_quotes && !quoted && depth < MAX_DEPTH && opens_group(&current) => {
                let negated = current.starts_with('-');
                let field = current
                    .trim_start_matches('-')
                    .strip_suffix(':')
                    .map(|f| format!("{f}:"));
                current.clear();
                out.push(Token::Open { negated, field });
                depth += 1;
            }
            ')' if !in_quotes && depth > 0 => {
                flush(&mut out, &mut current, &mut quoted);
                out.push(Token::Close);
                depth -= 1;
            }
            c if c.is_whitespace() && !in_quotes => flush(&mut out, &mut current, &mut quoted),
            c => current.push(c),
        }
    }
    flush(&mut out, &mut current, &mut quoted);
    out
}

/// Whether a `(` after `before` (what of its word came first) opens a
/// group: at the word's start, after `-`, or after a field's name and its
/// colon (`from:`, `-subject:`).
fn opens_group(before: &str) -> bool {
    let rest = before.strip_prefix('-').unwrap_or(before);
    rest.is_empty()
        || rest.strip_suffix(':').is_some_and(|name| {
            !name.is_empty()
                && name
                    .bytes()
                    .all(|b| b.is_ascii_alphabetic() || b == b'-' || b == b'_')
        })
}

/// Reads tokens into a tree: OR binds tighter than the AND between terms
/// (as in Gmail), NOT and `-` tighter still.
struct Parser<'a> {
    tokens: &'a [Token],
    at: usize,
    /// How many terms were read: past `MAX_TERMS`, the rest are skipped.
    terms: usize,
}

impl Parser<'_> {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.at)
    }
    /// Terms ANDed until a closing parenthesis or the end, each an `OR` of
    /// terms. `field`: the field of the group they are in (`from:(…)`).
    fn or(&mut self, field: Option<&str>, depth: usize) -> Option<Node> {
        let mut all = Vec::new();
        loop {
            match self.peek() {
                None | Some(Token::Close) => break,
                Some(Token::And) => {
                    self.at += 1;
                    continue;
                }
                // Nothing on its left: nothing to choose between.
                Some(Token::Or) => {
                    self.at += 1;
                    continue;
                }
                _ => {}
            }
            let first = self.unary(field, depth);
            let mut either = vec![];
            either.extend(first);
            while matches!(self.peek(), Some(Token::Or)) {
                self.at += 1;
                // `a OR AND b` reads as `a OR b`.
                while matches!(self.peek(), Some(Token::And)) {
                    self.at += 1;
                }
                if matches!(self.peek(), None | Some(Token::Close) | Some(Token::Or)) {
                    continue;
                }
                either.extend(self.unary(field, depth));
            }
            all.extend(Node::or(either));
        }
        Node::and(all)
    }
    /// One term, group, or NOT of one.
    fn unary(&mut self, field: Option<&str>, depth: usize) -> Option<Node> {
        let token = self.peek()?.clone();
        self.at += 1;
        match token {
            Token::Not => {
                // `NOT NOT x` read in a loop, not by recursing once a NOT.
                let mut negated = true;
                while matches!(self.peek(), Some(Token::Not)) {
                    self.at += 1;
                    negated = !negated;
                }
                match self.peek() {
                    None | Some(Token::Close) | Some(Token::Or) => self.word("not", false, field),
                    _ => {
                        let node = self.unary(field, depth);
                        if negated { node.map(Node::not) } else { node }
                    }
                }
            }
            Token::Open {
                negated,
                field: inner,
            } => {
                let scope = inner.as_deref().or(field);
                let node = if depth >= MAX_DEPTH {
                    None
                } else {
                    self.or(scope, depth + 1)
                };
                if matches!(self.peek(), Some(Token::Close)) {
                    self.at += 1;
                }
                if negated { node.map(Node::not) } else { node }
            }
            Token::Word(raw, quoted) => self.word(&raw, quoted, field),
            // Read where they can be (`or`); here, as words.
            Token::Or => self.word("or", false, field),
            Token::And => self.word("and", false, field),
            Token::Close => None,
        }
    }
    /// A word as a term: in a `field:(…)` group, of that field.
    fn word(&mut self, raw: &str, quoted: bool, field: Option<&str>) -> Option<Node> {
        if self.terms >= MAX_TERMS {
            return None;
        }
        self.terms += 1;
        match field {
            Some(field) if quoted || !has_field(raw) => {
                let (sign, rest) = match raw.strip_prefix('-') {
                    Some(rest) if !quoted && !rest.is_empty() => ("-", rest),
                    _ => ("", raw),
                };
                term(&format!("{sign}{field}{rest}"), false)
            }
            _ => term(raw, quoted),
        }
    }
}

/// Whether a word is `field:value` (or `-field:value`) of its own.
fn has_field(raw: &str) -> bool {
    raw.trim_start_matches('-')
        .split_once(':')
        .is_some_and(|(key, _)| {
            !key.is_empty()
                && key
                    .bytes()
                    .all(|b| b.is_ascii_alphabetic() || b == b'-' || b == b'_')
        })
}

/// The term (or terms, for `on:`) a word is; `None` for one that narrows
/// nothing yet (`from:`).
fn term(raw: &str, phrase: bool) -> Option<Node> {
    let lower = raw.to_lowercase();
    let leaf = |field, value: String| Some(Node::Term(Term::new(field, value)));
    if phrase {
        return (!lower.is_empty()).then(|| {
            Node::Term(Term {
                phrase: true,
                ..Term::new(Field::Any, lower)
            })
        });
    }
    // A lone "-" is a word, not an exclusion.
    let (negated, body) = match lower.strip_prefix('-') {
        Some(rest) if !rest.is_empty() => (true, rest.to_owned()),
        _ => (false, lower.clone()),
    };
    let sign = |node: Option<Node>| {
        if negated { node.map(Node::not) } else { node }
    };
    let any = || {
        if lower.is_empty() {
            None
        } else {
            leaf(Field::Any, lower.clone())
        }
    };
    let Some((key, value)) = body.split_once(':') else {
        return sign(leaf(Field::Any, body));
    };
    let field = match key {
        "from" | "sender" => Field::From,
        "reply-to" | "replyto" | "reply_to" => Field::ReplyTo,
        "to" => Field::To,
        "cc" => Field::Cc,
        "bcc" => Field::Bcc,
        "subject" => Field::Subject,
        "body" => Field::Body,
        // Gmail's name, and KQL's (Graph, Exchange).
        "filename" | "attachment" => Field::Filename,
        "label" | "tag" | "keyword" => Field::Label,
        "category" if Category::parse(value).is_some() => Field::Category,
        // `in:` is a folder by its standard name, an inbox category, or a
        // folder by its own name.
        "in" if standard_folder(value).is_some() => Field::Folder,
        "in" if Category::parse(value).is_some() => Field::Category,
        "in" | "folder" | "mailbox" => Field::Folder,
        "account" | "acct" => Field::Account,
        // Backend-only until the UI calls it: a conversation's messages on
        // the server. Ids are case-sensitive, so the typed one is kept.
        "thread" => {
            let raw_value = raw.split_once(':').map_or("", |(_, v)| v).trim();
            if raw_value.is_empty() {
                return None;
            }
            return sign(leaf(Field::Thread, raw_value.to_owned()));
        }
        "newer" | "newer_than" | "older" | "older_than" => {
            let Some(seconds) = age(value) else {
                return any();
            };
            let field = if key.starts_with("newer") {
                Field::Newer
            } else {
                Field::Older
            };
            return sign(leaf(field, seconds.to_string()));
        }
        "before" | "after" | "since" | "on" | "date" | "saved-before" | "saved-after"
        | "saved-since" | "saved-on" | "saved" => {
            if value.is_empty() {
                return None;
            }
            let Some((first, next)) = days(value) else {
                return any();
            };
            let (start, end) = (day_start(first), day_start(next));
            let (before, after) = if key.starts_with("saved") {
                (Field::SavedBefore, Field::SavedAfter)
            } else {
                (Field::Before, Field::After)
            };
            return sign(match key {
                "before" | "saved-before" => leaf(before, start.to_string()),
                "after" | "since" | "saved-after" | "saved-since" => leaf(after, start.to_string()),
                _ => Some(Node::And(vec![
                    Node::Term(Term::new(after, start.to_string())),
                    Node::Term(Term::new(before, end.to_string())),
                ])),
            });
        }
        "larger" | "bigger" | "smaller" | "size" => {
            if value.is_empty() {
                return None;
            }
            let (smaller, inclusive, amount) = match key {
                "smaller" => (true, false, value),
                "size" => {
                    if let Some(rest) = value.strip_prefix("<=") {
                        (true, true, rest)
                    } else if let Some(rest) = value.strip_prefix(">=") {
                        (false, true, rest)
                    } else if let Some(rest) = value.strip_prefix('<') {
                        (true, false, rest)
                    } else {
                        // `size:N` is Gmail's larger-than.
                        (false, false, value.trim_start_matches(['>', '=']))
                    }
                }
                _ => (false, false, value),
            };
            let Some(n) = bytes(amount) else {
                return any();
            };
            return sign(match (smaller, inclusive) {
                (true, false) => leaf(Field::Smaller, n.to_string()),
                (true, true) => leaf(Field::Smaller, (n + 1).to_string()),
                (false, false) => leaf(Field::Larger, n.to_string()),
                (false, true) => leaf(Field::Larger, (n - 1).max(-1).to_string()),
            });
        }
        "is" => {
            let field = match value {
                "unread" => Field::Unread,
                "read" => Field::Read,
                "starred" | "flagged" => Field::Starred,
                "unstarred" => Field::Unstarred,
                "signed" => Field::Signed,
                "verified" => Field::Verified,
                "expired" => Field::Expired,
                _ => return any(),
            };
            return sign(leaf(field, String::new()));
        }
        "has" => {
            let field = match value {
                "attachment" | "attachments" => Field::Attachment,
                "otp" | "code" | "codes" | "2fa" | "verification-code" => Field::Code,
                "package-update" | "package-updates" | "package" | "packages" | "parcel"
                | "shipping" => Field::Package,
                "receipt" | "receipts" | "invoice" | "invoices" | "purchase" | "purchases"
                | "refund" | "refunds" => Field::Receipt,
                word => {
                    return match crate::manage::message_context::MessageContext::searched(word)
                        .and_then(|c| c.header_value())
                    {
                        Some(kind) => sign(leaf(Field::Context, kind.to_owned())),
                        None => any(),
                    };
                }
            };
            return sign(leaf(field, String::new()));
        }
        _ => return any(),
    };
    // `from:` alone (still being typed, or a quoted empty value) narrows
    // nothing yet.
    if value.is_empty() {
        return None;
    }
    // Addresses are often pasted in angle brackets.
    let value = value
        .trim_matches(|c| c == '<' || c == '>')
        .trim()
        .to_owned();
    if value.is_empty() {
        return None;
    }
    sign(leaf(field, value))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Mail decrypted here to be searched (Tuta's): its words are looked
    /// for in its text as well, and excluded words there rule it out.
    #[test]
    fn words_are_found_in_text_decrypted_here() {
        let mut m = Mail {
            subject: "Lunch".into(),
            from: "ana@example.org".into(),
            ..Mail::default()
        };
        let s = Search::parse("invoice from:ana");
        assert!(!s.matches_in_text(&m));
        m.body = Some("The INVOICE for March".to_owned()).into();
        assert!(s.matches_in_text(&m));
        assert!(!s.matches(&m));
        assert!(!Search::parse("-march").matches_in_text(&m));
        assert!(!Search::parse("invoice from:bo").matches_in_text(&m));
        assert!(Search::parse("body:march").matches_in_text(&m));
    }

    /// RFC 8474 §6: `thread:` searches the server's conversation by
    /// THREADID where OBJECTID is offered, X-GM-THRID on Gmail, and by
    /// nothing elsewhere; locally it matches the cached thread id.
    #[test]
    fn words_match_anywhere_and_json_is_looked_through_for_them() {
        assert!(holds_text("Quarterly INVOICE", "voice"));
        assert!(holds_text("Café Ünder", "ünd"));
        assert!(!holds_text("Lunch", "voice"));
        let s = Search::parse(r#"Voice "a\\b" -lunch from:ana x"#);
        // The excluded word, the field, and what JSON writes escaped are
        // left to the search itself.
        assert_eq!(s.words_in_json(), vec!["voice".to_owned(), "x".to_owned()]);
        assert!(Search::parse("is:unread").words_in_json().is_empty());
    }

    /// What a message list keeps of a message decides a search of marks,
    /// folders, labels and dates alone; what looks for text is ruled out
    /// by its stored JSON only where the text is nowhere in it.
    #[test]
    fn marks_decide_without_the_row_and_json_rules_out_text() {
        let mut m = Mail {
            unread: true,
            folder: Folder::Inbox,
            date: 1_000,
            ..Mail::default()
        };
        m.set_labels(vec!["Work".into()]);
        let listed = |q: &str| Search::parse(q).matches_listed(&m);
        assert_eq!(listed("is:unread label:work"), Some(true));
        assert_eq!(listed("is:starred OR folder:sent"), Some(false));
        assert_eq!(listed("-is:unread"), Some(false));
        assert_eq!(listed("after:2000"), Some(false));
        assert_eq!(listed("is:unread from:ana"), None);
        assert_eq!(listed("is:read from:ana"), Some(false));
        let json = r#"{"from":"Ana <ana@x.org>","subject":"Plans"}"#;
        let may = |q: &str| Search::parse(q).may_match_json(json);
        assert!(may("from:ana subject:plans"));
        assert!(!may("from:bob"));
        assert!(!may("is:unread to:bob"));
        assert!(may("is:unread"));
        assert!(may("-from:bob"));
        assert!(may("from:bob OR is:unread"));
        // What JSON writes escaped is never ruled out.
        assert!(may(r#"subject:"a\"b""#));
    }

    #[test]
    fn thread_terms_search_the_servers_conversation() {
        let quote = |s: &str| Ok(format!("\"{s}\""));
        let objectid = ImapSearch {
            objectid: true,
            ..ImapSearch::default()
        };
        let gmail = ImapSearch {
            gmail: true,
            ..ImapSearch::default()
        };
        let s = Search::parse("thread:oid:T64b478a75b7ea9 report");
        assert_eq!(
            s.imap_criteria_with(&quote, objectid).unwrap(),
            "THREADID T64b478a75b7ea9 TEXT \"report\""
        );
        assert_eq!(
            s.imap_criteria_with(&quote, gmail).unwrap(),
            "TEXT \"report\""
        );
        assert_eq!(s.imap_criteria(&quote).unwrap(), "TEXT \"report\"");
        let g = Search::parse("-thread:gm:1278455344230334865");
        assert_eq!(
            g.imap_criteria_with(&quote, gmail).unwrap(),
            "NOT (X-GM-THRID 1278455344230334865)"
        );
        // Not an id a server could have: nothing is sent for it.
        assert_eq!(
            Search::parse("thread:oid:a.b(c)")
                .imap_criteria_with(&quote, objectid)
                .unwrap(),
            "ALL"
        );
        assert_eq!(Search::parse("thread:").root, Node::default());
        assert!(
            Search::parse("thread:oid:X")
                .jmap_conditions(false)
                .is_empty()
        );
        let mut m = Mail::default();
        m.set_thread_id("oid:T64b478a75b7ea9");
        assert!(Search::parse("thread:oid:T64b478a75b7ea9").matches(&m));
        assert!(
            !Search::parse("thread:oid:t64b478a75b7ea9").matches(&m),
            "case kept"
        );
    }

    /// Show Whole Conversation's search: one word, read back as the
    /// conversation alone; ids a search can't hold aren't written.
    #[test]
    fn a_conversation_is_searched_for_as_a_word() {
        for id in [
            "oid:T64b478a75b7ea9",
            "gm:1278455344230334865",
            "jmap:Tf3a-9",
            "graph:AAQkADAwATM0MDAAMS1iNTcwLWI2NTEtMDACLTAwCgAQAJ+m/5fY1EdKp4n3uPZnZdA=",
        ] {
            let query = thread_query(id).unwrap();
            let s = Search::parse(&query);
            assert_eq!(s.thread_only(), Some(id), "{query}");
            assert!(s.wants_thread());
        }
        for bad in [
            "",
            "t:INBOX:7:1",
            "a b",
            "a\"b",
            "(x)",
            "-x",
            "a|b",
            "a\u{0}b",
        ] {
            assert_eq!(thread_query(bad), None, "{bad:?}");
        }
        assert_eq!(thread_query(&"x".repeat(MAX_THREAD_ID + 1)), None);
        // With anything else, or excluded, it isn't the conversation alone.
        assert_eq!(Search::parse("thread:oid:T1 report").thread_only(), None);
        assert_eq!(Search::parse("-thread:oid:T1").thread_only(), None);
        assert_eq!(Search::parse("report").thread_only(), None);
        assert!(!Search::parse("report").wants_thread());
    }

    #[test]
    fn categories_are_searched_here() {
        let quote = |s: &str| Ok(format!("\"{s}\""));
        let promo = Mail {
            from: "news@shop.example".into(),
            subject: "Up to 70% off".into(),
            list_unsubscribe: "<https://shop.example/u>".into(),
            ..Mail::default()
        };
        let person = Mail {
            from: "ana@example.com".into(),
            subject: "Lunch?".into(),
            ..Mail::default()
        };
        let s = Search::parse("category:promotions");
        assert!(s.wants_categories() && !s.wants_kinds());
        assert!(s.matches(&promo) && !s.matches(&person));
        assert!(Search::parse("in:promo").matches(&promo));
        assert!(Search::parse("-category:promotions").matches(&person));
        assert!(Search::parse("category:primary").matches(&person));
        // Sorted as the person chose.
        let mut prefs = crate::manage::categories::Categorizing::default();
        prefs.set_sender("news@shop.example", Some(Category::Primary));
        let sorter = Some(Arc::new(Sorter::new(prefs)));
        let primary = Search::parse("category:primary").with_sorter(sorter.clone());
        assert!(primary.matches(&promo));
        // A tab turned off: its mail is in Primary too, and still found by
        // its own name.
        let mut prefs = crate::manage::categories::Categorizing::default();
        prefs.toggle_tab(Category::Promotions);
        let sorter = Some(Arc::new(Sorter::new(prefs)));
        let primary = Search::parse("category:primary").with_sorter(sorter.clone());
        assert!(primary.matches(&promo));
        let promotions = Search::parse("category:promotions").with_sorter(sorter);
        assert!(promotions.matches(&promo));
        // Servers can't tell: nothing is sent, and what they find is
        // narrowed down here.
        assert_eq!(s.imap_criteria(&quote).unwrap(), "ALL");
        assert!(s.jmap_conditions(false).is_empty());
        assert!(s.matches_kinds(&promo) && !s.matches_kinds(&person));
        // Not a category: searched for as written.
        assert!(!Search::parse("category:nothing").wants_categories());
        assert!(!Search::parse("in:sent").wants_categories());
    }

    #[test]
    fn ages_search_by_the_servers_clock_where_it_can() {
        let quote = |s: &str| Ok(format!("\"{s}\""));
        let s = Search::parse("newer:2d report");
        assert_eq!(
            s.imap_criteria_with(
                &quote,
                ImapSearch {
                    within: true,
                    fuzzy: true,
                    ..ImapSearch::default()
                }
            )
            .unwrap(),
            "YOUNGER 172800 FUZZY (TEXT \"report\")"
        );
        assert!(
            Search::parse("older:1y")
                .imap_criteria(&quote)
                .unwrap()
                .starts_with("BEFORE ")
        );
        assert!(
            Search::parse("newer:1w")
                .imap_criteria(&quote)
                .unwrap()
                .starts_with("SINCE ")
        );
        assert_eq!(
            Search::parse("newer:soon").root,
            Node::Term(Term::new(Field::Any, "newer:soon"))
        );
        let mut m = mail();
        m.date = chrono::Utc::now().timestamp() - 3 * 86_400;
        assert!(Search::parse("newer:1w").matches(&m) && !Search::parse("older:1w").matches(&m));
    }

    fn mail() -> Mail {
        let mut m = Mail {
            id: "1".into(),
            from: "news@shop.example".into(),
            sender: "Shop News".into(),
            reply_to: "Support <help@shop.example>".into(),
            to: "ana@example.com".into(),
            subject: "Weekly report".into(),
            snippet: "Your order shipped".into(),
            unread: true,
            ..Mail::default()
        };
        m.set_cc("team@example.com");
        m
    }

    fn hit(q: &str) -> bool {
        Search::parse(q).matches(&mail())
    }

    #[test]
    fn plain_words_must_all_appear_somewhere() {
        assert!(hit(""));
        assert!(hit("weekly"));
        assert!(hit("WEEKLY shop"));
        assert!(hit("\"weekly report\""));
        assert!(!hit("\"report weekly\""));
        assert!(!hit("weekly invoice"));
        assert!(!hit("\"from:shop\""), "a quoted operator is a phrase");
    }

    #[test]
    fn from_matches_name_or_address() {
        assert!(hit("from:news@shop.example"));
        assert!(hit("from:shop.example"));
        assert!(hit("from:\"shop news\""));
        assert!(hit("FROM:<news@shop.example>"));
        assert!(!hit("from:help@shop.example"));
        assert!(!hit("from:news@shop.example -from:shop"));
    }

    #[test]
    fn reply_to_matches_where_replies_go() {
        assert!(hit("reply-to:help@shop.example"));
        assert!(hit("replyto:support"));
        assert!(!hit("reply-to:news@shop.example"));
        assert!(hit("-reply-to:news@shop.example"));
        let plain = Mail {
            reply_to: String::new().into(),
            ..mail()
        };
        assert!(!Search::parse("reply-to:shop").matches(&plain));
    }

    #[test]
    fn fields_and_flags() {
        assert!(hit("to:team@example.com"));
        assert!(!hit("cc:ana@"));
        assert!(hit("subject:report is:unread"));
        assert!(!hit("is:read"));
        assert!(!hit("is:starred"));
        assert!(hit("-is:starred"));
        assert!(!hit("has:attachment"));
    }

    #[test]
    fn server_criteria() {
        let quote = |s: &str| -> anyhow::Result<String> { Ok(format!("\"{s}\"")) };
        assert_eq!(Search::parse("").imap_criteria(&quote).unwrap(), "ALL");
        assert_eq!(
            Search::parse("from:ana -is:read report")
                .imap_criteria(&quote)
                .unwrap(),
            "FROM \"ana\" NOT (SEEN) TEXT \"report\""
        );
        assert_eq!(
            Search::parse("to:team has:attachment")
                .imap_criteria(&quote)
                .unwrap(),
            "OR TO \"team\" CC \"team\" HEADER Content-Type \"multipart/mixed\""
        );
    }

    #[test]
    fn code_mail_and_package_updates() {
        let code = Mail {
            id: "code".into(),
            subject: "Your verification code".into(),
            snippet: "Your code is 482913. It expires in 10 minutes.".into(),
            ..Mail::default()
        };
        let parcel = Mail {
            id: "parcel".into(),
            from: "shop@example.com".into(),
            subject: "Your package has been delivered".into(),
            ..Mail::default()
        };
        let both = [code.clone(), parcel.clone(), mail()];
        let found = |q: &str, kinds: Option<Arc<Kinds>>| -> Vec<String> {
            let s = Search::parse(q).with_kinds(kinds);
            both.iter()
                .filter(|m| s.matches(m))
                .map(|m| m.id.clone())
                .collect()
        };
        // Before the mail is looked at: by subject and preview.
        assert_eq!(found("has:otp", None), ["code"]);
        assert_eq!(found("has:2fa", None), ["code"]);
        assert_eq!(found("has:package-update", None), ["parcel"]);
        assert_eq!(found("has:package", None), ["parcel"]);
        assert_eq!(found("-has:otp -has:package-update", None), ["1"]);
        assert!(Search::parse("weekly has:otp").wants_kinds());
        assert!(!Search::parse("has:attachment").wants_kinds());
        // Looked at: what was worked out decides, as when the body says
        // what the preview didn't.
        let mut kinds = Kinds::default();
        kinds
            .checked
            .extend(["code".into(), "parcel".into(), "1".into()]);
        kinds.codes.insert("parcel".into());
        kinds.packages.insert("1".into());
        let kinds = Some(Arc::new(kinds));
        assert_eq!(found("has:otp", kinds.clone()), ["parcel"]);
        assert_eq!(found("has:package-update", kinds.clone()), ["1"]);
        assert_eq!(found("has:receipt", kinds.clone()), Vec::<String>::new());
        // A server's results are narrowed down to the kinds alone.
        let s = Search::parse("weekly has:package-update").with_kinds(kinds);
        assert!(s.matches_kinds(&mail()) && !s.matches_kinds(&code));
    }

    /// RFC 9219: signed mail by its Content-Type; verified by the
    /// server's own verdict, which only a JMAP server that verifies has.
    #[test]
    fn signed_and_verified_mail() {
        use serde_json::json;
        let with = |status: &str| {
            let mut m = mail();
            m.set_smime_status(status);
            m
        };
        let signed = Search::parse("is:signed");
        let verified = Search::parse("is:verified");
        assert!(
            signed.matches(&with("signed/failed")) && !verified.matches(&with("signed/failed"))
        );
        assert!(verified.matches(&with("signed/verified")));
        assert!(verified.matches(&with("encrypted+signed/verified")));
        assert!(!signed.matches(&with("unknown")) && !signed.matches(&mail()));
        assert!(Search::parse("-is:signed").matches(&mail()));
        let header = json!({ "operator": "OR", "conditions": [
            { "header": ["Content-Type", "multipart/signed"] },
            { "header": ["Content-Type", "signed-data"] },
        ] });
        assert_eq!(signed.jmap_conditions(true), std::slice::from_ref(&header));
        assert_eq!(
            verified.jmap_conditions(true),
            [json!({ "hasVerifiedSmime": true })]
        );
        // A server that doesn't verify finds signed mail; what it found is
        // checked here, where nothing is verified.
        assert_eq!(verified.jmap_conditions(false), [header]);
        assert!(!verified.matches_kinds(&mail()) && signed.matches_kinds(&mail()));
        let quote = |t: &str| Ok(format!("\"{t}\""));
        let imap =
            "OR HEADER Content-Type \"multipart/signed\" HEADER Content-Type \"signed-data\"";
        assert_eq!(signed.imap_criteria(&quote).unwrap(), imap);
        assert_eq!(verified.imap_criteria(&quote).unwrap(), imap);
    }

    /// RFC 3458: what its sender said it is, told by its row and asked of
    /// servers that search headers.
    #[test]
    fn kinds_of_message() {
        use crate::manage::message_context::MessageContext;
        use serde_json::json;
        let quote = |s: &str| Ok(format!("\"{s}\""));
        let mut m = mail();
        m.set_context(MessageContext::Voice);
        for query in ["has:voice-message", "has:voice", "has:VOICEMAIL"] {
            let s = Search::parse(query);
            assert!(s.matches(&m) && !s.matches(&mail()), "{query}");
        }
        let fax = Search::parse("has:fax");
        assert!(!fax.matches(&m) && Search::parse("-has:fax").matches(&m));
        assert_eq!(
            fax.imap_criteria(&quote).unwrap(),
            "HEADER Message-Context \"fax-message\""
        );
        assert_eq!(
            fax.jmap_conditions(false),
            [json!({ "header": ["Message-Context", "fax-message"] })]
        );
        // Gmail and Exchange can't be asked: checked here on what they find.
        assert_eq!(fax.gmail_raw(), None);
        assert!(fax.narrows(Dialect::Gmail) && !fax.keeps(&m, Dialect::Gmail));
        assert!(!fax.narrows(Dialect::Jmap));
        // A word that is no kind of message is searched for as written.
        assert!(!Search::parse("has:text-message").matches(&m));
    }

    /// RFC 10080: past its Expires by this computer's clock; servers are
    /// asked for mail with the header.
    #[test]
    fn expired_mail() {
        use serde_json::json;
        let expired = Search::parse("is:expired");
        let mut m = mail();
        assert!(!expired.matches(&m) && Search::parse("-is:expired").matches(&m));
        m.set_expires(1);
        assert!(expired.matches(&m));
        m.set_expires(chrono::Utc::now().timestamp() + 3600);
        assert!(!expired.matches(&m));
        let quote = |t: &str| Ok(format!("\"{t}\""));
        assert_eq!(
            expired.imap_criteria(&quote).unwrap(),
            "HEADER Expires \"\""
        );
        assert_eq!(
            expired.jmap_conditions(false),
            [json!({ "header": ["Expires"] })]
        );
        assert!(!expired.matches_kinds(&mail()));
    }

    #[test]
    fn receipts() {
        let receipt = Mail {
            id: "receipt".into(),
            from: "receipts@store.example".into(),
            sender: "Example Store".into(),
            subject: "Your receipt from Example Store.".into(),
            ..Mail::default()
        };
        let mut sent = receipt.clone();
        sent.id = "sent".into();
        sent.folder = crate::manage::model::Folder::Sent;
        let mail = [receipt.clone(), sent, mail()];
        let found = |q: &str, kinds: Option<Arc<Kinds>>| -> Vec<String> {
            let s = Search::parse(q).with_kinds(kinds);
            mail.iter()
                .filter(|m| s.matches(m))
                .map(|m| m.id.clone())
                .collect()
        };
        // By subject and sender before the mail is looked at; never sent mail.
        assert_eq!(found("has:receipt", None), ["receipt"]);
        assert_eq!(found("has:invoice", None), ["receipt"]);
        assert_eq!(found("-has:receipt", None), ["sent", "1"]);
        assert!(Search::parse("has:receipts").wants_kinds());
        // Looked at: what the Summary found decides.
        let mut kinds = Kinds::default();
        kinds.checked.extend(["receipt".into(), "1".into()]);
        kinds.receipts.insert("1".into());
        let kinds = Some(Arc::new(kinds));
        assert_eq!(found("has:receipt", kinds.clone()), ["1"]);
        let s = Search::parse("weekly has:receipt").with_kinds(kinds);
        assert!(s.matches_kinds(&mail[2]) && !s.matches_kinds(&receipt));
    }

    #[test]
    fn code_mail_and_package_updates_at_servers() {
        let quote = |s: &str| -> anyhow::Result<String> { Ok(format!("\"{s}\"")) };
        let imap = Search::parse("has:otp").imap_criteria(&quote).unwrap();
        assert!(
            imap.starts_with("OR (OR (") && imap.contains("SUBJECT \"verif\""),
            "{imap}"
        );
        // Subjects find more than package updates: excluding them would
        // leave out mail that isn't one ("Delivery of the report"). All
        // of it is asked for, and narrowed down here.
        let negated = Search::parse("-has:package").imap_criteria(&quote).unwrap();
        assert_eq!(negated, "ALL");
        assert!(
            Search::parse("-has:package")
                .jmap_conditions(false)
                .is_empty()
        );
        let receipts = Search::parse("has:receipt").imap_criteria(&quote).unwrap();
        assert!(
            receipts.contains("SUBJECT \"receipt\"") && receipts.contains("SUBJECT \"invoice\"")
        );
        let jmap = Search::parse("has:package-update").jmap_conditions(false);
        assert_eq!(jmap[0]["operator"], "OR");
        assert!(
            jmap[0]["conditions"]
                .as_array()
                .unwrap()
                .contains(&serde_json::json!({ "subject": "shipped" }))
        );
    }

    #[test]
    fn unfinished_or_unknown_terms() {
        // Still typing: no narrowing yet.
        assert!(hit("from:"));
        assert!(hit("weekly from:"));
        // Not an operator: searched as written.
        assert!(!hit("https://shop.example"));
        assert!(!hit("is:pinned"));
        assert!(!hit("-"), "a lone dash is a word");
    }

    #[test]
    fn words_apart_from_operators() {
        let s = Search::parse("from:shop invoice \"due date\" -draft is:unread");
        assert_eq!(
            s.text_terms(),
            (
                vec!["invoice".to_string(), "due date".to_string()],
                vec!["draft".to_string()]
            )
        );
        assert_eq!(s.text_query(), "invoice \"due date\" -draft");
        // The preview doesn't say "invoice", so the search alone misses it;
        // found in its text, the operators still decide.
        assert!(!s.matches(&mail()));
        assert!(s.matches_besides_text(&mail()));
        let mut read = mail();
        read.unread = false;
        assert!(!s.matches_besides_text(&read));
        assert!(!Search::parse("from:someone-else invoice").matches_besides_text(&mail()));
        assert_eq!(Search::parse("from:shop").text_terms(), (vec![], vec![]));
    }

    fn account(id: &str, email: &str, name: &str) -> Account {
        let mut a = Account::new(crate::manage::model::Provider::Imap);
        a.id = id.into();
        a.email = email.into();
        a.name = name.into();
        a
    }

    #[test]
    fn or_and_grouping() {
        assert!(hit("from:nobody OR from:shop"));
        assert!(hit("from:nobody | subject:weekly"));
        assert!(!hit("from:nobody OR from:someone"));
        // OR binds tighter than the AND between terms, as in Gmail.
        assert!(hit("weekly from:nobody OR from:shop"));
        assert!(!hit("invoice from:nobody OR from:shop"));
        assert!(hit("(from:nobody OR is:unread) weekly"));
        assert!(!hit("-(from:nobody OR is:unread)"));
        assert!(hit("-(from:nobody OR is:starred)"));
        assert!(hit("NOT is:starred"));
        assert!(!hit("NOT NOT is:starred"));
        assert!(hit("weekly AND report"));
        // A field before a group applies to each word inside it.
        assert!(hit("from:(nobody OR shop)"));
        assert!(!hit("from:(nobody OR someone)"));
        assert!(hit("subject:(weekly report)"));
        assert!(!hit("subject:(weekly -report)"));
        assert!(hit("subject:(\"weekly report\")"));
        // Lowercase `or`, a quoted "OR" and stray parentheses are words.
        assert!(!hit("from:nobody or from:shop"));
        assert!(!hit("from:nobody \"OR\" from:shop"));
        assert!(hit("(weekly"), "an unclosed group closes at the end");
        assert!(!hit(":)"));
        assert!(!hit("f(x)"));
        // Dangling operators narrow nothing.
        assert!(hit("OR weekly OR"));
        assert!(hit("weekly AND"));
        assert!(!hit("weekly NOT"), "a NOT with nothing after it is a word");
    }

    #[test]
    fn parsing_is_bounded() {
        let deep = format!("{}weekly{}", "(".repeat(10_000), ")".repeat(10_000));
        assert!(Search::parse(&deep).matches(&mail()) || !Search::parse(&deep).matches(&mail()));
        let nots = format!("{}is:starred", "NOT ".repeat(100_001));
        assert!(Search::parse(&nots).matches(&mail()));
        let many = "weekly ".repeat(10_000);
        let s = Search::parse(&many);
        assert!(s.text_terms().0.len() <= MAX_TERMS);
        assert!(s.matches(&mail()));
    }

    #[test]
    fn absolute_dates() {
        use chrono::NaiveDate;
        let at = |y, m, d, h: i64| day_start(NaiveDate::from_ymd_opt(y, m, d).unwrap()) + h * 3600;
        let mut m = mail();
        m.date = at(2026, 3, 5, 12);
        let found = |q: &str| Search::parse(q).matches(&m);
        assert!(found("after:2026-03-05") && found("after:2026/03/01"));
        assert!(!found("after:2026-03-06"));
        assert!(found("before:2026-03-06") && !found("before:2026-03-05"));
        assert!(found("since:2026-03"));
        assert!(found("on:2026-03-05") && found("on:2026-03") && found("date:2026"));
        assert!(!found("on:2026-03-04") && found("-on:2026-03-04"));
        assert!(found("after:2026-03-01 before:2026-04-01"));
        assert!(found("before:2026-01-01 OR after:2026-03"));
        assert!(found("before:2027") && !found("before:2026"));
        // Not a date: searched as written; still typing: nothing yet.
        assert_eq!(
            Search::parse("before:soon").root,
            Node::Term(Term::new(Field::Any, "before:soon"))
        );
        assert_eq!(
            Search::parse("after:2026-13-01").root,
            Node::Term(Term::new(Field::Any, "after:2026-13-01"))
        );
        assert_eq!(Search::parse("before:").root, Node::default());
        let mut now = mail();
        now.date = chrono::Utc::now().timestamp();
        assert!(Search::parse("after:today").matches(&now));
        assert!(Search::parse("after:yesterday").matches(&now));
        assert!(!Search::parse("before:today").matches(&now));
        // At servers: by date.
        let quote = |s: &str| Ok(format!("\"{s}\""));
        assert_eq!(
            Search::parse("after:2026-03-01 before:2026-04-01")
                .imap_criteria(&quote)
                .unwrap(),
            "SINCE 1-Mar-2026 BEFORE 1-Apr-2026"
        );
        assert_eq!(
            Search::parse("on:2026-03-05")
                .imap_criteria(&quote)
                .unwrap(),
            "SINCE 5-Mar-2026 BEFORE 6-Mar-2026"
        );
        let jmap = Search::parse("after:2026-03-01").jmap_conditions(false);
        assert_eq!(jmap[0]["after"], utc_date(at(2026, 3, 1, 0)));
        assert_eq!(
            Search::parse("before:2026-03-01").gmail_raw().unwrap(),
            format!("before:{}", at(2026, 3, 1, 0))
        );
    }

    #[test]
    fn sizes() {
        let mut m = mail();
        m.size = 3 * 1024 * 1024;
        let found = |q: &str| Search::parse(q).matches(&m);
        assert!(found("larger:2M") && !found("larger:3M") && !found("larger:4m"));
        assert!(found("smaller:4mb") && !found("smaller:3M"));
        assert!(found("size:1M") && !found("size:5M"), "size: is larger:");
        assert!(found("size:<5M") && !found("size:<1M"));
        assert!(found("size:>=3M") && found("size:<=3M") && !found("size:>3M"));
        assert!(found("larger:1.5M") && found("bigger:3000k"));
        assert!(found("larger:100") && found("-smaller:1k"));
        assert!(found("larger:10M OR smaller:4M"));
        assert_eq!(
            Search::parse("larger:huge").root,
            Node::Term(Term::new(Field::Any, "larger:huge"))
        );
        assert_eq!(bytes("99999999999G"), Some(i64::from(u32::MAX)));
        assert_eq!(bytes("1e9"), None);
        let quote = |s: &str| Ok(format!("\"{s}\""));
        assert_eq!(
            Search::parse("larger:1k -smaller:10")
                .imap_criteria(&quote)
                .unwrap(),
            "LARGER 1024 NOT (SMALLER 10)"
        );
        assert_eq!(
            Search::parse("larger:1k smaller:2k").jmap_conditions(false),
            [
                serde_json::json!({ "minSize": 1025 }),
                serde_json::json!({ "maxSize": 2048 })
            ]
        );
        assert_eq!(
            Search::parse("size:2k").gmail_raw().as_deref(),
            Some("larger:2048")
        );
    }

    #[test]
    fn folders_and_accounts() {
        use crate::manage::model::Folder;
        let mut sent = mail();
        sent.folder = Folder::Sent;
        sent.remote_folder = "Sent Items".into();
        let mut filed = mail();
        filed.folder = Folder::Other;
        filed.remote_folder = "Projects/2024".into();
        filed.account = "acct-2".into();
        let mut labelled = mail();
        labelled.set_labels(vec!["Receipts".into()]);
        assert!(Search::parse("in:sent").matches(&sent));
        assert!(Search::parse("folder:\"sent items\"").matches(&sent));
        assert!(!Search::parse("in:sent").matches(&mail()));
        assert!(Search::parse("in:inbox").matches(&mail()));
        assert!(Search::parse("folder:projects/2024").matches(&filed));
        assert!(Search::parse("folder:2024").matches(&filed));
        assert!(!Search::parse("folder:projects").matches(&filed));
        assert!(Search::parse("folder:receipts").matches(&labelled));
        assert!(Search::parse("in:anywhere").matches(&filed));
        assert!(Search::parse("-in:trash").matches(&filed));
        assert!(Search::parse("in:sent OR folder:2024").matches(&filed));
        // `in:` is a category where it names one.
        assert!(Search::parse("in:promo").wants_categories());
        assert!(!Search::parse("in:sent").wants_categories());

        let accounts = [
            account("acct-1", "ana@example.com", "Ana"),
            account("acct-2", "work@corp.example", "Work"),
        ];
        let mut own = mail();
        own.account = "acct-1".into();
        let s = Search::parse("account:corp").with_accounts(&accounts);
        assert!(s.matches(&filed) && !s.matches(&own));
        assert!(
            Search::parse("account:ana")
                .with_accounts(&accounts)
                .matches(&own)
        );
        assert!(
            Search::parse("-account:work")
                .with_accounts(&accounts)
                .matches(&own)
        );
        // Without the accounts, by id.
        assert!(Search::parse("account:acct-2").matches(&filed));
        // Which servers are worth asking.
        assert!(!s.may_match_account(&accounts[0]) && s.may_match_account(&accounts[1]));
        let either = Search::parse("account:ana OR from:shop").with_accounts(&accounts);
        assert!(either.may_match_account(&accounts[1]));
        assert!(Search::parse("weekly").may_match_account(&accounts[0]));
        assert!(Search::parse("account:corp").may_match_account(&accounts[1]));
        // Servers aren't asked; what they find is narrowed down here.
        let quote = |s: &str| Ok(format!("\"{s}\""));
        let q = Search::parse("folder:2024 account:corp report").with_accounts(&accounts);
        assert_eq!(q.imap_criteria(&quote).unwrap(), "TEXT \"report\"");
        assert_eq!(
            q.jmap_conditions(false),
            [serde_json::json!({ "text": "report" })]
        );
        assert!(q.matches_kinds(&filed) && !q.matches_kinds(&own));
    }

    /// An OR with a side a server can't be asked can't be asked at all:
    /// the server finds more, which is narrowed down here.
    #[test]
    fn server_criteria_with_or() {
        use serde_json::json;
        let quote = |s: &str| Ok(format!("\"{s}\""));
        assert_eq!(
            Search::parse("from:ana OR from:bo OR subject:hi")
                .imap_criteria(&quote)
                .unwrap(),
            "OR FROM \"ana\" OR FROM \"bo\" SUBJECT \"hi\""
        );
        assert_eq!(
            Search::parse("(from:ana is:unread) OR -subject:hi report")
                .imap_criteria(&quote)
                .unwrap(),
            "OR (FROM \"ana\" UNSEEN) NOT (SUBJECT \"hi\") TEXT \"report\""
        );
        assert_eq!(
            Search::parse("-(from:ana OR from:bo)")
                .imap_criteria(&quote)
                .unwrap(),
            "NOT (OR FROM \"ana\" FROM \"bo\")"
        );
        let mixed = Search::parse("category:social OR from:ana report");
        assert_eq!(mixed.imap_criteria(&quote).unwrap(), "TEXT \"report\"");
        assert_eq!(mixed.jmap_conditions(false), [json!({ "text": "report" })]);
        assert_eq!(
            Search::parse("from:ana OR from:bo").jmap_conditions(false),
            [json!({ "operator": "OR", "conditions": [{ "from": "ana" }, { "from": "bo" }] })]
        );
        assert_eq!(
            Search::parse("-(from:ana is:unread)").jmap_conditions(false),
            [json!({ "operator": "NOT", "conditions": [
                { "operator": "AND", "conditions": [{ "from": "ana" }, { "notKeyword": "$seen" }] }
            ] })]
        );
        // Gmail's syntax, and KQL.
        assert_eq!(
            Search::parse("from:\"Ana López\" OR -is:unstarred is:unread report")
                .gmail_raw()
                .as_deref(),
            Some("(from:\"ana lópez\" OR is:starred) is:unread report")
        );
        assert_eq!(
            Search::parse("filename:pdf -(label:work OR has:attachment)")
                .gmail_raw()
                .as_deref(),
            Some("filename:pdf -(label:work OR has:attachment)")
        );
        assert_eq!(Search::parse("folder:x is:signed").gmail_raw(), None);
        assert_eq!(
            Search::parse("from:ana OR subject:hi -report is:unread")
                .kql()
                .as_deref(),
            Some("(from:ana OR subject:hi) AND NOT report")
        );
        assert_eq!(Search::parse("is:unread").kql(), None);
    }

    /// What a server wasn't asked is checked on what it found; its text
    /// (which only the server saw) is taken as found.
    #[test]
    fn server_results_are_narrowed_down() {
        let mut read = mail();
        read.unread = false;
        let s = Search::parse("is:unread nowhere-in-the-preview");
        assert!(s.keeps(&mail(), Dialect::Kql) && !s.keeps(&read, Dialect::Kql));
        assert!(s.keeps(&read, Dialect::Jmap), "the server was asked");
        assert!(s.narrows(Dialect::Kql) && !s.narrows(Dialect::Jmap));
        let either = Search::parse("is:unread OR nowhere");
        assert!(
            either.keeps(&read, Dialect::Kql),
            "the word may be in its text"
        );
        let folder = Search::parse("in:sent");
        assert!(!folder.keeps(&mail(), Dialect::Imap(ImapSearch::default())));
        assert!(folder.narrows(Dialect::Gmail));
        // Unknown accounts aren't checked.
        assert!(Search::parse("account:x").keeps(&mail(), Dialect::Jmap));
    }

    #[test]
    fn words_in_alternatives_are_asked_of_the_text_index_and_servers() {
        let s = Search::parse("invoice (draft OR final) -spam from:shop");
        assert_eq!(
            s.text_terms(),
            (vec!["invoice".to_string()], vec!["spam".to_string()])
        );
        // Servers are asked for the words with their OR, not the rest.
        assert_eq!(s.text_query(), "invoice (draft OR final) -spam");
        assert_eq!(
            Search::parse("(draft OR from:ana) invoice").text_query(),
            "invoice"
        );
        // Read back as written.
        let q = Search::parse("\"from:x\" \"-y\" \"a (b)\" plain").text_query();
        assert_eq!(q, "\"from:x\" \"-y\" \"a (b)\" plain");
        assert_eq!(
            Search::parse(&q).text_terms().0,
            ["from:x", "-y", "a (b)", "plain"]
        );
        // What a server found for its words: the rest decides.
        let mut hits = TextHits::default();
        hits.add_found(["1".to_string()]);
        assert!(s.matches_with_text(&mail(), Some(&hits)));
        let mut other = mail();
        other.from = "ana@example.com".into();
        other.sender = "Ana".into();
        assert!(!s.matches_with_text(&other, Some(&hits)));
        assert!(!s.matches_with_text(&mail(), None));
    }

    #[test]
    fn mail_close_in_meaning_matches_where_the_rest_does() {
        let s = Search::parse("flight confirmation from:shop");
        // The words found nothing.
        let mut hits = s
            .look_up_text(&mut |_, _| Ok(Vec::new()), &mut |_| Ok(HashSet::new()))
            .unwrap();
        assert!(!s.matches_with_text(&mail(), Some(&hits)));
        assert!(hits.candidates().is_some_and(|c| c.is_empty()));
        hits.add_similar(["1".to_string()]);
        assert!(s.matches_with_text(&mail(), Some(&hits)));
        assert_eq!(hits.similar_only(), 1);
        // The operators still decide.
        let mut other = mail();
        other.from = "ana@example.com".into();
        other.sender = "Ana".into();
        assert!(!s.matches_with_text(&other, Some(&hits)));
        // Found by meaning, it can match as those holding the words can.
        assert!(hits.candidates().is_some_and(|c| c.contains("1")));
        // Kept when the index is looked in again.
        let mut later = TextHits::default();
        later.merge(&hits);
        assert!(s.matches_with_text(&mail(), Some(&later)));
    }

    #[test]
    fn the_text_index_is_asked_about_each_alternative() {
        let s = Search::parse("invoice (draft OR final) -spam");
        assert!(s.wants_text_lookup());
        assert!(!Search::parse("x from:ana").wants_text_lookup());
        assert!(
            !Search::parse("x OR y").wants_text_lookup(),
            "a letter each"
        );
        assert!(Search::parse("ab OR y").wants_text_lookup());
        assert!(
            Search::parse("x (y OR z)").wants_text_lookup(),
            "x and y, x and z"
        );
        assert!(!Search::parse("from:ana OR is:unread").wants_text_lookup());
        // A fake index: message 1's text says "invoice final", 2's "invoice
        // draft spam", 3's "draft".
        let texts = [
            ("1", "invoice final"),
            ("2", "invoice draft spam"),
            ("3", "draft"),
        ];
        let mut asked = Vec::new();
        let hits = s
            .look_up_text(
                &mut |with, without| {
                    asked.push((with.to_vec(), without.to_vec()));
                    Ok(texts
                        .iter()
                        .filter(|(_, t)| {
                            with.iter().all(|w| t.contains(w.as_str()))
                                && !without.iter().any(|w| t.contains(w.as_str()))
                        })
                        .map(|(id, _)| id.to_string())
                        .collect())
                },
                &mut |_| panic!("no body: term"),
            )
            .unwrap();
        assert_eq!(
            asked,
            [
                (vec!["invoice".into()], vec!["spam".into()]),
                (vec!["invoice".into(), "draft".into()], vec!["spam".into()]),
                (vec!["invoice".into(), "final".into()], vec!["spam".into()]),
            ]
        );
        let plain = |id: &str| Mail {
            id: id.into(),
            subject: "Hello".into(),
            ..Mail::default()
        };
        let found: Vec<&str> = ["1", "2", "3"]
            .into_iter()
            .filter(|id| s.matches_with_text(&plain(id), Some(&hits)))
            .collect();
        assert_eq!(found, ["1"]);
        // Excluded within a group: looked up too.
        let n = Search::parse("invoice -(final OR nothing)");
        let hits = n
            .look_up_text(
                &mut |with, without| {
                    Ok(texts
                        .iter()
                        .filter(|(_, t)| {
                            with.iter().all(|w| t.contains(w.as_str()))
                                && !without.iter().any(|w| t.contains(w.as_str()))
                        })
                        .map(|(id, _)| id.to_string())
                        .collect())
                },
                &mut |_| panic!("no body: term"),
            )
            .unwrap();
        let found: Vec<&str> = ["1", "2", "3"]
            .into_iter()
            .filter(|id| n.matches_with_text(&plain(id), Some(&hits)))
            .collect();
        assert_eq!(found, ["2"]);
        // What was found earlier stays.
        let mut later = TextHits::default();
        later.merge(&hits);
        assert_eq!(later, hits);
    }

    #[test]
    fn the_folder_and_time_a_search_needs() {
        use crate::manage::model::Folder;
        assert_eq!(
            Search::parse("report in:sent").required_folder(),
            Some(FolderName::Standard(Folder::Sent))
        );
        assert_eq!(
            Search::parse("in:anywhere").required_folder(),
            Some(FolderName::Standard(Folder::All))
        );
        let named = Search::parse("folder:2024").required_folder().unwrap();
        assert_eq!(named, FolderName::Named("2024".into()));
        assert!(named.names("Projects/2024") && !named.names("Projects"));
        assert_eq!(Search::parse("in:sent OR in:trash").required_folder(), None);
        assert_eq!(Search::parse("-in:sent").required_folder(), None);
        assert_eq!(Search::parse("in:promo").required_folder(), None);

        let s = Search::parse("after:2026-03-01 newer:100000d report");
        assert_eq!(
            s.received_since(),
            Some(day_start(
                chrono::NaiveDate::from_ymd_opt(2026, 3, 1).unwrap()
            ))
        );
        let on = Search::parse("on:2026-03-05");
        assert_eq!(
            on.received_since(),
            Some(day_start(
                chrono::NaiveDate::from_ymd_opt(2026, 3, 5).unwrap()
            ))
        );
        assert_eq!(
            Search::parse("after:2026 OR is:unread").received_since(),
            None
        );
        assert_eq!(Search::parse("-after:2026").received_since(), None);
    }

    /// A sent message with a Bcc, a text and a file, downloaded.
    fn sent_with_file() -> Mail {
        let mut m = Mail {
            id: "sent".into(),
            from: "me@example.com".into(),
            to: "ana@example.com".into(),
            subject: "Quarterly numbers".into(),
            snippet: "Here are the numbers".into(),
            body: "Here are the numbers. The invoice is attached.".into(),
            has_attachments: true,
            ..Mail::default()
        };
        m.set_bcc("Boss <boss@example.com>");
        m.set_attachments(vec![crate::manage::model::Attachment {
            name: "Invoice-2026.PDF".into(),
            size: 1000,
            mime: "application/pdf".into(),
            part: 1,
            section: String::new(),
            encoding: String::new(),
        }]);
        m
    }

    #[test]
    fn bcc_body_and_filename_match_here() {
        let m = sent_with_file();
        for hit in [
            "bcc:boss",
            "bcc:<boss@example.com>",
            "body:invoice",
            "body:\"invoice is attached\"",
            "filename:invoice",
            "filename:pdf",
            "filename:2026.pdf",
            "attachment:invoice",
            "-filename:docx",
            "-bcc:ana",
            "filename:(docx OR pdf)",
        ] {
            assert!(Search::parse(hit).matches(&m), "{hit}");
        }
        for miss in [
            "bcc:ana",
            // The subject isn't the text.
            "body:quarterly",
            "body:boss",
            "filename:numbers",
            "filename:docx",
            "-filename:pdf",
            "-body:invoice",
        ] {
            assert!(!Search::parse(miss).matches(&m), "{miss}");
        }
        // Without its text here, its preview tells.
        let listed = Mail {
            body: crate::manage::model::OptText::NONE,
            ..sent_with_file()
        };
        assert!(Search::parse("body:numbers").matches(&listed));
        assert!(!Search::parse("body:attached").matches(&listed));
        // Mail without files has no file of any name.
        assert!(!Search::parse("filename:pdf").matches(&Mail::default()));
        // `body:` and `filename:` alone, with nothing after them: nothing yet.
        assert_eq!(Search::parse("body:").root, Node::default());
        assert_eq!(Search::parse("filename:").root, Node::default());
        assert_eq!(Search::parse("bcc:").root, Node::default());
    }

    #[test]
    fn bcc_body_and_filename_at_servers() {
        let quote = |s: &str| Ok(format!("\"{s}\""));
        let s = Search::parse("bcc:boss body:invoice");
        assert_eq!(
            s.imap_criteria(&quote).unwrap(),
            "BCC \"boss\" BODY \"invoice\""
        );
        assert_eq!(
            s.imap_criteria_with(
                &quote,
                ImapSearch {
                    fuzzy: true,
                    ..ImapSearch::default()
                }
            )
            .unwrap(),
            "BCC \"boss\" FUZZY (BODY \"invoice\")"
        );
        assert_eq!(
            s.jmap_conditions(false),
            [
                serde_json::json!({ "bcc": "boss" }),
                serde_json::json!({ "body": "invoice" })
            ]
        );
        assert_eq!(s.kql().as_deref(), Some("bcc:boss AND body:invoice"));
        // Gmail has no body operator: the word, narrowed down here.
        assert_eq!(s.gmail_raw().as_deref(), Some("bcc:boss invoice"));
        assert!(s.narrows(Dialect::Gmail) && !s.narrows(Dialect::Kql));

        let f = Search::parse("filename:\"my report.pdf\"");
        assert_eq!(f.gmail_raw().as_deref(), Some("filename:\"my report.pdf\""));
        assert_eq!(f.kql().as_deref(), Some("attachment:\"my report.pdf\""));
        // IMAP and JMAP can't ask for a file's name: mail that may have
        // files, narrowed down here where its files are known.
        assert_eq!(
            f.imap_criteria(&quote).unwrap(),
            "OR HEADER Content-Type \"multipart/\" NOT HEADER Content-Type \"text/\""
        );
        assert_eq!(
            f.jmap_conditions(false),
            [serde_json::json!({ "hasAttachment": true })]
        );
        let imap = Dialect::Imap(ImapSearch::default());
        assert!(f.narrows(imap) && f.narrows(Dialect::Jmap) && !f.narrows(Dialect::Gmail));
        let pdf = Search::parse("filename:pdf");
        let with_pdf = sent_with_file();
        let mut with_doc = sent_with_file();
        with_doc.set_attachments(vec![crate::manage::model::Attachment {
            name: "notes.docx".into(),
            mime: "application/vnd.openxmlformats-officedocument.wordprocessingml.document".into(),
            ..with_pdf.attachments()[0].clone()
        }]);
        // Only headers listed: its files aren't known, so it's kept.
        let headers_only = Mail {
            has_attachments: false,
            ..Mail::default()
        };
        assert!(pdf.keeps(&with_pdf, imap));
        assert!(!pdf.keeps(&with_doc, imap));
        assert!(pdf.keeps(&headers_only, imap));
        // A downloaded message without files is known to have none.
        let no_files = Mail {
            body: "Hi".into(),
            ..Mail::default()
        };
        assert!(!pdf.keeps(&no_files, Dialect::Jmap));
        // Gmail asked for the name itself: taken as it found it.
        assert!(pdf.keeps(&with_doc, Dialect::Gmail));
        // Gmail's word for `body:`: checked where the text is here.
        let b = Search::parse("body:quarterly");
        assert!(
            !b.keeps(&with_pdf, Dialect::Gmail),
            "only the subject has it"
        );
        assert!(b.keeps(&headers_only, Dialect::Gmail), "no text to tell");
        assert!(b.keeps(&with_pdf, Dialect::Jmap), "asked exactly");
    }

    /// What a server is asked for more widely than it matches (a file's
    /// name over IMAP, the words for Gmail's `body:`, subjects for code
    /// mail) can't be excluded there: that would leave out mail that
    /// matches. Nothing is asked, and it is narrowed down here.
    #[test]
    fn what_is_asked_more_widely_is_not_excluded_at_servers() {
        let quote = |s: &str| Ok(format!("\"{s}\""));
        let f = Search::parse("-filename:pdf from:ana");
        assert_eq!(f.imap_criteria(&quote).unwrap(), "FROM \"ana\"");
        assert_eq!(
            f.jmap_conditions(false),
            [serde_json::json!({ "from": "ana" })]
        );
        assert_eq!(f.gmail_raw().as_deref(), Some("-filename:pdf from:ana"));
        assert_eq!(f.kql().as_deref(), Some("NOT attachment:pdf AND from:ana"));
        let b = Search::parse("-body:draft");
        assert_eq!(b.gmail_raw(), None);
        assert_eq!(b.kql().as_deref(), Some("NOT body:draft"));
        assert_eq!(b.imap_criteria(&quote).unwrap(), "NOT (BODY \"draft\")");
        // A group with a side the server can't be asked: not excluded either.
        let g = Search::parse("-(folder:work subject:report)");
        assert_eq!(g.imap_criteria(&quote).unwrap(), "ALL");
        assert!(g.jmap_conditions(false).is_empty());
        // Wider but not negated: asked as it is.
        let or = Search::parse("filename:pdf OR from:ana");
        assert!(
            or.imap_criteria(&quote)
                .unwrap()
                .starts_with("OR OR HEADER Content-Type")
        );
    }

    /// `body:` and `filename:` ask of a message's contents, which mail
    /// listed only by its headers doesn't have: the local index's text is
    /// asked about `body:`, and servers about both, as about words.
    #[test]
    fn body_and_filename_are_looked_up_as_contents() {
        let s = Search::parse("body:invoice from:ana");
        assert!(s.wants_text_lookup());
        assert!(Search::parse("filename:pdf").wants_text_lookup());
        assert!(!Search::parse("bcc:boss").wants_text_lookup());
        assert_eq!(s.text_query(), "body:invoice");
        assert_eq!(
            Search::parse("filename:\"a b.pdf\" OR report is:unread").text_query(),
            "(filename:\"a b.pdf\" OR report)"
        );
        // Read back as it was.
        assert_eq!(
            Search::parse(&Search::parse("filename:\"a b.pdf\"").text_query()),
            Search::parse("filename:\"a b.pdf\"")
        );
        let mut asked = Vec::new();
        let hits = s
            .look_up_text(&mut |_, _| panic!("no words"), &mut |phrase| {
                asked.push(phrase.to_owned());
                Ok(["2".to_owned()].into_iter().collect())
            })
            .unwrap();
        assert_eq!(asked, ["invoice"]);
        let listed = |id: &str| Mail {
            id: id.into(),
            from: "ana@example.com".into(),
            snippet: "Hello".into(),
            ..Mail::default()
        };
        assert!(!s.matches_with_text(&listed("1"), Some(&hits)));
        assert!(s.matches_with_text(&listed("2"), Some(&hits)));
        // Found by a server for mail whose text isn't here: the rest decides.
        let mut found = TextHits::default();
        found.add_found(["3".to_owned()]);
        assert!(s.matches_with_text(&listed("3"), Some(&found)));
        let other = Mail {
            from: "bo@example.com".into(),
            ..listed("3")
        };
        assert!(!s.matches_with_text(&other, Some(&found)));
        // Merged with what was found before.
        let mut later = TextHits::default();
        later.merge(&hits);
        assert_eq!(later, hits);
        // One letter: the preview decides, no lookup.
        let one = Search::parse("body:x");
        let mut looked = false;
        one.look_up_text(&mut |_, _| Ok(Vec::new()), &mut |_| {
            looked = true;
            Ok(HashSet::new())
        })
        .unwrap();
        assert!(!looked);
        // Bounded: each phrase once, at most `MAX_LOOKUPS` in all.
        let many: Vec<String> = (0..MAX_LOOKUPS + 10)
            .map(|i| format!("body:w{i}"))
            .collect();
        let many = Search::parse(&format!("{} body:w0", many.join(" OR ")));
        assert_eq!(many.body_words(MAX_LOOKUPS).len(), MAX_LOOKUPS);
    }

    #[test]
    fn bcc_is_kept_with_the_message() {
        let m = sent_with_file();
        let json = serde_json::to_string(&m).unwrap();
        let back: Mail = serde_json::from_str(&json).unwrap();
        assert_eq!(back.bcc(), "Boss <boss@example.com>");
        // None: nothing more is kept, nor anything allocated.
        let plain = Mail::default();
        assert!(!serde_json::to_string(&plain).unwrap().contains("bcc"));
        let mut cleared = sent_with_file();
        cleared.set_bcc("");
        assert_eq!(cleared.bcc(), "");
    }

    #[test]
    fn save_dates_are_asked_where_the_server_keeps_them() {
        let quote = |s: &str| Ok(format!("\"{s}\""));
        let s = Search::parse("saved-after:2026-03-01 saved-before:2026-04-01");
        let can = ImapSearch {
            savedate: true,
            ..ImapSearch::default()
        };
        let asked = s.imap_criteria_with(&quote, can).unwrap();
        assert!(
            asked.starts_with("SAVEDSINCE ") && asked.contains(" SAVEDBEFORE "),
            "{asked}"
        );
        // Elsewhere nothing is asked, and it's checked here.
        assert_eq!(s.imap_criteria(&quote).unwrap(), "ALL");
        assert!(s.jmap_conditions(false).is_empty());
        // By when it was put in its folder, else when it arrived.
        let march = day_start(days("2026-03-10").unwrap().0);
        let january = day_start(days("2026-01-10").unwrap().0);
        let mut m = Mail {
            date: january,
            ..Mail::default()
        };
        assert!(!s.matches(&m));
        m.set_saved(march);
        assert!(s.matches(&m));
        let arrived = Mail {
            date: march,
            ..Mail::default()
        };
        assert!(s.matches(&arrived));
        // One day.
        assert!(Search::parse("saved:2026-03-10").matches(&m));
        assert!(!Search::parse("saved:2026-03-11").matches(&m));
        assert!(!Search::parse("saved-before:2026-03-10").matches(&m));
    }
}
