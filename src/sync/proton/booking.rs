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
//! `page_fields`): a new secret, its content (title, notes, place, and
//! whether each booking gets a Proton Meet link, which Proton makes as the
//! slot is booked) and each weekly slot signed with the address's key;
//! busy time in the calendars chosen (always its own) keeps visitors off,
//! and the notice chosen (none, two hours, not the same day, two days)
//! how soon they may book. Links are written as Proton writes them, the
//! secret in base64url with its padding (`createBookingLink`).
//!
//! A page is changed as Proton's app changes one (`PUT …/booking/{uid}`):
//! everything signed again with the secret it was made with (opened and
//! verified here) and its salt, in the calendar it's in. A page whose
//! secret can't be opened here can't be changed here.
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
/// The most calendars whose busy time keeps visitors off one page.
pub const MAX_CONFLICTS: usize = 25;
/// The longest description or place kept, in characters.
const MAX_TEXT: usize = 3_000;
/// How soon before a slot it may be booked (`MinimumNoticeMode`): none,
/// two hours, not the same day, or two days.
pub const NOTICE_MODES: [i64; 4] = [
    pbooking::notice::OFF,
    pbooking::notice::TWO_HOURS,
    pbooking::notice::NOT_SAME_DAY,
    pbooking::notice::TWO_DAYS,
];

/// A booking page of the account's.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BookingPage {
    /// Its BookingUID (Base64).
    pub uid: String,
    pub calendar: String,
    pub title: String,
    /// Its link, where its secret could be opened and verified; only such
    /// a page can be changed here.
    pub link: Option<String>,
    pub minutes: i64,
    pub description: String,
    pub location: String,
    /// How soon before a slot it may be booked (`NOTICE_MODES`).
    pub notice: i64,
    /// The calendars whose busy time keeps visitors off.
    pub conflicts: Vec<String>,
    /// Each booking gets a Proton Meet link.
    pub meet: bool,
}

/// A page to make, or what a page becomes: its weekly slots (start, end)
/// in `zone` (none, when changing one: it keeps its own).
#[derive(Clone, Debug, Default)]
pub struct NewBookingPage {
    pub title: String,
    pub description: String,
    pub location: String,
    pub zone: String,
    pub slots: Vec<(i64, i64)>,
    /// `NOTICE_MODES`; Proton's two hours where it isn't one.
    pub notice: i64,
    /// The calendars whose busy time keeps visitors off, besides the
    /// page's own.
    pub conflicts: Vec<String>,
    pub meet: bool,
    /// The calendar bookings go in; empty for the account's first own one
    /// it can write to. A page stays in the calendar it was made in.
    pub calendar: String,
}

/// One of the account's calendars, for a page.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BookingCalendar {
    pub id: String,
    pub name: String,
    /// A page's bookings can go in it: its own, and it may write to it.
    pub takes_bookings: bool,
}

/// A notice mode as Proton takes it.
fn notice_mode(mode: i64) -> Result<i64> {
    ensure!(
        NOTICE_MODES.contains(&mode),
        t!("sync-proton-booking-bad-notice")
    );
    Ok(mode)
}

/// The calendars whose busy time keeps a page's visitors off: its own
/// first, then each chosen once, all of them the account's (`known`).
pub fn conflict_ids(known: &[String], own: &str, chosen: &[String]) -> Result<Vec<String>> {
    let mut out = vec![own.to_owned()];
    for id in chosen {
        ensure!(
            known.iter().any(|k| k == id),
            t!("sync-proton-booking-not-your-calendar")
        );
        if !out.contains(id) {
            out.push(id.clone());
        }
    }
    ensure!(
        out.len() <= MAX_CONFLICTS,
        t!(
            "sync-proton-booking-too-many-calendars",
            most = MAX_CONFLICTS as i64
        )
    );
    Ok(out)
}

/// A page's slots as Proton lists them, to sign again: (start, end, zone,
/// weekly), at most `MAX_SLOTS`.
fn listed_slots(page: &Value) -> Vec<NewSlot> {
    page["Slots"]
        .as_array()
        .into_iter()
        .flatten()
        .take(MAX_SLOTS)
        .filter_map(|s| serde_json::from_value::<pbooking::Slot>(s.clone()).ok())
        .filter(|s| s.end_time > s.start_time && !s.timezone.is_empty() && s.timezone.len() <= 64)
        .map(|s| NewSlot {
            start: s.start_time,
            end: s.end_time,
            recurring: s.rrule.is_some(),
            timezone: s.timezone,
        })
        .collect()
}

/// Text kept from a page's content: control characters gone, bounded.
fn kept_text(text: &str, most: usize) -> String {
    text.chars()
        .filter(|c| !c.is_control() || *c == '\n')
        .take(most)
        .collect()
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
            let content = opened
                .as_ref()
                .and_then(|keys| {
                    let password = keys
                        .password(page["BookingKeySalt"].as_str()?, &calendar)
                        .ok()?;
                    let sealed = b64_decode(page["EncryptedContent"].as_str()?).ok()?;
                    let content =
                        pcrypto::decrypt_with_password(&sealed, password.as_bytes()).ok()?;
                    BookingContent::from_json(&content, spec::BOOKING_CONFERENCE_FLAG_KEY).ok()
                })
                .unwrap_or_default();
            let conflicts = page["ConflictCalendarIDs"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .filter(|c| sane_id(c))
                .take(MAX_CONFLICTS)
                .map(str::to_owned)
                .collect();
            out.push(BookingPage {
                link: opened.as_ref().map(link_of),
                title: kept_text(&content.summary, MAX_TITLE),
                description: kept_text(&content.description, MAX_TEXT),
                location: kept_text(&content.location, MAX_TEXT),
                meet: content.generate_conference,
                notice: page["MinimumNoticeMode"]
                    .as_i64()
                    .filter(|n| NOTICE_MODES.contains(n))
                    .unwrap_or(pbooking::notice::TWO_HOURS),
                conflicts,
                minutes: minutes(page),
                uid,
                calendar,
            });
        }
        Ok(out)
    }

    /// The account's calendars a page may take busy time from, Proton's
    /// holidays aside, each saying whether bookings can go in it.
    pub fn booking_calendars(&self) -> Result<Vec<BookingCalendar>> {
        Ok(self
            .calendars()?
            .into_iter()
            .filter(|c| sane_id(&c.id) && !c.holidays())
            .map(|c| BookingCalendar {
                takes_bookings: c.writable && c.owned,
                id: c.id,
                name: c.name,
            })
            .collect())
    }

    /// The fields Proton keeps of a page, signed with the calendar
    /// address's key: its content, slots, notice and busy calendars.
    fn page_body(
        &self,
        secret: &BookingKeys,
        salt: &str,
        calendar: &super::ProtonCalendar,
        new: &NewBookingPage,
        slots: &[NewSlot],
        known: &[String],
    ) -> Result<serde_json::Map<String, Value>> {
        ensure!(
            !slots.is_empty() && slots.len() <= MAX_SLOTS,
            t!("sync-booking-bad-page")
        );
        let notice = notice_mode(new.notice)?;
        let conflicts = conflict_ids(known, &calendar.id, &new.conflicts)?;
        let keys = self.calendar_keys(calendar)?;
        let signer = keys.address.first().explained()?;
        let content = BookingContent {
            summary: kept_text(&new.title, MAX_TITLE),
            description: kept_text(&new.description, MAX_TEXT),
            location: kept_text(&new.location, MAX_TEXT),
            generate_conference: new.meet,
        };
        let mut fields = pbooking::page_fields(
            secret,
            salt,
            &calendar.id,
            &content,
            spec::BOOKING_CONFERENCE_FLAG_KEY,
            slots,
            &keys.calendar.public_key(),
            signer,
            super::drive::SIG_CONTEXT_NOTATION,
        )
        .explained()?;
        fields.insert("MinimumNoticeMode".into(), json!(notice));
        fields.insert("ConflictCalendarIDs".into(), json!(conflicts));
        Ok(fields)
    }

    /// Makes a booking page in the calendar chosen, else the account's
    /// first calendar of its own that it can write to.
    pub fn create_booking_page(&self, new: &NewBookingPage) -> Result<BookingPage> {
        let calendars = self.calendars()?;
        let calendar = calendars
            .iter()
            .filter(|c| c.writable && c.owned)
            .find(|c| new.calendar.is_empty() || c.id == new.calendar)
            .cloned()
            .context(t!("sync-proton-booking-no-calendar"))?;
        let known: Vec<String> = calendars.iter().map(|c| c.id.clone()).collect();
        let secret = BookingKeys::generate();
        let salt = b64(random_bytes(SALT_OCTETS));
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
        let mut fields = self.page_body(&secret, &salt, &calendar, new, &slots, &known)?;
        fields.insert("CalendarID".into(), json!(calendar.id));
        fields.insert("BookingUID".into(), json!(secret.uid_b64()));
        fields.insert("BookingKeySalt".into(), json!(salt));
        let conflicts = fields["ConflictCalendarIDs"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect();
        self.pim(
            reqwest::Method::POST,
            "/calendar/v1/booking",
            &[],
            Some(&Value::Object(fields)),
        )?;
        Ok(BookingPage {
            uid: secret.uid_b64(),
            calendar: calendar.id,
            title: kept_text(&new.title, MAX_TITLE),
            link: Some(link_of(&secret)),
            minutes: new.slots.first().map_or(0, |(s, e)| (e - s) / 60),
            description: kept_text(&new.description, MAX_TEXT),
            location: kept_text(&new.location, MAX_TEXT),
            notice: new.notice,
            conflicts,
            meet: new.meet,
        })
    }

    /// Changes booking page `uid`: its title, notes, place, Meet link,
    /// notice and busy calendars, and its slots where `new` has any (else
    /// it keeps its own). Signed again with its own secret, which must
    /// open and verify here.
    pub fn update_booking_page(&self, uid: &str, new: &NewBookingPage) -> Result<BookingPage> {
        use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
        ensure!(sane_id(uid), t!("sync-proton-calendar-not-a-proton-id"));
        let v = self.pim_get("/calendar/v1/booking", &[])?;
        let page = listed(&v)
            .into_iter()
            .find(|p| p["BookingUID"].as_str() == Some(uid))
            .cloned()
            .context(t!("sync-proton-booking-page-gone"))?;
        let calendars = self.calendars()?;
        let calendar = calendars
            .iter()
            .find(|c| page["CalendarID"].as_str() == Some(c.id.as_str()))
            .cloned()
            .context(t!("sync-proton-booking-no-calendar"))?;
        let salt = text(&page["BookingKeySalt"]);
        ensure!(
            !salt.is_empty() && salt.len() <= MAX_ID,
            t!("sync-proton-booking-cant-open")
        );
        let ring = self.ctx.keyring(&calendar.address).explained()?;
        let sealed = b64_decode(page["EncryptedSecret"].as_str().unwrap_or_default())
            .map_err(|_| anyhow::anyhow!(t!("sync-proton-booking-cant-open")))?;
        let required = context::booking_secret(&calendar.id);
        let secret = ring
            .decrypt_and_verify(
                &sealed,
                &ring.public_keys(),
                Some((super::drive::SIG_CONTEXT_NOTATION, required.as_str())),
            )
            .map(|s| BookingKeys::from_secret(&s))
            .ok()
            .filter(|k| k.uid_b64() == uid)
            .context(t!("sync-proton-booking-cant-open"))?;
        let slots: Vec<NewSlot> = if new.slots.is_empty() {
            listed_slots(&page)
        } else {
            new.slots
                .iter()
                .map(|&(start, end)| NewSlot {
                    start,
                    end,
                    timezone: new.zone.clone(),
                    recurring: true,
                })
                .collect()
        };
        let known: Vec<String> = calendars.iter().map(|c| c.id.clone()).collect();
        let fields = self.page_body(&secret, &salt, &calendar, new, &slots, &known)?;
        let conflicts = fields["ConflictCalendarIDs"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect();
        self.pim(
            reqwest::Method::PUT,
            &format!(
                "/calendar/v1/booking/{}",
                utf8_percent_encode(uid, NON_ALPHANUMERIC)
            ),
            &[],
            Some(&Value::Object(fields)),
        )?;
        Ok(BookingPage {
            uid: uid.to_owned(),
            calendar: calendar.id,
            title: kept_text(&new.title, MAX_TITLE),
            link: Some(link_of(&secret)),
            minutes: slots.first().map_or(0, |s| (s.end - s.start) / 60),
            description: kept_text(&new.description, MAX_TEXT),
            location: kept_text(&new.location, MAX_TEXT),
            notice: new.notice,
            conflicts,
            meet: new.meet,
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
    fn busy_calendars_are_the_pages_own_and_those_chosen() {
        let known = ["c1".to_owned(), "c2".to_owned(), "c3".to_owned()];
        assert_eq!(
            conflict_ids(&known, "c1", &["c3".into(), "c1".into(), "c3".into()]).unwrap(),
            ["c1", "c3"]
        );
        assert_eq!(conflict_ids(&known, "c2", &[]).unwrap(), ["c2"]);
        assert!(conflict_ids(&known, "c1", &["someone-elses".into()]).is_err());
        let many: Vec<String> = (0..=MAX_CONFLICTS).map(|i| format!("k{i}")).collect();
        assert!(conflict_ids(&many, "k0", &many).is_err());
    }

    #[test]
    fn notice_is_one_of_protons() {
        for mode in NOTICE_MODES {
            assert_eq!(notice_mode(mode).unwrap(), mode);
        }
        assert!(notice_mode(7).is_err());
        assert!(notice_mode(-1).is_err());
    }

    /// The content says whether each booking gets a Proton Meet link, as
    /// the last of its sorted keys.
    #[test]
    fn the_meet_flag_is_written_and_read() {
        let content = BookingContent {
            summary: "Chat".into(),
            generate_conference: true,
            ..Default::default()
        };
        let json = content.to_json(spec::BOOKING_CONFERENCE_FLAG_KEY);
        assert!(json.ends_with(",\"withProtonMeetLink\":true}"), "{json}");
        let read =
            BookingContent::from_json(json.as_bytes(), spec::BOOKING_CONFERENCE_FLAG_KEY).unwrap();
        assert!(read.generate_conference);
    }

    /// A page's slots are signed again as they are, at most `MAX_SLOTS`.
    #[test]
    fn listed_slots_are_kept_for_signing_again() {
        let page = json!({"Slots": [
            {"ID": "s1", "StartTime": 1000, "EndTime": 2800, "Timezone": "Europe/Zurich", "RRule": "FREQ=WEEKLY"},
            {"StartTime": 5000, "EndTime": 4000, "Timezone": "UTC"},
            {"StartTime": 6000, "EndTime": 7800, "Timezone": "UTC", "RRule": null},
        ]});
        let slots = listed_slots(&page);
        assert_eq!(slots.len(), 2);
        assert!(slots[0].recurring && slots[0].timezone == "Europe/Zurich");
        assert!(!slots[1].recurring);
        assert_eq!(kept_text("a\u{7}b\nc", 10), "ab\nc");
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
