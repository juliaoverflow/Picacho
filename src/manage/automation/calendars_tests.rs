//! Calendars for programs: listed, their events read between two times
//! and free and busy times worked out from the store, events written
//! through the backend (never with guests), each kept to the gate.
use super::*;
use crate::manage::model::{Account, Provider, Secret};
use crate::sync::caldav::{Calendar, Server, Stored};
use crate::sync::ical::{Attendee, Event};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

/// The process answering: a backend over a store of its own.
struct Agent {
    backend: Backend,
    changed: AtomicUsize,
    dir: PathBuf,
}

impl Agent {
    fn new() -> Self {
        let dir =
            crate::sys::temp_dir().join(format!("picacho-calendars-{}", uuid::Uuid::new_v4()));
        let keys: Arc<crate::manage::vault::MemoryKeys> = Default::default();
        let store = Arc::new(crate::manage::automation::letting_programs(
            Store::open_with_keys(&dir, keys).unwrap(),
        ));
        let mut backend = Backend::new(store);
        backend.set_test_secret(Secret {
            password: "secret".into(),
            ..Default::default()
        });
        let agent = Self {
            backend,
            changed: AtomicUsize::new(0),
            dir,
        };
        agent.set_scope(Scope::PimWrite);
        agent
    }

    fn set_scope(&self, scope: Scope) {
        let mut s = AutomationSettings::load(self.store());
        s.scope = Some(scope);
        s.save(self.store()).unwrap();
    }

    fn set(&self, key: &str, value: impl serde::Serialize) {
        self.store()
            .set_preference(key, &serde_json::to_string(&value).unwrap())
            .unwrap();
    }

    /// A calendar server at `port` with `calendars` and `events`.
    fn calendars(&self, server: Server, calendars: Vec<Calendar>, events: Vec<Stored>) {
        self.set("calendar_server", server);
        self.set("calendars", calendars);
        self.set("calendar_events", events);
    }

    fn ask(&self, request: Request) -> Reply {
        answer(self, Asked::new(request))
    }

    fn dry(&self, request: Request) -> Reply {
        answer(
            self,
            Asked {
                dry_run: true,
                ..Asked::new(request)
            },
        )
    }

    fn gate(&self) -> Gate {
        Gate::load(self.store(), Client::Cli)
    }
}

impl Drop for Agent {
    fn drop(&mut self) {
        let _ = crate::sys::fs::remove_dir_all(&self.dir);
    }
}

impl Host for Agent {
    fn store(&self) -> &Store {
        &self.backend.store
    }
    fn answerer(&self) -> Answerer {
        Answerer::CommandLine
    }
    fn lock(&self) -> Reply {
        Reply::Locked { was_locked: false }
    }
    fn sync(&self, _: Option<Vec<String>>) -> Reply {
        Reply::Synced { accounts: vec![] }
    }
    fn open(&self, _: String) -> bool {
        false
    }
    fn backend(&self) -> Option<&Backend> {
        Some(&self.backend)
    }
    fn calendar_changed(&self) {
        self.changed.fetch_add(1, Ordering::SeqCst);
    }
}

fn server(port: u16) -> Server {
    Server {
        url: format!("http://127.0.0.1:{port}"),
        user: "ana".into(),
        ..Default::default()
    }
}

fn calendar(port: u16, path: &str, name: &str, writable: bool) -> Calendar {
    Calendar {
        href: format!("http://127.0.0.1:{port}/{path}/"),
        name: name.into(),
        writable,
        ..Default::default()
    }
}

/// Unix seconds of `text` (RFC 3339).
fn at(text: &str) -> i64 {
    chrono::DateTime::parse_from_rfc3339(text)
        .unwrap()
        .timestamp()
}

fn stored(calendar: &Calendar, event: Event) -> Stored {
    Stored {
        href: format!("{}{}.ics", calendar.href, event.uid),
        calendar: calendar.href.clone(),
        event,
        ..Default::default()
    }
}

fn failed(reply: Reply) -> (Failure, String) {
    match reply {
        Reply::Failed { error, detail } => (error, detail),
        other => panic!("refused: {other:?}"),
    }
}

fn events_of(reply: Reply) -> (Vec<EventInfo>, usize, Option<String>) {
    match reply {
        Reply::Events {
            events,
            total,
            next_cursor,
            untrusted_content,
            ..
        } => {
            assert!(untrusted_content);
            (events, total, next_cursor)
        }
        other => panic!("events: {other:?}"),
    }
}

fn event_of(reply: Reply) -> EventInfo {
    match reply {
        Reply::CalendarEventCreated { event } | Reply::CalendarEventUpdated { event } => *event,
        other => panic!("an event: {other:?}"),
    }
}

/// Home (writable) with a standup each morning of three days and a
/// lunch with Bo (a guest), Holidays (a feed), and Tasks (tasks alone).
fn office(agent: &Agent, port: u16) -> (Calendar, Calendar) {
    let home = calendar(port, "home", "Home", true);
    let holidays = calendar(port, "holidays", "Holidays", false);
    let tasks = Calendar {
        components: vec!["VTODO".into()],
        ..calendar(port, "tasks", "Tasks", true)
    };
    let standup = Event {
        uid: "standup@x".into(),
        summary: "Standup \u{1b}[31m".into(),
        description: "Notes\nthe code is 123456".into(),
        start: at("2027-03-01T09:00:00Z"),
        end: at("2027-03-01T09:15:00Z"),
        recurrence: "FREQ=DAILY;COUNT=3".into(),
        tzid: "Europe/Berlin".into(),
        ..Default::default()
    };
    let lunch = Event {
        uid: "lunch@x".into(),
        summary: "Lunch with Bo".into(),
        location: "Cafe".into(),
        start: at("2027-03-02T12:00:00Z"),
        end: at("2027-03-02T13:00:00Z"),
        attendees: vec![Attendee {
            email: "mailto:bo@example.org".into(),
            name: "Bo".into(),
            status: Some(crate::sync::ical::PartStat::Accepted),
            ..Default::default()
        }],
        ..Default::default()
    };
    let free = Event {
        uid: "free@x".into(),
        summary: "Optional talk".into(),
        start: at("2027-03-03T14:00:00Z"),
        end: at("2027-03-03T15:00:00Z"),
        kept: "TRANSP:TRANSPARENT\r\n".into(),
        ..Default::default()
    };
    agent.calendars(
        server(port),
        vec![home.clone(), holidays.clone(), tasks],
        vec![
            stored(&home, standup),
            stored(&home, lunch),
            stored(&home, free),
        ],
    );
    (home, holidays)
}

#[test]
fn times_are_read_as_written() {
    let berlin = Some(chrono_tz::Europe::Berlin);
    assert_eq!(
        parse_when("1800000000", None),
        Some(When::At(1_800_000_000))
    );
    assert_eq!(
        parse_when(" 2027-03-01 ", None),
        Some(When::Day(NaiveDate::from_ymd_opt(2027, 3, 1).unwrap()))
    );
    assert_eq!(
        parse_when("2027-03-01T09:00:00+01:00", None),
        Some(When::At(at("2027-03-01T08:00:00Z")))
    );
    assert_eq!(
        parse_when("2027-03-01T09:00", berlin),
        Some(When::At(at("2027-03-01T08:00:00Z")))
    );
    assert_eq!(
        parse_when("2027-07-01 09:00:30", berlin),
        Some(When::At(at("2027-07-01T07:00:30Z")))
    );
    // A time that never comes (clocks going forward) isn't one.
    assert_eq!(parse_when("2027-03-28T02:30", berlin), None);
    for bad in [
        "",
        "tomorrow",
        "2027-13-01",
        "2027-03-01T25:00",
        "99999999999999999999",
        "-5",
        &"1".repeat(MAX_WHEN + 1),
    ] {
        assert_eq!(parse_when(bad, None), None, "{bad}");
    }
    // A range: a date to the end of a day, at most so many days.
    let (from, to) = range(Some("2027-03-01T00:00:00Z"), Some("1804291200"), 0, 7, 366).unwrap();
    assert_eq!((from, to), (at("2027-03-01T00:00:00Z"), 1_804_291_200));
    let (from, to) = range(Some("100"), None, 0, 7, 366).unwrap();
    assert_eq!((from, to), (100, 100 + 7 * 86_400));
    assert_eq!(
        failed(range(Some("200"), Some("100"), 0, 7, 366).unwrap_err()),
        (Failure::BadRequest, "to".into())
    );
    assert_eq!(
        failed(range(Some("0"), Some(&(32 * 86_400).to_string()), 0, 7, 31).unwrap_err()),
        (Failure::BadRequest, "to".into())
    );
    let (from, to) = range(Some("2027-03-01"), Some("2027-03-01"), 0, 7, 366).unwrap();
    assert!(
        (23 * 3600..=25 * 3600).contains(&(to - from)),
        "{from} {to}"
    );
}

#[test]
fn calendars_are_listed_with_what_programs_may_write() {
    let agent = Agent::new();
    let (home, holidays) = office(&agent, 1);
    let Reply::Calendars {
        calendars, total, ..
    } = agent.ask(Request::CalendarList(ListRequest::default()))
    else {
        panic!("calendars");
    };
    assert_eq!(total, 3);
    let by_name = |n: &str| calendars.iter().find(|c| c.name == n).unwrap();
    assert_eq!(by_name("Home").id, home.href);
    assert!(by_name("Home").writable && by_name("Home").default && by_name("Home").events);
    assert!(!by_name("Holidays").writable && !by_name("Holidays").default);
    assert_eq!(by_name("Holidays").id, holidays.href);
    // A calendar for tasks alone takes no events.
    assert!(!by_name("Tasks").writable && by_name("Tasks").tasks && !by_name("Tasks").events);
    // A page at a time.
    let Reply::Calendars {
        calendars,
        next_cursor,
        has_more,
        ..
    } = agent.ask(Request::CalendarList(ListRequest {
        limit: 2,
        ..ListRequest::default()
    }))
    else {
        panic!("calendars");
    };
    assert_eq!(calendars.len(), 2);
    assert!(has_more);
    let Reply::Calendars { calendars, .. } = agent.ask(Request::CalendarList(ListRequest {
        cursor: next_cursor,
        ..ListRequest::default()
    })) else {
        panic!("calendars");
    };
    assert_eq!(calendars.len(), 1);
    // Listing needs Counts and senders, nothing more.
    agent.set_scope(Scope::ReadMetadata);
    assert!(matches!(
        agent.ask(Request::CalendarList(ListRequest::default())),
        Reply::Calendars { .. }
    ));
    agent.set_scope(Scope::Off);
    assert_eq!(
        failed(agent.ask(Request::CalendarList(ListRequest::default()))).0,
        Failure::Scope
    );
}

#[test]
fn a_hidden_accounts_calendars_are_left_out() {
    let agent = Agent::new();
    let mut a = Account::new(Provider::Gmail);
    a.email = "ana@gmail.example".into();
    agent.store().save_account(&a).unwrap();
    let home = calendar(1, "home", "Home", true);
    agent.calendars(
        Server {
            google_account: a.id.clone(),
            ..server(1)
        },
        vec![home.clone()],
        vec![stored(
            &home,
            Event {
                uid: "e@x".into(),
                summary: "Secret plan".into(),
                start: at("2027-03-01T09:00:00Z"),
                end: at("2027-03-01T10:00:00Z"),
                ..Default::default()
            },
        )],
    );
    let mut s = AutomationSettings::load(agent.store());
    s.accounts = Some(Vec::new());
    s.save(agent.store()).unwrap();
    let Reply::Calendars { total, .. } = agent.ask(Request::CalendarList(ListRequest::default()))
    else {
        panic!("calendars");
    };
    assert_eq!(total, 0);
    let (events, ..) = events_of(agent.ask(Request::CalendarEvents(EventsRequest {
        from: Some("2027-03-01T00:00:00Z".into()),
        to: Some("2027-03-02T00:00:00Z".into()),
        ..EventsRequest::default()
    })));
    assert!(events.is_empty());
    // Named, it's as one that isn't there.
    let (error, _) = failed(agent.ask(Request::CalendarEvents(EventsRequest {
        calendar: Some("Home".into()),
        ..EventsRequest::default()
    })));
    assert_eq!(error, Failure::NoSuchCalendar);
    let (error, _) = failed(agent.ask(Request::CalendarEventUpdate(EventUpdate {
        uid: "e@x".into(),
        title: Some("x".into()),
        ..EventUpdate::default()
    })));
    assert_eq!(error, Failure::NoSuchEvent);
    // Free and busy times don't count it.
    let Reply::FreeBusy(f) = agent.ask(Request::CalendarFreebusy(FreeBusyRequest {
        from: Some("2027-03-01T00:00:00Z".into()),
        to: Some("2027-03-02T00:00:00Z".into()),
        ..FreeBusyRequest::default()
    })) else {
        panic!("free busy");
    };
    assert!(f.busy.is_empty());
}

#[test]
fn events_come_soonest_first_each_repeat_on_its_own() {
    let agent = Agent::new();
    office(&agent, 1);
    let week = EventsRequest {
        from: Some("2027-03-01T00:00:00Z".into()),
        to: Some("2027-03-08T00:00:00Z".into()),
        ..EventsRequest::default()
    };
    let (events, total, _) = events_of(agent.ask(Request::CalendarEvents(week.clone())));
    assert_eq!(total, 5);
    let titles: Vec<&str> = events.iter().map(|e| e.title.as_str()).collect();
    assert_eq!(
        titles,
        [
            "Standup [31m",
            "Standup [31m",
            "Lunch with Bo",
            "Standup [31m",
            "Optional talk"
        ]
    );
    let standup = &events[0];
    assert_eq!(standup.uid, "standup@x");
    assert!(standup.recurring && standup.busy && standup.writable);
    assert_eq!(standup.occurrence, Some(at("2027-03-01T09:00:00Z")));
    assert_eq!(events[1].occurrence, Some(at("2027-03-02T09:00:00Z")));
    assert_eq!(standup.time_zone, "Europe/Berlin");
    assert_eq!(standup.calendar_name, "Home");
    // Sign-in codes are hidden, as in mail.
    assert!(
        !standup.description.contains("123456"),
        "{}",
        standup.description
    );
    assert!(standup.description.starts_with("Notes\n"));
    // A meeting: its guest, and programs may not change it.
    let lunch = &events[2];
    assert_eq!(lunch.location, "Cafe");
    assert_eq!(lunch.attendees.len(), 1);
    assert_eq!(lunch.attendees[0].email, "bo@example.org");
    assert_eq!(lunch.attendees[0].status, "accepted");
    assert!(!lunch.writable && !lunch.recurring && lunch.occurrence.is_none());
    // Marked free.
    assert!(!events[4].busy);
    // A page at a time, the cursor made for the same request.
    let (page, _, next) = events_of(agent.ask(Request::CalendarEvents(EventsRequest {
        limit: 2,
        ..week.clone()
    })));
    assert_eq!(page.len(), 2);
    let (rest, ..) = events_of(agent.ask(Request::CalendarEvents(EventsRequest {
        cursor: next.clone(),
        ..week.clone()
    })));
    assert_eq!(rest.len(), 3);
    assert_eq!(rest[0].title, "Lunch with Bo");
    let (error, detail) = failed(agent.ask(Request::CalendarEvents(EventsRequest {
        cursor: next,
        calendar: Some("Home".into()),
        ..week.clone()
    })));
    assert_eq!((error, detail.as_str()), (Failure::BadRequest, "cursor"));
    // One calendar's; a calendar that isn't there; too long a range.
    let (events, ..) = events_of(agent.ask(Request::CalendarEvents(EventsRequest {
        calendar: Some("holidays".into()),
        ..week.clone()
    })));
    assert!(events.is_empty());
    assert_eq!(
        failed(agent.ask(Request::CalendarEvents(EventsRequest {
            calendar: Some("Gym".into()),
            ..week.clone()
        })))
        .0,
        Failure::NoSuchCalendar
    );
    assert_eq!(
        failed(agent.ask(Request::CalendarEvents(EventsRequest {
            to: Some("2028-03-08T00:00:00Z".into()),
            ..week.clone()
        }))),
        (Failure::BadRequest, "to".into())
    );
    // Reading events needs Read mail; free times Counts and senders.
    agent.set_scope(Scope::ReadMetadata);
    assert_eq!(
        failed(agent.ask(Request::CalendarEvents(week.clone()))),
        (Failure::Scope, "read_body".into())
    );
    assert!(matches!(
        agent.ask(Request::CalendarFreebusy(FreeBusyRequest::default())),
        Reply::FreeBusy(_)
    ));
    // Not while Picacho is locked. Whether this process's window is
    // unlocked is the process's (other tests' windows lock and unlock it),
    // so it's looked at around each request.
    agent.set_scope(Scope::PimWrite);
    crate::manage::applock::LockSettings {
        passcode: Some(crate::manage::applock::PasscodeHash::new("2468").unwrap()),
        ..Default::default()
    }
    .save(agent.store())
    .unwrap();
    for request in [
        Request::CalendarEvents(week),
        Request::CalendarFreebusy(FreeBusyRequest::default()),
    ] {
        let locked = || crate::manage::applock::locked_now(agent.store());
        let before = locked();
        let reply = agent.ask(request);
        if before && locked() {
            assert_eq!(failed(reply).0, Failure::Locked);
        }
    }
}

#[test]
fn zero_access_events_give_their_times_alone() {
    let agent = Agent::new();
    let home = calendar(1, "home", "Home", true);
    agent.calendars(
        Server {
            proton_account: "p1".into(),
            ..server(1)
        },
        vec![home.clone()],
        vec![stored(
            &home,
            Event {
                uid: "e@x".into(),
                summary: "Doctor".into(),
                description: "Results".into(),
                location: "Clinic".into(),
                start: at("2027-03-01T09:00:00Z"),
                end: at("2027-03-01T10:00:00Z"),
                ..Default::default()
            },
        )],
    );
    let (events, ..) = events_of(agent.ask(Request::CalendarEvents(EventsRequest {
        from: Some("2027-03-01T00:00:00Z".into()),
        to: Some("2027-03-02T00:00:00Z".into()),
        ..EventsRequest::default()
    })));
    assert_eq!(events.len(), 1);
    let e = &events[0];
    assert_eq!(e.content_status, BodyStatus::KeptInMemory);
    assert!(e.title.is_empty() && e.description.is_empty() && e.location.is_empty());
    assert_eq!(e.start, at("2027-03-01T09:00:00Z"));
    assert!(!e.writable);
    let Reply::Calendars { calendars, .. } =
        agent.ask(Request::CalendarList(ListRequest::default()))
    else {
        panic!("calendars");
    };
    assert!(calendars[0].zero_access);
    // Changing one would give back what it says.
    assert_eq!(
        failed(agent.ask(Request::CalendarEventUpdate(EventUpdate {
            uid: "e@x".into(),
            busy: Some(false),
            ..EventUpdate::default()
        })))
        .0,
        Failure::KeptInMemory
    );
}

#[test]
fn free_times_are_in_working_hours_around_what_makes_you_busy() {
    let agent = Agent::new();
    let home = calendar(1, "home", "Home", true);
    // The Monday at least a week ahead, here.
    let mut day = chrono::Local::now().date_naive() + chrono::Duration::days(7);
    while chrono::Datelike::weekday(&day) != chrono::Weekday::Mon {
        day += chrono::Duration::days(1);
    }
    let local = |h: u32| scheduling::at_minutes(day, h * 60, None);
    agent.calendars(
        Server {
            user: "ana@example.org".into(),
            ..server(1)
        },
        vec![home.clone()],
        vec![stored(
            &home,
            Event {
                uid: "busy@x".into(),
                summary: "Review".into(),
                start: local(10),
                end: local(12),
                ..Default::default()
            },
        )],
    );
    let Reply::FreeBusy(f) = agent.ask(Request::CalendarFreebusy(FreeBusyRequest {
        from: Some(day.format("%Y-%m-%d").to_string()),
        to: Some(day.format("%Y-%m-%d").to_string()),
        length_minutes: Some(60),
        ..FreeBusyRequest::default()
    })) else {
        panic!("free busy");
    };
    assert_eq!(
        f.busy,
        [PeriodInfo {
            start: local(10),
            end: local(12)
        }]
    );
    assert_eq!(f.length_minutes, 60);
    assert_eq!(
        f.free,
        [
            PeriodInfo {
                start: local(9),
                end: local(10)
            },
            PeriodInfo {
                start: local(12),
                end: local(17)
            }
        ]
    );
    assert_eq!(f.working_hours.days, ["MO", "TU", "WE", "TH", "FR"]);
    assert_eq!(
        (
            f.working_hours.from.as_str(),
            f.working_hours.until.as_str()
        ),
        ("09:00", "17:00")
    );
    assert!(f.attendees.is_empty() && f.attendees_error.is_none());
    // Others are asked of the calendar server: one that doesn't answer is
    // said, and what's known of you is still given.
    let Reply::FreeBusy(f) = agent.ask(Request::CalendarFreebusy(FreeBusyRequest {
        from: Some(day.format("%Y-%m-%d").to_string()),
        to: Some(day.format("%Y-%m-%d").to_string()),
        attendees: vec!["Bo <bo@example.org>".into()],
        account: None,
        ..FreeBusyRequest::default()
    })) else {
        panic!("free busy");
    };
    assert_eq!(f.busy.len(), 1);
    assert!(f.attendees.is_empty());
    assert!(f.attendees_error.is_some());
    // With an account named that isn't there.
    assert_eq!(
        failed(agent.ask(Request::CalendarFreebusy(FreeBusyRequest {
            attendees: vec!["bo@example.org".into()],
            account: Some("nobody".into()),
            ..FreeBusyRequest::default()
        })))
        .0,
        Failure::NoSuchAccount
    );
    // Addresses are checked.
    for bad in ["not an address", "a@b, c@d", "@example.org"] {
        assert_eq!(
            failed(agent.ask(Request::CalendarFreebusy(FreeBusyRequest {
                attendees: vec![bad.into()],
                ..FreeBusyRequest::default()
            }))),
            (Failure::BadRequest, "attendees".into()),
            "{bad}"
        );
    }
}

#[test]
fn a_new_event_is_saved_without_guests_and_a_dry_run_saves_nothing() {
    let (port, server_thread) = crate::sync::dav::test_server(1, |method, _, _| match method {
        "PUT" => ("201 Created", String::new()),
        _ => ("404 Not Found", String::new()),
    });
    let agent = Agent::new();
    let (home, _) = office(&agent, port);
    let create = EventCreate {
        title: "  Dentist ".into(),
        start: "2027-03-04T09:00:00Z".into(),
        duration_minutes: Some(45),
        location: Some("Main St 1".into()),
        description: Some("Bring the card".into()),
        busy: Some(true),
        ..EventCreate::default()
    };
    // The dry run checks it all and gives the event as it'd be saved.
    let Reply::DryRun {
        event: Some(planned),
        ..
    } = agent.dry(Request::CalendarEventCreate(create.clone()))
    else {
        panic!("a dry run");
    };
    assert_eq!(planned.uid, "");
    assert_eq!(planned.title, "Dentist");
    assert_eq!(planned.end - planned.start, 45 * 60);
    assert_eq!(planned.calendar, home.href);
    assert_eq!(agent.changed.load(Ordering::SeqCst), 0);
    let event = event_of(agent.ask(Request::CalendarEventCreate(create)));
    assert_eq!(event.title, "Dentist");
    assert_eq!(event.location, "Main St 1");
    assert_eq!(event.calendar, home.href);
    assert!(event.busy && event.writable && event.attendees.is_empty());
    assert!(!event.uid.is_empty());
    assert_eq!(agent.changed.load(Ordering::SeqCst), 1);
    let seen = server_thread.join().unwrap();
    assert_eq!(seen.len(), 1);
    let (method, _, body) = &seen[0];
    assert_eq!(method, "PUT");
    assert!(body.contains("SUMMARY:Dentist"), "{body}");
    assert!(body.contains("TRANSP:OPAQUE"), "{body}");
    assert!(!body.contains("ATTENDEE"), "{body}");
    // Kept here as saved.
    let kept = agent.backend.stored_event(&event.uid).unwrap();
    assert_eq!(kept.calendar, home.href);
    assert_eq!(kept.event.summary, "Dentist");
}

#[test]
fn new_events_keep_to_calendars_programs_may_write() {
    let agent = Agent::new();
    office(&agent, 1);
    let create = |calendar: Option<&str>| {
        Request::CalendarEventCreate(EventCreate {
            calendar: calendar.map(str::to_owned),
            title: "Gym".into(),
            start: "2027-03-04T18:00:00Z".into(),
            ..EventCreate::default()
        })
    };
    assert_eq!(
        failed(agent.dry(create(Some("Holidays")))),
        (Failure::ReadOnly, "Holidays".into())
    );
    assert_eq!(
        failed(agent.dry(create(Some("Tasks")))),
        (Failure::ReadOnly, "Tasks".into())
    );
    assert_eq!(
        failed(agent.dry(create(Some("Gym")))).0,
        Failure::NoSuchCalendar
    );
    // Times that make no event.
    for (start, end, field) in [
        ("2027-03-04T18:00:00Z", Some("2027-03-04T17:00:00Z"), "end"),
        ("2027-03-04", Some("2027-03-04T17:00:00Z"), "end"),
        ("2027-03-04T18:00:00Z", Some("2028-04-04T18:00:00Z"), "end"),
        ("2060-03-04T18:00:00Z", None, "start"),
    ] {
        let reply = agent.dry(Request::CalendarEventCreate(EventCreate {
            title: "Gym".into(),
            start: start.into(),
            end: end.map(str::to_owned),
            ..EventCreate::default()
        }));
        assert_eq!(
            failed(reply),
            (Failure::BadRequest, field.into()),
            "{start}"
        );
    }
    // An all-day event's last day is its end's day before.
    let Reply::DryRun { event: Some(e), .. } =
        agent.dry(Request::CalendarEventCreate(EventCreate {
            title: "Trip".into(),
            start: "2027-03-04".into(),
            end: Some("2027-03-06".into()),
            ..EventCreate::default()
        }))
    else {
        panic!("a dry run");
    };
    assert!(e.all_day);
    assert_eq!(e.end - e.start, 3 * 86_400);
    assert_eq!(
        (e.start_local.as_str(), e.end_local.as_str()),
        ("2027-03-04", "2027-03-06")
    );
    // Writing needs Read, draft and calendars.
    agent.set_scope(Scope::TriageAndDrafts);
    assert_eq!(
        failed(agent.ask(create(None))),
        (Failure::Scope, "pim_write".into())
    );
    // With nothing written, a calendar can't be had.
    let empty = Agent::new();
    assert_eq!(
        failed(empty.dry(create(None))),
        (Failure::NoSuchCalendar, String::new())
    );
}

#[test]
fn an_idempotency_key_names_the_event_so_asking_again_finds_it() {
    let (port, server_thread) = crate::sync::dav::test_server(1, |method, _, _| match method {
        "PUT" => ("201 Created", String::new()),
        _ => ("404 Not Found", String::new()),
    });
    let agent = Agent::new();
    office(&agent, port);
    let key = format!("job-{}", uuid::Uuid::new_v4());
    let create = EventCreate {
        title: "Review".into(),
        start: "2027-03-05T10:00:00Z".into(),
        ..EventCreate::default()
    };
    let gate = agent.gate();
    // Asked as another process would: past the process's replays.
    let first = event_of(calendar_event_create(&agent, &gate, &create, Some(&key)).unwrap());
    assert_eq!(first.uid, keyed_uid(&key));
    let again = event_of(calendar_event_create(&agent, &gate, &create, Some(&key)).unwrap());
    assert_eq!(again.uid, first.uid);
    assert_eq!(again.start, first.start);
    // Another request with the same key is refused.
    let other = EventCreate {
        title: "Something else".into(),
        ..create.clone()
    };
    assert_eq!(
        failed(calendar_event_create(&agent, &gate, &other, Some(&key)).unwrap_err()).0,
        Failure::KeyReused
    );
    // One PUT in all.
    assert_eq!(server_thread.join().unwrap().len(), 1);
    assert_ne!(keyed_uid("a"), keyed_uid("b"));
}

#[test]
fn an_event_without_guests_is_changed_and_a_meeting_is_left_alone() {
    let (port, server_thread) = crate::sync::dav::test_server(1, |method, _, _| match method {
        "PUT" => ("204 No Content", String::new()),
        _ => ("404 Not Found", String::new()),
    });
    let agent = Agent::new();
    office(&agent, port);
    let update = EventUpdate {
        uid: "free@x".into(),
        title: Some("Talk".into()),
        start: Some("2027-03-03T16:00:00Z".into()),
        busy: Some(true),
        location: Some("Hall B".into()),
        ..EventUpdate::default()
    };
    let Reply::DryRun {
        event: Some(planned),
        ..
    } = agent.dry(Request::CalendarEventUpdate(update.clone()))
    else {
        panic!("a dry run");
    };
    assert_eq!(planned.title, "Talk");
    let event = event_of(agent.ask(Request::CalendarEventUpdate(update)));
    assert_eq!(event.uid, "free@x");
    assert_eq!(event.title, "Talk");
    assert_eq!(event.location, "Hall B");
    // Its length is kept.
    assert_eq!(
        (event.start, event.end),
        (at("2027-03-03T16:00:00Z"), at("2027-03-03T17:00:00Z"))
    );
    assert!(event.busy);
    let seen = server_thread.join().unwrap();
    assert!(seen[0].2.contains("TRANSP:OPAQUE") && !seen[0].2.contains("TRANSPARENT"));
    assert_eq!(agent.changed.load(Ordering::SeqCst), 1);
    // A meeting is changed in the window, where its guests are told.
    assert_eq!(
        failed(agent.ask(Request::CalendarEventUpdate(EventUpdate {
            uid: "lunch@x".into(),
            title: Some("Lunch".into()),
            ..EventUpdate::default()
        }))),
        (Failure::ReadOnly, "Lunch with Bo".into())
    );
    assert_eq!(
        failed(agent.ask(Request::CalendarEventUpdate(EventUpdate {
            uid: "nothing@x".into(),
            title: Some("x".into()),
            ..EventUpdate::default()
        })))
        .0,
        Failure::NoSuchEvent
    );
    // Not into a calendar programs may not write.
    assert_eq!(
        failed(agent.dry(Request::CalendarEventUpdate(EventUpdate {
            uid: "standup@x".into(),
            calendar: Some("Holidays".into()),
            ..EventUpdate::default()
        })))
        .0,
        Failure::ReadOnly
    );
}

#[test]
fn transparency_is_replaced_and_the_rest_kept() {
    let kept =
        "TRANSP:TRANSPARENT\r\nCATEGORIES:Work\r\nBEGIN:VALARM\r\nTRIGGER:-PT5M\r\nEND:VALARM\r\n";
    let busy = with_transparency(kept, Some(true));
    assert!(busy.starts_with("TRANSP:OPAQUE\r\n"));
    assert!(!busy.contains("TRANSPARENT"));
    assert!(busy.contains("CATEGORIES:Work\r\nBEGIN:VALARM\r\nTRIGGER:-PT5M\r\nEND:VALARM\r\n"));
    assert_eq!(with_transparency(kept, None), kept);
    let e = Event {
        kept: format!("{REQUEST_PROPERTY}:abc\r\n"),
        ..Default::default()
    };
    assert_eq!(kept_fingerprint(&e).as_deref(), Some("abc"));
    assert_eq!(kept_fingerprint(&Event::default()), None);
}
