use super::*;
use crate::manage::store::Store;
use std::sync::{Arc, Mutex};

fn backend() -> Result<(Backend, std::path::PathBuf)> {
    let path = crate::sys::temp_dir().join(format!("picacho-dav-invites-{}", uuid::Uuid::new_v4()));
    let mut b = Backend::new(Arc::new(Store::open(&path)?));
    b.test_secret = Some(crate::manage::model::Secret {
        password: "secret".into(),
        ..Default::default()
    });
    Ok((b, path))
}

const PRINCIPAL: &str = "<d:multistatus xmlns:d=\"DAV:\"><d:response><d:href>/p/ana/</d:href><d:propstat><d:prop><d:current-user-principal><d:href>/p/ana/</d:href></d:current-user-principal></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>";

fn notification(kind: &str, uid: &str, name: &str) -> String {
    format!(
        "<CS:notification xmlns:D=\"DAV:\" xmlns:CS=\"http://calendarserver.org/ns/\"><CS:invite-notification shared-type=\"{kind}\"><CS:uid>{uid}</CS:uid><D:href>mailto:ana@x.se</D:href><CS:invite-noresponse/><CS:hosturl><D:href>/cal/bo/{uid}/</D:href></CS:hosturl><CS:organizer><D:href>mailto:bo@x.se</D:href><CS:common-name>Bo</CS:common-name></CS:organizer><CS:access><CS:read-write/></CS:access><CS:summary>{name}</CS:summary></CS:invite-notification></CS:notification>"
    )
}

/// Invitations to calendars are read from the notification collection
/// (an address book's left to Contacts), told among the notices once, and
/// declined there.
#[test]
fn calendar_invitations_are_read_and_answered() -> Result<()> {
    let posted: Arc<Mutex<Vec<String>>> = Arc::default();
    let seen = posted.clone();
    let (port, server) = crate::sync::dav::test_server(13, move |method, path, body| {
        match (method, path) {
            ("PROPFIND", "/p/ana/") if body.contains("notification-URL") => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\"><d:response><d:href>/p/ana/</d:href><d:propstat><d:prop><notification-URL xmlns=\"DAV:\"><d:href>/n/ana/</d:href></notification-URL></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>".into()),
            ("PROPFIND", "/p/ana/") if body.contains("calendar-home-set") => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:response><d:href>/p/ana/</d:href><d:propstat><d:prop><c:calendar-home-set><d:href>/cal/ana/</d:href></c:calendar-home-set></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>".into()),
            ("PROPFIND", "/n/ana/") => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\"><d:response><d:href>/n/ana/1.xml</d:href><d:propstat><d:prop><d:resourcetype/></d:prop></d:propstat></d:response><d:response><d:href>/n/ana/2.xml</d:href><d:propstat><d:prop><d:resourcetype/></d:prop></d:propstat></d:response></d:multistatus>".into()),
            ("GET", "/n/ana/1.xml") => ("200 OK", notification("calendar", "work", "Work")),
            ("GET", "/n/ana/2.xml") => ("200 OK", notification("addressbook", "team", "Team")),
            ("POST", "/cal/ana/") | ("DELETE", "/n/ana/1.xml") => {
                seen.lock().unwrap().push(format!("{method} {body}"));
                ("200 OK", String::new())
            }
            ("PROPFIND", _) => ("207 Multi-Status", PRINCIPAL.into()),
            _ => ("404 Not Found", String::new()),
        }
    });
    let (b, path) = backend()?;
    b.store.set_preference(
        "calendar_server",
        &serde_json::to_string(&caldav::Server {
            url: format!("http://127.0.0.1:{port}"),
            user: "ana".into(),
            ..Default::default()
        })?,
    )?;
    assert!(b.dav_calendar_invitations().is_empty());
    assert_eq!(b.read_dav_invitations(false), 1);
    let waiting = b.dav_calendar_invitations();
    assert_eq!(waiting.len(), 1, "the address book's isn't a calendar's");
    let i = &waiting[0].invitation;
    assert_eq!((i.name.as_str(), i.from.as_str()), ("Work", "Bo"));
    assert_eq!(i.access, crate::sync::dav::Access::ReadWrite);
    assert!(
        b.calendar_notices()
            .iter()
            .any(|n| n.contains("Bo") && n.contains("Work")),
        "{:?}",
        b.calendar_notices()
    );
    // Not again before it's time.
    assert_eq!(b.read_dav_invitations(false), 0);
    // Only an invitation read from the server is answered.
    assert!(
        b.answer_dav_invitation(Pim::Calendar, "", "https://elsewhere.example/n/1.xml", true)
            .is_err()
    );
    b.answer_dav_invitation(Pim::Calendar, "", &i.id, false)?;
    assert!(b.dav_calendar_invitations().is_empty());
    server.join().unwrap();
    let posted = posted.lock().unwrap();
    assert!(posted[0].starts_with("POST ") && posted[0].contains("<cs:invite-declined/>"));
    assert!(posted[1].starts_with("DELETE"));
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

#[test]
fn only_carddav_sources_are_asked() {
    let dav = carddav::Server {
        url: "https://dav.example".into(),
        ..Default::default()
    };
    assert!(dav_contacts(&dav));
    let jmap = carddav::Server {
        jmap_account: "a1".into(),
        ..dav.clone()
    };
    assert!(!dav_contacts(&jmap));
}
