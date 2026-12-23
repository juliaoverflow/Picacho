// Several calendar and address-book sources side by side (`pim_sources`):
// a CalDAV server, a Google account (against a loopback Google, as
// `sync/google/tests.rs` describes it) and a subscribed feed, read
// together and each changed where it is.
use super::*;
use crate::sync::caldav::{self, Stored};
use crate::sync::carddav::Card;
use crate::sync::ical::Event;
use crate::sync::rest::test_server::{self, json as answer};
use serde_json::{Value, json};
use std::sync::Mutex as M;

const FEED: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nX-WR-CALNAME:Holidays\r\nBEGIN:VEVENT\r\nUID:midsummer\r\nDTSTART;VALUE=DATE:20270625\r\nDTEND;VALUE=DATE:20270626\r\nSUMMARY:Midsummer Eve\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";

/// A Google account whose APIs are the loopback server at `port`.
fn gmail(b: &Backend, port: u16) -> Result<Account> {
    let mut a = Account::new(Provider::Gmail);
    a.email = "ana@example.org".into();
    a.oauth = true;
    a.incoming_host = "127.0.0.1".into();
    a.incoming_port = port;
    b.store.save_account(&a)?;
    Ok(a)
}

fn backend() -> Result<(Backend, std::path::PathBuf)> {
    let path = crate::sys::temp_dir().join(format!("picacho-pim-{}", uuid::Uuid::new_v4()));
    let mut b = Backend::new(Arc::new(Store::open(&path)?));
    b.test_secret = Some(Secret {
        password: "secret".into(),
        access_token: "token".into(),
        expires_at: chrono::Utc::now().timestamp() + 3600,
        ..Default::default()
    });
    Ok((b, path))
}

/// A Google Calendar keeping events as they're inserted, changed and
/// deleted; an occurrence asked for by its original start is
/// `<series>_<start>`, kept once changed.
fn google_calendar(events: Arc<M<Vec<Value>>>) -> test_server::Server {
    test_server::start(move |r| {
        let path = r.path.split('?').next().unwrap_or_default().to_owned();
        let mut kept = events.lock().unwrap();
        match (r.method.as_str(), path.as_str()) {
            ("GET", p) if p.ends_with("/instances") => {
                let series = p.rsplit('/').nth(1).unwrap_or_default();
                let at = r
                    .path
                    .split("originalStart=")
                    .nth(1)
                    .unwrap_or_default()
                    .split('&')
                    .next()
                    .unwrap_or_default()
                    .replace("%3A", ":");
                answer(
                    200,
                    json!({"items": [{
                        "id": format!("{series}_{}", at.replace([':', '-'], "")),
                        "recurringEventId": series,
                        "originalStartTime": {"dateTime": at},
                    }]}),
                )
            }
            ("GET", "/calendar/v3/users/me/calendarList") => answer(
                200,
                json!({"items": [
                    {"id": "ana@example.org", "summary": "Ana", "accessRole": "owner", "primary": true},
                ]}),
            ),
            ("GET", "/calendar/v3/calendars/ana%40example.org/events") => {
                answer(200, json!({"items": *kept}))
            }
            ("POST", "/calendar/v3/calendars/ana%40example.org/events") => {
                let mut e = r.json();
                e["id"] = format!("n{}", kept.len() + 1).into();
                e["etag"] = "\"1\"".into();
                kept.push(e.clone());
                answer(200, e)
            }
            ("PATCH", p) if p.starts_with("/calendar/v3/calendars/ana%40example.org/events/") => {
                let id = p.rsplit('/').next().unwrap_or_default();
                if id.contains('_') && !kept.iter().any(|e| e["id"] == id) {
                    kept.push(json!({"id": id, "etag": "\"1\""}));
                }
                let Some(e) = kept.iter_mut().find(|e| e["id"] == id) else {
                    return answer(404, json!({"error": {"message": "gone"}}));
                };
                for (k, v) in r.json().as_object().cloned().unwrap_or_default() {
                    e[k] = v;
                }
                answer(200, e.clone())
            }
            ("DELETE", p) if p.starts_with("/calendar/v3/calendars/ana%40example.org/events/") => {
                let id = p.rsplit('/').next().unwrap_or_default().to_owned();
                kept.retain(|e| e["id"] != id.as_str());
                (204, "application/json".into(), Vec::new())
            }
            _ => answer(404, json!({"error": {"message": "no such thing"}})),
        }
    })
}

/// A CalDAV server's calendar, a Google account's and a holiday feed, read
/// together: new events go where chosen, an event moved to another
/// account's calendar goes there and leaves the one it was in, the feed
/// can't be changed, and a source removed takes its events with it.
#[test]
fn calendars_of_several_sources_are_read_together_and_changed_where_they_are() -> Result<()> {
    let (b, path) = backend()?;
    // The first source: a CalDAV server, set up before (as it always was).
    let (dav_port, dav) = crate::sync::dav::test_server(2, |method, _, _| match method {
        "PUT" => ("201 Created", String::new()),
        _ => ("404 Not Found", String::new()),
    });
    let home = format!("http://127.0.0.1:{dav_port}/cal/");
    b.store.set_preference(
        "calendar_server",
        &serde_json::to_string(&caldav::Server {
            url: format!("http://127.0.0.1:{dav_port}"),
            user: "ana".into(),
            ..Default::default()
        })?,
    )?;
    b.store.set_preference(
        "calendars",
        &serde_json::to_string(&[caldav::Calendar {
            href: home.clone(),
            name: "Home".into(),
            writable: true,
            ..Default::default()
        }])?,
    )?;
    let lunch = Stored {
        event: Event {
            uid: "lunch".into(),
            summary: "Lunch".into(),
            start: 1_800_000_000,
            end: 1_800_003_600,
            utc: true,
            ..Default::default()
        },
        calendar: home.clone(),
        href: format!("{home}lunch.ics"),
        etag: "\"1\"".into(),
        ..Default::default()
    };
    b.store.set_preference(
        "calendar_events",
        &serde_json::to_string(std::slice::from_ref(&lunch))?,
    )?;

    // A Google account's calendars beside it.
    let google_events = Arc::new(M::new(vec![json!({
        "id": "g1", "iCalUID": "standup@google.com", "summary": "Standup", "etag": "\"1\"",
        "start": {"dateTime": "2027-01-04T09:00:00Z"}, "end": {"dateTime": "2027-01-04T09:15:00Z"},
    })]));
    let google = google_calendar(google_events.clone());
    let a = gmail(&b, google.port)?;
    assert_eq!(b.add_calendar_source(|| b.connect_google_calendar(&a))?, 1);
    // And a subscribed feed.
    let feed = test_server::start_raw(|_| {
        (
            200,
            "text/calendar".into(),
            FEED.as_bytes().to_vec(),
            vec![("ETag".into(), "\"f1\"".into())],
        )
    });
    assert_eq!(
        b.subscribe_calendar_feed(&format!("{}/holidays.ics", feed.base), "", 0)?,
        1
    );

    let sources = b.calendar_sources();
    assert_eq!(sources.len(), 2);
    let google_id = sources
        .iter()
        .find(|(_, s, _)| !s.google_account.is_empty())
        .unwrap()
        .0
        .clone();
    let feed_id = sources.iter().find(|(_, s, _)| s.feed).unwrap().0.clone();
    assert_eq!(b.calendar_source_label(&google_id), "ana@example.org");
    assert_eq!(b.calendar_source_label(&feed_id), "Holidays");
    // Together: every source's calendars and events.
    let names: Vec<String> = b.calendars().into_iter().map(|c| c.name).collect();
    assert_eq!(names, ["Home", "Ana", "Holidays"]);
    let uids: Vec<String> = b
        .calendar_events()
        .into_iter()
        .map(|s| s.event.uid)
        .collect();
    assert_eq!(
        uids,
        ["standup@google.com", "lunch", "midsummer"],
        "soonest first"
    );
    assert_eq!(b.primary_calendar_server().unwrap().user, "ana");
    // New events go to the first source's calendar unless another is chosen.
    assert_eq!(b.default_calendar().unwrap().href, home);
    b.set_default_calendar("google:ana@example.org")?;
    assert_eq!(b.default_calendar().unwrap().href, "google:ana@example.org");
    let party = b.save_event(
        Event {
            summary: "Party".into(),
            start: 1_800_100_000,
            end: 1_800_103_600,
            utc: true,
            ..Default::default()
        },
        None,
    )?;
    assert_eq!(party.calendar, "google:ana@example.org");
    assert!(
        google_events
            .lock()
            .unwrap()
            .iter()
            .any(|e| e["summary"] == "Party")
    );
    assert!(
        b.in_calendar_source(&google_id, || b.stored_event(&party.event.uid))
            .is_some()
    );
    // Moved to the CalDAV calendar: made there, gone from Google.
    let moved = b.save_event(party.event.clone(), Some(&home))?;
    assert_eq!(moved.calendar, home);
    assert!(
        !google_events
            .lock()
            .unwrap()
            .iter()
            .any(|e| e["summary"] == "Party")
    );
    assert!(
        b.in_calendar_source("", || b.stored_event(&party.event.uid))
            .is_some()
    );
    assert!(
        b.in_calendar_source(&google_id, || b.stored_event(&party.event.uid))
            .is_none()
    );
    // The first source's own event, changed where it is.
    b.save_event(
        Event {
            summary: "Long lunch".into(),
            ..lunch.event.clone()
        },
        None,
    )?;
    let seen: Vec<String> = dav
        .join()
        .unwrap()
        .iter()
        .map(|(m, p, _)| format!("{m} {p}"))
        .collect();
    assert_eq!(seen.len(), 2, "{seen:?}");
    assert!(
        seen[0].starts_with("PUT /cal/") && seen[1] == "PUT /cal/lunch.ics",
        "{seen:?}"
    );
    assert_eq!(b.stored_event("lunch").unwrap().event.summary, "Long lunch");
    // A feed's events are its publisher's.
    let holiday = b.stored_event("midsummer").unwrap();
    assert!(
        b.save_event(
            Event {
                summary: "Mine now".into(),
                ..holiday.event.clone()
            },
            None
        )
        .is_err()
    );
    assert!(b.delete_event("midsummer").is_err());
    assert_eq!(
        b.stored_event("midsummer").unwrap().event.summary,
        "Midsummer Eve"
    );
    // Read just now: not read again until its interval has passed.
    assert_eq!(b.sync_due_feeds(), 0);
    // Read again when asked.
    assert_eq!(b.in_calendar_source(&feed_id, || b.sync_calendar())?, 1);
    // A source removed takes its calendars and events with it.
    b.remove_calendar_source(&feed_id)?;
    assert!(b.stored_event("midsummer").is_none());
    assert_eq!(b.calendar_sources().len(), 1);
    assert!(
        b.store
            .preference(&format!("calendar_events@{feed_id}"))
            .is_none()
    );
    // The first disconnected, the other stays.
    b.disconnect_calendar()?;
    assert!(b.primary_calendar_server().is_none());
    assert_eq!(b.calendar_server().unwrap().google_account, a.id);
    assert_eq!(b.default_calendar().unwrap().href, "google:ana@example.org");
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// Contacts kept on this computer, and a Google account's beside them:
/// shown together, each saved and deleted where it is.
#[test]
fn contacts_of_several_sources_are_read_together_and_changed_where_they_are() -> Result<()> {
    let (b, path) = backend()?;
    let people = Arc::new(M::new(vec![json!({
        "resourceName": "people/c1", "etag": "e1",
        "names": [{"displayName": "Bo Berg"}], "emailAddresses": [{"value": "bo@example.se"}],
    })]));
    let kept = people.clone();
    let google = test_server::start(move |r| {
        let path = r.path.split('?').next().unwrap_or_default().to_owned();
        let mut kept = kept.lock().unwrap();
        match (r.method.as_str(), path.as_str()) {
            ("GET", "/v1/people/me/connections") => answer(200, json!({"connections": *kept})),
            ("POST", "/v1/people:createContact") => {
                let mut p = r.json();
                p["resourceName"] = format!("people/c{}", kept.len() + 1).into();
                p["names"][0]["displayName"] = p["names"][0]["unstructuredName"].clone();
                kept.push(p.clone());
                answer(200, p)
            }
            ("DELETE", p) if p.ends_with(":deleteContact") => {
                let resource = p
                    .trim_start_matches("/v1/")
                    .trim_end_matches(":deleteContact")
                    .to_owned();
                kept.retain(|x| x["resourceName"] != resource.as_str());
                answer(200, json!({}))
            }
            _ => answer(404, json!({"error": {"message": "no such thing"}})),
        }
    });
    // One kept on this computer.
    let cy = b.save_contact(Card {
        name: "Cy".into(),
        emails: vec!["cy@x.net".into()],
        ..Default::default()
    })?;
    assert!(cy.href.is_empty());
    let a = gmail(&b, google.port)?;
    assert_eq!(b.add_contacts_source(|| b.connect_google_contacts(&a))?, 1);
    let (google_id, server, _) = b.contacts_sources().remove(0);
    assert!(server.google_account == a.id);
    let names: Vec<String> = b.contacts().into_iter().map(|c| c.name).collect();
    assert_eq!(names, ["Cy", "Bo Berg"]);
    // New contacts go to the account's server, the only one set up.
    assert_eq!(b.default_contacts_source(), google_id);
    let di = b.save_contact(Card {
        name: "Di".into(),
        emails: vec!["di@example.org".into()],
        ..Default::default()
    })?;
    assert_eq!(di.href, "google:people/c2");
    assert_eq!(people.lock().unwrap().len(), 2);
    // Cy, edited, stays on this computer.
    let cy = b.save_contact(Card {
        phones: vec!["555".into()],
        ..cy
    })?;
    assert!(cy.href.is_empty());
    assert_eq!(b.in_contacts_source("", || b.contacts()).len(), 1);
    assert_eq!(b.contacts().len(), 3);
    // Bo, deleted: from Google.
    let bo = b
        .contacts()
        .into_iter()
        .find(|c| c.name == "Bo Berg")
        .unwrap();
    b.delete_contact(&bo.uid)?;
    assert_eq!(people.lock().unwrap().len(), 1);
    // Removed, the account's contacts go; this computer's stay.
    b.remove_contacts_source(&google_id)?;
    let names: Vec<String> = b.contacts().into_iter().map(|c| c.name).collect();
    assert_eq!(names, ["Cy"]);
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

#[test]
fn a_new_contact_goes_to_the_address_book_chosen() -> Result<()> {
    let (b, path) = backend()?;
    let (port, dav) = crate::sync::dav::test_server(1, |method, _, _| match method {
        "PUT" => ("201 Created", String::new()),
        _ => ("404 Not Found", String::new()),
    });
    let base = format!("http://127.0.0.1:{port}");
    let (home, work) = (format!("{base}/card/home/"), format!("{base}/card/work/"));
    let book = |name: &str, writable: bool| crate::sync::carddav::BookLimits {
        name: name.into(),
        writable,
        ..Default::default()
    };
    b.store.set_preference(
        "contacts_server",
        &serde_json::to_string(&crate::sync::carddav::Server {
            url: base.clone(),
            user: "ana".into(),
            book: home.clone(),
            books: [
                (home.clone(), book("Personal", true)),
                (work.clone(), book("Work", true)),
                (format!("{base}/card/shared/"), book("Shared", false)),
            ]
            .into(),
            ..Default::default()
        })?,
    )?;
    let card = |uid: &str, href: String| Card {
        uid: uid.into(),
        name: uid.into(),
        href,
        ..Default::default()
    };
    b.store.set_preference(
        "contacts",
        &serde_json::to_string(&[
            card("Bo", format!("{home}bo.vcf")),
            card("Cy", format!("{work}cy.vcf")),
        ])?,
    )?;
    // Each book, by name, and where new contacts go unless told.
    let books = b.address_book_list();
    let names: Vec<(&str, bool)> = books
        .iter()
        .map(|b| (b.name.as_str(), b.writable))
        .collect();
    assert_eq!(
        names,
        [("Personal", true), ("Shared", false), ("Work", true)]
    );
    assert_eq!(b.default_address_book(), (String::new(), home.clone()));
    // Each card's book, by where it's kept.
    let of = |uid: &str| {
        let (source, card) = b
            .contacts_by_source(|_| true)
            .into_iter()
            .find(|(_, c)| c.uid == uid)
            .unwrap();
        Backend::book_of(&books, &source, &card).map(|b| b.name.clone())
    };
    assert_eq!(of("Bo").as_deref(), Some("Personal"));
    assert_eq!(of("Cy").as_deref(), Some("Work"));
    // Saved in Work rather than Personal.
    let di = b.save_contact_in(
        Card {
            name: "Di".into(),
            emails: vec!["di@example.org".into()],
            ..Default::default()
        },
        "",
        &work,
    )?;
    assert!(di.href.starts_with(&work), "{}", di.href);
    let seen = dav.join().unwrap();
    assert!(
        seen[0].0 == "PUT" && seen[0].1.starts_with("/card/work/"),
        "{seen:?}"
    );
    assert_eq!(of(&di.uid).as_deref(), Some("Work"));
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// Offline, contacts saved and deleted are kept as they were left and
/// wait; one saved and deleted offline is never sent. The next read sends
/// the rest first: the new card once, as last edited, and the deletion.
#[test]
fn contacts_changed_offline_wait_for_the_connection() -> Result<()> {
    let (b, path) = backend()?;
    let people = Arc::new(M::new(vec![json!({
        "resourceName": "people/c1", "etag": "e1",
        "names": [{"displayName": "Bo Berg"}], "emailAddresses": [{"value": "bo@example.se"}],
    })]));
    let kept = people.clone();
    let google = test_server::start(move |r| {
        let path = r.path.split('?').next().unwrap_or_default().to_owned();
        let mut kept = kept.lock().unwrap();
        match (r.method.as_str(), path.as_str()) {
            ("GET", "/v1/people/me/connections") => answer(200, json!({"connections": *kept})),
            ("POST", "/v1/people:createContact") => {
                let mut p = r.json();
                p["resourceName"] = format!("people/c{}", kept.len() + 10).into();
                p["names"][0]["displayName"] = p["names"][0]["unstructuredName"].clone();
                kept.push(p.clone());
                answer(200, p)
            }
            ("DELETE", p) if p.ends_with(":deleteContact") => {
                let resource = p
                    .trim_start_matches("/v1/")
                    .trim_end_matches(":deleteContact")
                    .to_owned();
                kept.retain(|x| x["resourceName"] != resource.as_str());
                answer(200, json!({}))
            }
            _ => answer(404, json!({"error": {"message": "no such thing"}})),
        }
    });
    let mut a = gmail(&b, google.port)?;
    b.add_contacts_source(|| b.connect_google_contacts(&a))?;
    // Offline: nothing listens where the account's APIs were.
    a.incoming_port = std::net::TcpListener::bind("127.0.0.1:0")?
        .local_addr()?
        .port();
    b.store.save_account(&a)?;
    let ed = b.save_contact(Card {
        name: "Ed".into(),
        emails: vec!["ed@example.org".into()],
        ..Default::default()
    })?;
    assert!(ed.href.is_empty(), "not on the server yet");
    b.save_contact(Card {
        phones: vec!["555 0100".into()],
        ..ed
    })?;
    let fay = b.save_contact(Card {
        name: "Fay".into(),
        emails: vec!["fay@example.org".into()],
        ..Default::default()
    })?;
    b.delete_contact(&fay.uid)?;
    let bo = b
        .contacts()
        .into_iter()
        .find(|c| c.name == "Bo Berg")
        .unwrap();
    b.delete_contact(&bo.uid)?;
    let names: Vec<String> = b.contacts().into_iter().map(|c| c.name).collect();
    assert_eq!(names, ["Ed"]);
    assert_eq!(b.contacts_changes_waiting(), 2, "Ed once, and Bo");
    assert_eq!(people.lock().unwrap().len(), 1, "nothing sent");

    // Online again: read, after the changes are sent.
    a.incoming_port = google.port;
    b.store.save_account(&a)?;
    b.sync_contacts()?;
    assert_eq!(b.contacts_changes_waiting(), 0);
    assert!(b.contacts_offline_problems().is_empty());
    let on_server: Vec<String> = people
        .lock()
        .unwrap()
        .iter()
        .map(|p| {
            p["names"][0]["displayName"]
                .as_str()
                .unwrap_or_default()
                .to_owned()
        })
        .collect();
    assert_eq!(on_server, ["Ed"]);
    let cards = b.contacts();
    assert_eq!(cards.len(), 1);
    assert!(
        cards[0].href.starts_with("google:people/"),
        "{:?}",
        cards[0]
    );
    assert_eq!(cards[0].phones, ["555 0100"]);
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// What an app wrote that Google Calendar doesn't keep (its own property,
/// categories, a location's coordinates) comes back with the item after a
/// sync, while what Google keeps is Google's: changed there later, it isn't
/// undone, and an alarm Google rewrote is served as Google has it.
#[test]
fn what_an_app_wrote_that_the_account_drops_is_kept_aside() -> Result<()> {
    use crate::manage::backend::dav_server::{Doors, Holds};
    use crate::sync::dav_server::{Condition, http::Gate};
    let (b, path) = backend()?;
    let google_events = Arc::new(M::new(Vec::new()));
    let google = google_calendar(google_events.clone());
    let a = gmail(&b, google.port)?;
    b.connect_google_calendar(&a)?;
    let b = Arc::new(b);
    b.set_dav_enabled(true)?;
    let cal = b
        .dav_offered()
        .into_iter()
        .find(|o| o.holds == Holds::Calendar)
        .unwrap();
    b.set_dav_served(&cal.id, true)?;
    let (app, password) = b.add_dav_app("Thunderbird", false, Vec::new())?;
    let repo = || Doors::new(b.clone()).open(&app.user, &password).unwrap();
    let text = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:fid-1\r\nDTSTART:20270104T090000Z\r\nDTEND:20270104T100000Z\r\nSUMMARY:Planning\r\nDESCRIPTION:Bring notes\r\nX-APP-THING:kept\r\nCATEGORIES:Work\r\nGEO:1.5;2.5\r\nBEGIN:VALARM\r\nACTION:AUDIO\r\nTRIGGER:-PT10M\r\nEND:VALARM\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
    let etag = repo().write(&cal.id, "fid-1.ics", text, &Condition::New)?;
    assert_eq!(repo().read(&cal.id, "fid-1.ics")?.unwrap().0, etag);

    // Read back from Google, which keeps neither of them.
    b.sync_calendar()?;
    let (after, served) = repo().read(&cal.id, "fid-1.ics")?.unwrap();
    for kept in [
        "X-APP-THING:kept",
        "CATEGORIES:Work",
        "GEO:1.5;2.5",
        "DESCRIPTION:Bring notes",
    ] {
        assert!(served.contains(kept), "{kept} in {served}");
    }
    // One alarm: Google's, which it keeps (rewritten).
    assert_eq!(served.matches("BEGIN:VALARM").count(), 1, "{served}");
    assert_eq!(
        repo().read(&cal.id, "fid-1.ics")?.unwrap().0,
        after,
        "stable"
    );

    // Google's description changed elsewhere: Google's wins from now on.
    for e in google_events.lock().unwrap().iter_mut() {
        e["description"] = "Bring the slides".into();
        e["etag"] = "\"2\"".into();
    }
    b.sync_calendar()?;
    let served = repo().read(&cal.id, "fid-1.ics")?.unwrap().1;
    assert!(served.contains("DESCRIPTION:Bring the slides"), "{served}");
    assert!(!served.contains("Bring notes"), "{served}");
    assert!(served.contains("X-APP-THING:kept"), "{served}");

    // Written again without its own property: it's gone.
    let now = repo().read(&cal.id, "fid-1.ics")?.unwrap();
    let again = now.1.replace("X-APP-THING:kept\r\n", "");
    repo().write(&cal.id, "fid-1.ics", &again, &Condition::Match(now.0))?;
    b.sync_calendar()?;
    let served = repo().read(&cal.id, "fid-1.ics")?.unwrap().1;
    assert!(!served.contains("X-APP-THING"), "{served}");
    assert!(served.contains("CATEGORIES:Work"), "{served}");

    // Removed: its overlay goes with it.
    let etag = repo().read(&cal.id, "fid-1.ics")?.unwrap().0;
    repo().remove(&cal.id, "fid-1.ics", Some(&etag))?;
    assert!(
        b.store
            .preference(&format!("dav_server_overlay@{}", cal.id))
            .is_none()
    );
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}

/// Google keeps RDATEs as times alone: a repeat with its own length (an
/// RDATE period) is saved as a changed occurrence with that end, once.
#[test]
fn rdate_periods_go_to_google_as_changed_occurrences() -> Result<()> {
    let (b, path) = backend()?;
    let google_events = Arc::new(M::new(Vec::new()));
    let google = google_calendar(google_events.clone());
    let a = gmail(&b, google.port)?;
    b.connect_google_calendar(&a)?;
    let start = 1_799_053_200; // 2027-01-04 09:00 UTC
    let extra = start + 2 * 86_400;
    let event = Event {
        uid: "workshop".into(),
        summary: "Workshop".into(),
        start,
        end: start + 3600,
        utc: true,
        rdates: vec![extra],
        rdate_periods: vec![(extra, extra + 3 * 3600)],
        ..Default::default()
    };
    let saved = b.save_event(event, None)?;
    let kept = google_events.lock().unwrap().clone();
    let series = kept.iter().find(|e| e["iCalUID"] == "workshop").unwrap();
    assert_eq!(series["recurrence"], json!(["RDATE:20270106T090000Z"]));
    let id = series["id"].as_str().unwrap();
    let occurrence = kept
        .iter()
        .find(|e| e["id"] == format!("{id}_20270106T090000Z").as_str())
        .unwrap();
    assert_eq!(occurrence["end"]["dateTime"], "2027-01-06T12:00:00Z");
    assert_eq!(saved.overrides.len(), 1);
    assert_eq!(saved.overrides[0].end, extra + 3 * 3600);
    // Saved again unchanged: that occurrence isn't added twice.
    let patches = kept.len();
    b.save_event(saved.event.clone(), None)?;
    assert_eq!(google_events.lock().unwrap().len(), patches);
    drop(b);
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}
