//! What a CalDAV server can do with repeating events for a calendar query
//! (RFC 4791 §9.6.5–§9.6.6):
//!
//! - `expand`: a series whose rule Picacho can't expand itself (one no
//!   expander here reads) is asked for again, expanded by the server into
//!   its occurrences within the range read; their starts are kept with
//!   the series (`ical::Event::served_starts`), which is otherwise kept,
//!   and written, as it was.
//! - `limit-recurrence-set`: a calendar the account can only read is
//!   asked for its series with only the changed occurrences from the start
//!   of the range on, so a meeting changed hundreds of times over years
//!   doesn't come whole each time. Its series then show nothing before
//!   that start (`ical::Event::served_within`). A calendar that may be
//!   written is always read whole: what is written back must keep every
//!   changed occurrence.
//!
//! A server that refuses either (or answers `expand` unexpanded) isn't
//! asked again for that calendar (`Calendar::no_expand`, `no_limit_set`).
use super::{Calendar, Stored, ZoneService, stamp};
use crate::sync::{dav, ical};

/// The most series of one calendar expanded by the server at one sync;
/// the rest wait for the next.
pub(super) const MAX_EXPANDED_SERIES: usize = 50;
/// The most occurrences kept of one series the server expanded.
pub(super) const MAX_SERVED_STARTS: usize = 4000;
/// Where a `limit-recurrence-set` range ends where the calendar doesn't
/// say (`max-date-time`): 2200-01-01, past anything shown.
const LIMIT_END: i64 = 7_258_118_400;

/// Whether the server refused what was asked of the calendar data (an
/// element it doesn't know or won't do), rather than failing otherwise.
pub(super) fn refused(e: &anyhow::Error) -> bool {
    e.is::<dav::Forbidden>()
        || e.downcast_ref::<dav::Answered>()
            .is_some_and(|a| matches!(a.status().as_u16(), 400 | 415 | 422 | 501))
}

/// `calendar-data` for `cal`, in its form, with `inner` (empty: none).
pub(super) fn data_element(cal: &Calendar, inner: &str) -> String {
    dav::data_element_with("calendar-data", &cal.data_type, "", inner)
}

/// The range a `limit-recurrence-set` asks for, from `from`: on to the
/// calendar's last date, or `LIMIT_END`.
pub(super) fn limit_range(cal: &Calendar, from: i64) -> (i64, i64) {
    let end = cal.limits.max_time.unwrap_or(LIMIT_END).max(from + 1);
    (from, end)
}

/// The `limit-recurrence-set` element for `range`.
pub(super) fn limit_element((from, to): (i64, i64)) -> String {
    format!(
        "<c:limit-recurrence-set start=\"{}\" end=\"{}\"/>",
        stamp(from),
        stamp(to)
    )
}

/// The `expand` element for `range`.
pub(super) fn expand_element((from, to): (i64, i64)) -> String {
    format!(
        "<c:expand start=\"{}\" end=\"{}\"/>",
        stamp(from),
        stamp(to)
    )
}

/// Whether a query on `cal` asks for only the changed occurrences in a
/// range: a calendar that can't be written, whose server hasn't refused.
pub(super) fn limits(cal: &Calendar) -> bool {
    !cal.writable && !cal.no_limit_set
}

/// Notes the range a limited query was answered for on each series read
/// by it.
pub(super) fn mark_limited(events: &mut [Stored], range: (i64, i64)) {
    for s in events {
        if !s.event.recurrence.trim().is_empty() || !s.event.rdates.is_empty() {
            s.event.served_within = Some(range);
        }
    }
}

/// The occurrence starts in an `expand` answer's data: each instance's
/// RECURRENCE-ID (else its start), in order, each once. `None` where the
/// server sent the series unexpanded (a rule still in it).
pub(super) fn served_starts(data: &str) -> Option<Vec<i64>> {
    let events = ical::parse(data).events;
    if events
        .iter()
        .any(|e| !e.recurrence.trim().is_empty() || !e.rdates.is_empty())
    {
        return None;
    }
    let mut starts: Vec<i64> = events
        .iter()
        .filter(|e| !e.cancelled)
        .map(|e| e.recurrence_id.unwrap_or(e.start))
        .collect();
    starts.sort_unstable();
    starts.dedup();
    starts.truncate(MAX_SERVED_STARTS);
    Some(starts)
}

/// Asks the server to expand the series among `events` (of `cal`) that
/// Picacho can't expand and hasn't had expanded, over `range`. Returns
/// false where the server refused, or answered unexpanded: it isn't asked
/// again. A failure otherwise (the network) leaves them for the next sync.
pub(super) fn expand_series(
    c: &dav::Client,
    zones: &ZoneService,
    cal: &Calendar,
    events: &mut [Stored],
    range: (i64, i64),
) -> bool {
    let wanted: Vec<usize> = events
        .iter()
        .enumerate()
        .filter(|(_, s)| {
            !s.href.is_empty() && s.event.served_starts.is_none() && !ical::expands_here(&s.event)
        })
        .map(|(i, _)| i)
        .take(MAX_EXPANDED_SERIES)
        .collect();
    if wanted.is_empty() {
        return true;
    }
    let Ok(href) = url::Url::parse(&cal.href) else {
        return true;
    };
    let hrefs: Vec<url::Url> = wanted
        .iter()
        .filter_map(|i| url::Url::parse(&events[*i].href).ok())
        .collect();
    let element = data_element(cal, &expand_element(range));
    let answered = match c.multiget_element(
        &href,
        "calendar-multiget",
        dav::CALDAV,
        "calendar-data",
        &element,
        &hrefs,
    ) {
        Ok(answered) => answered,
        Err(e) if refused(&e) => return false,
        Err(e) => {
            eprintln!("Picacho: the calendar server didn't expand repeats: {e:#}");
            return true;
        }
    };
    for resource in answered {
        let href = resource.href.to_string();
        let resource = zones.prepare(cal, resource);
        let Some(starts) = served_starts(&resource.data) else {
            return false;
        };
        for s in events.iter_mut().filter(|s| s.href == href) {
            s.event.served_starts = Some(starts.clone());
            s.event.served_within = Some(match s.event.served_within {
                Some((a, b)) => (a.max(range.0), b.min(range.1)),
                None => range,
            });
        }
    }
    true
}

#[cfg(test)]
#[path = "expansion_tests.rs"]
mod tests;
