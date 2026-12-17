//! Calendar delegation on a CalDAV server (`sync::caldav::proxy`): the
//! account's delegates, who may read or change its calendars, and the
//! people who made the account theirs, whose calendars are read beside its
//! own once chosen in Settings → Calendar (`DELEGATORS`).
use super::*;
use crate::sync::caldav::proxy::{self, Delegate};

/// The principals whose calendars the source shows, of those who made the
/// account their delegate.
pub(super) const DELEGATORS: &str = "calendar_delegators";
/// The most people whose calendars are shown.
const MOST_SHOWN: usize = 20;

impl Backend {
    /// The CalDAV server of the calendar source worked in (outside any, the
    /// first), for delegation.
    fn delegation_server(&self) -> Result<caldav::Server> {
        let server = self
            .calendar_server()
            .with_context(|| t!("manage-calendar-no-calendar-server-is-set-up"))?;
        ensure!(
            server.dav(),
            t!("manage-calendar-delegates-are-a-caldav-servers")
        );
        Ok(server)
    }
    /// The account's delegates on its CalDAV server.
    pub fn calendar_delegates(&self) -> Result<Vec<Delegate>> {
        if let Some(id) = self.route_first() {
            return self.in_calendar_source(&id, || self.calendar_delegates());
        }
        let server = self.delegation_server()?;
        proxy::delegates(
            &server,
            &self.calendar_password()?,
            self.calendar_tls(&server)?,
        )
    }
    /// Makes `principal` (as found) a delegate who may change the
    /// account's calendars (`Some(true)`) or only read them
    /// (`Some(false)`); `None` makes them no delegate.
    pub fn set_calendar_delegate(&self, principal: &str, writes: Option<bool>) -> Result<()> {
        if let Some(id) = self.route_first() {
            return self.in_calendar_source(&id, || self.set_calendar_delegate(principal, writes));
        }
        ensure!(
            !principal.trim().is_empty() && principal.len() <= MOST_PRINCIPAL,
            t!("manage-calendar-not-someone-to-share-with")
        );
        let server = self.delegation_server()?;
        proxy::set_delegate(
            &server,
            &self.calendar_password()?,
            self.calendar_tls(&server)?,
            principal,
            writes,
        )
    }
    /// People on the calendar server matching `text`, to make delegates.
    pub fn find_delegate_people(
        &self,
        text: &str,
    ) -> Result<Vec<crate::sync::dav::FoundPrincipal>> {
        if let Some(id) = self.route_first() {
            return self.in_calendar_source(&id, || self.find_delegate_people(text));
        }
        let server = self.delegation_server()?;
        caldav::find_people(
            &server,
            &self.calendar_password()?,
            self.calendar_tls(&server)?,
            text,
        )
    }
    /// Those who made the account their delegate.
    pub fn calendar_delegators(&self) -> Result<Vec<Delegate>> {
        if let Some(id) = self.route_first() {
            return self.in_calendar_source(&id, || self.calendar_delegators());
        }
        let server = self.delegation_server()?;
        proxy::delegators(
            &server,
            &self.calendar_password()?,
            self.calendar_tls(&server)?,
        )
    }
    /// The principals whose calendars are shown (of those the account is a
    /// delegate of).
    pub fn shown_delegators(&self) -> Vec<String> {
        let read = || -> Vec<String> {
            self.cal_pref(DELEGATORS)
                .and_then(|v| serde_json::from_str(&v).ok())
                .unwrap_or_default()
        };
        match self.route_first() {
            Some(id) => self.in_calendar_source(&id, read),
            None => read(),
        }
    }
    /// Shows (`on`) or stops showing the calendars of `principal`, someone
    /// the account is a delegate of, and reads the calendars again.
    pub fn show_delegator(&self, principal: &str, on: bool) -> Result<usize> {
        if let Some(id) = self.route_first() {
            return self.in_calendar_source(&id, || self.show_delegator(principal, on));
        }
        ensure!(
            !principal.trim().is_empty() && principal.len() <= MOST_PRINCIPAL,
            t!("manage-calendar-not-someone-to-share-with")
        );
        self.delegation_server()?;
        let mut shown = self.shown_delegators();
        shown.retain(|p| p != principal);
        if on {
            ensure!(
                shown.len() < MOST_SHOWN,
                t!("manage-calendar-too-many-delegators")
            );
            shown.push(principal.to_owned());
        }
        self.set_cal_pref(DELEGATORS, &serde_json::to_string(&shown)?)?;
        self.sync_calendar()
    }
    /// The calendars of those the source shows (`shown_delegators`), to
    /// read beside its own. Where they can't be read now, those read
    /// before stay, so their events aren't let go of.
    pub(super) fn delegated_calendars(
        &self,
        server: &caldav::Server,
        password: &str,
        previous: &[caldav::Calendar],
    ) -> Vec<caldav::Calendar> {
        let shown = self.shown_delegators();
        if shown.is_empty() {
            return Vec::new();
        }
        let read = self
            .calendar_tls(server)
            .and_then(|tls| proxy::delegated_calendars(server, password, tls, &shown));
        match read {
            Ok(cals) => cals,
            Err(_) => previous
                .iter()
                .filter(|c| !c.delegated_by.is_empty() && shown.contains(&c.delegated_by))
                .cloned()
                .collect(),
        }
    }
    /// Refuses to change calendar `href` itself where it's someone else's
    /// the account is a delegate of.
    pub(super) fn refuse_delegated(&self, href: &str) -> Result<()> {
        ensure!(
            !self
                .calendars()
                .iter()
                .any(|c| c.href == href && !c.delegated_by.is_empty()),
            t!("manage-calendar-delegated-calendar-isnt-yours")
        );
        Ok(())
    }
}

/// The address an organizer's `SENT-BY` names (`mailto:` taken off), if
/// it has one: the delegate who sent it for them.
pub(crate) fn sent_by(o: &ical::Attendee) -> Option<String> {
    let value = ical::extra_param(&o.extra, "SENT-BY")?;
    let value = value.trim();
    let address = value
        .get(..7)
        .filter(|p| p.eq_ignore_ascii_case("mailto:"))
        .map_or(value, |_| &value[7..]);
    crate::sync::dav::plain_address(address)
}

impl Backend {
    /// Who organizes a new event in calendar `href`, made by the account
    /// at `address` (named `name`): the account itself, or, in someone
    /// else's calendar it's a delegate of, that owner, sent by the account
    /// (RFC 5545 §3.2.18 `SENT-BY`), as their own apps show it.
    pub fn organizer_for(&self, href: &str, address: &str, name: &str) -> ical::Attendee {
        let owner = self.calendars().into_iter().find(|c| {
            c.href == href
                && !c.delegated_by.is_empty()
                && crate::sync::dav::plain_address(&c.delegated_address).is_some()
        });
        match (owner, crate::sync::dav::plain_address(address)) {
            (Some(c), Some(me)) => ical::Attendee {
                email: c.delegated_address,
                name: c.delegated_name,
                extra: format!("SENT-BY={}", ical::param_value(&format!("mailto:{me}"))),
                ..Default::default()
            },
            _ => ical::Attendee {
                email: address.to_owned(),
                name: name.to_owned(),
                ..Default::default()
            },
        }
    }
}

#[cfg(test)]
#[path = "calendar_delegation_tests.rs"]
mod tests;
