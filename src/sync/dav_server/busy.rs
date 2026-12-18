//! `free-busy-query` (RFC 4791 §7.10): when a calendar's events make its
//! owner busy within a time range, as one VFREEBUSY: BUSY,
//! BUSY-TENTATIVE and BUSY-UNAVAILABLE periods, each kind's put together.
//! A range without an end, or longer than a year, is answered for a year
//! from its start (and DTEND says so).
use super::*;
use crate::sync::ical::fold;

/// The most busy times read from a calendar's items.
pub const MAX_BUSY_TIMES: usize = 10_000;

/// Overlapping and touching periods put together, in order.
pub(super) fn merged(mut periods: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
    periods.sort_unstable();
    let mut out: Vec<(i64, i64)> = Vec::with_capacity(periods.len());
    for (a, b) in periods {
        match out.last_mut() {
            Some(last) if a <= last.1 => last.1 = last.1.max(b),
            _ => out.push((a, b)),
        }
    }
    out
}

fn stamp(t: i64) -> String {
    chrono::DateTime::from_timestamp(t, 0)
        .map(|d| d.format("%Y%m%dT%H%M%SZ").to_string())
        .unwrap_or_default()
}

/// The VFREEBUSY of calendar `id` for the `free-busy-query` `root`.
pub(super) fn free_busy_query(
    repo: &dyn Repository,
    r: &Request,
    root: roxmltree::Node,
    id: &str,
    zone: &str,
) -> Result<Response> {
    let clock = filter::Clock::of_calendar(zone);
    let ranges: Vec<roxmltree::Node> = root
        .children()
        .filter(|n| n.has_tag_name((CALDAV, "time-range")))
        .collect();
    let [range] = ranges.as_slice() else {
        return Ok(refused(400, "<c:valid-filter/>"));
    };
    let Ok(ends) = filter::time_range_ends(*range) else {
        return Ok(refused(400, "<c:valid-filter/>"));
    };
    let most = post::MAX_FREE_BUSY_SECONDS;
    let (from, to) = match ends {
        (Some(a), Some(b)) => (a, b.min(a.saturating_add(most))),
        (Some(a), None) => (a, a.saturating_add(most)),
        (None, Some(b)) => (b.saturating_sub(most), b),
        (None, None) => return Ok(refused(400, "<c:valid-filter/>")),
    };
    let mut times = Vec::new();
    for (_, text) in repo.contents(id)? {
        let room = MAX_BUSY_TIMES.saturating_sub(times.len());
        if room == 0 {
            break;
        }
        times.extend(filter::busy(&text, from, to, room, &clock));
    }
    let mut lines = vec![
        "BEGIN:VCALENDAR".to_owned(),
        "VERSION:2.0".to_owned(),
        "PRODID:-//Pinal Technologies//Picacho//EN".to_owned(),
        "BEGIN:VFREEBUSY".to_owned(),
        format!("DTSTAMP:{}", stamp(chrono::Utc::now().timestamp())),
        format!("DTSTART:{}", stamp(from)),
        format!("DTEND:{}", stamp(to)),
    ];
    for kind in ["BUSY", "BUSY-TENTATIVE", "BUSY-UNAVAILABLE"] {
        let of_kind = merged(
            times
                .iter()
                .filter(|t| t.2 == kind)
                .map(|t| (t.0, t.1))
                .collect(),
        );
        lines.extend(post::periods_line(kind, &of_kind, from, to));
    }
    lines.extend(["END:VFREEBUSY".to_owned(), "END:VCALENDAR".to_owned()]);
    let text: String = lines.iter().map(|l| fold(l)).collect();
    let form = negotiate::accepted(r.accept.as_deref(), Kind::Calendar);
    let (form, body) = match form.write(Kind::Calendar, &text) {
        Ok(b) => (form, b),
        Err(_) => (negotiate::Wanted::TEXT, text),
    };
    Ok(Response {
        status: 200,
        headers: vec![
            ("Content-Type", form.content_type(Kind::Calendar)),
            ("Vary", "Accept".into()),
        ],
        body: body.into_bytes(),
    })
}

#[cfg(test)]
#[path = "busy_tests.rs"]
mod tests;
