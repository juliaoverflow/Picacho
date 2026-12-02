//! Who else may see a calendar, and when its owner can be booked.
//!
//! Sharing is WebDAV access control (RFC 3744): each person given access
//! is an entry in the calendar's ACL granting their principal `read`,
//! `read` and `write`, or CalDAV's `read-free-busy` (RFC 4791 §6.1.1).
//! People are found among the server's principals by name or address.
//!
//! Availability (RFC 7953) is the account's VAVAILABILITY, kept on its
//! scheduling inbox (`calendar-availability`, §7.2.4), which the server
//! counts in free-busy answers.
use super::{Server, client};
use crate::sync::{dav, ical};
use anyhow::{Context, Result, ensure};

/// Someone a calendar is shared with.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Share {
    /// Their principal, as the server names it.
    pub principal: String,
    pub name: String,
    pub addresses: Vec<String>,
    pub access: dav::Access,
}

/// Who `calendar` (its href) is shared with: entries granting a principal
/// some access, with their names and addresses where the server says.
/// The server's own entries (the owner's, protected or inherited ones)
/// aren't shares.
pub fn shares(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
    calendar: &str,
) -> Result<Vec<Share>> {
    let c = client(server, password, tls)?;
    let url = url::Url::parse(calendar)?;
    let aces = c.acl(&url)?;
    let people = c.acl_principals(&url).unwrap_or_default();
    let (_, me) = c.principal(&dav::start_url(&server.url, "caldav")?)?;
    let mut out = Vec::new();
    for ace in aces
        .iter()
        .filter(|a| !a.invert && !a.protected && a.inherited.is_none() && a.deny.is_empty())
    {
        let dav::AcePrincipal::Href(href) = &ace.principal else {
            continue;
        };
        let Some(access) = dav::Access::of(&ace.grant) else {
            continue;
        };
        let at = url.join(href).ok();
        if at
            .as_ref()
            .is_some_and(|a| a.path().trim_end_matches('/') == me.path().trim_end_matches('/'))
        {
            continue;
        }
        let found = people.iter().find(|p| {
            url.join(&p.href)
                .ok()
                .zip(at.as_ref())
                .is_some_and(|(a, b)| {
                    a.path().trim_end_matches('/') == b.path().trim_end_matches('/')
                })
        });
        out.push(Share {
            principal: href.clone(),
            name: found.map(|f| f.name.clone()).unwrap_or_default(),
            addresses: found.map(|f| f.addresses.clone()).unwrap_or_default(),
            access,
        });
    }
    Ok(out)
}

/// People on the server whose name or address contains `text`, to share
/// with.
pub fn find_people(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
    text: &str,
) -> Result<Vec<dav::FoundPrincipal>> {
    ensure!(
        !text.trim().is_empty(),
        t!("sync-caldav-share-type-a-name-or-address")
    );
    let c = client(server, password, tls)?;
    let (_, me) = c.principal(&dav::start_url(&server.url, "caldav")?)?;
    let mut found = c.search_principals(&me, text)?;
    found.retain(|p| me.join(&p.href).is_ok_and(|u| u.path() != me.path()));
    Ok(found)
}

/// Shares `calendar` with `principal` (a principal's href, as found), with
/// `access`; or, with `None`, stops sharing it with them.
pub fn share(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
    calendar: &str,
    principal: &str,
    access: Option<dav::Access>,
) -> Result<()> {
    let c = client(server, password, tls)?;
    let url = url::Url::parse(calendar)?;
    match access {
        Some(a) => c.grant(&url, principal, &a.privileges()),
        None => c.revoke(&url, principal),
    }
}

/// The account's availability (RFC 7953 §7.2.4), as kept on its
/// scheduling inbox; empty where it has none.
pub fn availability(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
) -> Result<Vec<ical::Availability>> {
    let c = client(server, password, tls)?;
    let inbox = c.inbox(&server.url)?;
    Ok(
        c.property_text(&inbox, "calendar-availability", dav::CALDAV)?
            .map(|text| ical::parse_availability(&text))
            .unwrap_or_default(),
    )
}

/// Replaces the account's availability; empty `list` removes it.
pub fn set_availability(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
    list: &[ical::Availability],
) -> Result<()> {
    let c = client(server, password, tls)?;
    let inbox = c.inbox(&server.url)?;
    let text = (!list.is_empty()).then(|| ical::write_availability(list));
    c.set_property_text(
        &inbox,
        "calendar-availability",
        dav::CALDAV,
        text.as_deref(),
    )
    .context(t!("sync-caldav-share-the-server-didnt-keep-your-hours"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const PRINCIPAL: &str = "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:response><d:href>/p/ana/</d:href><d:propstat><d:prop><d:current-user-principal><d:href>/p/ana/</d:href></d:current-user-principal><c:schedule-inbox-URL><d:href>/inbox/ana/</d:href></c:schedule-inbox-URL></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>";

    #[test]
    fn availability_is_kept_on_the_inbox() -> Result<()> {
        use std::sync::{Arc, Mutex};
        let kept = Arc::new(Mutex::new(String::new()));
        let server_side = kept.clone();
        let (port, server) = dav::test_server(6, move |method, path, body| match (method, path) {
            ("PROPFIND", "/inbox/ana/") => {
                let text = server_side.lock().unwrap().clone();
                (
                    "207 Multi-Status",
                    format!(
                        "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:response><d:href>/inbox/ana/</d:href><d:propstat><d:prop><c:calendar-availability>{}</c:calendar-availability></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>",
                        text.replace('&', "&amp;").replace('<', "&lt;")
                    ),
                )
            }
            ("PROPPATCH", "/inbox/ana/") => {
                assert!(
                    body.contains("<c:calendar-availability>BEGIN:VCALENDAR"),
                    "{body}"
                );
                let doc = roxmltree::Document::parse(&body[body.find("<?xml").unwrap()..]).unwrap();
                let text = doc
                    .descendants()
                    .find(|n| n.tag_name().name() == "calendar-availability")
                    .unwrap()
                    .text()
                    .unwrap()
                    .to_owned();
                *server_side.lock().unwrap() = text;
                ("200 OK", String::new())
            }
            ("PROPFIND", _) => ("207 Multi-Status", PRINCIPAL.into()),
            _ => ("404 Not Found", String::new()),
        });
        let srv = Server {
            url: format!("http://127.0.0.1:{port}"),
            user: "ana".into(),
            ..Default::default()
        };
        let tls = || crate::sync::trust::Tls::new(native_tls::TlsConnector::new().unwrap());
        let week = ical::working_hours(
            "Europe/Berlin",
            &["MO", "FR"],
            8 * 60,
            12 * 60,
            1_795_392_000,
        );
        set_availability(&srv, "secret", tls(), std::slice::from_ref(&week))?;
        let back = availability(&srv, "secret", tls())?;
        assert_eq!(back.len(), 1);
        assert_eq!(
            back[0].available[0].period.recurrence,
            "FREQ=WEEKLY;BYDAY=MO,FR"
        );
        assert_eq!(back[0].available[0].period.tzid, "Europe/Berlin");
        server.join().unwrap();
        Ok(())
    }

    #[test]
    fn shares_name_people_but_not_the_owner() -> Result<()> {
        let (port, server) = dav::test_server(3, |method, path, body| {
            match (method, path) {
            ("PROPFIND", "/cal/ana/home/") => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:response><d:href>/cal/ana/home/</d:href><d:propstat><d:prop><d:acl><d:ace><d:principal><d:href>/p/ana/</d:href></d:principal><d:grant><d:privilege><d:all/></d:privilege></d:grant></d:ace><d:ace><d:principal><d:href>/p/bo/</d:href></d:principal><d:grant><d:privilege><d:read/></d:privilege><d:privilege><d:write/></d:privilege></d:grant></d:ace><d:ace><d:principal><d:href>/p/cy/</d:href></d:principal><d:grant><d:privilege><c:read-free-busy/></d:privilege></d:grant></d:ace></d:acl></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>".into()),
            ("REPORT", "/cal/ana/home/") => {
                assert!(body.contains("acl-principal-prop-set"), "{body}");
                ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:response><d:href>/p/bo/</d:href><d:propstat><d:prop><d:displayname>Bo</d:displayname><c:calendar-user-address-set><d:href>mailto:bo@example.se</d:href></c:calendar-user-address-set></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>".into())
            }
            ("PROPFIND", _) => ("207 Multi-Status", PRINCIPAL.into()),
            _ => ("404 Not Found", String::new()),
        }
        });
        let srv = Server {
            url: format!("http://127.0.0.1:{port}"),
            user: "ana".into(),
            ..Default::default()
        };
        let list = shares(
            &srv,
            "secret",
            crate::sync::trust::Tls::new(native_tls::TlsConnector::new()?),
            &format!("http://127.0.0.1:{port}/cal/ana/home/"),
        )?;
        assert_eq!(list.len(), 2, "{list:?}");
        assert_eq!(
            (list[0].name.as_str(), list[0].access),
            ("Bo", dav::Access::ReadWrite)
        );
        assert_eq!(list[0].addresses, vec!["bo@example.se".to_owned()]);
        assert_eq!(list[1].access, dav::Access::FreeBusy);
        server.join().unwrap();
        Ok(())
    }
}
