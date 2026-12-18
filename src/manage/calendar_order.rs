//! Where a CalDAV source's calendars are listed, as Apple's
//! `calendar-order` keeps it on the server, so Picacho and the account's
//! other apps list them alike. Moving one renumbers the source's own
//! calendars from 0 and writes only those whose number changed; a
//! delegate's calendars stay after them, unnumbered.
use super::*;

impl Backend {
    /// Whether calendar `href` can be moved up or down: one of a CalDAV
    /// source's own, beside another of them.
    pub fn orders_calendar(&self, href: &str) -> bool {
        if let Some(id) = self.route_calendar(href) {
            return self.in_calendar_source(&id, || self.orders_calendar(href));
        }
        if !self.calendar_server().is_some_and(|s| s.dav()) {
            return false;
        }
        let cals = self.calendars();
        let own = own_calendars(&cals);
        own.len() > 1 && own.iter().any(|c| c.href == href)
    }

    /// Moves calendar `href` one place up (`up`) or down among its source's
    /// own calendars, on the server and here.
    pub fn move_calendar(&self, href: &str, up: bool) -> Result<()> {
        if let Some(id) = self.route_calendar(href) {
            return self.in_calendar_source(&id, || self.move_calendar(href, up));
        }
        self.refuse_delegated(href)?;
        let server = self
            .calendar_server()
            .filter(caldav::Server::dav)
            .with_context(|| t!("manage-calendar-only-caldav-calendars-are-ordered"))?;
        let mut cals = self.calendars();
        let mut own: Vec<usize> = (0..cals.len())
            .filter(|i| cals[*i].delegated_by.is_empty())
            .collect();
        let Some(at) = own.iter().position(|i| cals[*i].href == href) else {
            bail!(t!("manage-calendar-this-calendar-isnt-there-anymore"));
        };
        let to = if up {
            at.checked_sub(1)
        } else {
            Some(at + 1).filter(|t| *t < own.len())
        };
        let Some(to) = to else {
            return Ok(());
        };
        own.swap(at, to);
        let password = self.calendar_password()?;
        let tls = self.calendar_tls(&server)?;
        for (place, &i) in own.iter().enumerate() {
            let place = place as i64;
            if cals[i].order != Some(place) {
                caldav::set_calendar_order(&server, &password, tls.clone(), &cals[i].href, place)?;
                cals[i].order = Some(place);
            }
        }
        // The source's own in their new order, then the delegated ones.
        let delegated: Vec<caldav::Calendar> = cals
            .iter()
            .filter(|c| !c.delegated_by.is_empty())
            .cloned()
            .collect();
        let mut ordered: Vec<caldav::Calendar> = own.iter().map(|i| cals[*i].clone()).collect();
        ordered.extend(delegated);
        self.set_cal_pref(CALENDARS, &serde_json::to_string(&ordered)?)
    }
}

fn own_calendars(cals: &[caldav::Calendar]) -> Vec<&caldav::Calendar> {
    cals.iter().filter(|c| c.delegated_by.is_empty()).collect()
}

#[cfg(test)]
#[path = "calendar_order_tests.rs"]
mod tests;
