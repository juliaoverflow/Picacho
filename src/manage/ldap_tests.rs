// LDAP directories as a contacts source, against the loopback directory
// of `sync/ldap/tests.rs`: over LDAPS and StartTLS with a real
// certificate, set up beside another source, read, searched, and kept
// read-only.
use super::*;
use crate::sync::carddav::Card;
use crate::sync::ldap::tests::fake::{
    self, BASE, Identity, PasswordChange, Protection, READER, Syncing, numbered, person,
};
use crate::sync::ldap::{self, Security, Target};

fn backend() -> Result<(Backend, std::path::PathBuf)> {
    let path = crate::sys::temp_dir().join(format!("picacho-ldap-{}", uuid::Uuid::new_v4()));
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
    crate::sys::fs::remove_dir_all(path)?;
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
    crate::sys::fs::remove_dir_all(path)?;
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
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// Reads of a directory that says what changed: only that is read, who's
/// kept stays the same contact, and the cookie is never ahead of the people.
#[test]
fn a_directory_that_keeps_track_is_read_by_its_changes() -> Result<()> {
    let state = super::contacts::ldap_contacts::STATE;
    let (b, path) = backend()?;
    let f = fake::start(
        Protection::None,
        vec![
            numbered(1, "Ana Silva", "ana@example.org"),
            numbered(2, "Bo Ek", "bo@example.org"),
            numbered(3, "Cy Twombly", "cy@example.org"),
        ],
        "secret",
        false,
    );
    f.be(|t| t.syncing = Syncing::Present { sets: true });
    b.connect_ldap_contacts(&f.url(), READER, "secret", false)?;
    let kept = |name: &str| b.contacts().into_iter().find(|c| c.name == name);
    let bo = kept("Bo Ek").unwrap().uid;
    // A group kept here names Bo by UID.
    let group = b.save_contact(Card {
        name: "Friends".into(),
        group: true,
        members: vec![bo.clone()],
        ..Default::default()
    })?;
    let first = b.store.preference(state).unwrap();
    f.edit(|people| {
        people.remove(0);
        people[0].0 = format!("uid=bo.berg,ou=People,{BASE}");
        people[0].1[1].1 = vec![b"Bo Berg".to_vec()];
    });
    assert_eq!(b.sync_contacts()?, 2);
    assert_eq!(kept("Bo Berg").unwrap().uid, bo);
    assert!(kept("Ana Silva").is_none());
    assert!(b.contacts().iter().any(|c| c.uid == group.uid));
    assert_eq!(f.seen().syncs, [None, Some("0".to_owned())]);
    // Cut short after the people were saved and before the cookie: the
    // same changes again, to the same people.
    let after = b.contacts();
    b.store.set_preference(state, &first)?;
    assert_eq!(b.sync_contacts()?, 2);
    assert_eq!(b.contacts(), after);
    // Someone deleted here comes back with the next read, as ever.
    b.delete_contact(&bo)?;
    assert_eq!(b.sync_contacts()?, 2);
    assert!(kept("Bo Berg").is_some());
    // Only searched: nothing kept, no cookie either. Kept again: whole.
    b.set_ldap_offline(0)?;
    b.set_ldap_offline(1000)?;
    assert_eq!(f.seen().syncs.last(), Some(&None));
    assert_eq!(b.contacts().len(), 3);
    // Disconnected: forgotten, and never in a backup.
    b.disconnect_contacts()?;
    assert_eq!(b.store.preference(state).unwrap_or_default(), "");
    assert!(state.starts_with("contacts_synced"));
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// What a directory set up before says of itself is learned as it's read.
#[test]
fn reading_a_directory_learns_who_is_signed_in() -> Result<()> {
    let (b, path) = backend()?;
    let f = fake::start(Protection::None, vec![], "secret", false);
    b.connect_ldap_contacts(&f.url(), READER, "secret", false)?;
    let dir = || b.contacts_server().unwrap().ldap.unwrap();
    assert_eq!((dir().identity, dir().changes_passwords), (None, false));
    f.be(|t| {
        t.identity = Identity::Says(b"dn:cn=reader".to_vec());
        t.passwords = PasswordChange::Works;
    });
    b.set_ldap_live(false)?;
    b.sync_contacts()?;
    assert_eq!(dir().identity.as_deref(), Some("cn=reader"));
    assert!(dir().changes_passwords && !dir().live);
    // Known, and the name that signs in unchanged: not asked each time.
    b.sync_contacts()?;
    assert_eq!(f.seen().who_am_i, 1);
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// The new password is saved once the directory has it, and only then;
/// where it can't be, it's used all the same and the caller is told.
#[test]
fn a_changed_password_is_saved_after_the_directory_has_it() -> Result<()> {
    use super::contacts::ldap_password::changes_password;
    let (mut b, path) = backend()?;
    let (cert, acceptor) = super::protocol_tests::tls_fixture()?;
    b.test_certificate = Some(cert);
    let f = fake::start(
        Protection::Implicit(acceptor),
        vec![person("Ana Silva", "ana@example.org")],
        "secret",
        false,
    );
    f.be(|t| t.passwords = PasswordChange::Works);
    let url = format!("ldaps://localhost:{}", f.port);
    b.connect_ldap_contacts(&url, READER, "secret", false)?;
    assert!(changes_password(&b.contacts_server().unwrap()));
    let saved = std::cell::RefCell::new(Vec::new());
    let save = |password: &str| {
        // By now the directory has it.
        assert_eq!(f.password(), password);
        saved.borrow_mut().push(password.to_owned());
        Ok(())
    };
    // Wrong, refused or missing: nothing saved.
    assert!(
        b.change_directory_password_saving("wrong", "new", save)
            .is_err()
    );
    assert!(
        b.change_directory_password_saving("secret", "", save)
            .is_err()
    );
    f.be(|t| t.passwords = PasswordChange::Refused(19, "too short"));
    assert!(
        b.change_directory_password_saving("secret", "new", save)
            .is_err()
    );
    assert!(saved.borrow().is_empty() && f.password() == "secret");
    f.be(|t| t.passwords = PasswordChange::Works);
    let changed = b.change_directory_password_saving("secret", "new", save)?;
    assert!(changed.chosen.is_none() && changed.unsaved.is_none());
    // One the directory makes up is the one saved.
    f.be(|t| t.passwords = PasswordChange::Generates("m4de-up"));
    let changed = b.change_directory_password_saving("new", "newer", save)?;
    assert_eq!(
        changed.chosen.as_deref().map(String::as_str),
        Some("m4de-up")
    );
    assert_eq!(*saved.borrow(), ["new", "m4de-up"]);
    // The keychain fails: told, and the next sign-in uses it regardless
    // (what's saved, here always "secret", would be refused).
    f.be(|t| t.passwords = PasswordChange::Works);
    let changed =
        b.change_directory_password_saving("m4de-up", "last", |_| bail!("keychain locked"))?;
    assert_eq!(changed.unsaved.as_deref(), Some("keychain locked"));
    assert_eq!(b.sync_contacts()?, 1);
    assert_eq!(f.seen().binds.last().unwrap().1, "last");
    // That sign-in saved it; from then on the keychain is asked again.
    assert!(b.sync_contacts().is_err());
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// A changed password is every source's that signs in to the same server as
/// the same user, and no one else's.
#[test]
fn a_changed_password_goes_to_the_sources_that_share_it() -> Result<()> {
    use super::contacts::ldap_password::PasswordChanged;
    use super::pim_sources::{Pim, current};
    let (b, path) = backend()?;
    let start = || {
        let f = fake::start(
            Protection::None,
            vec![person("Ana Silva", "ana@example.org")],
            "secret",
            true,
        );
        f.be(|t| t.passwords = PasswordChange::Works);
        f
    };
    let (f, g) = (start(), start());
    b.connect_ldap_contacts(&f.url(), READER, "secret", false)?;
    let add = |url: String, user: &str| -> Result<String> {
        let password = if user.is_empty() { "" } else { "secret" };
        b.add_contacts_source(|| b.connect_ldap_contacts(&url, user, password, false))?;
        Ok(b.contacts_source_ids().pop().unwrap())
    };
    let shares = add(
        format!("{}/dc=EXAMPLE,dc=org", f.url()),
        "CN=Reader, dc=example,dc=org",
    );
    // The fake knows its user by one spelling only.
    assert!(shares.is_err());
    let shares = add(format!("{}/dc=EXAMPLE,dc=org??one", f.url()), READER)?;
    let elsewhere = add(g.url(), READER)?;
    let anonymous = add(f.url(), "")?;
    let saved = std::cell::RefCell::new(Vec::new());
    let save = |password: &str| {
        let source = current(Pim::Contacts).unwrap();
        saved.borrow_mut().push((source, password.to_owned()));
        Ok(())
    };
    let changed = b.change_directory_password_saving("secret", "new", save)?;
    assert!(changed.unsaved.is_none() && changed.unsaved_for.is_empty());
    let both = |password: &str| {
        [String::new(), shares.clone()].map(|source| (source, password.to_owned()))
    };
    assert_eq!(*saved.borrow(), both("new"));
    // Changed from the other one: the first gets it. Its keychain entry
    // can't be written: named, and used from memory all the same.
    let fails_first = |password: &str| -> Result<()> {
        ensure!(current(Pim::Contacts).unwrap() != "", "keychain locked");
        save(password)
    };
    let changed: PasswordChanged = b.in_contacts_source(&shares, || {
        b.change_directory_password_saving("new", "newer", fails_first)
    })?;
    assert!(changed.unsaved.is_none());
    let label = format!("127.0.0.1 ({BASE})");
    assert_eq!(changed.unsaved_for, [(label, "keychain locked".to_owned())]);
    assert_eq!(*saved.borrow().last().unwrap(), both("newer")[1]);
    let binds = |f: &fake::Fake| f.seen().binds;
    b.in_contacts_source("", || b.sync_contacts())?;
    assert_eq!(binds(&f).last().unwrap().1, "newer");
    // The other server never saw either, nor does it get them.
    b.in_contacts_source(&elsewhere, || b.sync_contacts())?;
    assert!(binds(&g).iter().all(|(_, password)| password == "secret"));
    b.in_contacts_source(&anonymous, || b.sync_contacts())?;
    assert_eq!(binds(&f).last().unwrap().1, "newer");
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// A directory only searched is signed in to for what it says of that, and
/// being out of reach takes nothing away.
#[test]
fn a_directory_only_searched_learns_who_is_signed_in() -> Result<()> {
    let (b, path) = backend()?;
    let f = fake::start(
        Protection::None,
        vec![person("Ana Silva", "ana@example.org")],
        "secret",
        false,
    );
    b.connect_ldap_contacts(&f.url(), READER, "secret", false)?;
    let dir = || b.contacts_server().unwrap().ldap.unwrap();
    assert_eq!(b.set_ldap_offline(0)?, 0);
    assert_eq!((dir().identity, dir().changes_passwords), (None, false));
    f.be(|t| {
        t.identity = Identity::Says(b"dn:cn=reader".to_vec());
        t.passwords = PasswordChange::Works;
    });
    assert_eq!(b.sync_contacts()?, 0);
    assert_eq!(dir().identity.as_deref(), Some("cn=reader"));
    assert!(dir().changes_passwords && dir().offline == 0);
    // Known by now: not signed in to again for it.
    let binds = f.seen().binds.len();
    assert_eq!(b.sync_contacts()?, 0);
    assert_eq!(f.seen().binds.len(), binds);
    // Out of reach: still only searched, nobody kept, and no failure.
    let mut server = b.contacts_server().unwrap();
    let closed = std::net::TcpListener::bind("127.0.0.1:0")?;
    server.url = format!("ldap://{}", closed.local_addr()?);
    drop(closed);
    server.ldap.as_mut().unwrap().identity = None;
    server.ldap.as_mut().unwrap().offline = 1000;
    b.in_contacts_source("", || b.keep_contacts_server(&server))?;
    assert!(b.sync_contacts().is_err());
    assert_eq!(b.set_ldap_offline(0)?, 0);
    assert_eq!((dir().identity, dir().changes_passwords), (None, true));
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

#[test]
fn only_a_password_sign_in_can_change_its_password() {
    use super::contacts::ldap_password::changes_password;
    let server = |user: &str, dir: ldap::Directory| crate::sync::carddav::Server {
        url: "ldaps://ldap.example.org".into(),
        user: user.into(),
        ldap: Some(dir),
        ..Default::default()
    };
    let offers = ldap::Directory {
        changes_passwords: true,
        ..Default::default()
    };
    assert!(changes_password(&server(READER, offers.clone())));
    // Anonymous, or by client certificate.
    assert!(!changes_password(&server("", offers.clone())));
    let kerberos = ldap::Directory {
        kerberos: true,
        ..offers
    };
    assert!(!changes_password(&server(READER, kerberos)));
    assert!(!changes_password(&server(READER, Default::default())));
    assert!(!changes_password(&Default::default()));
}
