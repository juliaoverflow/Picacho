//! The parcels, receipts and trips mail tells of, read for another program
//! (`picacho parcels list`, `picacho receipts list`, `picacho trips list`),
//! as each Summary lists them: found on the device, without contacting
//! anyone, by the extractors (`parcels`, `receipts`, `trips`).
//!
//! What each message says is taken from the findings the widgets and the
//! Summary keep (`Store::scan_findings`: an account whose mail didn't
//! change isn't looked through again, and parcels are read the way the
//! Summary reads them, with Local AI's model where it's on), and only then
//! gathered (`parcels::summarize`, `receipts::summarize`,
//! `trips::summarize`), from the messages programs may read alone: in an
//! account they see, not in a folder kept from them, and not kept only in
//! memory (a zero-access mailbox, ciphertext as listed; the extractors read
//! mail encrypted end to end by its subject and preview alone, never what
//! it says). So nothing an item says came from mail kept from programs.
//! What the person hid from the Summary is left out (`apply_overrides`,
//! `apply_hidden`), and their names and statuses set by hand are kept.
//!
//! Lists come a page at a time (`paging`), and a page is bounded in bytes
//! too (`MAX_EXTRACT_PAGE_BYTES`), each item's fields and lists cut
//! (`MAX_EXTRACT_FIELD`, `MAX_EXTRACT_LIST`, `MAX_EXTRACT_MESSAGES`,
//! `MAX_RECEIPT_LINES`, `MAX_TRIP_SEGMENTS`), passwords, tokens and keys
//! hidden as Settings asks (`Cleaner`). Links (tracking and check-in
//! pages) are given as found (http or https, the tokens in their query
//! hidden), never visited. They need the
//! `read_body` tier and aren't answered while Picacho is locked.
#![cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
use super::intelligence::line_of;
use super::*;
use crate::manage::model::Account;
use crate::manage::parcels::{self, Sighting};
use crate::manage::receipts;
use crate::manage::store::ScanFindings;
use crate::manage::trips;
use serde::Serialize;
use std::collections::{HashMap, HashSet};

fn internal(e: anyhow::Error) -> Reply {
    Reply::failed(Failure::Internal, format!("{e:#}"))
}

/// Mail looked up at a time to tell whether programs may read it.
const LOOKUP_BATCH: usize = 500;

/// The accounts a list keeps to: the one `key` names among those programs
/// see, or all of those. With every account, for their addresses.
fn wanted(
    store: &Store,
    gate: &Gate,
    key: Option<&str>,
) -> Result<(Vec<Account>, Vec<String>), Reply> {
    let accounts = store.accounts().map_err(internal)?;
    let wanted = match key {
        Some(key) => vec![
            gate.find(&accounts, key)
                .ok_or_else(|| Reply::failed(Failure::NoSuchAccount, clean(key)))?
                .id
                .clone(),
        ],
        None => gate
            .accounts(&accounts)
            .into_iter()
            .map(|a| a.id.clone())
            .collect(),
    };
    Ok((accounts, wanted))
}

/// What each of `wanted`'s messages tells of, read as the Summary reads it
/// (Local AI's parcel model where it's on, so the findings kept stay the
/// Summary's; loaded only where something must be read again).
fn findings(store: &Store, wanted: &[String]) -> Result<ScanFindings, Reply> {
    if wanted.is_empty() {
        return Ok(ScanFindings::default());
    }
    // The model is loaded only where an account's mail must be looked
    // through again.
    let with_model = crate::manage::local_ai::parcel_enabled(store);
    store
        .scan_findings(wanted, with_model, || {
            crate::manage::local_ai::parcel_confirmer(store).ok()
        })
        .map_err(internal)
}

/// Of the messages `sightings` name, those programs may read: in an
/// account they see, not being sent, not in a folder kept from them, and
/// not kept only in memory. Looked up a batch at a time.
fn readable<'a>(
    store: &Store,
    gate: &Gate,
    accounts: &[Account],
    sightings: impl Iterator<Item = &'a Sighting>,
) -> Result<HashSet<String>, Reply> {
    let zero_access = zero_access_accounts(accounts);
    let mut ids: Vec<String> = sightings
        .filter(|s| gate.sees_account(&s.account) && !zero_access.contains(&s.account))
        .map(|s| s.mail_id.clone())
        .collect();
    ids.sort_unstable();
    ids.dedup();
    let mut out = HashSet::with_capacity(ids.len());
    for chunk in ids.chunks(LOOKUP_BATCH) {
        for m in store.summaries_by_ids(chunk).map_err(internal)? {
            if !m.pending
                && gate.sees_account(&m.account)
                && !gate.excludes(&m)
                && !kept_in_memory(store, &m, &zero_access, false)
            {
                out.insert(m.id);
            }
        }
    }
    Ok(out)
}

/// `found` but what was found in messages programs may not read.
fn keep_readable<T>(
    store: &Store,
    gate: &Gate,
    accounts: &[Account],
    found: Vec<(T, Sighting)>,
) -> Result<Vec<(T, Sighting)>, Reply> {
    let readable = readable(store, gate, accounts, found.iter().map(|(_, s)| s))?;
    Ok(found
        .into_iter()
        .filter(|(_, s)| readable.contains(&s.mail_id))
        .collect())
}

/// What a preference holds as JSON (a list Picacho wrote), or nothing.
fn preference_list<T: serde::de::DeserializeOwned>(store: &Store, name: &str) -> Vec<T> {
    store
        .preference(name)
        .and_then(|json| serde_json::from_str(&json).ok())
        .unwrap_or_default()
}

/// Counts the bytes written to it.
struct Counted(usize);

impl std::io::Write for Counted {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0 += buf.len();
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// How long `value` is as JSON, in bytes.
fn json_len<T: Serialize>(value: &T) -> usize {
    let mut counted = Counted(0);
    let _ = serde_json::to_writer(&mut counted, value);
    counted.0
}

/// The page of `items` from `start`, each as `info` gives it: at most
/// `limit` of them and `MAX_EXTRACT_PAGE_BYTES` as JSON (never fewer than
/// one), with the cursor for the next when there is one: `(page,
/// next_cursor, has_more)`. Only the page's items are made.
pub(super) fn page_of<T, I: Serialize>(
    items: &[T],
    start: &Start,
    limit: usize,
    command: &str,
    asked: &str,
    info: impl Fn(&T) -> I,
) -> (Vec<I>, Option<String>, bool) {
    let from = start.skipped().min(items.len());
    let limit = limit.clamp(1, MAX_LIST);
    let mut page = Vec::with_capacity(limit.min(items.len() - from));
    let mut bytes = 0;
    for item in &items[from..] {
        if page.len() >= limit {
            break;
        }
        let made = info(item);
        let size = json_len(&made);
        if !page.is_empty() && bytes + size > MAX_EXTRACT_PAGE_BYTES {
            break;
        }
        bytes += size;
        page.push(made);
    }
    let has_more = from + page.len() < items.len();
    let next = has_more.then(|| paging::cursor_at(command, asked, from + page.len()));
    (page, next, has_more)
}

/// An optional field as given: one line, cut; `None` when empty.
fn opt(text: Option<&str>) -> Option<String> {
    text.map(line_of).filter(|t| !t.is_empty())
}

/// A link as given: one line, http or https alone, at most `MAX_PATH`
/// bytes; `None` otherwise.
fn web_link(url: Option<&str>) -> Option<String> {
    let url = url?.trim();
    let lower = url.get(..8).unwrap_or(url).to_ascii_lowercase();
    (url.len() <= MAX_PATH
        && checks::one_line(url, MAX_PATH)
        && !url.contains(char::is_whitespace)
        && (lower.starts_with("https://") || lower.starts_with("http://")))
    .then(|| url.to_owned())
}

/// How an item's text is given (`opt`, `web_link`), with the
/// passwords, tokens and keys in it hidden as Settings asks
/// (`diagnostics::redact::secrets`, as `Guard` hides them in what mail
/// says). Sign-in codes aren't looked for: their candidates are short runs
/// of letters and digits, which is what tracking numbers, orders and
/// confirmation codes are, and they're no sign-in codes.
#[derive(Clone, Copy)]
struct Cleaner {
    secrets: bool,
}

impl Cleaner {
    fn of(gate: &Gate) -> Self {
        Self {
            secrets: gate.redacts_secrets(),
        }
    }

    fn hidden(self, text: &str) -> std::borrow::Cow<'_, str> {
        if self.secrets {
            crate::manage::diagnostics::redact::secrets(text)
        } else {
            std::borrow::Cow::Borrowed(text)
        }
    }

    /// `line_of`, secrets hidden.
    fn line(self, text: &str) -> String {
        line_of(&self.hidden(text))
    }

    /// `opt`, secrets hidden.
    fn opt(self, text: Option<&str>) -> Option<String> {
        opt(text.map(|t| self.hidden(t)).as_deref())
    }

    /// Each of `items` as `line` gives it, at most `MAX_EXTRACT_LIST`.
    fn few(self, items: &[String]) -> Vec<String> {
        items
            .iter()
            .map(|i| self.line(i))
            .filter(|i| !i.is_empty())
            .take(MAX_EXTRACT_LIST)
            .collect()
    }

    /// `web_link`, the tokens its query carries hidden (`?token=`, `&key=`).
    fn link(self, url: Option<&str>) -> Option<String> {
        web_link(url).map(|u| self.hidden(&u).into_owned())
    }
}

/// The ids of `sightings`' messages, as given (`MAX_EXTRACT_MESSAGES`).
fn message_ids<'a>(sightings: impl Iterator<Item = &'a Sighting>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for s in sightings {
        if out.len() >= MAX_EXTRACT_MESSAGES {
            break;
        }
        if !out.contains(&s.mail_id) {
            out.push(s.mail_id.clone());
        }
    }
    out
}

/// An account's address by its id.
fn email_of(emails: &HashMap<&str, &str>, account: &str) -> String {
    clean(emails.get(account).copied().unwrap_or_default())
}

/// A page of the parcels mail tells of, last updated first: those its
/// account (or every account programs see) has, from the messages programs
/// may read, but those hidden from the Summary.
pub fn parcels_list(store: &Store, gate: &Gate, asked: &ExtractsRequest) -> Result<Reply, Reply> {
    reading_allowed(store, gate)?;
    let c = Cleaner::of(gate);
    let command = PARCELS_LIST.command;
    let start = asked.start(command)?;
    let (accounts, wanted) = wanted(store, gate, asked.account.as_deref())?;
    let found = keep_readable(store, gate, &accounts, findings(store, &wanted)?.parcels)?;
    let mut tracked = parcels::summarize(found);
    let overrides: Vec<parcels::Override> = preference_list(store, parcels::OVERRIDES_PREFERENCE);
    parcels::apply_overrides(&mut tracked, &overrides);
    tracked.retain(|t| !t.hidden && !t.history.is_empty());
    tracked.sort_by(|a, b| {
        b.updated
            .cmp(&a.updated)
            .then_with(|| a.parcel.key().cmp(&b.parcel.key()))
    });
    let emails: HashMap<&str, &str> = accounts
        .iter()
        .map(|a| (a.id.as_str(), a.email.as_str()))
        .collect();
    let total = tracked.len();
    let (parcels, next_cursor, has_more) = page_of(
        &tracked,
        &start,
        asked.limit,
        command,
        &asked.fingerprint(command),
        |t| parcel_info(c, t, &emails),
    );
    Ok(Reply::Parcels {
        parcels,
        total,
        next_cursor,
        has_more,
        untrusted_content: true,
    })
}

/// A parcel as programs read it.
fn parcel_info(c: Cleaner, t: &parcels::Tracked, emails: &HashMap<&str, &str>) -> ParcelInfo {
    let p = &t.parcel;
    let latest = t.latest();
    let number = (!p.tracking_number.is_empty()).then_some(p.tracking_number.as_str());
    let title = t
        .name
        .as_deref()
        .filter(|n| !n.trim().is_empty())
        .map_or_else(|| p.title(), str::to_owned);
    ParcelInfo {
        key: c.line(&p.key()),
        title: c.line(&title),
        tracking_number: c.opt(number),
        order: c.opt(p.order.as_deref()),
        orders: c.few(&p.orders),
        carrier: c.opt(p.carrier.as_deref()),
        service: c.opt(p.service.as_deref()),
        from: c.line(t.from()),
        status: t.status().id().to_owned(),
        delivered: t.done(),
        assumed_delivered: t.assumed && t.manual.is_none(),
        manual: t.manual.is_some(),
        expected_arrival: c.opt(p.expected_arrival.as_deref()),
        tracking_url: c.link(p.tracking_url.as_deref()),
        contents: c.opt(p.contents.as_deref()),
        products: c.few(&p.products),
        updated: t.updated,
        source: p.source.id().to_owned(),
        account: latest.account.clone(),
        account_email: email_of(emails, &latest.account),
        messages: message_ids(t.history.iter().map(|e| &e.sighting)),
        link: crate::manage::system_search::link(&latest.account, &latest.mail_id),
    }
}

/// An amount as programs read it.
fn amount_info(c: Cleaner, a: &receipts::Amount) -> AmountInfo {
    AmountInfo {
        cents: a.cents,
        currency: c.line(&a.currency),
        display: c.line(&a.show()),
    }
}

/// A page of the receipts in mail, newest first, from the messages
/// programs may read, but those hidden from the Summary; with what was
/// spent over all of them.
pub fn receipts_list(store: &Store, gate: &Gate, asked: &ExtractsRequest) -> Result<Reply, Reply> {
    reading_allowed(store, gate)?;
    let c = Cleaner::of(gate);
    let command = RECEIPTS_LIST.command;
    let start = asked.start(command)?;
    let (accounts, wanted) = wanted(store, gate, asked.account.as_deref())?;
    let found = keep_readable(store, gate, &accounts, findings(store, &wanted)?.receipts)?;
    let mut listed = receipts::summarize(found);
    let hidden: Vec<String> = preference_list(store, receipts::HIDDEN_PREFERENCE);
    receipts::apply_hidden(&mut listed, &hidden);
    listed.retain(|l| !l.hidden && !l.emails.is_empty());
    let spent = receipts::totals(&listed)
        .iter()
        .map(|a| amount_info(c, a))
        .collect();
    let emails: HashMap<&str, &str> = accounts
        .iter()
        .map(|a| (a.id.as_str(), a.email.as_str()))
        .collect();
    let total = listed.len();
    let (receipts, next_cursor, has_more) = page_of(
        &listed,
        &start,
        asked.limit,
        command,
        &asked.fingerprint(command),
        |l| receipt_info(c, l, &emails),
    );
    Ok(Reply::Receipts {
        receipts,
        spent,
        total,
        next_cursor,
        has_more,
        untrusted_content: true,
    })
}

/// A receipt as programs read it.
fn receipt_info(c: Cleaner, l: &receipts::Listed, emails: &HashMap<&str, &str>) -> ReceiptInfo {
    let r = &l.receipt;
    let newest = &l.emails[0];
    ReceiptInfo {
        key: c.line(&l.key()),
        merchant: c.line(&l.merchant),
        date: l.date,
        kind: r.kind.id().to_owned(),
        total: r.total.as_ref().map(|a| amount_info(c, a)),
        order: c.opt(r.order.as_deref()),
        source: r.source.id().to_owned(),
        lines: r
            .lines
            .iter()
            .take(MAX_RECEIPT_LINES)
            .map(|line| ReceiptLine {
                label: c.line(&line.label),
                kind: line.kind.id().to_owned(),
                amount: amount_info(c, &line.amount),
            })
            .collect(),
        account: newest.account.clone(),
        account_email: email_of(emails, &newest.account),
        messages: message_ids(l.emails.iter()),
        link: crate::manage::system_search::link(&newest.account, &newest.mail_id),
    }
}

/// A page of the trips mail tells of, soonest first (only those not over,
/// `asked.upcoming`), from the messages programs may read, but those
/// hidden from the Summary.
pub fn trips_list(store: &Store, gate: &Gate, asked: &TripsRequest) -> Result<Reply, Reply> {
    reading_allowed(store, gate)?;
    let c = Cleaner::of(gate);
    let start = asked.start()?;
    let (accounts, wanted) = wanted(store, gate, asked.account.as_deref())?;
    let found = keep_readable(store, gate, &accounts, findings(store, &wanted)?.trips)?;
    let mut found_trips = trips::summarize(found);
    let hidden: Vec<String> = preference_list(store, trips::HIDDEN_PREFERENCE);
    trips::apply_hidden(&mut found_trips, &hidden);
    let now = chrono::Utc::now().timestamp();
    found_trips
        .retain(|t| !t.hidden && t.newest().is_some() && (!asked.upcoming || t.upcoming(now)));
    let emails: HashMap<&str, &str> = accounts
        .iter()
        .map(|a| (a.id.as_str(), a.email.as_str()))
        .collect();
    let total = found_trips.len();
    let (trips, next_cursor, has_more) = page_of(
        &found_trips,
        &start,
        asked.limit,
        TRIPS_LIST.command,
        &asked.fingerprint(),
        |t| trip_info(c, t, &emails, now),
    );
    Ok(Reply::Trips {
        trips,
        total,
        next_cursor,
        has_more,
        untrusted_content: true,
    })
}

/// A place as programs read it.
fn place_info(c: Cleaner, p: &trips::Place) -> PlaceInfo {
    PlaceInfo {
        code: c.opt(p.code.as_deref()),
        name: c.opt(p.name.as_deref()),
        display: c.line(&p.long()),
    }
}

/// A moment of a booking as programs read it, at the place it happens
/// (`zone`).
fn when_info(w: &trips::When, zone: Option<chrono_tz::Tz>) -> WhenInfo {
    let local = if w.date_only {
        w.local.format("%Y-%m-%d").to_string()
    } else {
        w.local.format("%Y-%m-%dT%H:%M").to_string()
    };
    WhenInfo {
        local,
        date_only: w.date_only,
        offset: w.offset,
        at: w.instant(zone),
    }
}

/// A booking as programs read it.
fn segment_info(c: Cleaner, b: &trips::Booked) -> SegmentInfo {
    let s = &b.segment;
    let start_zone = s.start_zone();
    let end_zone = s.end_zone();
    SegmentInfo {
        key: c.line(&b.key()),
        kind: s.kind.id().to_owned(),
        status: s.status.id().to_owned(),
        title: c.line(&s.title()),
        confirmation: c.opt(s.confirmation.as_deref()),
        provider: c.opt(s.provider.as_deref()),
        number: c.opt(s.number.as_deref()),
        name: c.opt(s.name.as_deref()),
        address: c.opt(s.address.as_deref()),
        from: s.from.as_ref().map(|p| place_info(c, p)),
        to: s.to.as_ref().map(|p| place_info(c, p)),
        start: s.start.as_ref().map(|w| when_info(w, start_zone)),
        end: s.end.as_ref().map(|w| when_info(w, end_zone)),
        check_in: s.check_in.as_ref().map(|w| when_info(w, start_zone)),
        boarding: s.boarding.as_ref().map(|w| when_info(w, start_zone)),
        gate: c.opt(s.gate.as_deref()),
        terminal: c.opt(s.terminal.as_deref()),
        platform: c.opt(s.platform.as_deref()),
        seat: c.opt(s.seat.as_deref()),
        passenger: c.opt(s.passenger.as_deref()),
        check_in_url: c.link(s.check_in_url.as_deref()),
        source: s.source.id().to_owned(),
        messages: message_ids(b.emails.iter()),
    }
}

/// A trip as programs read it at `now`.
fn trip_info(c: Cleaner, t: &trips::Trip, emails: &HashMap<&str, &str>, now: i64) -> TripInfo {
    let newest = t.newest();
    let (first, last) = t.days();
    let day = |d: Option<chrono::NaiveDate>| d.map(|d| d.format("%Y-%m-%d").to_string());
    let account = newest.map(|s| s.account.clone()).unwrap_or_default();
    TripInfo {
        key: c.line(&t.key()),
        title: c.line(&t.title()),
        destination: c.opt(t.destination().as_deref()),
        start: Some(t.start()).filter(|s| *s != 0),
        end: Some(t.end()).filter(|e| *e != 0),
        first_day: day(first),
        last_day: day(last),
        upcoming: t.upcoming(now),
        cancelled: t.cancelled(),
        confirmations: t
            .confirmations()
            .into_iter()
            .map(|x| c.line(x))
            .filter(|c| !c.is_empty())
            .take(MAX_EXTRACT_LIST)
            .collect(),
        segments: t
            .segments
            .iter()
            .take(MAX_TRIP_SEGMENTS)
            .map(|b| segment_info(c, b))
            .collect(),
        account_email: email_of(emails, &account),
        link: newest
            .map(|s| crate::manage::system_search::link(&s.account, &s.mail_id))
            .unwrap_or_default(),
        account,
    }
}

#[cfg(test)]
#[path = "extracts_tests.rs"]
mod tests;
