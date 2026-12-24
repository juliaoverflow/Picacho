//! Server-side filters and vacation replies: a ManageSieve client (RFC
//! 5804) and the Sieve script (RFC 5228, vacation RFC 5230, imap4flags RFC
//! 5232, mailboxid RFC 9042, processcalendar RFC 9671, extlists RFC 6134 in
//! `sieve_lists`, enotify RFC 5435 in `sieve_notify`, redirect-dsn RFC 6009
//! in `sieve_delivery`, snooze in `sieve_snooze`) that Picacho writes
//! for its rules.
//!
//! Picacho keeps its rules in a script of its own, `picacho`, whose first
//! line carries them as JSON so they can be read back exactly; the Sieve
//! below it is generated from them. A script someone else made stays as it
//! is: where the server has `include`, Picacho's script runs it first;
//! otherwise turning Picacho's on means turning that one off, which the
//! settings say before saving.
//!
//! For what the rules can't say (variables, notifications, `spamtest`,
//! extensions the server adds), Picacho's script can be written by hand
//! instead (`Filters::raw`): its last line then marks it as such (last,
//! so the lines the server's errors name are the editor's), and the rest
//! is uploaded as written, after Picacho checks its grammar and the
//! extensions it requires (`sieve_parse::check`) and the server checks
//! the rest (CHECKSCRIPT).
pub use super::sieve_notify::Notice;
pub use super::sieve_snooze::Snooze;
use crate::sync::{sasl, wire::Wire};
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read, Write};

/// ManageSieve's registered port.
pub const PORT: u16 = 4190;
/// The script Picacho writes.
pub const SCRIPT: &str = "picacho";
const MARKER: &str = "# Picacho filters: ";
/// The last line of Picacho's script when it was written by hand.
const RAW_MARKER: &str = "# Picacho filters, written by hand";
/// The longest script written by hand that Picacho uploads, in bytes:
/// under the 1 MiB it reads back from a server (`Session::literal`), and
/// past what servers usually allow (Dovecot's default is 1 MiB, Cyrus's
/// 32 KiB), which they say themselves.
pub const MAX_SCRIPT: usize = 512 * 1024;
/// The most of one answer kept (its words, every script listed and one
/// script's text among them), and its most lines.
const MAX_RESPONSE: usize = 8 * 1024 * 1024;
const MAX_RESPONSE_LINES: usize = 200_000;

/// Which part of a message a rule looks at.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Field {
    #[default]
    From,
    To,
    Subject,
    /// To or Cc.
    Recipients,
    /// The List-Id header: mail from a mailing list.
    List,
    /// The message's text (Sieve `body`, RFC 5173).
    Body,
    /// The message's size in kilobytes, over the value (Sieve `size`).
    LargerThan,
    /// A header named in the rule's `header` (RFC 5228 §5.7).
    Header,
    /// The address mail was delivered to (Sieve `envelope "to"`), which
    /// for mail sent as Bcc or by a list differs from To.
    DeliveredTo,
    /// The message's size in kilobytes, under the value (Sieve `size
    /// :under`).
    SmallerThan,
    /// It has attachments (no value; Sieve's `mime` extension, RFC 5703).
    Attachment,
    /// The Cc header alone.
    Cc,
    /// The Bcc header alone (where mail arrives with one; Tuta keeps it).
    Bcc,
}
impl Field {
    pub const ALL: [Self; 13] = [
        Self::From,
        Self::To,
        Self::Cc,
        Self::Bcc,
        Self::Recipients,
        Self::Subject,
        Self::List,
        Self::Body,
        Self::LargerThan,
        Self::SmallerThan,
        Self::Attachment,
        Self::Header,
        Self::DeliveredTo,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::From => t!("sync-sieve-from"),
            Self::To => t!("sync-sieve-to"),
            Self::Recipients => t!("sync-sieve-to-or-cc"),
            Self::Cc => t!("sync-sieve-cc"),
            Self::Bcc => t!("sync-sieve-bcc"),
            Self::Subject => t!("sync-sieve-subject"),
            Self::List => t!("sync-sieve-mailing-list"),
            Self::Body => t!("sync-sieve-text"),
            Self::LargerThan => t!("sync-sieve-larger-than-kb"),
            Self::Header => t!("sync-sieve-header"),
            Self::DeliveredTo => t!("sync-sieve-delivered-to"),
            Self::SmallerThan => t!("sync-sieve-smaller-than-kb"),
            Self::Attachment => t!("sync-sieve-has-attachments"),
        }
    }
    /// The Sieve extension it needs, if any.
    pub fn needs(self) -> Option<&'static str> {
        match self {
            Self::Body => Some("body"),
            Self::DeliveredTo => Some("envelope"),
            Self::Attachment => Some("mime"),
            _ => None,
        }
    }
    /// Whether its tests compare a value (`Attachment`'s doesn't).
    pub fn has_value(self) -> bool {
        self != Self::Attachment
    }
    /// Whether its value is a size, compared by itself rather than `Match`.
    pub fn is_size(self) -> bool {
        matches!(self, Self::LargerThan | Self::SmallerThan)
    }
    /// Whether it holds addresses, to look for in an address book.
    pub fn is_address(self) -> bool {
        matches!(
            self,
            Self::From | Self::To | Self::Cc | Self::Bcc | Self::Recipients | Self::DeliveredTo
        )
    }
}
/// How a rule's value is compared (RFC 5228 §2.7.1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Match {
    #[default]
    Contains,
    Is,
    /// With `*` and `?` wildcards.
    Matches,
    /// A regular expression (the `regex` extension).
    Regex,
    /// In a list the server has, named by the value: an address book, as a
    /// rule (the `extlists` extension, RFC 6134).
    List,
}
impl Match {
    pub const ALL: [Self; 5] = [
        Self::Contains,
        Self::Is,
        Self::Matches,
        Self::Regex,
        Self::List,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Contains => t!("sync-sieve-contains"),
            Self::Is => t!("sync-sieve-is"),
            Self::Matches => t!("sync-sieve-matches"),
            Self::Regex => t!("sync-sieve-matches-the-pattern"),
            Self::List => t!("sync-sieve-address-book"),
        }
    }
    /// Its name in messages that choose words by it (`filters-rule`).
    pub fn key(self) -> &'static str {
        match self {
            Self::Contains => "contains",
            Self::Is => "is",
            Self::Matches => "matches",
            Self::Regex => "pattern",
            Self::List => "list",
        }
    }
    fn tag(self) -> &'static str {
        match self {
            Self::Contains => ":contains",
            Self::Is => ":is",
            Self::Matches => ":matches",
            Self::Regex => ":regex",
            Self::List => ":list",
        }
    }
}
/// What a rule does with matching mail.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Act {
    /// Into one of the account's folders, by its server name.
    #[default]
    Inbox,
    Folder(String),
    MarkRead,
    Star,
    /// Thrown away; it never arrives.
    Discard,
    /// Sent on to another address (`redirect`; with `copy`, a copy goes
    /// and the message is kept too).
    Redirect(String),
    /// Refused, with this reason sent back (`reject`, RFC 5429).
    Reject(String),
    /// Given a label (an IMAP keyword, imap4flags).
    Label(String),
    /// The invitations, updates and cancellations it carries change the
    /// person's calendar on the server (`processcalendar`, RFC 9671).
    Calendar(CalendarOptions),
    /// Another address is told of it by mail (`notify`, RFC 5436).
    Notify(Notice),
    /// Out of the way until a time of day, then back in the inbox, or in
    /// the folder the same rule names (`snooze`).
    Snooze(Snooze),
}
impl Act {
    /// Whether it only marks the message (imap4flags), wherever it goes.
    pub(super) fn sets_flags(&self) -> bool {
        matches!(self, Self::MarkRead | Self::Star | Self::Label(_))
    }
}
/// How `Act::Calendar` treats what it reads (RFC 9671 §4).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CalendarOptions {
    /// Events with no attendees too (published events, a booking's
    /// itinerary), not only invitations naming the person (`:allowpublic`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub allow_public: bool,
    /// Only events already on the calendar change; none is added
    /// (`:updatesonly`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub updates_only: bool,
    /// A cancelled event is removed rather than marked cancelled
    /// (`:deletecancelled`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub delete_cancelled: bool,
}
/// One more test of a rule, beside its first (`Rule::more`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Test {
    pub field: Field,
    pub value: String,
    #[serde(default)]
    pub matching: Match,
    #[serde(default)]
    pub negate: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub header: String,
}

/// One filter: mail whose `field` contains `value` gets `act`. With
/// `more` tests, all must match (`allof`), or one (`anyof`, with `any`);
/// with `also`, more actions follow `act`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rule {
    pub field: Field,
    pub value: String,
    pub act: Act,
    /// Tests beside the first (`field`, `value`…).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub more: Vec<Test>,
    /// One test matching is enough, rather than all.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub any: bool,
    /// Actions after `act`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub also: Vec<Act>,
    /// How `value` is compared.
    #[serde(default)]
    pub matching: Match,
    /// The rule applies when the test doesn't match (`not`).
    #[serde(default)]
    pub negate: bool,
    /// For `Field::Header`: the header's name.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub header: String,
    /// With `Act::Redirect`, the message is also kept (`:copy`, RFC 3894).
    #[serde(default)]
    pub keep_copy: bool,
    /// With `Act::Redirect`, nobody is told if the message can't be
    /// delivered there (`:notify "NEVER"`, RFC 6009).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub no_failure_notices: bool,
    /// No later rule applies to mail this one matched.
    #[serde(default)]
    pub stop: bool,
}
impl Rule {
    /// Its first test, as a `Test`.
    pub fn first_test(&self) -> Test {
        Test {
            field: self.field,
            value: self.value.clone(),
            matching: self.matching,
            negate: self.negate,
            header: self.header.clone(),
        }
    }
    /// Every test, the first first.
    pub fn tests(&self) -> Vec<Test> {
        std::iter::once(self.first_test())
            .chain(self.more.iter().cloned())
            .collect()
    }
    /// Every action, in order.
    pub fn acts(&self) -> impl Iterator<Item = &Act> {
        std::iter::once(&self.act).chain(self.also.iter())
    }
    /// Makes `tests` its tests (the first in the rule's own fields).
    pub fn set_tests(&mut self, mut tests: Vec<Test>) {
        if tests.is_empty() {
            return;
        }
        let first = tests.remove(0);
        self.field = first.field;
        self.value = first.value;
        self.matching = first.matching;
        self.negate = first.negate;
        self.header = first.header;
        self.more = tests;
        if self.more.is_empty() {
            self.any = false;
        }
    }
    /// Makes `acts` its actions.
    pub fn set_acts(&mut self, mut acts: Vec<Act>) {
        if acts.is_empty() {
            return;
        }
        self.act = acts.remove(0);
        self.also = acts;
    }
}

/// An automatic reply while away.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Vacation {
    pub on: bool,
    pub subject: String,
    pub body: String,
    /// Each sender gets the reply at most once in this many days.
    pub days: u32,
    /// First and last day it answers (YYYY-MM-DD), where the server can
    /// tell dates (Sieve `date`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until: Option<String>,
    /// The time zone `from` and `until` are days in (RFC 5260 §4.3
    /// `:zone`, as `+0100`); the server's own where empty.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub zone: String,
    /// The reply's From (RFC 5230 §4.4 `:from`); the server picks where
    /// empty.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub sender: String,
    /// Each sender gets the reply at most once in this many seconds, where
    /// set (RFC 6131 `:seconds`, the `vacation-seconds` extension) rather
    /// than in `days`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seconds: Option<u32>,
    /// `body` is a whole MIME entity, headers and all (RFC 5230 §5.8
    /// `:mime`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub mime: bool,
    /// A copy of each reply goes to this folder (RFC 8580 `:fcc`).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub fcc: String,
    /// The formatted reply a JMAP server keeps beside the text
    /// (VacationResponse's `htmlBody`, RFC 8621 §8), and the text it was
    /// read with: while `body` is still that, the HTML stays as it is.
    /// Kept when the filters wait offline; never in a script's JSON line
    /// (`script`): Sieve's reply here is text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub html: Option<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub html_for: String,
}
/// Everything Picacho's script says.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Filters {
    pub rules: Vec<Rule>,
    pub vacation: Vacation,
    /// Another script run first (`include`), so turning Picacho's on
    /// doesn't turn it off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include: Option<String>,
    /// Picacho's script as written by hand, in place of the one `rules`,
    /// `vacation` and `include` make (Settings → Filters → Script). Never
    /// in the JSON line: such a script has none.
    #[serde(skip)]
    pub raw: Option<String>,
    /// Turn off the JMAP server's own away reply (VacationResponse) when
    /// these are saved: its reply was taken into Picacho's. Kept when the
    /// filters wait offline; never in a script's JSON line.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub server_reply_off: bool,
    /// The permanent id of each folder the rules and the away reply's copy
    /// file into, by its name (RFC 8474's MAILBOXID, a JMAP mailbox's id):
    /// where the server has `mailboxid` (RFC 9042) mail goes to the same
    /// folder after it is renamed, and the rules follow the rename
    /// (`follow_renames`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub mailbox_ids: BTreeMap<String, String>,
}
impl Filters {
    /// Whether there's nothing for the server to run: no rules and no
    /// vacation reply, or a script written by hand with no commands.
    pub fn is_empty(&self) -> bool {
        match &self.raw {
            Some(text) => !has_commands(text) && super::sieve_parse::check(text, &[]).is_ok(),
            None => self.rules.is_empty() && !self.vacation.on,
        }
    }
}
/// Whether a script has anything but comments and white space.
fn has_commands(text: &str) -> bool {
    let mut rest = text;
    loop {
        rest = rest.trim_start();
        if let Some(after) = rest.strip_prefix('#') {
            rest = after.split_once('\n').map_or("", |(_, r)| r);
        } else if let Some(after) = rest.strip_prefix("/*") {
            rest = after.split_once("*/").map_or("", |(_, r)| r);
        } else {
            return !rest.is_empty();
        }
    }
}
/// What the server said of a script it checked (CHECKSCRIPT,
/// SieveScript/validate).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Checked {
    /// Its warnings (RFC 5804 §1.3 WARNINGS), where it gave any.
    pub warnings: Option<String>,
    /// The server checked it; otherwise (a server from before RFC 5804)
    /// only Picacho did.
    pub by_server: bool,
}
/// What the server has, as read when Settings opens.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct State {
    pub filters: Filters,
    /// Sieve extensions the server has (fileinto, vacation…).
    pub extensions: Vec<String>,
    /// The active script, if it isn't Picacho's.
    pub other_active: Option<String>,
    /// Picacho's script is the active one.
    pub active: bool,
    /// The server has no Sieve, only an automatic reply while away (JMAP's
    /// VacationResponse): no rules, and no choice of how often it answers.
    pub vacation_only: bool,
    /// The other app's active script as read (see `sieve_parse`): its rules
    /// Picacho can take over, and how many parts it couldn't read as
    /// rules. `None` where there's no such script or it can't be read.
    pub other_rules: Option<super::sieve_parse::Read>,
    /// Filters the server has that Picacho's rules can't say (Gmail's
    /// filters, Microsoft 365's inbox rules made elsewhere with several
    /// tests or actions): left as they are when Picacho's are saved.
    pub kept_elsewhere: usize,
    /// The server runs Sieve scripts (ManageSieve, JMAP for Sieve
    /// Scripts), so Picacho's can be written by hand; Gmail's filters,
    /// Microsoft 365's inbox rules and a lone vacation reply can't.
    pub scripted: bool,
    /// The other app's active script as it is, to start a script written
    /// by hand from.
    pub other_text: Option<String>,
    /// What the server warned of when it saved the script (RFC 5804
    /// WARNINGS), which saved it all the same.
    pub warnings: Option<String>,
    /// Saved offline: these filters wait to reach the server with the next
    /// connection (`offline.rs`), and the rest is as the server was when
    /// last asked.
    pub queued: bool,
    /// A JMAP server with Sieve scripts that also keeps an away reply of
    /// its own (VacationResponse, set by another app), turned on: shown
    /// beside Picacho's, which would otherwise hide it.
    pub server_reply: Option<Vacation>,
    /// The away reply is a setting of the provider's own beside the
    /// filters (Proton's auto-responder, Tuta's out-of-office reply),
    /// which decides itself how often each sender is answered.
    pub reply_apart: bool,
    /// How the server's filters can notify, as URI schemes (`mailto`), where
    /// it says (ManageSieve's NOTIFY, RFC 9661's `notificationMethods`).
    pub notify_methods: Option<Vec<String>>,
}
impl State {
    pub fn has(&self, extension: &str) -> bool {
        self.extensions
            .iter()
            .any(|e| e.eq_ignore_ascii_case(extension))
    }
    /// Whether a filter can notify another address by mail.
    pub fn notifies_by_mail(&self) -> bool {
        self.has("enotify") && super::sieve_notify::by_mail(self.notify_methods.as_deref())
    }
}

/// A string in a ManageSieve command (a script's name): quoted, which
/// RFC 5804 allows no line break or NUL in. One with them (a name a server
/// listed) is refused, so it can't end the command and start another.
fn protocol_string(text: &str) -> Result<String> {
    anyhow::ensure!(
        !text.contains(['\r', '\n', '\0']),
        t!("sync-sieve-the-server-named-a-filter-script")
    );
    Ok(format!(
        "\"{}\"",
        text.replace('\\', "\\\\").replace('"', "\\\"")
    ))
}

/// A Sieve string, quoted.
fn string(text: &str) -> String {
    format!(
        "\"{}\"",
        text.replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace("\r\n", "\n")
            .replace('\n', "\r\n")
    )
}

/// The Sieve script for `filters`, given the server's extensions and the
/// addresses the vacation reply answers for.
pub fn script(filters: &Filters, extensions: &[String], addresses: &[String]) -> Result<String> {
    if let Some(text) = &filters.raw {
        return raw_script(text, extensions);
    }
    let has = |e: &str| extensions.iter().any(|x| x.eq_ignore_ascii_case(e));
    let mut require: Vec<&str> = Vec::new();
    let mut body = String::new();
    if let Some(other) = &filters.include {
        ensure!(
            has("include"),
            t!("sync-sieve-this-server-cant-run-another-script")
        );
        require.push("include");
        // :optional (RFC 6609 §3.2): the other script being deleted must
        // not make every message fail delivery.
        body.push_str(&format!(
            "include :personal :optional {};\r\n",
            string(other)
        ));
    }
    let vacation = &filters.vacation;
    if vacation.on {
        ensure!(
            has("vacation"),
            t!("sync-sieve-this-server-cant-send-vacation-replies")
        );
        ensure!(
            !vacation.body.trim().is_empty(),
            t!("sync-sieve-write-the-vacation-replys-message")
        );
        require.push("vacation");
        let mut tests = Vec::new();
        for (date, op) in [(&vacation.from, "ge"), (&vacation.until, "le")] {
            if let Some(date) = date.as_deref().filter(|d| !d.trim().is_empty()) {
                ensure!(
                    chrono::NaiveDate::parse_from_str(date.trim(), "%Y-%m-%d").is_ok(),
                    t!("sync-sieve-enter-dates-like-2026-12-24")
                );
                ensure!(
                    has("date") && has("relational"),
                    t!("sync-sieve-this-server-cant-limit-vacation-replies")
                );
                tests.push(format!(
                    "currentdate :value {} \"date\" {}",
                    string(op),
                    string(date.trim())
                ));
            }
        }
        if !tests.is_empty() {
            require.extend(["date", "relational"]);
            // RFC 5260 §4.3: :zone "+hhmm" says whose day it is.
            let zone = vacation.zone.trim();
            if !zone.is_empty() {
                let valid = zone.len() == 5
                    && zone.starts_with(['+', '-'])
                    && zone[1..].bytes().all(|b| b.is_ascii_digit());
                ensure!(valid, t!("sync-sieve-enter-the-time-zone-like-0100"));
                for t in &mut tests {
                    *t = t.replacen(
                        "currentdate ",
                        &format!("currentdate :zone {} ", string(zone)),
                        1,
                    );
                }
            }
        }
        // A fixed :handle (RFC 5230 §4.2): editing the reply's text
        // doesn't make it go again to everyone already answered.
        let period = match vacation.seconds {
            // RFC 6131 §2: :seconds in place of :days.
            Some(s) => {
                ensure!(
                    has("vacation-seconds"),
                    t!("sync-sieve-this-server-cant-send-vacation-replies-2")
                );
                require.push("vacation-seconds");
                format!(":seconds {s}")
            }
            None => format!(":days {}", vacation.days.clamp(1, 30)),
        };
        let mut reply = format!("{period} :handle \"picacho-vacation\"");
        if !vacation.subject.trim().is_empty() {
            reply.push_str(&format!(" :subject {}", string(vacation.subject.trim())));
        }
        let sender = vacation.sender.trim();
        if !sender.is_empty() {
            ensure!(
                sender.contains('@') && !sender.contains(['\r', '\n']),
                t!("sync-sieve-enter-the-address-the-vacation-reply")
            );
            reply.push_str(&format!(" :from {}", string(sender)));
        }
        if !vacation.fcc.trim().is_empty() {
            ensure!(has("fcc"), t!("sync-sieve-this-server-cant-keep-copies-of"));
            require.push("fcc");
            reply.push_str(&format!(
                " :fcc {}",
                string(&super::transport::decode_name(vacation.fcc.trim()))
            ));
            // RFC 9042 §5: the copy's folder by its id too.
            if has("mailboxid")
                && let Some(id) = mailbox_id(&filters.mailbox_ids, vacation.fcc.trim())
            {
                require.push("mailboxid");
                reply.push_str(&format!(" :mailboxid {}", string(id)));
            }
        }
        if vacation.mime {
            reply.push_str(" :mime");
        }
        if !addresses.is_empty() {
            let list: Vec<String> = addresses.iter().map(|a| string(a)).collect();
            reply.push_str(&format!(" :addresses [{}]", list.join(", ")));
        }
        let action = format!("vacation {reply} {};\r\n", string(&vacation.body));
        if tests.is_empty() {
            body.push_str(&action);
        } else {
            body.push_str(&format!(
                "if allof ({}) {{\r\n  {action}}}\r\n",
                tests.join(", ")
            ));
        }
    }
    // RFC 9671 §4.9: one processcalendar a run, and never beside reject;
    // two filters matching the same message would fail its delivery.
    let acts = || filters.rules.iter().flat_map(Rule::acts);
    let calendar = acts().filter(|a| matches!(a, Act::Calendar(_))).count();
    ensure!(calendar <= 1, t!("sync-sieve-only-one-filter-can-add"));
    ensure!(
        calendar == 0 || !acts().any(|a| matches!(a, Act::Reject(_))),
        t!("sync-sieve-a-filter-that-refuses-mail")
    );
    let context = ActContext {
        ids: &filters.mailbox_ids,
        addresses,
    };
    for rule in &filters.rules {
        let mut tests = Vec::new();
        for test in rule.tests() {
            tests.push(sieve_test(&test, &has, &mut require)?);
        }
        let test = match tests.as_slice() {
            [one] => one.clone(),
            many => format!(
                "{} ({})",
                if rule.any { "anyof" } else { "allof" },
                many.join(", ")
            ),
        };
        let snoozed = rule.acts().any(|a| matches!(a, Act::Snooze(_)));
        ensure!(
            !snoozed || !rule.acts().any(|a| matches!(a, Act::Reject(_))),
            t!("sync-sieve-a-filter-cant-refuse-and-snooze")
        );
        let mut actions = Vec::new();
        // RFC 5232 §3: mail is filed with the flags set by then, so they
        // come before the folder.
        let mut acts: Vec<&Act> = rule.acts().collect();
        acts.sort_by_key(|a| !a.sets_flags());
        for act in acts {
            // Where snoozed mail comes back to, in the `snooze` itself.
            if snoozed && matches!(act, Act::Folder(_) | Act::Inbox) {
                continue;
            }
            actions.push(sieve_action(act, rule, &context, &has, &mut require)?);
        }
        body.push_str(&format!(
            "if {test} {{\r\n  {}{}\r\n}}\r\n",
            actions.join("\r\n  "),
            if rule.stop { "\r\n  stop;" } else { "" }
        ));
    }
    require.sort_unstable();
    require.dedup();
    // What only the JMAP server's own away reply uses stays out of the
    // script, which every app reading it would see.
    let line = Filters {
        vacation: Vacation {
            html: None,
            html_for: String::new(),
            ..filters.vacation.clone()
        },
        server_reply_off: false,
        ..filters.clone()
    };
    let mut out = format!("{MARKER}{}\r\n", serde_json::to_string(&line)?);
    out.push_str("# Made by Picacho. Changes made here are replaced when it saves.\r\n");
    if !require.is_empty() {
        let list: Vec<String> = require.iter().map(|r| string(r)).collect();
        out.push_str(&format!("require [{}];\r\n", list.join(", ")));
    }
    out.push_str(&body);
    Ok(out)
}
/// `script` of `run`, its first line carrying `shown` instead: what
/// Picacho reads back of a script it wrote in a provider's own terms
/// (Proton's labels filed into, its folders by their names).
pub fn script_showing(
    run: &Filters,
    shown: &Filters,
    extensions: &[String],
    addresses: &[String],
) -> Result<String> {
    let text = script(run, extensions, addresses)?;
    if run.raw.is_some() {
        return Ok(text);
    }
    let rest = text.split_once("\r\n").map_or("", |(_, rest)| rest);
    Ok(format!(
        "{MARKER}{}\r\n{rest}",
        serde_json::to_string(shown)?
    ))
}
/// Picacho's script for `text`, written by hand: checked (its size, its
/// grammar, the extensions it requires), marked as written by hand at
/// its end, its lines ended as Sieve has them (CRLF, RFC 5228 §2.2).
fn raw_script(text: &str, extensions: &[String]) -> Result<String> {
    ensure!(
        text.len() <= MAX_SCRIPT,
        t!("sync-sieve-the-script-is-too-long", kb = MAX_SCRIPT / 1024)
    );
    // NUL and the other control characters but tab and line breaks have
    // no place in a script (RFC 5228 §8.1's octet-not-crlf allows them
    // only in strings and comments, and servers refuse them): refused
    // here, where the line can be named. `lines` takes the CR of a CRLF
    // off; a CR alone is refused too, as lines would count differently
    // here and at the server.
    if let Some((n, _)) = text
        .lines()
        .enumerate()
        .find(|(_, line)| line.chars().any(|c| c.is_control() && c != '\t'))
    {
        return Err(
            anyhow::anyhow!(t!("sync-sieve-the-script-has-a-control-character"))
                .context(t!("sync-sieve-parse-line", line = n + 1)),
        );
    }
    super::sieve_parse::check(text, extensions)?;
    let body = text.replace("\r\n", "\n");
    let mut out = String::with_capacity(body.len() + body.len() / 16 + RAW_MARKER.len() + 4);
    for line in body.lines() {
        out.push_str(line);
        out.push_str("\r\n");
    }
    out.push_str(RAW_MARKER);
    out.push_str("\r\n");
    Ok(out)
}
/// The Sieve Picacho writes for `filters`' rules and vacation reply, to
/// start a script written by hand from: `script`'s without the lines that
/// mark it as Picacho's, its lines ended with `\n` as the editor has them.
pub fn editable(filters: &Filters, extensions: &[String], addresses: &[String]) -> Result<String> {
    if let Some(text) = &filters.raw {
        return Ok(text.clone());
    }
    let text = script(filters, extensions, addresses)?;
    let body = text
        .split_inclusive("\r\n")
        .filter(|line| !line.starts_with(MARKER) && !line.starts_with("# Made by Picacho."))
        .collect::<String>();
    Ok(body.replace("\r\n", "\n"))
}
/// One test of a rule, in Sieve, noting the extensions it needs.
fn sieve_test(
    rule: &Test,
    has: &impl Fn(&str) -> bool,
    require: &mut Vec<&'static str>,
) -> Result<String> {
    let value = rule.value.trim();
    ensure!(
        !value.is_empty() || !rule.field.has_value(),
        t!("sync-sieve-each-filter-needs-something-to-look")
    );
    let m = rule.matching.tag();
    if rule.matching == Match::Regex && rule.field.has_value() && !rule.field.is_size() {
        ensure!(
            has("regex"),
            t!("sync-sieve-this-server-cant-match-patterns-in")
        );
        require.push("regex");
    }
    if rule.matching == Match::List && rule.field.has_value() && !rule.field.is_size() {
        // RFC 6134 §2.2: address, envelope and header tests alone.
        ensure!(
            has("extlists") && rule.field != Field::Body,
            t!("sync-sieve-this-server-cant-look-in-lists")
        );
        ensure!(
            super::sieve_lists::is_name(value),
            t!("sync-sieve-isnt-a-list-filters-can-use", list = value)
        );
        require.push("extlists");
    }
    if let Some(ext) = rule.field.needs() {
        ensure!(
            has(ext),
            t!(
                "sync-sieve-this-server-cant-filter-on",
                label = rule.field.label(),
                ext = ext
            )
        );
        require.push(ext);
    }
    let kb = || -> Result<u64> {
        value
            .trim_end_matches(|c: char| c.is_alphabetic() || c.is_whitespace())
            .parse()
            .ok()
            .filter(|n| *n > 0)
            .with_context(|| t!("sync-sieve-enter-a-size-in-kilobytes-such"))
    };
    let test = match rule.field {
        Field::From => format!("address {m} \"from\" {}", string(value)),
        Field::To => format!("address {m} \"to\" {}", string(value)),
        Field::Recipients => format!("address {m} [\"to\", \"cc\"] {}", string(value)),
        Field::Cc => format!("address {m} \"cc\" {}", string(value)),
        Field::Bcc => format!("address {m} \"bcc\" {}", string(value)),
        Field::Subject => format!("header {m} \"subject\" {}", string(value)),
        Field::List => format!("header {m} \"list-id\" {}", string(value)),
        Field::Body => format!("body :text {m} {}", string(value)),
        Field::LargerThan => format!("size :over {}K", kb()?),
        Field::SmallerThan => format!("size :under {}K", kb()?),
        // RFC 5703 §4.2: any part's Content-Disposition saying attachment.
        Field::Attachment => {
            "header :mime :anychild :contains \"content-disposition\" \"attachment\"".to_owned()
        }
        Field::Header => {
            let name = rule.header.trim();
            ensure!(
                !name.is_empty() && name.bytes().all(|b| b.is_ascii_graphic() && b != b':'),
                t!("sync-sieve-name-the-header-the-filter-looks")
            );
            format!("header {m} {} {}", string(name), string(value))
        }
        Field::DeliveredTo => format!("envelope {m} \"to\" {}", string(value)),
    };
    Ok(if rule.negate {
        format!("not {test}")
    } else {
        test
    })
}

/// What a rule's actions name beside themselves: folders' ids, and the
/// person's addresses.
struct ActContext<'a> {
    ids: &'a BTreeMap<String, String>,
    addresses: &'a [String],
}

/// The id `ids` keeps for the folder `name`, where it reads as one (RFC
/// 8474 §4: 1 to 255 letters, digits, `_` and `-`).
fn mailbox_id<'a>(ids: &'a BTreeMap<String, String>, name: &str) -> Option<&'a str> {
    ids.get(name).map(String::as_str).filter(|id| {
        (1..=255).contains(&id.len())
            && id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    })
}

/// Keeps in `filters` the id of each folder its rules and away reply's
/// copy name, as `current` (each folder's name and id) has it; a folder
/// gone from it keeps the id it had.
pub fn note_mailbox_ids(filters: &mut Filters, current: &[(String, String)]) {
    let named = folders_named(filters);
    let mut ids = BTreeMap::new();
    for name in named {
        let id = current
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, id)| id.clone())
            .or_else(|| filters.mailbox_ids.get(&name).cloned());
        if let Some(id) = id.filter(|id| !id.is_empty()) {
            ids.insert(name, id);
        }
    }
    filters.mailbox_ids = ids;
}

/// Rules and the away reply's copy that name a folder renamed since
/// (here, or in another app) name it as it is now: found by the id kept
/// for it, in `current` (each folder's name and id).
pub fn follow_renames(filters: &mut Filters, current: &[(String, String)]) {
    let renamed: Vec<(String, String)> = filters
        .mailbox_ids
        .iter()
        .filter(|(name, _)| !current.iter().any(|(n, _)| n == *name))
        .filter_map(|(name, id)| {
            let (now, _) = current.iter().find(|(_, i)| i == id)?;
            Some((name.clone(), now.clone()))
        })
        .collect();
    for (old, new) in renamed {
        for rule in &mut filters.rules {
            for act in std::iter::once(&mut rule.act).chain(rule.also.iter_mut()) {
                if matches!(act, Act::Folder(name) if *name == old) {
                    *act = Act::Folder(new.clone());
                }
            }
        }
        if filters.vacation.fcc.trim() == old {
            filters.vacation.fcc = new.clone();
        }
        if let Some(id) = filters.mailbox_ids.remove(&old) {
            filters.mailbox_ids.insert(new, id);
        }
    }
}

/// The folders `filters` files into by name: not by their role (`\\Junk`).
fn folders_named(filters: &Filters) -> Vec<String> {
    let mut out: Vec<String> = filters
        .rules
        .iter()
        .flat_map(Rule::acts)
        .filter_map(|a| match a {
            Act::Folder(name) if !name.starts_with('\\') => Some(name.clone()),
            _ => None,
        })
        .collect();
    let fcc = filters.vacation.fcc.trim();
    if !fcc.is_empty() {
        out.push(fcc.to_owned());
    }
    out.sort();
    out.dedup();
    out
}

/// One action of a rule, in Sieve, noting the extensions it needs.
fn sieve_action(
    act: &Act,
    rule: &Rule,
    context: &ActContext,
    has: &impl Fn(&str) -> bool,
    require: &mut Vec<&'static str>,
) -> Result<String> {
    Ok(match act {
        Act::Inbox => "keep;".to_owned(),
        Act::Folder(name) => {
            ensure!(
                has("fileinto"),
                t!("sync-sieve-this-server-cant-file-mail-into")
            );
            require.push("fileinto");
            let (tags, name) = destination(name, context, has, require)?;
            format!("fileinto {tags}{name};")
        }
        Act::MarkRead => {
            ensure!(
                has("imap4flags"),
                t!("sync-sieve-this-server-cant-mark-mail-read")
            );
            require.push("imap4flags");
            "addflag \"\\\\Seen\";".to_owned()
        }
        Act::Star => {
            ensure!(
                has("imap4flags"),
                t!("sync-sieve-this-server-cant-star-mail-from")
            );
            require.push("imap4flags");
            "addflag \"\\\\Flagged\";".to_owned()
        }
        Act::Discard => "discard;".to_owned(),
        Act::Redirect(to) => {
            let to = to.trim();
            ensure!(
                to.contains('@') && !to.contains(|c: char| c.is_whitespace() || c == ','),
                t!("sync-sieve-enter-the-one-address-mail-is")
            );
            let tags = super::sieve_delivery::redirect_tags(rule, has, require)?;
            format!("redirect{tags} {};", string(to))
        }
        Act::Reject(reason) => {
            ensure!(
                has("reject"),
                t!("sync-sieve-this-server-cant-refuse-mail-from")
            );
            require.push("reject");
            format!("reject {};", string(reason.trim()))
        }
        Act::Label(label) => {
            ensure!(
                has("imap4flags"),
                t!("sync-sieve-this-server-cant-label-mail-from")
            );
            require.push("imap4flags");
            let keyword = super::transport::keyword(label)?;
            format!("addflag {};", string(&keyword))
        }
        Act::Calendar(options) => {
            ensure!(
                has("processcalendar"),
                t!("sync-sieve-this-server-cant-add-invitations")
            );
            require.push("processcalendar");
            let mut out = String::from("processcalendar");
            if options.allow_public {
                out.push_str(" :allowpublic");
            }
            // RFC 9671 §4.2: the person's other addresses, which the
            // server may not know are theirs.
            if !context.addresses.is_empty() {
                let list: Vec<String> = context.addresses.iter().map(|a| string(a)).collect();
                out.push_str(&format!(" :addresses [{}]", list.join(", ")));
            }
            if options.updates_only {
                out.push_str(" :updatesonly");
            }
            if options.delete_cancelled {
                out.push_str(" :deletecancelled");
            }
            out.push(';');
            out
        }
        Act::Notify(notice) => {
            ensure!(has("enotify"), t!("sync-sieve-this-server-cant-notify"));
            require.push("enotify");
            let method = string(&notice.method()?);
            match notice.subject() {
                Some(text) => format!("notify :message {} {method};", string(&text)),
                None => format!("notify {method};"),
            }
        }
        Act::Snooze(snooze) => {
            ensure!(has("snooze"), t!("sync-sieve-this-server-cant-snooze"));
            require.push("snooze");
            let folder = rule.acts().find_map(|a| match a {
                Act::Folder(name) => Some(name),
                _ => None,
            });
            let back = match folder {
                Some(name) => {
                    let (tags, name) = destination(name, context, has, require)?;
                    format!(" {tags}:mailbox {name}")
                }
                None => String::new(),
            };
            format!("snooze{back}{};", snooze.arguments()?)
        }
    })
}

/// A folder mail is filed into: the tags that find it, and its name.
fn destination(
    name: &str,
    context: &ActContext,
    has: &impl Fn(&str) -> bool,
    require: &mut Vec<&'static str>,
) -> Result<(String, String)> {
    // A standard folder by its role (`\\Trash`): the server finds it by
    // its special use (RFC 8579), whatever it's called; its usual name if
    // the server can't.
    if let Some(role) = name.strip_prefix('\\') {
        let plain = match role {
            "Junk" | "Trash" | "Archive" | "Sent" => role,
            other => bail!(t!(
                "sync-sieve-isnt-a-folder-filters-can-use",
                folder = other
            )),
        };
        if !has("special-use") {
            return Ok((String::new(), string(plain)));
        }
        require.push("special-use");
        return Ok((format!(":specialuse {} ", string(name)), string(plain)));
    }
    let mut tags = String::new();
    // RFC 9042 §4: the folder by its id first, so a rename doesn't send the
    // mail elsewhere; never with :specialuse.
    if let Some(id) = mailbox_id(context.ids, name).filter(|_| has("mailboxid")) {
        require.push("mailboxid");
        tags.push_str(&format!(":mailboxid {} ", string(id)));
    }
    // `mailbox`'s :create (RFC 5490): a folder deleted since isn't a reason
    // to lose the mail.
    if has("mailbox") {
        require.push("mailbox");
        tags.push_str(":create ");
    }
    // Sieve names folders in UTF-8.
    Ok((tags, string(&super::transport::decode_name(name))))
}

/// The rules a script of Picacho's carries, if it is one.
pub fn read_script(text: &str) -> Option<Filters> {
    let body = text.trim_end_matches(['\r', '\n']);
    if let Some(rest) = body.strip_suffix(RAW_MARKER)
        && (rest.is_empty() || rest.ends_with('\n'))
    {
        return Some(Filters {
            raw: Some(rest.replace("\r\n", "\n")),
            ..Filters::default()
        });
    }
    let line = text.lines().next()?.strip_prefix(MARKER)?;
    serde_json::from_str(line.trim()).ok()
}

/// Where a ManageSieve server is: the incoming server's host, normally.
#[derive(Clone, Debug)]
pub struct Endpoint {
    pub host: String,
    pub port: u16,
    pub user: String,
    /// An access token rather than a password.
    pub oauth: bool,
    /// Kerberos (SASL GSSAPI) rather than a password.
    pub kerberos: bool,
    /// The account (its id) whose TLS client certificate is presented,
    /// and signs in where the server offers EXTERNAL (`sync::client_tls`).
    pub client_certificate: Option<String>,
    /// The account (its id) whose network the connection takes (Settings →
    /// Network's settings of its own, if any); `None`: the thread's.
    pub route: Option<String>,
    /// The identity signing in acts as (`Account::act_as`), or "" for its
    /// own: SASL's authorization identity.
    pub act_as: String,
}

/// One ManageSieve reply: OK, NO or BYE, with its text and its response
/// code (RFC 5804 §1.3), uppercase: `QUOTA`, `QUOTA/MAXSIZE`, `TRYLATER`,
/// `REFERRAL`, `WARNINGS`, `NONEXISTENT`, `ALREADYEXISTS`, `ACTIVE`…
struct Reply {
    ok: bool,
    text: String,
    code: Option<String>,
    /// REFERRAL's `sieve://host[:port]` URL.
    referral: Option<String>,
}
impl Reply {
    fn new(ok: bool, rest: String) -> Self {
        let (mut code, mut referral) = (None, None);
        let mut text = rest.trim().to_owned();
        if let Some(inner) = text.strip_prefix('(')
            && let Some(end) = inner.find(')')
        {
            let w = words(&inner[..end]);
            code = w.first().map(|c| c.to_ascii_uppercase());
            if code.as_deref() == Some("REFERRAL") {
                referral = w.get(1).cloned();
            }
            text = inner[end + 1..].trim().to_owned();
        }
        // The human-readable text is a quoted string (or a literal, read
        // in by `response`).
        if text.starts_with('"') {
            text = words(&text).into_iter().next().unwrap_or_default();
        }
        Self {
            ok,
            text,
            code,
            referral,
        }
    }
    fn is(&self, code: &str) -> bool {
        self.code
            .as_deref()
            .is_some_and(|c| c == code || c.starts_with(&format!("{code}/")))
    }
    /// What went wrong, in words, for refusals with a known code.
    fn explain(&self) -> String {
        let why = if self.is("QUOTA") {
            t!("sync-sieve-the-account-has-no-room-for")
        } else if self.is("TRYLATER") {
            t!("sync-sieve-the-server-is-busy-try-again")
        } else if self.is("NONEXISTENT") {
            t!("sync-sieve-the-script-doesnt-exist")
        } else if self.is("ALREADYEXISTS") {
            t!("sync-sieve-a-script-by-that-name-already")
        } else if self.is("ACTIVE") {
            t!("sync-sieve-the-script-is-in-use")
        } else if self.is("REFERRAL") {
            return match self.referral.as_deref() {
                Some(server) => t!(
                    "sync-sieve-the-accounts-filters-are-kept-on",
                    server = server
                ),
                None => t!("sync-sieve-the-accounts-filters-are-kept-on-unnamed").to_owned(),
            };
        } else {
            return self.text.clone();
        };
        if self.text.is_empty() {
            why.to_owned()
        } else {
            format!("{why} ({})", self.text)
        }
    }
}

struct Session<S: Read + Write> {
    reader: BufReader<S>,
}
impl<S: Read + Write> Session<S> {
    fn line(&mut self) -> Result<String> {
        let mut line = Vec::new();
        (&mut self.reader)
            .take(65_537)
            .read_until(b'\n', &mut line)?;
        ensure!(
            !line.is_empty(),
            t!("sync-sieve-the-filter-server-closed-the-connection")
        );
        ensure!(
            line.len() <= 65_536,
            t!("sync-sieve-the-filter-servers-reply-is-too")
        );
        Ok(String::from_utf8_lossy(&line)
            .trim_end_matches(['\r', '\n'])
            .to_owned())
    }
    /// A literal's bytes after its `{n}` line, then the rest of that line.
    fn literal(&mut self, len: usize) -> Result<String> {
        ensure!(
            len <= 1024 * 1024,
            t!("sync-sieve-the-filter-server-sent-too-much")
        );
        let mut data = vec![0; len];
        self.reader.read_exact(&mut data)?;
        Ok(String::from_utf8_lossy(&data).into_owned())
    }
    fn send(&mut self, data: &str) -> Result<()> {
        let stream = self.reader.get_mut();
        stream.write_all(data.as_bytes())?;
        stream.flush()?;
        Ok(())
    }
    /// Lines until OK/NO/BYE; the data lines before it, each as its words
    /// (quoted strings, atoms and literals alike, so a literal stays on
    /// its own line: `"SIEVE" {n}` is one line of two words).
    fn response(&mut self) -> Result<(Vec<Vec<String>>, Reply)> {
        let mut data = Vec::new();
        // What's kept of the answer, and its lines: each line and literal
        // is bounded, but a server could otherwise send them without end.
        let mut kept = 0usize;
        let mut lines = 0usize;
        loop {
            lines += 1;
            ensure!(
                lines <= MAX_RESPONSE_LINES,
                t!("sync-sieve-the-filter-server-sent-too-much")
            );
            let line = self.line()?;
            let upper = line.to_ascii_uppercase();
            for (word, ok) in [("OK", true), ("NO", false), ("BYE", false)] {
                if upper == word || upper.starts_with(&format!("{word} ")) {
                    let mut text = line[word.len()..].trim().to_owned();
                    if let Some(len) = literal_len(&text) {
                        // The code stays; the literal is its text.
                        let head = text[..text.rfind('{').unwrap_or(0)].trim().to_owned();
                        let body = self.literal(len)?;
                        self.line()?;
                        text = format!(
                            "{head} \"{}\"",
                            body.replace('\\', "\\\\").replace('"', "\\\"")
                        );
                    }
                    return Ok((data, Reply::new(ok, text)));
                }
            }
            // A line may hold several literals: each `{n}` ends a piece.
            let mut words_of_line = Vec::new();
            let mut piece = line;
            while let Some(len) = literal_len(&piece) {
                let head = piece[..piece.rfind('{').unwrap_or(0)].to_owned();
                words_of_line.extend(words(&head));
                words_of_line.push(self.literal(len)?);
                piece = self.line()?;
            }
            words_of_line.extend(words(&piece));
            kept += words_of_line.iter().map(|w| w.len() + 1).sum::<usize>();
            ensure!(
                kept <= MAX_RESPONSE,
                t!("sync-sieve-the-filter-server-sent-too-much")
            );
            if !words_of_line.is_empty() {
                data.push(words_of_line);
            }
        }
    }
    fn command(&mut self, line: &str) -> Result<(Vec<Vec<String>>, Reply)> {
        self.send(&format!("{line}\r\n"))?;
        self.response()
    }
    /// `what`: the step, one of the keys `sync-sieve-the-filter-server-refused-to`
    /// selects on.
    fn expect(&mut self, line: &str, what: &'static str) -> Result<Vec<Vec<String>>> {
        let (data, reply) = self.command(line)?;
        ensure!(
            reply.ok,
            t!(
                "sync-sieve-the-filter-server-refused-to",
                what = what,
                explain = reply.explain()
            )
        );
        Ok(data)
    }
}
/// A base64 SASL payload as a ManageSieve string: quoted where short, a
/// literal past the 1024 octets RFC 5804 §4 allows a quoted string.
fn sasl_string(b64: &str) -> String {
    if b64.len() <= 1000 {
        format!("\"{b64}\"")
    } else {
        format!("{{{}+}}\r\n{b64}", b64.len())
    }
}
/// `{12}` or `{12+}` at the end of a line: a literal of that many bytes.
fn literal_len(text: &str) -> Option<usize> {
    let inner = text.trim().strip_suffix('}')?;
    let start = inner.rfind('{')?;
    inner[start + 1..].trim_end_matches('+').parse().ok()
}
/// The words of a capability or LISTSCRIPTS line: quoted strings and atoms.
fn words(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut chars = line.chars().peekable();
    while let Some(&c) = chars.peek() {
        if c == ' ' {
            chars.next();
        } else if c == '"' {
            chars.next();
            let mut text = String::new();
            while let Some(c) = chars.next() {
                match c {
                    '\\' => text.extend(chars.next()),
                    '"' => break,
                    c => text.push(c),
                }
            }
            out.push(text);
        } else {
            let mut word = String::new();
            while let Some(&c) = chars.peek() {
                if c == ' ' {
                    break;
                }
                word.push(c);
                chars.next();
            }
            out.push(word);
        }
    }
    out
}
#[derive(Default)]
struct Capabilities {
    sasl: Vec<String>,
    sieve: Vec<String>,
    /// NOTIFY (RFC 5804 §1.7): how its scripts can notify, as URI schemes.
    notify: Option<Vec<String>>,
    starttls: bool,
    /// `VERSION "1.0"`: RFC 5804 itself, so CHECKSCRIPT, RENAMESCRIPT and
    /// NOOP are there (servers from before it lack them).
    rfc5804: bool,
    /// The server's name and version, as it gives them (IMPLEMENTATION).
    implementation: String,
}
fn capabilities(lines: &[Vec<String>]) -> Capabilities {
    let mut caps = Capabilities::default();
    for w in lines {
        match (w.first().map(|s| s.to_ascii_uppercase()), w.get(1)) {
            (Some(k), Some(v)) if k == "SASL" => {
                caps.sasl = v.split_whitespace().map(str::to_ascii_uppercase).collect()
            }
            (Some(k), Some(v)) if k == "SIEVE" => {
                caps.sieve = v.split_whitespace().map(str::to_owned).collect()
            }
            (Some(k), Some(v)) if k == "NOTIFY" => {
                caps.notify = Some(v.split_whitespace().map(str::to_owned).collect())
            }
            (Some(k), _) if k == "STARTTLS" => caps.starttls = true,
            (Some(k), Some(_)) if k == "VERSION" => caps.rfc5804 = true,
            (Some(k), Some(v)) if k == "IMPLEMENTATION" => {
                caps.implementation = super::health::clip(v, super::health::MAX_TEXT)
            }
            _ => {}
        }
    }
    caps
}

type Secured = Session<native_tls::TlsStream<Wire>>;
/// Connects, starts TLS (never in the clear) and signs in.
fn open(
    endpoint: &Endpoint,
    secret: &str,
    tls: &native_tls::TlsConnector,
) -> Result<(Secured, Opened)> {
    // The account's network, for the connection and everything signing in
    // asks for (Kerberos).
    let _route = endpoint.route.as_deref().map(crate::sync::proxy::scope);
    let socket = crate::sync::transport::tcp(
        crate::sync::proxy::Service::Sieve,
        &endpoint.host,
        endpoint.port,
    )
    .with_context(|| {
        t!(
            "sync-sieve-offers-no-filter-server-managesieve-on",
            host = endpoint.host,
            port = endpoint.port
        )
    })?;
    let mut plain = Session {
        reader: BufReader::new(socket),
    };
    let (greeting, reply) = plain.response()?;
    ensure!(
        reply.ok,
        t!(
            "sync-sieve-the-filter-server-refused-the-connection",
            text = reply.text
        )
    );
    ensure!(
        capabilities(&greeting).starttls,
        t!(
            "sync-sieve-s-filter-server-doesnt-offer-encryption",
            host = endpoint.host
        )
    );
    plain.expect("STARTTLS", "start-encryption")?;
    ensure!(
        plain.reader.buffer().is_empty(),
        t!("sync-sieve-unexpected-data-from-the-filter-server")
    );
    // The account's client certificate, where it has one.
    let certificate = match &endpoint.client_certificate {
        Some(account) => super::client_tls::of(account, true)?,
        None => None,
    };
    let stream = super::trust::connect_as(
        tls,
        certificate.as_deref(),
        &endpoint.host,
        endpoint.port,
        super::trust::Upgrade::Sieve,
        plain.reader.into_inner(),
    )
    .map_err(|e| {
        anyhow::anyhow!(t!(
            "sync-sieve-tls-with-s-filter-server-failed",
            host = endpoint.host,
            error = e.to_string()
        ))
    })?;
    let binding = sasl::binding(&stream);
    let mut session = Session {
        reader: BufReader::new(stream),
    };
    // The capabilities again, now that they can be trusted (RFC 5804 2.2).
    let (lines, reply) = session.response()?;
    ensure!(
        reply.ok,
        t!(
            "sync-sieve-the-filter-server-failed-after-starttls",
            text = reply.text
        )
    );
    let caps = capabilities(&lines);
    let order: &[sasl::Mechanism] = if endpoint.kerberos {
        &sasl::KERBEROS_ORDER
    } else if endpoint.oauth {
        &sasl::TOKEN_ORDER
    } else {
        &sasl::PASSWORD_ORDER
    };
    // Acting as another identity: only mechanisms that carry it.
    let acting = !endpoint.act_as.is_empty();
    let order = sasl::Mechanism::acting_order(order, acting);
    // The client certificate signs in where the server takes it (RFC 4422
    // Appendix A), before any other way.
    let external = certificate.is_some()
        && sasl::Mechanism::choose(
            &[sasl::Mechanism::External],
            caps.sasl.iter().map(String::as_str),
        )
        .is_some();
    let mechanism = external
        .then_some(sasl::Mechanism::External)
        .or_else(|| {
            sasl::Mechanism::choose_bound(
                &order,
                caps.sasl.iter().map(String::as_str),
                !binding.is_empty(),
            )
        })
        .with_context(|| {
            if acting {
                t!(
                    "sync-sasl-no-sign-in-can-act-as",
                    host = endpoint.host.as_str(),
                    name = endpoint.act_as.as_str()
                )
            } else {
                t!("sync-sieve-the-filter-server-offers-no-sign").to_owned()
            }
        })?;
    let mut exchange = sasl::Exchange::new(
        mechanism,
        sasl::Credentials {
            user: endpoint.user.clone(),
            secret: secret.to_owned(),
            host: endpoint.host.clone(),
            port: endpoint.port,
            binding,
            service: "sieve",
        },
    )
    .acting_as(&endpoint.act_as);
    let mut line = format!("AUTHENTICATE \"{}\"", mechanism.name());
    if let Some(first) = exchange
        .initial()
        .context(crate::manage::status::AccessFailure::Authentication)?
    {
        line.push(' ');
        line.push_str(&sasl_string(&sasl::encode(&first)));
    }
    session.send(&format!("{line}\r\n"))?;
    loop {
        let reply = session.line()?;
        let upper = reply.to_ascii_uppercase();
        if upper.starts_with("OK") {
            // SCRAM's signature may come with the OK: `OK (SASL "…")`,
            // the string perhaps a literal (`OK (SASL {n}`).
            let data = match upper.find("(SASL ") {
                Some(at) => {
                    let rest = &reply[at + 6..];
                    let b64 = match literal_len(rest) {
                        Some(len) => {
                            let text = session.literal(len)?;
                            session.line()?;
                            text
                        }
                        None => words(rest)
                            .into_iter()
                            .next()
                            .unwrap_or_default()
                            .trim_end_matches(')')
                            .to_owned(),
                    };
                    Some(sasl::decode(&b64)?)
                }
                None => None,
            };
            exchange
                .finish(data.as_deref())
                .context(crate::manage::status::AccessFailure::Authentication)?;
            break;
        }
        if upper.starts_with("NO") || upper.starts_with("BYE") {
            let parsed = Reply::new(
                false,
                reply[if upper.starts_with("NO") { 2 } else { 3 }..].to_owned(),
            );
            if let Some(e) = referral(&parsed, endpoint) {
                return Err(e);
            }
            if parsed.is("TRYLATER") {
                bail!(t!("sync-sieve-the-filter-server-is-busy-try"));
            }
            return Err(anyhow::anyhow!(t!(
                "sync-sieve-the-filter-server-refused-the-sign",
                reply = reply
            ))
            .context(crate::manage::status::AccessFailure::Authentication));
        }
        let challenge = match literal_len(&reply) {
            Some(len) => {
                let text = session.literal(len)?;
                session.line()?;
                text
            }
            None => words(&reply).into_iter().next().unwrap_or_default(),
        };
        let answer = match exchange.step(&sasl::decode(&challenge)?) {
            Ok(answer) => answer,
            Err(e) => {
                // Cancels the exchange; the server answers NO.
                session.send("\"*\"\r\n")?;
                let _ = session.response();
                return Err(e.context(crate::manage::status::AccessFailure::Authentication));
            }
        };
        session.send(&format!("{}\r\n", sasl_string(&sasl::encode(&answer))))?;
    }
    // The capabilities may differ once signed in (RFC 5804 §2.1: a
    // user's own SIEVE extensions); asked again where the server has
    // CAPABILITY as a command (RFC 5804 servers). This also confirms the
    // session works before scripts are touched.
    let mut caps = caps;
    if caps.rfc5804 {
        let (lines, reply) = session.command("CAPABILITY")?;
        ensure!(
            reply.ok,
            t!(
                "sync-sieve-the-filter-server-isnt-answering",
                explain = reply.explain()
            )
        );
        let after = capabilities(&lines);
        if !after.sieve.is_empty() {
            caps.sieve = after.sieve;
            caps.notify = after.notify;
        }
    }
    // What it can do, for Settings → Developer → Sync Diagnostics: ManageSieve's own
    // capabilities, then Sieve's extensions.
    let mut listed: Vec<String> = Vec::new();
    if caps.rfc5804 {
        listed.push("VERSION".to_owned());
    }
    listed.extend(caps.sieve.iter().cloned());
    super::health::note_server(
        super::health::Server::new(
            super::health::Protocol::ManageSieve,
            &endpoint.host,
            endpoint.port,
            listed,
            &caps.sasl,
        )
        .detail("implementation", &caps.implementation),
    );
    Ok((
        session,
        Opened {
            extensions: caps.sieve,
            notify: caps.notify,
        },
    ))
}
/// What `open` learned of the server.
struct Opened {
    extensions: Vec<String>,
    notify: Option<Vec<String>>,
}
/// A refusal that is a REFERRAL: where the account's filters are.
fn referral(reply: &Reply, endpoint: &Endpoint) -> Option<anyhow::Error> {
    let url = reply.referral.as_deref().filter(|_| reply.is("REFERRAL"))?;
    let rest = url.strip_prefix("sieve://")?;
    let authority = rest.split('/').next().unwrap_or(rest);
    let authority = authority.rsplit('@').next().unwrap_or(authority);
    // Only within the same domain: following another host would send the
    // password to whoever answered.
    // "Same domain" is the endpoint's parent domain (`example.co.uk` for
    // `imap.example.co.uk`), not the last two labels, which would let
    // anyone under `co.uk` pass.
    let host = authority
        .split(':')
        .next()
        .unwrap_or(authority)
        .trim_end_matches('.')
        .to_ascii_lowercase();
    let own = endpoint.host.trim_end_matches('.').to_ascii_lowercase();
    let parent = own
        .split_once('.')
        .map(|(_, p)| p)
        .filter(|p| p.contains('.'));
    let valid = !host.is_empty()
        && host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.');
    let same = valid
        && (host == own || parent.is_some_and(|p| host == p || host.ends_with(&format!(".{p}"))));
    if !same {
        let host: String = host.chars().filter(|c| !c.is_control()).take(253).collect();
        return Some(anyhow::anyhow!(t!(
            "sync-sieve-the-filter-server-sends-this-account",
            host = host
        )));
    }
    let authority: String = authority
        .chars()
        .filter(|c| !c.is_control())
        .take(260)
        .collect();
    Some(anyhow::anyhow!(t!(
        "sync-sieve-this-accounts-filters-are-kept-on",
        authority = authority
    )))
}

fn scripts(session: &mut Secured) -> Result<Vec<(String, bool)>> {
    let lines = session.expect("LISTSCRIPTS", "list-scripts")?;
    Ok(lines
        .iter()
        .filter_map(|w| {
            let name = w.first()?.clone();
            let active = w.get(1).is_some_and(|a| a.eq_ignore_ascii_case("ACTIVE"));
            Some((name, active))
        })
        .collect())
}

/// What the account's filter server has: Picacho's rules, and the script
/// that runs now if it isn't Picacho's.
pub fn load(endpoint: &Endpoint, secret: &str, tls: &native_tls::TlsConnector) -> Result<State> {
    let (mut session, opened) = sasl::signing_in(|| open(endpoint, secret, tls))?;
    let extensions = opened.extensions;
    let listed = scripts(&mut session)?;
    let own = if listed.iter().any(|(n, _)| n == SCRIPT) {
        let data = session.expect(&format!("GETSCRIPT {}", string(SCRIPT)), "read-filters")?;
        data.into_iter().next().and_then(|w| w.into_iter().next())
    } else {
        None
    };
    // The other app's active script, to offer its rules.
    let other = listed
        .iter()
        .find(|(n, a)| *a && n != SCRIPT)
        .and_then(|(name, _)| {
            let (data, reply) = session
                .command(&format!("GETSCRIPT {}", protocol_string(name).ok()?))
                .ok()?;
            reply
                .ok
                .then(|| data.into_iter().next().and_then(|w| w.into_iter().next()))
                .flatten()
        });
    let _ = session.command("LOGOUT");
    let mut state = loaded(extensions, &listed, own.as_deref());
    state.notify_methods = opened.notify;
    state.other_rules = other
        .as_deref()
        .and_then(|text| super::sieve_parse::read(text).ok());
    state.other_text = other;
    Ok(state)
}

/// What a filter server has, from its scripts (name, whether active) and
/// the text of Picacho's own, if it has one. ManageSieve and JMAP alike.
pub fn loaded(extensions: Vec<String>, listed: &[(String, bool)], own: Option<&str>) -> State {
    let mut state = State {
        extensions,
        scripted: true,
        ..State::default()
    };
    for (name, active) in listed {
        if name == SCRIPT {
            state.active = *active;
            if let Some(filters) = own.and_then(read_script) {
                state.filters = filters;
            }
        } else if *active {
            state.other_active = Some(name.clone());
        }
    }
    // Another app's filters are on and Picacho's aren't: by default
    // Picacho's run them too, so saving doesn't silently turn them off.
    if !state.active
        && state.filters.raw.is_none()
        && state.filters.include.is_none()
        && state.has("include")
        && let Some(other) = &state.other_active
    {
        state.filters.include = Some(other.clone());
    }
    state
}

/// Saves Picacho's rules as its script and makes it the active one.
/// Without rules or a vacation reply, the script is turned off instead
/// (and another script that was running before is left alone).
pub fn save(
    endpoint: &Endpoint,
    secret: &str,
    tls: &native_tls::TlsConnector,
    filters: &Filters,
    addresses: &[String],
) -> Result<State> {
    let (mut session, opened) = sasl::signing_in(|| open(endpoint, secret, tls))?;
    let extensions = opened.extensions;
    let text = script(filters, &extensions, addresses)?;
    let listed = scripts(&mut session)?;
    let empty = filters.is_empty();
    let mut warnings = None;
    if empty {
        if listed.iter().any(|(n, a)| n == SCRIPT && *a) {
            // Back to whichever script it included, else none.
            let next = filters.include.clone().unwrap_or_default();
            session.expect(
                &format!("SETACTIVE {}", protocol_string(&next)?),
                "turn-off",
            )?;
        }
        // Then removed, so the rules don't come back on the next load.
        if listed.iter().any(|(n, _)| n == SCRIPT) {
            session.expect(&format!("DELETESCRIPT {}", string(SCRIPT)), "remove")?;
        }
    } else {
        let literal = format!("{{{}+}}\r\n{text}", text.len());
        if extensions.is_empty() {
            bail!(t!("sync-sieve-the-filter-server-didnt-say-what"));
        }
        // Room for it first (HAVESPACE), so a full account says so before
        // anything is uploaded.
        let (_, space) =
            session.command(&format!("HAVESPACE {} {}", string(SCRIPT), text.len()))?;
        if !space.ok && (space.is("QUOTA") || !space.text.to_ascii_lowercase().contains("unknown"))
        {
            bail!(t!(
                "sync-sieve-the-filter-server-cant-take-the",
                explain = space.explain()
            ));
        }
        let (_, check) = session.command(&format!("CHECKSCRIPT {literal}"))?;
        if !check.ok && !check.text.to_ascii_lowercase().contains("unknown command") {
            bail!(t!(
                "sync-sieve-the-filter-server-rejected-the-filters",
                explain = bounded(&check.explain())
            ));
        }
        // PUTSCRIPT replaces a script in one step (RFC 5804 §2.6), active
        // or not: no second copy that a quota (QUOTA/MAXSCRIPTS) could
        // refuse.
        {
            let (_, put) = session.command(&format!("PUTSCRIPT {} {literal}", string(SCRIPT)))?;
            ensure!(
                put.ok,
                t!(
                    "sync-sieve-the-filter-server-refused-to-save",
                    explain = put.explain()
                )
            );
            // The script was saved, with warnings (RFC 5804 §1.3): worth
            // knowing, not a failure.
            if put.is("WARNINGS") {
                warnings = Some(bounded(&put.text));
            }
        }
        session.expect(&format!("SETACTIVE {}", string(SCRIPT)), "turn-on")?;
    }
    let _ = session.command("LOGOUT");
    let other = listed
        .iter()
        .find(|(n, a)| *a && n != SCRIPT)
        .map(|(n, _)| n.clone())
        .filter(|_| empty);
    Ok(State {
        filters: filters.clone(),
        extensions,
        other_active: other,
        active: !empty,
        vacation_only: false,
        scripted: true,
        warnings,
        notify_methods: opened.notify,
        ..Default::default()
    })
}

/// A server's text for the person to read: without control characters
/// but line breaks, and not past 4 KiB.
fn bounded(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_control() || *c == '\n')
        .take(4096)
        .collect::<String>()
        .trim()
        .to_owned()
}

/// Has the server check Picacho's script for `filters` (CHECKSCRIPT, RFC
/// 5804 §2.12) without saving it: for a script written by hand, the errors
/// in it that only the server can tell (the arguments its extensions
/// take…). A server from before RFC 5804 has no CHECKSCRIPT; Picacho's own
/// check (`script`) is then all there is, which the result says.
pub fn check(
    endpoint: &Endpoint,
    secret: &str,
    tls: &native_tls::TlsConnector,
    filters: &Filters,
    addresses: &[String],
) -> Result<Checked> {
    let (mut session, opened) = sasl::signing_in(|| open(endpoint, secret, tls))?;
    let text = script(filters, &opened.extensions, addresses)?;
    let (_, reply) = session.command(&format!("CHECKSCRIPT {{{}+}}\r\n{text}", text.len()))?;
    let _ = session.command("LOGOUT");
    if !reply.ok {
        if reply.text.to_ascii_lowercase().contains("unknown command") {
            return Ok(Checked::default());
        }
        bail!(t!(
            "sync-sieve-the-filter-server-rejected-the-filters",
            explain = bounded(&reply.explain())
        ));
    }
    Ok(Checked {
        warnings: reply.is("WARNINGS").then(|| bounded(&reply.text)),
        by_server: true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What only a JMAP server's own away reply uses travels with filters
    /// waiting offline, but never into the script other apps read.
    #[test]
    fn the_away_replys_html_waits_offline_but_stays_out_of_the_script() {
        let filters = Filters {
            vacation: Vacation {
                on: true,
                subject: "Away".into(),
                body: "Back soon.".into(),
                days: 7,
                html: Some("<p><b>Back</b> soon.</p>".into()),
                html_for: "Back soon.".into(),
                ..Default::default()
            },
            server_reply_off: true,
            ..Default::default()
        };
        let queued: Filters =
            serde_json::from_str(&serde_json::to_string(&filters).unwrap()).unwrap();
        assert_eq!(
            queued,
            Filters {
                raw: None,
                ..filters.clone()
            }
        );
        let text = script(&filters, &["vacation".into()], &[]).unwrap();
        assert!(
            !text.contains("<b>") && !text.contains("server_reply_off"),
            "{text}"
        );
        let state = loaded(
            vec!["vacation".into()],
            &[(SCRIPT.into(), true)],
            Some(&text),
        );
        assert_eq!(state.filters.vacation.html, None);
        assert_eq!(state.filters.vacation.body, "Back soon.");
    }

    #[test]
    fn several_tests_and_actions_in_one_rule() {
        let ext: Vec<String> = ["fileinto", "imap4flags", "mime", "mailbox"]
            .map(String::from)
            .to_vec();
        let mut rule = Rule {
            field: Field::From,
            value: "shop@example.com".into(),
            act: Act::Folder("Receipts".into()),
            also: vec![Act::MarkRead, Act::Label("Bills".into())],
            more: vec![
                Test {
                    field: Field::Attachment,
                    ..Test::default()
                },
                Test {
                    field: Field::SmallerThan,
                    value: "900".into(),
                    negate: true,
                    ..Test::default()
                },
            ],
            stop: true,
            ..Rule::default()
        };
        let filters = Filters {
            rules: vec![rule.clone()],
            ..Filters::default()
        };
        let text = script(&filters, &ext, &[]).unwrap();
        assert!(
            text.contains("if allof (address :contains \"from\" \"shop@example.com\", header :mime :anychild :contains \"content-disposition\" \"attachment\", not size :under 900K) {"),
            "{text}"
        );
        assert!(text.contains("addflag \"\\\\Seen\";\r\n  addflag \"Bills\";\r\n  fileinto :create \"Receipts\";\r\n  stop;"), "{text}");
        assert!(text.contains("\"mime\""));
        assert_eq!(read_script(&text).unwrap(), filters);
        // Read as another app's script would be: the same rule, its marks
        // first.
        let mut read = rule.clone();
        read.set_acts(vec![
            Act::MarkRead,
            Act::Label("Bills".into()),
            Act::Folder("Receipts".into()),
        ]);
        assert_eq!(
            super::super::sieve_parse::read(&text)
                .unwrap()
                .filters
                .rules,
            vec![read]
        );
        rule.any = true;
        let text = script(
            &Filters {
                rules: vec![rule],
                ..Filters::default()
            },
            &ext,
            &[],
        )
        .unwrap();
        assert!(text.contains("if anyof ("), "{text}");
        // Without `mime`, attachments can't be tested.
        assert!(script(&filters, &ext[..2], &[]).is_err());
    }

    /// A script written by hand goes up as written, its lines where they
    /// were and marked at the end, and comes back the same.
    #[test]
    fn scripts_written_by_hand() {
        let ext: Vec<String> = ["fileinto", "variables", "notify"]
            .map(String::from)
            .to_vec();
        let text = "require [\"fileinto\", \"variables\"];\r\nset \"box\" \"Lists\";\nif header :matches \"list-id\" \"*<*>\" {\n  fileinto \"${box}\";\n}";
        let filters = Filters {
            raw: Some(text.into()),
            // Ignored: the script is all there is.
            include: Some("other".into()),
            ..Filters::default()
        };
        let out = script(&filters, &ext, &[]).unwrap();
        assert!(
            out.starts_with("require [\"fileinto\", \"variables\"];\r\nset \"box\""),
            "{out}"
        );
        assert!(
            out.ends_with("}\r\n# Picacho filters, written by hand\r\n"),
            "{out}"
        );
        assert!(!out.contains("include"));
        assert!(
            !out.replace("\r\n", "").contains('\n'),
            "every line ends with CRLF"
        );
        let back = read_script(&out).unwrap();
        let expected = format!("{}\n", text.replace("\r\n", "\n"));
        assert_eq!(back.raw.as_deref(), Some(expected.as_str()));
        assert!(back.rules.is_empty() && !back.is_empty());
        // Read back and saved again: the same script.
        assert_eq!(script(&back, &ext, &[]).unwrap(), out);

        // What the server lacks, with the line it's on.
        let lacking = Filters {
            raw: Some("\n\nrequire \"spamtest\";".into()),
            ..Filters::default()
        };
        let e = format!("{:#}", script(&lacking, &ext, &[]).unwrap_err());
        assert!(e.starts_with("Line 3: ") && e.contains("spamtest"), "{e}");
        // A server that didn't list its extensions: its own check decides.
        assert!(script(&lacking, &[], &[]).is_ok());
        // Control characters and the size.
        for bad in [
            "keep;\u{0}",
            "keep;\u{1b}[2J",
            "keep;\u{85}",
            "keep;\rkeep;",
        ] {
            let f = Filters {
                raw: Some(bad.into()),
                ..Filters::default()
            };
            assert!(script(&f, &ext, &[]).is_err(), "{bad:?}");
        }
        let long = Filters {
            raw: Some(format!("# {}\nkeep;", "x".repeat(MAX_SCRIPT))),
            ..Filters::default()
        };
        assert!(script(&long, &ext, &[]).is_err());
        // Tabs are fine.
        let tabbed = Filters {
            raw: Some("if true {\n\tkeep;\n}".into()),
            ..Filters::default()
        };
        assert!(script(&tabbed, &ext, &[]).is_ok());
    }

    #[test]
    fn scripts_with_only_comments_are_empty() {
        let raw = |t: &str| Filters {
            raw: Some(t.into()),
            ..Filters::default()
        };
        assert!(raw("").is_empty());
        assert!(raw("  # one\n/* two\n three */\n\t\n").is_empty());
        assert!(!raw("# one\nkeep;").is_empty());
        // Not a script at all: not empty, so saving says what's wrong
        // rather than turning the filters off.
        assert!(!raw("/* open").is_empty());
        assert!(Filters::default().is_empty());
    }

    /// The editor starts from the Sieve the rules make, without Picacho's
    /// marking lines; read back, it's the same rules.
    #[test]
    fn rules_become_an_editable_script() {
        let ext: Vec<String> = ["fileinto", "vacation"].map(String::from).to_vec();
        let filters = Filters {
            rules: vec![Rule {
                field: Field::Subject,
                value: "invoice".into(),
                act: Act::Folder("Bills".into()),
                stop: true,
                ..Rule::default()
            }],
            ..Filters::default()
        };
        let text = editable(&filters, &ext, &[]).unwrap();
        assert!(!text.contains('\r') && !text.contains("Picacho"), "{text}");
        assert!(text.starts_with("require [\"fileinto\"];\n"), "{text}");
        let read = super::super::sieve_parse::read(&text).unwrap();
        assert_eq!(read.left_out, 0);
        assert_eq!(read.filters.rules, filters.rules);
        // A script already written by hand is itself.
        let raw = Filters {
            raw: Some("keep;\n".into()),
            ..Filters::default()
        };
        assert_eq!(editable(&raw, &ext, &[]).unwrap(), "keep;\n");
        // Structured scripts still read as rules.
        let out = script(&filters, &ext, &[]).unwrap();
        assert_eq!(read_script(&out), Some(filters));
    }

    /// RFC 5804 §1.7: NOTIFY names how scripts can notify.
    #[test]
    fn capabilities_say_how_scripts_notify() {
        let caps = capabilities(&[
            words("\"SIEVE\" \"fileinto enotify extlists\""),
            words("\"NOTIFY\" \"xmpp mailto\""),
            words("\"EXTLISTS\" \"urn tag\""),
        ]);
        assert_eq!(caps.notify.unwrap(), ["xmpp", "mailto"]);
        assert_eq!(caps.sieve.len(), 3);
        assert_eq!(capabilities(&[words("\"SIEVE\" \"\"")]).notify, None);
    }

    #[test]
    fn server_text_is_bounded() {
        assert_eq!(bounded(" a\u{1b}[31m\nb\r "), "a[31m\nb");
        assert_eq!(bounded(&"x".repeat(10_000)).len(), 4096);
    }

    /// A script name with a line break can't end a command and start another.
    #[test]
    fn protocol_strings_refuse_line_breaks() {
        assert_eq!(protocol_string("a\"b").unwrap(), "\"a\\\"b\"");
        for bad in ["x\r\nLOGOUT", "x\nLOGOUT", "x\rLOGOUT", "x\0"] {
            assert!(protocol_string(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn replies_carry_their_codes() {
        let r = Reply::new(false, "(QUOTA/MAXSIZE) \"Too big\"".into());
        assert!(r.is("QUOTA") && !r.ok);
        assert_eq!(r.text, "Too big");
        assert!(r.explain().contains("no room"));
        let r = Reply::new(
            false,
            "(REFERRAL \"sieve://sieve2.example.com\") \"Elsewhere\"".into(),
        );
        assert_eq!(r.referral.as_deref(), Some("sieve://sieve2.example.com"));
        let ep = Endpoint {
            host: "imap.example.com".into(),
            port: PORT,
            user: "a".into(),
            oauth: false,
            kerberos: false,
            client_certificate: None,
            route: None,
            act_as: String::new(),
        };
        assert!(
            referral(&r, &ep)
                .unwrap()
                .to_string()
                .contains("sieve2.example.com")
        );
        let away = Reply::new(false, "(REFERRAL \"sieve://evil.net\")".into());
        assert!(
            referral(&away, &ep)
                .unwrap()
                .to_string()
                .contains("outside")
        );
        let plain = Reply::new(true, "".into());
        assert!(plain.ok && plain.code.is_none());
    }

    #[test]
    fn scripts_carry_their_rules_and_escape_text() {
        let filters = Filters {
            rules: vec![
                Rule {
                    field: Field::From,
                    value: "news@shop.example".into(),
                    act: Act::Folder("Caf&AOk-".into()),
                    stop: true,
                    ..Default::default()
                },
                Rule {
                    field: Field::Subject,
                    value: "say \"hi\"".into(),
                    act: Act::MarkRead,
                    stop: false,
                    ..Default::default()
                },
            ],
            vacation: Vacation {
                on: true,
                subject: "Away".into(),
                body: "Back on Monday.\nThanks!".into(),
                days: 7,
                from: None,
                until: Some("2026-12-31".into()),
                ..Default::default()
            },
            include: None,
            raw: None,
            server_reply_off: false,
            mailbox_ids: BTreeMap::new(),
        };
        let ext: Vec<String> = ["fileinto", "vacation", "imap4flags", "date", "relational"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let text = script(&filters, &ext, &["me@example.com".into()]).unwrap();
        assert!(text.contains(
            "require [\"date\", \"fileinto\", \"imap4flags\", \"relational\", \"vacation\"];"
        ));
        assert!(text.contains("fileinto \"Café\";"));
        assert!(text.contains("header :contains \"subject\" \"say \\\"hi\\\"\""));
        assert!(text.contains("currentdate :value \"le\" \"date\" \"2026-12-31\""));
        assert!(text.contains(":addresses [\"me@example.com\"]"));
        assert!(text.contains("\"Back on Monday.\r\nThanks!\""));
        assert_eq!(read_script(&text), Some(filters.clone()));
        // A server without vacation can't take the reply.
        assert!(script(&filters, &ext[..1], &[]).is_err());
        assert_eq!(literal_len("{12+}"), Some(12));
        assert_eq!(literal_len("OK"), None);
        assert_eq!(words("\"picacho\" ACTIVE"), vec!["picacho", "ACTIVE"]);
    }

    /// RFC 9042: a folder filed into by its id, its name the fallback,
    /// where the server has `mailboxid`; rules follow a rename.
    #[test]
    fn folders_are_named_by_their_ids_and_renames_followed() {
        let mut filters = Filters {
            rules: vec![Rule {
                field: Field::From,
                value: "shop@example.com".into(),
                act: Act::Folder("Receipts".into()),
                also: vec![Act::Folder("\\Junk".into())],
                ..Default::default()
            }],
            vacation: Vacation {
                on: true,
                body: "Away.".into(),
                days: 1,
                fcc: "Sent".into(),
                ..Default::default()
            },
            ..Default::default()
        };
        let current = vec![
            ("Receipts".to_owned(), "F6352ae03-b7f5".to_owned()),
            ("Sent".to_owned(), "Fsent_1".to_owned()),
            ("Other".to_owned(), "Fother".to_owned()),
        ];
        note_mailbox_ids(&mut filters, &current);
        assert_eq!(
            filters.mailbox_ids.keys().collect::<Vec<_>>(),
            ["Receipts", "Sent"]
        );
        let ext: Vec<String> = [
            "fileinto",
            "mailbox",
            "mailboxid",
            "special-use",
            "vacation",
            "fcc",
        ]
        .map(String::from)
        .to_vec();
        let text = script(&filters, &ext, &[]).unwrap();
        assert!(
            text.contains("fileinto :mailboxid \"F6352ae03-b7f5\" :create \"Receipts\";"),
            "{text}"
        );
        // Never with :specialuse (RFC 9042 §4.2).
        assert!(
            text.contains("fileinto :specialuse \"\\\\Junk\" \"Junk\";"),
            "{text}"
        );
        assert!(
            text.contains(":fcc \"Sent\" :mailboxid \"Fsent_1\""),
            "{text}"
        );
        assert!(text.contains("\"mailboxid\""), "{text}");
        assert_eq!(read_script(&text), Some(filters.clone()));
        // Without the extension, by name alone.
        let plain = script(&filters, &ext[..2], &[]).unwrap_or_default();
        assert!(!plain.contains(":mailboxid"));
        // A folder renamed elsewhere: the rule and the copy follow its id.
        let renamed = vec![
            ("Bills".to_owned(), "F6352ae03-b7f5".to_owned()),
            ("Sent Items".to_owned(), "Fsent_1".to_owned()),
        ];
        follow_renames(&mut filters, &renamed);
        assert_eq!(filters.rules[0].act, Act::Folder("Bills".into()));
        assert_eq!(filters.rules[0].also, [Act::Folder("\\Junk".into())]);
        assert_eq!(filters.vacation.fcc, "Sent Items");
        assert_eq!(filters.mailbox_ids["Bills"], "F6352ae03-b7f5");
        // An id that can't be one isn't written.
        filters
            .mailbox_ids
            .insert("Bills".into(), "bad id\"".into());
        let text = script(&filters, &ext, &[]).unwrap();
        assert!(text.contains("fileinto :create \"Bills\";"), "{text}");
        // A folder gone keeps the id it had.
        note_mailbox_ids(&mut filters, &[]);
        assert_eq!(filters.mailbox_ids["Sent Items"], "Fsent_1");
    }

    /// RFC 9671: invitations onto the calendar, once a run, never with
    /// reject.
    #[test]
    fn invitations_go_onto_the_calendar() {
        let calendar = Act::Calendar(CalendarOptions {
            updates_only: true,
            delete_cancelled: true,
            ..Default::default()
        });
        let mut filters = Filters {
            rules: vec![Rule {
                field: Field::From,
                value: "airline@example.com".into(),
                act: calendar.clone(),
                ..Default::default()
            }],
            ..Default::default()
        };
        let ext: Vec<String> = ["processcalendar", "reject"].map(String::from).to_vec();
        let text = script(&filters, &ext, &["me@example.com".into()]).unwrap();
        assert!(
            text.contains(
                "processcalendar :addresses [\"me@example.com\"] :updatesonly :deletecancelled;"
            ),
            "{text}"
        );
        assert!(text.contains("require [\"processcalendar\"];"), "{text}");
        assert_eq!(read_script(&text), Some(filters.clone()));
        assert!(script(&filters, &ext[1..], &[]).is_err());
        let mut twice = filters.clone();
        twice.rules.push(twice.rules[0].clone());
        assert!(script(&twice, &ext, &[]).is_err());
        filters.rules.push(Rule {
            field: Field::Subject,
            value: "spam".into(),
            act: Act::Reject("No.".into()),
            ..Default::default()
        });
        assert!(script(&filters, &ext, &[]).is_err());
        // Another app's, read as a rule where it says no more than one.
        let read = super::super::sieve_parse::read(
            "require [\"processcalendar\"];\nif address :is \"from\" \"a@example.com\" { processcalendar :allowpublic; }\nif true { processcalendar :calendarid \"x\"; }\n",
        )
        .unwrap();
        assert_eq!(read.filters.rules.len(), 1);
        assert_eq!(
            read.filters.rules[0].act,
            Act::Calendar(CalendarOptions {
                allow_public: true,
                ..Default::default()
            })
        );
    }
}
