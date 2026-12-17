//! The birthday calendar of a calendar source kept on a Tuta account
//! (`sync/tuta/birthdays.rs`): made from the account's contacts,
//! read-only, never sent to Tuta, and left out of free/busy.
//!
//! Where a contacts source keeps the same account's contacts, they're made
//! from those (nothing more is asked of Tuta), and made again each time
//! that source is read; otherwise the contacts are read from Tuta with the
//! calendars.
use super::Backend;
use crate::manage::model::Account;
use crate::sync::caldav::{self, Stored};
use crate::sync::carddav::Card;
use crate::sync::tuta::birthdays::{birthday_events, contacts_of_cards};

/// The start of a birthday calendar's href, `tuta-birthdays:<account>`; not
/// `tuta:`, so nothing writes it to Tuta.
const BIRTHDAYS_PREFIX: &str = "tuta-birthdays:";
/// Held while birthdays are written into the events kept: a contacts read
/// and a calendar read write them on threads of their own, and each writes
/// the events whole, so neither may read them while the other writes.
static WRITING: std::sync::Mutex<()> = std::sync::Mutex::new(());

pub(super) fn writing_birthdays() -> std::sync::MutexGuard<'static, ()> {
    WRITING.lock().unwrap_or_else(|e| e.into_inner())
}

/// Where each birthday is kept: `tuta-birthday:<contact list/element>`.
const BIRTHDAY_HREF: &str = "tuta-birthday:";
const COLOR: &str = "#E07A5F";

/// Account `account`'s birthday calendar's href.
pub(super) fn birthdays_href(account: &str) -> String {
    format!("{BIRTHDAYS_PREFIX}{account}")
}

/// Whether `href` is a Tuta account's birthday calendar.
pub(crate) fn is_tuta_birthdays(href: &str) -> bool {
    href.starts_with(BIRTHDAYS_PREFIX)
}

/// A birthday as calendar `calendar` keeps it.
pub(super) fn tuta_birthday(calendar: &str, e: crate::sync::tuta::TutaEvent) -> Option<Stored> {
    let event = crate::sync::ical::parse(&e.ics)
        .events
        .into_iter()
        .find(|e| !e.task && e.recurrence_id.is_none())?;
    Some(Stored {
        event,
        overrides: Vec::new(),
        calendar: calendar.to_owned(),
        href: format!("{BIRTHDAY_HREF}{}", crate::sync::tuta::mail_key(&e.id)),
        etag: e.etag,
        schedule_tag: String::new(),
    })
}

/// Birthday calendar `href`, its colour as chosen here before.
pub(super) fn tuta_birthday_calendar(
    href: &str,
    previous: &[caldav::Calendar],
) -> caldav::Calendar {
    let color = previous
        .iter()
        .find(|p| p.href == href)
        .map(|p| p.color.clone())
        .filter(|c| !c.is_empty())
        .unwrap_or_else(|| COLOR.to_owned());
    caldav::Calendar {
        href: href.to_owned(),
        name: t!("manage-calendar-tuta-birthdays").to_owned(),
        writable: false,
        color,
        components: vec!["VEVENT".into()],
        // Made here: it can't be renamed, deleted or shared.
        primary: true,
        no_sharing: true,
        transparent: true,
        ..Default::default()
    }
}

impl Backend {
    /// Tuta account `account`'s contacts as a contacts source keeps them,
    /// where one does and has read them.
    pub(super) fn kept_tuta_cards(&self, account: &str) -> Option<Vec<Card>> {
        self.contacts_source_ids().into_iter().find_map(|id| {
            self.in_contacts_source(&id, || {
                let server = self.contacts_server()?;
                (server.tuta_account == account && self.contacts_synced().is_some()).then(|| {
                    self.contacts()
                        .into_iter()
                        .filter(|c| c.href.starts_with("tuta:"))
                        .collect()
                })
            })
        })
    }
    /// Makes account `a`'s birthday calendar again from `cards`, its
    /// contacts just read, in each calendar source kept on that account.
    pub(crate) fn refresh_tuta_birthdays(&self, a: &Account, cards: &[Card]) {
        let href = birthdays_href(&a.id);
        let events: Vec<Stored> = birthday_events(
            &contacts_of_cards(cards),
            chrono::Utc::now().timestamp_millis(),
        )
        .into_iter()
        .filter_map(|e| tuta_birthday(&href, e))
        .collect();
        let _writing = writing_birthdays();
        for id in self.calendar_source_ids() {
            self.in_calendar_source(&id, || {
                if self
                    .calendar_server()
                    .is_none_or(|s| s.tuta_account != a.id)
                {
                    return;
                }
                let all = self.cached_events();
                if same_birthdays(all.iter().filter(|e| e.calendar == href), &events) {
                    return;
                }
                let mut kept: Vec<Stored> =
                    all.iter().filter(|e| e.calendar != href).cloned().collect();
                kept.extend(events.iter().cloned());
                let mut calendars = self.calendars();
                let listed = calendars.iter().any(|c| c.href == href);
                if events.is_empty() {
                    calendars.retain(|c| c.href != href);
                } else if !listed {
                    let made = tuta_birthday_calendar(&href, &calendars);
                    calendars.push(made);
                }
                let saved = self.save_events(kept).and_then(|()| {
                    self.set_cal_pref(super::CALENDARS, &serde_json::to_string(&calendars)?)
                });
                if let Err(e) = saved {
                    eprintln!("Picacho: Tuta's birthdays weren't kept: {e:#}");
                }
            });
        }
    }
}

/// Whether the birthdays kept are `now`'s: the same events, each the same
/// version.
fn same_birthdays<'a>(kept: impl Iterator<Item = &'a Stored>, now: &[Stored]) -> bool {
    let mut before: Vec<(&str, &str)> = kept.map(|e| (e.href.as_str(), e.etag.as_str())).collect();
    let mut after: Vec<(&str, &str)> = now
        .iter()
        .map(|e| (e.href.as_str(), e.etag.as_str()))
        .collect();
    before.sort_unstable();
    after.sort_unstable();
    before == after
}

#[cfg(test)]
#[path = "tuta_birthdays_tests.rs"]
mod tests;
