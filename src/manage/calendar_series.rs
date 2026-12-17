//! Series (draft-ietf-calext-icalendar-series) kept going on CalDAV
//! servers: after a calendar or its tasks are read, the masters in
//! calendars Picacho may write get their next members (`series::
//! next_members`), each made as a resource of its own, and their
//! LAST-SERIES-ID moved on, as §8.2 has a client do.
//!
//! Calendars kept as iCalendar are extended: a CalDAV server's (in jCal
//! or xCal too) and a Pinal account's sealed ones. Only masters without
//! guests are extended: a member of one with guests
//! would be an invitation sent in the background, which is the organizer's
//! to send. A member's UID comes from its master's and its start
//! (`series::member_uid`), and new members are written only where none is
//! (If-None-Match), so the window and the background monitor, or two
//! computers, extending at once make each member once. Where the server
//! names new items itself (Pinal's), a member made twice is taken out
//! again at the next read (`drop_twin_members`).
use super::*;
use crate::sync::ical::series;

/// The most masters extended at one read, so a calendar of many series
/// doesn't hold the sync up; the rest are extended at the next.
const MOST_MASTERS: usize = 20;

impl Backend {
    /// Makes the next members of the series mastered in `items` (events or
    /// tasks as just read, the members among them), where their calendar
    /// (among `cals`) may be written in iCalendar. What's made is added to
    /// `items`, and the masters written are replaced there. A server that
    /// refuses is left for the next read.
    pub(super) fn extend_series(
        &self,
        server: &caldav::Server,
        cals: &[caldav::Calendar],
        items: &mut Vec<Stored>,
    ) {
        // Kept as iCalendar: a CalDAV server's (jCal and xCal ones too,
        // which `jcal` reads the series' properties of) and a Pinal
        // account's sealed calendars.
        let pinal = matches!(self.calendar_pinal(server), Ok(Some(_)));
        if server.feed || !(server.dav() || pinal) {
            return;
        }
        self.drop_twin_members(server, items);
        let now = chrono::Utc::now().timestamp();
        let writable: HashSet<&str> = cals
            .iter()
            .filter(|c| c.writable)
            .map(|c| c.href.as_str())
            .collect();
        let mut made: HashMap<String, Vec<i64>> = HashMap::new();
        for s in items.iter() {
            if let Some(m) = s.event.series_member() {
                made.entry(m.master).or_default().push(m.id);
            }
        }
        let masters: Vec<(usize, series::Series)> = items
            .iter()
            .enumerate()
            .filter(|(_, s)| {
                writable.contains(s.calendar.as_str())
                    && !s.href.is_empty()
                    && s.event.recurrence_id.is_none()
                    && s.event.attendees.is_empty()
                    && s.overrides.is_empty()
                    && !s.event.source.is_empty()
            })
            .filter_map(|(i, s)| {
                s.event
                    .series()
                    .filter(|x| !x.split && !x.uid.is_empty() && x.uid == s.event.uid)
                    .map(|x| (i, x))
            })
            .take(MOST_MASTERS)
            .collect();
        let mut added = Vec::new();
        for (i, master) in masters {
            let existing = made.get(&master.uid).cloned().unwrap_or_default();
            let at = series::next_members(&master, &existing, now);
            let Some(&last) = at.last() else { continue };
            let component = items[i].event.source.clone();
            let calendar = items[i].calendar.clone();
            let task = items[i].event.task;
            let mut written = 0;
            for &t in &at {
                let uid = series::member_uid(&master.uid, t);
                if items
                    .iter()
                    .chain(&added)
                    .any(|s: &Stored| s.event.uid == uid)
                {
                    written += 1;
                    continue;
                }
                let text = format!(
                    "BEGIN:VCALENDAR\r\nVERSION:2.0\r\n{}END:VCALENDAR\r\n",
                    series::member_text(&component, &master, t, &uid, now)
                );
                let event = if task {
                    ical::parse_tasks(&text).into_iter().next()
                } else {
                    ical::parse(&text).events.into_iter().next()
                };
                let Some(event) = event else { break };
                let member = Stored {
                    event,
                    calendar: calendar.clone(),
                    ..Default::default()
                };
                match self.calendar_save(server, &calendar, &member) {
                    Ok(saved) => {
                        added.push(saved);
                        written += 1;
                    }
                    // Made already, by another process or computer.
                    Err(e) if e.is::<crate::sync::dav::Changed>() => written += 1,
                    Err(e) => {
                        eprintln!("Picacho: a series member wasn't made: {e:#}");
                        break;
                    }
                }
            }
            if written == 0 {
                continue;
            }
            // LAST-SERIES-ID moves to the last one made.
            let last = if written == at.len() {
                last
            } else {
                at[written - 1]
            };
            let mut master_now = items[i].clone();
            master_now.event.source = series::with_last_series_id(&component, last, now);
            match self.calendar_save(server, &calendar, &master_now) {
                Ok(saved) => items[i] = saved,
                Err(e) => eprintln!("Picacho: a series master wasn't moved on: {e:#}"),
            }
        }
        items.extend(added);
    }

    /// Takes out the copies of a member made twice: two processes making
    /// it at once where the server names new items itself (a Pinal
    /// account's, whose names never say a UID), so `If-None-Match` can't
    /// stop the second. The one listed first by address stays.
    fn drop_twin_members(&self, server: &caldav::Server, items: &mut Vec<Stored>) {
        let mut seen: HashSet<(String, String)> = HashSet::new();
        let mut twins = Vec::new();
        let mut by_href: Vec<usize> = (0..items.len()).collect();
        by_href.sort_by(|a, b| items[*a].href.cmp(&items[*b].href));
        for i in by_href {
            let s = &items[i];
            if !s.event.uid.ends_with(series::MEMBER_UID_SUFFIX)
                || s.href.is_empty()
                || s.event.series_member().is_none()
            {
                continue;
            }
            if !seen.insert((s.calendar.clone(), s.event.uid.clone())) {
                twins.push(i);
            }
        }
        twins.sort_unstable_by(|a, b| b.cmp(a));
        for i in twins {
            match self.calendar_delete(server, &items[i]) {
                Ok(()) => {
                    items.remove(i);
                }
                Err(e) => eprintln!("Picacho: a series member made twice stayed: {e:#}"),
            }
        }
    }
}

#[cfg(test)]
#[path = "calendar_series_tests.rs"]
mod tests;
