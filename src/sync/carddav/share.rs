//! Who else may see an address book: WebDAV access control (RFC 3744),
//! as calendars are shared (`caldav::shares`): an entry granting a
//! principal `read`, or `read` and `write`.
use super::{Server, client};
use crate::sync::{caldav, dav};
use anyhow::Result;

/// Who the address book `book` (its href) is shared with.
pub fn book_shares(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
    book: &str,
) -> Result<Vec<caldav::Share>> {
    let c = client(server, password, tls)?;
    let url = url::Url::parse(book)?;
    let (_, me) = c.principal(&dav::start_url(&server.url, "carddav")?)?;
    let people = c.acl_principals(&url).unwrap_or_default();
    Ok(c.acl(&url)?
        .into_iter()
        .filter(|a| !a.invert && !a.protected && a.inherited.is_none() && a.deny.is_empty())
        .filter_map(|a| {
            let dav::AcePrincipal::Href(href) = a.principal else {
                return None;
            };
            // Free-busy is a calendar's; an address book is read or written.
            let access = dav::Access::of(&a.grant).filter(|x| *x != dav::Access::FreeBusy)?;
            let at = url.join(&href).ok()?;
            if at.path().trim_end_matches('/') == me.path().trim_end_matches('/') {
                return None;
            }
            let found = people.iter().find(|p| {
                url.join(&p.href).is_ok_and(|u| {
                    u.path().trim_end_matches('/') == at.path().trim_end_matches('/')
                })
            });
            Some(caldav::Share {
                principal: href,
                name: found.map(|f| f.name.clone()).unwrap_or_default(),
                addresses: found.map(|f| f.addresses.clone()).unwrap_or_default(),
                access,
            })
        })
        .collect())
}

/// People on the contacts server whose name or address contains `text`,
/// to share an address book with (RFC 3744 §9.4, as `caldav::find_people`).
pub fn find_people(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
    text: &str,
) -> Result<Vec<dav::FoundPrincipal>> {
    anyhow::ensure!(
        !text.trim().is_empty(),
        t!("sync-caldav-share-type-a-name-or-address")
    );
    let c = client(server, password, tls)?;
    let (_, me) = c.principal(&dav::start_url(&server.url, "carddav")?)?;
    let mut found = c.search_principals(&me, text)?;
    found.retain(|p| me.join(&p.href).is_ok_and(|u| u.path() != me.path()));
    Ok(found)
}

/// Shares the address book `book` with `principal`, reading or reading
/// and writing; `None` stops sharing it with them.
pub fn share_book(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
    book: &str,
    principal: &str,
    access: Option<dav::Access>,
) -> Result<()> {
    let c = client(server, password, tls)?;
    let url = url::Url::parse(book)?;
    match access {
        Some(dav::Access::FreeBusy) | None => c.revoke(&url, principal),
        Some(a) => c.grant(&url, principal, &a.privileges()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn address_books_are_shared_by_acl() -> Result<()> {
        let (port, server) = dav::test_server(2, |method, path, body| {
            match (method, path) {
            ("PROPFIND", "/ab/ana/") => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\"><d:response><d:href>/ab/ana/</d:href><d:propstat><d:prop><d:acl/></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>".into()),
            ("ACL", "/ab/ana/") => {
                assert!(body.contains("<d:href>/p/bo/</d:href></d:principal><d:grant><d:privilege><d:read/></d:privilege></d:grant>"), "{body}");
                ("200 OK", String::new())
            }
            _ => ("404 Not Found", String::new()),
        }
        });
        let srv = Server {
            url: format!("http://127.0.0.1:{port}"),
            user: "ana".into(),
            ..Default::default()
        };
        share_book(
            &srv,
            "secret",
            crate::sync::trust::Tls::new(native_tls::TlsConnector::new()?),
            &format!("http://127.0.0.1:{port}/ab/ana/"),
            "/p/bo/",
            Some(dav::Access::Read),
        )?;
        server.join().unwrap();
        Ok(())
    }
}
