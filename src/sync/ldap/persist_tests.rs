//! Listening (RFC 4533 `refreshAndPersist`) against the fake directory:
//! changes as they're made, and servers that end it, go silent or never
//! make sense.
use super::fake::{
    Fake, Persisting, Sorting, Syncing, new_cookie, numbered, refreshed, sync_done, sync_id_set,
    sync_state,
};
use super::*;
use crate::sync::ldap::persist::{Listening, listen};
use crate::sync::wire::Interrupter;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};
use std::time::Duration;
use uuid::Uuid;
use web_time::Instant;

fn uuid(n: u32) -> Uuid {
    Uuid::from_u128(u128::from(n))
}

fn directory() -> Fake {
    let people = vec![
        numbered(1, "Ana Silva", "ana@example.org"),
        numbered(2, "Bo Ek", "bo@example.org"),
        numbered(3, "Cy Twombly", "cy@example.org"),
    ];
    let f = start(Protection::None, people, "pw", false);
    f.be(|t| {
        t.syncing = Syncing::Delete { sets: true };
        t.sorting = Sorting::Works;
    });
    f
}

/// Someone listening, with what they keep.
struct Listener {
    dir: Directory,
    cards: Vec<Card>,
    state: State,
}

impl Listener {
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
    fn ask(&self, f: &Fake) -> Listened {
        listen(
            &f.url(),
            &self.dir,
            &login(READER, "pw"),
            &tls(),
            &self.cards,
            &self.state,
            &|_| true,
        )
        .unwrap()
    }
    /// Starts to listen; whether from what was kept.
    fn listen(&mut self, f: &Fake) -> (Box<Listening>, bool) {
        let Listened::Listening(listening, read) = self.ask(f) else {
            panic!("not listening");
        };
        self.cards = read.cards;
        self.state = read.state;
        (listening, read.continued)
    }
    /// Takes the next changes; whether they could be applied.
    fn hear(&mut self, listening: &mut Listening) -> bool {
        let changes = listening.next(|| false).unwrap();
        let read = listening.apply(&changes, &self.cards, &self.state).unwrap();
        let Some(read) = read else { return false };
        assert!(read.continued);
        self.cards = read.cards;
        self.state = read.state;
        true
    }
    fn names(&self) -> Vec<&str> {
        self.cards.iter().map(|c| c.name.as_str()).collect()
    }
}

#[test]
fn changes_come_as_they_are_made() {
    let f = directory();
    let mut l = Listener::new(100);
    let (mut listening, continued) = l.listen(&f);
    assert!(!continued);
    assert_eq!(l.names(), ["Ana Silva", "Bo Ek", "Cy Twombly"]);
    let bo = l.cards[1].uid.clone();
    f.edit(|people| people.push(numbered(4, "Dee Jones", "dee@example.org")));
    assert!(l.hear(&mut listening));
    assert_eq!(l.cards.len(), 4);
    // Renamed: the same contact.
    f.edit(|people| {
        people[1].0 = format!("uid=bo.berg,ou=People,{BASE}");
        people[1].1[1].1 = vec![b"Bo Berg".to_vec()];
    });
    assert!(l.hear(&mut listening));
    assert_eq!((l.names()[1], &l.cards[1].uid), ("Bo Berg", &bo));
    f.edit(|people| {
        people.remove(0);
    });
    assert!(l.hear(&mut listening));
    // No longer among the people looked for.
    f.edit(|people| people[2].1[2].0 = "description");
    assert!(l.hear(&mut listening));
    assert_eq!(l.names(), ["Bo Berg", "Cy Twombly"]);
    // About someone else: only the server's progress.
    f.edit(|people| people[2].1.push(("title", vec![b"Boss".to_vec()])));
    let changes = listening.next(|| false).unwrap();
    assert!(changes.only_progress());
    listening.close();
    // The cookie is the last one saved: gone on from there.
    f.edit(|people| people.push(numbered(5, "Eve Moss", "eve@example.org")));
    let (_, continued) = l.listen(&f);
    assert!(continued);
    assert_eq!(l.names(), ["Bo Berg", "Cy Twombly", "Eve Moss"]);
    assert_eq!(f.seen().syncs, [None, Some("4".to_owned())]);
    assert_eq!(f.seen().persists, 2);
}

#[test]
fn the_people_are_brought_up_to_date_first_whichever_way() {
    for how in [
        Syncing::Present { sets: false },
        Syncing::Present { sets: true },
        Syncing::Delete { sets: false },
        Syncing::Delete { sets: true },
        Syncing::PresentThenDelete,
        Syncing::LosesCookies,
        Syncing::IgnoresCookies,
        Syncing::MisreadsCookies,
        Syncing::NamesCookie(1),
    ] {
        let f = directory();
        let mut l = Listener::new(100);
        l.listen(&f);
        f.edit(|people| {
            people.remove(0);
        });
        f.edit(|people| people.push(numbered(4, "Dee Jones", "dee@example.org")));
        f.be(|t| t.syncing = how.clone());
        let (mut listening, _) = l.listen(&f);
        if !matches!(how, Syncing::NamesCookie(_)) {
            assert_eq!(l.names(), ["Bo Ek", "Cy Twombly", "Dee Jones"], "{how:?}");
        }
        // Nothing left over that a change would trip on.
        f.edit(|people| people.truncate(1));
        assert!(l.hear(&mut listening), "{how:?}");
        assert!(!l.names().contains(&"Cy Twombly"), "{how:?}");
        assert!(l.names().contains(&"Bo Ek"), "{how:?}");
    }
}

#[test]
fn a_quiet_server_is_asked_and_a_silent_one_given_up() {
    let f = directory();
    let mut l = Listener::new(100);
    let (mut listening, _) = l.listen(&f);
    let asked = f.seen().searches.len();
    crate::sys::thread::scope(|s| {
        s.spawn(|| {
            // Longer than a few quiet whiles.
            crate::sys::thread::sleep(Duration::from_millis(1500));
            f.edit(|people| people.truncate(1));
        });
        assert!(l.hear(&mut listening));
    });
    assert_eq!(l.names(), ["Ana Silva"]);
    assert!(f.seen().searches.len() >= asked + 2);
    assert_eq!(f.seen().connections, 1);
    f.be(|t| t.persisting = Persisting::Silent);
    let waited = Instant::now();
    let e = listening.next(|| false).err().unwrap();
    let kind = e.downcast_ref::<std::io::Error>().unwrap().kind();
    assert_eq!(kind, std::io::ErrorKind::TimedOut);
    assert!(waited.elapsed() < Duration::from_secs(20));
}

#[test]
fn stopping_ends_a_wait_at_once_and_says_goodbye() {
    let f = directory();
    let held: Arc<Mutex<Option<Interrupter>>> = Arc::default();
    let hold = |i| {
        *held.lock().unwrap() = Some(i);
        true
    };
    let l = Listener::new(100);
    let reader = login(READER, "pw");
    let listened = listen(&f.url(), &l.dir, &reader, &tls(), &[], &l.state, &hold);
    let Listened::Listening(mut listening, _) = listened.unwrap() else {
        panic!("not listening");
    };
    let stop = AtomicBool::new(false);
    crate::sys::thread::scope(|s| {
        s.spawn(|| {
            crate::sys::thread::sleep(Duration::from_millis(100));
            stop.store(true, Ordering::Release);
            held.lock().unwrap().as_ref().unwrap().stop();
        });
        let e = listening.next(|| stop.load(Ordering::Acquire)).err();
        assert!(e.is_some());
    });
    listening.close();
    let waited = Instant::now();
    while f.seen().unbinds == 0 {
        assert!(waited.elapsed() < Duration::from_secs(10));
        crate::sys::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(f.seen().abandons, 1);
    // Told to go no further: no password is sent.
    let binds = f.seen().binds.len();
    let stopped = listen(&f.url(), &l.dir, &reader, &tls(), &[], &l.state, &|_| false);
    assert!(stopped.is_err());
    assert_eq!(f.seen().binds.len(), binds);
}

#[test]
fn a_server_that_ends_it_says_where_to_go_on() {
    let f = directory();
    let mut l = Listener::new(100);
    let ended = |l: &mut Listener, code, cookie| {
        f.be(|t| t.persisting = Persisting::Works);
        let (mut listening, _) = l.listen(&f);
        f.be(|t| t.persisting = Persisting::Ends(code, cookie));
        listening.next(|| false).err().unwrap()
    };
    let required = ended(&mut l, 4096, None);
    let required = required.downcast_ref::<RefreshRequired>().unwrap();
    assert!(!required.state(l.state.clone()).continues());
    let required = ended(&mut l, 4096, Some("0"));
    let required = required.downcast_ref::<RefreshRequired>().unwrap();
    l.state = required.state(l.state.clone());
    let other = ended(&mut l, 52, None);
    assert!(other.downcast_ref::<RefreshRequired>().is_none());
    assert_eq!(f.seen().syncs.last(), Some(&Some("0".to_owned())));
}

#[test]
fn servers_that_wont_are_told_apart_from_a_broken_connection() {
    let f = directory();
    let l = Listener::new(100);
    for code in [2, 4, 12, 53] {
        f.be(|t| t.persisting = Persisting::Fails(code));
        assert!(matches!(l.ask(&f), Listened::Unsuited), "{code}");
    }
    f.be(|t| t.persisting = Persisting::HangsUp);
    assert!(matches!(l.ask(&f), Listened::BrokenOff));
    f.be(|t| {
        t.persisting = Persisting::Works;
        // Ended rather than left open, or an answer that isn't one.
        t.syncing = Syncing::Script(vec![(
            fake::result(SEARCH_DONE, 0, ""),
            sync_done(b"1", true),
        )]);
    });
    assert!(matches!(l.ask(&f), Listened::Unsuited));
    f.be(|t| t.syncing = Syncing::Script(vec![(fake::sync_info(b"\xa9\x00"), Vec::new())]));
    assert!(matches!(l.ask(&f), Listened::Unsuited));
    // No cookie to go on from.
    f.be(|t| t.syncing = Syncing::Script(vec![(refreshed(b"", true), Vec::new())]));
    assert!(matches!(l.ask(&f), Listened::Unsuited));
    // More people than are kept; none kept; not offered.
    f.be(|t| t.syncing = Syncing::Delete { sets: true });
    assert!(matches!(Listener::new(2).ask(&f), Listened::Unsuited));
    let persists = f.seen().persists;
    assert!(matches!(Listener::new(0).ask(&f), Listened::Unsuited));
    f.be(|t| t.syncing = Syncing::Unknown);
    assert!(matches!(l.ask(&f), Listened::Unsuited));
    assert_eq!(f.seen().persists, persists);
}

#[test]
fn what_cant_be_a_change_costs_no_one() {
    let mut present = Vec::new();
    ber::constructed(&mut present, SEARCH_ENTRY, |e| {
        ber::tlv(e, ber::OCTET_STRING, b"cn=x");
        ber::constructed(e, ber::SEQUENCE, |_| {});
    });
    for sent in [
        // The end of a phase would take everyone not named in it away.
        (refreshed(b"9", false), Vec::new()),
        (refreshed(b"9", true), Vec::new()),
        (sync_id_set(&[uuid(1)], false), Vec::new()),
        (present, sync_state(0, uuid(1))),
        (fake::sync_info(b""), Vec::new()),
    ] {
        let f = directory();
        let mut l = Listener::new(100);
        let (mut listening, _) = l.listen(&f);
        f.be(|t| t.persisting = Persisting::Sends(vec![sent.clone()]));
        let changes = listening.next(|| false).unwrap();
        assert!(listening.apply(&changes, &l.cards, &l.state).is_err());
    }
    // Deletions in a set, and a cookie by itself, are changes.
    let f = directory();
    let mut l = Listener::new(100);
    let (mut listening, _) = l.listen(&f);
    let sends = vec![
        (sync_id_set(&[uuid(1), uuid(77)], true), Vec::new()),
        (new_cookie(b"0"), Vec::new()),
    ];
    f.be(|t| t.persisting = Persisting::Sends(sends));
    assert!(l.hear(&mut listening));
    assert_eq!(l.names(), ["Bo Ek", "Cy Twombly"]);
}

#[test]
fn changes_arent_applied_to_people_they_arent_changes_to() {
    let f = directory();
    let mut l = Listener::new(4);
    let (mut listening, _) = l.listen(&f);
    // Someone kept was deleted here.
    let cards = std::mem::take(&mut l.cards);
    l.cards = cards[1..].to_vec();
    f.edit(|people| people.push(numbered(4, "Dee Jones", "dee@example.org")));
    assert!(!l.hear(&mut listening));
    // More people than are kept.
    l.cards = cards;
    f.edit(|people| {
        people.push(numbered(5, "Eve Moss", "eve@example.org"));
        people.push(numbered(6, "Flo Nash", "flo@example.org"));
    });
    assert!(!l.hear(&mut listening));
}
