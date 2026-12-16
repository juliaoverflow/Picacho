//! Who else may see a calendar, and when its owner can be booked.
//!
//! A server that shares by invitation (`dav::sharing`: draft-pot's
//! resource sharing, Nextcloud's, Apple's CalendarServer's) is asked to
//! share for reading or for changing; free-busy alone, which none of them
//! has, is still granted through the ACL where the server has one.
//! Elsewhere sharing is WebDAV access control (RFC 3744): each person
//! given access is an entry in the calendar's ACL granting their principal
//! `read`, `read` and `write`, or CalDAV's `read-free-busy` (RFC 4791
//! §6.1.1). People are found among the server's principals by name or
//! address.
//!
//! Availability (RFC 7953) is the account's VAVAILABILITY, kept on its
//! scheduling inbox (`calendar-availability`, §7.2.4), which the server
//! counts in free-busy answers.
use super::{Server, client};
use crate::sync::dav::sharing::{InviteStatus, Sharee};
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

impl From<Sharee> for Share {
    /// A sharee as sharing lists them: an invitation not taken up says so
    /// in its name.
    fn from(s: Sharee) -> Self {
        let shown = if !s.name.is_empty() {
            s.name.clone()
        } else if let Some(a) = s.addresses.first() {
            a.clone()
        } else {
            s.href.clone()
        };
        let name = match s.status {
            InviteStatus::Accepted => s.name,
            InviteStatus::Pending => t!("sync-dav-sharing-invited", name = shown),
            InviteStatus::Declined => t!("sync-dav-sharing-declined", name = shown),
            InviteStatus::Invalid => t!("sync-dav-sharing-unknown", name = shown),
        };
        Self {
            principal: s.href,
            name,
            addresses: s.addresses,
            access: s.access,
        }
    }
}

/// Who `url` is shared with through its ACL: entries granting a principal
/// some access, with their names and addresses where the server says.
/// The server's own entries (the owner's, protected or inherited ones)
/// aren't shares. `calendar`: free-busy counts (an address book's don't).
pub(crate) fn acl_shares(
    c: &dav::Client,
    url: &url::Url,
    me: &url::Url,
    calendar: bool,
) -> Result<Vec<Share>> {
    let aces = c.acl(url)?;
    let kind = if calendar {
        dav::PrincipalKind::Calendars
    } else {
        dav::PrincipalKind::Contacts
    };
    let people = c.acl_principals(url, kind).unwrap_or_default();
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
        if !calendar && access == dav::Access::FreeBusy {
            continue;
        }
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

/// Who collection `url` is shared with: by invitation where the server
/// shares so (with those its ACL gives free-busy, for a calendar), else
/// through its ACL.
pub(crate) fn collection_shares(
    c: &dav::Client,
    url: &url::Url,
    me: &url::Url,
    calendar: bool,
) -> Result<Vec<Share>> {
    let sharing = c.sharing(url, calendar);
    let Some(dialect) = sharing.dialect else {
        return acl_shares(c, url, me, calendar);
    };
    let mut out: Vec<Share> = c
        .sharees(url, dialect)?
        .into_iter()
        .map(Share::from)
        .collect();
    if calendar && sharing.acl {
        for busy in acl_shares(c, url, me, true).unwrap_or_default() {
            if busy.access == dav::Access::FreeBusy
                && !out.iter().any(|o| o.principal == busy.principal)
            {
                out.push(busy);
            }
        }
    }
    Ok(out)
}

/// Shares collection `url` with `principal` at `access`, or stops sharing
/// it with them (`None`): by invitation where the server shares so (free-
/// busy through the ACL), else through the ACL.
pub(crate) fn share_collection(
    c: &dav::Client,
    url: &url::Url,
    principal: &str,
    access: Option<dav::Access>,
    calendar: bool,
) -> Result<()> {
    let sharing = c.sharing(url, calendar);
    let Some(dialect) = sharing.dialect else {
        return match access {
            Some(dav::Access::FreeBusy) if !calendar => c.revoke(url, principal),
            Some(a) => c.grant(url, principal, &a.privileges()),
            None => c.revoke(url, principal),
        };
    };
    let invited = || -> Result<bool> {
        Ok(c.sharees(url, dialect)?
            .iter()
            .any(|s| same_href(&s.href, principal, url)))
    };
    // A grant of free-busy in the ACL, where the server has one.
    let granted = || -> bool {
        sharing.acl
            && c.acl(url).is_ok_and(|aces| {
                aces.iter().any(|a| {
                    !a.protected
                        && a.inherited.is_none()
                        && matches!(&a.principal, dav::AcePrincipal::Href(h) if same_href(h, principal, url))
                })
            })
    };
    match access {
        Some(dav::Access::FreeBusy) if calendar => {
            ensure!(
                sharing.acl,
                t!("sync-dav-sharing-free-busy-isnt-shared-here")
            );
            if invited()? {
                c.share_resource(url, dialect, principal, None)?;
            }
            c.grant(url, principal, &dav::Access::FreeBusy.privileges())
        }
        Some(dav::Access::FreeBusy) | None => {
            if invited()? {
                c.share_resource(url, dialect, principal, None)?;
            }
            if granted() {
                c.revoke(url, principal)?;
            }
            Ok(())
        }
        Some(a) => {
            c.share_resource(url, dialect, principal, Some(a))?;
            if calendar && granted() {
                c.revoke(url, principal)?;
            }
            Ok(())
        }
    }
}

/// Whether two hrefs name the same principal (or address) on `base`'s
/// server.
fn same_href(a: &str, b: &str, base: &url::Url) -> bool {
    if a.eq_ignore_ascii_case(b) {
        return true;
    }
    match (base.join(a), base.join(b)) {
        (Ok(x), Ok(y)) if x.scheme() != "mailto" && y.scheme() != "mailto" => {
            x.origin() == y.origin()
                && x.path().trim_end_matches('/') == y.path().trim_end_matches('/')
        }
        _ => false,
    }
}

/// Who `calendar` (its href) is shared with (`collection_shares`).
pub fn shares(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
    calendar: &str,
) -> Result<Vec<Share>> {
    let c = client(server, password, tls)?;
    let url = url::Url::parse(calendar)?;
    let (_, me) = c.principal(&dav::start_url(&server.url, "caldav")?)?;
    collection_shares(&c, &url, &me, true)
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
    let mut found = c.search_principals(&me, text, dav::PrincipalKind::Calendars)?;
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
    share_collection(&c, &url, principal, access, true)
}

/// Invitations to others' calendars and address books the account hasn't
/// answered (`dav::Client::share_invitations`), from its principal on
/// the server `given` names (`service`: `caldav` or `carddav`).
pub(crate) fn invitations_at(
    c: &dav::Client,
    given: &str,
    service: &str,
) -> Result<Vec<dav::sharing::Invitation>> {
    let (_, me) = c.principal(&dav::start_url(given, service)?)?;
    c.share_invitations(&me)
}

/// Answers invitation `id` (as `invitations_at` lists it, read again so
/// only one the server sent is answered), accepting it into the account's
/// home for its kind, or declining it. Returns the invitation.
pub(crate) fn answer_at(
    c: &dav::Client,
    given: &str,
    service: &str,
    id: &str,
    accept: bool,
) -> Result<dav::sharing::Invitation> {
    let (_, me) = c.principal(&dav::start_url(given, service)?)?;
    let found = c
        .share_invitations(&me)?
        .into_iter()
        .find(|i| i.id == id)
        .with_context(|| t!("sync-dav-sharing-invitation-gone"))?;
    // CalendarServer's answer goes to the calendar home whatever it was.
    let (home_set, namespace) = if found.address_book && !found.calendar_server {
        ("addressbook-home-set", dav::CARDDAV)
    } else {
        ("calendar-home-set", dav::CALDAV)
    };
    let home = c
        .find_href(&me, home_set, namespace)?
        .with_context(|| t!("sync-dav-this-server-doesnt-say-where-your"))?;
    c.answer_share_invitation(&found, accept, &home)?;
    Ok(found)
}

/// Invitations to others' calendars and address books on the calendar
/// server.
pub fn invitations(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
) -> Result<Vec<dav::sharing::Invitation>> {
    invitations_at(&client(server, password, tls)?, &server.url, "caldav")
}

/// Answers invitation `id` on the calendar server.
pub fn answer_invitation(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
    id: &str,
    accept: bool,
) -> Result<dav::sharing::Invitation> {
    answer_at(
        &client(server, password, tls)?,
        &server.url,
        "caldav",
        id,
        accept,
    )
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
    fn sharing_by_invitation_keeps_free_busy_in_the_acl() -> Result<()> {
        use std::sync::{Arc, Mutex};
        let sent: Arc<Mutex<Vec<String>>> = Arc::default();
        let seen = sent.clone();
        let (port, server) = dav::test_server(10, move |method, path, body| {
            match (method, path) {
            ("OPTIONS", "/cal/ana/home/") => ("200 OK", "DAV: 1, 3, access-control, calendarserver-sharing".into()),
            ("PROPFIND", "/cal/ana/home/") if body.contains("invite") => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\" xmlns:cs=\"http://calendarserver.org/ns/\"><d:response><d:href>/cal/ana/home/</d:href><d:propstat><d:prop><cs:invite><cs:user><d:href>/p/bo/</d:href><cs:common-name>Bo</cs:common-name><cs:invite-noresponse/><cs:access><cs:read/></cs:access></cs:user></cs:invite></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>".into()),
            ("PROPFIND", "/cal/ana/home/") => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:response><d:href>/cal/ana/home/</d:href><d:propstat><d:prop><d:acl><d:ace><d:principal><d:href>/p/cy/</d:href></d:principal><d:grant><d:privilege><c:read-free-busy/></d:privilege></d:grant></d:ace></d:acl></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>".into()),
            ("REPORT", "/cal/ana/home/") => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\"><d:response><d:href>/p/cy/</d:href><d:propstat><d:prop><d:displayname>Cy</d:displayname></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>".into()),
            ("POST", "/cal/ana/home/") | ("ACL", "/cal/ana/home/") => {
                seen.lock().unwrap().push(body.to_owned());
                ("200 OK", String::new())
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
        let tls = || crate::sync::trust::Tls::new(native_tls::TlsConnector::new().unwrap());
        let home = format!("http://127.0.0.1:{port}/cal/ana/home/");
        let list = shares(&srv, "secret", tls(), &home)?;
        assert_eq!(list.len(), 2, "{list:?}");
        assert_eq!(list[0].name, "Bo (invited)");
        assert_eq!(list[0].access, dav::Access::Read);
        assert_eq!(
            (list[1].name.as_str(), list[1].access),
            ("Cy", dav::Access::FreeBusy)
        );
        // Free/busy alone: the invitation goes, the ACL grants it.
        share(
            &srv,
            "secret",
            tls(),
            &home,
            "/p/bo/",
            Some(dav::Access::FreeBusy),
        )?;
        server.join().unwrap();
        let sent = sent.lock().unwrap();
        assert!(
            sent[0].contains("<cs:remove><d:href>/p/bo/</d:href></cs:remove>"),
            "{}",
            sent[0]
        );
        assert!(
            sent[1].contains(
                "<d:href>/p/bo/</d:href></d:principal><d:grant><d:privilege><c:read-free-busy/>"
            ),
            "{}",
            sent[1]
        );
        Ok(())
    }

    #[test]
    fn shares_name_people_but_not_the_owner() -> Result<()> {
        // The server doesn't say it shares by invitation (OPTIONS): its ACL.
        let (port, server) = dav::test_server(4, |method, path, body| {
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
