//! Calendars over CalDAV (RFC 4791), through `dav`: finding the user's
//! calendars, reading their events in a time range, and saving and
//! removing single events.
use crate::sync::{dav, ical, jcal, tzdist};
use anyhow::{Context, Result, bail, ensure};

mod journal;
mod share;
pub use journal::{
    Journal, JournalRead, MAX_ENTRIES as MAX_JOURNAL_ENTRIES, create_notebook, delete_journal,
    journal_notebooks, parse as parse_journal, read_journals, save_journal,
    to_text as journal_text,
};
pub use share::{Share, availability, find_people, set_availability, share, shares};

/// Where and how to reach a CalDAV server.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Server {
    pub url: String,
    pub user: String,
    /// Calendars kept by one of the mail accounts' JMAP servers (JMAP for
    /// Calendars) instead of a CalDAV server: that account's id here.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub jmap_account: String,
    /// Calendars kept by Exchange, reached through one of the mail
    /// accounts' Microsoft Graph sign-in: that account's id here.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub graph_account: String,
    /// Kept by Exchange Server, reached through one of the mail accounts'
    /// Exchange Web Services sign-in: that account's id here.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub ews_account: String,
    /// The server sends invitations, updates and cancellations for events
    /// you organize (RFC 6638 implicit scheduling), instead of Picacho
    /// emailing them. Only set where the server says it schedules
    /// (`calendar-auto-schedule`); off unless chosen.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub server_schedules: bool,
    /// Signs in as one of the mail accounts does (by its id): with its
    /// OAuth token (RFC 6750 Bearer) where it has one, else its password.
    /// The calendars stay apart from mail all the same; only the sign-in is
    /// shared.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub mail_account: String,
    /// The secret given is an OAuth access token, sent as Bearer.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub bearer: bool,
    /// Calendars kept by Google, reached through the Google Calendar API
    /// with one of the mail accounts' OAuth sign-in: that account's id.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub google_account: String,
    /// Calendars kept by Proton Calendar, reached through a Proton (without
    /// Bridge) mail account's session and keys: that account's id.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub proton_account: String,
    /// Calendars kept by Tuta, reached through a Tuta mail account's
    /// session and keys: that account's id.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub tuta_account: String,
    /// Calendars kept sealed by Pinal Mail, reached through a zero-access
    /// Pinal account's sign-in and keys (`sync::za`): that account's id.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub pinal_account: String,
    /// A subscribed calendar feed (`webcal://` or an `.ics` address): read
    /// whole every `refresh_minutes`, never written.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub feed: bool,
    /// How often a feed is read again, in minutes (0: `feed::DEFAULT_MINUTES`).
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub refresh_minutes: u32,
    /// What the person calls this source (a feed's name), where they said.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub label: String,
    /// A source of tasks alone, not calendars: Microsoft To Do (with
    /// `graph_account`) or Google Tasks (with `google_account`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub tasks_only: bool,
}

fn is_zero_u32(n: &u32) -> bool {
    *n == 0
}

impl Server {
    /// Whether it is reached over CalDAV itself, rather than one of the
    /// APIs a mail account signs in to, or a feed.
    pub fn dav(&self) -> bool {
        !self.feed
            && [
                &self.jmap_account,
                &self.graph_account,
                &self.ews_account,
                &self.google_account,
                &self.proton_account,
                &self.tuta_account,
                &self.pinal_account,
            ]
            .iter()
            .all(|a| a.is_empty())
    }
    /// The mail account it signs in as, if it shares one's sign-in.
    pub fn account(&self) -> Option<&str> {
        [
            &self.mail_account,
            &self.jmap_account,
            &self.graph_account,
            &self.ews_account,
            &self.google_account,
            &self.proton_account,
            &self.tuta_account,
            &self.pinal_account,
        ]
        .into_iter()
        .find(|a| !a.is_empty())
        .map(String::as_str)
    }
}

/// A calendar on the server.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Calendar {
    pub href: String,
    pub name: String,
    pub writable: bool,
    /// Its colour (`#RRGGBB`), where the server keeps one.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub color: String,
    /// Its state when last read, to read only what changed since.
    #[serde(default)]
    pub state: dav::State,
    /// The end of the time range last read whole (Unix seconds); later
    /// syncs read only changes until the range needs to move on.
    #[serde(default)]
    pub read_until: i64,
    /// The kinds of item it takes (`VEVENT`, `VTODO`), where the server
    /// says (supported-calendar-component-set); empty: any.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub components: Vec<String>,
    /// The largest event it takes, in octets (`max-resource-size`); 0
    /// where it doesn't say.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub max_size: u64,
    /// What else the calendar takes (RFC 4791 §5.2.4–§5.2.9).
    #[serde(default, skip_serializing_if = "is_unlimited")]
    pub limits: dav::CalendarLimits,
    /// Where the server takes new events it names itself (RFC 5995
    /// `add-member`), for a server that refuses names chosen here.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub add_member: String,
    /// Its time zone by name (RFC 7809 §5.2 `calendar-timezone-id`).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub timezone_id: String,
    /// The form its events are read and written in, where it takes only
    /// another than iCalendar text: jCal (`application/calendar+json`,
    /// RFC 7265) or xCal (`application/calendar+xml`, RFC 6321). Empty:
    /// `text/calendar`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub data_type: String,
    /// A task service's own list (Exchange's Tasks folder, To Do's and
    /// Google's first list, a JMAP server's default): it can't be renamed
    /// or deleted from Picacho.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub primary: bool,
    /// The account may use it but not share it: someone else's calendar
    /// (Google's below `owner`, Microsoft 365's without `canShare`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub no_sharing: bool,
    /// Left out of free/busy by its owner (RFC 6638 §9.1
    /// `schedule-calendar-transp`): its events don't make the account busy.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub transparent: bool,
    /// Reminders new events in it start with (seconds before the start),
    /// where the server keeps them for the calendar (Tuta's).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub default_alarms: Vec<i64>,
    /// The address its events are copied from, for a calendar subscribed
    /// to on the server (Tuta's); read-only here.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub subscribed_from: String,
}
fn is_unlimited(l: &dav::CalendarLimits) -> bool {
    *l == dav::CalendarLimits::default()
}
fn is_zero(n: &u64) -> bool {
    *n == 0
}

/// An event as kept here: where it is on the server, and its version.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Stored {
    /// The event, or for a repeating one, the series.
    pub event: ical::Event,
    /// A repeating event's occurrences changed or cancelled on their own.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub overrides: Vec<ical::Event>,
    /// The calendar it's in.
    pub calendar: String,
    pub href: String,
    pub etag: String,
    /// Its scheduling version (`Schedule-Tag`, RFC 6638 §3.2), where the
    /// server schedules: guests' answers arriving don't change it, so an
    /// edit is refused only for a change that matters.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub schedule_tag: String,
}

fn client(server: &Server, password: &str, tls: crate::sync::trust::Tls) -> Result<dav::Client> {
    if server.bearer {
        dav::Client::with_token(&server.user, password, tls)
    } else {
        dav::Client::new(&server.user, password, tls)
    }
}

/// Whether the server schedules (RFC 6638 §2: `calendar-auto-schedule` in
/// the DAV header of the calendar home), so it can send invitations itself.
pub fn schedules(server: &Server, password: &str, tls: crate::sync::trust::Tls) -> Result<bool> {
    let c = client(server, password, tls)?;
    let home = c.home(&server.url, "caldav", "calendar-home-set", dav::CALDAV)?;
    Ok(c.compliance(&home)?
        .iter()
        .any(|class| class == "calendar-auto-schedule"))
}

/// Who the account is to the scheduling server (RFC 6638 §2.4.1
/// `calendar-user-address-set`: its addresses, `mailto:` taken off) and
/// where invitations it accepts go (§9.2 `schedule-default-calendar-URL`
/// on the inbox). Either empty where the server doesn't say.
pub fn scheduling_identity(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
) -> Result<(Vec<String>, Option<String>)> {
    let c = client(server, password, tls)?;
    let (_, principal) = c.principal(&dav::start_url(&server.url, "caldav")?)?;
    let addresses = c
        .hrefs(&principal, "calendar-user-address-set", dav::CALDAV)?
        .into_iter()
        .filter_map(|u| {
            let u = u.trim();
            let lower = u.to_ascii_lowercase();
            lower.starts_with("mailto:").then(|| u[7..].to_owned())
        })
        .collect();
    let default = match c.inbox(&server.url) {
        Ok(inbox) => c
            .find_href(&inbox, "schedule-default-calendar-URL", dav::CALDAV)?
            .map(|u| u.to_string()),
        Err(_) => None,
    };
    Ok((addresses, default))
}

/// The account's calendars.
pub fn calendars(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
) -> Result<Vec<Calendar>> {
    let c = client(server, password, tls)?;
    Ok(dav::discover(
        &c,
        &server.url,
        "caldav",
        "calendar",
        "calendar-home-set",
        dav::CALDAV,
    )?
    .into_iter()
    // Calendars for tasks or notes only have no events to show or take,
    // nor those that take neither iCalendar 2.0 nor its JSON or XML form
    // (RFC 4791 §5.2.4, RFC 7265, RFC 6321).
    .filter(|c| {
        (c.components.is_empty() || c.components.iter().any(|k| k == "VEVENT" || k == "VTODO"))
            && data_type_of(&c.limits).is_some()
    })
    .map(|c| Calendar {
        data_type: data_type_of(&c.limits).unwrap_or_default().to_owned(),
        add_member: c
            .add_member
            .as_ref()
            .map(|u| u.to_string())
            .unwrap_or_default(),
        timezone_id: c.timezone_id,
        href: c.href.to_string(),
        name: c.name,
        writable: c.writable,
        color: c.color.chars().take(7).collect(),
        state: dav::State {
            sync_token: c.sync_token,
            ctag: c.ctag,
        },
        read_until: 0,
        components: c.components,
        max_size: c.max_size,
        limits: c.limits,
        primary: false,
        no_sharing: false,
        transparent: c.transparent,
        default_alarms: Vec::new(),
        subscribed_from: String::new(),
    })
    .collect())
}

/// The form a calendar's data is read and written in: iCalendar text
/// where it takes it (`""`), else jCal, else xCal; `None` for none of
/// these.
fn data_type_of(limits: &dav::CalendarLimits) -> Option<&'static str> {
    if limits.takes_icalendar() {
        return Some("");
    }
    let takes = |ty: &str| {
        limits.data.iter().any(|d| {
            let mut w = d.split_whitespace();
            w.next().is_some_and(|t| t.eq_ignore_ascii_case(ty))
                && w.next().is_none_or(|v| v == "2.0")
        })
    };
    if takes(jcal::JCAL_TYPE) {
        Some(jcal::JCAL_TYPE)
    } else if takes(jcal::XCAL_TYPE) {
        Some(jcal::XCAL_TYPE)
    } else {
        None
    }
}

/// A query asking for a calendar's data in its form.
fn query_for(cal: &Calendar, query: &str) -> String {
    query.replace(
        "<c:calendar-data/>",
        &dav::data_element("calendar-data", &cal.data_type),
    )
}

/// The time zone service of a calendar server (RFC 7809 §5.1
/// `timezone-service-set` on the calendar home), opened the first time a
/// calendar names a zone Picacho doesn't know and leaves it undefined.
struct ZoneService<'a> {
    client: &'a dav::Client,
    server: &'a Server,
    tls: crate::sync::trust::Tls,
    service: std::cell::OnceCell<Option<tzdist::Service>>,
}
impl<'a> ZoneService<'a> {
    fn new(client: &'a dav::Client, server: &'a Server, tls: crate::sync::trust::Tls) -> Self {
        Self {
            client,
            server,
            tls,
            service: Default::default(),
        }
    }
    fn service(&self) -> Option<&tzdist::Service> {
        self.service
            .get_or_init(|| {
                let home = self
                    .client
                    .home(&self.server.url, "caldav", "calendar-home-set", dav::CALDAV)
                    .ok()?;
                self.client
                    .hrefs(&home, "timezone-service-set", dav::CALDAV)
                    .ok()?
                    .iter()
                    .filter_map(|h| home.join(h).ok())
                    .find_map(|u| {
                        // The client certificate goes only to the calendar
                        // server's own host; a service elsewhere it names
                        // is asked without it.
                        // Such a service, named by the calendar server, is
                        // never one on this computer or its network.
                        if u.host_str() == home.host_str()
                            && u.port_or_known_default() == home.port_or_known_default()
                        {
                            tzdist::Service::open(u.as_str(), self.tls.clone()).ok()
                        } else {
                            tzdist::Service::open_public(u.as_str(), self.tls.public()).ok()
                        }
                    })
            })
            .as_ref()
    }
    /// A resource read from `cal`: as iCalendar text, with the time zones
    /// it names but doesn't define put in where the service has them.
    fn prepare(&self, cal: &Calendar, mut resource: dav::Resource) -> dav::Resource {
        if !cal.data_type.is_empty()
            && let Ok(text) = jcal::to_text(&cal.data_type, &resource.data)
        {
            resource.data = text;
        }
        if !tzdist::missing_zones(&resource.data).is_empty()
            && let Some(service) = self.service()
        {
            resource.data = tzdist::with_missing_zones(service, &resource.data);
        }
        resource
    }
}

fn stamp(t: i64) -> String {
    chrono::DateTime::from_timestamp(t, 0)
        .unwrap_or_default()
        .format("%Y%m%dT%H%M%SZ")
        .to_string()
}

/// The query for the events overlapping `from`..`to`.
fn range_query(from: i64, to: i64) -> String {
    format!(
        "<?xml version=\"1.0\"?><c:calendar-query xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:prop><d:getetag/><c:schedule-tag/><c:calendar-data/></d:prop><c:filter><c:comp-filter name=\"VCALENDAR\"><c:comp-filter name=\"VEVENT\"><c:time-range start=\"{}\" end=\"{}\"/></c:comp-filter></c:comp-filter></c:filter></c:calendar-query>",
        stamp(from),
        stamp(to)
    )
}

/// The query for tasks: all of them that aren't done (a calendar query
/// filters one component kind at a time, RFC 4791 §9.7.1).
const TASK_QUERY: &str = "<?xml version=\"1.0\"?><c:calendar-query xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:prop><d:getetag/><c:schedule-tag/><c:calendar-data/></d:prop><c:filter><c:comp-filter name=\"VCALENDAR\"><c:comp-filter name=\"VTODO\"><c:prop-filter name=\"COMPLETED\"><c:is-not-defined/></c:prop-filter></c:comp-filter></c:comp-filter></c:filter></c:calendar-query>";

/// The open tasks in `calendars` (VTODO without COMPLETED), soonest due
/// first, then those with no due date.
pub fn tasks(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
    calendars: &[Calendar],
) -> Result<Vec<Stored>> {
    let c = client(server, password, tls.clone())?;
    let zones = ZoneService::new(&c, server, tls);
    let mut out = Vec::new();
    let mut refused = 0;
    let mut last_error = None;
    for cal in calendars {
        let href = url::Url::parse(&cal.href)?;
        // A calendar that keeps no tasks may refuse the query; skip it.
        let found = match c.list(&href, &query_for(cal, TASK_QUERY), "calendar-data") {
            Ok(found) => found,
            Err(e) => {
                refused += 1;
                last_error = Some(e);
                continue;
            }
        };
        out.extend(
            found
                .into_iter()
                .filter_map(|r| stored_task(&cal.href, zones.prepare(cal, r)))
                .filter(|s| !s.event.completed),
        );
    }
    // Every calendar refusing is the server failing, not a lack of tasks.
    if refused > 0
        && refused == calendars.len()
        && let Some(e) = last_error
    {
        return Err(e.context(t!("sync-caldav-the-calendar-server-didnt-list-your")));
    }
    sort_tasks(&mut out);
    Ok(out)
}

/// A query for tasks done since a time (`{since}`: COMPLETED in a
/// time-range, RFC 4791 §9.7.2), or done at all where that's refused.
const DONE_QUERY: &str = "<?xml version=\"1.0\"?><c:calendar-query xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:prop><d:getetag/><c:schedule-tag/><c:calendar-data/></d:prop><c:filter><c:comp-filter name=\"VCALENDAR\"><c:comp-filter name=\"VTODO\"><c:prop-filter name=\"COMPLETED\">{range}</c:prop-filter></c:comp-filter></c:comp-filter></c:filter></c:calendar-query>";

/// The tasks in `calendars` done since `since` (Unix seconds), newest first.
/// A server that can't pick them by when (a time-range on COMPLETED) is
/// asked for every done task, and the recent ones kept. Calendars that
/// refuse are skipped: what was done is no reason to fail.
pub fn completed_tasks(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
    calendars: &[Calendar],
    since: i64,
) -> Result<Vec<Stored>> {
    let c = client(server, password, tls.clone())?;
    let zones = ZoneService::new(&c, server, tls);
    let start = chrono::DateTime::from_timestamp(since, 0)
        .unwrap_or_default()
        .format("%Y%m%dT%H%M%SZ")
        .to_string();
    let ranged = DONE_QUERY.replace("{range}", &format!("<c:time-range start=\"{start}\"/>"));
    let any = DONE_QUERY.replace("{range}", "");
    let mut out = Vec::new();
    for cal in calendars {
        let href = url::Url::parse(&cal.href)?;
        let Ok(found) = c
            .list(&href, &query_for(cal, &ranged), "calendar-data")
            .or_else(|_| c.list(&href, &query_for(cal, &any), "calendar-data"))
        else {
            continue;
        };
        out.extend(
            found
                .into_iter()
                .filter_map(|r| stored_task(&cal.href, zones.prepare(cal, r)))
                .filter(|s| {
                    s.event.completed
                        && s.event.completed_at >= since
                        && s.event.recurrence.is_empty()
                }),
        );
    }
    out.sort_by_key(|s| std::cmp::Reverse(s.event.completed_at));
    Ok(out)
}

/// Tasks soonest due first; those with no due date (0) last, by name.
pub fn sort_tasks(tasks: &mut [Stored]) {
    tasks.sort_by(|a, b| {
        let due = |s: &Stored| {
            if s.event.start == 0 {
                i64::MAX
            } else {
                s.event.start
            }
        };
        due(a)
            .cmp(&due(b))
            .then_with(|| a.event.summary.cmp(&b.event.summary))
    });
}

/// A resource's task (VTODO), if it holds one.
fn stored_task(cal: &str, resource: dav::Resource) -> Option<Stored> {
    let event = ical::parse_tasks(&resource.data).into_iter().next()?;
    Some(Stored {
        event,
        overrides: Vec::new(),
        calendar: cal.to_owned(),
        href: resource.href.to_string(),
        etag: resource.etag,
        schedule_tag: resource.schedule_tag,
    })
}

/// When `attendees` are busy over `from`..`to`, asked of the account's
/// scheduling outbox (RFC 6638 §5: a POST of a VFREEBUSY request). The
/// servers that schedule answer for their own users, and often others'.
pub fn free_busy(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
    organizer: &str,
    attendees: &[String],
    from: i64,
    to: i64,
) -> Result<Vec<ical::FreeBusy>> {
    let c = client(server, password, tls)?;
    let outbox = c.outbox(&server.url)?;
    let body = ical::free_busy_request(organizer, attendees, from, to);
    let text = c.post(
        &outbox,
        "text/calendar; charset=utf-8",
        body,
        &format!("mailto:{organizer}"),
        attendees,
    )?;
    let answers = schedule_response(&text)?;
    let mut out = Vec::new();
    let mut unknown = Vec::new();
    for a in answers {
        if a.delivered() {
            out.extend(ical::parse_free_busy(&a.calendar_data));
        } else {
            unknown.push(a.recipient);
        }
    }
    // Nobody answered: say why rather than show everyone free.
    ensure!(
        !out.is_empty() || unknown.is_empty(),
        t!(
            "sync-caldav-the-server-couldnt-say-when-free",
            people = unknown.join(", "),
            count = unknown.len()
        )
    );
    Ok(out)
}

/// One recipient's part of a scheduling answer (RFC 6638 §5.1.2).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ScheduleAnswer {
    /// Who, as an address (`mailto:` taken off).
    pub recipient: String,
    /// `request-status` (RFC 5545 §3.8.8.3): its code (`2.0`, `3.7`…) and
    /// text.
    pub code: String,
    pub status: String,
    /// What the server answered for them (a VFREEBUSY), where it did.
    pub calendar_data: String,
}
impl ScheduleAnswer {
    /// RFC 5545 §3.8.8.3: class 2 is success; 1 pending.
    pub fn delivered(&self) -> bool {
        self.code.starts_with('2') || self.code.starts_with('1')
    }
}

/// A `schedule-response` (RFC 6638 §10.2): each `response`'s recipient,
/// request-status and calendar-data.
pub fn schedule_response(text: &str) -> Result<Vec<ScheduleAnswer>> {
    let doc = roxmltree::Document::parse(text)
        .with_context(|| t!("sync-caldav-the-servers-answer-couldnt-be-read"))?;
    let in_caldav = |n: &roxmltree::Node, name: &str| {
        n.tag_name().name() == name && n.tag_name().namespace() == Some(dav::CALDAV)
    };
    let mut out = Vec::new();
    for response in doc.descendants().filter(|n| in_caldav(n, "response")) {
        let child = |name: &str| response.children().find(|c| in_caldav(c, name));
        let recipient = child("recipient")
            .and_then(|r| {
                r.descendants().find(|h| {
                    h.tag_name().name() == "href" && h.tag_name().namespace() == Some(dav::DAV)
                })
            })
            .and_then(|h| h.text())
            .unwrap_or_default()
            .trim();
        let recipient = recipient
            .strip_prefix("mailto:")
            .or_else(|| recipient.strip_prefix("MAILTO:"))
            .unwrap_or(recipient)
            .to_owned();
        // "2.0;Success": the code, then its text.
        let status = child("request-status")
            .and_then(|s| s.text())
            .unwrap_or_default()
            .trim();
        let (code, words) = status.split_once(';').unwrap_or((status, ""));
        out.push(ScheduleAnswer {
            recipient,
            code: code.trim().to_owned(),
            status: words.trim().to_owned(),
            calendar_data: child("calendar-data")
                .and_then(|d| d.text())
                .unwrap_or_default()
                .to_owned(),
        });
    }
    Ok(out)
}

/// When the account is busy in `calendars` over `from`..`to`, by each
/// calendar's free-busy-query REPORT (RFC 4791 §7.10): the server works
/// out the busy time itself, repeats and all, and gives only the periods,
/// not the events. Periods from every calendar, merged and in order; time
/// outside working hours (BUSY-UNAVAILABLE) as `away`.
pub fn own_free_busy(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
    calendars: &[Calendar],
    from: i64,
    to: i64,
) -> Result<ical::FreeBusy> {
    ensure!(
        to > from,
        t!("sync-caldav-the-time-asked-about-ends-before")
    );
    let c = client(server, password, tls)?;
    let body = format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?><c:free-busy-query xmlns:c=\"{}\"><c:time-range start=\"{}\" end=\"{}\"/></c:free-busy-query>",
        dav::CALDAV,
        stamp(from),
        stamp(to)
    );
    let (mut busy, mut away) = (Vec::new(), Vec::new());
    // Calendars marked transparent (RFC 6638 §9.1) don't count for free/busy.
    for cal in calendars.iter().filter(|c| {
        !c.transparent && (c.components.is_empty() || c.components.iter().any(|k| k == "VEVENT"))
    }) {
        // RFC 4791 §7.10: a 200 with a text/calendar VFREEBUSY.
        let text = c.report_text(&url::Url::parse(&cal.href)?, &body)?;
        for f in ical::parse_free_busy(&text) {
            busy.extend(f.busy);
            away.extend(f.away);
        }
    }
    let merged = |mut periods: Vec<(i64, i64)>| {
        periods.sort();
        let mut out: Vec<(i64, i64)> = Vec::new();
        for (start, end) in periods {
            match out.last_mut() {
                Some(last) if start <= last.1 => last.1 = last.1.max(end),
                _ => out.push((start, end)),
            }
        }
        out
    };
    Ok(ical::FreeBusy {
        attendee: String::new(),
        busy: merged(busy),
        away: merged(away),
    })
}

/// A resource's events as kept: the series (or single event) and its
/// changed occurrences. Resources with no event (a task) give none.
fn stored(cal: &str, resource: dav::Resource) -> Option<Stored> {
    // A repeating event's changed occurrences share its resource:
    // the series is the one without a RECURRENCE-ID.
    let mut events = ical::parse(&resource.data).events;
    // Tasks are kept apart (`tasks`); a calendar holding both lists events here.
    events.retain(|e| !e.task);
    let series = events
        .iter()
        .position(|e| e.recurrence_id.is_none())
        .unwrap_or(0);
    if events.is_empty() {
        return None;
    }
    let event = events.remove(series);
    Some(Stored {
        event,
        overrides: events,
        calendar: cal.to_owned(),
        href: resource.href.to_string(),
        etag: resource.etag,
        schedule_tag: resource.schedule_tag,
    })
}

/// The events of `calendars` that overlap `from`..`to` (Unix seconds).
#[cfg(test)]
pub fn events(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
    calendars: &[Calendar],
    from: i64,
    to: i64,
) -> Result<Vec<Stored>> {
    let c = client(server, password, tls.clone())?;
    let zones = ZoneService::new(&c, server, tls);
    let query = range_query(from, to);
    let mut out = Vec::new();
    for cal in calendars {
        let href = url::Url::parse(&cal.href)?;
        out.extend(
            c.list(&href, &query_for(cal, &query), "calendar-data")?
                .into_iter()
                .filter_map(|r| stored(&cal.href, zones.prepare(cal, r))),
        );
    }
    out.sort_by_key(|s| s.event.start);
    Ok(out)
}

/// How much further than asked a whole read goes, so the syncs after it
/// can read only changes for a while before the range must move on.
const MARGIN: i64 = 30 * 86_400;

/// Reads `calendars`' events overlapping `from`..`to`, downloading only
/// what changed since `previous` (the calendars as last read) and `known`
/// (the events read then) where the server can say: an unchanged ctag or
/// sync token costs nothing, a sync token gives just the changes. A
/// calendar read whole is read `MARGIN` further ahead. Returns the
/// calendars with their new state, and every event.
pub fn sync(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
    calendars: &[Calendar],
    previous: &[Calendar],
    known: &[Stored],
    (from, to): (i64, i64),
) -> Result<(Vec<Calendar>, Vec<Stored>)> {
    let c = client(server, password, tls.clone())?;
    let zones = ZoneService::new(&c, server, tls);
    let mut out = Vec::new();
    let mut cals = Vec::with_capacity(calendars.len());
    for cal in calendars {
        // A calendar only for tasks has no events to ask about (its tasks
        // are read by `tasks`).
        if !cal.components.is_empty() && !cal.components.iter().any(|k| k == "VEVENT") {
            cals.push(cal.clone());
            continue;
        }
        let href = url::Url::parse(&cal.href)?;
        let before = previous
            .iter()
            .find(|p| p.href == cal.href)
            .filter(|p| p.read_until >= to);
        let kept_events: Vec<&Stored> = known.iter().filter(|s| s.calendar == cal.href).collect();
        let collection = dav::Collection {
            href: href.clone(),
            name: cal.name.clone(),
            writable: cal.writable,
            components: Vec::new(),
            color: cal.color.clone(),
            sync_token: cal.state.sync_token.clone(),
            ctag: cal.state.ctag.clone(),
            max_size: 0,
            vcard_versions: Vec::new(),
            limits: cal.limits.clone(),
            add_member: None,
            timezone_id: String::new(),
            address_types: Vec::new(),
            transparent: false,
        };
        // RFC 4791 §5.2.6–§5.2.7: a time range outside the calendar's
        // dates is refused (min-date-time, max-date-time).
        let (q_from, q_to) = cal.limits.clamp(from, to + MARGIN);
        let query = query_for(cal, &range_query(q_from, q_to));
        let read = dav::read_collection(
            &c,
            &collection,
            before.map(|p| &p.state),
            &kept_events
                .iter()
                .map(|s| (s.href.clone(), s.etag.clone()))
                .collect::<Vec<_>>(),
            |c| c.list(&href, &query, "calendar-data"),
            |c, hrefs| {
                c.multiget_as(
                    &href,
                    "calendar-multiget",
                    dav::CALDAV,
                    "calendar-data",
                    &cal.data_type,
                    hrefs,
                )
            },
        )?;
        let whole = read.whole;
        out.extend(
            kept_events
                .into_iter()
                .filter(|s| read.kept.contains(&s.href))
                .cloned(),
        );
        out.extend(
            read.fetched
                .into_iter()
                .filter_map(|r| stored(&cal.href, zones.prepare(cal, r))),
        );
        cals.push(Calendar {
            state: read.state,
            read_until: if whole {
                to + MARGIN
            } else {
                before.map_or(0, |p| p.read_until)
            },
            ..cal.clone()
        });
    }
    out.sort_by_key(|s| s.event.start);
    Ok((cals, out))
}

/// Makes a calendar named `name` in the account's calendar home, with
/// `setup`'s description and time zone (RFC 4791 §5.3.1).
pub fn create_calendar(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
    name: &str,
    color: &str,
    setup: &dav::CollectionSetup,
) -> Result<Calendar> {
    let c = client(server, password, tls)?;
    let home = c.home(&server.url, "caldav", "calendar-home-set", dav::CALDAV)?;
    let href = dav::new_href(&home, &uuid::Uuid::new_v4().to_string(), "x")?;
    // A collection: the path without the extension, ending in '/'.
    let href = url::Url::parse(&format!("{}/", href.as_str().trim_end_matches(".x")))?;
    // RFC 7809 §5.2: a server with time zones by reference takes the
    // calendar's zone by name.
    let mut setup = setup.clone();
    if setup.timezone.is_some() {
        setup.timezone_by_id = c
            .compliance(&home)
            .is_ok_and(|classes| classes.iter().any(|k| k == "calendar-no-timezone"));
    }
    c.make_collection_with(&href, true, name, color, &setup)?;
    Ok(Calendar {
        href: href.to_string(),
        name: name.to_owned(),
        writable: true,
        color: color.to_owned(),
        timezone_id: if setup.timezone_by_id {
            setup.timezone.clone().unwrap_or_default()
        } else {
            String::new()
        },
        ..Default::default()
    })
}

/// Whether `stored` fits `limits` (RFC 4791 §5.2.6–§5.2.9), checked
/// before it is sent: the server would refuse it with a precondition
/// (`min-date-time`, `max-instances`, `max-attendees-per-instance`) that
/// says less.
pub fn check_limits(limits: &dav::CalendarLimits, stored: &Stored) -> Result<()> {
    let events = std::iter::once(&stored.event).chain(&stored.overrides);
    // RFC 7529 §10.1: a repeat in a calendar system the calendar doesn't
    // take is refused (`supported-rscale`).
    if !limits.rscales.is_empty() {
        for e in std::iter::once(&stored.event).chain(&stored.overrides) {
            if let Some(scale) = ical::Rule::parse(&e.recurrence)
                .map(|r| r.rscale)
                .filter(|r| !r.is_empty())
            {
                ensure!(
                    limits.rscales.contains(&scale),
                    t!(
                        "sync-caldav-this-calendar-cant-repeat-events-in",
                        calendar = scale.to_lowercase()
                    )
                );
            }
        }
    }
    if let Some(most) = limits.max_attendees {
        let guests = events.clone().map(|e| e.attendees.len()).max().unwrap_or(0) as u64;
        ensure!(
            guests <= most,
            t!(
                "sync-caldav-this-calendar-takes-at-most-guests",
                most = most
            )
        );
    }
    for e in events.filter(|e| e.start != 0) {
        let (from, to) = limits.clamp(e.start, e.end.max(e.start));
        ensure!(
            from == e.start && to == e.end.max(e.start),
            t!("sync-caldav-this-calendar-doesnt-take-events-at")
        );
    }
    if let Some(most) = limits.max_instances
        && (!stored.event.recurrence.is_empty() || !stored.event.rdates.is_empty())
    {
        // Counted over the calendar's dates, or a century: a rule without
        // an end is past any limit.
        let to = limits
            .max_time
            .unwrap_or(stored.event.start + 100 * 366 * 86_400);
        let count = ical::occurrences(&stored.event, &[], stored.event.start, to).len() as u64
            + stored.event.exdates.len() as u64;
        ensure!(
            count <= most,
            t!(
                "sync-caldav-this-calendar-takes-at-most-repeats",
                most = most
            )
        );
    }
    Ok(())
}

/// Saves an event: new in `calendar`, or a change to the one at its href.
/// `server_schedules_this`: with `Server::server_schedules`, the server
/// sends this one's invitations (an event organized here); otherwise
/// every ORGANIZER and ATTENDEE is marked for Picacho to schedule.
pub fn save(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
    calendar: &str,
    stored: &Stored,
    server_schedules_this: bool,
    target: Option<&Calendar>,
) -> Result<Stored> {
    let max_size = target.map(|t| t.max_size);
    let data_type = target.map_or("", |t| t.data_type.as_str());
    ensure!(
        !stored.event.uid.is_empty(),
        t!("sync-caldav-the-event-has-no-identifier")
    );
    let c = client(server, password, tls)?;
    let href = if stored.href.is_empty() {
        dav::new_href(&url::Url::parse(calendar)?, &stored.event.uid, "ics")?
    } else {
        url::Url::parse(&stored.href)?
    };
    let text = if stored.event.task {
        // Changed in place, keeping what other apps set on it.
        ical::task_to_store(&stored.event)
    } else if stored.overrides.is_empty() {
        ical::to_store(&stored.event)
    } else {
        ical::to_store_all(&stored.event, &stored.overrides)
    };
    // Picacho emails invitations and answers itself (iMIP), so the server
    // mustn't send them again; unless the server is asked to schedule, in
    // which case it sends them and Picacho doesn't.
    let text = if server.server_schedules && server_schedules_this {
        text
    } else {
        ical::scheduled_by_client(&text)
    };
    // RFC 6638 §3.2.3: SCHEDULE-STATUS is the server's.
    let text = ical::without_schedule_status(&text);
    if let Some(max) = max_size.filter(|m| *m > 0)
        && text.len() as u64 > max
    {
        bail!(t!(
            "sync-caldav-this-event-is-too-large-for",
            kilobytes = max / 1024
        ));
    }
    // A calendar taking only jCal or xCal (RFC 7265, RFC 6321) is
    // written in that form.
    let (content_type, body) = if data_type.is_empty() {
        ("text/calendar; charset=utf-8", text)
    } else {
        (data_type, jcal::from_text(data_type, &text)?)
    };
    // With a Schedule-Tag, only a change that matters stops the write; a
    // guest's answer arriving meanwhile doesn't (RFC 6638 §3.2.10).
    let written = match c.put_written(
        &href,
        content_type,
        &stored.etag,
        &stored.schedule_tag,
        body.clone(),
    ) {
        // A server that won't take a name chosen here (403, 405, 409)
        // names a new event itself, POSTed to its add-member URL (RFC
        // 5995 §3.3).
        Err(e)
            if stored.href.is_empty()
                && refuses_name(&e)
                && let Some(add) = target
                    .map(|t| t.add_member.as_str())
                    .filter(|a| !a.is_empty())
                    .and_then(|a| url::Url::parse(a).ok()) =>
        {
            c.post_member(&add, content_type, body)?
        }
        other => other?,
    };
    let href = written.href.clone().unwrap_or(href);
    // RFC 8144 §3.2: the event as the server stored it, where it said
    // (it may add to it: attendees' scheduling status, a UID it chose).
    let kept = written.stored.as_deref().and_then(|data| {
        let data = jcal::to_text(content_type, data).ok()?;
        stored_any(calendar, &href, &data, stored.event.task)
    });
    let (event, overrides) = match kept {
        Some((event, overrides)) => (event, overrides),
        None => (stored.event.clone(), stored.overrides.clone()),
    };
    Ok(Stored {
        event,
        overrides,
        calendar: calendar.to_owned(),
        href: href.to_string(),
        etag: written.etag,
        schedule_tag: written.schedule_tag,
    })
}

/// Whether a PUT was refused for its name: the server picks names itself.
fn refuses_name(e: &anyhow::Error) -> bool {
    e.is::<dav::Forbidden>()
        || e.downcast_ref::<dav::Answered>()
            .is_some_and(|a| matches!(a.status().as_u16(), 405 | 409))
}

/// The event (or task) in stored data, and a series' changed occurrences.
fn stored_any(
    calendar: &str,
    href: &url::Url,
    data: &str,
    task: bool,
) -> Option<(ical::Event, Vec<ical::Event>)> {
    let resource = dav::Resource {
        href: href.clone(),
        etag: String::new(),
        data: data.to_owned(),
        schedule_tag: String::new(),
    };
    let s = if task {
        stored_task(calendar, resource)?
    } else {
        stored(calendar, resource)?
    };
    Some((s.event, s.overrides))
}

/// Renames a calendar, and changes its colour (empty: as it is).
pub fn rename_calendar(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
    href: &str,
    name: &str,
    color: &str,
) -> Result<()> {
    ensure!(
        !name.trim().is_empty(),
        t!("sync-caldav-give-the-calendar-a-name")
    );
    client(server, password, tls)?.rename_collection(&url::Url::parse(href)?, name.trim(), color)
}

/// Deletes a calendar and its events from the server.
pub fn delete_calendar(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
    href: &str,
) -> Result<()> {
    client(server, password, tls)?.delete_collection(&url::Url::parse(href)?)
}

/// The account's storage on the calendar server, used and left in
/// octets, where it says (RFC 4331).
pub fn quota(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
) -> Result<Option<(u64, u64)>> {
    let c = client(server, password, tls)?;
    let home = c.home(&server.url, "caldav", "calendar-home-set", dav::CALDAV)?;
    c.quota(&home)
}

/// What the server delivered to the scheduling inbox (RFC 6638 §4): with
/// the server scheduling, invitations and answers from others arrive
/// here rather than by mail. Each is (its href and ETag, the iTIP object).
pub fn inbox(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
) -> Result<Vec<dav::Resource>> {
    let c = client(server, password, tls)?;
    let inbox = c.inbox(&server.url)?;
    const ALL: &str = "<?xml version=\"1.0\"?><c:calendar-query xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:prop><d:getetag/><c:schedule-tag/><c:calendar-data/></d:prop><c:filter><c:comp-filter name=\"VCALENDAR\"/></c:filter></c:calendar-query>";
    // In the form the inbox takes, as a calendar's are read (jCal or
    // xCal where it takes no iCalendar text), asked once per inbox.
    let data_type = inbox_data_type(&c, &inbox);
    let query = ALL.replace(
        "<c:calendar-data/>",
        &dav::data_element("calendar-data", data_type),
    );
    let mut items = c.list(&inbox, &query, "calendar-data")?;
    if !data_type.is_empty() {
        for item in &mut items {
            if let Ok(text) = jcal::to_text(data_type, &item.data) {
                item.data = text;
            }
        }
    }
    Ok(items)
}

/// The form the scheduling inbox at `inbox` takes its data in
/// (`data_type_of`), from its `supported-calendar-data`; iCalendar text
/// where it doesn't say or can't be asked. Kept for the process.
fn inbox_data_type(c: &dav::Client, inbox: &url::Url) -> &'static str {
    use std::collections::HashMap;
    use std::sync::{LazyLock, Mutex};
    static KNOWN: LazyLock<Mutex<HashMap<String, &'static str>>> = LazyLock::new(Default::default);
    if let Some(known) = KNOWN
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(inbox.as_str())
    {
        return known;
    }
    // Not asked again only once the inbox answered.
    let Ok(data) = c.supported_calendar_data(inbox) else {
        return "";
    };
    let found = data_type_of(&dav::CalendarLimits {
        data,
        ..Default::default()
    })
    .unwrap_or("");
    let mut known = KNOWN.lock().unwrap_or_else(|e| e.into_inner());
    // Bounded: inboxes are servers' to name.
    if known.len() >= 256 {
        known.clear();
    }
    known.insert(inbox.as_str().to_owned(), found);
    found
}

/// Removes a handled message from the scheduling inbox.
pub fn remove_from_inbox(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
    item: &dav::Resource,
) -> Result<()> {
    client(server, password, tls)?.delete(&item.href, &item.etag)
}

/// Attaches a file to an event where the calendar keeps attachments itself
/// (managed attachments, RFC 8607), or replaces the one with MANAGED-ID
/// `replacing`. `occurrence`: only that one of a repeating event (§3.4
/// `rid`). Returns the event's new ETag; the server changes the ATTACH in
/// it, so read the event again to show it.
pub fn attach(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
    stored: &Stored,
    path: &std::path::Path,
    replacing: Option<&str>,
    occurrence: Option<i64>,
) -> Result<String> {
    ensure!(
        !stored.href.is_empty(),
        t!("sync-caldav-save-the-event-before-attaching-files")
    );
    let c = client(server, password, tls)?;
    let calendar = url::Url::parse(&stored.calendar)?;
    ensure!(
        c.manages_attachments(&calendar)?,
        t!("sync-caldav-this-calendar-server-cant-keep-attachments")
    );
    // RFC 8607 §6: the server's limits, said before the file is sent.
    let (most_size, most_count) = c.attachment_limits(&calendar).unwrap_or((None, None));
    // Servers refuse large files anyway; don't read a huge one into memory.
    const MOST: u64 = 100 * 1024 * 1024;
    let most = most_size.map_or(MOST, |m| m.min(MOST));
    let size = std::fs::metadata(path)?.len();
    ensure!(
        size <= most,
        if most >= 1 << 20 {
            t!(
                "sync-caldav-this-file-is-too-large-to-mb",
                megabytes = most >> 20
            )
        } else {
            t!(
                "sync-caldav-this-file-is-too-large-to-kb",
                kilobytes = (most >> 10).max(1)
            )
        }
    );
    if let Some(n) = most_count.filter(|_| replacing.is_none()) {
        ensure!(
            (stored
                .event
                .attachments()
                .iter()
                .filter(|a| !a.managed_id.is_empty())
                .count() as u64)
                < n,
            t!("sync-caldav-this-event-has-as-many-attachments", most = n)
        );
    }
    let data = bytes::Bytes::from(std::fs::read(path)?);
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("attachment")
        .to_owned();
    let kind = mime_guess::from_path(path)
        .first_or_octet_stream()
        .to_string();
    let change = match replacing {
        Some(managed_id) => dav::AttachmentChange::Update {
            managed_id,
            name: &name,
            content_type: &kind,
            data,
        },
        None => dav::AttachmentChange::Add {
            name: &name,
            content_type: &kind,
            data,
        },
    };
    let rids = occurrence
        .map(|at| vec![rid(&stored.event, at)])
        .unwrap_or_default();
    Ok(c.attachment(
        &url::Url::parse(&stored.href)?,
        &stored.etag,
        &change,
        &rids,
    )?
    .etag)
}

/// Removes a managed attachment (RFC 8607 §3.6) from an event, or from
/// only `occurrence` of a repeating one. Returns the event's new ETag.
pub fn remove_attachment(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
    stored: &Stored,
    managed_id: &str,
    occurrence: Option<i64>,
) -> Result<String> {
    ensure!(
        !managed_id.is_empty(),
        t!("sync-caldav-this-attachment-isnt-kept-by-the")
    );
    let c = client(server, password, tls)?;
    let rids = occurrence
        .map(|at| vec![rid(&stored.event, at)])
        .unwrap_or_default();
    Ok(c.attachment(
        &url::Url::parse(&stored.href)?,
        &stored.etag,
        &dav::AttachmentChange::Remove { managed_id },
        &rids,
    )?
    .etag)
}

/// An occurrence's RECURRENCE-ID as RFC 8607 §3.4's `rid` writes it: UTC,
/// or a date for all-day events.
fn rid(series: &ical::Event, at: i64) -> String {
    let t = chrono::DateTime::from_timestamp(at, 0).unwrap_or_default();
    if series.all_day {
        t.format("%Y%m%d").to_string()
    } else {
        t.format("%Y%m%dT%H%M%SZ").to_string()
    }
}

/// Moves an event to the calendar `target` on the same server (MOVE, RFC
/// 4918 §9.9; RFC 4791 §5.3.3 has the server check the target takes it).
/// Returns it as kept there.
pub fn move_event(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
    stored: &Stored,
    target: &str,
) -> Result<Stored> {
    let from = url::Url::parse(&stored.href)?;
    let name = from
        .path_segments()
        .and_then(|mut s| s.next_back())
        .filter(|n| !n.is_empty())
        .with_context(|| t!("sync-caldav-this-event-has-no-resource-name"))?;
    let mut to = url::Url::parse(target)?;
    if !to.path().ends_with('/') {
        to.set_path(&format!("{}/", to.path()));
    }
    let c = client(server, password, tls)?;
    // RFC 5842 §6: a server that binds moves the event itself, unchanged
    // (its ETag and properties stay), where MOVE may copy and delete. Asked
    // once per server in a run.
    if binds(&c, &to)
        && from.origin() == to.origin()
        && let Ok(segment) = percent_encoding::percent_decode_str(name).decode_utf8()
    {
        let collection = url::Url::parse(target)?;
        let moved = c.rebind(&collection, &segment, &from)?;
        let (etag, schedule_tag) = c.etag_of(&moved).unwrap_or_default();
        return Ok(Stored {
            calendar: target.to_owned(),
            href: moved.to_string(),
            etag,
            schedule_tag: if schedule_tag.is_empty() {
                stored.schedule_tag.clone()
            } else {
                schedule_tag
            },
            ..stored.clone()
        });
    }
    let to = to.join(name)?;
    let etag = c.transfer(&from, &to, &stored.etag, false)?;
    Ok(Stored {
        calendar: target.to_owned(),
        href: to.to_string(),
        etag,
        ..stored.clone()
    })
}

/// Whether the server at `url` binds (RFC 5842 §8.1), asked once per
/// server in a run.
fn binds(c: &dav::Client, url: &url::Url) -> bool {
    classes(c, url).is_some_and(|k| k.iter().any(|c| c == "bind"))
}

/// The compliance classes of the server at `url` (its DAV header), asked
/// once per server in a run; `None` where it couldn't be asked (asked
/// again next time).
fn classes(c: &dav::Client, url: &url::Url) -> Option<Vec<String>> {
    use std::collections::HashMap;
    use std::sync::{LazyLock, Mutex};
    /// The most servers remembered: past them, all are asked again.
    const MOST: usize = 64;
    static KNOWN: LazyLock<Mutex<HashMap<String, Vec<String>>>> = LazyLock::new(Default::default);
    let origin = url.origin().ascii_serialization();
    if let Some(known) = KNOWN.lock().unwrap_or_else(|e| e.into_inner()).get(&origin) {
        return Some(known.clone());
    }
    let found = c.compliance(url).ok()?;
    let mut known = KNOWN.lock().unwrap_or_else(|e| e.into_inner());
    if known.len() >= MOST {
        known.clear();
    }
    known.insert(origin, found.clone());
    Some(found)
}

/// What a calendar's server lets an event's editor do besides saving it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EditSupport {
    /// Lock it while it's edited (RFC 4918 §18.2, class 2).
    pub locks: bool,
    /// Show it in more than one calendar (RFC 5842 §8.1, BIND).
    pub binds: bool,
}

/// What the server of `calendar` lets an editor do (`EditSupport`).
pub fn edit_support(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
    calendar: &str,
) -> Result<EditSupport> {
    let at = url::Url::parse(calendar)?;
    let c = client(server, password, tls)?;
    let found = classes(&c, &at).with_context(|| {
        t!(
            "sync-dav-couldnt-reach",
            host = at.host_str().unwrap_or(t!("sync-dav-the-server"))
        )
    })?;
    Ok(EditSupport {
        locks: found.iter().any(|k| k == "2"),
        binds: found.iter().any(|k| k == "bind"),
    })
}

/// What locking an event while it's edited came to (`lock_event`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Locking {
    /// Held here: requests to it submit the lock (`dav::locks`).
    Held(dav::Lock),
    /// Someone else holds a lock on it.
    Taken,
    /// The server doesn't lock it.
    Unsupported,
}

/// Locks the event at `href` for writing while it's edited (RFC 4918
/// §9.10) for `seconds`, `owner` telling other clients who holds it; once
/// held, every request to it here submits the lock.
pub fn lock_event(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
    href: &str,
    owner: &str,
    seconds: u32,
) -> Result<Locking> {
    let at = url::Url::parse(href)?;
    let c = client(server, password, tls)?;
    match c.lock(&at, owner, seconds) {
        Ok(lock) => {
            dav::locks::hold(&at, &lock.token);
            Ok(Locking::Held(lock))
        }
        Err(e) if e.is::<dav::Locked>() => Ok(Locking::Taken),
        // RFC 4918 §9.10: a resource that can't be locked.
        Err(e)
            if e.downcast_ref::<dav::Answered>()
                .is_some_and(|a| matches!(a.status().as_u16(), 405 | 501)) =>
        {
            Ok(Locking::Unsupported)
        }
        Err(e) => Err(e),
    }
}

/// Keeps the lock `token` on the event at `href` for `seconds` more,
/// returning how long the server keeps it. A lock the server no longer
/// has (`lock_lost`) is no longer submitted.
pub fn refresh_event_lock(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
    href: &str,
    token: &str,
    seconds: u32,
) -> Result<Option<u32>> {
    let at = url::Url::parse(href)?;
    let c = client(server, password, tls)?;
    c.refresh_lock(&at, token, seconds).inspect_err(|e| {
        if lock_lost(e) {
            dav::locks::forget(&at, token);
        }
    })
}

/// Whether a lock's refresh failing says the server answered (it no longer
/// has the lock), rather than that it couldn't be reached now or was busy
/// (the lock may still be there, and is still submitted).
pub fn lock_lost(e: &anyhow::Error) -> bool {
    e.downcast_ref::<reqwest::Error>().is_none() && !e.is::<dav::Busy>()
}

/// Releases the lock `token` on the event at `href` (RFC 4918 §9.11),
/// which requests here stop submitting first. One the server no longer
/// has is released already.
pub fn unlock_event(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
    href: &str,
    token: &str,
) -> Result<()> {
    let at = url::Url::parse(href)?;
    dav::locks::forget(&at, token);
    let c = client(server, password, tls)?;
    match c.unlock(&at, token) {
        Ok(()) => Ok(()),
        Err(e)
            if e.is::<dav::NotFound>()
                || e.downcast_ref::<dav::Answered>()
                    .is_some_and(|a| a.status().as_u16() == 409) =>
        {
            Ok(())
        }
        Err(e) => Err(e),
    }
}

/// Shows the event `stored` in the calendar `target` too, on the same
/// server (BIND, RFC 5842 §4): the same resource in both, so a change in
/// one is the other's; nothing is copied. Returns it as listed there.
pub fn bind_event(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
    stored: &Stored,
    target: &str,
) -> Result<Stored> {
    let from = url::Url::parse(&stored.href)?;
    let collection = url::Url::parse(target)?;
    ensure!(
        matches!(collection.scheme(), "https" | "http") && from.origin() == collection.origin(),
        t!("sync-dav-a-copy-or-move-stays-on")
    );
    let c = client(server, password, tls)?;
    let segment = dav::last_segment(&from)?;
    let bound = c.bind(&collection, &segment, &from).map_err(|e| {
        // RFC 5842 §8.1: a server that doesn't bind.
        if e.downcast_ref::<dav::Answered>()
            .is_some_and(|a| matches!(a.status().as_u16(), 405 | 501))
        {
            anyhow::anyhow!(t!("sync-caldav-this-calendar-server-cant-show-one-event"))
        } else {
            e
        }
    })?;
    // The same resource: the same ETag, where the server doesn't say.
    let (etag, schedule_tag) = c.etag_of(&bound).unwrap_or_default();
    Ok(Stored {
        calendar: target.to_owned(),
        href: bound.to_string(),
        etag: if etag.is_empty() {
            stored.etag.clone()
        } else {
            etag
        },
        schedule_tag: if schedule_tag.is_empty() {
            stored.schedule_tag.clone()
        } else {
            schedule_tag
        },
        ..stored.clone()
    })
}

/// Whether two listings of an event (the same UID) look like bindings of
/// one resource without asking the server: the same strong ETag, which
/// separate copies (another resource each) don't share.
pub fn same_version(a: &Stored, b: &Stored) -> bool {
    !a.etag.is_empty() && !a.etag.starts_with("W/") && a.etag == b.etag
}

/// Which of `others` (listings of `first`'s UID in other calendars) are
/// bindings of `first`'s resource (RFC 5842), rather than separate copies:
/// by `resource-id` (§3.1) where the server binds and says, else by
/// `same_version`. A server that doesn't bind has no bindings.
pub fn bindings_of(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
    first: &Stored,
    others: &[Stored],
) -> Vec<bool> {
    if others.is_empty() {
        return Vec::new();
    }
    let by_version = || others.iter().map(|o| same_version(first, o)).collect();
    let (Ok(at), Ok(c)) = (url::Url::parse(&first.href), client(server, password, tls)) else {
        return by_version();
    };
    match classes(&c, &at) {
        Some(k) if !k.iter().any(|c| c == "bind") => return vec![false; others.len()],
        None => return by_version(),
        Some(_) => {}
    }
    let id = |s: &Stored| {
        url::Url::parse(&s.href)
            .ok()
            .filter(|u| u.origin() == at.origin())
            .and_then(|u| c.resource_id(&u).ok().flatten())
    };
    let Some(mine) = id(first) else {
        return by_version();
    };
    others
        .iter()
        .map(|o| match id(o) {
            Some(theirs) => theirs == mine,
            None => same_version(first, o),
        })
        .collect()
}

/// Takes the event `stored` out of its calendar alone (UNBIND, RFC 5842
/// §5), where it is in others too: the resource stays in those.
pub fn unbind_event(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
    stored: &Stored,
) -> Result<()> {
    let at = url::Url::parse(&stored.href)?;
    let collection = url::Url::parse(&stored.calendar)?;
    let segment = dav::last_segment(&at)?;
    // Listed in its calendar as that calendar's member, by that name: its
    // address is the calendar's, and the name (as decoded, however each
    // was encoded).
    let decoded = |path: &str| {
        percent_encoding::percent_decode_str(path.trim_end_matches('/'))
            .decode_utf8_lossy()
            .into_owned()
    };
    let parent = at.path().rsplit_once('/').map(|(p, _)| decoded(p));
    ensure!(
        at.origin() == collection.origin() && parent == Some(decoded(collection.path())),
        t!("sync-caldav-this-event-has-no-resource-name")
    );
    match client(server, password, tls)?.unbind(&collection, &segment) {
        Err(e) if e.is::<dav::NotFound>() => Ok(()),
        done => done,
    }
}

/// Removes an event.
pub fn delete(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
    stored: &Stored,
) -> Result<()> {
    if stored.href.is_empty() {
        return Ok(());
    }
    client(server, password, tls)?.delete(&url::Url::parse(&stored.href)?, &stored.etag)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calendars_renamed_deleted_and_scheduled() -> Result<()> {
        // The inbox is asked what data it takes first (a PROPFIND this
        // server answers 404 to: iCalendar, as before).
        let (port, server) = dav::test_server(8, |method, path, body| {
            match (method, path) {
            ("PROPPATCH", "/cal/ana/home/") => {
                assert!(body.contains("<d:displayname>Family</d:displayname>"));
                ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\"><d:response><d:href>/cal/ana/home/</d:href><d:propstat><d:prop><d:displayname/></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>".into())
            }
            ("DELETE", "/cal/ana/old/") => ("204 No Content", String::new()),
            ("PUT", "/cal/ana/home/e.ics") => {
                // Edited over its scheduling version, not its ETag.
                assert!(body.to_ascii_lowercase().starts_with("if-schedule-tag-match: \"s-0\""), "{body}");
                assert!(body.contains("BEGIN:VTIMEZONE"), "{body}");
                ("204 No Content", String::new())
            }
            ("PROPFIND", "/") | ("PROPFIND", "/.well-known/caldav") => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:response><d:href>/p/ana/</d:href><d:propstat><d:prop><d:current-user-principal><d:href>/p/ana/</d:href></d:current-user-principal></d:prop></d:propstat></d:response></d:multistatus>".into()),
            ("PROPFIND", "/p/ana/") => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:response><d:href>/p/ana/</d:href><d:propstat><d:prop><c:schedule-inbox-URL><d:href>/inbox/ana/</d:href></c:schedule-inbox-URL></d:prop></d:propstat></d:response></d:multistatus>".into()),
            ("REPORT", "/inbox/ana/") => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:response><d:href>/inbox/ana/r1.ics</d:href><d:propstat><d:prop><d:getetag>\"r1\"</d:getetag><c:calendar-data>BEGIN:VCALENDAR\nMETHOD:REPLY\nBEGIN:VEVENT\nUID:e\nDTSTART:20261124T090000Z\nSUMMARY:Lunch\nATTENDEE;PARTSTAT=ACCEPTED;CN=Bo:mailto:bo@example.se\nEND:VEVENT\nEND:VCALENDAR\n</c:calendar-data></d:prop></d:propstat></d:response></d:multistatus>".into()),
            ("DELETE", "/inbox/ana/r1.ics") => ("204 No Content", String::new()),
            _ => ("404 Not Found", String::new()),
        }
        });
        let tls = || crate::sync::trust::Tls::new(native_tls::TlsConnector::new().unwrap());
        let srv = Server {
            url: format!("http://127.0.0.1:{port}"),
            user: "ana".into(),
            ..Default::default()
        };
        let home = format!("http://127.0.0.1:{port}/cal/ana/home/");
        rename_calendar(&srv, "secret", tls(), &home, "Family", "")?;
        delete_calendar(
            &srv,
            "secret",
            tls(),
            &format!("http://127.0.0.1:{port}/cal/ana/old/"),
        )?;
        let edited = Stored {
            event: ical::Event {
                uid: "e".into(),
                summary: "Lunch".into(),
                start: 1_795_000_000,
                end: 1_795_003_600,
                tzid: "Europe/Berlin".into(),
                ..Default::default()
            },
            calendar: home.clone(),
            href: format!("{home}e.ics"),
            etag: "\"e1\"".into(),
            schedule_tag: "\"s-0\"".into(),
            ..Default::default()
        };
        let saved = save(
            &srv,
            "secret",
            tls(),
            &home,
            &edited,
            false,
            Some(&Calendar {
                max_size: 1_000_000,
                ..Default::default()
            }),
        )?;
        assert_eq!(saved.schedule_tag, "\"s-1\"");
        // Too large for the calendar: refused before anything is sent.
        let tiny = Calendar {
            max_size: 10,
            ..Default::default()
        };
        assert!(save(&srv, "secret", tls(), &home, &edited, false, Some(&tiny)).is_err());
        let items = inbox(&srv, "secret", tls())?;
        assert_eq!(items.len(), 1);
        assert!(items[0].data.contains("METHOD:REPLY"));
        remove_from_inbox(&srv, "secret", tls(), &items[0])?;
        let seen = server.join().unwrap();
        assert_eq!(seen.iter().filter(|(m, ..)| m == "PUT").count(), 1);
        Ok(())
    }

    /// RFC 8607: an attachment is added with its name (filename* where it
    /// isn't ASCII), replaced and removed by its MANAGED-ID, for one
    /// occurrence by `rid`; the server's limits are said before sending.
    #[test]
    fn managed_attachments() -> Result<()> {
        assert_eq!(
            dav_disposition("plan.pdf"),
            "attachment;filename=\"plan.pdf\""
        );
        assert_eq!(
            dav_disposition("Pläne 2026.pdf"),
            "attachment;filename=\"Pl_ne 2026.pdf\";filename*=UTF-8''Pl%C3%A4ne%202026.pdf"
        );
        let (port, server) = dav::test_server(8, |method, path, body| {
            match (method, path) {
            ("OPTIONS", _) => ("200 OK", String::new()),
            ("PROPFIND", "/cal/") => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:response><d:href>/cal/</d:href><d:propstat><d:prop><c:max-attachment-size>20</c:max-attachment-size><c:max-attachments-per-resource>1</c:max-attachments-per-resource></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>".into()),
            ("POST", p) if p.starts_with("/cal/e.ics?action=attachment-update&managed-id=m1&rid=20261124T090000Z") => {
                assert!(body.ends_with("small"), "{body}");
                ("200 OK", String::new())
            }
            ("POST", "/cal/e.ics?action=attachment-remove&managed-id=m1") => ("204 No Content", String::new()),
            _ => ("404 Not Found", format!("{method} {path}")),
        }
        });
        let dir = std::env::temp_dir().join(format!("picacho-attach-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir)?;
        let (small, big) = (dir.join("s.txt"), dir.join("b.txt"));
        std::fs::write(&small, "small")?;
        std::fs::write(&big, "x".repeat(100))?;
        let srv = Server {
            url: format!("http://127.0.0.1:{port}"),
            user: "ana".into(),
            ..Default::default()
        };
        let tls = || crate::sync::trust::Tls::new(native_tls::TlsConnector::new().unwrap());
        let at = 1_795_510_800; // 2026-11-24T09:00Z
        let stored = Stored {
            event: ical::parse("BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nUID:e\r\nDTSTART:20261117T090000Z\r\nRRULE:FREQ=WEEKLY\r\nATTACH;MANAGED-ID=m1;FILENAME=agenda.txt;SIZE=12;FMTTYPE=text/plain:https://dav.example/att/m1\r\nATTACH:https://example.org/files/map.png\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n").events.remove(0),
            calendar: format!("http://127.0.0.1:{port}/cal/"),
            href: format!("http://127.0.0.1:{port}/cal/e.ics"),
            ..Default::default()
        };
        let files = stored.event.attachments();
        assert_eq!(files.len(), 2);
        assert_eq!(
            (
                files[0].name.as_str(),
                files[0].size,
                files[0].managed_id.as_str()
            ),
            ("agenda.txt", Some(12), "m1")
        );
        assert_eq!(
            (files[1].name.as_str(), files[1].managed_id.as_str()),
            ("map.png", "")
        );
        // Too large for the server; one too many.
        let err = attach(&srv, "secret", tls(), &stored, &big, Some("m1"), None).unwrap_err();
        assert!(err.to_string().contains("too large"), "{err}");
        let err = attach(&srv, "secret", tls(), &stored, &small, None, None).unwrap_err();
        assert!(err.to_string().contains("as many attachments"), "{err}");
        // Replaced for one occurrence; then removed.
        attach(&srv, "secret", tls(), &stored, &small, Some("m1"), Some(at))?;
        remove_attachment(&srv, "secret", tls(), &stored, "m1", None)?;
        assert!(remove_attachment(&srv, "secret", tls(), &stored, "", None).is_err());
        assert_eq!(server.join().unwrap().len(), 8);
        std::fs::remove_dir_all(dir)?;
        Ok(())
    }
    fn dav_disposition(name: &str) -> String {
        dav::content_disposition(name)
    }

    /// RFC 6638 §2.2, RFC 7265: a scheduling inbox that takes only jCal
    /// is asked for jCal, and what it holds is read as iCalendar.
    #[test]
    fn a_jcal_scheduling_inbox_is_read() -> Result<()> {
        let principal = "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:response><d:href>/p/ana/</d:href><d:propstat><d:prop><d:current-user-principal><d:href>/p/ana/</d:href></d:current-user-principal><c:schedule-inbox-URL><d:href>/in/</d:href></c:schedule-inbox-URL></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>";
        let jcal = r#"["vcalendar",[["version",{},"text","2.0"],["method",{},"text","REQUEST"]],[["vevent",[["uid",{},"text","inv-1"],["dtstart",{},"date-time","2026-11-24T09:00:00Z"],["summary",{},"text","Planning"]],[]]]]"#;
        let (port, server) = dav::test_server(4, move |method, path, body| {
            match (method, path) {
                ("PROPFIND", "/in/") => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:response><d:href>/in/</d:href><d:propstat><d:prop><c:supported-calendar-data><c:calendar-data content-type=\"application/calendar+json\" version=\"2.0\"/></c:supported-calendar-data></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>".into()),
                ("PROPFIND", _) => ("207 Multi-Status", principal.into()),
                ("REPORT", "/in/") => {
                    assert!(body.contains("<c:calendar-data content-type=\"application/calendar+json\" version=\"2.0\"/>"), "{body}");
                    ("207 Multi-Status", format!("<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:response><d:href>/in/1.ics</d:href><d:propstat><d:prop><d:getetag>\"1\"</d:getetag><c:calendar-data>{jcal}</c:calendar-data></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>"))
                }
                _ => ("404 Not Found", String::new()),
            }
        });
        let srv = Server {
            url: format!("http://127.0.0.1:{port}/p/ana/"),
            user: "ana".into(),
            ..Default::default()
        };
        let items = inbox(
            &srv,
            "secret",
            crate::sync::trust::Tls::new(native_tls::TlsConnector::new()?),
        )?;
        server.join().unwrap();
        assert_eq!(items.len(), 1);
        let cal = ical::parse(&items[0].data);
        assert_eq!(cal.method, "REQUEST");
        assert_eq!(cal.events[0].summary, "Planning");
        Ok(())
    }

    /// RFC 6638 §5.1.2, §10.2: each recipient's request-status is read;
    /// those the server couldn't ask are left out of the busy times, and
    /// all of them failing is an error, not "everyone is free". The
    /// calendar user's addresses (§2.4.1) and default calendar (§9.2)
    /// are read from the principal and inbox.
    #[test]
    fn scheduling_answers_and_identity() -> Result<()> {
        let answer = "<C:schedule-response xmlns:D=\"DAV:\" xmlns:C=\"urn:ietf:params:xml:ns:caldav\"><C:response><C:recipient><D:href>mailto:bo@example.se</D:href></C:recipient><C:request-status>2.0;Success</C:request-status><C:calendar-data>BEGIN:VCALENDAR\r\nMETHOD:REPLY\r\nBEGIN:VFREEBUSY\r\nATTENDEE:mailto:bo@example.se\r\nFREEBUSY:20261124T090000Z/PT1H\r\nEND:VFREEBUSY\r\nEND:VCALENDAR\r\n</C:calendar-data></C:response><C:response><C:recipient><D:href>mailto:cy@elsewhere.example</D:href></C:recipient><C:request-status>3.7;Invalid calendar user</C:request-status></C:response></C:schedule-response>";
        let parsed = schedule_response(answer)?;
        assert_eq!(parsed.len(), 2);
        assert_eq!(
            (
                parsed[1].recipient.as_str(),
                parsed[1].code.as_str(),
                parsed[1].status.as_str()
            ),
            ("cy@elsewhere.example", "3.7", "Invalid calendar user")
        );
        assert!(parsed[0].delivered() && !parsed[1].delivered());
        let principal = "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:response><d:href>/p/ana/</d:href><d:propstat><d:prop><d:current-user-principal><d:href>/p/ana/</d:href></d:current-user-principal><c:calendar-user-address-set><d:href>mailto:ana@example.org</d:href><d:href>/p/ana/</d:href><d:href>MAILTO:a.lopez@example.org</d:href></c:calendar-user-address-set><c:schedule-outbox-URL><d:href>/out/</d:href></c:schedule-outbox-URL><c:schedule-inbox-URL><d:href>/in/</d:href></c:schedule-inbox-URL></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>";
        let only_cy = answer.replace("2.0;Success", "5.3;No scheduling support");
        let (port, server) = dav::test_server(8, move |method, path, _| {
            match (method, path) {
            ("PROPFIND", "/in/") => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:response><d:href>/in/</d:href><d:propstat><d:prop><c:schedule-default-calendar-URL><d:href>/cal/home/</d:href></c:schedule-default-calendar-URL></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>".into()),
            ("PROPFIND", _) => ("207 Multi-Status", principal.into()),
            ("POST", "/out/") => ("200 OK", only_cy.clone()),
            _ => ("404 Not Found", String::new()),
        }
        });
        let srv = Server {
            url: format!("http://127.0.0.1:{port}/p/ana/"),
            user: "ana".into(),
            ..Default::default()
        };
        let tls = || crate::sync::trust::Tls::new(native_tls::TlsConnector::new().unwrap());
        let (addresses, default) = scheduling_identity(&srv, "secret", tls())?;
        assert_eq!(addresses, ["ana@example.org", "a.lopez@example.org"]);
        assert_eq!(default, Some(format!("http://127.0.0.1:{port}/cal/home/")));
        // Nobody could be asked: said so.
        let err = free_busy(
            &srv,
            "secret",
            tls(),
            "ana@example.org",
            &["bo@example.se".into(), "cy@elsewhere.example".into()],
            0,
            3600,
        )
        .unwrap_err();
        assert!(
            err.to_string()
                .contains("bo@example.se, cy@elsewhere.example are"),
            "{err}"
        );
        // The identity: principal and address set, then the inbox's
        // principal, its URL and the inbox; free-busy: the outbox's
        // principal and URL, and the POST.
        let seen: Vec<String> = server
            .join()
            .unwrap()
            .iter()
            .map(|(m, p, _)| format!("{m} {p}"))
            .collect();
        assert_eq!(seen.iter().filter(|r| *r == "POST /out/").count(), 1);
        assert_eq!(seen.len(), 8);
        Ok(())
    }

    /// RFC 4791 §5.2.4–§5.2.9: a calendar's limits are read with it, and
    /// an event past them is refused before it is sent. MKCALENDAR sends
    /// a description and time zone (§5.3.1) and reads what was refused.
    /// `schedule-calendar-transp` (RFC 6638 §9.1) is read too.
    #[test]
    fn calendar_limits_and_new_calendars() -> Result<()> {
        let (port, server) = dav::test_server(9, |method, path, body| {
            match (method, path) {
            ("OPTIONS", _) => ("200 OK", String::new()),
            ("PROPFIND", "/.well-known/caldav") => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:response><d:href>/.well-known/caldav</d:href><d:propstat><d:prop><d:current-user-principal><d:href>/p/</d:href></d:current-user-principal></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response><d:response><d:href>/cal/a/</d:href><d:propstat><d:prop><d:resourcetype><d:collection/><c:calendar/></d:resourcetype><c:supported-calendar-data><c:calendar-data content-type=\"text/calendar\" version=\"2.0\"/></c:supported-calendar-data><c:min-date-time>19000101T000000Z</c:min-date-time><c:max-date-time>20491231T235959Z</c:max-date-time><c:max-instances>100</c:max-instances><c:max-attendees-per-instance>2</c:max-attendees-per-instance><c:schedule-calendar-transp><c:opaque/></c:schedule-calendar-transp></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response><d:response><d:href>/cal/json/</d:href><d:propstat><d:prop><d:resourcetype><d:collection/><c:calendar/></d:resourcetype><c:supported-calendar-data><c:calendar-data content-type=\"application/calendar+json\"/></c:supported-calendar-data><c:schedule-calendar-transp><c:transparent/></c:schedule-calendar-transp></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>".into()),
            ("PROPFIND", _) => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:response><d:href>/p/</d:href><d:propstat><d:prop><c:calendar-home-set><d:href>/cal/</d:href></c:calendar-home-set></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>".into()),
            ("MKCALENDAR", _) => {
                assert!(body.contains("<c:calendar-timezone>BEGIN:VCALENDAR") && body.contains("TZID:Europe/Vienna"), "{body}");
                assert!(body.contains("<c:calendar-description>Kids &amp; school</c:calendar-description>"), "{body}");
                if body.contains("refuse-me") {
                    ("403 Forbidden", "<c:mkcalendar-response xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:propstat><d:prop><c:calendar-timezone/></d:prop><d:status>HTTP/1.1 403 Forbidden</d:status></d:propstat><d:propstat><d:prop><d:displayname/></d:prop><d:status>HTTP/1.1 424 Failed Dependency</d:status></d:propstat></c:mkcalendar-response>".into())
                } else {
                    ("201 Created", String::new())
                }
            }
            _ => ("404 Not Found", String::new()),
        }
        });
        let tls = || crate::sync::trust::Tls::new(native_tls::TlsConnector::new().unwrap());
        let srv = Server {
            url: format!("http://127.0.0.1:{port}"),
            user: "ana".into(),
            ..Default::default()
        };
        let cals = calendars(&srv, "secret", tls())?;
        // The jCal-only calendar takes Picacho's events as jCal (RFC 7265).
        assert_eq!(cals.len(), 2);
        assert_eq!(cals[1].data_type, jcal::JCAL_TYPE);
        assert!(cals[0].data_type.is_empty());
        // RFC 6638 §9.1: whether each counts for free/busy.
        assert!(!cals[0].transparent && cals[1].transparent);
        let l = &cals[0].limits;
        assert_eq!((l.max_instances, l.max_attendees), (Some(100), Some(2)));
        assert_eq!(l.max_time, Some(2_524_607_999));
        assert_eq!(
            l.clamp(-3_000_000_000, 3_000_000_000),
            (-2_208_988_800, 2_524_607_999)
        );
        let setup = dav::CollectionSetup {
            description: "Kids & school".into(),
            timezone: Some("Europe/Vienna".into()),
            ..Default::default()
        };
        create_calendar(&srv, "secret", tls(), "School", "", &setup)?;
        let refused = create_calendar(&srv, "secret", tls(), "refuse-me", "", &setup).unwrap_err();
        assert!(
            refused.to_string().contains("calendar-timezone"),
            "{refused}"
        );
        // Discovery, then for each new calendar the principal, its home,
        // whether it takes time zones by name (OPTIONS) and MKCALENDAR.
        assert_eq!(server.join().unwrap().len(), 9);
        // An event within them goes; too many guests, too late, or
        // repeating without end don't.
        let guest = |e: &str| ical::Attendee {
            email: e.into(),
            ..Default::default()
        };
        let ok = Stored {
            event: ical::Event {
                uid: "e".into(),
                start: 1_800_000_000,
                end: 1_800_003_600,
                attendees: vec![guest("a@x"), guest("b@x")],
                ..Default::default()
            },
            ..Default::default()
        };
        check_limits(l, &ok)?;
        let mut crowded = ok.clone();
        crowded.event.attendees.push(guest("c@x"));
        assert!(
            check_limits(l, &crowded)
                .unwrap_err()
                .to_string()
                .contains("2 guests")
        );
        let mut late = ok.clone();
        late.event.start = 2_600_000_000;
        late.event.end = 2_600_003_600;
        assert!(check_limits(l, &late).is_err());
        let mut endless = ok.clone();
        endless.event.recurrence = "FREQ=WEEKLY".into();
        assert!(
            check_limits(l, &endless)
                .unwrap_err()
                .to_string()
                .contains("100 repeats")
        );
        endless.event.recurrence = "FREQ=WEEKLY;COUNT=10".into();
        check_limits(l, &endless)?;
        Ok(())
    }

    /// RFC 4791 §7.10: each calendar is asked for its busy time over the
    /// range; overlapping periods from two calendars become one. Task
    /// lists and transparent calendars aren't asked.
    #[test]
    fn own_busy_time_comes_from_free_busy_query() -> Result<()> {
        let (port, server) = dav::test_server(2, |method, path, body| {
            assert_eq!(method, "REPORT");
            assert!(
                body.contains("<c:free-busy-query")
                    && body.contains("start=\"20261124T000000Z\" end=\"20261125T000000Z\""),
                "{body}"
            );
            let periods = if path == "/cal/work/" {
                "20261124T090000Z/20261124T100000Z"
            } else {
                "20261124T093000Z/PT1H,20261124T150000Z/20261124T160000Z"
            };
            (
                "200 OK",
                format!(
                    "BEGIN:VCALENDAR\r\nBEGIN:VFREEBUSY\r\nDTSTART:20261124T000000Z\r\nDTEND:20261125T000000Z\r\nFREEBUSY:{periods}\r\nEND:VFREEBUSY\r\nEND:VCALENDAR\r\n"
                ),
            )
        });
        let srv = Server {
            url: format!("http://127.0.0.1:{port}"),
            user: "ana".into(),
            ..Default::default()
        };
        let cal = |p: &str| Calendar {
            href: format!("http://127.0.0.1:{port}{p}"),
            ..Default::default()
        };
        // A task list isn't asked.
        let tasks = Calendar {
            components: vec!["VTODO".into()],
            ..cal("/cal/tasks/")
        };
        // Nor a calendar left out of free/busy (RFC 6638 §9.1).
        let hidden = Calendar {
            transparent: true,
            ..cal("/cal/holidays/")
        };
        let from = 1_795_478_400; // 2026-11-24T00:00Z
        let busy = own_free_busy(
            &srv,
            "secret",
            crate::sync::trust::Tls::new(native_tls::TlsConnector::new()?),
            &[cal("/cal/work/"), cal("/cal/home/"), tasks, hidden],
            from,
            from + 86_400,
        )?;
        assert_eq!(
            busy.busy,
            [
                (from + 9 * 3600, from + 10 * 3600 + 1800),
                (from + 15 * 3600, from + 16 * 3600)
            ]
        );
        assert!(busy.away.is_empty());
        assert_eq!(server.join().unwrap().len(), 2);
        Ok(())
    }

    #[test]
    fn calendars_events_and_changes() -> Result<()> {
        let (port, server) = dav::test_server(5, |method, path, body| {
            match (method, path) {
            ("PROPFIND", "/.well-known/caldav") => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:response><d:href>/cal/ana/</d:href><d:propstat><d:prop><d:resourcetype><d:collection/></d:resourcetype></d:prop></d:propstat></d:response><d:response><d:href>/cal/ana/work/</d:href><d:propstat><d:prop><d:displayname>Work</d:displayname><d:resourcetype><d:collection/><c:calendar/></d:resourcetype><d:current-user-privilege-set><d:privilege><d:read/></d:privilege></d:current-user-privilege-set></d:prop></d:propstat></d:response><d:response><d:href>/cal/ana/home/</d:href><d:propstat><d:prop><d:displayname>Home</d:displayname><d:resourcetype><d:collection/><c:calendar/></d:resourcetype></d:prop></d:propstat></d:response></d:multistatus>".into()),
            ("REPORT", "/cal/ana/home/") => {
                assert!(body.contains("time-range start=\"20261101T000000Z\""));
                ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:response><d:href>/cal/ana/home/a.ics</d:href><d:propstat><d:prop><d:getetag>\"1\"</d:getetag><c:calendar-data>BEGIN:VCALENDAR\nBEGIN:VEVENT\nUID:a\nDTSTART:20261124T090000Z\nDTEND:20261124T100000Z\nSUMMARY:Dentist\nEND:VEVENT\nEND:VCALENDAR\n</c:calendar-data></d:prop></d:propstat></d:response></d:multistatus>".into())
            }
            ("REPORT", "/cal/ana/work/") => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\"/>".into()),
            ("PUT", "/cal/ana/home/new.ics") => {
                assert!(body.contains("SUMMARY:Lunch"));
                assert!(body.contains("ATTENDEE;SCHEDULE-AGENT=CLIENT;"));
                ("201 Created", String::new())
            }
            ("DELETE", "/cal/ana/home/a.ics") => ("204 No Content", String::new()),
            _ => ("404 Not Found", String::new()),
        }
        });
        let tls = || crate::sync::trust::Tls::new(native_tls::TlsConnector::new().unwrap());
        let srv = Server {
            url: format!("http://127.0.0.1:{port}"),
            user: "ana".into(),
            ..Default::default()
        };
        let cals = calendars(&srv, "secret", tls())?;
        assert_eq!(
            cals.iter()
                .map(|c| (c.name.as_str(), c.writable))
                .collect::<Vec<_>>(),
            [("Work", false), ("Home", true)]
        );
        let events = events(&srv, "secret", tls(), &cals, 1_793_491_200, 1_796_083_200)?;
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].event.summary, "Dentist");
        assert_eq!(events[0].etag, "\"1\"");
        let new = Stored {
            event: ical::Event {
                uid: "new".into(),
                summary: "Lunch".into(),
                start: 1_795_000_000,
                end: 1_795_003_600,
                organizer: Some(ical::Attendee {
                    email: "ana@example.org".into(),
                    ..Default::default()
                }),
                attendees: vec![ical::Attendee {
                    email: "bo@example.se".into(),
                    ..Default::default()
                }],
                ..Default::default()
            },
            ..Default::default()
        };
        let saved = save(&srv, "secret", tls(), &cals[1].href, &new, false, None)?;
        assert!(saved.href.ends_with("/cal/ana/home/new.ics"));
        delete(&srv, "secret", tls(), &events[0])?;
        let seen = server.join().unwrap();
        assert_eq!(seen.len(), 5);
        Ok(())
    }

    #[test]
    fn tasks_done_lately_are_read_by_when() -> Result<()> {
        let now = chrono::Utc::now().timestamp();
        let stamp = |t: i64| {
            chrono::DateTime::from_timestamp(t, 0)
                .unwrap()
                .format("%Y%m%dT%H%M%SZ")
                .to_string()
        };
        let todo = |uid: &str, at: i64| {
            format!(
                "BEGIN:VCALENDAR\nBEGIN:VTODO\nUID:{uid}\nSUMMARY:{uid}\nSTATUS:COMPLETED\nCOMPLETED:{}\nEND:VTODO\nEND:VCALENDAR\n",
                stamp(at)
            )
        };
        let (recent, older, old) = (
            todo("recent", now - 3600),
            todo("older", now - 86_400),
            todo("old", now - 400 * 86_400),
        );
        let (port, server) = dav::test_server(3, move |method, path, body| match (method, path) {
            // The first calendar picks them by when; the second can't.
            ("REPORT", "/cal/a/") => {
                assert!(body.contains("time-range start="), "{body}");
                let items = [
                    ("/cal/a/1.ics", older.as_str()),
                    ("/cal/a/2.ics", recent.as_str()),
                ];
                ("207 Multi-Status", multistatus(&items))
            }
            ("REPORT", "/cal/b/") if body.contains("time-range") => {
                ("403 Forbidden", String::new())
            }
            ("REPORT", "/cal/b/") => (
                "207 Multi-Status",
                multistatus(&[("/cal/b/3.ics", old.as_str())]),
            ),
            _ => ("404 Not Found", String::new()),
        });
        let srv = Server {
            url: format!("http://127.0.0.1:{port}"),
            user: "ana".into(),
            ..Default::default()
        };
        let cals: Vec<Calendar> = ["a", "b"]
            .iter()
            .map(|c| Calendar {
                href: format!("http://127.0.0.1:{port}/cal/{c}/"),
                writable: true,
                ..Default::default()
            })
            .collect();
        let found = completed_tasks(
            &srv,
            "secret",
            crate::sync::trust::Tls::new(native_tls::TlsConnector::new().unwrap()),
            &cals,
            now - 90 * 86_400,
        )?;
        // Newest first; the one done long ago left out.
        assert_eq!(
            found
                .iter()
                .map(|t| t.event.uid.as_str())
                .collect::<Vec<_>>(),
            ["recent", "older"]
        );
        assert!(found[0].event.completed_at > found[1].event.completed_at);
        server.join().unwrap();
        Ok(())
    }

    /// A multistatus with calendar data, for the tests' servers.
    fn multistatus(items: &[(&str, &str)]) -> String {
        let mut body = String::from(
            "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\">",
        );
        for (href, data) in items {
            body.push_str(&format!("<d:response><d:href>{href}</d:href><d:propstat><d:prop><d:getetag>\"1\"</d:getetag><c:calendar-data>{data}</c:calendar-data></d:prop></d:propstat></d:response>"));
        }
        body + "</d:multistatus>"
    }

    #[test]
    fn tasks_are_listed_kept_apart_from_events_and_edited_in_place() -> Result<()> {
        let todo = "BEGIN:VCALENDAR\nBEGIN:VTODO\nUID:t1\nSUMMARY:Taxes\nDTSTART:20261101T090000Z\nDUE:20261130T170000Z\nPRIORITY:1\nCATEGORIES:Home\nX-APPLE-SORT-ORDER:7\nBEGIN:VALARM\nACTION:DISPLAY\nTRIGGER;RELATED=END:-PT1H\nEND:VALARM\nEND:VTODO\nEND:VCALENDAR\n";
        let undated =
            "BEGIN:VCALENDAR\nBEGIN:VTODO\nUID:t2\nSUMMARY:Someday\nEND:VTODO\nEND:VCALENDAR\n";
        let done = "BEGIN:VCALENDAR\nBEGIN:VTODO\nUID:t3\nSUMMARY:Old\nSTATUS:COMPLETED\nEND:VTODO\nEND:VCALENDAR\n";
        let response = move |items: &[(&str, &str)]| {
            let mut body = String::from(
                "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\">",
            );
            for (href, data) in items {
                body.push_str(&format!("<d:response><d:href>{href}</d:href><d:propstat><d:prop><d:getetag>\"1\"</d:getetag><c:calendar-data>{data}</c:calendar-data></d:prop></d:propstat></d:response>"));
            }
            body + "</d:multistatus>"
        };
        let (port, server) = dav::test_server(2, move |method, path, body| match (method, path) {
            ("REPORT", "/cal/ana/home/") => {
                assert!(body.contains("name=\"VTODO\""));
                (
                    "207 Multi-Status",
                    response(&[
                        ("/cal/ana/home/t1.ics", todo),
                        ("/cal/ana/home/t2.ics", undated),
                        ("/cal/ana/home/t3.ics", done),
                    ]),
                )
            }
            ("PUT", "/cal/ana/home/t1.ics") => {
                // What other apps set is kept; what changed is rewritten.
                assert!(body.contains("PRIORITY:1"), "{body}");
                assert!(body.contains("CATEGORIES:Home"));
                assert!(body.contains("X-APPLE-SORT-ORDER:7"));
                assert!(body.contains("STATUS:COMPLETED"));
                assert!(body.contains("SUMMARY:Taxes 2026"));
                assert_eq!(body.matches("SUMMARY:").count(), 1);
                assert_eq!(body.matches("BEGIN:VTODO").count(), 1);
                assert!(!body.contains("BEGIN:VEVENT"));
                ("204 No Content", String::new())
            }
            _ => ("404 Not Found", String::new()),
        });
        let tls = || crate::sync::trust::Tls::new(native_tls::TlsConnector::new().unwrap());
        let srv = Server {
            url: format!("http://127.0.0.1:{port}"),
            user: "ana".into(),
            ..Default::default()
        };
        let cal = Calendar {
            href: format!("http://127.0.0.1:{port}/cal/ana/home/"),
            writable: true,
            ..Default::default()
        };
        let found = tasks(&srv, "secret", tls(), std::slice::from_ref(&cal))?;
        // Open ones only; the dated first, the undated last.
        assert_eq!(
            found
                .iter()
                .map(|t| t.event.uid.as_str())
                .collect::<Vec<_>>(),
            ["t1", "t2"]
        );
        let t1 = &found[0].event;
        // DUE is when it's due, though it has a DTSTART too.
        assert_eq!(t1.start, 1_796_058_000);
        // Its reminder an hour before it's due.
        assert_eq!(t1.alarms, [3600]);
        assert_eq!(found[1].event.start, 0);
        let mut changed = found[0].clone();
        changed.event.summary = "Taxes 2026".into();
        changed.event.completed = true;
        save(&srv, "secret", tls(), &cal.href, &changed, false, None)?;
        server.join().unwrap();
        // A calendar's events don't include its tasks.
        let both = "BEGIN:VCALENDAR\nBEGIN:VEVENT\nUID:e\nDTSTART:20261124T090000Z\nDTEND:20261124T100000Z\nSUMMARY:Dentist\nEND:VEVENT\nEND:VCALENDAR\n".to_owned();
        let r = dav::Resource {
            href: url::Url::parse("https://x/e.ics")?,
            etag: String::new(),
            data: both,
            schedule_tag: String::new(),
        };
        assert!(!stored("c", r).unwrap().event.task);
        let r = dav::Resource {
            href: url::Url::parse("https://x/t.ics")?,
            etag: String::new(),
            data: todo.into(),
            schedule_tag: String::new(),
        };
        assert!(stored("c", r).is_none());
        Ok(())
    }

    #[test]
    fn the_server_schedules_only_where_asked_and_only_events_organized_here() -> Result<()> {
        let (port, server) = dav::test_server(5, |method, path, body| {
            match (method, path) {
            ("PROPFIND", "/.well-known/caldav") => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\"><d:response><d:href>/.well-known/caldav</d:href><d:propstat><d:prop><d:current-user-principal><d:href>/p/ana/</d:href></d:current-user-principal></d:prop></d:propstat></d:response></d:multistatus>".into()),
            ("PROPFIND", "/p/ana/") => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:response><d:href>/p/ana/</d:href><d:propstat><d:prop><c:calendar-home-set><d:href>/cal/ana/</d:href></c:calendar-home-set></d:prop></d:propstat></d:response></d:multistatus>".into()),
            ("OPTIONS", "/cal/ana/") => ("200 OK", String::new()),
            ("PUT", "/cal/ana/home/mine.ics") => {
                // The server is left to schedule this one.
                assert!(!body.contains("SCHEDULE-AGENT"), "{body}");
                ("201 Created", String::new())
            }
            ("PUT", "/cal/ana/home/theirs.ics") => {
                assert!(body.contains("ATTENDEE;SCHEDULE-AGENT=CLIENT;"), "{body}");
                assert!(body.contains("ORGANIZER;SCHEDULE-AGENT=CLIENT"), "{body}");
                ("201 Created", String::new())
            }
            _ => ("404 Not Found", String::new()),
        }
        });
        let tls = || crate::sync::trust::Tls::new(native_tls::TlsConnector::new().unwrap());
        let mut srv = Server {
            url: format!("http://127.0.0.1:{port}"),
            user: "ana".into(),
            ..Default::default()
        };
        assert!(schedules(&srv, "secret", tls())?);
        srv.server_schedules = true;
        let event = |uid: &str| Stored {
            event: ical::Event {
                uid: uid.into(),
                summary: "Lunch".into(),
                start: 1_795_000_000,
                end: 1_795_003_600,
                organizer: Some(ical::Attendee {
                    email: "ana@example.org".into(),
                    ..Default::default()
                }),
                attendees: vec![ical::Attendee {
                    email: "bo@example.se".into(),
                    ..Default::default()
                }],
                ..Default::default()
            },
            ..Default::default()
        };
        let home = format!("http://127.0.0.1:{port}/cal/ana/home/");
        save(&srv, "secret", tls(), &home, &event("mine"), true, None)?;
        // An invitation from someone else is still answered by mail.
        save(&srv, "secret", tls(), &home, &event("theirs"), false, None)?;
        let seen = server.join().unwrap();
        assert_eq!(seen[2].0, "OPTIONS");
        Ok(())
    }

    /// Against a real CalDAV server, when one is named (not run otherwise):
    /// `PICACHO_LIVE_CALDAV=url,user,password cargo test live_caldav --
    /// --ignored`. Lists the calendars, makes one with a time zone (OPTIONS
    /// first), saves an event (Prefer: return=representation), reads the
    /// range (CalDAV-Timezones: F) and changes (sync), moves the event to
    /// another calendar (OPTIONS for BIND, then MOVE or REBIND), and
    /// cleans up. Run against Radicale and Xandikos.
    #[test]
    #[ignore]
    fn live_caldav() -> Result<()> {
        let Ok(spec) = std::env::var("PICACHO_LIVE_CALDAV") else {
            return Ok(());
        };
        let mut parts = spec.splitn(3, ',');
        let (url, user, password) = (
            parts.next().unwrap_or_default(),
            parts.next().unwrap_or_default(),
            parts.next().unwrap_or_default(),
        );
        let srv = Server {
            url: url.into(),
            user: user.into(),
            ..Default::default()
        };
        let tls = || crate::sync::trust::Tls::new(native_tls::TlsConnector::new().unwrap());
        let tag = uuid::Uuid::new_v4().simple().to_string();
        let setup = |zone: Option<&str>| dav::CollectionSetup {
            description: "Picacho live test".into(),
            timezone: zone.map(str::to_owned),
            timezone_by_id: false,
            components: Vec::new(),
        };
        let a = create_calendar(
            &srv,
            password,
            tls(),
            &format!("Live A {tag}"),
            "#3366ff",
            &setup(Some("Europe/Berlin")),
        )?;
        let b = create_calendar(
            &srv,
            password,
            tls(),
            &format!("Live B {tag}"),
            "",
            &setup(None),
        )?;
        eprintln!("made {} and {}", a.href, b.href);
        let listed = calendars(&srv, password, tls())?;
        assert!(listed.iter().any(|c| c.href == a.href), "{listed:?}");
        let start = chrono::Utc::now().timestamp() / 3600 * 3600 + 86_400;
        let event = Stored {
            event: ical::Event {
                uid: format!("live-{tag}"),
                summary: "Live test".into(),
                start,
                end: start + 3600,
                tzid: "America/New_York".into(),
                ..Default::default()
            },
            ..Default::default()
        };
        let saved = save(&srv, password, tls(), &a.href, &event, false, Some(&a))?;
        eprintln!("saved at {} etag {}", saved.href, saved.etag);
        assert!(!saved.href.is_empty());
        let read = events(
            &srv,
            password,
            tls(),
            std::slice::from_ref(&a),
            start - 86_400,
            start + 86_400,
        )?;
        assert_eq!(read.len(), 1, "{read:?}");
        assert_eq!(read[0].event.start, start, "the time survives its zone");
        let (state, synced) = sync(
            &srv,
            password,
            tls(),
            std::slice::from_ref(&a),
            &[],
            &[],
            (start - 86_400, start + 86_400),
        )?;
        assert_eq!(synced.len(), 1);
        // Again, with nothing changed: the same event, from what's known.
        let (_, again) = sync(
            &srv,
            password,
            tls(),
            &state,
            &state,
            &synced,
            (start - 86_400, start + 86_400),
        )?;
        assert_eq!(again.len(), 1);
        let moved = move_event(&srv, password, tls(), &read[0], &b.href)?;
        eprintln!("moved to {}", moved.href);
        assert!(moved.href.starts_with(&b.href), "{}", moved.href);
        assert!(
            events(
                &srv,
                password,
                tls(),
                std::slice::from_ref(&a),
                start - 86_400,
                start + 86_400
            )?
            .is_empty()
        );
        assert_eq!(
            events(
                &srv,
                password,
                tls(),
                std::slice::from_ref(&b),
                start - 86_400,
                start + 86_400
            )?
            .len(),
            1
        );
        delete(&srv, password, tls(), &moved)?;
        delete_calendar(&srv, password, tls(), &a.href)?;
        delete_calendar(&srv, password, tls(), &b.href)?;
        Ok(())
    }
}
