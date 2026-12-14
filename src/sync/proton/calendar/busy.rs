//! When Proton users are busy, as Proton Calendar tells it
//! (`GET /calendar/v1/{email}/busy-schedule`): the events of their
//! calendars that make them busy, without anything else of them. Someone
//! who keeps their busy time to themselves, or isn't a Proton user, is
//! left out: their busy time is unknown, not free.
use super::*;
use crate::sync::ical::FreeBusy;
use protected_email_bridge::calendar::api::BusySchedule;

/// The most people asked about at once (Proton's most guests).
pub const MAX_PEOPLE: usize = MAX_ATTENDEES;
/// The most pages read of each kind of event, for one person.
const MAX_PAGES: usize = 20;
/// Proton's largest page (`PageSize` ≤ 100).
const PAGE_SIZE: usize = 100;
/// The most busy times kept for one person.
const MAX_SLOTS: usize = 5_000;
/// The longest stretch asked about: a year.
const MAX_SPAN: i64 = 366 * 86_400;

/// Busy times as Proton lists them, within `from..to`, merged where they
/// overlap or touch, at most `MAX_SLOTS`.
pub fn merged_busy(
    slots: impl IntoIterator<Item = (i64, i64)>,
    from: i64,
    to: i64,
) -> Vec<(i64, i64)> {
    let mut periods: Vec<(i64, i64)> = slots
        .into_iter()
        .filter_map(|(s, e)| {
            let (s, e) = (s.max(from), e.min(to));
            (e > s).then_some((s, e))
        })
        .take(MAX_SLOTS * 4)
        .collect();
    periods.sort_unstable();
    let mut out: Vec<(i64, i64)> = Vec::new();
    for (s, e) in periods {
        match out.last_mut() {
            Some(last) if s <= last.1 => last.1 = last.1.max(e),
            _ => out.push((s, e)),
        }
    }
    out.truncate(MAX_SLOTS);
    out
}

impl Session {
    /// When each of `people` is busy over `from..to`, as Proton Calendar
    /// says. Those whose busy time can't be seen aren't listed.
    pub fn free_busy(&self, people: &[String], from: i64, to: i64) -> Result<Vec<FreeBusy>> {
        use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
        ensure!(to > from, t!("sync-proton-busy-bad-range"));
        let to = to.min(from + MAX_SPAN);
        let mut out = Vec::new();
        for person in people.iter().take(MAX_PEOPLE) {
            let email = person.trim();
            if email.is_empty() || email.len() > 254 || !email.contains('@') {
                continue;
            }
            let path = format!(
                "/calendar/v1/{}/busy-schedule",
                utf8_percent_encode(email, NON_ALPHANUMERIC)
            );
            let mut slots = Vec::new();
            let mut visible = true;
            // Part-day and all-day events, and those from before that
            // reach into the range: all four kinds make a whole answer.
            'kinds: for kind in 0..4 {
                for page in 0..MAX_PAGES {
                    let v = match self.pim_get(
                        &path,
                        &[
                            ("Start", from.to_string()),
                            ("End", to.to_string()),
                            ("Timezone", "UTC".into()),
                            ("Type", kind.to_string()),
                            ("Page", page.to_string()),
                            ("PageSize", PAGE_SIZE.to_string()),
                        ],
                    ) {
                        Ok(v) => v,
                        // Not a Proton user, or one Proton won't tell of;
                        // Proton out of reach, or the session over, isn't
                        // theirs.
                        Err(e)
                            if e.downcast_ref::<crate::sync::retry::Unreachable>()
                                .is_none()
                                && e.downcast_ref::<crate::manage::status::AccessFailure>()
                                    .is_none() =>
                        {
                            visible = false;
                            break 'kinds;
                        }
                        Err(e) => return Err(e),
                    };
                    let schedule: BusySchedule =
                        serde_json::from_value(v["BusySchedule"].clone()).unwrap_or_default();
                    if !schedule.is_data_accessible {
                        visible = false;
                        break 'kinds;
                    }
                    slots.extend(
                        schedule
                            .busy_time_slots
                            .unwrap_or_default()
                            .into_iter()
                            .take(PAGE_SIZE * 2)
                            .map(|s| (s.start, s.end)),
                    );
                    if !schedule.more || slots.len() >= MAX_SLOTS * 4 {
                        break;
                    }
                }
            }
            if visible {
                out.push(FreeBusy {
                    attendee: email.to_owned(),
                    busy: merged_busy(slots, from, to),
                    away: Vec::new(),
                });
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
#[path = "busy_tests.rs"]
mod tests;
