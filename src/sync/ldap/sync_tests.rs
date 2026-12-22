//! Content synchronization (RFC 4533) against the fake directory: each way
//! a server may say what changed, and every way it may fail to.
use super::fake::{
    Fake, Identity, PasswordChange, Sorting, Syncing, numbered, sync_done, sync_id_set, sync_state,
};
use super::*;
use crate::sync::ldap::sync::{
    Content, MAX_COOKIE, MAX_NAMED, NEW_COOKIE, READS_BEFORE_ASKING_AGAIN, SYNC_DONE, SYNC_ID_SET,
    SYNC_STATE, session_of,
};
use uuid::Uuid;

fn uuid(n: u32) -> Uuid {
    Uuid::from_u128(u128::from(n))
}

/// What a client keeps from one read to the next.
struct Client {
    dir: Directory,
    cards: Vec<Card>,
    state: State,
}

impl Client {
    fn new(offline: u32) -> Self {
        Self {
            dir: Directory {
                base: BASE.into(),
                offline,
                ..Default::default()
            },
            cards: Vec::new(),
            state: State::default(),
        }
    }
    /// Reads again; whether it went on from the read before.
    fn read(&mut self, f: &Fake) -> bool {
        let read = refresh(
            &f.url(),
            &self.dir,
            &login(READER, "pw"),
            &tls(),
            &self.cards,
            &self.state,
        )
        .unwrap();
        self.cards = read.cards;
        // As it's kept: through JSON.
        let json = serde_json::to_string(&read.state).unwrap();
        self.state = serde_json::from_str(&json).unwrap();
        read.continued
    }
    fn names(&self) -> Vec<&str> {
        self.cards.iter().map(|c| c.name.as_str()).collect()
    }
    fn uid(&self, name: &str) -> &str {
        &self.cards.iter().find(|c| c.name == name).unwrap().uid
    }
}

fn staff() -> Vec<fake::Person> {
    vec![
        numbered(1, "Ana Silva", "ana@example.org"),
        numbered(2, "Bo Ek", "bo@example.org"),
        numbered(3, "Cy Twombly", "cy@example.org"),
        numbered(4, "Dee Jones", "dee@example.org"),
    ]
}

fn directory(syncing: Syncing) -> Fake {
    let f = start(Protection::None, staff(), "pw", false);
    f.be(|t| {
        t.syncing = syncing;
        t.sorting = Sorting::Works;
    });
    f
}

/// How many searches read people whole, a page at a time.
fn paged_reads(f: &Fake) -> usize {
    f.seen().cookies.len()
}

#[test]
fn only_changes_are_read_whichever_way_the_server_says_them() {
    for how in [
        Syncing::Present { sets: false },
        Syncing::Present { sets: true },
        Syncing::Delete { sets: false },
        Syncing::Delete { sets: true },
        Syncing::PresentThenDelete,
    ] {
        let f = directory(how.clone());
        let mut c = Client::new(100);
        assert!(!c.read(&f));
        assert_eq!(c.names(), ["Ana Silva", "Bo Ek", "Cy Twombly", "Dee Jones"]);
        let ana = c.uid("Ana Silva").to_owned();
        // Two gone, one changed, one new.
        f.edit(|people| {
            people.retain(|p| !p.0.contains("bo.ek") && !p.0.contains("dee.jones"));
            people[1].1.push(("title", vec![b"Painter".to_vec()]));
            people.push(numbered(5, "Eve Moss", "eve@example.org"));
        });
        assert!(c.read(&f), "{how:?}");
        assert_eq!(
            c.names(),
            ["Ana Silva", "Cy Twombly", "Eve Moss"],
            "{how:?}"
        );
        assert_eq!(c.cards[1].title, "Painter");
        assert_eq!(c.uid("Ana Silva"), ana);
        // Nothing since.
        assert!(c.read(&f), "{how:?}");
        assert_eq!(
            c.names(),
            ["Ana Silva", "Cy Twombly", "Eve Moss"],
            "{how:?}"
        );
        let cookies: Vec<_> = f.seen().syncs;
        assert_eq!(cookies, [None, Some("0".into()), Some("1".into())]);
        assert_eq!(paged_reads(&f), 0);
    }
}

#[test]
fn a_server_that_lost_track_is_read_from_nothing() {
    for how in [Syncing::LosesCookies, Syncing::IgnoresCookies] {
        let f = directory(how.clone());
        let mut c = Client::new(100);
        c.read(&f);
        f.edit(|people| people.truncate(2));
        c.read(&f);
        assert_eq!(c.names(), ["Ana Silva", "Bo Ek"], "{how:?}");
        assert_eq!(paged_reads(&f), 0);
        // Told to reload, it asked again without the cookie.
        let asked = if matches!(how, Syncing::LosesCookies) {
            vec![None, Some("0".to_owned()), None]
        } else {
            vec![None, Some("0".to_owned())]
        };
        assert_eq!(f.seen().syncs, asked);
    }
}

/// OpenLDAP's answer to a cookie it can't read: everyone, as if only
/// deletions were left out. Whoever has gone mustn't stay for that.
#[test]
fn everyone_sent_as_if_changed_isnt_taken_for_changes() {
    let f = directory(Syncing::Delete { sets: true });
    let mut c = Client::new(100);
    c.read(&f);
    f.edit(|people| people.truncate(2));
    f.be(|t| t.syncing = Syncing::MisreadsCookies);
    assert!(!c.read(&f));
    assert_eq!(c.names(), ["Ana Silva", "Bo Ek"]);
    assert_eq!(f.seen().syncs, [None, Some("0".into()), None]);
    assert_eq!(paged_reads(&f), 0);
}

/// RFC 4533 §3.8: told to refresh and given a cookie, the client goes on
/// from that one instead of from nothing.
#[test]
fn a_refresh_from_the_cookie_the_server_names_is_made() {
    let f = directory(Syncing::Delete { sets: true });
    let mut c = Client::new(100);
    c.read(&f);
    f.edit(|people| people[3].1.push(("title", vec![b"Painter".to_vec()])));
    f.edit(|people| people.truncate(2));
    f.be(|t| t.syncing = Syncing::NamesCookie(1));
    assert!(c.read(&f));
    assert_eq!(c.names(), ["Ana Silva", "Bo Ek"]);
    assert_eq!(f.seen().syncs, [None, Some("0".into()), Some("1".into())]);
    // One that names another each time is asked from nothing.
    f.be(|t| {
        t.syncing = Syncing::Script(vec![(
            fake::result(SEARCH_DONE, 4096, ""),
            sync_done(b"7", false),
        )]);
    });
    assert!(!c.read(&f));
    let asked = f.seen().syncs[3..].to_vec();
    assert_eq!(asked, [Some("2".into()), Some("7".into()), None]);
    assert_eq!(c.names(), ["Ana Silva", "Bo Ek"]);
    assert_eq!(paged_reads(&f), 1);
}

#[test]
fn a_renamed_person_stays_the_same_contact() {
    let f = directory(Syncing::Present { sets: false });
    let mut c = Client::new(100);
    c.read(&f);
    let before = c.uid("Bo Ek").to_owned();
    assert_eq!(before, uid_of(&staff()[1].0));
    // Bo moves on; someone new gets the name Bo had in the directory.
    let old = staff()[1].0.clone();
    f.edit(|people| {
        people[1].0 = format!("uid=bo.berg,ou=People,{BASE}");
        people[1].1[1].1 = vec![b"Bo Berg".to_vec()];
        let mut other = numbered(9, "Bo Ek", "other.bo@example.org");
        other.0 = old.clone();
        people.push(other);
    });
    assert!(c.read(&f));
    assert_eq!(c.uid("Bo Berg"), before);
    assert_ne!(c.uid("Bo Ek"), before);
    let other = c.uid("Bo Ek").to_owned();
    let berg = c.cards.iter().find(|c| c.name == "Bo Berg").unwrap();
    assert!(berg.href.starts_with("ldap:uid=bo.berg,"));
    // Both stay who they are read whole, by synchronization or by pages.
    f.be(|t| t.syncing = Syncing::LosesCookies);
    assert!(!c.read(&f));
    assert_eq!((c.uid("Bo Berg"), c.uid("Bo Ek")), (&*before, &*other));
    f.be(|t| t.syncing = Syncing::Fails(53));
    c.read(&f);
    assert_eq!(paged_reads(&f), 1);
    assert_eq!((c.uid("Bo Berg"), c.uid("Bo Ek")), (&*before, &*other));
}

#[test]
fn a_new_dn_alone_is_taken_from_an_unchanged_entry() {
    let mut content = Content::default();
    content.most = 10;
    let mut card = card(
        &Entry {
            dn: "cn=old".into(),
            attributes: vec![("mail".into(), vec![b"a@example.org".to_vec()])],
        },
        false,
    )
    .unwrap();
    card.uid = "kept".into();
    content.entries.insert(uuid(1), Some(card));
    let f = |dn: &str| {
        let mut body = Vec::new();
        ber::tlv(&mut body, ber::OCTET_STRING, dn.as_bytes());
        ber::constructed(&mut body, ber::SEQUENCE, |_| {});
        body
    };
    let mut present = |dn: &str| {
        let message = as_message(SEARCH_ENTRY, f(dn), &sync_state(0, uuid(1)));
        content.apply(&message).unwrap();
        content.entries[&uuid(1)].as_ref().unwrap().href.clone()
    };
    assert_eq!(present("cn=new"), "ldap:cn=new");
    // Servers may leave it empty.
    assert_eq!(present(""), "ldap:cn=new");
}

fn as_message(op: u8, body: Vec<u8>, controls: &[u8]) -> Message {
    let mut out = Vec::new();
    let mut content = Vec::new();
    ber::tlv(&mut content, op, &body);
    send(&mut out, 1, &content, controls).unwrap();
    Message::read(&mut out.as_slice()).unwrap()
}

#[test]
fn people_already_kept_keep_their_uids() {
    // Kept by a version before entry UUIDs were: known by DN alone.
    let f = directory(Syncing::Present { sets: true });
    let mut c = Client::new(100);
    c.cards = people(&f.url(), &c.dir, &login(READER, "pw"), &tls()).unwrap();
    for card in &mut c.cards {
        card.etag.clear();
    }
    let before: Vec<String> = c.cards.iter().map(|c| c.uid.clone()).collect();
    c.read(&f);
    let after: Vec<String> = c.cards.iter().map(|c| c.uid.clone()).collect();
    assert_eq!(before, after);
}

#[test]
fn more_people_than_are_kept_are_read_by_pages() {
    let f = directory(Syncing::Present { sets: true });
    let mut c = Client::new(4);
    c.read(&f);
    assert_eq!(paged_reads(&f), 0);
    // One too many now: never taken as the whole, and no cookie kept.
    f.edit(|people| people.insert(0, numbered(5, "Aaron Moss", "aaron@example.org")));
    assert!(!c.read(&f));
    assert_eq!(
        c.names(),
        ["Aaron Moss", "Ana Silva", "Bo Ek", "Cy Twombly"]
    );
    assert_eq!(paged_reads(&f), 1);
    // From then on only by pages, synchronization not tried in vain.
    let syncs = f.seen().syncs.len();
    c.read(&f);
    assert_eq!(f.seen().syncs.len(), syncs);
    assert_eq!(paged_reads(&f), 2);
    // Room for all: synchronized again, from nothing.
    c.dir.offline = 100;
    assert!(!c.read(&f));
    assert_eq!(f.seen().syncs.last(), Some(&None));
    assert_eq!(c.cards.len(), 5);
    assert!(c.read(&f));
    // Fewer kept than are there.
    c.dir.offline = 2;
    assert!(!c.read(&f));
    assert_eq!(c.names(), ["Aaron Moss", "Ana Silva"]);
    // The directory shrinks: seen by pages, then synchronized.
    f.edit(|people| people.truncate(2));
    c.read(&f);
    c.read(&f);
    assert_eq!(f.seen().syncs.last(), Some(&None));
    assert!(c.read(&f));
    assert_eq!(c.cards.len(), 2);
}

#[test]
fn a_server_that_refuses_is_read_as_before_and_left_alone_a_while() {
    for how in [Syncing::Fails(53), Syncing::Fails(12), Syncing::HangsUp] {
        let f = directory(how.clone());
        let mut c = Client::new(100);
        c.read(&f);
        assert_eq!(c.cards.len(), 4, "{how:?}");
        for _ in 0..READS_BEFORE_ASKING_AGAIN {
            c.read(&f);
        }
        assert_eq!(f.seen().syncs.len(), 1, "{how:?}");
        // By then it may have changed its mind.
        f.be(|t| t.syncing = Syncing::Delete { sets: true });
        c.read(&f);
        assert!(c.read(&f), "{how:?}");
        assert_eq!(c.cards.len(), 4);
    }
    // One that breaks off an update is only read whole this once.
    let f = directory(Syncing::Delete { sets: true });
    let mut c = Client::new(100);
    c.read(&f);
    f.be(|t| t.syncing = Syncing::HangsUp);
    assert!(!c.read(&f));
    assert_eq!(c.cards.len(), 4);
    f.be(|t| t.syncing = Syncing::Delete { sets: true });
    c.read(&f);
    assert!(c.read(&f));
}

#[test]
fn a_server_without_synchronization_is_never_asked() {
    let f = start(Protection::None, staff(), "pw", false);
    let mut c = Client::new(100);
    assert!(!c.read(&f) && !c.read(&f));
    assert_eq!(c.cards.len(), 4);
    assert!(f.seen().syncs.is_empty());
    assert_eq!(paged_reads(&f), 2);
}

#[test]
fn another_search_or_sign_in_starts_from_nothing() {
    let f = directory(Syncing::Delete { sets: true });
    let mut c = Client::new(100);
    c.read(&f);
    let first = c.state.clone();
    let asks = |dir: Directory, url: &str, login: &Login<'_>| {
        refresh(url, &dir, login, &tls(), &c.cards, &first).unwrap();
        f.seen().syncs.last().unwrap().is_some()
    };
    let reader = login(READER, "pw");
    let dir = c.dir.clone();
    assert!(asks(dir.clone(), &f.url(), &reader));
    // How many are kept doesn't change what's in the directory.
    let more = Directory {
        offline: 200,
        ..dir.clone()
    };
    assert!(asks(more, &f.url(), &reader));
    for other in [
        Directory {
            base: BASE.to_uppercase(),
            ..dir.clone()
        },
        Directory {
            scope: Scope::One,
            ..dir.clone()
        },
        Directory {
            filter: "(objectClass=person)".into(),
            ..dir.clone()
        },
    ] {
        assert!(!asks(other, &f.url(), &reader));
    }
    assert!(!asks(dir.clone(), &format!("{}/", f.url()), &reader));
    // As someone else.
    let filter = filter::encode(&people_filter(&dir, "")).unwrap();
    let id = |login: &Login<'_>| session_of("a:389", "ldap://a", &dir, login, &filter);
    assert_ne!(id(&reader), id(&login("cn=other", "pw")));
    let kerberos = Login {
        kerberos: true,
        ..reader
    };
    assert_ne!(id(&reader), id(&kerberos));
    assert_ne!(
        id(&reader),
        session_of("b:389", "ldap://a", &dir, &reader, &filter)
    );
}

#[test]
fn someone_deleted_here_comes_back_with_the_next_read() {
    let f = directory(Syncing::Delete { sets: true });
    let mut c = Client::new(100);
    c.read(&f);
    c.cards.remove(0);
    assert!(!c.read(&f));
    assert_eq!(c.cards.len(), 4);
}

#[test]
fn entries_that_arent_people_are_kept_track_of() {
    // A person whose address can't be used, and a reference elsewhere.
    let f = start(
        Protection::None,
        vec![
            numbered(1, "Ana Silva", "ana@example.org"),
            numbered(2, "Bo Ek", "not an address"),
        ],
        "pw",
        false,
    );
    f.be(|t| t.syncing = Syncing::Present { sets: true });
    let mut c = Client::new(100);
    c.read(&f);
    assert_eq!(c.names(), ["Ana Silva"]);
    // Said to be there still: not taken for someone lost.
    assert!(c.read(&f));
    let mut reference = Vec::new();
    ber::constructed(&mut reference, SEARCH_REFERENCE, |r| {
        ber::tlv(r, ber::OCTET_STRING, b"ldap://elsewhere.example/dc=x");
    });
    let done = fake::result(SEARCH_DONE, 0, "");
    f.be(|t| {
        t.syncing = Syncing::Script(vec![
            (sync_id_set(&[uuid(1)], false), Vec::new()),
            (reference, sync_state(1, uuid(7))),
            (done.clone(), sync_done(b"5", false)),
        ]);
    });
    assert!(c.read(&f));
    f.be(|t| {
        t.syncing = Syncing::Script(vec![
            (sync_id_set(&[uuid(1), uuid(7)], false), Vec::new()),
            (done, sync_done(b"6", false)),
        ]);
    });
    assert!(c.read(&f));
    assert_eq!(c.names(), ["Ana Silva"]);
}

#[test]
fn someone_said_to_be_there_but_never_sent_means_reading_again() {
    let f = directory(Syncing::Present { sets: true });
    let mut c = Client::new(100);
    c.read(&f);
    f.be(|t| {
        t.syncing = Syncing::Script(vec![
            (sync_id_set(&[uuid(1), uuid(99)], false), Vec::new()),
            (fake::result(SEARCH_DONE, 0, ""), sync_done(b"9", false)),
        ]);
    });
    // The script says so to the second ask too: by pages, then.
    assert!(!c.read(&f));
    assert_eq!(f.seen().syncs.len(), 3);
    assert_eq!(paged_reads(&f), 1);
    assert_eq!(c.cards.len(), 4);
}

#[test]
fn the_newest_cookie_is_the_one_kept() {
    let f = directory(Syncing::Present { sets: true });
    let mut c = Client::new(100);
    c.read(&f);
    let all: Vec<Uuid> = (1..=4).map(uuid).collect();
    let mut newest = Vec::new();
    ber::tlv(&mut newest, NEW_COOKIE, b"7");
    let done = fake::result(SEARCH_DONE, 0, "");
    let script = |last: &[u8]| {
        Syncing::Script(vec![
            (sync_id_set(&all, false), Vec::new()),
            (fake::sync_info(&newest), Vec::new()),
            (done.clone(), sync_done(last, false)),
        ])
    };
    let mut next = |how: Syncing| {
        f.be(|t| t.syncing = how);
        assert!(c.read(&f));
        // What the next read sends.
        f.be(|t| t.syncing = Syncing::Delete { sets: true });
        c.read(&f);
        f.seen().syncs.last().unwrap().clone().unwrap()
    };
    // The Sync Info's, where the end has none; else the end's.
    assert_eq!(next(script(b"")), "7");
    assert_eq!(next(script(b"8")), "8");
    // One too long to keep: from nothing next time.
    f.be(|t| t.syncing = script(&[b'1'; MAX_COOKIE + 1]));
    c.read(&f);
    assert_eq!(c.cards.len(), 4);
    f.be(|t| t.syncing = Syncing::Delete { sets: true });
    assert!(!c.read(&f));
    assert_eq!(f.seen().syncs.last(), Some(&None));
}

#[test]
fn malformed_answers_never_cost_anyone() {
    let done = |controls: Vec<u8>| (fake::result(SEARCH_DONE, 0, ""), controls);
    let info = |bytes: &[u8]| (fake::sync_info(bytes), Vec::new());
    let mut entry = Vec::new();
    ber::constructed(&mut entry, SEARCH_ENTRY, |e| {
        ber::tlv(e, ber::OCTET_STRING, b"cn=x");
        ber::constructed(e, ber::SEQUENCE, |_| {});
    });
    let short_uuid = fake::response_control(SYNC_STATE, |v| {
        ber::integer(v, ber::ENUMERATED, 3);
        ber::tlv(v, ber::OCTET_STRING, b"short");
    });
    let mut unasked = Vec::new();
    ber::constructed(&mut unasked, EXTENDED_RESPONSE, |_| {});
    let scripts = vec![
        // No Sync Done, or one that isn't a sequence.
        vec![done(Vec::new())],
        vec![done({
            let mut c = Vec::new();
            control(&mut c, SYNC_DONE, false, b"\x04\x01x");
            c
        })],
        // An entry without its state, with a state there isn't, or a UUID
        // that isn't one.
        vec![(entry.clone(), Vec::new()), done(sync_done(b"1", true))],
        vec![
            (entry.clone(), sync_state(9, uuid(1))),
            done(sync_done(b"1", true)),
        ],
        vec![(entry, short_uuid), done(sync_done(b"1", true))],
        // Sync Info that can't be read.
        vec![info(b""), done(sync_done(b"1", true))],
        vec![info(b"\xa3\x02\x04\x05"), done(sync_done(b"1", true))],
        vec![info(b"\xa9\x00"), done(sync_done(b"1", true))],
        vec![
            info(b"\xa3\x05\x31\x03\x04\x01x"),
            done(sync_done(b"1", true)),
        ],
        // An operation no search is answered with.
        vec![(unasked, Vec::new())],
    ];
    for (i, script) in scripts.into_iter().enumerate() {
        let f = directory(Syncing::Delete { sets: true });
        let mut c = Client::new(100);
        c.read(&f);
        f.be(|t| t.syncing = Syncing::Script(script));
        assert!(!c.read(&f), "script {i}");
        assert_eq!(c.cards.len(), 4, "script {i}");
        assert_eq!(paged_reads(&f), 1, "script {i}");
    }
}

#[test]
fn a_server_naming_entries_without_end_is_stopped() {
    let mut content = Content::default();
    let some: Vec<Uuid> = (0..1000).map(uuid).collect();
    let mut value = Vec::new();
    ber::constructed(&mut value, SYNC_ID_SET, |v| {
        ber::boolean(v, ber::BOOLEAN, true);
        ber::constructed(v, ber::SET, |set| {
            for uuid in &some {
                ber::tlv(set, ber::OCTET_STRING, uuid.as_bytes());
            }
        });
    });
    for _ in 0..MAX_NAMED / 1000 {
        content.info(&value).unwrap();
    }
    assert!(content.info(&value).is_err());
}

/// Only searched, a directory still says who is signed in and whether the
/// password can be changed; that never makes a read fail.
#[test]
fn nothing_kept_offline_asks_only_what_isnt_known() {
    let f = directory(Syncing::Delete { sets: true });
    f.be(|t| {
        t.identity = Identity::Says(b"dn:cn=reader".to_vec());
        t.passwords = PasswordChange::Works;
    });
    let ask = |dir: &Directory, login: &Login<'_>, url: &str| {
        let read = refresh(url, dir, login, &tls(), &[], &State::default()).unwrap();
        assert!(read.cards.is_empty() && !read.state.continues());
        (read.identity, read.changes_passwords)
    };
    let reader = login(READER, "pw");
    let mut dir = Client::new(0).dir;
    let known = (Some("cn=reader".to_owned()), Some(true));
    assert_eq!(ask(&dir, &reader, &f.url()), known);
    assert!(f.seen().syncs.is_empty() && f.seen().cookies.is_empty());
    // Known: nothing to sign in for, unless someone else may be by now.
    (dir.identity, dir.changes_passwords) = (known.0.clone(), true);
    assert_eq!(ask(&dir, &reader, &f.url()), (None, None));
    assert_eq!(f.seen().binds.len(), 1);
    dir.identity = None;
    // Refused, or out of reach.
    assert_eq!(ask(&dir, &login(READER, "old"), &f.url()), (None, None));
    let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("ldap://{}", closed.local_addr().unwrap());
    drop(closed);
    assert_eq!(ask(&dir, &reader, &url), (None, None));
}

#[test]
fn a_server_out_of_reach_is_an_error() {
    // Nothing comes back, so nothing kept is replaced.
    let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("ldap://{}", closed.local_addr().unwrap());
    drop(closed);
    let f = directory(Syncing::Delete { sets: true });
    let mut c = Client::new(100);
    c.read(&f);
    let read = refresh(
        &url,
        &c.dir,
        &login(READER, "pw"),
        &tls(),
        &c.cards,
        &c.state,
    );
    assert!(read.is_err());
}

/// OpenLDAP's answer when nothing changed: a delete phase with nothing in
/// it, and no cookie, as the one sent still stands.
#[test]
fn nothing_changed_and_no_new_cookie_keeps_the_old_one() {
    let f = directory(Syncing::Delete { sets: true });
    let mut c = Client::new(100);
    c.read(&f);
    let before = c.state.clone();
    f.be(|t| {
        t.syncing = Syncing::Script(vec![(
            fake::result(SEARCH_DONE, 0, ""),
            sync_done(b"", true),
        )]);
    });
    assert!(c.read(&f));
    assert_eq!((c.cards.len(), &c.state), (4, &before));
}
