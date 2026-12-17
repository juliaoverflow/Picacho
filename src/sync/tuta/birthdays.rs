//! Tuta's birthday calendar (§13.9): not a calendar Tuta keeps, but one its
//! apps make from the contacts that have a birthday, an all-day event a
//! year each (`ContactClient::birthday_events`). Read-only: a birthday is
//! changed on its contact.
use super::calendars::{MAX_NAME, shown_text};
use super::{Explained, PRODID, Session, TutaEvent, block_on, digest, strip_stamps};
use anyhow::Result;
use safe_email_bridge::calendar::{BIRTHDAY_UID_PREFIX, birthday_event};
use safe_email_bridge::contacts::Contact;
use safe_email_bridge::contacts::book::{ContactClient, StoredContact};

/// The most birthdays the calendar shows (contacts past it are left out).
pub const MAX_BIRTHDAYS: usize = 10_000;

/// What a contact is called on its birthday: its name, else its nickname,
/// company or first address.
fn name_of(c: &Contact) -> String {
    let name = c.display_name();
    let name = [name.as_str(), &c.nickname, &c.company]
        .into_iter()
        .chain(c.mail_addresses.iter().map(|a| a.value.as_str()))
        .map(str::trim)
        .find(|n| !n.is_empty())
        .unwrap_or_default();
    shown_text(name, MAX_NAME)
}

/// The birthday events of `contacts`, each a series of its own: the
/// contact's id, and an iCalendar object of a yearly all-day event named
/// for them. A birthday without a year on 29 February falls on leap years.
pub fn birthday_events(contacts: &[StoredContact], now_ms: i64) -> Vec<TutaEvent> {
    let by_id: std::collections::HashMap<&str, &StoredContact> = contacts
        .iter()
        .map(|c| (c.id.element_id.as_str(), c))
        .collect();
    let mut events = ContactClient::birthday_events(contacts);
    // The library has none for a day that didn't happen in 1970.
    let made: std::collections::HashSet<String> =
        events.iter().filter_map(|e| e.uid.clone()).collect();
    for c in contacts {
        if c.contact.birthday.as_deref().map(str::trim) == Some("--02-29")
            && !made.contains(&format!("{BIRTHDAY_UID_PREFIX}{}", c.id.element_id))
            && let Some(e) = birthday_event(&c.id.element_id, "", "1972-02-29")
        {
            events.push(e);
        }
    }
    events
        .into_iter()
        .filter_map(|mut e| {
            let c = by_id.get(e.uid.as_deref()?.strip_prefix(BIRTHDAY_UID_PREFIX)?)?;
            e.summary = name_of(&c.contact);
            let ics = safe_email_bridge::calendar::ics::export(
                std::slice::from_ref(&e),
                0,
                PRODID,
                now_ms,
            );
            Some(TutaEvent {
                id: c.id.clone(),
                etag: digest(&strip_stamps(&ics)),
                ics,
            })
        })
        .take(MAX_BIRTHDAYS)
        .collect()
}

/// Tuta's contacts as the address book keeps them (`card_of`), for their
/// birthdays: those of Tuta's (`tuta:` href) with a birthday, each its own
/// contact again with what names it.
pub fn contacts_of_cards(cards: &[crate::sync::carddav::Card]) -> Vec<StoredContact> {
    cards
        .iter()
        .filter(|c| !c.group && !c.birthday.trim().is_empty())
        .filter_map(|c| {
            let id = super::parse_key(c.href.strip_prefix("tuta:")?)?;
            Some(StoredContact {
                id,
                contact: Contact {
                    first_name: c.name.clone(),
                    nickname: c.nicknames.first().cloned().unwrap_or_default(),
                    company: c.org.clone(),
                    mail_addresses: c
                        .emails
                        .iter()
                        .take(1)
                        .map(|e| safe_email_bridge::contacts::Field {
                            value: e.clone(),
                            ..Default::default()
                        })
                        .collect(),
                    birthday: Some(c.birthday.trim().to_owned()),
                    ..Default::default()
                },
                wire: Default::default(),
            })
        })
        .collect()
}

impl Session {
    /// The birthday calendar's events, from the user's contacts as Tuta
    /// has them now.
    pub fn birthdays(&self) -> Result<Vec<TutaEvent>> {
        let contacts = block_on(self.contact_client().contacts()).explained()?;
        Ok(birthday_events(
            &contacts,
            chrono::Utc::now().timestamp_millis(),
        ))
    }
}

#[cfg(test)]
#[path = "birthdays_tests.rs"]
mod tests;
