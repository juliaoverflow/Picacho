// LDAP directories as a contacts source, against the loopback directory
// of `sync/ldap/tests.rs`: over LDAPS and StartTLS with a real
// certificate, set up beside another source, read, searched, and kept
// read-only.
use super::*;
use crate::sync::carddav::Card;
use crate::sync::ldap::tests::fake::{self, BASE, Protection, READER, person};
use crate::sync::ldap::{self, Security, Target};

fn backend() -> Result<(Backend, std::path::PathBuf)> {
    let path = std::env::temp_dir().join(format!("picacho-ldap-{}", uuid::Uuid::new_v4()));
    let mut b = Backend::new(Arc::new(Store::open(&path)?));
    b.test_secret = Some(Secret {
        password: "secret".into(),
        ..Default::default()
    });
    Ok((b, path))
}

#[test]
fn ldaps_and_starttls_verify_the_certificate_and_carry_the_bind() -> Result<()> {
    let (cert, acceptor) = super::protocol_tests::tls_fixture()?;
    let trusted = native_tls::TlsConnector::builder()
        .add_root_certificate(native_tls::Certificate::from_pem(&cert)?)
        .build()?;
    for starttls in [false, true] {
        let (tls, security) = if starttls {
            (Protection::StartTls(acceptor.clone()), Security::StartTls)
        } else {
            (Protection::Implicit(acceptor.clone()), Security::Tls)
        };
        let f = fake::start(
            tls,
            vec![person("Ana Silva", "ana@example.org")],
            "pw",
            false,
        );
        let target = Target {
            host: "localhost".into(),
            port: f.port,
            security,
            base: String::new(),
            scope: None,
            filter: String::new(),
        };
        let mut session = ldap::Session::open(&target, &trusted.clone().into())?;
        // The binding Kerberos would use: the certificate's hash, as RFC 5929 names it.
        assert!(
            session
                .channel_binding()
                .starts_with(b"tls-server-end-point:")
        );
        assert_eq!(
            session.channel_binding().len(),
            "tls-server-end-point:".len() + 32
        );
        session.bind(READER, "pw")?;
        session.close();
        let seen = f.seen.lock().unwrap().clone();
        assert_eq!(seen.binds, [(READER.to_owned(), "pw".to_owned())]);
        assert_eq!(seen.start_tls, usize::from(starttls));
        // A certificate that isn't trusted: nothing is sent, the password least of all.
        let untrusted = native_tls::TlsConnector::new()?;
        let refused = ldap::Session::open(&target, &untrusted.into());
        assert!(refused.is_err());
        assert_eq!(f.seen.lock().unwrap().binds.len(), 1);
    }
    // A server without StartTLS isn't used for a directory across a network.
    let f = fake::start(Protection::None, vec![], "pw", false);
    let target = Target {
        host: "localhost".into(),
        port: f.port,
        security: Security::StartTls,
        base: String::new(),
        scope: None,
        filter: String::new(),
    };
    let refused = ldap::Session::open(&target, &trusted.clone().into())
        .err()
        .unwrap();
    assert!(refused.to_string().contains("StartTLS"), "{refused}");
    Ok(())
}

#[test]
fn a_directory_is_read_searched_and_kept_read_only() -> Result<()> {
    let (b, path) = backend()?;
    let mut everyone: Vec<_> = (0..30)
        .map(|i| person(&format!("Staff {i:02}"), &format!("staff{i}@example.org")))
        .collect();
    everyone.push(person("Cy Twombly", "cy@example.org"));
    let f = fake::start(Protection::None, everyone, "secret", false);
    let url = format!("ldap://127.0.0.1:{}", f.port);
    // Kept on this computer before the directory: stays.
    b.save_contact(Card {
        name: "Local".into(),
        emails: vec!["local@example.net".into()],
        ..Default::default()
    })?;
    // Through the CardDAV form, the address says it's a directory.
    let n = b.connect_contacts(
        crate::sync::carddav::Server {
            url: url.clone(),
            user: READER.into(),
            ..Default::default()
        },
        "secret",
    )?;
    assert_eq!(n, 31);
    let server = b.contacts_server().unwrap();
    assert_eq!(server.ldap.as_ref().unwrap().base, BASE);
    assert_eq!(b.contacts().len(), 32);
    // Read-only: one book, which takes nothing.
    assert_eq!(
        b.address_books()?,
        [(
            "ldap:directory".to_owned(),
            t!("manage-contacts-directory").to_owned(),
            false
        )]
    );
    assert!(b.address_book_list().iter().all(|book| !book.writable));
    assert!(b.create_address_book("New").is_err());
    assert!(b.rename_address_book("ldap:directory", "x").is_err());
    assert!(b.delete_address_book("ldap:directory").is_err());
    assert!(!b.shares_address_books());
    assert_eq!(b.contacts_quota()?, None);
    // Searching finds only who isn't here yet.
    assert_eq!(b.search_server_contacts("cy")?, 0);
    b.set_ldap_offline(10)?;
    assert_eq!(b.contacts().len(), 11);
    assert_eq!(b.search_server_contacts("cy twombly")?, 1);
    assert_eq!(b.search_server_contacts("staff")?, 20);
    // Editing a directory's person keeps a copy here; the directory's stays.
    let cy = b
        .contacts()
        .into_iter()
        .find(|c| c.name == "Cy Twombly")
        .unwrap();
    let mut edited = cy.clone();
    edited.note = "Met at the gallery".into();
    let copy = b.save_contact(edited)?;
    assert!(copy.href.is_empty() && copy.uid != cy.uid);
    assert!(b.contacts().iter().any(|c| c.uid == cy.uid));
    // Deleting a directory's person forgets them here only.
    b.delete_contact(&cy.uid)?;
    assert!(!b.contacts().iter().any(|c| c.uid == cy.uid));
    let binds = f.seen.lock().unwrap().binds.len();
    // Read again: the directory's people as it has them, the copy and the
    // contact kept here still beside them.
    b.set_ldap_offline(1000)?;
    assert_eq!(f.seen.lock().unwrap().binds.len(), binds + 1);
    let all = b.contacts();
    assert_eq!(all.len(), 33);
    assert!(
        all.iter()
            .any(|c| c.uid == copy.uid && c.note == "Met at the gallery")
    );
    assert!(all.iter().any(|c| c.name == "Local"));
    // Search only: none of its people kept.
    b.set_ldap_offline(0)?;
    assert_eq!(b.contacts().len(), 2);
    b.disconnect_contacts()?;
    assert!(b.contacts_server().is_none());
    assert_eq!(b.contacts().len(), 2);
    drop(b);
    std::fs::remove_dir_all(path)?;
    Ok(())
}

#[test]
fn a_directory_beside_another_source_isnt_where_new_contacts_go() -> Result<()> {
    let (b, path) = backend()?;
    let f = fake::start(
        Protection::None,
        vec![person("Ana Silva", "ana@example.org")],
        "",
        true,
    );
    let url = format!("ldap://127.0.0.1:{}", f.port);
    // Read without signing in.
    b.connect_ldap_contacts(&url, "", "", false)?;
    assert!(f.seen.lock().unwrap().binds.is_empty());
    assert_eq!(b.default_contacts_source(), "");
    let id = {
        b.add_contacts_source(|| b.connect_ldap_contacts(&url, "", "", false))?;
        b.contacts_source_ids().pop().unwrap()
    };
    assert!(!id.is_empty());
    assert_eq!(b.contacts().len(), 2);
    let sources = b.contacts_sources();
    assert!(sources[0].1.ldap.is_some());
    assert_eq!(b.contacts_source_label(&id), "127.0.0.1");
    // Searching asks each directory.
    assert_eq!(b.search_server_contacts("ana")?, 0);
    let books = f.seen.lock().unwrap().searches.len();
    b.sync_contacts()?;
    assert!(f.seen.lock().unwrap().searches.len() > books);
    b.remove_contacts_source(&id)?;
    assert_eq!(b.contacts().len(), 1);
    drop(b);
    std::fs::remove_dir_all(path)?;
    Ok(())
}

#[test]
fn directories_are_asked_as_recipients_are_typed() -> Result<()> {
    super::contacts::ldap_contacts::forget_suggestions();
    let (b, path) = backend()?;
    let f = fake::start(
        Protection::None,
        vec![
            person("Ana Silva", "ana@example.org"),
            person("Anders Berg", "anders@example.org"),
            person("Bo Ek", "bo@example.org"),
        ],
        "",
        true,
    );
    let url = format!("ldap://127.0.0.1:{}", f.port);
    b.connect_ldap_contacts(&url, "", "", false)?;
    b.set_ldap_offline(0)?;
    let searches = || f.seen.lock().unwrap().searches.len();
    let before = searches();
    let found = b.directory_suggestions("an", |_| true)?;
    let mut emails: Vec<&str> = found.iter().map(|(_, e)| e.as_str()).collect();
    emails.sort_unstable();
    assert_eq!(emails, ["ana@example.org", "anders@example.org"]);
    // No photos asked for while typing.
    assert_eq!(searches(), before + 1);
    // The same again: the answer kept, the directory not asked.
    assert_eq!(b.directory_suggestions(" AN ", |_| true)?.len(), 2);
    assert_eq!(searches(), before + 1);
    // Too short to ask for; a workspace without the directory; turned off.
    assert!(b.directory_suggestions("a", |_| true)?.is_empty());
    assert!(
        b.directory_suggestions("bo", |id| !id.is_empty())?
            .is_empty()
    );
    assert_eq!(b.live_directory_sources(|_| true), [""]);
    assert!(b.live_directory_sources(|id| !id.is_empty()).is_empty());
    b.set_ldap_live(false)?;
    assert!(b.live_directory_sources(|_| true).is_empty());
    assert!(b.directory_suggestions("bo", |_| true)?.is_empty());
    assert_eq!(searches(), before + 1);
    b.set_ldap_live(true)?;
    assert_eq!(
        b.directory_suggestions("bo", |_| true)?,
        [("Bo Ek".to_owned(), "bo@example.org".to_owned())]
    );
    // The setting is kept with the directory.
    assert!(b.contacts_server().unwrap().ldap.unwrap().live);
    drop(b);
    std::fs::remove_dir_all(path)?;
    Ok(())
}
