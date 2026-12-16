//! Who else may see an address book, as calendars are shared
//! (`caldav::shares`): by invitation where the server shares so
//! (`dav::sharing`), else WebDAV access control (RFC 3744), an entry
//! granting a principal `read`, or `read` and `write`.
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
    caldav::collection_shares(&c, &url, &me, false)
}

/// People on the contacts server whose name or address contains `text`,
/// to share an address book with (RFC 3744 §9.4, as `caldav::find_people`,
/// by the addresses a contacts server keeps: `dav::PrincipalKind`).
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
    let mut found = c.search_principals(&me, text, dav::PrincipalKind::Contacts)?;
    found.retain(|p| me.join(&p.href).is_ok_and(|u| u.path() != me.path()));
    Ok(found)
}

/// Shares the address book `book` with `principal`, reading or reading
/// and writing; `None` (or free-busy, which is a calendar's) stops sharing
/// it with them.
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
    let access = access.filter(|a| *a != dav::Access::FreeBusy);
    caldav::share_collection(&c, &url, principal, access, false)
}

/// Invitations to others' address books (and calendars) on the contacts
/// server.
pub fn invitations(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
) -> Result<Vec<dav::sharing::Invitation>> {
    caldav::invitations_at(&client(server, password, tls)?, &server.url, "carddav")
}

/// Answers invitation `id` on the contacts server.
pub fn answer_invitation(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
    id: &str,
    accept: bool,
) -> Result<dav::sharing::Invitation> {
    caldav::answer_at(
        &client(server, password, tls)?,
        &server.url,
        "carddav",
        id,
        accept,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn address_books_are_shared_by_acl() -> Result<()> {
        let (port, server) = dav::test_server(3, |method, path, body| {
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
