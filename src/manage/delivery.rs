//! Scheduled inbox delivery: new mail surfaces in the inbox in batches, at
//! the times chosen (as 09:00, 13:00 and 17:00), rather than as it comes.
//!
//! Quiet hours (`inbox_control::QuietHours`) keep Picacho from announcing
//! mail, but the inbox still fills as it arrives, so opening the app shows
//! it all. With delivery on, mail that arrived since the last delivery is
//! held back: left out of the inbox (and its lenses), its unread counts, the
//! widgets' and the app icon's, and not announced. At each delivery time
//! what waited surfaces at once, and is announced together; **Deliver now**
//! surfaces it early, by hand. VIPs' mail comes straight through (unless
//! that's turned off). Searching still finds held mail: it was asked for.
//!
//! Nothing is moved, flagged or hidden on the server, and nothing is kept
//! per message: whether mail is held is decided from its arrival time (the
//! server's delivery date, IMAP's INTERNALDATE, JMAP's `receivedAt`) and the
//! schedule, so every process (the window, the background monitor, a
//! phone's background check) agrees, and turning delivery off brings
//! everything back. Mail dated more than `FUTURE_SKEW` ahead of this
//! computer's clock isn't held: a wrong date mustn't hold it forever.
//!
//! What was held, so that it's announced when delivered, is a small shared
//! record (`HELD_PREFERENCE`): each process notes the mail it kept quiet
//! because it was held (`note_held`), and whichever runs at a delivery
//! announces it (`deliver_due`). Only mail actually held is in it, so
//! nothing is announced twice, nor mail shown as it arrived.
use super::backend::Backend;
use super::inbox_control::{EVERY_DAY, InboxControl, QuietWindow};
use super::model::{Account, Folder, Mail};
use super::store::Store;
use chrono::{DateTime, Datelike, Days, NaiveDate, TimeZone};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// The shared record of mail held back and not yet announced.
pub const HELD_PREFERENCE: &str = "inbox-delivery-held";
/// The most delivery times a day.
pub const MAX_TIMES: usize = 24;
/// Mail dated up to this far ahead of the clock (seconds) counts as
/// arriving now; later than that, its date is wrong, and it isn't held.
pub const FUTURE_SKEW: i64 = 15 * 60;
/// The most held messages the record keeps; the oldest go first.
const MAX_HELD: usize = 1000;
/// The largest record read (bytes): ours stays far below it.
const MAX_HELD_BYTES: usize = 256 * 1024;
/// Held mail older than this is forgotten rather than announced: as the
/// monitor leaves out mail that arrived long before (`RECENT_SECONDS`).
const HELD_FOR: i64 = 2 * 86400;
/// The most held messages counted per account for the unread counts.
const MAX_COUNTED: usize = 5000;
const MINUTES: u16 = 24 * 60;

/// When new mail surfaces in the inbox.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Delivery {
    /// Mail is delivered on the schedule, rather than as it arrives.
    pub enabled: bool,
    /// The delivery times, in minutes after midnight: sorted, each once.
    pub times: Vec<u16>,
    /// The days with deliveries: bit 0 for Monday … bit 6 for Sunday, as
    /// `QuietWindow::days`. Mail arriving on other days waits for the next
    /// delivery day's first time.
    pub days: u8,
    /// VIPs' mail is delivered as it arrives.
    pub vips_immediate: bool,
    /// When delivery was turned on (Unix seconds): mail from before isn't
    /// held.
    pub since: i64,
    /// When mail was last delivered by hand (Deliver now), Unix seconds.
    pub delivered_at: i64,
}

impl Default for Delivery {
    /// Off; when turned on, at 09:00, 13:00 and 17:00 every day.
    fn default() -> Self {
        Self {
            enabled: false,
            times: default_times(),
            days: EVERY_DAY,
            vips_immediate: true,
            since: 0,
            delivered_at: 0,
        }
    }
}

fn default_times() -> Vec<u16> {
    vec![9 * 60, 13 * 60, 17 * 60]
}

/// What's held now: mail that arrived after `after`, up to `until` (both
/// Unix seconds). Worked out once for a whole list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Holding {
    pub after: i64,
    pub until: i64,
    /// VIPs' mail comes straight through.
    pub vips_immediate: bool,
}

impl Holding {
    /// Whether mail that arrived at `date` waits for the next delivery.
    /// Undated mail (0) isn't held: when it came is unknown.
    pub fn holds_date(&self, date: i64) -> bool {
        date > 0 && date > self.after && date <= self.until
    }
}

impl Delivery {
    /// Whether mail is held at all: on, with a time and a day to deliver.
    pub fn active(&self) -> bool {
        self.enabled && !self.times.is_empty() && self.days & EVERY_DAY != 0
    }

    /// Puts what was read (perhaps written by another version, or by hand)
    /// right: real times, sorted, each once, at most `MAX_TIMES`; only the
    /// week's days.
    pub fn normalize(&mut self) {
        self.times.retain(|&t| t < MINUTES);
        self.times.sort_unstable();
        self.times.dedup();
        self.times.truncate(MAX_TIMES);
        self.days &= EVERY_DAY;
    }

    /// Turns delivery on (holding only what arrives from `now`) or off.
    pub fn set_enabled(&mut self, on: bool, now: i64) {
        if on && !self.enabled {
            self.since = now;
            if self.times.is_empty() {
                self.times = default_times();
            }
            if self.days & EVERY_DAY == 0 {
                self.days = EVERY_DAY;
            }
        }
        self.enabled = on;
    }

    /// Adds a delivery time (minutes after midnight). False when it's
    /// there already, isn't a time, or there are as many as there may be.
    pub fn add_time(&mut self, minute: u16) -> bool {
        let minute = if minute == MINUTES { 0 } else { minute };
        if minute >= MINUTES || self.times.contains(&minute) || self.times.len() >= MAX_TIMES {
            return false;
        }
        self.times.push(minute);
        self.times.sort_unstable();
        true
    }

    /// Takes a delivery time away.
    pub fn remove_time(&mut self, minute: u16) {
        self.times.retain(|&t| t != minute);
    }

    /// Whether `day` (0 = Monday) has deliveries.
    pub fn on(&self, day: u32) -> bool {
        day < 7 && self.days & (1 << day) != 0
    }

    /// Delivers what waits now, by hand.
    pub fn deliver_now(&mut self, now: i64) {
        self.delivered_at = self.delivered_at.max(now);
    }

    /// The `minute` of `date` in `tz`, as Unix seconds. A time the clocks
    /// skip (moving forward) is the moment after the gap; one they repeat,
    /// the first.
    fn slot<Tz: TimeZone>(tz: &Tz, date: NaiveDate, minute: u16) -> Option<i64> {
        let naive = date.and_hms_opt(u32::from(minute / 60), u32::from(minute % 60), 0)?;
        tz.from_local_datetime(&naive)
            .earliest()
            .or_else(|| {
                tz.from_local_datetime(&(naive + chrono::Duration::hours(1)))
                    .earliest()
            })
            .map(|t| t.timestamp())
    }

    /// The latest scheduled delivery at or before `now`, within the past
    /// week (Unix seconds).
    pub fn last_scheduled<Tz: TimeZone>(&self, now: &DateTime<Tz>) -> Option<i64> {
        if !self.active() {
            return None;
        }
        let (tz, today, ts) = (now.timezone(), now.date_naive(), now.timestamp());
        for back in 0..=7 {
            let date = today.checked_sub_days(Days::new(back))?;
            if !self.on(date.weekday().num_days_from_monday()) {
                continue;
            }
            let latest = self
                .times
                .iter()
                .filter_map(|&m| Self::slot(&tz, date, m))
                .filter(|&t| t <= ts)
                .max();
            if latest.is_some() {
                return latest;
            }
        }
        None
    }

    /// The next scheduled delivery after `now`, within the coming week.
    pub fn next_scheduled<Tz: TimeZone>(&self, now: &DateTime<Tz>) -> Option<DateTime<Tz>> {
        if !self.active() {
            return None;
        }
        let (tz, today, ts) = (now.timezone(), now.date_naive(), now.timestamp());
        for ahead in 0..=7 {
            let date = today.checked_add_days(Days::new(ahead))?;
            if !self.on(date.weekday().num_days_from_monday()) {
                continue;
            }
            let earliest = self
                .times
                .iter()
                .filter_map(|&m| Self::slot(&tz, date, m))
                .filter(|&t| t > ts)
                .min();
            if let Some(t) = earliest {
                return tz.timestamp_opt(t, 0).single();
            }
        }
        None
    }

    /// Mail that arrived after this (Unix seconds) waits at `now`: the
    /// last delivery, scheduled or by hand, or when delivery was turned on.
    pub fn threshold<Tz: TimeZone>(&self, now: &DateTime<Tz>) -> i64 {
        self.last_scheduled(now)
            .unwrap_or(i64::MIN)
            .max(self.delivered_at)
            .max(self.since)
    }

    /// What's held at `now`; `None` while delivery is off.
    pub fn holding<Tz: TimeZone>(&self, now: &DateTime<Tz>) -> Option<Holding> {
        self.active().then(|| Holding {
            after: self.threshold(now),
            until: now.timestamp().saturating_add(FUTURE_SKEW),
            vips_immediate: self.vips_immediate,
        })
    }

    /// The delivery times in words, as `09:00, 13:00, 17:00`.
    pub fn times_text(&self) -> String {
        self.times
            .iter()
            .map(|&t| QuietWindow::clock(t))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

impl InboxControl {
    /// What delivery holds at `now`; `None` while it's off.
    pub fn holding<Tz: TimeZone>(&self, now: &DateTime<Tz>) -> Option<Holding> {
        self.delivery.holding(now)
    }

    /// Whether `m` waits for the next delivery at `now`.
    pub fn holds<Tz: TimeZone>(&self, m: &Mail, now: &DateTime<Tz>) -> bool {
        self.holding(now).is_some_and(|h| self.holds_with(&h, m))
    }

    /// Whether `m` waits, by `holding` worked out beforehand: new mail in
    /// the inbox, not a VIP's coming straight through.
    pub fn holds_with(&self, holding: &Holding, m: &Mail) -> bool {
        Self::holds_parts(holding, m.folder, m.pending, m.date, || {
            self.is_vip(&m.from)
        })
    }

    /// `holds_with`, by the parts of a message it decides by: its folder,
    /// whether it's a placeholder, its date and (asked only when it
    /// matters) whether it's from a VIP.
    pub fn holds_parts(
        holding: &Holding,
        folder: Folder,
        pending: bool,
        date: i64,
        vip: impl FnOnce() -> bool,
    ) -> bool {
        folder == Folder::Inbox
            && !pending
            && holding.holds_date(date)
            && !(holding.vips_immediate && vip())
    }
}

/// One message held back, in the shared record.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Held {
    #[serde(rename = "a")]
    account: String,
    #[serde(rename = "i")]
    id: String,
    /// When it arrived (Unix seconds).
    #[serde(rename = "d")]
    date: i64,
    /// The delivery whose announcement was scheduled ahead with it in
    /// (Unix seconds; 0 for none): iOS shows it at that time whether
    /// Picacho runs or not (`plan_next`), so once that time has passed it
    /// isn't announced again.
    #[serde(rename = "p", default, skip_serializing_if = "is_zero")]
    promised: i64,
}

fn is_zero(n: &i64) -> bool {
    *n == 0
}

/// The record as written: what isn't one (or is larger than it may
/// be) reads as empty, and at most `MAX_HELD` are read.
fn parse_held(json: Option<&str>) -> Vec<Held> {
    let Some(json) = json.filter(|j| j.len() <= MAX_HELD_BYTES) else {
        return Vec::new();
    };
    let mut held: Vec<Held> = serde_json::from_str(json).unwrap_or_default();
    held.truncate(MAX_HELD);
    held
}

/// `held` as written; `None` (the record removed) once nothing is held.
fn held_json(held: &[Held]) -> Option<String> {
    if held.is_empty() {
        return None;
    }
    serde_json::to_string(held).ok()
}

#[cfg(test)]
fn read_held(store: &Store) -> Vec<Held> {
    parse_held(store.preference(HELD_PREFERENCE).as_deref())
}

/// Changes the record in one transaction (`Store::update_preference`):
/// another process (the window and a phone's background check, or
/// Proton's pushes) can't lose what this one notes, nor announce what it
/// took. `change` returns what to answer.
fn change_held<T: Default>(store: &Store, change: impl FnOnce(&mut Vec<Held>) -> T) -> T {
    let result = store.update_preference(HELD_PREFERENCE, |json| {
        let mut held = parse_held(json.as_deref());
        let answer = change(&mut held);
        (held_json(&held), answer)
    });
    result.unwrap_or_else(|e| {
        eprintln!("Picacho: couldn't keep the mail held for delivery: {e:#}");
        T::default()
    })
}

/// Notes `mail`, kept quiet because delivery held it, to be announced when
/// it's delivered. Mail older than `HELD_FOR` is forgotten, and the
/// record keeps the newest `MAX_HELD`.
pub fn note_held<'a>(store: &Store, mail: impl IntoIterator<Item = &'a Mail>, now: i64) {
    let fresh: Vec<Held> = mail
        .into_iter()
        .filter(|m| !m.id.is_empty() && m.date > now - HELD_FOR)
        .map(|m| Held {
            account: m.account.to_string(),
            id: m.id.clone(),
            date: m.date,
            promised: 0,
        })
        .collect();
    if fresh.is_empty() {
        return;
    }
    change_held(store, |held| {
        let mut seen: HashSet<(String, String)> = held
            .iter()
            .map(|h| (h.account.clone(), h.id.clone()))
            .collect();
        for h in fresh {
            if seen.insert((h.account.clone(), h.id.clone())) {
                held.push(h);
            }
        }
        held.retain(|h| h.date > now - HELD_FOR);
        if held.len() > MAX_HELD {
            held.sort_by_key(|h| std::cmp::Reverse(h.date));
            held.truncate(MAX_HELD);
        }
    });
}

/// Splits `held` into what's delivered at `now` (all of it once delivery
/// is off), by account, and what still waits; what's too old is neither,
/// nor what a notification scheduled ahead announced already (its
/// delivery time has passed).
fn split_delivered<Tz: TimeZone>(
    held: Vec<Held>,
    control: &InboxControl,
    now: &DateTime<Tz>,
) -> (HashMap<String, Vec<String>>, Vec<Held>) {
    let holding = control.holding(now);
    let stale = now.timestamp() - HELD_FOR;
    let mut delivered: HashMap<String, Vec<String>> = HashMap::new();
    let mut waiting = Vec::new();
    for h in held {
        if h.date <= stale {
            continue;
        }
        if holding.is_some_and(|w| w.holds_date(h.date)) {
            waiting.push(h);
        } else if h.promised == 0 || h.promised > now.timestamp() {
            delivered.entry(h.account).or_default().push(h.id);
        }
    }
    (delivered, waiting)
}

/// Takes from the record the mail delivered by `now` (all of it once
/// delivery is off), by account; what still waits stays, and what's too
/// old is forgotten. Looked at every few seconds: written only when
/// something changes.
fn take_delivered<Tz: TimeZone>(
    store: &Store,
    control: &InboxControl,
    now: &DateTime<Tz>,
) -> HashMap<String, Vec<String>> {
    // A look first, which writes nothing: most times nothing is due.
    let Some(json) = store.preference(HELD_PREFERENCE) else {
        return HashMap::new();
    };
    let held = parse_held(Some(&json));
    let total = held.len();
    let (_, waiting) = split_delivered(held, control, now);
    if waiting.len() == total && total > 0 {
        return HashMap::new();
    }
    change_held(store, |held| {
        let (delivered, waiting) = split_delivered(std::mem::take(held), control, now);
        *held = waiting;
        delivered
    })
}

/// The mail delivered since the record was last looked at that's to be
/// announced now, by account: taken from the record, still unread in the
/// inbox, of an account that announces mail, and announced as the
/// notification settings, quiet hours, the workspace and rules say at
/// `now`. The caller announces each account's.
pub fn deliver_due(backend: &Backend, now: &DateTime<chrono::Local>) -> Vec<(Account, Vec<Mail>)> {
    let store = &backend.store;
    let control = InboxControl::load(store);
    let delivered = take_delivered(store, &control, now);
    if delivered.is_empty() {
        return Vec::new();
    }
    announced(backend, &delivered, now)
}

/// Of the mail `ids` names (by account), what's announced at `now`:
/// still unread in the inbox, of an account that announces mail, not
/// blocked, muted or filed away by a rule, and as the notification
/// settings, quiet hours and the workspace say then. Newest first, by
/// account.
fn announced(
    backend: &Backend,
    ids: &HashMap<String, Vec<String>>,
    now: &DateTime<chrono::Local>,
) -> Vec<(Account, Vec<Mail>)> {
    let store = &backend.store;
    let accounts = store.accounts().unwrap_or_default();
    let org = super::organize::Organizing::load(store);
    let recent = now.timestamp() - HELD_FOR;
    let mut out = Vec::new();
    for a in accounts {
        let Some(ids) = ids.get(&a.id) else {
            continue;
        };
        if !a.sync.notify {
            continue;
        }
        let Ok(found) = store.summaries_by_ids(ids) else {
            continue;
        };
        let mut mail: Vec<Mail> = found
            .into_iter()
            .filter(|m| {
                m.account == a.id && m.folder == Folder::Inbox && m.unread && m.date > recent
            })
            .collect();
        if mail.is_empty() {
            continue;
        }
        // Blocked, muted or filed away by a rule since: not announced.
        if org.applies_to_arrivals() {
            let facts = super::organize::BackendFacts::new(backend, &org, std::slice::from_ref(&a));
            facts.with(|facts| mail.retain(|m| !org.silenced_with(m, facts)));
        }
        mail.retain(|m| !org.is_blocked(&m.from));
        let gate = super::inbox_control::Gate::load(backend, std::slice::from_ref(&a));
        mail.retain(|m| {
            gate.announces_at(
                m,
                org.forces(m),
                || super::categories::Content::quick(m),
                now,
            )
        });
        if !mail.is_empty() {
            mail.sort_by(Mail::newest_first);
            out.push((a, mail));
        }
    }
    out
}

/// The announcement of the next delivery, made ahead of time: when it
/// is, and what it announces for each account. For iOS, which wakes
/// Picacho when it chooses rather than at the delivery: the system shows
/// it at its time, scheduled as a local notification.
#[derive(Debug)]
pub struct Planned {
    /// The delivery's time (Unix seconds).
    pub at: i64,
    /// Each account's mail to announce, newest first.
    pub mail: Vec<(Account, Vec<Mail>)>,
}

/// Plans the next delivery's announcement at `now` (`Planned`): the mail
/// held now, announced as the settings would decide at the delivery's
/// time. What it announces is marked in the record as promised for that
/// time, and what it doesn't is no longer, so nothing is announced twice
/// (`split_delivered`) whichever process runs then. `None`, with every
/// promise taken back, when nothing is to be announced (delivery off, no
/// mail held, or none of it announced then): a notification scheduled
/// before is to be taken away.
#[cfg_attr(not(any(target_os = "ios", test)), allow(dead_code))]
pub fn plan_next(backend: &Backend, now: &DateTime<chrono::Local>) -> Option<Planned> {
    let store = &backend.store;
    let control = InboxControl::load(store);
    let at = control
        .delivery
        .active()
        .then(|| control.delivery.next_scheduled(now))
        .flatten();
    // What's held now and delivered then; read without the writer.
    let held = parse_held(store.preference(HELD_PREFERENCE).as_deref());
    let plan = at.and_then(|at| {
        let holding = control.holding(now)?;
        let mut ids: HashMap<String, Vec<String>> = HashMap::new();
        for h in &held {
            if holding.holds_date(h.date) && h.date <= at.timestamp() {
                ids.entry(h.account.clone()).or_default().push(h.id.clone());
            }
        }
        if ids.is_empty() {
            return None;
        }
        let mail = announced(backend, &ids, &at);
        (!mail.is_empty()).then(|| Planned {
            at: at.timestamp(),
            mail,
        })
    });
    let promised: HashSet<(&str, &str)> = plan
        .iter()
        .flat_map(|p| &p.mail)
        .flat_map(|(a, mail)| mail.iter().map(move |m| (a.id.as_str(), m.id.as_str())))
        .collect();
    let at = plan.as_ref().map_or(0, |p| p.at);
    let changes = held.iter().any(|h| {
        let wanted = if promised.contains(&(h.account.as_str(), h.id.as_str())) {
            at
        } else {
            0
        };
        h.promised != wanted
    });
    if changes {
        change_held(store, |held| {
            for h in held.iter_mut() {
                h.promised = if promised.contains(&(h.account.as_str(), h.id.as_str())) {
                    at
                } else {
                    0
                };
            }
        });
    }
    plan
}

/// Schedules the next delivery's announcement with the system, or takes
/// it away (`plan_next`): where the system, not Picacho, decides when
/// Picacho runs (iOS). Called whenever what's held or the schedule may
/// have changed, and as Picacho leaves the screen. Elsewhere Picacho
/// announces deliveries itself as they come (`deliver_due`).
pub fn reschedule(backend: &Backend) {
    #[cfg(target_os = "ios")]
    crate::ios::schedule_delivery(&backend.store, plan_next(backend, &chrono::Local::now()));
    #[cfg(not(target_os = "ios"))]
    let _ = backend;
}

/// Where delivery holds mail from now (`Holding::after`): `None` while
/// it's off. When it moves, mail was delivered, and counts changed
/// though no mail did.
pub fn held_from(store: &Store) -> Option<i64> {
    InboxControl::load(store)
        .holding(&chrono::Local::now())
        .map(|h| h.after)
}

/// How many of `account`'s unread inbox messages wait for delivery at
/// `now`: left out of its unread counts.
pub fn held_unread<Tz: TimeZone>(
    store: &Store,
    control: &InboxControl,
    account: &str,
    now: &DateTime<Tz>,
) -> usize {
    let Some(holding) = control.holding(now) else {
        return 0;
    };
    held_unread_with(store, control, &holding, account)
}

fn held_unread_with(
    store: &Store,
    control: &InboxControl,
    holding: &Holding,
    account: &str,
) -> usize {
    let senders = store
        .inbox_unread_senders(account, holding.after, holding.until, MAX_COUNTED)
        .unwrap_or_default();
    if !holding.vips_immediate || control.vips.is_empty() {
        return senders.len();
    }
    senders.iter().filter(|from| !control.is_vip(from)).count()
}

/// Takes the mail held at `now` out of unread counts keyed by (account,
/// mailbox key), as `Store::unread_counts` gives them.
pub fn without_held<Tz: TimeZone>(
    store: &Store,
    counts: &mut HashMap<(String, String), usize>,
    now: &DateTime<Tz>,
) {
    let control = InboxControl::load(store);
    let Some(holding) = control.holding(now) else {
        return;
    };
    let inbox = Folder::Inbox.key();
    for ((account, folder), count) in counts.iter_mut() {
        if *count == 0 || *folder != inbox {
            continue;
        }
        *count = count.saturating_sub(held_unread_with(store, &control, &holding, account));
    }
}

/// `account`'s unread inbox mail, without what waits for delivery as
/// `control` has it: the widgets', the app icon's and the command line's
/// count (the settings read once for all their accounts).
pub fn inbox_unread_with(
    store: &Store,
    control: &InboxControl,
    account: &str,
) -> anyhow::Result<usize> {
    let unread = store.inbox_unread(account)?;
    if unread == 0 {
        return Ok(0);
    }
    Ok(unread.saturating_sub(held_unread(store, control, account, &chrono::Local::now())))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{FixedOffset, Utc};

    fn at(y: i32, mo: u32, d: u32, h: u32, mi: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(y, mo, d, h, mi, 0).unwrap()
    }
    fn on() -> Delivery {
        Delivery {
            enabled: true,
            ..Delivery::default()
        }
    }
    /// A store of its own, removed when dropped.
    struct Temp(std::path::PathBuf, Store);
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = crate::sys::fs::remove_dir_all(&self.0);
        }
    }
    fn temp() -> Temp {
        let dir = crate::sys::temp_dir().join(format!("picacho-delivery-{}", uuid::Uuid::new_v4()));
        let store = Store::open(&dir).unwrap();
        Temp(dir, store)
    }
    fn mail(from: &str, date: i64) -> Mail {
        Mail {
            id: format!("{from}-{date}"),
            account: "a".into(),
            from: from.into(),
            folder: Folder::Inbox,
            date,
            unread: true,
            ..Mail::default()
        }
    }

    #[test]
    fn deliveries_happen_at_the_times_chosen() {
        let d = on();
        // Friday 27 November 2026, 10:30: the 09:00 delivery went.
        let now = at(2026, 11, 27, 10, 30);
        assert_eq!(
            d.last_scheduled(&now),
            Some(at(2026, 11, 27, 9, 0).timestamp())
        );
        assert_eq!(d.next_scheduled(&now), Some(at(2026, 11, 27, 13, 0)));
        // Before the first of the day: yesterday's last.
        let early = at(2026, 11, 27, 7, 0);
        assert_eq!(
            d.last_scheduled(&early),
            Some(at(2026, 11, 26, 17, 0).timestamp())
        );
        assert_eq!(d.next_scheduled(&early), Some(at(2026, 11, 27, 9, 0)));
        // After the last: tomorrow's first.
        assert_eq!(
            d.next_scheduled(&at(2026, 11, 27, 18, 0)),
            Some(at(2026, 11, 28, 9, 0))
        );
        // At a delivery time exactly, it has happened.
        assert_eq!(
            d.last_scheduled(&at(2026, 11, 27, 13, 0)),
            Some(at(2026, 11, 27, 13, 0).timestamp())
        );
    }

    #[test]
    fn days_without_deliveries_wait_for_the_next() {
        let d = Delivery {
            days: super::super::inbox_control::WEEKDAYS,
            ..on()
        };
        // Sunday 29 November 2026: Friday's last went, Monday's first next.
        let sunday = at(2026, 11, 29, 12, 0);
        assert_eq!(
            d.last_scheduled(&sunday),
            Some(at(2026, 11, 27, 17, 0).timestamp())
        );
        assert_eq!(d.next_scheduled(&sunday), Some(at(2026, 11, 30, 9, 0)));
    }

    #[test]
    fn times_are_local() {
        // 09:00 in UTC+2 is 07:00 UTC.
        let zone = FixedOffset::east_opt(2 * 3600).unwrap();
        let d = on();
        let now = zone.with_ymd_and_hms(2026, 11, 27, 9, 30, 0).unwrap();
        assert_eq!(
            d.last_scheduled(&now),
            Some(at(2026, 11, 27, 7, 0).timestamp())
        );
    }

    #[test]
    fn clocks_moving_forward_still_deliver() {
        // Europe/Berlin skipped 02:00–03:00 on 29 March 2026.
        let zone = chrono_tz::Europe::Berlin;
        let d = Delivery {
            times: vec![2 * 60 + 30],
            ..on()
        };
        let now = zone.with_ymd_and_hms(2026, 3, 29, 4, 0, 0).unwrap();
        // The skipped 02:30 is delivered at 03:30 summer time (01:30 UTC).
        assert_eq!(
            d.last_scheduled(&now),
            Some(at(2026, 3, 29, 1, 30).timestamp())
        );
    }

    #[test]
    fn what_arrived_since_the_last_delivery_waits() {
        let d = on();
        let now = at(2026, 11, 27, 10, 30);
        let h = d.holding(&now).unwrap();
        assert!(h.holds_date(at(2026, 11, 27, 9, 30).timestamp()));
        assert!(!h.holds_date(at(2026, 11, 27, 8, 59).timestamp()));
        assert!(!h.holds_date(at(2026, 11, 27, 9, 0).timestamp()), "at it");
        assert!(!h.holds_date(0), "undated");
        assert!(
            h.holds_date(now.timestamp() + 60),
            "a clock a little behind"
        );
        assert!(
            !h.holds_date(now.timestamp() + 86400),
            "a wrong date never holds mail for good"
        );
        // Delivered by hand: nothing from before waits.
        let mut by_hand = d.clone();
        by_hand.deliver_now(now.timestamp() - 60);
        let h = by_hand.holding(&now).unwrap();
        assert!(!h.holds_date(at(2026, 11, 27, 10, 0).timestamp()));
        assert!(h.holds_date(now.timestamp()));
        // Off, or with no time or day: nothing waits.
        assert!(Delivery::default().holding(&now).is_none());
        assert!(
            Delivery {
                times: vec![],
                ..on()
            }
            .holding(&now)
            .is_none()
        );
        assert!(Delivery { days: 0, ..on() }.holding(&now).is_none());
    }

    #[test]
    fn mail_from_before_it_was_on_isnt_held() {
        let now = at(2026, 11, 27, 10, 30);
        let mut d = Delivery::default();
        d.set_enabled(true, at(2026, 11, 27, 10, 0).timestamp());
        let h = d.holding(&now).unwrap();
        assert!(!h.holds_date(at(2026, 11, 27, 9, 30).timestamp()));
        assert!(h.holds_date(at(2026, 11, 27, 10, 15).timestamp()));
        // Turning it on again keeps when it started.
        d.set_enabled(true, now.timestamp());
        assert_eq!(d.since, at(2026, 11, 27, 10, 0).timestamp());
    }

    #[test]
    fn times_are_kept_tidy() {
        let mut d = Delivery {
            times: vec![17 * 60, 9 * 60, 9 * 60, 5000],
            days: 0xff,
            ..on()
        };
        d.normalize();
        assert_eq!(d.times, [9 * 60, 17 * 60]);
        assert_eq!(d.days, EVERY_DAY);
        assert!(d.add_time(13 * 60));
        assert!(!d.add_time(13 * 60), "once");
        assert!(!d.add_time(MINUTES + 1));
        assert!(d.add_time(MINUTES), "24:00 is midnight");
        assert_eq!(d.times, [0, 9 * 60, 13 * 60, 17 * 60]);
        assert_eq!(d.times_text(), "00:00, 09:00, 13:00, 17:00");
        d.remove_time(0);
        for t in 0..MAX_TIMES as u16 {
            d.add_time(t * 7);
        }
        assert_eq!(d.times.len(), MAX_TIMES);
        assert!(!d.add_time(23 * 60 + 59), "at most MAX_TIMES");
    }

    #[test]
    fn vips_come_straight_through() {
        let mut c = InboxControl {
            delivery: on(),
            ..InboxControl::default()
        };
        c.toggle_vip("boss@work.example");
        let now = at(2026, 11, 27, 10, 30);
        let new = at(2026, 11, 27, 10, 0).timestamp();
        assert!(c.holds(&mail("deals@shop.example", new), &now));
        assert!(!c.holds(&mail("boss@work.example", new), &now));
        let elsewhere = Mail {
            folder: Folder::Archive,
            ..mail("deals@shop.example", new)
        };
        assert!(!c.holds(&elsewhere, &now), "only the inbox's");
        c.delivery.vips_immediate = false;
        assert!(c.holds(&mail("boss@work.example", new), &now));
        // Held mail isn't announced, a VIP's neither when it's held too.
        assert!(!c.announces(
            &mail("boss@work.example", new),
            false,
            || super::super::categories::Category::Primary,
            &now
        ));
    }

    #[test]
    fn older_settings_read_with_delivery_off() {
        let c: InboxControl = serde_json::from_str(r#"{"vips":[]}"#).unwrap();
        assert_eq!(c.delivery, Delivery::default());
        assert!(!c.delivery.active());
        let json = serde_json::to_string(&c).unwrap();
        let back: InboxControl = serde_json::from_str(&json).unwrap();
        assert_eq!(back, c);
    }

    #[test]
    fn held_mail_is_noted_and_taken_when_delivered() {
        let temp = temp();
        let store = &temp.1;
        let mut control = InboxControl {
            delivery: on(),
            ..InboxControl::default()
        };
        let now = at(2026, 11, 27, 10, 30);
        let early = mail("a@x.example", at(2026, 11, 27, 9, 30).timestamp());
        let later = mail("b@x.example", at(2026, 11, 27, 10, 20).timestamp());
        let ancient = mail("c@x.example", now.timestamp() - 3 * 86400);
        note_held(store, [&early, &later, &early], now.timestamp());
        note_held(store, [&ancient], now.timestamp());
        assert_eq!(read_held(store).len(), 2, "each once; old mail forgotten");
        // Nothing is delivered before 13:00.
        assert!(take_delivered(store, &control, &now).is_empty());
        // By hand at 10:10: the earlier one.
        control
            .delivery
            .deliver_now(at(2026, 11, 27, 10, 10).timestamp());
        let taken = take_delivered(store, &control, &now);
        assert_eq!(taken["a"], std::slice::from_ref(&early.id));
        assert_eq!(read_held(store).len(), 1);
        // At 13:00, the rest; then the record is gone.
        let taken = take_delivered(store, &control, &at(2026, 11, 27, 13, 0));
        assert_eq!(taken["a"], std::slice::from_ref(&later.id));
        assert!(store.preference(HELD_PREFERENCE).is_none());
        // Turned off: everything is delivered.
        note_held(store, [&later], now.timestamp());
        control.delivery.enabled = false;
        assert_eq!(take_delivered(store, &control, &now).len(), 1);
    }

    #[test]
    fn the_record_is_bounded() {
        let temp = temp();
        let store = &temp.1;
        let now = at(2026, 11, 27, 10, 30).timestamp();
        let many: Vec<Mail> = (0..MAX_HELD as i64 + 50)
            .map(|i| mail("a@x.example", now - i))
            .collect();
        note_held(store, &many, now);
        let held = read_held(store);
        assert_eq!(held.len(), MAX_HELD);
        assert!(
            held.iter().all(|h| h.date > now - MAX_HELD as i64),
            "the newest kept"
        );
        // A record that isn't one reads as empty.
        store.set_preference(HELD_PREFERENCE, "not json").unwrap();
        assert!(read_held(store).is_empty());
        store
            .set_preference(HELD_PREFERENCE, &"x".repeat(MAX_HELD_BYTES + 1))
            .unwrap();
        assert!(read_held(store).is_empty());
    }

    #[test]
    fn held_mail_is_left_out_of_unread_counts() {
        let temp = temp();
        let store = &temp.1;
        let local = chrono::Local::now();
        let now = local.timestamp();
        let mut control = InboxControl {
            delivery: on(),
            ..InboxControl::default()
        };
        // One delivery a day, two minutes from now: the last was almost a
        // day ago. Delivered by hand an hour ago: what came since waits.
        let minute = chrono::Timelike::hour(&local) * 60 + chrono::Timelike::minute(&local);
        control.delivery.times = vec![((minute + 2) % u32::from(MINUTES)) as u16];
        control.delivery.deliver_now(now - 3600);
        control.toggle_vip("boss@work.example");
        control.save(store);
        let old = Mail {
            id: "old".into(),
            ..mail("a@x.example", now - 7200)
        };
        let new = Mail {
            id: "new".into(),
            ..mail("b@x.example", now - 600)
        };
        let vip = Mail {
            id: "vip".into(),
            ..mail("boss@work.example", now - 300)
        };
        let read = Mail {
            id: "read".into(),
            unread: false,
            ..mail("c@x.example", now - 60)
        };
        store.save_messages(&[old, new, vip, read]).unwrap();
        assert_eq!(
            held_unread(store, &control, "a", &local),
            1,
            "the VIP's and read mail aren't held"
        );
        assert_eq!(
            inbox_unread_with(store, &InboxControl::load(store), "a").unwrap(),
            2
        );
        let mut counts: HashMap<(String, String), usize> = store.unread_counts().unwrap();
        without_held(store, &mut counts, &local);
        assert_eq!(counts[&("a".to_owned(), "inbox".to_owned())], 2);
        // Off: nothing is left out.
        control.delivery.enabled = false;
        control.save(store);
        assert_eq!(
            inbox_unread_with(store, &InboxControl::load(store), "a").unwrap(),
            3
        );
    }

    /// iOS's announcement scheduled ahead: the next delivery's time and
    /// what's held, promised in the record so no process announces it
    /// again once that time has passed; delivered by hand before then, it
    /// still is; with nothing left to announce, the promises go.
    #[test]
    fn the_next_delivery_is_planned_and_promised() {
        let dir = crate::sys::temp_dir().join(format!("picacho-plan-{}", uuid::Uuid::new_v4()));
        let store = std::sync::Arc::new(Store::open(&dir).unwrap());
        let backend = Backend::new(store.clone());
        let mut a = Account::new(super::super::model::Provider::Imap);
        a.email = "me@example.com".into();
        a.sync.notify = true;
        store.save_account(&a).unwrap();
        let local = chrono::Local::now();
        let now = local.timestamp();
        let minute = chrono::Timelike::hour(&local) * 60 + chrono::Timelike::minute(&local);
        let mut control = InboxControl::default();
        control.delivery.set_enabled(true, 0);
        control.delivery.times = vec![((minute + 2) % u32::from(MINUTES)) as u16];
        control.delivery.deliver_now(now - 3600);
        control.save(&store);
        let held = Mail {
            id: "held".into(),
            account: a.id.as_str().into(),
            sender: "Shop".into(),
            ..mail("deals@shop.example", now - 60)
        };
        store.save_messages(std::slice::from_ref(&held)).unwrap();
        assert!(plan_next(&backend, &local).is_none(), "nothing noted yet");
        note_held(&store, [&held], now);
        let plan = plan_next(&backend, &local).expect("planned");
        let next = control.delivery.next_scheduled(&local).unwrap().timestamp();
        assert_eq!(plan.at, next);
        assert_eq!(plan.mail.len(), 1);
        assert_eq!(plan.mail[0].0.id, a.id);
        assert_eq!(plan.mail[0].1[0].id, "held");
        assert_eq!(read_held(&store)[0].promised, next);
        // Once its time has passed it was shown: not announced again.
        let after = chrono::Local.timestamp_opt(next + 60, 0).unwrap();
        assert!(take_delivered(&store, &control, &after).is_empty());
        assert!(read_held(&store).is_empty(), "taken all the same");
        // Delivered by hand before then: announced, the promise unkept.
        note_held(&store, [&held], now);
        assert!(plan_next(&backend, &local).is_some());
        control.delivery.deliver_now(now);
        let taken = take_delivered(&store, &control, &local);
        assert_eq!(taken[&a.id], ["held".to_owned()]);
        // Quiet then (notifications paused past it): nothing planned, and
        // nothing promised.
        note_held(&store, [&held], now);
        control.delivery.delivered_at = now - 3600;
        control.save(&store);
        assert!(plan_next(&backend, &local).is_some());
        assert_eq!(read_held(&store)[0].promised, next);
        control.notifications.quiet.paused_until = next + 3600;
        control.save(&store);
        assert!(plan_next(&backend, &local).is_none());
        assert_eq!(read_held(&store)[0].promised, 0);
        // Off: nothing planned.
        control.delivery.enabled = false;
        control.save(&store);
        assert!(plan_next(&backend, &local).is_none());
        drop(backend);
        drop(store);
        let _ = crate::sys::fs::remove_dir_all(dir);
    }

    /// POP3 mail's arrival is its provider's Received date, so a
    /// backdated Date header doesn't slip past delivery.
    #[test]
    fn backdated_pop3_mail_still_waits() {
        let now = at(2026, 11, 27, 10, 30);
        let raw = b"Received: from mx (mx [192.0.2.1]) by pop.isp.example; Fri, 27 Nov 2026 10:20:00 +0000\r\nDate: Mon, 1 Jan 2024 00:00:00 +0000\r\n\r\nx";
        let arrived = crate::sync::mime::received_at(raw, now.timestamp()).unwrap();
        let h = on().holding(&now).unwrap();
        assert!(h.holds_date(arrived));
        assert!(!h.holds_date(at(2024, 1, 1, 0, 0).timestamp()));
    }
}
