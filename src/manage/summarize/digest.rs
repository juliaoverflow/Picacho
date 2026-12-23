//! The daily digest: the day's mail in one place, put together from what
//! Picacho already has, without reading any mail again.
//!
//! What it holds, grouped as the inbox is (`categories`, `inbox_control`):
//! - **Needs you**: what Primary's conversations ask of the reader.
//! - **Primary**: a line per conversation, VIPs' first, newest first:
//!   written by a model from the conversation's summary as kept
//!   (`cache::peek`: those written as mail arrived, or in the reader),
//!   else a template of its sender and subject.
//! - **Transactions**, **Finance**, **Travel**: template lines from what
//!   the parcel and receipt extractors found in each message (kept in the
//!   store, `Store::scanned`; else read from its subject and preview).
//! - **Newsletters**, **Promotions** and the rest: counts only.
//! - Mail waiting in the Screener is left out.
//!
//! A model writes three things only: the one-line overview, the Needs you
//! items and Primary's lines (`prompt::digest_overview`,
//! `prompt::digest_item`). Each Primary line is written from one
//! conversation's summary alone (no conversation shares a prompt with
//! another), fenced as untrusted data; the overview reads Picacho's counts
//! and one conversation alone (`lead`), so no prompt ever holds two
//! conversations' mail. Needs you lists only what conversations with
//! someone known ask (a VIP, someone written to or in the address book,
//! or let in by the Screener), each said as the sender's ("Ana asks:
//! …"), so a stranger's mail can't make itself the reader's to-do. Whatever comes back is
//! display text (`output::display_text`, one line each), shown and never
//! acted on; every line links to its source thread, by the thread's
//! newest message (`Link`), which the window opens. Only a service that
//! follows a prompt of Picacho's own does these (`summarize::free_form`):
//! Gemini Nano's summarizer takes no instructions, so Qwen3 does them, or
//! a template. Each line written is kept (`cache::Key::digest_part`), so a
//! conversation in several digests is written once.
//!
//! When: each `Schedule` names an inbox (or every inbox), a time of day
//! and a period ("7:00, yesterday's mail", "18:00, today's"); each
//! inbox's Summary (All Accounts' for every inbox) keeps its own in
//! `SCHEDULE_PREFERENCE` (before, one time in
//! `DIGEST_TIME_PREFERENCE`, still read where there's no schedule). A
//! digest is due once its time has passed (by at most `LATE_SECS`) and it
//! wasn't built (`due`). Whoever runs then builds it (`run_due`): the
//! window, the background monitor, or a phone's moment of background
//! work, which claims it first (`Store::claim_digest`), so it is built and
//! announced once, through the existing notifications
//! (`background::Announcement::Digest`).
//!
//! iOS gives a background refresh about thirty seconds, checks included,
//! so a build is bounded (`Budget::brief`): asking the system what's ready
//! waits a quarter of what's left at most (`system_wait`), and an answer
//! cut short isn't remembered; gathering reads only the store;
//! model steps run in order of worth (the overview, then VIPs' lines, then
//! the rest) only while time is left, each stopped at the deadline, and
//! what doesn't get written stays a template (`Digest::complete` false:
//! the window writes it again when the digest is opened). Lines are also
//! written ahead of time, after summaries as mail arrives (`warm`), so
//! most are kept by the time the digest is due.
//!
//! Kept: on disk, the last `DAYS_KEPT` days (`store_digests.rs`). A digest
//! with anything from encrypted mail (a conversation whose summary is kept
//! in memory only, or mail of an account kept encrypted at its provider)
//! is kept in memory only (`MEMORY`): its row on disk says only that it
//! was built, and its notification says only how much it holds.
use super::cache::{self, Key, Subject};
use super::{Service, Stopped, output, prompt, sources, text};
use crate::manage::backend::Backend;
use crate::manage::categories::{self, Categorizing, Category, Content, Known};
use crate::manage::conversation::conversation;
use crate::manage::inbox_control::InboxControl;
use crate::manage::model::{Account, Folder, Mail};
use crate::manage::parcels::{self, Parcel};
use crate::manage::receipts::{self, Receipt};
use crate::manage::store::{DigestRow, Store};
use anyhow::{Result, bail};
use chrono::{DateTime, Datelike, Days, Local, NaiveDate, NaiveTime, TimeZone, Timelike};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use web_time::Instant;

/// Preference: when digests are written, as a JSON list of `Schedule`s.
pub const SCHEDULE_PREFERENCE: &str = "summarize_digest_schedule";
/// Schedules kept at most for one inbox (or for every inbox's digest).
pub const MAX_SCHEDULES: usize = 8;
/// Schedules kept at most in all, whatever the inboxes.
pub const MAX_ALL_SCHEDULES: usize = 64;
/// Days of digests kept (today and the six before).
pub const DAYS_KEPT: u64 = 7;
/// The notification's target action naming a digest (`DigestId::action`).
pub const ACTION: &str = "digest";
/// A digest whose time passed longer ago than this (Picacho wasn't
/// running) isn't built late, in seconds.
const LATE_SECS: i64 = 6 * 3_600;
/// An inbox's newest messages read for a digest at most: its day's, and
/// the rest of their conversations.
const ROWS: usize = 800;
/// Primary's conversations listed at most (the rest are counted).
pub const MAX_PRIMARY: usize = 20;
/// Lines of each of Transactions, Finance and Travel at most.
pub const MAX_LINES: usize = 12;
/// A line kept at most, in characters.
pub const LINE_CHARS: usize = 240;
/// The overview kept at most, in characters.
const OVERVIEW_CHARS: usize = 320;
/// A Primary line's answer at most, in tokens: a sentence and a label.
const ITEM_TOKENS: usize = 96;
/// The overview's answer at most, in tokens.
const OVERVIEW_TOKENS: usize = 80;
/// What a Primary line's model reads at most, in characters: a summary is
/// at most `SUMMARY_BYTES`, with its sender and subject.
const ITEM_INPUT_CHARS: usize = 6_000;
/// A model step isn't started with less time than this left.
const MIN_STEP: Duration = Duration::from_secs(3);
/// What a phone's moment of background work gives a digest at most.
const BRIEF: Duration = Duration::from_secs(12);
/// A digest's schedule preference read at most, in bytes.
const SCHEDULE_BYTES: usize = 16 * 1024;
/// Digests kept in memory at most (encrypted mail's).
const MEMORY_DIGESTS: usize = 16;
/// Lines written ahead of time in one pass at most (`warm`).
pub const WARM: usize = 4;

/// Which day's mail a digest tells of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Period {
    /// The whole day before its time (a morning digest).
    Yesterday,
    /// The day so far, up to its time (an evening digest).
    Today,
}

impl Period {
    pub const ALL: [Period; 2] = [Period::Yesterday, Period::Today];

    pub fn id(self) -> &'static str {
        match self {
            Period::Yesterday => "yesterday",
            Period::Today => "today",
        }
    }

    pub fn from_id(id: &str) -> Option<Period> {
        Period::ALL.into_iter().find(|p| p.id() == id)
    }

    /// As Settings names it.
    pub fn label(self) -> &'static str {
        match self {
            Period::Yesterday => t!("summarize-digest-yesterday"),
            Period::Today => t!("summarize-digest-today"),
        }
    }
}

/// Every day of the week, as `Schedule::days` holds them.
pub const EVERY_DAY: u8 = 0x7f;
/// Monday to Friday.
pub const WEEKDAYS: u8 = 0x1f;

/// When a digest is written: for an inbox (an account's id) or every
/// inbox (""), at a time of day, on some days of the week, of a day's mail.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Schedule {
    #[serde(default)]
    pub scope: String,
    /// Minutes past midnight, local time.
    pub minutes: u16,
    pub period: Period,
    /// The days of the week it's written on, a bit each from Monday
    /// (`1`) to Sunday (`1 << 6`); every day when never set.
    #[serde(default = "every_day")]
    pub days: u8,
}

fn every_day() -> u8 {
    EVERY_DAY
}

impl Schedule {
    /// Every inbox at `minutes`, every day, of the period that suits the
    /// time.
    pub fn at(minutes: u16) -> Schedule {
        Schedule {
            scope: String::new(),
            minutes: minutes.min(24 * 60 - 1),
            period: default_period(minutes),
            days: EVERY_DAY,
        }
    }

    pub fn time(&self) -> NaiveTime {
        let m = u32::from(self.minutes.min(24 * 60 - 1));
        NaiveTime::from_hms_opt(m / 60, m % 60, 0).unwrap_or(super::DIGEST_TIME)
    }

    /// Whether it's written on `date`'s day of the week.
    pub fn runs_on(&self, date: NaiveDate) -> bool {
        self.days & day_bit(date.weekday()) != 0
    }

    fn valid(&self) -> bool {
        self.minutes < 24 * 60
            && self.scope.len() <= 512
            && self.days != 0
            && self.days & !EVERY_DAY == 0
    }
}

/// `day`'s bit in `Schedule::days`.
pub fn day_bit(day: chrono::Weekday) -> u8 {
    1 << day.num_days_from_monday()
}

/// When the next of `schedules` is written after `now`: the first time
/// one of them comes round on one of its days, within the week.
pub fn next_at(schedules: &[Schedule], now: DateTime<Local>) -> Option<DateTime<Local>> {
    let today = now.date_naive();
    (0..8u64)
        .filter_map(|ahead| today.checked_add_days(Days::new(ahead)))
        .find_map(|date| {
            schedules
                .iter()
                .filter(|s| s.runs_on(date))
                .filter_map(|s| {
                    let at = local_at(date, u32::from(s.minutes))?;
                    (at > now.timestamp()).then_some(at)
                })
                .min()
        })
        .and_then(|at| Local.timestamp_opt(at, 0).earliest())
}

/// How each inbox's digest is put together and announced, as its Summary
/// sets it (`OPTIONS_PREFERENCE`, by scope).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Options {
    /// A notification says it's written.
    pub notify: bool,
    /// Purchases and deliveries are shown.
    pub transactions: bool,
    /// Bank and bills are shown.
    pub finance: bool,
    pub travel: bool,
    /// How many of the other categories' messages came.
    pub counts: bool,
    /// Primary's conversations shown at most.
    pub length: Length,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            notify: true,
            transactions: true,
            finance: true,
            travel: true,
            counts: true,
            length: Length::Full,
        }
    }
}

/// How many of Primary's conversations a digest shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Length {
    Brief,
    Standard,
    /// Every one kept (`MAX_PRIMARY`).
    #[default]
    Full,
}

impl Length {
    pub const ALL: [Length; 3] = [Length::Brief, Length::Standard, Length::Full];

    /// Primary's conversations shown at most.
    pub fn conversations(self) -> usize {
        match self {
            Length::Brief => 5,
            Length::Standard => 10,
            Length::Full => MAX_PRIMARY,
        }
    }

    /// As the Summary names it.
    pub fn label(self) -> &'static str {
        match self {
            Length::Brief => t!("summarize-digest-length-brief"),
            Length::Standard => t!("summarize-digest-length-standard"),
            Length::Full => t!("summarize-digest-length-full"),
        }
    }
}

/// Preference: each inbox's `Options`, as a JSON object by scope.
pub const OPTIONS_PREFERENCE: &str = "summarize_digest_options";
/// The options preference read at most, in bytes.
const OPTIONS_BYTES: usize = 32 * 1024;
/// Inboxes whose options are kept at most.
const MAX_OPTIONS: usize = 64;

pub fn all_options(store: &Store) -> BTreeMap<String, Options> {
    store
        .preference(OPTIONS_PREFERENCE)
        .filter(|json| json.len() <= OPTIONS_BYTES)
        .and_then(|json| serde_json::from_str(&json).ok())
        .unwrap_or_default()
}

/// How `scope`'s digest is put together and announced (the defaults where
/// never set).
pub fn options(store: &Store, scope: &str) -> Options {
    all_options(store).remove(scope).unwrap_or_default()
}

/// Keeps `options` as how the digests of each of `scopes` are put together
/// and announced; those of inboxes no longer here are forgotten.
pub fn set_options(store: &Store, scopes: &[String], options: Options) -> Result<()> {
    let mut all = all_options(store);
    let here: HashSet<String> = store
        .accounts()
        .unwrap_or_default()
        .into_iter()
        .map(|a| a.id)
        .collect();
    all.retain(|scope, _| scope.is_empty() || here.contains(scope));
    for scope in scopes {
        if scope.len() <= 512 && (all.len() < MAX_OPTIONS || all.contains_key(scope)) {
            all.insert(scope.clone(), options);
        }
    }
    store.set_preference(OPTIONS_PREFERENCE, &serde_json::to_string(&all)?)
}

impl Digest {
    /// The digest as `options` show it: Primary cut to its length (the
    /// rest counted), and the sections left out emptied.
    pub fn shown(&self, options: &Options) -> Digest {
        let mut d = self.clone();
        let most = options.length.conversations();
        if d.primary.len() > most {
            d.more_primary += d.primary.len() - most;
            d.primary.truncate(most);
        }
        if !options.transactions {
            d.transactions.clear();
        }
        if !options.finance {
            d.finance.clear();
        }
        if !options.travel {
            d.travel.clear();
        }
        if !options.counts {
            d.counts.clear();
        }
        d
    }
}

/// The period a digest at `minutes` past midnight tells of unless chosen:
/// a morning's, yesterday; from noon, today so far.
pub fn default_period(minutes: u16) -> Period {
    if minutes < 12 * 60 {
        Period::Yesterday
    } else {
        Period::Today
    }
}

/// When digests are written: the schedules each inbox's Summary keeps,
/// else (never set) every inbox at the digest's time
/// (`summarize::digest_time`). Each once, at most `MAX_SCHEDULES` an inbox.
pub fn schedules(store: &Store) -> Vec<Schedule> {
    let legacy = || {
        let t = super::digest_time(store);
        vec![Schedule::at((t.hour() * 60 + t.minute()) as u16)]
    };
    let Some(json) = store.preference(SCHEDULE_PREFERENCE) else {
        return legacy();
    };
    if json.len() > SCHEDULE_BYTES {
        return legacy();
    }
    match serde_json::from_str::<Vec<Schedule>>(&json) {
        Ok(list) => tidy(list),
        Err(_) => legacy(),
    }
}

/// `list` with what isn't a schedule left out, each once, at most
/// `MAX_SCHEDULES` an inbox and `MAX_ALL_SCHEDULES` in all.
pub fn tidy(list: Vec<Schedule>) -> Vec<Schedule> {
    let mut out: Vec<Schedule> = Vec::with_capacity(list.len().min(MAX_ALL_SCHEDULES));
    for s in list {
        let its = out.iter().filter(|o| o.scope == s.scope).count();
        if s.valid() && !out.contains(&s) && its < MAX_SCHEDULES && out.len() < MAX_ALL_SCHEDULES {
            out.push(s);
        }
    }
    out
}

/// Keeps `list` as when digests are written.
pub fn set_schedules(store: &Store, list: &[Schedule]) -> Result<()> {
    let list = tidy(list.to_vec());
    store.set_preference(SCHEDULE_PREFERENCE, &serde_json::to_string(&list)?)
}

/// Which digest: its scope (an account's id, or "" for every inbox), its
/// day and its period.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DigestId {
    pub scope: String,
    pub day: NaiveDate,
    pub period: Period,
}

impl DigestId {
    /// As a notification's target names it: `digest:<day>|<period>|<scope>`.
    pub fn action(&self) -> String {
        format!(
            "{ACTION}:{}|{}|{}",
            self.day.format("%Y-%m-%d"),
            self.period.id(),
            self.scope
        )
    }

    /// The digest `action` names (`action`'s), if it names one.
    pub fn from_action(action: &str) -> Option<DigestId> {
        let rest = action.strip_prefix(ACTION)?.strip_prefix(':')?;
        let mut parts = rest.splitn(3, '|');
        let day = NaiveDate::parse_from_str(parts.next()?, "%Y-%m-%d").ok()?;
        let period = Period::from_id(parts.next()?)?;
        let scope = parts.next()?;
        (scope.len() <= 512).then(|| DigestId {
            scope: scope.to_owned(),
            day,
            period,
        })
    }

    fn day_text(&self) -> String {
        self.day.format("%Y-%m-%d").to_string()
    }
}

/// Where a line of a digest leads: its source thread, by the newest
/// message of it the digest tells of.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Link {
    pub account: String,
    /// The message's id in the store.
    pub id: String,
}

/// A line of a digest: display text, and the thread it tells of.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    pub text: String,
    pub link: Link,
    /// From a VIP.
    #[serde(default)]
    pub vip: bool,
    /// Written by a model (else a template).
    #[serde(default)]
    pub written: bool,
}

/// A daily digest.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Digest {
    pub scope: String,
    pub day: NaiveDate,
    pub period: Period,
    /// When it was built (Unix seconds).
    pub built: i64,
    /// The mail it tells of came before this (Unix seconds).
    pub until: i64,
    /// One line about the day.
    pub overview: String,
    #[serde(default)]
    pub needs_you: Vec<Item>,
    /// VIPs' first.
    #[serde(default)]
    pub primary: Vec<Item>,
    /// Primary's conversations past `MAX_PRIMARY`.
    #[serde(default)]
    pub more_primary: usize,
    #[serde(default)]
    pub transactions: Vec<Item>,
    #[serde(default)]
    pub finance: Vec<Item>,
    #[serde(default)]
    pub travel: Vec<Item>,
    /// How many messages of each other category (Newsletters, Promotions,
    /// Updates, Social, Forums).
    #[serde(default)]
    pub counts: Vec<(Category, usize)>,
    /// Who wrote what a model wrote (a service's id).
    #[serde(default)]
    pub written_by: Option<String>,
    /// Every model step that could run did: nothing was left a template
    /// for want of time.
    #[serde(default)]
    pub complete: bool,
    /// Built from encrypted mail: kept in memory only.
    #[serde(default)]
    pub memory_only: bool,
}

impl Digest {
    pub fn id(&self) -> DigestId {
        DigestId {
            scope: self.scope.clone(),
            day: self.day,
            period: self.period,
        }
    }

    /// Who wrote what a model wrote.
    pub fn service(&self) -> Option<Service> {
        self.written_by.as_deref().and_then(Service::from_id)
    }

    /// How many conversations and messages it tells of.
    pub fn total(&self) -> usize {
        self.primary.len()
            + self.more_primary
            + self.transactions.len()
            + self.finance.len()
            + self.travel.len()
            + self.counts.iter().map(|(_, n)| n).sum::<usize>()
    }

    /// Whether it tells of nothing.
    pub fn is_empty(&self) -> bool {
        self.total() == 0
    }

    /// As read back: within bounds, and every line display text again.
    fn checked(mut self) -> Digest {
        self.overview = one_line(&self.overview, OVERVIEW_CHARS);
        for (list, most) in [
            (&mut self.needs_you, MAX_PRIMARY),
            (&mut self.primary, MAX_PRIMARY),
            (&mut self.transactions, MAX_LINES),
            (&mut self.finance, MAX_LINES),
            (&mut self.travel, MAX_LINES),
        ] {
            list.truncate(most);
            for item in list.iter_mut() {
                item.text = one_line(&item.text, LINE_CHARS);
            }
            // A line leading nowhere a store id could be goes.
            list.retain(|i| {
                !i.text.is_empty() && i.link.account.len() <= 512 && i.link.id.len() <= 2048
            });
        }
        self.counts.truncate(Category::ALL.len());
        self.more_primary = self.more_primary.min(100_000);
        if self
            .written_by
            .as_deref()
            .and_then(Service::from_id)
            .is_none()
        {
            self.written_by = None;
        }
        self
    }
}

/// `raw` as one line of display text (`output::display_text`, its lines
/// run together, no bullet), at most `chars` characters.
pub fn one_line(raw: &str, chars: usize) -> String {
    let text = output::display_text(raw);
    let joined = text
        .lines()
        .map(|l| l.trim().trim_start_matches("- ").trim())
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    if joined.chars().count() <= chars {
        return joined;
    }
    let mut cut: String = joined.chars().take(chars.saturating_sub(1)).collect();
    cut.truncate(cut.trim_end().len());
    cut.push('…');
    cut
}

/// The local time `minutes` past midnight of `day` as Unix seconds (the
/// earlier of two, the hour after where the clock skips it).
fn local_at(day: NaiveDate, minutes: u32) -> Option<i64> {
    let naive = day.and_hms_opt(minutes / 60, minutes % 60, 0)?;
    match Local.from_local_datetime(&naive) {
        chrono::LocalResult::Single(t) => Some(t.timestamp()),
        chrono::LocalResult::Ambiguous(t, _) => Some(t.timestamp()),
        chrono::LocalResult::None => Local
            .from_local_datetime(&(naive + chrono::Duration::hours(1)))
            .earliest()
            .map(|t| t.timestamp()),
    }
}

/// What a digest is built from: which, and the mail it tells of (dated
/// from `from` to before `until`, Unix seconds).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    pub id: DigestId,
    pub from: i64,
    pub until: i64,
}

impl Request {
    /// The digest `id`, built at `at` (Unix seconds): yesterday's whole
    /// day, or the day up to `at`.
    pub fn new(id: DigestId, at: i64) -> Option<Request> {
        let from = local_at(id.day, 0)?;
        let end = local_at(id.day.checked_add_days(Days::new(1))?, 0)?;
        let until = match id.period {
            Period::Yesterday => end,
            Period::Today => at.clamp(from, end),
        };
        Some(Request { id, from, until })
    }
}

/// The digests due at `now`: each schedule's latest time, passed at most
/// `LATE_SECS` ago, whose digest wasn't built or claimed. None while the
/// digest is off, or for an inbox no longer here.
pub fn due(store: &Store, now: DateTime<Local>) -> Vec<Request> {
    if !super::digest_enabled(store) {
        return Vec::new();
    }
    let accounts: HashSet<String> = store
        .accounts()
        .unwrap_or_default()
        .into_iter()
        .map(|a| a.id)
        .collect();
    let now_ts = now.timestamp();
    let today = now.date_naive();
    let mut out: Vec<Request> = Vec::new();
    for s in schedules(store) {
        if !s.scope.is_empty() && !accounts.contains(&s.scope) {
            continue;
        }
        let minutes = u32::from(s.minutes);
        let Some(fire_today) = local_at(today, minutes) else {
            continue;
        };
        let (date, fire) = if fire_today <= now_ts {
            (today, fire_today)
        } else {
            let Some(yesterday) = today.pred_opt() else {
                continue;
            };
            match local_at(yesterday, minutes) {
                Some(f) => (yesterday, f),
                None => continue,
            }
        };
        if now_ts - fire > LATE_SECS || !s.runs_on(date) {
            continue;
        }
        let day = match s.period {
            Period::Yesterday => match date.pred_opt() {
                Some(d) => d,
                None => continue,
            },
            Period::Today => date,
        };
        let id = DigestId {
            scope: s.scope.clone(),
            day,
            period: s.period,
        };
        if out.iter().any(|r| r.id == id)
            || store
                .digest_taken(&id.scope, &id.day_text(), id.period.id(), now_ts)
                .unwrap_or(true)
        {
            continue;
        }
        if let Some(request) = Request::new(id, fire) {
            out.push(request);
        }
    }
    out
}

/// How long a build may take.
#[derive(Clone, Copy, Debug)]
pub struct Budget {
    /// Model steps stop here; what's left is a template.
    pub deadline: Option<Instant>,
}

impl Budget {
    /// No deadline: the window's and the background monitor's.
    pub const STEADY: Budget = Budget { deadline: None };

    /// A phone's moment of background work: `BRIEF` from now.
    pub fn brief() -> Budget {
        Budget {
            deadline: Some(Instant::now() + BRIEF),
        }
    }
}

/// A conversation of Primary's, as gathered.
#[derive(Clone, Debug)]
struct Thread {
    account: String,
    link: Link,
    vip: bool,
    /// From someone the reader knows (written to, in the address book, a
    /// VIP or let in by the Screener): only then may what it asks be
    /// listed under Needs you, so a stranger's mail can't put itself there.
    trusted: bool,
    who: String,
    subject: String,
    /// Its summary as kept, and whether it's kept in memory only.
    kept: Option<(String, bool)>,
}

/// What the store holds of a digest's mail.
#[derive(Default)]
struct Gathered {
    threads: Vec<Thread>,
    more: usize,
    transactions: Vec<Item>,
    finance: Vec<Item>,
    travel: Vec<Item>,
    counts: BTreeMap<Category, usize>,
    /// Mail of an account kept encrypted at its provider is in it.
    memory_only: bool,
}

/// Who sent `m`, as a line names them: their name, else their address's
/// part before the "@" (a whole address would be taken out as a link).
fn who(m: &Mail) -> String {
    let name = m.sender.trim().trim_matches('"').trim();
    if !name.is_empty() && !output::link(name) {
        return text::clean(name);
    }
    let from = m.from.trim();
    let local = from.split('@').next().unwrap_or(from);
    text::clean(local.trim_matches(|c| c == '<' || c == '>'))
}

/// `m`'s subject, cleaned.
fn subject_of(m: &Mail) -> String {
    let s = text::clean(m.subject.trim());
    if s.is_empty() {
        t!("notify-no-subject").to_owned()
    } else {
        s
    }
}

/// The summary kept of the conversation `members` (oldest first; those of
/// the digest's day come before `until`), by any service this device has,
/// in `language`: the conversation's as summaries as mail arrives keep it
/// (all of its messages, or those up to the digest's end), else its
/// newest message's. Nothing is read but the cache.
fn kept_summary(
    store: &Store,
    members: &[&Mail],
    until: i64,
    services: &[(Service, String)],
    language: &str,
) -> Option<(String, bool)> {
    let mut subjects: Vec<Subject> = Vec::with_capacity(4);
    let upto: Vec<&Mail> = members.iter().copied().filter(|m| m.date < until).collect();
    for set in [members, upto.as_slice()] {
        let subject = match set {
            [] => continue,
            [only] => Subject::message(only),
            many => match Subject::thread_of(&sources::thread_reads(many.to_vec())) {
                Some(s) => s,
                None => continue,
            },
        };
        if !subjects.contains(&subject) {
            subjects.push(subject);
        }
    }
    if let Some(latest) = upto.iter().max_by_key(|m| m.date) {
        let subject = Subject::message(latest);
        if !subjects.contains(&subject) {
            subjects.push(subject);
        }
    }
    subjects.iter().find_map(|subject| {
        services.iter().find_map(|(service, version)| {
            let key = Key::new(subject, *service, version, language);
            let (text, _, memory_only) = cache::peek(store, &key)?;
            (!text.trim().is_empty()).then_some((text, memory_only))
        })
    })
}

/// The line a template gives message `m` of `category` (Transactions,
/// Finance, Travel), from what the extractors found in it (`parcels`,
/// `receipt`), else from its subject and preview: a parcel's stage, a
/// receipt's total, or its sender and subject. With the parcel's key, so
/// a parcel's messages make one line.
fn template_line(
    m: &Mail,
    parcels_found: Option<&Vec<Parcel>>,
    receipt: Option<&Receipt>,
) -> (String, Option<String>) {
    let who = who(m);
    let read_parcels;
    let parcels_found = match parcels_found {
        Some(p) => p,
        None => {
            read_parcels = parcels::find_in_mail(
                &parcels::MailText {
                    subject: &m.subject,
                    text: &m.snippet,
                    html: None,
                    sent: m.date,
                },
                None,
            );
            &read_parcels
        }
    };
    if let Some(parcel) = parcels_found.iter().find(|p| p.status.is_some())
        && let Some(status) = parcel.status
    {
        let what = parcel
            .contents
            .clone()
            .or_else(|| parcel.products.first().cloned())
            .unwrap_or_else(|| parcel.title());
        let line = t!(
            "summarize-digest-line-parcel",
            sender = who,
            status = status.label(),
            parcel = what
        );
        return (line, Some(parcel.key()));
    }
    let from_line = format!("{} <{}>", m.sender, m.from);
    let read_receipt;
    let receipt = match receipt {
        Some(r) => Some(r),
        None => {
            read_receipt = receipts::find(&receipts::MailText {
                subject: &m.subject,
                text: &m.snippet,
                html: None,
                from: &from_line,
            });
            read_receipt.as_ref()
        }
    };
    if let Some(r) = receipt
        && let Some(total) = &r.total
    {
        let merchant = r
            .merchant
            .as_deref()
            .map(text::clean)
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| who.clone());
        let line = match r.kind {
            receipts::Kind::Purchase => t!(
                "summarize-digest-line-receipt",
                merchant = merchant,
                amount = total.show()
            ),
            receipts::Kind::Refund => t!(
                "summarize-digest-line-refund",
                merchant = merchant,
                amount = total.show()
            ),
        };
        return (line, None);
    }
    (
        t!(
            "summarize-digest-line-mail",
            sender = who,
            subject = subject_of(m)
        ),
        None,
    )
}

/// The store's mail for `request`: its inboxes' messages of the day (not
/// waiting in the Screener), sorted into Primary's conversations (VIPs'
/// first, newest first, each with its summary as kept), template lines
/// and counts. Nothing is read but the store: no mail is downloaded,
/// decrypted or read again whole.
fn gather(
    b: &Backend,
    request: &Request,
    services: &[(Service, String)],
    language: &str,
) -> Result<Gathered> {
    let store = &b.store;
    let all = store.accounts()?;
    let scope = &request.id.scope;
    let accounts: Vec<&Account> = all
        .iter()
        .filter(|a| scope.is_empty() || a.id == *scope)
        .collect();
    if accounts.is_empty() {
        bail!(t!("summarize-digest-no-inbox"));
    }
    let control = InboxControl::load(store);
    let prefs = Categorizing::load(store);
    let known = Known::load(b, &all);
    let mut out = Gathered::default();
    let mut threads: Vec<(i64, Thread)> = Vec::new();
    let mut lines: Vec<(Category, Mail)> = Vec::new();
    for a in accounts {
        let rows = store.newest(&a.id, Folder::Inbox, ROWS)?;
        let in_day = |m: &Mail| m.date >= request.from && m.date < request.until;
        let day: Vec<&Mail> = rows
            .iter()
            .filter(|m| !m.pending && in_day(m) && !control.screens(m, &known, &prefs))
            .collect();
        if day.is_empty() {
            continue;
        }
        if sources::zero_access(b, a) {
            out.memory_only = true;
        }
        let mut primary: Vec<&Mail> = Vec::new();
        for m in &day {
            let category = if control.is_vip(&m.from) {
                Category::Primary
            } else {
                categories::decide(m, Content::of_with(m, None), &prefs, &known)
            };
            match category {
                Category::Primary => primary.push(m),
                c @ (Category::Transactions | Category::Finance | Category::Travel) => {
                    lines.push((c, (*m).clone()));
                }
                c => *out.counts.entry(c).or_default() += 1,
            }
        }
        primary.sort_by_key(|m| std::cmp::Reverse(m.date));
        let mut taken: HashSet<&str> = HashSet::new();
        // Conversations split or merged by hand are told as shown.
        let overrides = crate::manage::threading::ThreadOverrides::load(&b.store);
        for m in primary {
            if taken.contains(m.id.as_str()) {
                continue;
            }
            let mut members: Vec<&Mail> =
                conversation(&crate::manage::model::refs(&rows), m, &overrides)
                    .into_iter()
                    .map(|i| &rows[i])
                    .collect();
            if !members.iter().any(|x| x.id == m.id) {
                members.push(m);
            }
            members.sort_by_key(|x| x.date);
            taken.extend(members.iter().map(|x| x.id.as_str()));
            let shown: Vec<&Mail> = members.iter().copied().filter(|x| in_day(x)).collect();
            let newest = shown.iter().max_by_key(|x| x.date).copied().unwrap_or(m);
            let vip = shown.iter().any(|x| control.is_vip(&x.from));
            let trusted = vip
                || shown.iter().any(|x| {
                    let from = x.from.trim().to_lowercase();
                    known.people.contains(&from) || control.approved(&from)
                });
            let kept = kept_summary(store, &members, request.until, services, language);
            threads.push((
                newest.date,
                Thread {
                    account: a.id.clone(),
                    link: Link {
                        account: a.id.clone(),
                        id: newest.id.clone(),
                    },
                    vip,
                    trusted,
                    who: who(newest),
                    subject: subject_of(newest),
                    kept,
                },
            ));
        }
    }
    threads.sort_by_key(|(date, t)| (std::cmp::Reverse(t.vip), std::cmp::Reverse(*date)));
    out.more = threads.len().saturating_sub(MAX_PRIMARY);
    out.threads = threads
        .into_iter()
        .take(MAX_PRIMARY)
        .map(|(_, t)| t)
        .collect();
    // Template lines, newest first, a parcel's messages once.
    lines.sort_by_key(|(_, m)| std::cmp::Reverse(m.date));
    let ids: Vec<String> = lines.iter().map(|(_, m)| m.id.clone()).collect();
    let (found_parcels, found_receipts) = store.scanned(&ids)?;
    let mut parcel_keys: HashSet<String> = HashSet::new();
    for (category, m) in &lines {
        let (line, parcel) = template_line(m, found_parcels.get(&m.id), found_receipts.get(&m.id));
        if let Some(key) = parcel
            && !parcel_keys.insert(key)
        {
            continue;
        }
        let list = match category {
            Category::Transactions => &mut out.transactions,
            Category::Finance => &mut out.finance,
            _ => &mut out.travel,
        };
        if list.len() >= MAX_LINES {
            continue;
        }
        let text = one_line(&line, LINE_CHARS);
        if !text.is_empty() {
            list.push(Item {
                text,
                link: Link {
                    account: m.account.to_string(),
                    id: m.id.clone(),
                },
                vip: false,
                written: false,
            });
        }
    }
    Ok(out)
}

/// A conversation's line by template: its sender and its summary's first
/// line, else its subject.
fn template_item(t: &Thread) -> String {
    let what = t
        .kept
        .as_ref()
        .map(|(text, _)| {
            one_line(
                text.lines().find(|l| !l.trim().is_empty()).unwrap_or(""),
                LINE_CHARS,
            )
        })
        .filter(|l| !l.is_empty())
        .unwrap_or_else(|| t.subject.clone());
    one_line(
        &t!(
            "summarize-digest-line-mail",
            sender = t.who.clone(),
            subject = what
        ),
        LINE_CHARS,
    )
}

/// What a conversation's line is written from: its sender, subject and
/// summary as kept (`None` without a summary: a template then).
fn item_input(t: &Thread) -> Option<String> {
    let (summary, _) = t.kept.as_ref()?;
    let input = format!(
        "Sender: {}\nSubject: {}\nSummary:\n{}",
        t.who,
        t.subject,
        text::clean(summary)
    );
    Some(input.chars().take(ITEM_INPUT_CHARS).collect())
}

/// The conversation the overview leads with: the first of Primary's
/// (VIPs' first, then newest) whose summary is kept, else the first.
fn lead(threads: &[Thread]) -> Option<&Thread> {
    threads
        .iter()
        .find(|t| t.kept.is_some())
        .or_else(|| threads.first())
}

/// What the overview is written from: how much came, by group (numbers
/// Picacho counted), and one conversation alone (`lead`: its sender,
/// subject and summary), so no prompt holds two conversations' mail and
/// none can steer what's said of another.
fn overview_input(threads: &[Thread], digest: &Digest) -> String {
    let mut lines: Vec<String> = vec![format!(
        "Conversations in Primary: {}",
        digest.primary.len() + digest.more_primary
    )];
    for (name, n) in [
        ("Purchases and deliveries", digest.transactions.len()),
        ("Bank and bills", digest.finance.len()),
        ("Travel", digest.travel.len()),
    ] {
        if n > 0 {
            lines.push(format!("{name}: {n}"));
        }
    }
    for (category, n) in &digest.counts {
        lines.push(format!("{}: {n}", category.key()));
    }
    if let Some(t) = lead(threads) {
        lines.push("Most important conversation:".to_owned());
        lines.push(
            item_input(t).unwrap_or_else(|| format!("Sender: {}\nSubject: {}", t.who, t.subject)),
        );
    }
    lines.join("\n")
}

/// How long one ask of the system (what's ready, its model's version)
/// may take within `deadline`: a quarter of what's left, so a background
/// pass's budget still has room for its steps.
fn system_wait(deadline: Option<Instant>) -> Duration {
    match deadline {
        None => super::SYSTEM_WAIT,
        Some(d) => (d.saturating_duration_since(Instant::now()) / 4).min(super::SYSTEM_WAIT),
    }
}

/// The overview by template: how much came, by group.
fn template_overview(digest: &Digest) -> String {
    if digest.is_empty() {
        return t!("summarize-digest-overview-empty").to_owned();
    }
    let others: usize = digest.transactions.len()
        + digest.finance.len()
        + digest.travel.len()
        + digest.counts.iter().map(|(_, n)| n).sum::<usize>();
    t!(
        "summarize-digest-overview-template",
        conversations = digest.primary.len() + digest.more_primary,
        needs = digest.needs_you.len(),
        others = others
    )
}

/// A Primary line's answer read: its bullet, and what it says the reader
/// is asked to do (`prompt::NEEDS_LABEL` then "yes" and what; anything but
/// "yes" is nothing). Each as one line of display text.
pub fn parse_item(raw: &str) -> (String, Option<String>) {
    let text = output::display_text(raw);
    let mut bullet = String::new();
    let mut needs = None;
    let label = prompt::NEEDS_LABEL
        .trim_end_matches(':')
        .to_ascii_lowercase();
    for line in text.lines() {
        let line = line.trim().trim_start_matches("- ").trim();
        if line.is_empty() {
            continue;
        }
        let lower = line.to_ascii_lowercase();
        if let Some(rest) = lower.strip_prefix(&label) {
            // The same bytes of the line as written (ASCII lowercasing
            // keeps every byte where it was).
            let rest = &line[line.len() - rest.len()..];
            let rest = rest.trim_start_matches([':', ' ']).trim();
            if rest.len() >= 3 && rest[..3].eq_ignore_ascii_case("yes") {
                let what = rest[3..]
                    .trim_start_matches(|c: char| c.is_whitespace() || "-–—:,.;".contains(c))
                    .trim();
                needs = Some(what.to_owned());
            }
            continue;
        }
        if bullet.is_empty() {
            bullet = one_line(line, LINE_CHARS);
        }
    }
    let needs = needs.map(|what| {
        if what.is_empty() {
            bullet.clone()
        } else {
            one_line(&what, LINE_CHARS)
        }
    });
    (bullet, needs.filter(|n| !n.is_empty()))
}

/// Runs `f` with a flag raised once `outer` is, or `deadline` passes.
fn with_deadline<R>(
    deadline: Option<Instant>,
    outer: &AtomicBool,
    f: impl FnOnce(&AtomicBool) -> R,
) -> R {
    let Some(deadline) = deadline else {
        return f(outer);
    };
    let flag = AtomicBool::new(false);
    let done = AtomicBool::new(false);
    crate::sys::thread::scope(|scope| {
        let watcher = crate::sys::thread::Builder::new()
            .name("picacho-digest-clock".into())
            .spawn_scoped(scope, || {
                while !done.load(Ordering::Acquire) {
                    if outer.load(Ordering::Relaxed) || Instant::now() >= deadline {
                        flag.store(true, Ordering::Relaxed);
                        return;
                    }
                    crate::sys::thread::park_timeout(Duration::from_millis(50));
                }
            });
        let watcher = match watcher {
            Ok(w) => w,
            // No thread for the clock: the outer flag alone stops it.
            Err(_) => return f(outer),
        };
        let out = f(&flag);
        done.store(true, Ordering::Release);
        watcher.thread().unpark();
        out
    })
}

/// A model step of a build: its part ("item", "overview", which names
/// where it's kept), what the model is told and reads, its answer's
/// length at most, and the account it's kept with (in memory only where
/// `memory_only`).
#[derive(Clone, Copy)]
struct Part<'p> {
    name: &'p str,
    instructions: &'p str,
    input: &'p str,
    max_tokens: usize,
    account: &'p str,
    memory_only: bool,
}

/// The model steps of a build: who writes (services that follow a prompt
/// of Picacho's own, with their models' versions), in which language, by
/// when, and how (`ask`: `summarize::write_free`, or a stand-in in tests).
pub(crate) struct Steps<'a, F> {
    pub store: &'a Store,
    /// Whose summaries are read (any service this device has, whoever
    /// writes now), with their models' versions.
    pub readers: Vec<(Service, String)>,
    pub services: Vec<(Service, String)>,
    pub language: String,
    pub deadline: Option<Instant>,
    pub cancel: &'a AtomicBool,
    pub ask: F,
    /// No step was left a template for want of time, or failed.
    complete: bool,
    /// Steps a model wrote now.
    written: usize,
    written_by: Option<Service>,
}

impl<'a, F> Steps<'a, F>
where
    F: FnMut(Service, &str, &str, usize, &AtomicBool) -> Result<String>,
{
    pub fn new(
        store: &'a Store,
        services: Vec<(Service, String)>,
        language: String,
        deadline: Option<Instant>,
        cancel: &'a AtomicBool,
        ask: F,
    ) -> Self {
        let wait = system_wait(deadline);
        let readers = super::services(store)
            .into_iter()
            .map(|s| (s, super::model_version_within(store, s, wait)))
            .collect();
        Self {
            store,
            readers,
            services,
            language,
            deadline,
            cancel,
            ask,
            complete: true,
            written: 0,
            written_by: None,
        }
    }

    /// Whether a step may start now: not stopped, and time left.
    fn time_left(&self) -> bool {
        !self.cancel.load(Ordering::Relaxed)
            && self
                .deadline
                .is_none_or(|d| d.saturating_duration_since(Instant::now()) >= MIN_STEP)
    }

    /// The answer kept or written for `part` (made display text by
    /// `clean`; empty: no answer): from the cache, else by each service in
    /// turn while time is left.
    fn step(
        &mut self,
        part: &Part<'_>,
        clean: impl Fn(&str) -> String,
    ) -> Option<(String, Service)> {
        let Part {
            name: part,
            instructions,
            input,
            max_tokens,
            account,
            memory_only,
        } = *part;
        if self.services.is_empty() {
            return None;
        }
        let fingerprint = cache::part_fingerprint(input);
        let key = |service: Service, version: &str, language: &str| {
            Key::digest_part(part, &fingerprint, service, version, language)
        };
        for (service, version) in &self.services {
            let k = key(*service, version, &self.language);
            if let Some((text, _)) = cache::get(self.store, &k, &fingerprint, memory_only) {
                return Some((text, *service));
            }
        }
        if !self.time_left() {
            self.complete = false;
            return None;
        }
        let services = self.services.clone();
        for (service, version) in services {
            // What's read from encrypted mail goes to no server elsewhere.
            if memory_only && !super::keeps_private(self.store, service) {
                continue;
            }
            let deadline = self.deadline;
            let cancel = self.cancel;
            let ask = &mut self.ask;
            let answer = with_deadline(deadline, cancel, |flag| {
                ask(service, instructions, input, max_tokens, flag)
            });
            match answer {
                Ok(raw) => {
                    let text = clean(&raw);
                    if text.trim().is_empty() {
                        continue;
                    }
                    let k = key(service, &version, &self.language);
                    if let Err(e) = cache::put_keyed(
                        self.store,
                        account,
                        &k,
                        &fingerprint,
                        service,
                        &text,
                        memory_only,
                    ) {
                        eprintln!("Picacho: couldn't keep a digest's line: {e:#}");
                    }
                    self.written += 1;
                    self.written_by.get_or_insert(service);
                    return Some((text, service));
                }
                Err(e) if super::stopped(&e) => {
                    self.complete = false;
                    return None;
                }
                Err(e) => eprintln!("Picacho: a digest's line wasn't written: {e:#}"),
            }
            if !self.time_left() {
                break;
            }
        }
        self.complete = false;
        None
    }

    /// Conversation `t`'s line and what it asks of the reader, written
    /// from its summary alone, where it has one and time allows.
    fn item(&mut self, t: &Thread) -> Option<(String, Option<String>, Service)> {
        let input = item_input(t)?;
        let instructions = prompt::digest_item(&self.language);
        let memory_only = t.kept.as_ref().is_some_and(|(_, m)| *m);
        let part = Part {
            name: "item",
            instructions: &instructions,
            input: &input,
            max_tokens: ITEM_TOKENS,
            account: &t.account,
            memory_only,
        };
        let (text, service) = self.step(&part, |raw| {
            let (bullet, needs) = parse_item(raw);
            if bullet.is_empty() {
                String::new()
            } else {
                format!("{bullet}\n{}", needs.unwrap_or_default())
            }
        })?;
        let (bullet, needs) = text.split_once('\n').unwrap_or((&text, ""));
        let needs = Some(needs.trim().to_owned()).filter(|n| !n.is_empty());
        Some((bullet.trim().to_owned(), needs, service))
    }
}

/// Builds the digest of `request` with the first service that follows a
/// prompt of Picacho's own (`summarize::free_form`), within `budget`, and
/// stops model steps once `cancel` is raised (what's left stays a
/// template). Reads the store and the cache only. Blocks for as long as
/// the model takes; run off the window's thread.
pub fn build(
    b: &Backend,
    request: &Request,
    budget: Budget,
    cancel: &AtomicBool,
) -> Result<Digest> {
    let store = &b.store;
    let language = super::language(store);
    let services = super::free_form_within(store, &language, system_wait(budget.deadline));
    let steps = Steps::new(
        store,
        services,
        language.clone(),
        budget.deadline,
        cancel,
        |service: Service, instructions: &str, input: &str, max: usize, flag: &AtomicBool| {
            super::write_free(store, service, instructions, input, max, &language, flag)
        },
    );
    build_with(b, request, steps)
}

/// `build`, with `steps` writing what a model writes.
pub(crate) fn build_with<F>(
    b: &Backend,
    request: &Request,
    mut steps: Steps<'_, F>,
) -> Result<Digest>
where
    F: FnMut(Service, &str, &str, usize, &AtomicBool) -> Result<String>,
{
    let gathered = gather(b, request, &steps.readers, &steps.language)?;
    let threads = gathered.threads;
    let mut digest = Digest {
        scope: request.id.scope.clone(),
        day: request.id.day,
        period: request.id.period,
        built: chrono::Utc::now().timestamp(),
        until: request.until,
        overview: String::new(),
        needs_you: Vec::new(),
        primary: threads
            .iter()
            .map(|t| Item {
                text: template_item(t),
                link: t.link.clone(),
                vip: t.vip,
                written: false,
            })
            .collect(),
        more_primary: gathered.more,
        transactions: gathered.transactions,
        finance: gathered.finance,
        travel: gathered.travel,
        counts: gathered.counts.into_iter().collect(),
        written_by: None,
        complete: true,
        memory_only: gathered.memory_only
            || threads
                .iter()
                .any(|t| t.kept.as_ref().is_some_and(|(_, m)| *m)),
    };
    digest.overview = template_overview(&digest);
    // The overview first (the notification shows it), then the lines,
    // VIPs' first: what time runs out on is the least worth.
    if !digest.is_empty() {
        let input = overview_input(&threads, &digest);
        let instructions = prompt::digest_overview(&steps.language);
        let scope = digest.scope.clone();
        let part = Part {
            name: "overview",
            instructions: &instructions,
            input: &input,
            max_tokens: OVERVIEW_TOKENS,
            account: &scope,
            memory_only: digest.memory_only,
        };
        if let Some((text, service)) = steps.step(&part, |raw| one_line(raw, OVERVIEW_CHARS)) {
            digest.overview = text;
            digest
                .written_by
                .get_or_insert_with(|| service.id().to_owned());
        }
    }
    for (t, item) in threads.iter().zip(digest.primary.iter_mut()) {
        let Some((bullet, needs, service)) = steps.item(t) else {
            continue;
        };
        if bullet.is_empty() {
            continue;
        }
        item.text = bullet;
        item.written = true;
        digest
            .written_by
            .get_or_insert_with(|| service.id().to_owned());
        // Only from someone known, and said as theirs: a sender's request
        // isn't the reader's to-do because the sender says so.
        if let Some(needs) = needs.filter(|_| t.trusted) {
            digest.needs_you.push(Item {
                text: one_line(
                    &t!(
                        "summarize-digest-needs-line",
                        sender = t.who.clone(),
                        what = needs
                    ),
                    LINE_CHARS,
                ),
                link: t.link.clone(),
                vip: t.vip,
                written: true,
            });
        }
    }
    if digest.written_by.is_none() {
        digest.written_by = steps.written_by.map(|s| s.id().to_owned());
    }
    digest.complete = steps.complete;
    Ok(digest.checked())
}

/// Digests kept in memory (built from encrypted mail), newest last.
static MEMORY: Mutex<Vec<Digest>> = Mutex::new(Vec::new());

fn memory<T>(f: impl FnOnce(&mut Vec<Digest>) -> T) -> T {
    f(&mut MEMORY.lock().unwrap_or_else(|e| e.into_inner()))
}

/// The first day kept: today less `DAYS_KEPT - 1`.
fn oldest_kept() -> NaiveDate {
    let today = Local::now().date_naive();
    today
        .checked_sub_days(Days::new(DAYS_KEPT - 1))
        .unwrap_or(today)
}

/// Keeps `digest`: on disk, or in memory only where it holds encrypted
/// mail (its row on disk then says only that it was built). Digests older
/// than `DAYS_KEPT` days go.
pub fn keep(store: &Store, digest: &Digest) -> Result<()> {
    let oldest = oldest_kept();
    let id = digest.id();
    let data = if digest.memory_only {
        None
    } else {
        Some(serde_json::to_string(digest)?)
    };
    store.keep_digest(
        &DigestRow {
            scope: id.scope.clone(),
            day: id.day_text(),
            period: id.period.id().to_owned(),
            built: digest.built,
            memory_only: digest.memory_only,
            data,
        },
        &oldest.format("%Y-%m-%d").to_string(),
    )?;
    memory(|m| {
        m.retain(|d| d.id() != id && d.day >= oldest);
        if digest.memory_only {
            m.push(digest.clone());
            let extra = m.len().saturating_sub(MEMORY_DIGESTS);
            m.drain(..extra);
        }
    });
    Ok(())
}

/// A digest kept: which, when it was built, and the digest, unless it was
/// kept in memory only by a process gone since (the window can build it
/// again).
#[derive(Clone, Debug, PartialEq)]
pub struct Kept {
    pub id: DigestId,
    pub built: i64,
    pub digest: Option<Digest>,
}

/// The digests kept, of the last `DAYS_KEPT` days, newest first.
pub fn kept(store: &Store) -> Vec<Kept> {
    let oldest = oldest_kept();
    let rows = match store.digests(&oldest.format("%Y-%m-%d").to_string()) {
        Ok(rows) => rows,
        Err(e) => {
            eprintln!("Picacho: couldn't read the digests kept: {e:#}");
            return Vec::new();
        }
    };
    let remembered = memory(|m| m.clone());
    rows.into_iter()
        .filter_map(|row| {
            let id = DigestId {
                scope: row.scope,
                day: NaiveDate::parse_from_str(&row.day, "%Y-%m-%d").ok()?,
                period: Period::from_id(&row.period)?,
            };
            let digest = if row.memory_only {
                remembered
                    .iter()
                    .find(|d| d.id() == id && d.built == row.built)
                    .cloned()
            } else {
                row.data
                    .as_deref()
                    .and_then(|d| serde_json::from_str::<Digest>(d).ok())
                    .filter(|d| d.id() == id)
                    .map(Digest::checked)
            };
            Some(Kept {
                id,
                built: row.built,
                digest,
            })
        })
        .collect()
}

/// Forgets the digests kept, in memory and on disk (the digest turned
/// off).
pub fn forget(store: &Store) -> Result<()> {
    memory(Vec::clear);
    store.forget_digests(None)
}

/// Forgets the digests kept in memory (summaries turned off).
pub fn forget_memory() {
    memory(Vec::clear);
}

/// Builds and keeps every digest due now (`due`), each claimed first so
/// it is built once, within `budget` (shared by them all), and announces
/// each that tells of anything with `announce`. Returns how many were
/// built. Blocks; run off the window's thread.
pub fn run_due(
    b: &Backend,
    budget: Budget,
    cancel: &AtomicBool,
    announce: &dyn Fn(&Digest),
) -> usize {
    let store = &b.store;
    let mut built = 0;
    for request in due(store, Local::now()) {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        let id = &request.id;
        let now = chrono::Utc::now().timestamp();
        match store.claim_digest(&id.scope, &id.day_text(), id.period.id(), now, false) {
            Ok(true) => {}
            Ok(false) => continue,
            Err(e) => {
                eprintln!("Picacho: couldn't claim a digest: {e:#}");
                continue;
            }
        }
        match build(b, &request, budget, cancel).and_then(|d| keep(store, &d).map(|()| d)) {
            Ok(digest) => {
                built += 1;
                if !digest.is_empty() {
                    announce(&digest);
                }
            }
            Err(e) => {
                eprintln!("Picacho: couldn't build a digest: {e:#}");
                if let Err(e) = store.release_digest(&id.scope, &id.day_text(), id.period.id()) {
                    eprintln!("Picacho: couldn't let go of a digest: {e:#}");
                }
            }
        }
    }
    built
}

/// Builds the digest `id` again, or now (today's so far), and keeps it in
/// place of what was kept: the window's, with no deadline. `until` is when
/// a digest of today ends (Unix seconds; now for one built now). Nothing
/// is announced.
pub fn rebuild(b: &Backend, id: DigestId, until: i64, cancel: &AtomicBool) -> Result<Digest> {
    let store = &b.store;
    let Some(request) = Request::new(id, until) else {
        bail!(t!("summarize-digest-no-inbox"));
    };
    let now = chrono::Utc::now().timestamp();
    let id = &request.id;
    if !store.claim_digest(&id.scope, &id.day_text(), id.period.id(), now, true)? {
        bail!(t!("summarize-digest-busy"));
    }
    let built = build(b, &request, Budget::STEADY, cancel).and_then(|d| {
        if cancel.load(Ordering::Relaxed) {
            return Err(Stopped.into());
        }
        keep(store, &d).map(|()| d)
    });
    if built.is_err() {
        // A digest built before stays as it was; a new one is let go.
        let _ = store.release_digest(&id.scope, &id.day_text(), id.period.id());
    }
    built
}

/// Writes the lines of today's Primary conversations whose summaries are
/// kept and whose lines aren't yet, `most` at most, so the next digest
/// finds them kept (after summaries as mail arrives). Nothing while the
/// digest is off or no service follows a prompt; stops once `cancel` is
/// raised. Returns how many were written. Blocks; off the window's thread.
pub fn warm(b: &Backend, cancel: &AtomicBool, most: usize) -> usize {
    let store = &b.store;
    if most == 0 || !super::digest_enabled(store) || cancel.load(Ordering::Relaxed) {
        return 0;
    }
    let language = super::language(store);
    let services = super::free_form(store, &language);
    if services.is_empty() {
        return 0;
    }
    let now = chrono::Utc::now().timestamp();
    let id = DigestId {
        scope: String::new(),
        day: Local::now().date_naive(),
        period: Period::Today,
    };
    let Some(request) = Request::new(id, now) else {
        return 0;
    };
    let mut steps = Steps::new(
        store,
        services,
        language.clone(),
        None,
        cancel,
        |service: Service, instructions: &str, input: &str, max: usize, flag: &AtomicBool| {
            super::write_free(store, service, instructions, input, max, &language, flag)
        },
    );
    let Ok(gathered) = gather(b, &request, &steps.readers, &steps.language) else {
        return 0;
    };
    for t in &gathered.threads {
        if steps.written >= most || cancel.load(Ordering::Relaxed) {
            break;
        }
        let _ = steps.item(t);
    }
    steps.written
}

/// How a digest's scope reads: "All inboxes", or the account's address.
pub fn scope_label(scope: &str, accounts: &[Account]) -> String {
    if scope.is_empty() {
        return t!("summarize-digest-all-inboxes").to_owned();
    }
    accounts
        .iter()
        .find(|a| a.id == scope)
        .map(|a| a.email.clone())
        .unwrap_or_else(|| t!("summarize-digest-removed-inbox").to_owned())
}

/// How a digest's day reads: "Yesterday's mail · Sun, Nov 29".
pub fn day_label(id: &DigestId) -> String {
    use crate::i18n::dates::Local as _;
    let date = id.day.local(t!("dates-weekday-month-day"));
    match id.period {
        Period::Yesterday => t!("summarize-digest-day-whole", date = date),
        Period::Today => t!("summarize-digest-day-so-far", date = date),
    }
}

/// Where a digest's notification opens: the account it's for, or the
/// first account for every inbox's.
pub fn target_account(scope: &str, accounts: &[Account]) -> Option<String> {
    if scope.is_empty() {
        accounts.first().map(|a| a.id.clone())
    } else {
        accounts
            .iter()
            .find(|a| a.id == scope)
            .map(|a| a.id.clone())
    }
}

/// Announces `digest` with `announce` (`background::Announcement::Digest`):
/// its overview, unless it's kept in memory only (built from encrypted
/// mail: then only how much it holds).
pub fn announce_with(
    store: &Store,
    digest: &Digest,
    announce: &dyn Fn(crate::manage::background::Announcement<'_>),
) {
    if !options(store, &digest.scope).notify {
        return;
    }
    let accounts = store.accounts().unwrap_or_default();
    let Some(account_id) = target_account(&digest.scope, &accounts) else {
        return;
    };
    let id = digest.id();
    let scope = scope_label(&digest.scope, &accounts);
    let day = day_label(&id);
    let action = id.action();
    let overview = (!digest.memory_only).then_some(digest.overview.as_str());
    announce(crate::manage::background::Announcement::Digest {
        account_id: &account_id,
        scope: &scope,
        day: &day,
        overview,
        count: digest.total(),
        needs_you: digest.needs_you.len(),
        action: &action,
    });
}

#[cfg(test)]
#[path = "digest_tests.rs"]
mod tests;
