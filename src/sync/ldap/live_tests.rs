//! The production code against a real directory: run by hand, with a server
//! named by environment variables, never a directory anyone uses.
//!
//! - `PICACHO_LDAP_URL`: its address with a base DN, over TLS
//!   (`ldaps://localhost:33891/dc=example,dc=org`); `PICACHO_LDAP_CA`: a PEM
//!   file with its certificate's authority.
//! - `PICACHO_LDAP_USER`, `PICACHO_LDAP_PASSWORD`: someone in it who may
//!   read everyone.
//! - `PICACHO_LDAP_ADMIN`, `PICACHO_LDAP_ADMIN_PASSWORD`: who may write to
//!   it. The tests write under an `ou=picacho-…` of their own and remove it.
//!   People there must be able to read, and to change their own password.
//!
//! It needs content synchronization, sorting and a password policy (in
//! OpenLDAP `syncprov`, `sssvlv` and `ppolicy`) that refuses short
//! passwords, and a size limit above its number of people.
use super::*;
use crate::sync::ldap::persist::{Listening, listen};
use crate::sync::ldap::sort::Order;
use std::time::Duration;
use web_time::Instant;

pub(crate) struct Live {
    pub url: String,
    pub ca: Vec<u8>,
    pub user: String,
    pub password: String,
    admin: (String, String),
    /// Where the tests write.
    pub base: String,
    /// One test at a time: each reads the whole directory, or counts on
    /// its cookie staying the same.
    _alone: std::sync::MutexGuard<'static, ()>,
}

static ALONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Who writes to the directory: outside what Picacho does.
pub(crate) struct Admin {
    session: Session,
}

const ADD_REQUEST: u8 = 0x68;
const MODIFY_REQUEST: u8 = 0x66;
const DELETE_REQUEST: u8 = 0x4a;
const MODIFY_DN_REQUEST: u8 = 0x6c;

impl Admin {
    fn write(&mut self, op: &[u8]) -> i64 {
        let id = self.session.send(op, &[]).unwrap();
        let reply = self.session.receive(id).unwrap();
        let outcome = Outcome::read(&mut ber::Reader::new(&reply.body)).unwrap();
        outcome.code
    }
    fn attribute(out: &mut Vec<u8>, name: &str, values: &[&str]) {
        ber::constructed(out, ber::SEQUENCE, |a| {
            ber::tlv(a, ber::OCTET_STRING, name.as_bytes());
            ber::constructed(a, ber::SET, |set| {
                for value in values {
                    ber::tlv(set, ber::OCTET_STRING, value.as_bytes());
                }
            });
        });
    }
    pub fn add(&mut self, dn: &str, attributes: &[(&str, &[&str])]) {
        let mut op = Vec::new();
        ber::constructed(&mut op, ADD_REQUEST, |c| {
            ber::tlv(c, ber::OCTET_STRING, dn.as_bytes());
            ber::constructed(c, ber::SEQUENCE, |list| {
                for (name, values) in attributes {
                    Self::attribute(list, name, values);
                }
            });
        });
        assert_eq!(self.write(&op), SUCCESS, "adding {dn}");
    }
    pub fn person(&mut self, base: &str, uid: &str, cn: &str) {
        self.add(
            &format!("uid={uid},{base}"),
            &[
                ("objectClass", &["inetOrgPerson"]),
                ("cn", &[cn]),
                ("sn", &[cn]),
                ("mail", &[&format!("{uid}@example.org")]),
            ],
        );
    }
    pub fn replace(&mut self, dn: &str, name: &str, value: &str) -> i64 {
        let mut op = Vec::new();
        ber::constructed(&mut op, MODIFY_REQUEST, |c| {
            ber::tlv(c, ber::OCTET_STRING, dn.as_bytes());
            ber::constructed(c, ber::SEQUENCE, |changes| {
                ber::constructed(changes, ber::SEQUENCE, |change| {
                    ber::integer(change, ber::ENUMERATED, 2);
                    Self::attribute(change, name, &[value]);
                });
            });
        });
        self.write(&op)
    }
    pub fn rename(&mut self, dn: &str, rdn: &str) {
        let mut op = Vec::new();
        ber::constructed(&mut op, MODIFY_DN_REQUEST, |c| {
            ber::tlv(c, ber::OCTET_STRING, dn.as_bytes());
            ber::tlv(c, ber::OCTET_STRING, rdn.as_bytes());
            ber::boolean(c, ber::BOOLEAN, true);
        });
        assert_eq!(self.write(&op), SUCCESS, "renaming {dn}");
    }
    pub fn delete(&mut self, dn: &str) -> i64 {
        let mut op = Vec::new();
        ber::tlv(&mut op, DELETE_REQUEST, dn.as_bytes());
        self.write(&op)
    }
}

impl Live {
    pub fn new() -> Self {
        let var = |name: &str| {
            std::env::var(name).unwrap_or_else(|_| panic!("{name} names no test directory"))
        };
        let url = var("PICACHO_LDAP_URL");
        let suffix = url::parse(&url).unwrap().base;
        assert!(!suffix.is_empty(), "PICACHO_LDAP_URL needs a base DN");
        let own = uuid::Uuid::new_v4().simple().to_string();
        let live = Self {
            ca: crate::sys::fs::read(var("PICACHO_LDAP_CA")).unwrap(),
            user: var("PICACHO_LDAP_USER"),
            password: var("PICACHO_LDAP_PASSWORD"),
            admin: (
                var("PICACHO_LDAP_ADMIN"),
                var("PICACHO_LDAP_ADMIN_PASSWORD"),
            ),
            base: format!("ou=picacho-{},{suffix}", &own[..8]),
            _alone: ALONE.lock().unwrap_or_else(|e| e.into_inner()),
            url,
        };
        live.admin()
            .add(&live.base, &[("objectClass", &["organizationalUnit"])]);
        live
    }
    pub fn tls(&self) -> crate::sync::trust::Tls {
        let ca = native_tls::Certificate::from_pem(&self.ca).unwrap();
        let connector = native_tls::TlsConnector::builder()
            .add_root_certificate(ca)
            .build();
        crate::sync::trust::Tls::new(connector.unwrap())
    }
    pub fn login(&self) -> Login<'_> {
        Login {
            user: &self.user,
            password: &self.password,
            ..Default::default()
        }
    }
    pub fn admin(&self) -> Admin {
        let target = url::parse(&self.url).unwrap();
        let mut session = Session::open(&target, &self.tls()).unwrap();
        session.bind(&self.admin.0, &self.admin.1).unwrap();
        Admin { session }
    }
    pub fn dn(&self, uid: &str) -> String {
        format!("uid={uid},{}", self.base)
    }
    /// Only the tests' own people.
    fn dir(&self) -> Directory {
        Directory {
            base: self.base.clone(),
            ..Default::default()
        }
    }
    fn refresh(&self, dir: &Directory, known: &[Card], state: &State) -> Reading {
        refresh(&self.url, dir, &self.login(), &self.tls(), known, state).unwrap()
    }
}

impl Drop for Live {
    fn drop(&mut self) {
        let mut admin = self.admin();
        let filter = filter::encode("(objectClass=inetOrgPerson)").unwrap();
        let left = admin.session.search(&Query {
            base: &self.base,
            scope: Scope::Sub,
            filter: &filter,
            attributes: &["1.1"],
            limit: 1000,
            page: PAGE,
            seconds: TIME_LIMIT,
            values: 1,
        });
        for entry in left.map(|(entries, _)| entries).unwrap_or_default() {
            admin.delete(&entry.dn);
        }
        admin.delete(&self.base);
    }
}

fn names(cards: &[Card]) -> Vec<&str> {
    cards.iter().map(|c| c.name.as_str()).collect()
}

/// Run alone, with the variables above set.
#[test]
#[ignore = "needs a directory of its own (PICACHO_LDAP_URL)"]
fn a_real_directory_is_signed_in_to_and_read() {
    let live = Live::new();
    let (tls, login) = (live.tls(), live.login());
    let dir = connect(&live.url, &login, &tls).unwrap();
    assert!(dir.changes_passwords);
    let identity = dir.identity.clone().unwrap();
    assert!(identity.eq_ignore_ascii_case(&live.user), "{identity}");
    let wrong = Login {
        password: "wrong",
        ..login
    };
    let refused = connect(&live.url, &wrong, &tls).unwrap_err();
    assert!(refused.is::<SignInRefused>(), "{refused:#}");

    // Everyone in the directory, by synchronizing.
    let everyone = Directory {
        offline: MAX_OFFLINE,
        ..dir.clone()
    };
    let whole = live.refresh(&everyone, &[], &State::default());
    assert!(whole.state.continues(), "it doesn't synchronize");
    let total = whole.cards.len();
    assert!(total > PAGE, "too few people to page through: {total}");
    // The first by name, a page at a time: below, at and past a page's end.
    for limit in [1, PAGE - 1, PAGE, PAGE + 1, total - 1, total] {
        let some = Directory {
            offline: limit as u32,
            ..dir.clone()
        };
        let mut state = State::default();
        let read = live.refresh(&some, &[], &state);
        assert_eq!(names(&read.cards), names(&whole.cards)[..limit], "{limit}");
        // Too many people to synchronize: not tried again.
        state = read.state;
        assert_eq!(state.continues(), limit == total, "{limit}");
        let read = live.refresh(&some, &read.cards, &state);
        assert_eq!(read.cards.len(), limit);
    }
    let target = url::parse(&live.url).unwrap();
    let address = format!("{}:{}", target.host, target.port);
    assert_eq!(sort::known(&address), Order::Rule);
    let first = &whole.cards[0].name;
    let found = search(&live.url, &dir, &login, &tls, first, 5).unwrap();
    assert!(names(&found).contains(&first.as_str()));
    // Nobody kept: only who is signed in.
    let mut only_searched = Directory {
        offline: 0,
        ..live.dir()
    };
    let read = live.refresh(&only_searched, &[], &State::default());
    assert_eq!(read.identity.as_deref(), Some(identity.as_str()));
    assert_eq!(read.changes_passwords, Some(true));
    only_searched.identity = Some(identity);
}

#[test]
#[ignore = "needs a directory of its own (PICACHO_LDAP_URL)"]
fn a_real_directory_says_what_changed() {
    let live = Live::new();
    let mut admin = live.admin();
    for (uid, cn) in [("ana", "Ana Silva"), ("bo", "Bo Ek"), ("cy", "Cy Twombly")] {
        admin.person(&live.base, uid, cn);
    }
    let dir = live.dir();
    let first = live.refresh(&dir, &[], &State::default());
    assert_eq!(names(&first.cards), ["Ana Silva", "Bo Ek", "Cy Twombly"]);
    // Nothing since.
    let same = live.refresh(&dir, &first.cards, &first.state);
    assert!(same.continued);
    assert_eq!((&same.cards, &same.state), (&first.cards, &first.state));

    admin.person(&live.base, "dee", "Dee Jones");
    admin.replace(&live.dn("ana"), "title", "Painter");
    admin.rename(&live.dn("bo"), "uid=bo.berg");
    admin.delete(&live.dn("cy"));
    let next = live.refresh(&dir, &same.cards, &same.state);
    assert!(next.continued);
    assert_eq!(names(&next.cards), ["Ana Silva", "Bo Ek", "Dee Jones"]);
    assert_eq!(next.cards[0].title, "Painter");
    assert_eq!(next.cards[1].uid, first.cards[1].uid);
    assert!(next.cards[1].href.contains("bo.berg"));
    // No longer among the people looked for.
    admin.replace(&live.dn("dee"), "mail", "none");
    let next = live.refresh(&dir, &next.cards, &next.state);
    assert_eq!(names(&next.cards), ["Ana Silva", "Bo Ek"]);

    // A cookie the server doesn't know, can't read, or that says it saw
    // what never was: whoever went meanwhile is gone.
    admin.delete(&live.dn("ana"));
    for cookie in [
        "rid=000,csn=20010101000000.000000Z#000000#000#000000",
        "nonsense",
        "rid=000,csn=20990101000000.000000Z#000000#000#000000",
    ] {
        use base64::Engine as _;
        let mut state = next.state.clone();
        state.cookie = base64::engine::general_purpose::STANDARD.encode(cookie);
        let read = live.refresh(&dir, &next.cards, &state);
        assert_eq!(names(&read.cards), ["Bo Ek"], "{cookie}");
        let again = live.refresh(&dir, &read.cards, &read.state);
        assert_eq!(names(&again.cards), ["Bo Ek"], "{cookie}");
    }
}

/// Takes changes until the people are `expected`.
fn hear(
    listening: &mut Listening,
    (cards, state): (&mut Vec<Card>, &mut State),
    expected: &[&str],
) {
    let waited = Instant::now();
    while names(cards) != expected {
        assert!(
            waited.elapsed() < Duration::from_secs(20),
            "{:?}",
            names(cards)
        );
        let changes = listening.next(|| false).unwrap();
        let read = listening.apply(&changes, cards, state).unwrap().unwrap();
        (*cards, *state) = (read.cards, read.state);
    }
}

#[test]
#[ignore = "needs a directory of its own (PICACHO_LDAP_URL)"]
fn a_real_directory_is_listened_to() {
    let live = Live::new();
    let mut admin = live.admin();
    admin.person(&live.base, "ana", "Ana Silva");
    admin.person(&live.base, "bo", "Bo Ek");
    let dir = live.dir();
    let (tls, login) = (live.tls(), live.login());
    let ask = |known: &[Card], state: &State| {
        let listened = listen(&live.url, &dir, &login, &tls, known, state, &|_| true);
        match listened.unwrap() {
            Listened::Listening(listening, read) => (listening, read),
            _ => panic!("not listening"),
        }
    };
    let (mut listening, read) = ask(&[], &State::default());
    let (mut cards, mut state) = (read.cards, read.state);
    assert_eq!(names(&cards), ["Ana Silva", "Bo Ek"]);
    let bo = cards[1].uid.clone();
    admin.person(&live.base, "cy", "Cy Twombly");
    hear(
        &mut listening,
        (&mut cards, &mut state),
        &["Ana Silva", "Bo Ek", "Cy Twombly"],
    );
    // Quiet for a few whiles, each a question answered beside the search.
    let quiet = crate::sys::thread::spawn({
        let mut other = live.admin();
        let dn = live.dn("ana");
        move || {
            crate::sys::thread::sleep(Duration::from_secs(2));
            other.delete(&dn)
        }
    });
    hear(
        &mut listening,
        (&mut cards, &mut state),
        &["Bo Ek", "Cy Twombly"],
    );
    assert_eq!(quiet.join().unwrap(), SUCCESS);
    admin.rename(&live.dn("bo"), "uid=bo.berg");
    admin.replace(&live.dn("bo.berg"), "cn", "Bo Berg");
    hear(
        &mut listening,
        (&mut cards, &mut state),
        &["Bo Berg", "Cy Twombly"],
    );
    assert_eq!(cards[0].uid, bo);
    // Many at once.
    for n in 0..300 {
        admin.person(&live.base, &format!("many{n}"), &format!("Many {n:03}"));
    }
    let many: Vec<String> = (0..300).map(|n| format!("Many {n:03}")).collect();
    let mut expected = vec!["Bo Berg", "Cy Twombly"];
    expected.extend(many.iter().map(String::as_str));
    hear(&mut listening, (&mut cards, &mut state), &expected);
    listening.close();
    // Gone on from the last cookie.
    admin.delete(&live.dn("cy"));
    let (listening, read) = ask(&cards, &state);
    assert!(read.continued);
    assert_eq!(read.cards.len(), 301);
    listening.close();
}

#[test]
#[ignore = "needs a directory of its own (PICACHO_LDAP_URL)"]
fn a_real_directorys_password_is_changed() {
    let live = Live::new();
    let mut admin = live.admin();
    let tls = live.tls();
    let user = live.dn("ana");
    let first = "Picacho-first";
    admin.person(&live.base, "ana", "Ana Silva");
    assert_eq!(admin.replace(&user, "userPassword", first), SUCCESS);
    let login = Login {
        user: &user,
        password: first,
        ..Default::default()
    };
    let new = format!("Picacho-{}", uuid::Uuid::new_v4());
    // Not `connect`: a policy may allow nothing more after an administrator
    // set the password.
    let signs_in = |password: &str| {
        let target = url::parse(&live.url).unwrap();
        let mut session = Session::open(&target, &tls).unwrap();
        session.bind(&user, password).is_ok()
    };
    let change = |from: &str, to: &str| {
        let login = Login {
            password: from,
            ..login
        };
        change_password(&live.url, &login, &tls, to)
    };
    assert_eq!(
        change("wrong", &new).unwrap_err().to_string(),
        t!("sync-ldap-the-current-password-is-wrong")
    );
    let refused = change(login.password, "short").unwrap_err();
    eprintln!("a short password: {refused:#}");
    assert!(signs_in(login.password));
    let changed = change(login.password, &new);
    let works = signs_in(&new);
    // One that must be changed can be, though nothing else is allowed.
    let must = admin.replace(&user, "pwdReset", "TRUE");
    let newer = format!("{new}-2");
    assert_eq!(must, SUCCESS);
    let expired = change(&new, &newer);
    let works_then = signs_in(&newer);
    let restored = admin.replace(&user, "userPassword", first);
    assert_eq!(restored, SUCCESS);
    assert!(changed.unwrap().is_none() && works);
    assert!(expired.unwrap().is_none() && works_then);
    assert!(signs_in(first) && !signs_in(&new));
}
