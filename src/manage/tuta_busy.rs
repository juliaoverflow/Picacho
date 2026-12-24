//! When people are busy, for a Tuta calendar source: Tuta has no free/busy
//! (nor RFC 6638 scheduling), so it's worked out here from what Picacho
//! reads of the account's calendars.
//!
//! - The account's own addresses (and the one asking): the busy time of
//!   its calendars here (not birthdays, nor events it declined, nor
//!   transparent ones), with time outside its working hours as away.
//! - Someone whose calendar is shared with the account: the busy time of
//!   that calendar here, its owner named by Tuta's member list.
//! - Anyone else isn't answered: Find a Time shows them as not known.
use super::*;
use crate::manage::backend::scheduling::{makes_busy, merged};

/// `person`'s busy time over `from`..`to` in `occurrences` (already
/// expanded), events they declined left out.
pub(super) fn busy_of(occurrences: &[Event], person: &str, from: i64, to: i64) -> Vec<(i64, i64)> {
    let person = [person.trim().to_lowercase()];
    merged(
        occurrences
            .iter()
            .filter(|e| makes_busy(e, &person))
            .map(|e| (e.start.max(from), e.end.min(to)))
            .filter(|(s, e)| e > s),
    )
}

/// Whether `a` and `b` are the same address, `mailto:` or not.
fn same_address(a: &str, b: &str) -> bool {
    let bare = |s: &str| {
        let s = s.trim();
        s.get(..7)
            .filter(|p| p.eq_ignore_ascii_case("mailto:"))
            .map_or(s, |_| &s[7..])
            .to_lowercase()
    };
    bare(a) == bare(b)
}

impl Backend {
    /// `free_busy` for Tuta account `a`'s calendars (the source worked
    /// within): see the module's notes.
    pub(super) fn tuta_free_busy(
        &self,
        a: &Account,
        organizer: &str,
        attendees: &[String],
        from: i64,
        to: i64,
    ) -> Result<Vec<ical::FreeBusy>> {
        let own: HashSet<String> = self
            .calendars()
            .into_iter()
            .filter(|c| !c.transparent)
            .map(|c| c.href)
            .collect();
        self.free_busy_here(a, organizer, attendees, (from, to), &own, || {
            // Not knowing whose calendars are shared with the account
            // leaves those people unknown, not the account's own time.
            self.with_tuta_locked(a, |s| s.calendar_owners())
                .unwrap_or_else(|e| {
                    eprintln!("Picacho: Tuta's shared calendars' owners weren't read: {e:#}");
                    Vec::new()
                })
                .into_iter()
                .map(|(group, addresses)| (format!("tuta:{group}"), addresses))
                .collect()
        })
    }

    /// When people are busy, as the calendars read here say: the account
    /// (any of its addresses) by `own` calendars, others by the calendars
    /// `owners` says are theirs (href, addresses). Anyone else is left out.
    pub(super) fn free_busy_here(
        &self,
        a: &Account,
        organizer: &str,
        attendees: &[String],
        (from, to): (i64, i64),
        own: &HashSet<String>,
        owners: impl FnOnce() -> Vec<(String, Vec<String>)>,
    ) -> Result<Vec<ical::FreeBusy>> {
        ensure!(
            to > from,
            t!("sync-caldav-the-time-asked-about-ends-before")
        );
        let to = to.min(from.saturating_add(super::scheduling::MOST_DAYS * 86_400));
        let mut mine: Vec<String> = vec![organizer.to_owned(), a.email.clone()];
        mine.extend(a.identities.iter().map(|i| i.email.clone()));
        let (me, others): (Vec<&String>, Vec<&String>) = attendees
            .iter()
            .partition(|p| mine.iter().any(|m| same_address(m, p)));
        let mut out = Vec::new();
        if !me.is_empty() {
            let occurrences = self.agenda_in(from, to, |href| own.contains(href));
            let own: Vec<String> = mine.iter().map(|m| m.trim().to_lowercase()).collect();
            let mut busy: Vec<(i64, i64)> = occurrences
                .iter()
                .filter(|e| makes_busy(e, &own))
                .map(|e| (e.start.max(from), e.end.min(to)))
                .filter(|(s, e)| e > s)
                .collect();
            // RFC 7953 §4: time outside working hours is away.
            let mut away = Vec::new();
            for (s, e, kind) in ical::availability_busy(&self.working_hours_kept(), from, to) {
                if kind.eq_ignore_ascii_case("BUSY-UNAVAILABLE") {
                    away.push((s, e));
                } else {
                    busy.push((s, e));
                }
            }
            let (busy, away) = (merged(busy), merged(away));
            let mut answered: Vec<&String> = Vec::new();
            for person in me {
                if answered.iter().any(|p| same_address(p, person)) {
                    continue;
                }
                answered.push(person);
                out.push(ical::FreeBusy {
                    attendee: person.clone(),
                    busy: busy.clone(),
                    away: away.clone(),
                });
            }
        }
        if !others.is_empty() {
            let owners = owners();
            for person in others {
                let theirs: HashSet<String> = owners
                    .iter()
                    .filter(|(_, addresses)| addresses.iter().any(|o| same_address(o, person)))
                    .map(|(href, _)| href.clone())
                    .collect();
                if theirs.is_empty() {
                    continue;
                }
                let occurrences = self.agenda_in(from, to, |href| theirs.contains(href));
                out.push(ical::FreeBusy {
                    attendee: person.clone(),
                    busy: busy_of(&occurrences, person, from, to),
                    away: Vec::new(),
                });
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
#[path = "tuta_busy_tests.rs"]
mod tests;
