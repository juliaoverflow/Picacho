// A CardDAV server's directory (`sync::carddav::directory`) as a contacts
// source has it: found when connecting, searched, asked as recipients are
// typed, and its people kept read-only.
use super::*;
use crate::sync::carddav::{self, Card};
use crate::sync::dav;

fn backend() -> Result<(Backend, std::path::PathBuf)> {
    let path = crate::sys::temp_dir().join(format!("picacho-carddav-dir-{}", uuid::Uuid::new_v4()));
    let mut b = Backend::new(Arc::new(Store::open(&path)?));
    b.test_secret = Some(Secret {
        password: "secret".into(),
        ..Default::default()
    });
    Ok((b, path))
}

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

#[test]
fn a_carddav_directory_is_searched_asked_as_you_type_and_kept_read_only() -> Result<()> {
    super::contacts::ldap_contacts::forget_suggestions();
    let (b, path) = backend()?;
    let (port, handle) = dav::test_server(12, |method, path, body| {
        match (method, path) {
        ("PROPFIND", "/.well-known/carddav") => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\"><d:response><d:href>/.well-known/carddav</d:href><d:propstat><d:prop><d:current-user-principal><d:href>/p/ana/</d:href></d:current-user-principal></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>".into()),
        ("PROPFIND", "/p/ana/") => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\" xmlns:r=\"urn:ietf:params:xml:ns:carddav\"><d:response><d:href>/p/ana/</d:href><d:propstat><d:prop><r:addressbook-home-set><d:href>/ab/ana/</d:href></r:addressbook-home-set><r:directory-gateway><d:href>/directory/</d:href></r:directory-gateway></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>".into()),
        ("PROPFIND", "/ab/ana/") => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\" xmlns:r=\"urn:ietf:params:xml:ns:carddav\"><d:response><d:href>/ab/ana/own/</d:href><d:propstat><d:prop><d:resourcetype><d:collection/><r:addressbook/></d:resourcetype></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>".into()),
        ("REPORT", "/ab/ana/own/") => ("207 Multi-Status", cards(&[("/ab/ana/own/ana.vcf", "Ana")])),
        ("REPORT", "/directory/") if body.contains("starts-with") => {
            ("207 Multi-Status", cards(&[("/directory/bo.vcf", "Bo")]))
        }
        ("REPORT", "/directory/") => ("207 Multi-Status", cards(&[("/directory/bo.vcf", "Bo"), ("/directory/ana.vcf", "Ana")])),
        (m, p) => panic!("not asked for: {m} {p}"),
    }
    });
    let server = carddav::Server {
        url: format!("http://127.0.0.1:{port}"),
        user: "ana".into(),
        ..Default::default()
    };
    // Connecting: the discovery and the one book (4 + 1 requests).
    assert_eq!(b.connect_contacts(server, "secret")?, 1);
    let kept = b.contacts_server().unwrap();
    assert_eq!(
        kept.directories,
        [format!("http://127.0.0.1:{port}/directory/")]
    );
    // Asked as recipients are typed, by the start (1 request).
    assert_eq!(b.live_directory_sources(|_| true), [""]);
    assert_eq!(
        b.directory_suggestions("bo", |_| true)?,
        [("Bo".to_owned(), "bo@example.org".to_owned())]
    );
    // "Search the server": the book and the directory (4 + 2 requests);
    // Ana, in the book already, isn't added again.
    assert_eq!(b.search_server_contacts("o")?, 1);
    let bo = b
        .contacts()
        .into_iter()
        .find(|c| c.name == "Bo")
        .expect("Bo was found");
    assert!(bo.href.starts_with(carddav::DIRECTORY_HREF));
    // Edited: a copy kept here; the directory isn't written to (the test
    // server would panic at a PUT or DELETE).
    let saved = b.save_contact(Card {
        note: "Met at the fair".into(),
        ..bo.clone()
    })?;
    assert!(saved.href.is_empty());
    b.delete_contact(&saved.uid)?;
    // Turned off: not asked.
    b.set_ldap_live(false)?;
    assert!(b.contacts_server().unwrap().directory_quiet);
    assert!(b.live_directory_sources(|_| true).is_empty());
    assert!(b.directory_suggestions("an", |_| true)?.is_empty());
    assert_eq!(handle.join().unwrap().len(), 12);
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}
