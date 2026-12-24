//! Invitations to other people's calendars and address books on CalDAV and
//! CardDAV servers that share by invitation (`sync::dav::sharing`: Apple's
//! CalendarServer, draft-pot's resource sharing), read from the account's
//! notification collection every `EVERY` while Picacho runs (and when
//! asked), kept per source for Settings, and accepted or declined there.
//! A new invitation to a calendar is also told among the calendar's
//! notices.
use super::*;
use crate::sync::carddav;
use crate::sync::dav::sharing::Invitation;

#[path = "jmap_invitations.rs"]
pub mod jmap_invitations;

/// A calendar source's invitations to calendars not answered, as last read.
pub(super) const INVITATIONS: &str = "calendar_dav_invitations";
/// When they were last read (Unix seconds).
pub(super) const READ: &str = "calendar_dav_invitations_read";
/// A contacts source's invitations to address books, and when read.
pub(crate) const BOOK_INVITATIONS: &str = "contacts_dav_invitations";
pub(crate) const BOOK_READ: &str = "contacts_dav_invitations_read";
/// How often invitations are read while Picacho runs.
const EVERY: i64 = 15 * 60;
/// The most invitations kept per source.
const MOST_KEPT: usize = 50;

/// Whether a contacts source is a CardDAV server itself.
pub(crate) fn dav_contacts(s: &carddav::Server) -> bool {
    s.ldap.is_none()
        && [
            &s.jmap_account,
            &s.graph_account,
            &s.ews_account,
            &s.google_account,
            &s.proton_account,
            &s.tuta_account,
            &s.pinal_account,
        ]
        .iter()
        .all(|a| a.is_empty())
}

/// An invitation waiting, with the source it came to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Waiting {
    /// The calendar or contacts source's id (`""` for the first).
    pub source: String,
    pub invitation: Invitation,
}

impl Backend {
    fn kept_invitations(&self, kind: Pim, source: &str) -> Vec<Invitation> {
        let base = match kind {
            Pim::Calendar => INVITATIONS,
            Pim::Contacts => BOOK_INVITATIONS,
        };
        self.store
            .preference(&pim_sources::key_in(base, source))
            .and_then(|v| serde_json::from_str(&v).ok())
            .unwrap_or_default()
    }
    fn keep_invitations(&self, kind: Pim, source: &str, list: &[Invitation]) -> Result<()> {
        let base = match kind {
            Pim::Calendar => INVITATIONS,
            Pim::Contacts => BOOK_INVITATIONS,
        };
        let json = serde_json::to_string(list)?;
        let key = pim_sources::key_in(base, source);
        if self.store.preference(&key).as_deref() != Some(json.as_str()) {
            self.store.set_preference(&key, &json)?;
        }
        Ok(())
    }
    /// The DAV sources of `kind`: their ids.
    fn dav_sources(&self, kind: Pim) -> Vec<String> {
        match kind {
            Pim::Calendar => self
                .calendar_source_ids()
                .into_iter()
                .filter(|id| {
                    self.in_calendar_source(id, || self.calendar_server().is_some_and(|s| s.dav()))
                })
                .collect(),
            Pim::Contacts => self
                .contacts_source_ids()
                .into_iter()
                .filter(|id| {
                    self.in_contacts_source(id, || {
                        self.contacts_server().is_some_and(|s| dav_contacts(&s))
                    })
                })
                .collect(),
        }
    }
    /// Invitations to others' calendars not answered, as last read, from
    /// every CalDAV source.
    pub fn dav_calendar_invitations(&self) -> Vec<Waiting> {
        self.waiting(Pim::Calendar)
    }
    /// Invitations to others' address books not answered, as last read,
    /// from every CardDAV source.
    pub fn dav_book_invitations(&self) -> Vec<Waiting> {
        self.waiting(Pim::Contacts)
    }
    fn waiting(&self, kind: Pim) -> Vec<Waiting> {
        self.dav_sources(kind)
            .into_iter()
            .flat_map(|source| {
                self.without_jmap_twins(kind, &source, self.kept_invitations(kind, &source))
                    .into_iter()
                    .map(move |invitation| Waiting {
                        source: source.clone(),
                        invitation,
                    })
            })
            .collect()
    }
    /// Reads one source's invitations from its server, keeping those of
    /// its kind. Returns those new since the last read.
    fn read_invitations_of(&self, kind: Pim, source: &str) -> Result<Vec<Invitation>> {
        let read = match kind {
            Pim::Calendar => self.in_calendar_source(source, || -> Result<_> {
                let server = self
                    .calendar_server()
                    .with_context(|| t!("manage-calendar-no-calendar-server-is-set-up"))?;
                caldav::invitations(
                    &server,
                    &self.calendar_password()?,
                    self.calendar_tls(&server)?,
                )
            })?,
            Pim::Contacts => self.in_contacts_source(source, || -> Result<_> {
                let server = self
                    .contacts_server()
                    .with_context(|| t!("manage-contacts-no-contacts-server-is-set-up"))?;
                carddav::invitations(
                    &server,
                    &self.contacts_password()?,
                    self.contacts_tls(&server)?,
                )
            })?,
        };
        let books = kind == Pim::Contacts;
        let mut list: Vec<Invitation> = read
            .into_iter()
            .filter(|i| i.address_book == books)
            .collect();
        list.truncate(MOST_KEPT);
        let before = self.kept_invitations(kind, source);
        let fresh: Vec<Invitation> = list
            .iter()
            .filter(|i| !before.iter().any(|b| b.id == i.id))
            .cloned()
            .collect();
        self.keep_invitations(kind, source, &list)?;
        Ok(self.without_jmap_twins(kind, source, fresh))
    }
    /// Reads every DAV source's invitations now (`force`) or where
    /// `EVERY` has passed since the last read. A new calendar invitation
    /// is told among its source's notices. Returns how many are new;
    /// a server out of reach is tried again next time.
    pub fn read_dav_invitations(&self, force: bool) -> usize {
        let now = chrono::Utc::now().timestamp();
        let mut new = 0;
        for kind in [Pim::Calendar, Pim::Contacts] {
            let read_key = match kind {
                Pim::Calendar => READ,
                Pim::Contacts => BOOK_READ,
            };
            for source in self.dav_sources(kind) {
                let last: i64 = self
                    .store
                    .preference(&pim_sources::key_in(read_key, &source))
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0);
                if !force && now - last < EVERY && last <= now {
                    continue;
                }
                // Noted first: a server out of reach is asked again only
                // once `EVERY` has passed.
                let _ = self
                    .store
                    .set_preference(&pim_sources::key_in(read_key, &source), &now.to_string());
                let Ok(fresh) = self.read_invitations_of(kind, &source) else {
                    continue;
                };
                new += fresh.len();
                if kind == Pim::Calendar && !fresh.is_empty() {
                    self.in_calendar_source(&source, || {
                        let mut notes = self.calendar_notices();
                        notes.extend(fresh.iter().map(|i| {
                            t!(
                                "manage-calendar-dav-shared-with-you",
                                who = i.from.clone(),
                                name = i.name.clone()
                            )
                        }));
                        keep_recent(&mut notes);
                        if let Ok(json) = serde_json::to_string(&notes) {
                            let _ = self.set_cal_pref(NOTICES, &json);
                        }
                    });
                }
            }
        }
        new
    }
    /// Accepts (`accept`) or declines invitation `id` that came to source
    /// `source` of `kind`; an accepted calendar or address book is read
    /// with the rest.
    pub fn answer_dav_invitation(
        &self,
        kind: Pim,
        source: &str,
        id: &str,
        accept: bool,
    ) -> Result<()> {
        ensure!(
            id.len() <= 2048
                && self
                    .kept_invitations(kind, source)
                    .iter()
                    .any(|i| i.id == id),
            t!("manage-calendar-tuta-invitation-gone")
        );
        let answered = match kind {
            Pim::Calendar => self.in_calendar_source(source, || -> Result<_> {
                let server = self
                    .calendar_server()
                    .with_context(|| t!("manage-calendar-no-calendar-server-is-set-up"))?;
                caldav::answer_invitation(
                    &server,
                    &self.calendar_password()?,
                    self.calendar_tls(&server)?,
                    id,
                    accept,
                )
            }),
            Pim::Contacts => self.in_contacts_source(source, || -> Result<_> {
                let server = self
                    .contacts_server()
                    .with_context(|| t!("manage-contacts-no-contacts-server-is-set-up"))?;
                carddav::answer_invitation(
                    &server,
                    &self.contacts_password()?,
                    self.contacts_tls(&server)?,
                    id,
                    accept,
                )
            }),
        };
        // Answered, or gone from the server: off the list either way.
        let mut kept = self.kept_invitations(kind, source);
        kept.retain(|i| i.id != id);
        self.keep_invitations(kind, source, &kept)?;
        answered?;
        if accept {
            match kind {
                Pim::Calendar => {
                    self.in_calendar_source(source, || self.sync_calendar())?;
                }
                Pim::Contacts => {
                    self.in_contacts_source(source, || self.sync_contacts())?;
                }
            }
        }
        Ok(())
    }
    /// Forgets a contacts source's invitations (it is disconnected).
    pub(crate) fn forget_book_invitations(&self, source: &str) {
        for base in [BOOK_INVITATIONS, BOOK_READ] {
            let _ = self
                .store
                .remove_preference(&pim_sources::key_in(base, source));
        }
    }
}

#[cfg(test)]
#[path = "dav_invitations_tests.rs"]
mod tests;
