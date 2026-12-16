use super::super::test_server;
use super::*;

fn client() -> Client {
    Client::new(
        "ana",
        "secret",
        crate::sync::trust::Tls::new(native_tls::TlsConnector::new().unwrap()),
    )
    .unwrap()
}

/// RFC 4918 §9.8: a copy goes by its own name, never over what's there
/// (`Overwrite: F`); a name taken is copied under another. A collection
/// with an item of its UID refuses it (`no-uid-conflict`).
#[test]
fn copies_keep_their_name_where_it_is_free() -> Result<()> {
    let (port, server) = test_server(4, |method, path, body| {
        let lower = body.to_ascii_lowercase();
        match (method, path) {
            ("COPY", "/ab/home/bo.vcf") if lower.contains("/ab/work/bo.vcf") => {
                assert!(lower.contains("overwrite: f"), "{body}");
                assert!(!lower.contains("if-match"), "{body}");
                ("412 Precondition Failed", String::new())
            }
            ("COPY", "/ab/home/bo.vcf") if lower.contains("/ab/work/") => {
                assert!(lower.contains(".vcf"), "{body}");
                ("201 Created", String::new())
            }
            ("COPY", "/ab/home/cy.vcf") => (
                "403 Forbidden",
                "<d:error xmlns:d=\"DAV:\" xmlns:r=\"urn:ietf:params:xml:ns:carddav\"><r:no-uid-conflict><d:href>/ab/work/c.vcf</d:href></r:no-uid-conflict></d:error>".into(),
            ),
            ("COPY", "/ab/home/dee.vcf") => ("201 Created", String::new()),
            _ => ("404 Not Found", String::new()),
        }
    });
    let c = client();
    let at = |p: &str| format!("http://127.0.0.1:{port}{p}");
    let copied = copy(&c, &at("/ab/home/bo.vcf"), &at("/ab/work/"), ".vcf")?;
    assert!(copied.href.starts_with(&at("/ab/work/")), "{copied:?}");
    assert_ne!(copied.href, at("/ab/work/bo.vcf"));
    assert_eq!(copied.etag, "\"e-1\"");
    let err = copy(&c, &at("/ab/home/cy.vcf"), &at("/ab/work/"), ".vcf").unwrap_err();
    assert_eq!(
        err.to_string(),
        t!("sync-dav-edit-that-collection-has-it-already")
    );
    // A collection's address without its slash is one all the same.
    let copied = copy(&c, &at("/ab/home/dee.vcf"), &at("/ab/work"), ".vcf")?;
    assert_eq!(copied.href, at("/ab/work/dee.vcf"));
    // Another server's collection isn't copied to.
    assert!(
        copy(
            &c,
            &at("/ab/home/dee.vcf"),
            "https://elsewhere.example/ab/",
            ".vcf"
        )
        .is_err()
    );
    let seen = server.join().unwrap();
    assert_eq!(seen.len(), 4, "{seen:?}");
    Ok(())
}

/// RFC 5842 §4–§5: a card shown in a second address book, and taken out of
/// it; one not in the book named isn't unbound.
#[test]
fn cards_are_bound_and_unbound() -> Result<()> {
    let (port, server) = test_server(3, |method, path, body| {
        match (method, path) {
        ("BIND", "/ab/work/") => {
            assert!(body.contains("<d:segment>bo.vcf</d:segment>"), "{body}");
            ("201 Created", String::new())
        }
        ("PROPFIND", "/ab/work/bo.vcf") => (
            "207 Multi-Status",
            "<d:multistatus xmlns:d=\"DAV:\"><d:response><d:href>/ab/work/bo.vcf</d:href><d:propstat><d:prop><d:getetag>\"7\"</d:getetag></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>".into(),
        ),
        ("UNBIND", "/ab/work/") => ("200 OK", String::new()),
        _ => ("404 Not Found", String::new()),
    }
    });
    let c = client();
    let at = |p: &str| format!("http://127.0.0.1:{port}{p}");
    let bound = bind(&c, &at("/ab/home/bo.vcf"), &at("/ab/work/"), "no")?;
    assert_eq!(
        bound,
        Listed {
            href: at("/ab/work/bo.vcf"),
            etag: "\"7\"".into(),
            schedule_tag: String::new(),
        }
    );
    assert!(unbind(&c, &at("/ab/home/bo.vcf"), &at("/ab/work/"), "elsewhere").is_err());
    unbind(&c, &bound.href, &at("/ab/work/"), "elsewhere")?;
    server.join().unwrap();
    Ok(())
}

#[test]
fn only_strong_equal_etags_look_like_one_resource() {
    assert!(same_version("\"1\"", "\"1\""));
    assert!(!same_version("W/\"1\"", "W/\"1\""));
    assert!(!same_version("", ""));
    assert!(!same_version("\"1\"", "\"2\""));
}
