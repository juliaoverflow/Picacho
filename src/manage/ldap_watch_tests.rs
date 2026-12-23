//! Listening to directories as contacts sources, against the loopback
//! directory of `sync/ldap/tests.rs`.
use super::*;
use crate::sync::ldap::tests::fake::{
    self, BASE, Fake, PasswordChange, Persisting, Protection, READER, Syncing, numbered,
};
use std::sync::atomic::AtomicUsize;

fn directory(tls: Protection) -> Fake {
    let people = vec![
        numbered(1, "Ana Silva", "ana@example.org"),
        numbered(2, "Bo Ek", "bo@example.org"),
        numbered(3, "Cy Twombly", "cy@example.org"),
    ];
    let f = fake::start(tls, people, "secret", false);
    f.be(|t| t.syncing = Syncing::Delete { sets: true });
    f
}

struct Setup {
    b: Arc<Backend>,
    path: std::path::PathBuf,
    /// How often a change was told of.
    told: Arc<AtomicUsize>,
}

impl Setup {
    fn new() -> Self {
        let path = crate::sys::temp_dir().join(format!("picacho-ldapw-{}", uuid::Uuid::new_v4()));
        let mut b = Backend::new(Arc::new(Store::open(&path).unwrap()));
        b.set_test_secret(Secret {
            password: "secret".into(),
            ..Default::default()
        });
        Self {
            b: Arc::new(b),
            path,
            told: Arc::default(),
        }
    }
    fn connect(&self, f: &Fake) {
        self.b
            .connect_ldap_contacts(&f.url(), READER, "secret", false)
            .unwrap();
    }
    fn watch(&self) {
        let told = self.told.clone();
        self.b.watch_directories(move || {
            told.fetch_add(1, Ordering::SeqCst);
        });
    }
    fn names(&self) -> Vec<String> {
        let mut names: Vec<_> = self.b.contacts().into_iter().map(|c| c.name).collect();
        names.sort();
        names
    }
    /// Why the first source isn't listened to; `None` while it is.
    fn ended(&self) -> Option<Ended> {
        self.b.directory_watches().get("").unwrap().hold.ended()
    }
}

impl Drop for Setup {
    fn drop(&mut self) {
        self.b.stop_all_watching();
        let _ = crate::sys::fs::remove_dir_all(&self.path);
    }
}

fn until(what: &str, mut done: impl FnMut() -> bool) {
    let waited = Instant::now();
    while !done() {
        assert!(waited.elapsed() < Duration::from_secs(30), "{what}");
        crate::sys::thread::sleep(Duration::from_millis(5));
    }
}

fn listened_to(f: &Fake, times: usize) {
    until("listening", || f.seen().persists >= times);
}

#[test]
fn a_change_in_the_directory_reaches_the_address_book() {
    let (cert, acceptor) = crate::manage::backend::protocol_tests::tls_fixture().unwrap();
    let mut s = Setup::new();
    Arc::get_mut(&mut s.b).unwrap().test_certificate = Some(cert);
    let f = directory(Protection::Implicit(acceptor));
    let url = format!("ldaps://localhost:{}", f.port);
    s.b.connect_ldap_contacts(&url, READER, "secret", false)
        .unwrap();
    let own = s.b.save_contact(Card {
        name: "Local".into(),
        emails: vec!["local@example.net".into()],
        ..Default::default()
    });
    s.watch();
    s.watch();
    listened_to(&f, 1);
    f.edit(|people| {
        people.remove(0);
        people.push(numbered(4, "Dee Jones", "dee@example.org"));
    });
    until("the change", || {
        s.names() == ["Bo Ek", "Cy Twombly", "Dee Jones", "Local"]
    });
    until("told", || s.told.load(Ordering::SeqCst) == 1);
    assert!(
        s.b.contacts()
            .iter()
            .any(|c| c.uid == own.as_ref().unwrap().uid)
    );
    // One connection, however often it's asked for.
    assert_eq!(f.seen().persists, 1);
    // A read beside it changes nothing of that.
    assert_eq!(s.b.sync_contacts().unwrap(), 3);
    f.edit(|people| people.truncate(1));
    until("the next", || s.names() == ["Bo Ek", "Local"]);
    // Stopped: told goodbye, over TLS, and not heard of again.
    s.b.stop_all_watching();
    let unbinds = f.seen().unbinds;
    until("goodbye", || {
        f.seen().unbinds > unbinds || f.seen().abandons > 0
    });
    f.edit(|people| people.clear());
    crate::sys::thread::sleep(Duration::from_millis(100));
    assert_eq!(s.names(), ["Bo Ek", "Local"]);
}

#[test]
fn a_disconnected_directory_leaves_no_one_behind() {
    let f = directory(Protection::None);
    let s = Setup::new();
    s.connect(&f);
    s.watch();
    listened_to(&f, 1);
    f.edit(|people| people.truncate(2));
    s.b.disconnect_contacts().unwrap();
    until("goodbye", || f.seen().abandons == 1);
    s.watch();
    assert!(s.b.directory_watches().is_empty());
    crate::sys::thread::sleep(Duration::from_millis(50));
    assert!(s.b.contacts().is_empty());
    assert!(s.b.contacts_server().is_none());
}

#[test]
fn it_starts_over_from_what_is_kept_now() {
    let f = directory(Protection::None);
    let s = Setup::new();
    s.connect(&f);
    s.watch();
    listened_to(&f, 1);
    // Someone deleted here comes back with the next read, as ever.
    let ana = s.b.contacts().into_iter().find(|c| c.name == "Ana Silva");
    s.b.delete_contact(&ana.unwrap().uid).unwrap();
    f.edit(|people| people[1].1.push(("title", vec![b"Boss".to_vec()])));
    listened_to(&f, 2);
    until("everyone", || s.names().len() == 3);
    // The connection breaks: made again, and what was missed read.
    f.be(|t| t.persisting = Persisting::HangsUp);
    until("a break", || f.seen().persists >= 3);
    f.edit(|people| people.truncate(1));
    f.be(|t| t.persisting = Persisting::Works);
    until("the missed change", || s.names() == ["Ana Silva"]);
    // The server wants it read again.
    let syncs = f.seen().syncs.len();
    f.be(|t| t.persisting = Persisting::Ends(4096, None));
    until("a refresh", || f.seen().syncs[syncs..].contains(&None));
    f.be(|t| t.persisting = Persisting::Works);
    f.edit(|people| people.push(numbered(9, "Eve Moss", "eve@example.org")));
    until("a change after it", || {
        s.names() == ["Ana Silva", "Eve Moss"]
    });
}

#[test]
fn a_directory_set_up_differently_is_listened_to_anew() {
    let f = directory(Protection::None);
    let s = Setup::new();
    s.connect(&f);
    s.watch();
    listened_to(&f, 1);
    let first = s.b.directory_watches()[""].hold.clone();
    // What it says of itself, or being asked while typing, is no matter.
    s.b.set_ldap_live(false).unwrap();
    s.watch();
    assert!(!first.stopped());
    s.b.set_ldap_offline(0).unwrap();
    assert!(first.stopped());
    s.watch();
    assert!(s.b.directory_watches().is_empty() && s.b.contacts().is_empty());
    s.b.set_ldap_offline(5000).unwrap();
    s.watch();
    listened_to(&f, 2);
    // The network's settings, or DNS's.
    let second = s.b.directory_watches()[""].hold.clone();
    s.b.stop_directory_watches();
    assert!(second.stopped());
    s.watch();
    listened_to(&f, 3);
}

#[test]
fn a_refused_sign_in_isnt_tried_again_until_it_works() {
    let f = directory(Protection::None);
    f.be(|t| t.passwords = PasswordChange::Works);
    let s = Setup::new();
    s.connect(&f);
    // Changed elsewhere: what's saved here ("secret") is refused.
    let reader = ldap::Login {
        user: READER,
        password: "secret",
        ..Default::default()
    };
    let tls = s.b.usual_tls().unwrap();
    ldap::change_password(&f.url(), &reader, &tls, "other").unwrap();
    s.watch();
    until("given up", || s.ended() == Some(Ended::Refused));
    let binds = f.seen().binds.len();
    s.watch();
    crate::sys::thread::sleep(Duration::from_millis(300));
    assert_eq!(f.seen().binds.len(), binds);
    // Read again: worth listening to again.
    let reader = ldap::Login {
        password: "other",
        ..reader
    };
    ldap::change_password(&f.url(), &reader, &tls, "secret").unwrap();
    s.b.sync_contacts().unwrap();
    s.watch();
    listened_to(&f, 1);
}

#[test]
fn a_directory_that_cant_be_listened_to_is_read_as_before() {
    for how in [Persisting::Fails(53), Persisting::HangsUp] {
        let f = directory(Protection::None);
        f.be(|t| t.persisting = how.clone());
        let s = Setup::new();
        s.connect(&f);
        s.watch();
        until("given up", || s.ended() == Some(Ended::Unsuited));
        let tries = if matches!(how, Persisting::HangsUp) {
            MOST_BROKEN_OFF as usize
        } else {
            1
        };
        assert_eq!(f.seen().persists, tries);
        s.watch();
        f.edit(|people| people.truncate(1));
        assert_eq!(s.b.sync_contacts().unwrap(), 1);
        assert_eq!(f.seen().syncs.last(), Some(&Some("0".to_owned())));
    }
    // Too many people since: read by pages at once, then now and then.
    let f = directory(Protection::None);
    let s = Setup::new();
    s.connect(&f);
    s.b.change_directory(|dir| dir.offline = 3).unwrap();
    s.watch();
    listened_to(&f, 1);
    f.edit(|people| people.insert(0, numbered(9, "Aaron Moss", "aaron@example.org")));
    until("given up", || s.ended() == Some(Ended::Unsuited));
    assert_eq!(s.b.contacts().len(), 3);
    assert_eq!(f.seen().cookies.len(), 1);
}

#[test]
fn each_source_is_listened_to_by_itself() {
    let (f, g) = (directory(Protection::None), directory(Protection::None));
    let s = Setup::new();
    s.connect(&f);
    s.b.add_contacts_source(|| s.b.connect_ldap_contacts(&g.url(), READER, "secret", false))
        .unwrap();
    s.watch();
    listened_to(&f, 1);
    listened_to(&g, 1);
    g.edit(|people| people.clear());
    until("only its people", || s.b.contacts().len() == 3);
    let id = s.b.contacts_source_ids().pop().unwrap();
    s.b.remove_contacts_source(&id).unwrap();
    s.watch();
    assert_eq!(s.b.directory_watches().len(), 1);
    f.edit(|people| people.truncate(1));
    until("the other goes on", || s.names() == ["Ana Silva"]);
}

#[test]
fn only_what_decides_how_it_is_read_tells_settings_apart() {
    let server = |change: fn(&mut carddav::Server)| {
        let mut server = carddav::Server {
            url: "ldaps://ldap.example.org".into(),
            user: READER.into(),
            ldap: Some(ldap::Directory {
                base: BASE.into(),
                ..Default::default()
            }),
            ..Default::default()
        };
        change(&mut server);
        settings_of(&server)
    };
    let as_is = server(|_| {});
    assert!(as_is.is_some());
    assert_eq!(server(|s| s.ldap.as_mut().unwrap().live = false), as_is);
    assert_eq!(
        server(|s| s.ldap.as_mut().unwrap().identity = Some("x".into())),
        as_is
    );
    assert_ne!(server(|s| s.user = "cn=other".into()), as_is);
    assert_ne!(server(|s| s.ldap.as_mut().unwrap().offline = 5), as_is);
    assert_eq!(server(|s| s.ldap.as_mut().unwrap().offline = 0), None);
    assert_eq!(server(|s| s.ldap = None), None);
}

/// Run alone, with `PICACHO_LDAP_…` set (`sync/ldap/live_tests.rs`).
#[test]
#[ignore = "needs a directory of its own (PICACHO_LDAP_URL)"]
fn a_real_directorys_changes_reach_the_address_book() {
    let live = crate::sync::ldap::tests::live_tests::Live::new();
    let mut admin = live.admin();
    admin.person(&live.base, "ana", "Ana Silva");
    let mut s = Setup::new();
    {
        let b = Arc::get_mut(&mut s.b).unwrap();
        b.test_certificate = Some(live.ca.clone());
        b.set_test_secret(Secret {
            password: live.password.clone(),
            ..Default::default()
        });
    }
    let (at, _) = live.url.rsplit_once('/').unwrap();
    let url = format!("{at}/{}", live.base);
    s.b.connect_ldap_contacts(&url, &live.user, &live.password, false)
        .unwrap();
    s.watch();
    until("listening", || {
        s.b.directory_watches()[""]
            .hold
            .connection
            .lock()
            .unwrap()
            .is_some()
    });
    admin.person(&live.base, "bo", "Bo Ek");
    until("someone new", || s.names() == ["Ana Silva", "Bo Ek"]);
    // Read beside it: the cookie is the same, and listening goes on.
    s.b.sync_contacts().unwrap();
    admin.delete(&live.dn("ana"));
    until("someone gone", || s.names() == ["Bo Ek"]);
    s.b.disconnect_contacts().unwrap();
    assert!(s.names().is_empty());
}
