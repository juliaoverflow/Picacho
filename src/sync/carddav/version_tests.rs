use super::*;
use std::sync::{Arc, Mutex};

fn book(types: &[&str]) -> dav::Collection {
    dav::Collection {
        href: url::Url::parse("https://dav.example/ab/own/").unwrap(),
        name: String::new(),
        writable: true,
        components: vec![],
        color: String::new(),
        sync_token: String::new(),
        ctag: String::new(),
        max_size: 0,
        vcard_versions: types
            .iter()
            .filter_map(|t| t.split_whitespace().nth(1).map(str::to_owned))
            .collect(),
        limits: Default::default(),
        add_member: None,
        timezone_id: String::new(),
        address_types: types.iter().map(|t| (*t).to_owned()).collect(),
        transparent: false,
        default_alarms: Default::default(),
        shared_in: false,
        order: None,
        ordered_home: None,
        directory: false,
        description: String::new(),
    }
}

/// RFC 6352 §10.4: vCard text is asked for in a version the book lists,
/// 4.0 before 3.0; a book listing none is asked without one.
#[test]
fn the_vcard_version_asked_for_is_one_the_book_lists() {
    let both = book_limits(&book(&["text/vcard 3.0", "text/vcard 4.0"]));
    assert_eq!(both.version, "4.0");
    assert!(!both.vcard4, "new cards still go as 3.0, which it takes");
    assert_eq!(
        both.element(),
        "<c:address-data content-type=\"text/vcard\" version=\"4.0\"/>"
    );
    let three = book_limits(&book(&["TEXT/VCARD 3.0", "application/vcard+json 4.0"]));
    assert_eq!(three.version, "3.0");
    assert_eq!(
        three.element(),
        "<c:address-data content-type=\"text/vcard\" version=\"3.0\"/>"
    );
    let none = book_limits(&book(&[]));
    assert_eq!(none.version, "");
    assert_eq!(none.element(), "<c:address-data/>");
    // jCard alone: its own type, always 4.0.
    let json = book_limits(&book(&["application/vcard+json 4.0"]));
    assert_eq!(json.version, "");
    assert_eq!(
        json.element(),
        "<c:address-data content-type=\"application/vcard+json\" version=\"4.0\"/>"
    );
}

/// A book is read (whole, and by multiget) in the version asked for; a
/// server refusing it is asked again without one.
#[test]
fn a_server_refusing_the_version_is_asked_without_it() -> Result<()> {
    let refusing = Arc::new(Mutex::new(false));
    let r = refusing.clone();
    let (port, handle) = dav::test_server(9, move |method, path, body| {
        match (method, path) {
        ("PROPFIND", "/.well-known/carddav") => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\" xmlns:r=\"urn:ietf:params:xml:ns:carddav\"><d:response><d:href>/ab/own/</d:href><d:propstat><d:prop><d:resourcetype><d:collection/><r:addressbook/></d:resourcetype><r:supported-address-data><r:address-data-type content-type=\"text/vcard\" version=\"3.0\"/><r:address-data-type content-type=\"text/vcard\" version=\"4.0\"/></r:supported-address-data></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>".into()),
        ("REPORT", "/ab/own/") if body.contains("version=\"4.0\"") => {
            assert!(body.contains("<c:address-data content-type=\"text/vcard\" version=\"4.0\"/>"), "{body}");
            if *r.lock().unwrap() {
                ("415 Unsupported Media Type", String::new())
            } else {
                ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\" xmlns:r=\"urn:ietf:params:xml:ns:carddav\"><d:response><d:href>/ab/own/a.vcf</d:href><d:propstat><d:prop><d:getetag>\"1\"</d:getetag><r:address-data>BEGIN:VCARD\nVERSION:4.0\nUID:a\nFN:Ana\nKIND:individual\nEND:VCARD\n</r:address-data></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>".into())
            }
        }
        ("REPORT", "/ab/own/") => {
            assert!(body.contains("<c:address-data/>"), "{body}");
            ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\"/>".into())
        }
        _ => ("404 Not Found", String::new()),
    }
    });
    let srv = Server {
        url: format!("http://127.0.0.1:{port}"),
        user: "ana".into(),
        ..Default::default()
    };
    let tls = || crate::sync::trust::Tls::new(native_tls::TlsConnector::new().unwrap());
    let fetched = fetch_changes(&srv, "secret", tls(), &[])?;
    assert_eq!(fetched.cards.len(), 1);
    assert!(fetched.cards[0].vcard.contains("VERSION:4.0"));
    let book = format!("http://127.0.0.1:{port}/ab/own/");
    assert_eq!(fetched.books[&book].version, "4.0");
    *refusing.lock().unwrap() = true;
    let fetched = fetch_changes(&srv, "secret", tls(), &[])?;
    assert!(fetched.cards.is_empty());
    // Each read: discovery, its directory lookup (2) and the book.
    assert_eq!(handle.join().unwrap().len(), 9);
    Ok(())
}

/// RFC 6350 §10.1: a 4.0 card is PUT as `text/vcard; version=4.0`; a
/// server refusing that is sent it again without the version. A 3.0
/// card goes as plain `text/vcard`.
#[test]
fn a_vcard4_card_is_put_with_its_version() -> Result<()> {
    assert_eq!(
        text_content_type("BEGIN:VCARD\r\nVERSION:4.0\r\nFN:A\r\nEND:VCARD\r\n"),
        "text/vcard; charset=utf-8; version=4.0"
    );
    assert_eq!(
        text_content_type("BEGIN:VCARD\r\nVERSION:3.0\r\nNOTE:VERSION:4.0\r\nEND:VCARD\r\n"),
        PLAIN_VCARD
    );
    let (port, handle) = dav::test_server(3, |method, path, body| {
        assert_eq!(method, "PUT");
        let versioned = body
            .to_ascii_lowercase()
            .starts_with("content-type: text/vcard; charset=utf-8; version=4.0");
        match path {
            "/ab/strict/a.vcf" if versioned => ("415 Unsupported Media Type", String::new()),
            "/ab/strict/a.vcf" | "/ab/own/a.vcf" => {
                assert!(body.contains("VERSION:4.0"), "{body}");
                assert_eq!(versioned, path == "/ab/own/a.vcf", "{body}");
                ("201 Created", String::new())
            }
            _ => ("404 Not Found", String::new()),
        }
    });
    let base = format!("http://127.0.0.1:{port}");
    let four = BookLimits {
        vcard4: true,
        ..Default::default()
    };
    let srv = Server {
        url: base.clone(),
        user: "ana".into(),
        books: [
            (format!("{base}/ab/own/"), four.clone()),
            (format!("{base}/ab/strict/"), four),
        ]
        .into(),
        ..Default::default()
    };
    let tls = || crate::sync::trust::Tls::new(native_tls::TlsConnector::new().unwrap());
    let card = Card {
        uid: "a".into(),
        name: "Ana".into(),
        ..Default::default()
    };
    for book in ["own", "strict"] {
        let srv = Server {
            book: format!("{base}/ab/{book}/"),
            ..srv.clone()
        };
        let saved = save(&srv, "secret", tls(), &card)?;
        assert!(saved.vcard.contains("VERSION:4.0"));
    }
    assert_eq!(handle.join().unwrap().len(), 3);
    Ok(())
}
