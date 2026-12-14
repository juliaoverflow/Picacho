//! Relationships: everyone at one company (a mail domain) in one place, and
//! "keep in touch" reminders for chosen people.
//!
//! A company is read from what's here: the address book's people with an
//! address at the domain (or a domain under it: `eu.acme.com` is Acme's
//! too), the latest mail with anyone there, the attachments of that mail,
//! and the meetings they're invited to or organize. Free mailboxes
//! (`receipts::FREE_MAIL`) aren't companies.
//!
//! Keep in touch: a person (by address) is given a cadence in days. They're
//! due once that long has passed since you last wrote to them (the latest
//! mail to or copying them in any account's Sent), since you marked them
//! done (a call, a coffee), or since the cadence was set, whichever is
//! latest; a snooze puts it off. The list is one preference changed under
//! the database's write lock (`Store::update_preference`), as the window
//! and the background monitor both nudge: `claim_nudges` marks the people
//! it nudges, so each is nudged once per period, by one of them.
use super::*;
use crate::manage::attachments::{self as lib, Item};
use crate::sync::carddav::Card;
use crate::sync::ical::Event;
use serde::{Deserialize, Serialize};

/// The preference holding the cadences (JSON).
pub const PREFERENCE: &str = "keep_in_touch";
/// The cadences offered, in days.
pub const CADENCES: [u32; 6] = [7, 14, 30, 90, 180, 365];
/// The most people kept in touch with.
const MOST_KEPT: usize = 500;
/// How long Snooze puts a reminder off.
pub const SNOOZE_DAYS: i64 = 7;
const DAY: i64 = 86_400;
/// The most of each a company's page lists.
pub const COMPANY_MAIL: usize = 300;
pub const COMPANY_THREADS: usize = 25;
pub const COMPANY_ATTACHMENTS: usize = 24;
pub const COMPANY_MEETINGS: usize = 10;
/// How far back and ahead a company's meetings are looked for.
pub const COMPANY_PAST_DAYS: i64 = 180;
pub const COMPANY_AHEAD_DAYS: i64 = 180;

/// Someone kept in touch with.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cadence {
    /// Their address, lowercase.
    pub address: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    pub days: u32,
    /// When the cadence was set.
    pub since: i64,
    /// When they were last marked done outside mail.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub touched: i64,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub snoozed_until: i64,
    /// When they were last nudged about.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub nudged: i64,
}

fn is_zero(v: &i64) -> bool {
    *v == 0
}

/// Where someone kept in touch with stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Touch {
    pub cadence: Cadence,
    /// When you last wrote to them, if ever (from what's here).
    pub last_written: Option<i64>,
    /// When they're due.
    pub due: i64,
}

impl Cadence {
    /// When they're due, given when you last wrote to them.
    pub fn due(&self, last_written: Option<i64>) -> i64 {
        // From the mail before the cadence was set where there is some:
        // set today for someone not written to in a year, it's due now.
        let from = last_written.unwrap_or(self.since).max(self.touched);
        (from + i64::from(self.days) * DAY).max(self.snoozed_until)
    }
}

impl Touch {
    pub fn overdue(&self, now: i64) -> bool {
        self.due <= now
    }
    /// Whether to nudge now: due, and not nudged since it fell due, nor
    /// for a whole period while it stays due.
    pub fn nudge(&self, now: i64) -> bool {
        let c = &self.cadence;
        self.overdue(now)
            && (c.nudged < self.due || now - c.nudged >= i64::from(c.days.max(1)) * DAY)
    }
    /// Whole days until due (negative: overdue by).
    pub fn days_left(&self, now: i64) -> i64 {
        (self.due - now).div_euclid(DAY)
    }
}

/// `address`'s domain, lowercase.
pub fn domain_of(address: &str) -> Option<String> {
    let (local, domain) = address.trim().rsplit_once('@')?;
    let domain = domain.trim().trim_end_matches('.').to_lowercase();
    (!local.is_empty() && domain.contains('.')).then_some(domain)
}

/// The company `address` writes from, unless it's a free mailbox.
pub fn company_domain(address: &str) -> Option<String> {
    domain_of(address).filter(|d| !crate::manage::receipts::FREE_MAIL.contains(&d.as_str()))
}

/// Whether `address` is at `domain` (lowercase) or a domain under it.
pub fn at_domain(address: &str, domain: &str) -> bool {
    domain_of(address).is_some_and(|d| {
        d == domain
            || d.strip_suffix(domain)
                .is_some_and(|rest| rest.ends_with('.'))
    })
}

/// Whether anyone at `domain` (lowercase) sent `m`, or it was sent or
/// copied to them.
pub fn involves_domain(m: &Mail, domain: &str) -> bool {
    at_domain(&m.from, domain)
        || [m.to.as_str(), m.cc()].iter().any(|list| {
            crate::manage::categories::addresses_in(list).any(|a| at_domain(&a, domain))
        })
}

/// Who `m` is between: (name, address lowercase), the sender first.
fn people_in(m: &Mail) -> Vec<(String, String)> {
    let mut out = vec![(m.sender.trim().to_owned(), m.from.trim().to_lowercase())];
    for list in [m.to.as_str(), m.cc()] {
        let Ok(parsed) = mailparse::addrparse(list) else {
            continue;
        };
        for addr in parsed.iter() {
            let infos: Vec<&mailparse::SingleInfo> = match addr {
                mailparse::MailAddr::Single(info) => vec![info],
                mailparse::MailAddr::Group(g) => g.addrs.iter().collect(),
            };
            for info in infos {
                out.push((
                    info.display_name
                        .clone()
                        .unwrap_or_default()
                        .trim()
                        .to_owned(),
                    info.addr.trim().to_lowercase(),
                ));
            }
        }
    }
    out
}

/// A company as Contacts lists it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompanyRow {
    pub domain: String,
    /// The organization its cards name most, else empty.
    pub name: String,
    /// How many of the address book's people are there.
    pub people: usize,
}

/// The companies of the address book's people (`cards`), by their
/// addresses' domains: those with the most people first.
pub fn companies<'a>(cards: impl IntoIterator<Item = &'a Card>) -> Vec<CompanyRow> {
    let mut by: HashMap<String, (usize, HashMap<String, usize>)> = HashMap::new();
    for card in cards.into_iter().filter(|c| !c.group) {
        let domains: HashSet<String> = card
            .emails
            .iter()
            .filter_map(|e| company_domain(e))
            .collect();
        for domain in domains {
            let (people, orgs) = by.entry(domain).or_default();
            *people += 1;
            if !card.org.trim().is_empty() {
                *orgs.entry(card.org.trim().to_owned()).or_default() += 1;
            }
        }
    }
    let mut out: Vec<CompanyRow> = by
        .into_iter()
        .map(|(domain, (people, orgs))| CompanyRow {
            domain,
            name: orgs
                .into_iter()
                .max_by(|a, b| a.1.cmp(&b.1).then_with(|| b.0.cmp(&a.0)))
                .map(|(org, _)| org)
                .unwrap_or_default(),
            people,
        })
        .collect();
    out.sort_by(|a, b| {
        b.people
            .cmp(&a.people)
            .then_with(|| a.domain.cmp(&b.domain))
    });
    out
}

/// Someone at a company.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Member {
    pub name: String,
    /// Lowercase.
    pub address: String,
    /// Their card's UID, if they're in the address book.
    pub card: Option<String>,
    /// Their latest mail's date, if any is here.
    pub last: Option<i64>,
    /// How many of the mail read they're in.
    pub mail: usize,
}

/// Everything at one company.
#[derive(Clone, Debug, Default)]
pub struct Company {
    pub domain: String,
    /// The organization its cards name most, if any.
    pub name: String,
    /// The address book's first, then by latest mail.
    pub people: Vec<Member>,
    /// The latest message of each conversation, newest first.
    pub threads: Vec<Mail>,
    pub attachments: Vec<Item>,
    /// From now on, soonest first.
    pub upcoming: Vec<Event>,
    /// Before now, latest first.
    pub past: Vec<Event>,
}

/// The company at `domain` from `cards`, `mail` with it (newest first)
/// and an `agenda` (soonest first), as of `now`.
pub fn company(
    domain: &str,
    cards: &[Card],
    mail: Vec<Mail>,
    agenda: Vec<Event>,
    now: i64,
) -> Company {
    let domain = domain.trim().trim_start_matches('@').to_lowercase();
    let mut people: Vec<Member> = Vec::new();
    let mut orgs: HashMap<String, usize> = HashMap::new();
    for card in cards.iter().filter(|c| !c.group) {
        let Some(address) = card.emails.iter().find(|e| at_domain(e, &domain)) else {
            continue;
        };
        let address = address.trim().to_lowercase();
        if people.iter().any(|p| p.address == address) {
            continue;
        }
        if !card.org.trim().is_empty() {
            *orgs.entry(card.org.trim().to_owned()).or_default() += 1;
        }
        people.push(Member {
            name: card.name.trim().to_owned(),
            address,
            card: Some(card.uid.clone()),
            ..Member::default()
        });
    }
    for m in &mail {
        for (name, address) in people_in(m) {
            if !at_domain(&address, &domain) {
                continue;
            }
            match people.iter_mut().find(|p| p.address == address) {
                Some(p) => {
                    p.mail += 1;
                    p.last = Some(p.last.map_or(m.date, |l| l.max(m.date)));
                    if p.name.is_empty() {
                        p.name = name;
                    }
                }
                None => people.push(Member {
                    name,
                    address,
                    card: None,
                    last: Some(m.date),
                    mail: 1,
                }),
            }
        }
    }
    people.sort_by(|a, b| {
        b.card
            .is_some()
            .cmp(&a.card.is_some())
            .then(b.last.cmp(&a.last))
            .then_with(|| a.address.cmp(&b.address))
    });
    let name = orgs
        .into_iter()
        .max_by(|a, b| a.1.cmp(&b.1).then_with(|| b.0.cmp(&a.0)))
        .map(|(org, _)| org)
        .unwrap_or_default();
    let attachments = lib::items(
        mail.iter()
            .filter(|m| !m.attachments().is_empty())
            .cloned()
            .collect(),
    )
    .into_iter()
    .take(COMPANY_ATTACHMENTS)
    .collect();
    let mut seen = HashSet::new();
    let threads = mail
        .into_iter()
        .filter(|m| {
            let key = if m.thread_id().is_empty() {
                match crate::manage::conversation::subject_key(&m.subject) {
                    0 => m.id.clone(),
                    k => format!("s:{k}"),
                }
            } else {
                format!("{}:{}", m.account, m.thread_id())
            };
            seen.insert(key)
        })
        .take(COMPANY_THREADS)
        .collect();
    let with = |e: &Event| {
        !e.cancelled
            && !e.task
            && (e
                .organizer
                .as_ref()
                .is_some_and(|o| at_domain(&o.email, &domain))
                || e.attendees.iter().any(|a| at_domain(&a.email, &domain)))
    };
    let (mut past, upcoming): (Vec<Event>, Vec<Event>) = agenda
        .into_iter()
        .filter(with)
        .partition(|e| e.end.max(e.start) < now);
    past.reverse();
    past.truncate(COMPANY_MEETINGS);
    Company {
        domain,
        name,
        people,
        threads,
        attachments,
        upcoming: upcoming.into_iter().take(COMPANY_MEETINGS).collect(),
        past,
    }
}

impl Backend {
    /// The company at `domain`: the address book's cards (`cards`), the
    /// mail of `accounts`, and the calendars `calendars` keeps.
    pub fn company(
        &self,
        domain: &str,
        cards: &[Card],
        accounts: &[String],
        calendars: impl Fn(&str) -> bool,
    ) -> Result<Company> {
        let domain = domain.trim().trim_start_matches('@').to_lowercase();
        let mail = self.store.mail_at_domain(&domain, accounts, COMPANY_MAIL)?;
        let now = chrono::Utc::now().timestamp();
        let agenda = self.agenda_in(
            now - COMPANY_PAST_DAYS * DAY,
            now + COMPANY_AHEAD_DAYS * DAY,
            calendars,
        );
        Ok(company(&domain, cards, mail, agenda, now))
    }

    /// Everyone kept in touch with.
    pub fn keep_in_touch(&self) -> Vec<Cadence> {
        self.store
            .preference(PREFERENCE)
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    fn update_keep_in_touch<T>(&self, f: impl FnOnce(&mut Vec<Cadence>) -> T) -> Result<T> {
        self.store.update_preference(PREFERENCE, |current| {
            let mut list: Vec<Cadence> = current
                .as_deref()
                .and_then(|s| serde_json::from_str(s).ok())
                .unwrap_or_default();
            let before = list.clone();
            let out = f(&mut list);
            list.truncate(MOST_KEPT);
            let next = if list == before {
                current
            } else if list.is_empty() {
                None
            } else {
                serde_json::to_string(&list).ok().or(current)
            };
            (next, out)
        })
    }

    /// Takes the list another computer shared (Settings Sync's Rules &
    /// Inbox Control): theirs is the newer change, but a nudge given here
    /// since isn't given again. Returns whether anything changed.
    pub(crate) fn take_shared_keep_in_touch(&self, value: Option<&str>) -> Result<bool> {
        let Some(shared) = value.map(serde_json::from_str::<Vec<Cadence>>) else {
            return self.update_keep_in_touch(|list| {
                let had = !list.is_empty();
                list.clear();
                had
            });
        };
        let mut shared = shared?;
        self.update_keep_in_touch(|list| {
            for c in &mut shared {
                if let Some(here) = list.iter().find(|h| h.address == c.address) {
                    c.nudged = c.nudged.max(here.nudged);
                }
            }
            let changed = *list != shared;
            *list = shared;
            changed
        })
    }

    /// Keeps in touch with `address` every `days` days, or no longer
    /// (`None`).
    pub fn set_keep_in_touch(&self, address: &str, name: &str, days: Option<u32>) -> Result<()> {
        let address = address.trim().to_lowercase();
        anyhow::ensure!(address.contains('@'), "not an address: {address}");
        let now = chrono::Utc::now().timestamp();
        self.update_keep_in_touch(|list| {
            let at = list.iter().position(|c| c.address == address);
            match (days, at) {
                (None, Some(i)) => {
                    list.remove(i);
                }
                (None, None) => {}
                (Some(days), Some(i)) => {
                    list[i].days = days.max(1);
                    if !name.trim().is_empty() {
                        list[i].name = name.trim().to_owned();
                    }
                }
                (Some(days), None) => list.insert(
                    0,
                    Cadence {
                        address: address.clone(),
                        name: name.trim().to_owned(),
                        days: days.max(1),
                        since: now,
                        ..Cadence::default()
                    },
                ),
            }
        })
    }

    /// Puts `address`'s reminder off for `SNOOZE_DAYS`.
    pub fn snooze_keep_in_touch(&self, address: &str) -> Result<()> {
        let now = chrono::Utc::now().timestamp();
        self.change_cadence(address, |c| c.snoozed_until = now + SNOOZE_DAYS * DAY)
    }

    /// You were in touch with `address` now, outside mail.
    pub fn touched_keep_in_touch(&self, address: &str) -> Result<()> {
        let now = chrono::Utc::now().timestamp();
        self.change_cadence(address, |c| {
            c.touched = now;
            c.snoozed_until = 0;
        })
    }

    fn change_cadence(&self, address: &str, f: impl FnOnce(&mut Cadence)) -> Result<()> {
        let address = address.trim().to_lowercase();
        self.update_keep_in_touch(|list| {
            if let Some(c) = list.iter_mut().find(|c| c.address == address) {
                f(c);
            }
        })
    }

    /// Where each person kept in touch with stands, by the mail of every
    /// account; the most overdue first.
    pub fn keep_in_touch_status(&self) -> Result<Vec<Touch>> {
        let accounts: Vec<String> = self
            .store
            .accounts()
            .unwrap_or_default()
            .into_iter()
            .map(|a| a.id)
            .collect();
        let mut out = Vec::new();
        for cadence in self.keep_in_touch() {
            let last_written = self.store.last_written_to(&cadence.address, &accounts)?;
            out.push(Touch {
                due: cadence.due(last_written),
                cadence,
                last_written,
            });
        }
        out.sort_by(|a, b| {
            a.due
                .cmp(&b.due)
                .then_with(|| a.cadence.address.cmp(&b.cadence.address))
        });
        Ok(out)
    }

    /// The people to nudge about now, marked nudged: none of them is
    /// nudged again by this or another process until it's due again.
    /// Returns them (the most overdue first) and everyone's standing.
    pub fn claim_nudges(&self, now: i64) -> Result<(Vec<Touch>, Vec<Touch>)> {
        let all = self.keep_in_touch_status()?;
        let wanted: Vec<Touch> = all.iter().filter(|t| t.nudge(now)).cloned().collect();
        if wanted.is_empty() {
            return Ok((wanted, all));
        }
        let claimed = self.update_keep_in_touch(|list| {
            let mut claimed = Vec::new();
            for t in wanted {
                // Another process may have nudged meanwhile.
                if let Some(c) = list
                    .iter_mut()
                    .find(|c| c.address == t.cadence.address && c.nudged == t.cadence.nudged)
                {
                    c.nudged = now;
                    claimed.push(t);
                }
            }
            claimed
        })?;
        Ok((claimed, all))
    }
}

#[cfg(test)]
#[path = "relationships_tests.rs"]
mod tests;
