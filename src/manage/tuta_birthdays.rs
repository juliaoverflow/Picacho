//! The birthday calendar of a calendar source kept on a Tuta account
//! (`sync/tuta/birthdays.rs`): made from the account's contacts with each
//! read, read-only, never sent to Tuta, and left out of free/busy.
use crate::sync::caldav::{self, Stored};

/// The start of a birthday calendar's href, `tuta-birthdays:<account>`; not
/// `tuta:`, so nothing writes it to Tuta.
const BIRTHDAYS_PREFIX: &str = "tuta-birthdays:";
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

#[cfg(test)]
#[path = "tuta_birthdays_tests.rs"]
mod tests;
