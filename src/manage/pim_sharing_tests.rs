// Sharing calendars and address books of Google, Microsoft 365 and
// Exchange accounts from Settings (`pim_sharing.rs`), end to end against
// the loopback fakes: Google's (below), Microsoft Graph's
// (`sync/graph/tests.rs`) and Exchange's (`sync/ews/tests.rs`).
use super::*;
use crate::sync::dav::Access;
use crate::sync::rest::test_server::{self, json as answer};
use serde_json::{Value, json};
use std::sync::Mutex as M;

/// What the loopback Google keeps: calendar rules and contact delegates.
#[derive(Default)]
struct Google {
    rules: Vec<Value>,
    delegates: Vec<String>,
    /// Delegation refused (403), as Google does where it isn't allowed.
    refuses: bool,
}

fn decoded(s: &str) -> String {
    percent_encoding::percent_decode_str(s)
        .decode_utf8_lossy()
        .into_owned()
}

/// Google's Calendar, People and Admin APIs, enough to share with.
fn google(state: Arc<M<Google>>) -> test_server::Server {
    test_server::start(move |r| {
        let path = r.path.split('?').next().unwrap_or_default().to_owned();
        let mut g = state.lock().unwrap();
        let acl = "/calendar/v3/calendars/ana%40example.org/acl";
        let delegates = "/admin/contacts/v1/users/ana%40example.org/delegates";
        match (r.method.as_str(), path.as_str()) {
            ("GET", "/calendar/v3/users/me/calendarList") => answer(
                200,
                json!({"items": [
                    {"id": "ana@example.org", "summary": "Ana", "accessRole": "owner", "primary": true},
                    {"id": "team@group.calendar.google.com", "summary": "Team", "accessRole": "writer"},
                ]}),
            ),
            ("GET", p) if p.ends_with("/events") => answer(200, json!({"items": []})),
            ("GET", "/v1/people/me/connections") => answer(
                200,
                json!({"connections": [{"resourceName": "people/c1", "names": [{"displayName": "Bo Berg"}],
                                        "emailAddresses": [{"value": "bo@example.org"}]}]}),
            ),
            ("GET", "/v1/people:searchContacts") => answer(
                200,
                if r.path.contains("query=dee") {
                    json!({"results": [{"person": {"names": [{"displayName": "Dee Dee"}],
                                                   "emailAddresses": [{"value": "dee@example.org"}]}}]})
                } else {
                    json!({})
                },
            ),
            ("GET", p) if p == acl => answer(200, json!({"items": g.rules})),
            ("POST", p) if p == acl => {
                let mut v = r.json();
                v["id"] =
                    format!("user:{}", v["scope"]["value"].as_str().unwrap_or_default()).into();
                g.rules.push(v.clone());
                answer(200, v)
            }
            ("PATCH", p) if p.starts_with(acl) => {
                let id = decoded(&p[acl.len() + 1..]);
                let role = r.json()["role"].clone();
                let Some(rule) = g.rules.iter_mut().find(|x| x["id"] == id.as_str()) else {
                    return answer(404, json!({"error": {"message": "no rule"}}));
                };
                rule["role"] = role;
                answer(200, rule.clone())
            }
            ("DELETE", p) if p.starts_with(acl) => {
                let id = decoded(&p[acl.len() + 1..]);
                g.rules.retain(|x| x["id"] != id.as_str());
                (204, String::new(), Vec::new())
            }
            (_, p) if p.starts_with(delegates) && g.refuses => answer(
                403,
                json!({"error": {"code": 403, "message": "Not Authorized to access this resource/api"}}),
            ),
            ("GET", p) if p == delegates => answer(
                200,
                json!({"delegates": g.delegates.iter().map(|d| json!({"email": d})).collect::<Vec<_>>()}),
            ),
            ("POST", p) if p == delegates => {
                let who = r.json()["email"].as_str().unwrap_or_default().to_owned();
                g.delegates.push(who);
                answer(200, r.json())
            }
            ("DELETE", p) if p.starts_with(delegates) => {
                let who = decoded(&p[delegates.len() + 1..]);
                g.delegates.retain(|d| *d != who);
                answer(200, json!({}))
            }
            _ => answer(404, json!({"error": {"message": "no such thing"}})),
        }
    })
}

#[test]
fn google_calendars_and_workspace_contacts_are_shared() -> Result<()> {
    let path = crate::sys::temp_dir().join(format!("picacho-share-{}", uuid::Uuid::new_v4()));
    let mut b = Backend::new(Arc::new(Store::open(&path)?));
    b.test_secret = Some(Secret {
        access_token: "token".into(),
        expires_at: chrono::Utc::now().timestamp() + 3600,
        ..Default::default()
    });
    let state = Arc::new(M::new(Google {
        rules: vec![
            json!({"id": "user:ana@example.org", "role": "owner", "scope": {"type": "user", "value": "ana@example.org"}}),
            json!({"id": "domain:example.org", "role": "freeBusyReader", "scope": {"type": "domain", "value": "example.org"}}),
        ],
        ..Default::default()
    }));
    let server = google(state.clone());
    let mut a = Account::new(Provider::Gmail);
    a.email = "ana@example.org".into();
    a.oauth = true;
    a.incoming_host = "127.0.0.1".into();
    a.incoming_port = server.port;
    b.store.save_account(&a)?;
    // Calendars, contacts and delegation were allowed before: Google
    // isn't asked again (which would open the browser).
    b.store.set_preference(
        &format!("google_granted:{}", a.id),
        &serde_json::to_string(&[
            crate::sync::oauth::GOOGLE_CALENDAR,
            crate::sync::oauth::GOOGLE_PEOPLE,
            crate::sync::oauth::GOOGLE_CONTACT_DELEGATION,
        ])?,
    )?;
    b.connect_google_calendar(&a)?;
    b.connect_google_contacts(&a)?;

    // Only the account's own calendar: the team's it only uses.
    let own = "google:ana@example.org";
    assert!(b.shares_calendar(own));
    assert!(!b.shares_calendar("google:team@group.calendar.google.com"));
    let list = b.calendar_shares(own)?;
    assert_eq!(list.len(), 1);
    assert_eq!(
        (list[0].principal.as_str(), list[0].access),
        ("domain:example.org", Access::FreeBusy)
    );
    // People: the address typed, and those in the contacts here and at
    // Google.
    let found = b.find_calendar_people(own, "bo")?;
    assert_eq!(found[0].href, "user:bo@example.org");
    assert_eq!(found[0].name, "Bo Berg");
    let found = b.find_calendar_people(own, "dee")?;
    assert_eq!(found[0].href, "user:dee@example.org");
    let found = b.find_calendar_people(own, "cy@example.net")?;
    assert_eq!(found[0].href, "user:cy@example.net");
    assert!(
        b.find_calendar_people(own, "ana@example.org")?.is_empty(),
        "not yourself"
    );
    b.share_calendar(own, "user:bo@example.org", Some(Access::Read))?;
    b.share_calendar(own, "domain:example.org", Some(Access::ReadWrite))?;
    let list = b.calendar_shares(own)?;
    let got: Vec<(&str, Access)> = list
        .iter()
        .map(|s| (s.principal.as_str(), s.access))
        .collect();
    assert_eq!(
        got,
        [
            ("domain:example.org", Access::ReadWrite),
            ("user:bo@example.org", Access::Read)
        ]
    );
    b.share_calendar(own, "domain:example.org", None)?;
    assert_eq!(b.calendar_shares(own)?.len(), 1);

    // Contacts: delegated whole, so read & write only.
    assert!(b.shares_address_books());
    assert_eq!(b.address_book_access(), [Access::ReadWrite]);
    assert!(b.address_book_shares("google:contacts")?.is_empty());
    assert!(
        b.share_address_book("google:contacts", "bo@example.org", Some(Access::Read))
            .is_err()
    );
    let people = b.find_contacts_people("bo")?;
    assert_eq!(
        people[0].href, "bo@example.org",
        "an address, not a rule's scope"
    );
    b.share_address_book("google:contacts", "bo@example.org", Some(Access::ReadWrite))?;
    // Already so: not delegated twice.
    b.share_address_book("google:contacts", "BO@example.org", Some(Access::ReadWrite))?;
    assert_eq!(state.lock().unwrap().delegates, ["bo@example.org"]);
    let list = b.address_book_shares("google:contacts")?;
    assert_eq!(
        (list[0].principal.as_str(), list[0].access),
        ("bo@example.org", Access::ReadWrite)
    );
    b.share_address_book("google:contacts", "bo@example.org", None)?;
    assert!(state.lock().unwrap().delegates.is_empty());
    assert!(
        b.share_address_book("google:other", "bo@example.org", Some(Access::ReadWrite))
            .is_err()
    );
    // Where Google refuses, that's said, and Share isn't offered again
    // until the contacts are connected again.
    state.lock().unwrap().refuses = true;
    let refused = b.address_book_shares("google:contacts").unwrap_err();
    assert!(
        format!("{refused:#}").contains(t!("sync-google-share-contacts-arent-delegated")),
        "{refused:#}"
    );
    assert!(!b.shares_address_books());
    state.lock().unwrap().refuses = false;
    b.connect_google_contacts(&a)?;
    assert!(b.shares_address_books());

    // A personal Google account's contacts aren't delegated.
    let mut personal = a.clone();
    personal.email = "ana@gmail.com".into();
    b.store.save_account(&personal)?;
    assert!(!b.shares_address_books());
    drop(b);
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}

#[test]
fn microsoft_365_calendars_are_shared_but_not_its_address_books() -> Result<()> {
    use crate::sync::graph::tests::{Fake, serve};
    let mut fake = Fake::new();
    fake.calendars = vec![
        json!({"id": "cal1", "name": "Calendar", "canEdit": true, "canShare": true, "isDefaultCalendar": true}),
        json!({"id": "cal2", "name": "Bo's calendar", "canEdit": true, "canShare": false}),
    ];
    fake.permissions = vec![json!({
        "id": "org", "calendar": "cal1", "emailAddress": {"name": "My Organization"},
        "isRemovable": false, "role": "freeBusyRead",
        "allowedRoles": ["none", "freeBusyRead", "limitedRead", "read"],
    })];
    fake.people
        .push(json!({"id": "u1", "displayName": "Cy Park",
        "scoredEmailAddresses": [{"address": "cy@example.com"}]}));
    let (server, fake) = serve(fake);
    let (b, a, path) = super::graph_tests::setup(server.port)?;
    b.connect_graph_calendar(&a)?;
    assert!(b.shares_calendar("graph:cal1"));
    assert!(!b.shares_calendar("graph:cal2"), "someone else's");
    let list = b.calendar_shares("graph:cal1")?;
    assert_eq!(
        (list[0].principal.as_str(), list[0].access),
        ("id:org", Access::FreeBusy)
    );
    let found = b.find_calendar_people("graph:cal1", "cy")?;
    assert_eq!(
        (found[0].href.as_str(), found[0].name.as_str()),
        ("cy@example.com", "Cy Park")
    );
    b.share_calendar("graph:cal1", "cy@example.com", Some(Access::ReadWrite))?;
    b.share_calendar("graph:cal1", "id:org", None)?;
    let list = b.calendar_shares("graph:cal1")?;
    assert_eq!(list.len(), 1);
    assert_eq!(
        (list[0].principal.as_str(), list[0].access),
        ("cy@example.com", Access::ReadWrite)
    );
    assert_eq!(fake.lock().unwrap().permissions[0]["role"], "none");

    // Graph has no sharing for contact folders: not offered, and said so.
    b.connect_graph_contacts(&a)?;
    assert!(!b.shares_address_books());
    let refused = b
        .share_address_book("graph:contacts", "cy@example.com", Some(Access::Read))
        .unwrap_err();
    assert_eq!(
        refused.to_string(),
        t!("manage-contacts-microsoft-365-doesnt-share-address-books")
    );
    drop(b);
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}

#[test]
fn exchange_calendars_and_contacts_are_shared() -> Result<()> {
    use crate::sync::ews::tests::{Fake, serve};
    let mut fake = Fake::new("secret");
    fake.people
        .push(("Cy Park".into(), "cy@corp.example".into()));
    let (server, fake) = serve(fake);
    let (b, a, path) = super::ews_tests::setup(server.port)?;
    b.connect_ews_calendar(&a)?;
    let cal = b
        .calendars()
        .into_iter()
        .find(|c| c.href.starts_with("ews:"))
        .unwrap()
        .href;
    assert!(b.shares_calendar(&cal));
    assert!(b.calendar_shares(&cal)?.is_empty());
    let found = b.find_calendar_people(&cal, "cy")?;
    assert_eq!(found[0].href, "cy@corp.example");
    b.share_calendar(&cal, "cy@corp.example", Some(Access::FreeBusy))?;
    b.share_calendar(&cal, "default", Some(Access::Read))?;
    let got: Vec<(String, Access)> = b
        .calendar_shares(&cal)?
        .into_iter()
        .map(|s| (s.principal, s.access))
        .collect();
    assert_eq!(
        got,
        [
            ("default".to_owned(), Access::Read),
            ("cy@corp.example".to_owned(), Access::FreeBusy)
        ]
    );
    // Exchange refuses someone it doesn't know.
    assert!(
        b.share_calendar(&cal, "eve@nowhere.example", Some(Access::Read))
            .is_err()
    );

    b.connect_ews_contacts(&a)?;
    assert!(b.shares_address_books());
    assert_eq!(b.address_book_access(), [Access::Read, Access::ReadWrite]);
    let books = b.address_books()?;
    let book = &books[0].0;
    b.share_address_book(book, "cy@corp.example", Some(Access::ReadWrite))?;
    assert!(
        b.share_address_book(book, "cy@corp.example", Some(Access::FreeBusy))
            .is_err()
    );
    let list = b.address_book_shares(book)?;
    assert_eq!(
        (list[0].principal.as_str(), list[0].access),
        ("cy@corp.example", Access::ReadWrite)
    );
    assert!(
        fake.lock()
            .unwrap()
            .permissions
            .iter()
            .any(|(id, _)| id == "f-contacts")
    );
    b.share_address_book(book, "cy@corp.example", None)?;
    assert!(b.address_book_shares(book)?.is_empty());
    drop(b);
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}

/// A Google Workspace account's directory is searched for people (with
/// the directory scope given before: Google isn't asked again), those
/// found kept until contacts are read again, never written to Google;
/// where the organization doesn't share its directory, that's remembered
/// until contacts are connected again. Sharing finds them too.
#[test]
fn a_workspace_directory_is_searched_and_its_refusal_remembered() -> Result<()> {
    let path = crate::sys::temp_dir().join(format!("picacho-gdir-{}", uuid::Uuid::new_v4()));
    let mut b = Backend::new(Arc::new(Store::open(&path)?));
    b.test_secret = Some(Secret {
        access_token: "token".into(),
        expires_at: chrono::Utc::now().timestamp() + 3600,
        ..Default::default()
    });
    let refuses = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let refusing = refuses.clone();
    let server = test_server::start(move |r| {
        let path = r.path.split('?').next().unwrap_or_default();
        match (r.method.as_str(), path) {
            ("GET", "/v1/people/me/connections") => answer(200, json!({"connections": []})),
            ("GET", "/v1/people:searchContacts") => answer(200, json!({})),
            ("GET", "/v1/people:searchDirectoryPeople")
                if refusing.load(std::sync::atomic::Ordering::Relaxed) =>
            {
                answer(
                    403,
                    json!({"error": {"code": 403, "message": "Directory sharing is off"}}),
                )
            }
            ("GET", "/v1/people:searchDirectoryPeople") => answer(
                200,
                json!({"people": [{"resourceName": "people/77", "names": [{"displayName": "Eve Ek"}],
                                   "emailAddresses": [{"value": "eve@example.org"}]}]}),
            ),
            _ => answer(404, json!({"error": {"message": "no such thing"}})),
        }
    });
    let mut a = Account::new(Provider::Gmail);
    a.email = "ana@example.org".into();
    a.oauth = true;
    a.incoming_host = "127.0.0.1".into();
    a.incoming_port = server.port;
    b.store.save_account(&a)?;
    b.store.set_preference(
        &format!("google_granted:{}", a.id),
        &serde_json::to_string(&[
            crate::sync::oauth::GOOGLE_PEOPLE,
            crate::sync::oauth::GOOGLE_DIRECTORY,
        ])?,
    )?;
    b.connect_google_contacts(&a)?;
    assert!(b.searches_server_contacts());
    assert_eq!(b.search_server_contacts("eve")?, 1);
    let eve = b
        .contacts()
        .into_iter()
        .find(|c| c.emails == ["eve@example.org"])
        .expect("found in the directory");
    assert!(eve.href.starts_with(crate::sync::google::DIRECTORY_HREF));
    // Kept here, not written to Google (which has no such route).
    b.save_contact(crate::sync::carddav::Card {
        note: "met at the offsite".into(),
        ..eve.clone()
    })?;
    // Sharing offers them too.
    let found = b.google_people(&a, "eve", true)?;
    assert!(
        found.iter().any(|p| p.href == "user:eve@example.org"),
        "{found:?}"
    );

    refuses.store(true, std::sync::atomic::Ordering::Relaxed);
    assert!(b.search_server_contacts("eve").is_err());
    assert!(!b.searches_server_contacts(), "a refusal is remembered");
    refuses.store(false, std::sync::atomic::Ordering::Relaxed);
    b.connect_google_contacts(&a)?;
    assert!(b.searches_server_contacts());

    // A personal Google account has no directory.
    let mut personal = a.clone();
    personal.email = "ana@gmail.com".into();
    b.store.save_account(&personal)?;
    assert!(!b.searches_server_contacts());
    drop(b);
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}
