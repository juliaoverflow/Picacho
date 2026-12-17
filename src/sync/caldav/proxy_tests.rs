use super::*;
use std::sync::{Arc, Mutex};

const PRINCIPAL: &str = "<d:multistatus xmlns:d=\"DAV:\"><d:response><d:href>/p/ana/</d:href><d:propstat><d:prop><d:current-user-principal><d:href>/p/ana/</d:href></d:current-user-principal></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>";

fn members(hrefs: &[String]) -> String {
    let list: String = hrefs
        .iter()
        .map(|h| format!("<d:href>{h}</d:href>"))
        .collect();
    format!(
        "<d:multistatus xmlns:d=\"DAV:\"><d:response><d:href>/g/</d:href><d:propstat><d:prop><d:group-member-set>{list}</d:group-member-set></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>"
    )
}

fn person(href: &str, name: &str, home: &str) -> String {
    format!(
        "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:response><d:href>{href}</d:href><d:propstat><d:prop><d:displayname>{name}</d:displayname><c:calendar-user-address-set><d:href>mailto:{}@example.se</d:href></c:calendar-user-address-set><c:calendar-home-set><d:href>{home}</d:href></c:calendar-home-set></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>",
        name.to_lowercase()
    )
}

fn server(port: u16) -> Server {
    Server {
        url: format!("http://127.0.0.1:{port}"),
        user: "ana".into(),
        ..Default::default()
    }
}

fn tls() -> crate::sync::trust::Tls {
    crate::sync::trust::Tls::new(native_tls::TlsConnector::new().unwrap())
}

#[test]
fn delegates_are_listed_and_changed() -> Result<()> {
    let read = Arc::new(Mutex::new(vec!["/p/cy/".to_owned(), "/p/bo/".to_owned()]));
    let write = Arc::new(Mutex::new(vec!["/p/bo/".to_owned()]));
    let (r, w) = (read.clone(), write.clone());
    let (port, handle) = dav::test_server(21, move |method, path, body| {
        match (method, path) {
            ("PROPFIND", "/p/ana/") if body.contains("resourcetype") => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\" xmlns:cs=\"http://calendarserver.org/ns/\"><d:response><d:href>/p/ana/calendar-proxy-read/</d:href><d:propstat><d:prop><d:resourcetype><d:principal/><cs:calendar-proxy-read/></d:resourcetype></d:prop></d:propstat></d:response><d:response><d:href>/p/ana/calendar-proxy-write/</d:href><d:propstat><d:prop><d:resourcetype><d:principal/><cs:calendar-proxy-write/></d:resourcetype></d:prop></d:propstat></d:response></d:multistatus>".into()),
            ("PROPFIND", "/p/ana/calendar-proxy-read/") => ("207 Multi-Status", members(&r.lock().unwrap())),
            ("PROPFIND", "/p/ana/calendar-proxy-write/") => ("207 Multi-Status", members(&w.lock().unwrap())),
            ("PROPPATCH", group) => {
                let doc = roxmltree::Document::parse(&body[body.find("<?xml").unwrap()..]).unwrap();
                let hrefs: Vec<String> = doc
                    .descendants()
                    .filter(|n| n.tag_name().name() == "href")
                    .filter_map(|n| n.text().map(str::to_owned))
                    .collect();
                if group.contains("write") {
                    *w.lock().unwrap() = hrefs;
                } else {
                    *r.lock().unwrap() = hrefs;
                }
                ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\"/>".into())
            }
            ("PROPFIND", "/p/bo/") => ("207 Multi-Status", person("/p/bo/", "Bo", "/cal/bo/")),
            ("PROPFIND", "/p/cy/") => ("207 Multi-Status", person("/p/cy/", "Cy", "/cal/cy/")),
            ("PROPFIND", _) => ("207 Multi-Status", PRINCIPAL.into()),
            _ => ("404 Not Found", String::new()),
        }
    });
    let list = delegates(&server(port), "secret", tls())?;
    assert_eq!(list.len(), 2, "{list:?}");
    assert_eq!((list[0].label(), list[0].writes), ("Bo".to_owned(), true));
    assert_eq!((list[1].label(), list[1].writes), ("Cy".to_owned(), false));
    assert_eq!(list[1].addresses, ["cy@example.se"]);
    // Cy may change them now: out of the readers, into the writers.
    set_delegate(&server(port), "secret", tls(), "/p/cy/", Some(true))?;
    assert_eq!(*read.lock().unwrap(), ["/p/bo/"]);
    assert_eq!(*write.lock().unwrap(), ["/p/bo/", "/p/cy/"]);
    // Bo is no delegate at all.
    set_delegate(&server(port), "secret", tls(), "/p/bo", None)?;
    assert!(read.lock().unwrap().is_empty());
    assert_eq!(*write.lock().unwrap(), ["/p/cy/"]);
    assert!(set_delegate(&server(port), "secret", tls(), "/p/ana/", Some(false)).is_err());
    handle.join().unwrap();
    Ok(())
}

#[test]
fn a_delegates_calendars_are_read_beside_its_own() -> Result<()> {
    let (port, handle) = dav::test_server(10, |method, path, body| {
        match (method, path) {
        ("PROPFIND", "/p/ana/") if body.contains("calendar-proxy-read-for") => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\" xmlns:cs=\"http://calendarserver.org/ns/\"><d:response><d:href>/p/ana/</d:href><d:propstat><d:prop><cs:calendar-proxy-read-for><d:href>/p/dee/</d:href><d:href>/p/eve/</d:href></cs:calendar-proxy-read-for><cs:calendar-proxy-write-for/></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>".into()),
        ("PROPFIND", "/p/dee/") => ("207 Multi-Status", person("/p/dee/", "Dee", "/cal/dee/")),
        ("PROPFIND", "/cal/dee/") => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:response><d:href>/cal/dee/</d:href><d:propstat><d:prop><d:resourcetype><d:collection/></d:resourcetype></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response><d:response><d:href>/cal/dee/work/</d:href><d:propstat><d:prop><d:resourcetype><d:collection/><c:calendar/></d:resourcetype><d:displayname>Work</d:displayname><d:current-user-privilege-set><d:privilege><d:read/></d:privilege><d:privilege><d:write/></d:privilege></d:current-user-privilege-set></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>".into()),
        ("PROPFIND", _) => ("207 Multi-Status", PRINCIPAL.into()),
        _ => ("404 Not Found", String::new()),
    }
    });
    let who = delegators(&server(port), "secret", tls())?;
    assert_eq!(who.len(), 2);
    assert!(!who[0].writes);
    // Only Dee's are wanted; Eve's aren't read.
    let cals = delegated_calendars(&server(port), "secret", tls(), &["/p/dee/".to_owned()])?;
    assert_eq!(cals.len(), 1, "{cals:?}");
    let work = &cals[0];
    assert_eq!(work.name, "Work (Dee)");
    assert_eq!(work.delegated_by, "/p/dee/");
    assert_eq!(
        (
            work.delegated_address.as_str(),
            work.delegated_name.as_str()
        ),
        ("dee@example.se", "Dee")
    );
    assert!(work.no_sharing && !work.joined);
    // A read delegate doesn't change them, whatever the server said.
    assert!(!work.writable);
    assert!(delegated_calendars(&server(port), "secret", tls(), &[])?.is_empty());
    handle.join().unwrap();
    Ok(())
}

/// A server answering `expand-property` (RFC 3253 §3.8) gives those the
/// account is a delegate of with their names and homes in one request:
/// no PROPFIND for each. An href it leaves as it was is asked about.
#[test]
fn delegators_come_expanded_in_one_report() -> Result<()> {
    let (port, handle) = dav::test_server(6, |method, path, body| {
        match (method, path) {
        ("REPORT", "/p/ana/") => {
            assert!(body.contains("<d:expand-property xmlns:d=\"DAV:\">"), "{body}");
            assert!(body.contains("<d:property name=\"calendar-proxy-write-for\" namespace=\"http://calendarserver.org/ns/\"><d:property name=\"displayname\" namespace=\"DAV:\"/>"), "{body}");
            ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\" xmlns:cs=\"http://calendarserver.org/ns/\"><d:response><d:href>/p/ana/</d:href><d:propstat><d:prop>\
                <cs:calendar-proxy-read-for><d:response><d:href>/p/dee/</d:href><d:propstat><d:prop><d:displayname>Dee</d:displayname><c:calendar-user-address-set><d:href>mailto:dee@example.se</d:href></c:calendar-user-address-set><c:calendar-home-set><d:href>/cal/dee/</d:href></c:calendar-home-set></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response><d:href>/p/eve/</d:href></cs:calendar-proxy-read-for>\
                <cs:calendar-proxy-write-for><d:response><d:href>/p/fay/</d:href><d:propstat><d:prop><d:displayname>Fay</d:displayname></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></cs:calendar-proxy-write-for>\
                </d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>".into())
        }
        ("PROPFIND", "/p/eve/") => ("207 Multi-Status", person("/p/eve/", "Eve", "/cal/eve/")),
        ("PROPFIND", "/cal/dee/") => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:response><d:href>/cal/dee/home/</d:href><d:propstat><d:prop><d:resourcetype><d:collection/><c:calendar/></d:resourcetype><d:displayname>Home</d:displayname></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>".into()),
        ("PROPFIND", "/p/dee/") => panic!("Dee came expanded"),
        ("PROPFIND", _) => ("207 Multi-Status", PRINCIPAL.into()),
        _ => ("404 Not Found", String::new()),
    }
    });
    let who = delegators(&server(port), "secret", tls())?;
    let labels: Vec<(String, bool)> = who.iter().map(|d| (d.label(), d.writes)).collect();
    assert_eq!(
        labels,
        [
            ("Fay".to_owned(), true),
            ("Dee".to_owned(), false),
            ("Eve".to_owned(), false)
        ]
    );
    assert_eq!(who[1].addresses, ["dee@example.se"]);
    // Dee's home came with the report: her calendars are read without
    // asking for her principal.
    let cals = delegated_calendars(&server(port), "secret", tls(), &["/p/dee/".to_owned()])?;
    assert_eq!(cals.len(), 1, "{cals:?}");
    assert_eq!(cals[0].name, "Home (Dee)");
    let seen = handle.join().unwrap();
    assert_eq!(seen.iter().filter(|(m, ..)| m == "REPORT").count(), 2);
    Ok(())
}
