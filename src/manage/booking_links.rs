//! Booking links: pages where people book a time with you themselves, kept
//! where they live and listed here to share.
//!
//! - **Cal.com** (or a server of its own): its event types, listed, made,
//!   hidden and shown, and deleted with an API key (`sync/booking.rs`).
//! - **Nextcloud Appointments**: the Calendar app's appointments, listed,
//!   made (open in your working hours, in the calendar chosen) and
//!   deleted, with a user name and app password.
//! - **Proton**: Proton Calendar's booking pages, through a Proton account
//!   signed in here (`sync/proton/booking.rs`): listed with their links,
//!   made (a week of slots in your working hours, repeating weekly; the
//!   notice asked, the calendars whose busy time keeps visitors off, and
//!   whether each booking gets a Proton Meet link), changed, and deleted.
//! - **Links kept by hand**, for any other calendar (a CalDAV server, a
//!   Pinal account): neither CalDAV nor Pinal has booking pages, so a page
//!   made elsewhere is kept here by its address, to share like the rest.
//!
//! Services are kept in the `booking_services` preference, each with its
//! pages as last listed (what the composer offers to insert); their keys
//! and passwords are in the system keychain (`booking:<id>`), never here.
use super::*;
use crate::sync::booking::{self as remote, CalCom, NewPage, Nextcloud, Weekly};
use serde::{Deserialize, Serialize};

/// Preference holding the services and their pages.
pub const PREFERENCE: &str = "booking_services";
/// Most services, and most links kept by hand in one.
pub const MOST_SERVICES: usize = 20;
pub const MOST_KEPT: usize = 50;
/// Longest a title kept, in characters, and a link.
const MOST_TITLE: usize = 160;
const MOST_URL: usize = 2048;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BookingKind {
    #[default]
    CalCom,
    Nextcloud,
    Proton,
    /// Links kept by hand (a CalDAV or Pinal calendar's, or any).
    Kept,
}

impl BookingKind {
    pub const ALL: [Self; 4] = [Self::CalCom, Self::Nextcloud, Self::Proton, Self::Kept];

    pub fn label(self) -> &'static str {
        match self {
            Self::CalCom => "Cal.com",
            Self::Nextcloud => "Nextcloud",
            Self::Proton => "Proton",
            Self::Kept => t!("meetings-booking-kept"),
        }
    }
    /// Whether it signs in with a key or password kept in the keychain.
    pub fn has_secret(self) -> bool {
        matches!(self, Self::CalCom | Self::Nextcloud)
    }
    /// Whether a page can be hidden from visitors and shown again.
    pub fn hides_pages(self) -> bool {
        matches!(self, Self::CalCom | Self::Kept)
    }
    /// Whether a page made can be changed here: its notice, busy
    /// calendars and Proton Meet link.
    pub fn edits_pages(self) -> bool {
        matches!(self, Self::Proton)
    }
}

/// A booking page.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookingLink {
    /// The service's id for it (a kept link's own).
    pub id: String,
    pub title: String,
    /// Where people book; empty where it couldn't be read.
    pub url: String,
    #[serde(default)]
    pub minutes: i64,
    #[serde(default)]
    pub hidden: bool,
    /// Proton: how soon before a slot it may be booked
    /// (`proton::booking::NOTICE_MODES`).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub notice: i64,
    /// Proton: the calendars whose busy time keeps visitors off (ids).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub conflicts: Vec<String>,
    /// Proton: each booking gets a Proton Meet link.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub meet: bool,
    /// Proton: the calendar its bookings go in (id).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub calendar: String,
    /// Proton: what the page says.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub location: String,
}

fn is_zero(n: &i64) -> bool {
    *n == 0
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookingService {
    pub id: String,
    pub kind: BookingKind,
    /// Cal.com's API, Nextcloud's server; empty for Cal.com's own.
    #[serde(default)]
    pub server: String,
    /// Cal.com's site pages are at (empty: `cal.com`).
    #[serde(default)]
    pub site: String,
    /// Nextcloud's user name; Cal.com's, as it says.
    #[serde(default)]
    pub user: String,
    /// Proton: the Picacho account whose pages these are.
    #[serde(default)]
    pub proton_account: String,
    /// Nextcloud: the calendar (its URI) appointments go to.
    #[serde(default)]
    pub calendar: String,
    #[serde(default)]
    pub links: Vec<BookingLink>,
}

impl BookingService {
    fn secret_id(&self) -> String {
        format!("booking:{}", self.id)
    }

    /// Its name in lists: the service, and whose.
    pub fn name(&self) -> String {
        let who = match self.kind {
            BookingKind::Kept => String::new(),
            _ if !self.user.is_empty() => self.user.clone(),
            _ => url::Url::parse(&self.server)
                .ok()
                .and_then(|u| u.host_str().map(str::to_owned))
                .unwrap_or_default(),
        };
        if who.is_empty() {
            self.kind.label().to_owned()
        } else {
            format!("{} ({who})", self.kind.label())
        }
    }

    fn link_of(&self, page: remote::Page) -> BookingLink {
        let url = match self.kind {
            BookingKind::CalCom => {
                let site = if self.site.trim().is_empty() {
                    remote::CALCOM_SITE
                } else {
                    self.site.trim().trim_end_matches('/')
                };
                format!("{site}/{}/{}", self.user, page.slug)
            }
            BookingKind::Nextcloud => Nextcloud::page_url(&self.server, &page.slug),
            BookingKind::Proton | BookingKind::Kept => String::new(),
        };
        BookingLink {
            id: page.id,
            title: page.title,
            url,
            minutes: page.minutes,
            hidden: page.hidden,
            ..Default::default()
        }
    }
}

/// A page to make: for a kept link, its address too; for Proton, its
/// notice, the calendars whose busy time keeps visitors off (its own
/// always), and whether each booking gets a Proton Meet link.
#[derive(Clone, Debug, Default)]
pub struct NewLink {
    pub title: String,
    pub minutes: i64,
    pub description: String,
    pub location: String,
    pub url: String,
    pub notice: i64,
    pub conflicts: Vec<String>,
    pub meet: bool,
    /// Proton: the calendar bookings go in (empty: the account's first of
    /// its own); a page keeps its calendar when changed.
    pub calendar: String,
}

/// A Proton page as a link to keep.
fn proton_link(p: crate::sync::proton::booking::BookingPage) -> BookingLink {
    BookingLink {
        id: p.uid,
        title: if p.title.is_empty() {
            t!("meetings-booking-untitled").to_owned()
        } else {
            p.title
        },
        url: p.link.unwrap_or_default(),
        minutes: p.minutes,
        hidden: false,
        notice: p.notice,
        conflicts: p.conflicts,
        meet: p.meet,
        calendar: p.calendar,
        description: p.description,
        location: p.location,
    }
}

/// A link's address as kept: http(s), one line, bounded.
fn link_address(url: &str) -> Result<String> {
    let url = url.trim();
    let parsed = url::Url::parse(url).with_context(|| t!("meetings-booking-bad-link"))?;
    ensure!(
        matches!(parsed.scheme(), "https" | "http")
            && parsed.host_str().is_some()
            && url.len() <= MOST_URL,
        t!("meetings-booking-bad-link")
    );
    Ok(parsed.to_string())
}

fn one_line(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(MOST_TITLE)
        .collect()
}

/// A week of slots `length` long in `weekly`'s open hours, from the day
/// after `now`'s: a page repeating weekly offers them every week.
pub fn weekly_slots(weekly: &Weekly, length: i64, now: i64) -> Vec<(i64, i64)> {
    use super::scheduling::{at_minutes, date_of, here};
    use chrono::Datelike;
    let length = length.max(5 * 60);
    let first = date_of(now, here());
    let mut out = Vec::new();
    for offset in 1..=7 {
        let day = first + chrono::Days::new(offset);
        let Some((from, until)) = weekly.days[day.weekday().num_days_from_monday() as usize] else {
            continue;
        };
        let (mut start, end) = (
            at_minutes(day, from, here()),
            at_minutes(day, until, here()),
        );
        while start + length <= end && out.len() < crate::sync::proton::booking::MAX_SLOTS {
            out.push((start, start + length));
            start += length;
        }
    }
    out
}

/// Every shown link of `services`, with the service's name, for sharing.
pub fn shareable(services: &[BookingService]) -> Vec<(String, BookingLink)> {
    services
        .iter()
        .flat_map(|s| {
            s.links
                .iter()
                .filter(|l| !l.hidden && !l.url.is_empty())
                .map(|l| (s.name(), l.clone()))
        })
        .collect()
}

/// The services as kept in `store`.
pub fn kept(store: &Store) -> Vec<BookingService> {
    store
        .preference(PREFERENCE)
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

/// Process-wide: one change of the services at a time.
static SERVICES: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// What talks to a service.
enum Api<'a> {
    CalCom(CalCom),
    Nextcloud(Nextcloud),
    Proton(&'a Backend, String),
    Kept,
}

impl Backend {
    pub fn booking_services(&self) -> Vec<BookingService> {
        kept(&self.store)
    }

    fn save_booking_services(&self, services: &[BookingService]) -> Result<()> {
        self.store
            .set_preference(PREFERENCE, &serde_json::to_string(services)?)
    }

    fn change_booking_service<T>(
        &self,
        id: &str,
        f: impl FnOnce(&mut BookingService) -> Result<T>,
    ) -> Result<T> {
        let _held = SERVICES.lock().unwrap_or_else(|e| e.into_inner());
        let mut services = self.booking_services();
        let s = services
            .iter_mut()
            .find(|s| s.id == id)
            .with_context(|| t!("meetings-booking-service-gone"))?;
        let out = f(s)?;
        self.save_booking_services(&services)?;
        Ok(out)
    }

    fn booking_service(&self, id: &str) -> Result<BookingService> {
        self.booking_services()
            .into_iter()
            .find(|s| s.id == id)
            .with_context(|| t!("meetings-booking-service-gone"))
    }

    fn booking_api(&self, s: &BookingService, secret: &str) -> Result<Api<'_>> {
        let tls = || -> Result<crate::sync::trust::Tls> { self.usual_tls() };
        Ok(match s.kind {
            BookingKind::CalCom => Api::CalCom(CalCom::new(&s.server, secret, tls()?)?),
            BookingKind::Nextcloud => {
                Api::Nextcloud(Nextcloud::new(&s.server, &s.user, secret, tls()?)?)
            }
            BookingKind::Proton => Api::Proton(self, s.proton_account.clone()),
            BookingKind::Kept => Api::Kept,
        })
    }

    fn booking_secret(s: &BookingService) -> Result<String> {
        if !s.kind.has_secret() {
            return Ok(String::new());
        }
        store::read_secret_text(&s.secret_id())?
            .with_context(|| t!("meetings-booking-sign-in-again"))
    }

    /// Adds a service, checking its sign-in first by listing its pages.
    /// `secret`: Cal.com's API key, Nextcloud's app password.
    pub fn add_booking_service(
        &self,
        mut service: BookingService,
        secret: &str,
    ) -> Result<BookingService> {
        ensure!(
            self.booking_services().len() < MOST_SERVICES,
            t!("meetings-booking-too-many-services", most = MOST_SERVICES)
        );
        service.id = uuid::Uuid::new_v4().simple().to_string();
        service.links.clear();
        match service.kind {
            BookingKind::CalCom => {
                service.server = remote::server_url(&service.server, remote::CALCOM_API)?;
                if !service.site.trim().is_empty() {
                    service.site = remote::server_url(&service.site, remote::CALCOM_SITE)?;
                }
            }
            BookingKind::Nextcloud => {
                service.server = remote::server_url(&service.server, "")?;
                service.user = service.user.trim().to_owned();
            }
            BookingKind::Proton => {
                ensure!(
                    self.store
                        .accounts()?
                        .iter()
                        .any(|a| a.id == service.proton_account && a.provider == Provider::Proton),
                    t!("meetings-booking-needs-proton")
                );
            }
            BookingKind::Kept => {}
        }
        service.links = self.list_booking_links(&mut service, secret)?;
        if service.kind.has_secret() {
            store::write_secret_text(&service.secret_id(), secret.trim())?;
        }
        let _held = SERVICES.lock().unwrap_or_else(|e| e.into_inner());
        let mut services = self.booking_services();
        services.push(service.clone());
        self.save_booking_services(&services)?;
        Ok(service)
    }

    /// Forgets a service and its key; its pages stay where they are.
    pub fn remove_booking_service(&self, id: &str) -> Result<()> {
        let _held = SERVICES.lock().unwrap_or_else(|e| e.into_inner());
        let mut services = self.booking_services();
        if let Some(s) = services.iter().find(|s| s.id == id)
            && s.kind.has_secret()
        {
            let _ = store::delete_secret(&s.secret_id());
        }
        services.retain(|s| s.id != id);
        self.save_booking_services(&services)
    }

    /// The service's pages as it lists them now (a kept list's as kept);
    /// Cal.com's user name learned on the way.
    fn list_booking_links(&self, s: &mut BookingService, secret: &str) -> Result<Vec<BookingLink>> {
        Ok(match self.booking_api(s, secret)? {
            Api::CalCom(c) => {
                s.user = c.username()?;
                c.pages()?.into_iter().map(|p| s.link_of(p)).collect()
            }
            Api::Nextcloud(n) => n.pages()?.into_iter().map(|p| s.link_of(p)).collect(),
            Api::Proton(b, account) => b
                .with_proton_account(&account, |session| session.booking_pages())?
                .into_iter()
                .map(proton_link)
                .collect(),
            Api::Kept => s.links.clone(),
        })
    }

    /// Reads a service's pages again, and keeps them.
    pub fn refresh_booking_links(&self, id: &str) -> Result<Vec<BookingLink>> {
        let mut s = self.booking_service(id)?;
        let secret = Self::booking_secret(&s)?;
        let links = self.list_booking_links(&mut s, &secret)?;
        self.change_booking_service(id, |kept| {
            kept.user = s.user.clone();
            kept.links = links.clone();
            Ok(())
        })?;
        Ok(links)
    }

    /// Makes a page at the service (a kept link: keeps it), and keeps it.
    pub fn create_booking_link(&self, id: &str, new: NewLink) -> Result<BookingLink> {
        let s = self.booking_service(id)?;
        let secret = Self::booking_secret(&s)?;
        self.create_booking_link_with(&s, &secret, new)
    }

    fn create_booking_link_with(
        &self,
        s: &BookingService,
        secret: &str,
        new: NewLink,
    ) -> Result<BookingLink> {
        let title = one_line(&new.title);
        ensure!(!title.is_empty(), t!("meetings-booking-needs-title"));
        let minutes = new.minutes.clamp(5, 12 * 60);
        let page = NewPage {
            title: title.clone(),
            minutes,
            description: new.description.trim().to_owned(),
            location: one_line(&new.location),
        };
        let made = match self.booking_api(s, secret)? {
            Api::CalCom(c) => s.link_of(c.create(&page)?),
            Api::Nextcloud(n) => s.link_of(n.create(&page, &s.calendar, &self.weekly_hours())?),
            Api::Proton(b, account) => {
                let now = chrono::Utc::now().timestamp();
                let page = crate::sync::proton::booking::NewBookingPage {
                    title: title.clone(),
                    description: page.description.clone(),
                    location: page.location.clone(),
                    zone: calendar::local_zone().unwrap_or_else(|| "UTC".into()),
                    slots: weekly_slots(&self.weekly_hours(), minutes * 60, now),
                    notice: new.notice,
                    conflicts: new.conflicts.clone(),
                    meet: new.meet,
                    calendar: new.calendar.clone(),
                };
                ensure!(!page.slots.is_empty(), t!("meetings-booking-no-hours"));
                proton_link(b.with_proton_account(&account, |s| s.create_booking_page(&page))?)
            }
            Api::Kept => {
                ensure!(
                    s.links.len() < MOST_KEPT,
                    t!("meetings-booking-too-many-links", most = MOST_KEPT)
                );
                BookingLink {
                    id: uuid::Uuid::new_v4().simple().to_string(),
                    title,
                    url: link_address(&new.url)?,
                    minutes,
                    hidden: false,
                    ..Default::default()
                }
            }
        };
        self.change_booking_service(&s.id, |kept| {
            kept.links.retain(|l| l.id != made.id);
            kept.links.push(made.clone());
            Ok(())
        })?;
        Ok(made)
    }

    /// Changes a page made at the service (Proton's): its title, notes,
    /// place, length, notice, busy calendars and Proton Meet link. Its
    /// slots are made again from the working hours only where its length
    /// changed; it stays in its calendar.
    pub fn update_booking_link(&self, id: &str, link: &str, new: NewLink) -> Result<BookingLink> {
        let s = self.booking_service(id)?;
        ensure!(s.kind.edits_pages(), t!("meetings-booking-cant-change"));
        let kept = s
            .links
            .iter()
            .find(|l| l.id == link)
            .cloned()
            .with_context(|| t!("meetings-booking-page-gone"))?;
        let title = one_line(&new.title);
        ensure!(!title.is_empty(), t!("meetings-booking-needs-title"));
        let minutes = new.minutes.clamp(5, 12 * 60);
        let account = s.proton_account.clone();
        let slots = if minutes == kept.minutes {
            Vec::new()
        } else {
            let slots = weekly_slots(
                &self.weekly_hours(),
                minutes * 60,
                chrono::Utc::now().timestamp(),
            );
            ensure!(!slots.is_empty(), t!("meetings-booking-no-hours"));
            slots
        };
        let page = crate::sync::proton::booking::NewBookingPage {
            title,
            description: new.description.trim().to_owned(),
            location: one_line(&new.location),
            zone: calendar::local_zone().unwrap_or_else(|| "UTC".into()),
            slots,
            notice: new.notice,
            conflicts: new.conflicts,
            meet: new.meet,
            calendar: String::new(),
        };
        let changed =
            proton_link(self.with_proton_account(&account, |session| {
                session.update_booking_page(link, &page)
            })?);
        self.change_booking_service(id, |s| {
            for l in s.links.iter_mut().filter(|l| l.id == changed.id) {
                *l = changed.clone();
            }
            Ok(())
        })?;
        Ok(changed)
    }

    /// The calendars a service's pages may take busy time from, and those
    /// bookings may go in: a Proton account's; none for the others.
    pub fn booking_calendars(
        &self,
        id: &str,
    ) -> Result<Vec<crate::sync::proton::booking::BookingCalendar>> {
        let s = self.booking_service(id)?;
        if s.kind != BookingKind::Proton {
            return Ok(Vec::new());
        }
        self.with_proton_account(&s.proton_account, |session| session.booking_calendars())
    }

    /// Hides a page from visitors, or shows it again.
    pub fn set_booking_link_hidden(&self, id: &str, link: &str, hidden: bool) -> Result<()> {
        let s = self.booking_service(id)?;
        ensure!(s.kind.hides_pages(), t!("meetings-booking-cant-hide"));
        if let Api::CalCom(c) = self.booking_api(&s, &Self::booking_secret(&s)?)? {
            c.set_hidden(link, hidden)?;
        }
        self.change_booking_service(id, |kept| {
            for l in kept.links.iter_mut().filter(|l| l.id == link) {
                l.hidden = hidden;
            }
            Ok(())
        })
    }

    /// Deletes a page at its service (a kept link: forgets it).
    pub fn delete_booking_link(&self, id: &str, link: &str) -> Result<()> {
        let s = self.booking_service(id)?;
        match self.booking_api(&s, &Self::booking_secret(&s)?)? {
            Api::CalCom(c) => c.delete(link)?,
            Api::Nextcloud(n) => n.delete(link)?,
            Api::Proton(b, account) => {
                b.with_proton_account(&account, |session| session.delete_booking_page(link))?
            }
            Api::Kept => {}
        }
        self.change_booking_service(id, |kept| {
            kept.links.retain(|l| l.id != link);
            Ok(())
        })
    }

    /// The working hours as a week of open hours, in this computer's zone.
    fn weekly_hours(&self) -> Weekly {
        let hours = self.work_hours();
        let mut days = [None; 7];
        for (open, day) in hours.days.iter().zip(days.iter_mut()) {
            if *open {
                *day = Some((hours.from, hours.until));
            }
        }
        Weekly {
            zone: calendar::local_zone().unwrap_or_else(|| "UTC".into()),
            days,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn backend() -> Backend {
        let path = crate::sys::temp_dir().join(format!("picacho-booking-{}", uuid::Uuid::new_v4()));
        let keys = std::sync::Arc::new(crate::manage::vault::MemoryKeys::default());
        Backend::new(std::sync::Arc::new(
            Store::open_with_keys(&path, keys).expect("a store"),
        ))
    }

    #[test]
    fn links_kept_by_hand_are_added_hidden_and_forgotten() -> Result<()> {
        let b = backend();
        let s = b.add_booking_service(
            BookingService {
                kind: BookingKind::Kept,
                ..Default::default()
            },
            "",
        )?;
        let made = b.create_booking_link(
            &s.id,
            NewLink {
                title: "  Office\nhours ".into(),
                minutes: 30,
                url: "https://book.example.org/rae".into(),
                ..Default::default()
            },
        )?;
        assert_eq!(made.title, "Office hours");
        assert!(
            b.create_booking_link(
                &s.id,
                NewLink {
                    title: "Bad".into(),
                    url: "javascript:alert(1)".into(),
                    ..Default::default()
                },
            )
            .is_err()
        );
        assert_eq!(shareable(&b.booking_services()).len(), 1);
        b.set_booking_link_hidden(&s.id, &made.id, true)?;
        assert!(shareable(&b.booking_services()).is_empty());
        // Read again: what's kept is the list.
        assert_eq!(b.refresh_booking_links(&s.id)?.len(), 1);
        b.delete_booking_link(&s.id, &made.id)?;
        assert!(b.booking_services()[0].links.is_empty());
        b.remove_booking_service(&s.id)?;
        assert!(b.booking_services().is_empty());
        Ok(())
    }

    /// A Proton page keeps what it says and its options; links kept before
    /// these were read without them.
    #[test]
    fn proton_pages_keep_their_options() -> Result<()> {
        let link = proton_link(crate::sync::proton::booking::BookingPage {
            uid: "u=".into(),
            calendar: "c1".into(),
            title: String::new(),
            link: Some("https://calendar.proton.me/bookings#x".into()),
            minutes: 30,
            description: "Bring notes".into(),
            location: "Room 4".into(),
            notice: 3,
            conflicts: vec!["c1".into(), "c2".into()],
            meet: true,
        });
        assert_eq!(link.title, t!("meetings-booking-untitled"));
        assert_eq!((link.notice, link.meet), (3, true));
        assert_eq!(link.conflicts, ["c1", "c2"]);
        assert_eq!(link.location, "Room 4");
        let old: BookingLink = serde_json::from_str(
            r#"{"id":"1","title":"Chat","url":"https://cal.com/rae/chat","minutes":30,"hidden":false}"#,
        )?;
        assert_eq!((old.notice, old.meet), (0, false));
        assert!(old.conflicts.is_empty());
        // Written without what's unset, as before.
        assert!(!serde_json::to_string(&old)?.contains("conflicts"));
        Ok(())
    }

    #[test]
    fn only_proton_pages_are_changed_here() -> Result<()> {
        let b = backend();
        let s = b.add_booking_service(
            BookingService {
                kind: BookingKind::Kept,
                ..Default::default()
            },
            "",
        )?;
        let made = b.create_booking_link(
            &s.id,
            NewLink {
                title: "Chat".into(),
                minutes: 30,
                url: "https://book.example.org/rae".into(),
                ..Default::default()
            },
        )?;
        assert!(
            b.update_booking_link(&s.id, &made.id, NewLink::default())
                .is_err()
        );
        assert!(b.booking_calendars(&s.id)?.is_empty());
        Ok(())
    }

    #[test]
    fn a_week_of_slots_fills_the_open_hours() {
        let mut weekly = Weekly::default();
        for day in weekly.days.iter_mut().take(5) {
            *day = Some((9 * 60, 11 * 60));
        }
        let slots = weekly_slots(&weekly, 30 * 60, chrono::Utc::now().timestamp());
        // Five working days in any seven, four half hours each.
        assert_eq!(slots.len(), 20);
        assert!(slots.iter().all(|(s, e)| e - s == 1800));
        assert!(slots.windows(2).all(|w| w[0].1 <= w[1].0));
        assert!(weekly_slots(&Weekly::default(), 1800, 0).is_empty());
    }

    #[test]
    fn calcom_links_are_its_site_user_and_slug() {
        let s = BookingService {
            kind: BookingKind::CalCom,
            user: "rae".into(),
            ..Default::default()
        };
        let link = s.link_of(remote::Page {
            id: "1".into(),
            title: "Chat".into(),
            slug: "chat".into(),
            minutes: 30,
            hidden: false,
        });
        assert_eq!(link.url, "https://cal.com/rae/chat");
        let own = BookingService {
            site: "https://cal.example.org/".into(),
            ..s
        };
        assert_eq!(
            own.link_of(remote::Page {
                slug: "chat".into(),
                ..Default::default()
            })
            .url,
            "https://cal.example.org/rae/chat"
        );
    }

    #[test]
    fn a_nextcloud_service_makes_appointments_in_working_hours() -> Result<()> {
        let (server, seen) = crate::manage::outgoing::test_server(|method, _, _| {
            let body = match method {
                "POST" => {
                    r#"{"status":"success","data":{"id":4,"token":"def456","name":"Intro","length":900}}"#
                }
                _ => r#"{"status":"success","data":[]}"#,
            };
            ("200 OK".into(), String::new(), body.into())
        });
        let b = backend();
        let s = BookingService {
            id: "nc".into(),
            kind: BookingKind::Nextcloud,
            server: server.clone(),
            user: "rae".into(),
            ..Default::default()
        };
        b.save_booking_services(std::slice::from_ref(&s))?;
        let made = b.create_booking_link_with(
            &s,
            "app-password",
            NewLink {
                title: "Intro".into(),
                minutes: 15,
                ..Default::default()
            },
        )?;
        assert_eq!(
            made.url,
            format!("{server}/index.php/apps/calendar/appointment/def456")
        );
        assert_eq!(b.booking_services()[0].links, [made]);
        assert!(seen.lock().unwrap()[0].starts_with("POST "));
        Ok(())
    }
}
