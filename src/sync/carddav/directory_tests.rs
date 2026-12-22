use super::super::*;
use super::*;

const PRINCIPAL: &str = "<d:multistatus xmlns:d=\"DAV:\"><d:response><d:href>/.well-known/carddav</d:href><d:propstat><d:prop><d:current-user-principal><d:href>/p/ana/</d:href></d:current-user-principal></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>";
/// The principal: its home, and a directory gateway; one elsewhere isn't
/// taken (the password would go there).
const HOMES: &str = "<d:multistatus xmlns:d=\"DAV:\" xmlns:r=\"urn:ietf:params:xml:ns:carddav\"><d:response><d:href>/p/ana/</d:href><d:propstat><d:prop><r:addressbook-home-set><d:href>/ab/ana/</d:href></r:addressbook-home-set><r:directory-gateway><d:href>/directory/</d:href><d:href>https://elsewhere.example/dir/</d:href></r:directory-gateway></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>";
/// The home: a book, and a book marked directory.
const BOOKS: &str = "<d:multistatus xmlns:d=\"DAV:\" xmlns:r=\"urn:ietf:params:xml:ns:carddav\"><d:response><d:href>/ab/ana/own/</d:href><d:propstat><d:prop><d:resourcetype><d:collection/><r:addressbook/></d:resourcetype><d:displayname>Own</d:displayname></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response><d:response><d:href>/ab/ana/staff/</d:href><d:propstat><d:prop><d:resourcetype><d:collection/><r:addressbook/><r:directory/></d:resourcetype><d:displayname>Staff</d:displayname></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>";

fn cards(items: &[(&str, &str)]) -> String {
    let responses: String = items
        .iter()
        .map(|(href, name)| {
            format!(
                "<d:response><d:href>{href}</d:href><d:propstat><d:prop><d:getetag>\"1\"</d:getetag><r:address-data>BEGIN:VCARD\nVERSION:3.0\nUID:{name}\nFN:{name}\nEMAIL:{}@example.org\nEND:VCARD\n</r:address-data></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response>",
                name.to_lowercase()
            )
        })
        .collect();
    format!(
        "<d:multistatus xmlns:d=\"DAV:\" xmlns:r=\"urn:ietf:params:xml:ns:carddav\">{responses}</d:multistatus>"
    )
}

fn tls() -> crate::sync::trust::Tls {
    crate::sync::trust::Tls::new(native_tls::TlsConnector::new().unwrap())
}

fn server(port: u16) -> Server {
    Server {
        url: format!("http://127.0.0.1:{port}"),
        user: "ana".into(),
        ..Default::default()
    }
}

fn respond(method: &str, path: &str, body: &str) -> (&'static str, String) {
    match (method, path) {
        ("PROPFIND", "/.well-known/carddav") => ("207 Multi-Status", PRINCIPAL.into()),
        ("PROPFIND", "/p/ana/") => {
            // The home set and the gateways in one PROPFIND.
            assert!(
                body.contains("<c:addressbook-home-set/><c:directory-gateway/>"),
                "{body}"
            );
            ("207 Multi-Status", HOMES.into())
        }
        ("PROPFIND", "/ab/ana/") => ("207 Multi-Status", BOOKS.into()),
        ("REPORT", "/ab/ana/own/") => {
            ("207 Multi-Status", cards(&[("/ab/ana/own/ana.vcf", "Ana")]))
        }
        ("REPORT", "/ab/ana/staff/") | ("REPORT", "/directory/") => {
            // Asked for a few by name or address, never listed whole.
            assert!(body.contains("<c:prop-filter name=\"FN\">"), "{body}");
            assert!(body.contains("<c:prop-filter name=\"EMAIL\">"), "{body}");
            assert!(body.contains("<c:limit><c:nresults>"), "{body}");
            let found = if path == "/directory/" {
                cards(&[("/directory/bo.vcf", "Bo")])
            } else {
                cards(&[("/ab/ana/staff/cy.vcf", "Cy")])
            };
            ("207 Multi-Status", found)
        }
        _ => ("404 Not Found", String::new()),
    }
}

#[test]
fn directories_are_found_and_never_read_whole() -> Result<()> {
    let (port, handle) = dav::test_server(5, respond);
    let fetched = fetch_changes(&server(port), "secret", tls(), &[])?;
    let base = format!("http://127.0.0.1:{port}");
    assert_eq!(
        fetched
            .cards
            .iter()
            .map(|c| c.name.as_str())
            .collect::<Vec<_>>(),
        ["Ana"]
    );
    assert_eq!(
        fetched.directories,
        [
            format!("{base}/directory/"),
            format!("{base}/ab/ana/staff/")
        ]
    );
    // Not a book new contacts go to, nor one listed to choose.
    assert_eq!(fetched.book, format!("{base}/ab/ana/own/"));
    assert!(!fetched.books.contains_key(&format!("{base}/ab/ana/staff/")));
    let seen = handle.join().unwrap();
    assert!(
        seen.iter()
            .all(|(m, p, _)| !(m == "REPORT" && p != "/ab/ana/own/"))
    );
    Ok(())
}

#[test]
fn a_search_asks_the_books_then_the_directories() -> Result<()> {
    let (port, handle) = dav::test_server(7, respond);
    let found = search(&server(port), "secret", tls(), "o", 10)?;
    let base = format!("http://127.0.0.1:{port}");
    let hrefs: Vec<&str> = found.iter().map(|c| c.href.as_str()).collect();
    assert_eq!(
        hrefs,
        [
            format!("{base}/ab/ana/own/ana.vcf"),
            format!("{DIRECTORY_HREF}{base}/directory/bo.vcf"),
            format!("{DIRECTORY_HREF}{base}/ab/ana/staff/cy.vcf"),
        ]
    );
    let seen = handle.join().unwrap();
    let directory_query = &seen.iter().find(|(_, p, _)| p == "/directory/").unwrap().2;
    assert!(directory_query.contains("match-type=\"contains\">o</c:text-match>"));
    Ok(())
}

#[test]
fn recipients_typed_ask_the_directories_by_the_start() -> Result<()> {
    let (port, handle) = dav::test_server(2, |method, path, body| {
        assert_eq!(method, "REPORT");
        assert!(
            body.contains("match-type=\"starts-with\">b&lt;o</c:text-match>"),
            "{body}"
        );
        match path {
            "/directory/" if body.contains("<c:nresults>3</c:nresults>") => {
                ("207 Multi-Status", cards(&[("/directory/bo.vcf", "Bo")]))
            }
            _ => ("500 Internal Server Error", String::new()),
        }
    });
    let base = format!("http://127.0.0.1:{port}");
    let srv = Server {
        directories: vec![format!("{base}/directory/"), format!("{base}/broken/")],
        ..server(port)
    };
    // One directory failing doesn't hide another's people.
    let found = suggest(&srv, "secret", tls(), " b<o ", 3)?;
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].emails, ["bo@example.org"]);
    assert!(found[0].href.starts_with(DIRECTORY_HREF));
    handle.join().unwrap();
    // Without directories nothing is asked.
    assert!(suggest(&server(port), "secret", tls(), "bo", 3)?.is_empty());
    assert!(suggest(&srv, "secret", tls(), "  ", 3).is_err());
    Ok(())
}

#[test]
fn gateways_and_marked_books_are_listed_once() -> Result<()> {
    let book = |href: &str, directory: bool| -> Result<dav::Collection> {
        Ok(dav::Collection {
            href: url::Url::parse(href)?,
            name: String::new(),
            writable: false,
            components: vec![],
            color: String::new(),
            sync_token: String::new(),
            ctag: String::new(),
            max_size: 0,
            vcard_versions: vec![],
            limits: Default::default(),
            add_member: None,
            timezone_id: String::new(),
            address_types: vec![],
            transparent: false,
            default_alarms: Default::default(),
            shared_in: false,
            order: None,
            ordered_home: None,
            directory,
            description: String::new(),
        })
    };
    let gateway = url::Url::parse("https://dav.example/dir/")?;
    let found = directories(
        &[
            book("https://dav.example/ab/own/", false)?,
            book("https://dav.example/dir/", true)?,
            book("https://dav.example/ab/staff/", true)?,
        ],
        &[gateway],
    );
    assert_eq!(
        found,
        ["https://dav.example/dir/", "https://dav.example/ab/staff/"]
    );
    let many: Vec<url::Url> = (0..20)
        .map(|i| url::Url::parse(&format!("https://dav.example/d{i}/")).unwrap())
        .collect();
    assert_eq!(directories(&[], &many).len(), MAX_DIRECTORIES);
    Ok(())
}

/// Given an address book's own address, the principal is asked for its
/// gateways when the book is first read; later syncs keep those found
/// without asking again.
#[test]
fn a_book_given_directly_finds_its_gateways_once() -> Result<()> {
    const BOOK: &str = "<d:multistatus xmlns:d=\"DAV:\" xmlns:r=\"urn:ietf:params:xml:ns:carddav\"><d:response><d:href>/ab/ana/own/</d:href><d:propstat><d:prop><d:resourcetype><d:collection/><r:addressbook/></d:resourcetype><d:current-user-principal><d:href>/p/ana/</d:href></d:current-user-principal></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>";
    let (port, handle) = dav::test_server(6, |method, path, body| match (method, path) {
        ("PROPFIND", "/ab/ana/own/") => ("207 Multi-Status", BOOK.into()),
        ("PROPFIND", "/p/ana/") => {
            assert!(body.contains("<c:directory-gateway/>"), "{body}");
            ("207 Multi-Status", HOMES.into())
        }
        ("REPORT", "/ab/ana/own/") => {
            ("207 Multi-Status", cards(&[("/ab/ana/own/ana.vcf", "Ana")]))
        }
        _ => ("404 Not Found", String::new()),
    });
    let base = format!("http://127.0.0.1:{port}");
    let srv = Server {
        url: format!("{base}/ab/ana/own/"),
        ..server(port)
    };
    let first = fetch_changes(&srv, "secret", tls(), &[])?;
    assert_eq!(first.directories, [format!("{base}/directory/")]);
    let srv = Server {
        directories: first.directories.clone(),
        ..srv
    };
    // Known cards: the book alone is read, the gateways kept.
    let again = fetch_changes(&srv, "secret", tls(), &first.cards)?;
    assert_eq!(again.directories, first.directories);
    let seen = handle.join().unwrap();
    assert_eq!(seen.iter().filter(|(_, p, _)| p == "/p/ana/").count(), 1);
    Ok(())
}
