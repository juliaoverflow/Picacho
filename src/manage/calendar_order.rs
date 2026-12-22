//! Where a CalDAV source's calendars are listed, as the server keeps it,
//! so Picacho and the account's other apps list them alike; a delegate's
//! calendars stay after them. One of two things on the server says:
//!
//! - Apple's `calendar-order` on each calendar, where any of them has one.
//!   Moving one renumbers the source's own calendars from 0 and writes only
//!   those whose number changed.
//! - Else the order of their home, where the server keeps one (RFC 3648).
//!   Moving one asks for that move alone.
//!
//! A move changes only one of them, and the first wins when read, so the
//! two never give two answers. A home in no order isn't made an ordered one: that
//! would change it for every other app, and `calendar-order` does without.
use super::*;
use crate::sync::dav::ordered::{self, Place, Reordered};

/// The order the person gave the calendars where the server refused to keep
/// it (`OrderHere`, JSON).
pub(super) const ORDER_HERE: &str = "calendar_order_here";

/// An order kept here alone, until the server takes one or has another.
#[derive(serde::Serialize, serde::Deserialize)]
struct OrderHere {
    /// The calendars' addresses as the person put them.
    here: Vec<String>,
    /// And as the server listed them when next read: once it lists them
    /// otherwise, another app has ordered them since, which counts.
    server: Vec<String>,
}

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
        let home = ordered_home(&own.iter().map(|&i| &cals[i]).collect::<Vec<_>>());
        let password = self.calendar_password()?;
        let mut number = || -> Result<()> {
            let tls = self.calendar_tls(&server)?;
            for (place, &i) in own.iter().enumerate() {
                let place = place as i64;
                if cals[i].order != Some(place) {
                    caldav::set_calendar_order(
                        &server,
                        &password,
                        tls.clone(),
                        &cals[i].href,
                        place,
                    )?;
                    cals[i].order = Some(place);
                }
            }
            Ok(())
        };
        let kept = match home {
            None => number().map(|()| true)?,
            Some((home, hrefs)) => {
                let moves = moves(&hrefs, to, up, self.order_here().is_some());
                let tls = self.calendar_tls(&server)?;
                match caldav::reorder_home(&server, &password, tls, &home, &moves)? {
                    Reordered::Kept => true,
                    // The home's order counts again once it's unlocked.
                    Reordered::Locked => false,
                    Reordered::Refused => number().is_ok(),
                }
            }
        };
        if kept {
            self.forget_order_here()?;
        } else {
            self.keep_order_here(&OrderHere {
                here: own.iter().map(|&i| cals[i].href.clone()).collect(),
                server: Vec::new(),
            })?;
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

    /// The source's calendars as the server lists them now (in the order
    /// kept here, where it refused to keep that), then those of people the
    /// account is a delegate of, where chosen.
    pub(super) fn listed_calendars(
        &self,
        server: &caldav::Server,
        password: &str,
        previous: &[caldav::Calendar],
    ) -> Result<Vec<caldav::Calendar>> {
        let mut cals = caldav::calendars(server, password, self.calendar_tls(server)?)?;
        self.put_in_order_here(&mut cals)?;
        for delegated in self.delegated_calendars(server, password, previous) {
            if !cals.iter().any(|c| c.href == delegated.href) {
                cals.push(delegated);
            }
        }
        Ok(cals)
    }

    fn put_in_order_here(&self, cals: &mut [caldav::Calendar]) -> Result<()> {
        let Some(mut kept) = self.order_here() else {
            return Ok(());
        };
        let places: std::collections::HashMap<String, usize> =
            kept.here.iter().cloned().zip(0..).collect();
        let place = |href: &str| places.get(href).copied();
        let listed: Vec<String> = cals
            .iter()
            .filter(|c| place(&c.href).is_some())
            .map(|c| c.href.clone())
            .collect();
        if kept.server.is_empty() {
            kept.server = listed;
            self.keep_order_here(&kept)?;
        } else {
            // Calendars deleted since don't make it another order.
            let still: std::collections::HashSet<&String> = listed.iter().collect();
            if !kept
                .server
                .iter()
                .filter(|h| still.contains(h))
                .eq(listed.iter())
            {
                return self.forget_order_here();
            }
        }
        cals.sort_by_key(|c| place(&c.href).unwrap_or(usize::MAX));
        Ok(())
    }

    fn order_here(&self) -> Option<OrderHere> {
        serde_json::from_str(&self.cal_pref(ORDER_HERE)?).ok()
    }
    fn keep_order_here(&self, order: &OrderHere) -> Result<()> {
        self.set_cal_pref(ORDER_HERE, &serde_json::to_string(order)?)
    }
    fn forget_order_here(&self) -> Result<()> {
        if self.order_here().is_some() {
            self.set_cal_pref(ORDER_HERE, "")?;
        }
        Ok(())
    }
}

/// The home whose own order says where `own` are listed, and their
/// addresses: one the server keeps in order that holds them all, none of
/// them with a `calendar-order`.
fn ordered_home(own: &[&caldav::Calendar]) -> Option<(url::Url, Vec<url::Url>)> {
    if own.iter().any(|c| c.order.is_some()) {
        return None;
    }
    let home = own.iter().find(|c| !c.ordered_home.is_empty())?;
    let home = url::Url::parse(&home.ordered_home).ok()?;
    let hrefs: Vec<url::Url> = own
        .iter()
        .map(|c| url::Url::parse(&c.href).ok())
        .collect::<Option<_>>()?;
    hrefs
        .iter()
        .all(|h| ordered::segment_in(&home, h).is_some())
        .then_some((home, hrefs))
}

/// The moves that put a home's calendars as in `hrefs`, where the one now
/// at `to` was moved one place up (`up`) or down: that one alone, or each
/// after the one before it (`all`) where the server has them otherwise.
fn moves(hrefs: &[url::Url], to: usize, up: bool, all: bool) -> Vec<(&url::Url, Place<'_>)> {
    if all {
        hrefs
            .windows(2)
            .map(|pair| (&pair[1], Place::After(&pair[0])))
            .collect()
    } else if up {
        vec![(&hrefs[to], Place::Before(&hrefs[to + 1]))]
    } else {
        vec![(&hrefs[to], Place::After(&hrefs[to - 1]))]
    }
}

fn own_calendars(cals: &[caldav::Calendar]) -> Vec<&caldav::Calendar> {
    cals.iter().filter(|c| c.delegated_by.is_empty()).collect()
}

#[cfg(test)]
#[path = "calendar_order_tests.rs"]
mod tests;
