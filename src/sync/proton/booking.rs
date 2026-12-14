//! Proton Calendar's booking pages, over the account's session: listed
//! with their links and titles, made, and deleted.
//!
//! A page's link carries its secret in the fragment (`<origin>/bookings#
//! <secret>`), which Proton never sees: the owner's copy of the secret is
//! kept at Proton encrypted to the calendar's address key and signed with
//! the context `bookings.secret.<calendarID>`. It is opened here with that
//! signature checked, so Proton can't hand over a link to someone else's
//! page; a secret that doesn't verify leaves the page without a link. The
//! title is in the page's content, encrypted with a password derived from
//! the secret and the page's salt.
//!
//! A page made here is as Proton's web app makes one (the library's
//! `page_fields`): a new secret, its content (title, notes, place; no
//! Proton Meet link) and each weekly slot signed with the address's key,
//! busy time in its own calendar keeping visitors off, and bookings no
//! sooner than two hours ahead. Links are written as Proton writes them,
//! the secret in base64url with its padding (`createBookingLink`).
use super::{Explained, Session, spec};
use anyhow::{Context, Result, ensure};
use protected_email_bridge::calendar::booking::{
    self as pbooking, BookingContent, BookingKeys, NewSlot,
};
use protected_email_bridge::calendar::context;
use protected_email_bridge::crypto as pcrypto;
use protected_email_bridge::util::{b64, b64_decode, random_bytes};
use serde_json::{Value, json};

/// Most pages read.
const MAX_PAGES: usize = 100;
/// Most slots a page made here offers in its week.
pub const MAX_SLOTS: usize = 200;
/// Longest a title kept, in characters.
const MAX_TITLE: usize = 200;
/// Longest a page's UID or calendar id taken (Base64 of 32 bytes is 44).
const MAX_ID: usize = 128;
/// Octets of a page's salt (`BOOKING_SALT_OCTETS`).
const SALT_OCTETS: usize = 32;

/// A booking page of the account's.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BookingPage {
    /// Its BookingUID (Base64).
    pub uid: String,
    pub calendar: String,
    pub title: String,
    /// Its link, where its secret could be opened and verified.
    pub link: Option<String>,
    pub minutes: i64,
}

/// A page to make: its weekly slots (start, end) in `zone`.
#[derive(Clone, Debug, Default)]
pub struct NewBookingPage {
    pub title: String,
    pub description: String,
    pub location: String,
    pub zone: String,
    pub slots: Vec<(i64, i64)>,
}

fn text(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_owned()
}

/// The link to the page `keys` opens, as Proton writes it.
fn link_of(keys: &BookingKeys) -> String {
    use base64::Engine as _;
    format!(
        "{}/bookings#{}",
        spec::BOOKING_PAGE_BASE_URL,
        base64::engine::general_purpose::URL_SAFE.encode(&*keys.secret)
    )
}

/// The pages in Proton's answer: an array of them under whichever key
/// holds objects with a `BookingUID`.
fn listed(v: &Value) -> Vec<&Value> {
    let Some(map) = v.as_object() else {
        return Vec::new();
    };
    map.values()
        .filter_map(Value::as_array)
        .find(|a| a.iter().any(|p| p.get("BookingUID").is_some()))
        .map(|a| a.iter().take(MAX_PAGES).collect())
        .unwrap_or_default()
}

/// A page's length: its first slot's, in minutes.
fn minutes(page: &Value) -> i64 {
    if let Some(d) = page["Duration"].as_i64() {
        return d / 60;
    }
    page["Slots"]
        .as_array()
        .and_then(|s| s.first())
        .map(|s| (s["EndTime"].as_i64().unwrap_or(0) - s["StartTime"].as_i64().unwrap_or(0)) / 60)
        .unwrap_or_default()
        .max(0)
}

fn sane_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= MAX_ID
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '/' | '=' | '-' | '_'))
}

impl Session {
    /// The account's booking pages.
    pub fn booking_pages(&self) -> Result<Vec<BookingPage>> {
        let v = self.pim_get("/calendar/v1/booking", &[])?;
        let calendars = self.calendars()?;
        let mut out = Vec::new();
        for page in listed(&v) {
            let uid = text(&page["BookingUID"]);
            let calendar = text(&page["CalendarID"]);
            if !sane_id(&uid) || !sane_id(&calendar) {
                continue;
            }
            let opened = calendars
                .iter()
                .find(|c| c.id == calendar)
                .and_then(|c| self.ctx.keyring(&c.address).ok())
                .and_then(|ring| {
                    let sealed = b64_decode(page["EncryptedSecret"].as_str()?).ok()?;
                    let required = context::booking_secret(&calendar);
                    ring.decrypt_and_verify(
                        &sealed,
                        &ring.public_keys(),
                        Some((super::drive::SIG_CONTEXT_NOTATION, required.as_str())),
                    )
                    .ok()
                })
                .map(|secret| BookingKeys::from_secret(&secret))
                // The secret is this page's only if it derives its UID.
                .filter(|keys| keys.uid_b64() == uid);
            let title = opened
                .as_ref()
                .and_then(|keys| {
                    let password = keys
                        .password(page["BookingKeySalt"].as_str()?, &calendar)
                        .ok()?;
                    let sealed = b64_decode(page["EncryptedContent"].as_str()?).ok()?;
                    let content =
                        pcrypto::decrypt_with_password(&sealed, password.as_bytes()).ok()?;
                    let v: Value = serde_json::from_slice(&content).ok()?;
                    Some(text(&v["summary"]))
                })
                .unwrap_or_default()
                .chars()
                .take(MAX_TITLE)
                .collect();
            out.push(BookingPage {
                link: opened.as_ref().map(link_of),
                uid,
                calendar,
                title,
                minutes: minutes(page),
            });
        }
        Ok(out)
    }

    /// Makes a booking page in the account's first calendar of its own
    /// that it can write to.
    pub fn create_booking_page(&self, new: &NewBookingPage) -> Result<BookingPage> {
        ensure!(
            !new.slots.is_empty() && new.slots.len() <= MAX_SLOTS,
            t!("sync-booking-bad-page")
        );
        let calendar = self
            .calendars()?
            .into_iter()
            .find(|c| c.writable && c.owned)
            .context(t!("sync-proton-booking-no-calendar"))?;
        let keys = self.calendar_keys(&calendar)?;
        let signer = keys.address.first().explained()?;
        let secret = BookingKeys::generate();
        let salt = b64(random_bytes(SALT_OCTETS));
        let content = BookingContent {
            summary: new.title.clone(),
            description: new.description.clone(),
            location: new.location.clone(),
            generate_conference: false,
        };
        let slots: Vec<NewSlot> = new
            .slots
            .iter()
            .map(|&(start, end)| NewSlot {
                start,
                end,
                timezone: new.zone.clone(),
                recurring: true,
            })
            .collect();
        let mut fields = pbooking::page_fields(
            &secret,
            &salt,
            &calendar.id,
            &content,
            spec::BOOKING_CONFERENCE_FLAG_KEY,
            &slots,
            &keys.calendar.public_key(),
            signer,
            super::drive::SIG_CONTEXT_NOTATION,
        )
        .explained()?;
        fields.insert("CalendarID".into(), json!(calendar.id));
        fields.insert("BookingUID".into(), json!(secret.uid_b64()));
        fields.insert("BookingKeySalt".into(), json!(salt));
        fields.insert(
            "MinimumNoticeMode".into(),
            json!(pbooking::notice::TWO_HOURS),
        );
        fields.insert("ConflictCalendarIDs".into(), json!([calendar.id]));
        self.pim(
            reqwest::Method::POST,
            "/calendar/v1/booking",
            &[],
            Some(&Value::Object(fields)),
        )?;
        Ok(BookingPage {
            uid: secret.uid_b64(),
            calendar: calendar.id,
            title: new.title.clone(),
            link: Some(link_of(&secret)),
            minutes: new.slots.first().map_or(0, |(s, e)| (e - s) / 60),
        })
    }

    /// Deletes booking page `uid`; bookings already made stay.
    pub fn delete_booking_page(&self, uid: &str) -> Result<()> {
        use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
        ensure!(sane_id(uid), t!("sync-proton-calendar-not-a-proton-id"));
        self.pim(
            reqwest::Method::DELETE,
            &format!(
                "/calendar/v1/booking/{}",
                utf8_percent_encode(uid, NON_ALPHANUMERIC)
            ),
            &[],
            None,
        )
        .map(drop)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn pages_are_found_under_whatever_key_lists_them() {
        let v = json!({"Code": 1000, "Total": 1, "BookingPages": [
            {"BookingUID": "abc=", "CalendarID": "c1", "Slots": [{"StartTime": 0, "EndTime": 1800}]}
        ]});
        let pages = listed(&v);
        assert_eq!(pages.len(), 1);
        assert_eq!(minutes(pages[0]), 30);
        assert!(listed(&json!({"Code": 1000})).is_empty());
    }

    #[test]
    fn ids_in_paths_are_base64_only() {
        assert!(sane_id("a+b/c="));
        assert!(!sane_id("../x"));
        assert!(!sane_id(""));
    }

    #[test]
    fn links_carry_the_secret_padded_as_proton_writes_it() {
        let keys = BookingKeys::from_secret(&[7u8; 32]);
        let link = link_of(&keys);
        let (base, secret) = link.split_once('#').unwrap();
        assert_eq!(base, "https://calendar.proton.me/bookings");
        assert_eq!(secret.len(), 44);
        assert!(secret.ends_with('='));
    }
}
