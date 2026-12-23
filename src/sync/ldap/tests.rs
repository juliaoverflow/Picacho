//! A small directory on loopback (`fake`), speaking LDAP as servers do:
//! binds, the root DSE, searches evaluated against its entries with
//! paging, size limits and search references, StartTLS and LDAPS; and, as
//! `Traits` say, sorting, "Who am I?", changing passwords and content
//! synchronization (`sync_tests.rs`, `persist_tests.rs`), well or badly.
//! Synchronizing well, it answers as OpenLDAP 2.7 was seen to
//! (`live_tests.rs`), also where RFC 4533 has it otherwise.
use super::*;

#[path = "extension_tests.rs"]
mod extension_tests;
#[path = "live_tests.rs"]
pub(crate) mod live_tests;
#[path = "persist_tests.rs"]
mod persist_tests;
#[path = "sync_tests.rs"]
mod sync_tests;

pub(crate) mod fake {
    use super::super::{ber, *};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};

    pub(crate) const BASE: &str = "dc=example,dc=org";
    pub(crate) const READER: &str = "cn=reader,dc=example,dc=org";

    /// How the fake protects its connections.
    pub(crate) enum Protection {
        None,
        Implicit(native_tls::TlsAcceptor),
        StartTls(native_tls::TlsAcceptor),
    }

    /// What the fake was asked, for tests to look at.
    #[derive(Clone, Debug, Default)]
    pub(crate) struct Seen {
        pub binds: Vec<(String, String)>,
        pub searches: Vec<(String, i64, Vec<u8>)>,
        pub cookies: Vec<Vec<u8>>,
        pub unbinds: usize,
        pub start_tls: usize,
        /// The tokens of SASL GSSAPI binds, as received.
        pub sasl: Vec<Vec<u8>>,
        /// Each request to sort: the rule named, if one was.
        pub sorts: Vec<Option<String>>,
        /// Each request to synchronize: its cookie, if it had one.
        pub syncs: Vec<Option<String>>,
        /// Each request to change a password: the user named, if one was,
        /// the old password and the new.
        pub password_changes: Vec<(Option<String>, String, String)>,
        pub who_am_i: usize,
        /// Searches that were to stay open, and those abandoned.
        pub persists: usize,
        pub abandons: usize,
        /// Connections made.
        pub connections: usize,
    }

    pub(crate) struct Fake {
        pub port: u16,
        pub seen: Arc<Mutex<Seen>>,
        state: Arc<State>,
    }

    impl Fake {
        pub(crate) fn url(&self) -> String {
            format!("ldap://127.0.0.1:{}", self.port)
        }
        pub(crate) fn seen(&self) -> Seen {
            self.seen.lock().unwrap().clone()
        }
        /// Changes what the server does from here on.
        pub(crate) fn be(&self, change: impl FnOnce(&mut Traits)) {
            change(&mut self.state.traits.lock().unwrap());
        }
        pub(crate) fn password(&self) -> String {
            self.state.password.lock().unwrap().clone()
        }
        /// Changes the directory's people, noting for synchronization who
        /// was added, changed and removed.
        pub(crate) fn edit(&self, change: impl FnOnce(&mut Vec<Person>)) {
            let mut people = self.state.people.lock().unwrap();
            let before = people.clone();
            change(&mut people);
            let mut log = self.state.log.lock().unwrap();
            let mut edits = Vec::new();
            for p in people.iter() {
                if !before.contains(p) {
                    edits.push((uuid_of(p), false));
                }
            }
            for p in &before {
                if !people.iter().any(|now| uuid_of(now) == uuid_of(p)) {
                    edits.push((uuid_of(p), true));
                }
            }
            log.push(edits);
        }
    }

    /// How a server sorts.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    pub(crate) enum Sorting {
        /// The control is ignored.
        #[default]
        Unknown,
        Works,
        /// Only by its own rules: one named is inappropriate (as Active
        /// Directory answers), and the entries come unsorted.
        OwnRules,
        /// The search fails with this result.
        Fails(i64),
        /// The search ends with this result before any entry.
        Exhausts(i64),
        /// The connection is closed.
        HangsUp,
    }

    /// How a server answers "Who am I?".
    #[derive(Clone, Debug, Default)]
    pub(crate) enum Identity {
        #[default]
        Unknown,
        Says(Vec<u8>),
        /// Success, and no value.
        Nothing,
        Fails(i64),
        HangsUp,
    }

    /// How a server changes passwords.
    #[derive(Clone, Debug, Default)]
    pub(crate) enum PasswordChange {
        #[default]
        Unknown,
        Works,
        /// Refused, with why.
        Refused(i64, &'static str),
        /// Changed to one the server makes up.
        Generates(&'static str),
        /// Changed, with a value that can't be read.
        Garbled,
        /// The connection is closed instead of an answer, the password
        /// changed or not.
        HangsUp {
            changed: bool,
        },
        /// Only this and binding are allowed (an expired password).
        Expired,
    }

    /// How a server synchronizes content.
    #[derive(Clone, Debug, Default)]
    pub(crate) enum Syncing {
        #[default]
        Unknown,
        /// A present phase; in sets of UUIDs or an entry each.
        Present {
            sets: bool,
        },
        /// A delete phase.
        Delete {
            sets: bool,
        },
        PresentThenDelete,
        /// The initial content, whatever the cookie.
        IgnoresCookies,
        /// The same, said to leave out only deletions, and with no cookie:
        /// OpenLDAP's answer to a cookie it can't read.
        MisreadsCookies,
        /// e-syncRefreshRequired to any cookie.
        LosesCookies,
        /// e-syncRefreshRequired to a cookie from before this many edits,
        /// naming the one from then to go on from.
        NamesCookie(usize),
        /// This result to any request.
        Fails(i64),
        /// These messages (operation, controls), whatever is asked.
        Script(Vec<(Vec<u8>, Vec<u8>)>),
        /// The connection is closed after the first entry.
        HangsUp,
    }

    /// What a server does with a synchronization that is to go on
    /// listening, once the content is up to date.
    #[derive(Clone, Debug, Default)]
    pub(crate) enum Persisting {
        #[default]
        Works,
        /// This result, instead of the content.
        Fails(i64),
        /// The connection is closed as it's asked.
        HangsUp,
        /// Nothing more is said, whatever is asked.
        Silent,
        /// The search ends with this result, naming this cookie.
        Ends(i64, Option<&'static str>),
        /// These messages (operation, controls), once.
        Sends(Vec<(Vec<u8>, Vec<u8>)>),
    }

    /// What a server can do beyond the basics.
    #[derive(Clone, Debug, Default)]
    pub(crate) struct Traits {
        pub sorting: Sorting,
        pub identity: Identity,
        pub passwords: PasswordChange,
        pub syncing: Syncing,
        pub persisting: Persisting,
        /// Says it's Active Directory.
        pub active_directory: bool,
        /// The most entries it sends for a search without pages.
        pub most: Option<usize>,
    }

    /// One person in the fake directory, by attribute.
    pub(crate) type Person = (String, Vec<(&'static str, Vec<Vec<u8>>)>);

    /// A person named `cn` with address `mail`, under `BASE`.
    pub(crate) fn person(cn: &str, mail: &str) -> Person {
        (
            format!(
                "uid={},ou=People,{BASE}",
                cn.to_lowercase().replace(' ', ".")
            ),
            vec![
                (
                    "objectClass",
                    vec![b"inetOrgPerson".to_vec(), b"person".to_vec()],
                ),
                ("cn", vec![cn.as_bytes().to_vec()]),
                ("mail", vec![mail.as_bytes().to_vec()]),
                (
                    "sn",
                    vec![cn.rsplit(' ').next().unwrap_or(cn).as_bytes().to_vec()],
                ),
            ],
        )
    }

    /// `person`, with entry UUID `n`.
    pub(crate) fn numbered(n: u32, cn: &str, mail: &str) -> Person {
        let mut p = person(cn, mail);
        let uuid = uuid::Uuid::from_u128(u128::from(n));
        p.1.push(("entryUUID", vec![uuid.to_string().into_bytes()]));
        p
    }

    fn uuid_of(p: &Person) -> uuid::Uuid {
        p.1.iter()
            .find(|(name, _)| *name == "entryUUID")
            .and_then(|(_, v)| std::str::from_utf8(&v[0]).ok()?.parse().ok())
            .unwrap_or_default()
    }

    /// Starts the fake with `people`, accepting `password` for `READER`.
    /// With `anonymous`, searching needs no sign-in.
    pub(crate) fn start(
        tls: Protection,
        people: Vec<Person>,
        password: &str,
        anonymous: bool,
    ) -> Fake {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let seen = Arc::new(Mutex::new(Seen::default()));
        let state = Arc::new(State {
            people: Mutex::new(people),
            log: Mutex::default(),
            password: Mutex::new(password.to_owned()),
            anonymous,
            tls,
            traits: Mutex::default(),
        });
        let kept = seen.clone();
        let shared = state.clone();
        crate::sys::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(stream) = stream else { break };
                let state = shared.clone();
                let seen = kept.clone();
                crate::sys::thread::spawn(move || {
                    let _ = serve(stream, &state, &seen);
                });
            }
        });
        Fake { port, seen, state }
    }

    struct State {
        people: Mutex<Vec<Person>>,
        /// Each `Fake::edit`'s entries, and whether they're gone. A cookie
        /// is how many edits its holder has seen.
        log: Mutex<Vec<Vec<(uuid::Uuid, bool)>>>,
        password: Mutex<String>,
        anonymous: bool,
        tls: Protection,
        traits: Mutex<Traits>,
    }

    /// An ExtendedResponse with `value`.
    fn extended(code: i64, message: &str, value: Option<&[u8]>) -> Vec<u8> {
        let mut body = ber::Reader::new(&result(EXTENDED_RESPONSE, code, message))
            .expect(EXTENDED_RESPONSE)
            .unwrap()
            .body
            .to_vec();
        if let Some(value) = value {
            ber::tlv(&mut body, RESPONSE_VALUE, value);
        }
        let mut out = Vec::new();
        ber::tlv(&mut out, EXTENDED_RESPONSE, &body);
        out
    }

    /// A control with a SEQUENCE value `fill` writes.
    pub(crate) fn response_control(kind: &str, fill: impl FnOnce(&mut Vec<u8>)) -> Vec<u8> {
        let mut value = Vec::new();
        ber::constructed(&mut value, ber::SEQUENCE, fill);
        let mut out = Vec::new();
        control(&mut out, kind, false, &value);
        out
    }

    /// The Sync State control for entry `uuid`.
    pub(crate) fn sync_state(state: i64, uuid: uuid::Uuid) -> Vec<u8> {
        sync_state_at(state, uuid, None)
    }

    fn sync_state_at(state: i64, uuid: uuid::Uuid, cookie: Option<&str>) -> Vec<u8> {
        response_control(sync::SYNC_STATE, |v| {
            ber::integer(v, ber::ENUMERATED, state);
            ber::tlv(v, ber::OCTET_STRING, uuid.as_bytes());
            if let Some(cookie) = cookie {
                ber::tlv(v, ber::OCTET_STRING, cookie.as_bytes());
            }
        })
    }

    pub(crate) fn sync_done(cookie: &[u8], refresh_deletes: bool) -> Vec<u8> {
        response_control(sync::SYNC_DONE, |v| {
            if !cookie.is_empty() {
                ber::tlv(v, ber::OCTET_STRING, cookie);
            }
            if refresh_deletes {
                ber::boolean(v, ber::BOOLEAN, true);
            }
        })
    }

    /// `sync_done` with a cookie of no octets.
    fn sync_done_empty_cookie(refresh_deletes: bool) -> Vec<u8> {
        response_control(sync::SYNC_DONE, |v| {
            ber::tlv(v, ber::OCTET_STRING, b"");
            if refresh_deletes {
                ber::boolean(v, ber::BOOLEAN, true);
            }
        })
    }

    /// The end of the refresh stage, where the search stays open.
    pub(crate) fn refreshed(cookie: &[u8], deletes: bool) -> Vec<u8> {
        let tag = if deletes {
            sync::REFRESH_DELETE
        } else {
            sync::REFRESH_PRESENT
        };
        let mut info = Vec::new();
        ber::constructed(&mut info, tag, |v| {
            if !cookie.is_empty() {
                ber::tlv(v, ber::OCTET_STRING, cookie);
            }
        });
        sync_info(&info)
    }

    pub(crate) fn new_cookie(cookie: &[u8]) -> Vec<u8> {
        let mut info = Vec::new();
        ber::tlv(&mut info, sync::NEW_COOKIE, cookie);
        sync_info(&info)
    }

    /// A Sync Info message holding `info`.
    pub(crate) fn sync_info(info: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        ber::constructed(&mut out, INTERMEDIATE_RESPONSE, |c| {
            ber::tlv(c, REQUEST_NAME, sync::SYNC_INFO.as_bytes());
            ber::tlv(c, REQUEST_VALUE, info);
        });
        out
    }

    pub(crate) fn sync_id_set(uuids: &[uuid::Uuid], deleted: bool) -> Vec<u8> {
        sync_id_set_at(uuids, deleted, None)
    }

    fn sync_id_set_at(uuids: &[uuid::Uuid], deleted: bool, cookie: Option<&str>) -> Vec<u8> {
        let mut info = Vec::new();
        ber::constructed(&mut info, sync::SYNC_ID_SET, |v| {
            if let Some(cookie) = cookie {
                ber::tlv(v, ber::OCTET_STRING, cookie.as_bytes());
            }
            if deleted {
                ber::boolean(v, ber::BOOLEAN, true);
            }
            ber::constructed(v, ber::SET, |set| {
                for uuid in uuids {
                    ber::tlv(set, ber::OCTET_STRING, uuid.as_bytes());
                }
            });
        });
        sync_info(&info)
    }

    /// The answer to a synchronization of `found` (who matches now, of all
    /// `people`) from `cookie`: its messages, in order. With `persist`, the
    /// search stays open after them.
    fn synchronized(
        how: &Syncing,
        found: &[&Person],
        log: &[Vec<(uuid::Uuid, bool)>],
        cookie: Option<&str>,
        size: usize,
        persist: bool,
    ) -> Vec<(Vec<u8>, Vec<u8>)> {
        let done = |code, controls| (result(SEARCH_DONE, code, ""), controls);
        let since = match how {
            Syncing::IgnoresCookies | Syncing::MisreadsCookies => None,
            _ => cookie.map(|c| c.parse::<usize>().unwrap()),
        };
        let now = log.len().to_string();
        let now = now.as_bytes();
        match how {
            Syncing::Script(messages) => return messages.clone(),
            Syncing::Fails(code) => return vec![done(*code, Vec::new())],
            Syncing::LosesCookies if since.is_some() => return vec![done(4096, Vec::new())],
            Syncing::NamesCookie(at) if since.is_some_and(|since| since < *at) => {
                let named = at.to_string();
                return vec![done(4096, sync_done(named.as_bytes(), false))];
            }
            _ => {}
        }
        let edited: Vec<(uuid::Uuid, bool)> = log
            .iter()
            .skip(since.unwrap_or_default())
            .flatten()
            .copied()
            .collect();
        let mut out = Vec::new();
        let (changed, same): (Vec<&Person>, Vec<&Person>) = found
            .iter()
            .partition(|p| since.is_none() || edited.iter().any(|(u, _)| *u == uuid_of(p)));
        for p in changed {
            out.push((entry(&p.0, &p.1), sync_state(1, uuid_of(p))));
        }
        let same: Vec<uuid::Uuid> = same.into_iter().map(uuid_of).collect();
        // Whatever was edited and isn't found now has left the content.
        let gone: Vec<uuid::Uuid> = edited
            .iter()
            .map(|(u, _)| *u)
            .filter(|u| !found.iter().any(|p| uuid_of(p) == *u))
            .collect();
        let each = |state, uuids: &[uuid::Uuid]| -> Vec<(Vec<u8>, Vec<u8>)> {
            uuids
                .iter()
                .map(|u| (entry("", &[]), sync_state(state, *u)))
                .collect()
        };
        // Of the content from nothing, OpenLDAP says this too.
        let misread = matches!(how, Syncing::MisreadsCookies) && cookie.is_some();
        let mut deletes = cookie.is_none() || misread;
        if since.is_some() {
            match how {
                Syncing::Present { sets: false } => out.extend(each(0, &same)),
                Syncing::Present { sets: true } => {
                    // Everyone, those about to be sent among them.
                    let all: Vec<uuid::Uuid> = found.iter().map(|p| uuid_of(p)).collect();
                    out.insert(0, (sync_id_set(&all, false), Vec::new()));
                }
                Syncing::Delete { sets: false } => {
                    out.extend(each(3, &gone));
                    deletes = true;
                }
                Syncing::Delete { sets: true } => {
                    // With where that leaves off, which is before the end.
                    out.insert(0, (sync_id_set_at(&gone, true, cookie), Vec::new()));
                    deletes = true;
                }
                Syncing::NamesCookie(_) => {
                    out.push((sync_id_set(&gone, true), Vec::new()));
                    deletes = true;
                }
                Syncing::PresentThenDelete => {
                    // The present phase reaches a state where everyone gone
                    // but the last still was there; the delete phase, now.
                    let last = gone.last().copied();
                    out.push((sync_id_set(&same, false), Vec::new()));
                    out.push((sync_id_set(last.as_slice(), false), Vec::new()));
                    let mut info = Vec::new();
                    ber::constructed(&mut info, sync::REFRESH_PRESENT, |v| {
                        ber::boolean(v, ber::BOOLEAN, false);
                    });
                    out.push((sync_info(&info), Vec::new()));
                    out.push((sync_id_set(last.as_slice(), true), Vec::new()));
                    deletes = true;
                }
                _ => {}
            }
        }
        let entries = out.iter().filter(|(op, _)| op[0] == SEARCH_ENTRY).count();
        if size > 0 && entries > size {
            out.truncate(size);
            out.push(done(4, Vec::new()));
            return out;
        }
        // Nothing changed: no new cookie.
        let unchanged = since == Some(log.len());
        let now = if unchanged || misread { b"" } else { now };
        out.push(if persist {
            (refreshed(now, deletes), Vec::new())
        } else if misread || unchanged && !deletes {
            done(0, sync_done_empty_cookie(deletes))
        } else {
            done(0, sync_done(now, deletes))
        });
        out
    }

    /// A search that stays open.
    struct Open {
        id: i64,
        filter: Vec<u8>,
        /// How many edits it has been told of, and who is in the content.
        told: usize,
        content: std::collections::HashSet<uuid::Uuid>,
    }

    impl Open {
        /// The edits it hasn't been told of, as messages.
        fn news(&mut self, state: &State) -> Vec<(Vec<u8>, Vec<u8>)> {
            let people = state.people.lock().unwrap();
            let log = state.log.lock().unwrap();
            let mut out = Vec::new();
            for (n, edits) in log.iter().enumerate().skip(self.told) {
                let cookie = (n + 1).to_string();
                let mut said = false;
                for (uuid, _) in edits {
                    let filter = ber::Reader::new(&self.filter).next().unwrap().unwrap();
                    let now = people
                        .iter()
                        .find(|p| uuid_of(p) == *uuid && matches(filter, p));
                    let had = match now {
                        Some(_) => !self.content.insert(*uuid),
                        None => self.content.remove(uuid),
                    };
                    let (op, state) = match now {
                        Some(p) => (entry(&p.0, &p.1), if had { 2 } else { 1 }),
                        None if had => (entry("", &[]), 3),
                        None => continue,
                    };
                    out.push((op, sync_state_at(state, *uuid, Some(&cookie))));
                    said = true;
                }
                // About no one in the content.
                if !said {
                    out.push((new_cookie(cookie.as_bytes()), Vec::new()));
                }
            }
            self.told = log.len();
            out
        }
    }

    enum Stream {
        Plain(std::net::TcpStream),
        Tls(Box<native_tls::TlsStream<std::net::TcpStream>>),
    }
    impl Stream {
        /// The next message; `None` where none begins in a moment, with a
        /// search `open`.
        fn message(&mut self, open: bool) -> Result<Option<Message>> {
            let socket = |s: &mut Self, wait| match s {
                Self::Plain(s) => s.set_read_timeout(wait),
                Self::Tls(s) => s.get_ref().set_read_timeout(wait),
            };
            if !open {
                return Message::read(self).map(Some);
            }
            socket(self, Some(std::time::Duration::from_millis(10)))?;
            let mut first = [0u8];
            let begun = self.read(&mut first);
            socket(self, None)?;
            match begun {
                Ok(0) => bail!("closed"),
                Ok(_) => Message::read(&mut first.as_slice().chain(self)).map(Some),
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => Ok(None),
                Err(e) => Err(e.into()),
            }
        }
    }
    impl Read for Stream {
        fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
            match self {
                Self::Plain(s) => s.read(b),
                Self::Tls(s) => s.read(b),
            }
        }
    }
    impl Write for Stream {
        fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
            match self {
                Self::Plain(s) => s.write(b),
                Self::Tls(s) => s.write(b),
            }
        }
        fn flush(&mut self) -> std::io::Result<()> {
            match self {
                Self::Plain(s) => s.flush(),
                Self::Tls(s) => s.flush(),
            }
        }
    }

    pub(crate) fn result(tag: u8, code: i64, message: &str) -> Vec<u8> {
        let mut out = Vec::new();
        ber::constructed(&mut out, tag, |c| {
            ber::integer(c, ber::ENUMERATED, code);
            ber::tlv(c, ber::OCTET_STRING, b"");
            ber::tlv(c, ber::OCTET_STRING, message.as_bytes());
        });
        out
    }

    fn entry(dn: &str, attributes: &[(&str, Vec<Vec<u8>>)]) -> Vec<u8> {
        let mut out = Vec::new();
        ber::constructed(&mut out, SEARCH_ENTRY, |c| {
            ber::tlv(c, ber::OCTET_STRING, dn.as_bytes());
            ber::constructed(c, ber::SEQUENCE, |list| {
                for (name, values) in attributes {
                    ber::constructed(list, ber::SEQUENCE, |a| {
                        ber::tlv(a, ber::OCTET_STRING, name.as_bytes());
                        ber::constructed(a, ber::SET, |set| {
                            for v in values {
                                ber::tlv(set, ber::OCTET_STRING, v);
                            }
                        });
                    });
                }
            });
        });
        out
    }

    fn paged(cookie: &[u8]) -> Vec<u8> {
        let mut controls = Vec::new();
        ber::constructed(&mut controls, ber::SEQUENCE, |c| {
            ber::tlv(c, ber::OCTET_STRING, PAGED_RESULTS.as_bytes());
            let mut value = Vec::new();
            ber::constructed(&mut value, ber::SEQUENCE, |v| {
                ber::integer(v, ber::INTEGER, 0);
                ber::tlv(v, ber::OCTET_STRING, cookie);
            });
            ber::tlv(c, ber::OCTET_STRING, &value);
        });
        controls
    }

    /// Whether `person` matches `filter` (BER), as a server would decide,
    /// ignoring case.
    fn matches(filter: ber::Element<'_>, person: &Person) -> bool {
        let values = |name: &[u8]| -> Vec<String> {
            let name = String::from_utf8_lossy(name);
            person
                .1
                .iter()
                .filter(|(n, _)| n.eq_ignore_ascii_case(&name))
                .flat_map(|(_, v)| v.iter().map(|v| String::from_utf8_lossy(v).to_lowercase()))
                .collect()
        };
        let mut r = filter.children();
        match filter.tag {
            0xa0 => {
                let mut all = true;
                while let Ok(Some(f)) = r.next() {
                    all &= matches(f, person);
                }
                all
            }
            0xa1 => {
                let mut any = false;
                while let Ok(Some(f)) = r.next() {
                    any |= matches(f, person);
                }
                any
            }
            0xa2 => r.next().ok().flatten().is_some_and(|f| !matches(f, person)),
            0x87 => !values(filter.body).is_empty(),
            0xa3 | 0xa8 => {
                let name = r.next().unwrap().unwrap();
                let want = r.next().unwrap().unwrap().text().to_lowercase();
                values(name.body).contains(&want)
            }
            0xa4 => {
                let name = r.next().unwrap().unwrap();
                let parts = r.next().unwrap().unwrap();
                values(name.body).iter().any(|v| {
                    let mut p = parts.children();
                    let mut at = 0;
                    while let Ok(Some(part)) = p.next() {
                        let s = part.text().to_lowercase();
                        match part.tag {
                            0x80 if !v.starts_with(&s) => return false,
                            0x80 => at = s.len(),
                            0x81 => match v[at..].find(&s) {
                                Some(i) => at += i + s.len(),
                                None => return false,
                            },
                            _ if !v[at..].ends_with(&s) => return false,
                            _ => {}
                        }
                    }
                    true
                })
            }
            _ => false,
        }
    }

    fn serve(socket: std::net::TcpStream, state: &State, seen: &Mutex<Seen>) -> Result<()> {
        let State { anonymous, tls, .. } = state;
        socket.set_nodelay(true)?;
        let mut stream = match tls {
            Protection::Implicit(acceptor) => Stream::Tls(Box::new(acceptor.accept(socket)?)),
            _ => Stream::Plain(socket),
        };
        let mut bound = *anonymous;
        // How far a SASL GSSAPI bind has come (see `FakeKerberos`).
        let mut sasl_step = 0;
        let mut open: Option<Open> = None;
        seen.lock().unwrap().connections += 1;
        loop {
            let m = match stream.message(open.is_some()) {
                Ok(m) => m,
                Err(_) => return Ok(()),
            };
            let traits = state.traits.lock().unwrap().clone();
            if let Some(search) = &mut open {
                let id = search.id;
                match &traits.persisting {
                    Persisting::Silent => continue,
                    Persisting::HangsUp => return Ok(()),
                    Persisting::Ends(code, cookie) => {
                        let named = cookie.map(|c| sync_done(c.as_bytes(), false));
                        let done = result(SEARCH_DONE, *code, "ended");
                        send(&mut stream, id, &done, &named.unwrap_or_default())?;
                        open = None;
                    }
                    Persisting::Sends(messages) => {
                        state.traits.lock().unwrap().persisting = Persisting::Works;
                        for (op, controls) in messages {
                            send(&mut stream, id, op, controls)?;
                        }
                    }
                    Persisting::Works | Persisting::Fails(_) => {
                        for (op, controls) in search.news(state) {
                            send(&mut stream, id, &op, &controls)?;
                        }
                    }
                }
            }
            let Some(m) = m else { continue };
            let (people, log) = {
                let people = state.people.lock().unwrap();
                (people.clone(), state.log.lock().unwrap().clone())
            };
            let mut out = Vec::new();
            let mut r = ber::Reader::new(&m.body);
            match m.op {
                UNBIND_REQUEST => {
                    seen.lock().unwrap().unbinds += 1;
                    return Ok(());
                }
                ABANDON_REQUEST => {
                    seen.lock().unwrap().abandons += 1;
                    open = None;
                }
                EXTENDED_REQUEST => {
                    let name = r.expect(0x80)?.text();
                    match tls {
                        Protection::StartTls(acceptor) if name == START_TLS => {
                            seen.lock().unwrap().start_tls += 1;
                            send(&mut stream, m.id, &result(EXTENDED_RESPONSE, 0, ""), &[])?;
                            let Stream::Plain(plain) = stream else {
                                bail!("StartTLS twice")
                            };
                            stream = Stream::Tls(Box::new(acceptor.accept(plain)?));
                            continue;
                        }
                        _ if name == whoami::WHO_AM_I => {
                            ensure!(r.next()?.is_none(), "a value was sent");
                            seen.lock().unwrap().who_am_i += 1;
                            out.push(match traits.identity {
                                Identity::Says(who) => extended(0, "", Some(&who)),
                                Identity::Nothing => extended(0, "", None),
                                Identity::Fails(code) => extended(code, "no", None),
                                Identity::HangsUp => return Ok(()),
                                Identity::Unknown => extended(2, "unsupported", None),
                            });
                        }
                        _ if name == password::PASSWORD_MODIFY => {
                            let value = r.expect(REQUEST_VALUE)?;
                            let mut f = ber::Reader::new(value.body)
                                .expect(ber::SEQUENCE)?
                                .children();
                            let user = f.optional(0x80)?.map(|u| u.text());
                            let old = f.optional(0x81)?.map(|p| p.text()).unwrap_or_default();
                            let new = f.optional(0x82)?.map(|p| p.text()).unwrap_or_default();
                            seen.lock().unwrap().password_changes.push((
                                user,
                                old.clone(),
                                new.clone(),
                            ));
                            let mut now = state.password.lock().unwrap();
                            if !bound {
                                out.push(extended(50, "bind first", None));
                            } else if old != *now {
                                out.push(extended(53, "unwilling to verify old password", None));
                            } else {
                                match traits.passwords {
                                    PasswordChange::Works | PasswordChange::Expired => {
                                        *now = new;
                                        out.push(extended(0, "", None));
                                    }
                                    PasswordChange::Refused(code, why) => {
                                        out.push(extended(code, why, None));
                                    }
                                    PasswordChange::Generates(made) => {
                                        *now = made.to_owned();
                                        let mut v = Vec::new();
                                        ber::constructed(&mut v, ber::SEQUENCE, |s| {
                                            ber::tlv(s, 0x80, made.as_bytes());
                                        });
                                        out.push(extended(0, "", Some(&v)));
                                    }
                                    PasswordChange::Garbled => {
                                        *now = new;
                                        out.push(extended(0, "", Some(b"\x30\x20oops")));
                                    }
                                    PasswordChange::HangsUp { changed } => {
                                        if changed {
                                            *now = new;
                                        }
                                        return Ok(());
                                    }
                                    PasswordChange::Unknown => {
                                        out.push(extended(2, "unsupported", None));
                                    }
                                }
                            }
                        }
                        _ => send(
                            &mut stream,
                            m.id,
                            &result(EXTENDED_RESPONSE, 2, "unsupported extended operation"),
                            &[],
                        )?,
                    }
                }
                BIND_REQUEST => {
                    let _version = r.expect(ber::INTEGER)?;
                    let dn = r.expect(ber::OCTET_STRING)?.text();
                    if let Some(sasl) = r.optional(SASL_CREDENTIALS)? {
                        let mut c = sasl.children();
                        ensure!(c.expect(ber::OCTET_STRING)?.text() == "GSSAPI");
                        let token = c
                            .optional(ber::OCTET_STRING)?
                            .map(|t| t.body.to_vec())
                            .unwrap_or_default();
                        seen.lock().unwrap().sasl.push(token.clone());
                        // The context ("t1" → "s1"), an empty answer, the
                        // wrapped offer and the wrapped choice; or, for
                        // "early", success without the server proving itself.
                        let (code, creds): (i64, Option<Vec<u8>>) = match (sasl_step, &token[..]) {
                            (0, b"early") => (0, None),
                            (0, b"t1") => (14, Some(b"s1".to_vec())),
                            (1, b"") => (14, Some(b"W:\x01\x00\x10\x00".to_vec())),
                            (2, t) if t.starts_with(b"W:\x01") => {
                                bound = true;
                                (0, None)
                            }
                            _ => (49, None),
                        };
                        sasl_step += 1;
                        let mut op = result(BIND_RESPONSE, code, "");
                        // The answer's own content, with serverSaslCreds after it.
                        if let Some(creds) = creds {
                            let mut body =
                                ber::Reader::new(&op).expect(BIND_RESPONSE)?.body.to_vec();
                            ber::tlv(&mut body, SERVER_SASL_CREDS, &creds);
                            op.clear();
                            ber::tlv(&mut op, BIND_RESPONSE, &body);
                        }
                        send(&mut stream, m.id, &op, &[])?;
                        continue;
                    }
                    let pw = r.expect(0x80)?.text();
                    seen.lock().unwrap().binds.push((dn.clone(), pw.clone()));
                    let ok = dn == READER && pw == *state.password.lock().unwrap();
                    bound = ok;
                    let code = if ok { 0 } else { 49 };
                    send(
                        &mut stream,
                        m.id,
                        &result(BIND_RESPONSE, code, "80090308: LdapErr"),
                        &[],
                    )?;
                }
                SEARCH_REQUEST => {
                    let base = r.expect(ber::OCTET_STRING)?.text();
                    let scope = r.expect(ber::ENUMERATED)?.integer()?;
                    let _deref = r.expect(ber::ENUMERATED)?;
                    let size = r.expect(ber::INTEGER)?.integer()? as usize;
                    let _time = r.expect(ber::INTEGER)?;
                    let _types = r.expect(ber::BOOLEAN)?;
                    let filter = r.next()?.unwrap();
                    seen.lock().unwrap().searches.push((base.clone(), scope, {
                        let mut f = Vec::new();
                        ber::tlv(&mut f, filter.tag, filter.body);
                        f
                    }));
                    let page = m
                        .controls
                        .iter()
                        .find(|(k, _)| k == PAGED_RESULTS)
                        .map(|(_, v)| {
                            let mut r = ber::Reader::new(v);
                            let seq = r.expect(ber::SEQUENCE).unwrap();
                            let mut s = seq.children();
                            let n = s.expect(ber::INTEGER).unwrap().integer().unwrap();
                            let cookie = s.expect(ber::OCTET_STRING).unwrap().body.to_vec();
                            (n as usize, cookie)
                        });
                    let value_of = |oid: &str| {
                        m.controls
                            .iter()
                            .find(|(k, _)| k == oid)
                            .map(|(_, v)| ber::Reader::new(v).expect(ber::SEQUENCE).unwrap())
                    };
                    // The rule named, where sorting is asked for.
                    let sort = value_of(sort::REQUEST).map(|list| {
                        let mut key = list.children().next().unwrap().unwrap().children();
                        assert_eq!(key.expect(ber::OCTET_STRING).unwrap().text(), "cn");
                        key.optional(0x80).unwrap().map(|rule| rule.text())
                    });
                    seen.lock().unwrap().sorts.extend(sort.clone());
                    let mut persist = false;
                    let sync = value_of(sync::REQUEST).map(|v| {
                        let mut v = v.children();
                        let mode = v.expect(ber::ENUMERATED).unwrap().integer().unwrap();
                        assert!(mode == 1 || mode == 3);
                        persist = mode == 3;
                        v.optional(ber::OCTET_STRING).unwrap().map(|c| c.text())
                    });
                    seen.lock().unwrap().persists += usize::from(persist);
                    seen.lock().unwrap().syncs.extend(sync.clone());
                    if matches!(traits.passwords, PasswordChange::Expired) {
                        out.push(result(SEARCH_DONE, 50, "change your password"));
                    } else if base.is_empty() && scope == 0 {
                        let mut controls = Vec::new();
                        let mut extensions = Vec::new();
                        // As many others first as big servers list.
                        for i in 0..60 {
                            controls.push(format!("1.2.3.{i}"));
                            extensions.push(format!("1.2.4.{i}"));
                        }
                        if traits.sorting != Sorting::Unknown {
                            controls.push(sort::REQUEST.into());
                        }
                        if !matches!(traits.syncing, Syncing::Unknown) {
                            controls.push(sync::REQUEST.into());
                        }
                        if !matches!(traits.identity, Identity::Unknown) {
                            extensions.push(whoami::WHO_AM_I.into());
                        }
                        if !matches!(traits.passwords, PasswordChange::Unknown) {
                            extensions.push(password::PASSWORD_MODIFY.into());
                        }
                        let bytes = |list: Vec<String>| {
                            list.into_iter().map(String::into_bytes).collect::<Vec<_>>()
                        };
                        let mut root = vec![
                            ("namingContexts", vec![BASE.as_bytes().to_vec()]),
                            ("supportedLDAPVersion", vec![b"3".to_vec()]),
                            ("supportedExtension", bytes(extensions)),
                        ];
                        // Told apart from one that lists what it has: this
                        // says nothing of controls, as some servers do.
                        if traits.sorting != Sorting::Unknown
                            || !matches!(traits.syncing, Syncing::Unknown)
                        {
                            root.push(("supportedControl", bytes(controls)));
                        }
                        if traits.active_directory {
                            root.push((
                                "supportedCapabilities",
                                vec![b"1.2.840.113556.1.4.800".to_vec()],
                            ));
                        }
                        out.push(entry("", &root));
                        out.push(result(SEARCH_DONE, 0, ""));
                    } else if !bound {
                        out.push(result(SEARCH_DONE, 50, "bind first"));
                    } else if !base.eq_ignore_ascii_case(BASE) {
                        out.push(result(SEARCH_DONE, 32, "no such object"));
                    } else if scope == 0 {
                        out.push(entry(BASE, &[]));
                        out.push(result(SEARCH_DONE, 0, ""));
                    } else {
                        let mut found: Vec<&Person> =
                            people.iter().filter(|p| matches(filter, p)).collect();
                        if let Some(cookie) = &sync {
                            if matches!(traits.syncing, Syncing::HangsUp) {
                                let p = found[0];
                                let state = sync_state(1, uuid_of(p));
                                send(&mut stream, m.id, &entry(&p.0, &p.1), &state)?;
                                return Ok(());
                            }
                            match traits.persisting {
                                Persisting::Fails(code) if persist => {
                                    send(&mut stream, m.id, &result(SEARCH_DONE, code, ""), &[])?;
                                    continue;
                                }
                                Persisting::HangsUp if persist => return Ok(()),
                                _ => {}
                            }
                            let answer = synchronized(
                                &traits.syncing,
                                &found,
                                &log,
                                cookie.as_deref(),
                                size,
                                persist,
                            );
                            for (op, controls) in &answer {
                                send(&mut stream, m.id, op, controls)?;
                            }
                            if persist && answer.last().is_some_and(|(op, _)| op[0] != SEARCH_DONE)
                            {
                                let mut wanted = Vec::new();
                                ber::tlv(&mut wanted, filter.tag, filter.body);
                                open = Some(Open {
                                    id: m.id,
                                    filter: wanted,
                                    told: log.len(),
                                    content: found.iter().map(|p| uuid_of(p)).collect(),
                                });
                            }
                            continue;
                        }
                        // What's said of sorting, with each page.
                        let mut sorted = Vec::new();
                        if let Some(rule) = &sort {
                            let mut said = None;
                            match traits.sorting {
                                Sorting::Unknown => {}
                                Sorting::OwnRules if rule.is_some() => said = Some(18),
                                Sorting::Works | Sorting::OwnRules => said = Some(0),
                                Sorting::Fails(code) | Sorting::Exhausts(code) => {
                                    send(&mut stream, m.id, &result(SEARCH_DONE, code, ""), &[])?;
                                    continue;
                                }
                                Sorting::HangsUp => return Ok(()),
                            }
                            if said == Some(0) {
                                found.sort_by_key(|p| p.1[1].1[0].to_ascii_lowercase());
                            }
                            if let Some(code) = said {
                                sorted = response_control("1.2.840.113556.1.4.474", |v| {
                                    ber::integer(v, ber::ENUMERATED, code);
                                });
                            }
                        }
                        // A reference to another server, not to be followed.
                        let mut reference = Vec::new();
                        ber::constructed(&mut reference, SEARCH_REFERENCE, |c| {
                            ber::tlv(c, ber::OCTET_STRING, b"ldap://elsewhere.example/dc=x");
                        });
                        out.push(reference);
                        match page {
                            Some((n, cookie)) => {
                                seen.lock().unwrap().cookies.push(cookie.clone());
                                let from: usize =
                                    String::from_utf8_lossy(&cookie).parse().unwrap_or(0);
                                let to = (from + n).min(found.len());
                                for p in &found[from..to] {
                                    out.push(entry(&p.0, &p.1));
                                }
                                let next = if to < found.len() {
                                    to.to_string().into_bytes()
                                } else {
                                    Vec::new()
                                };
                                for message in out.drain(..) {
                                    send(&mut stream, m.id, &message, &[])?;
                                }
                                let controls = [sorted, paged(&next)].concat();
                                send(&mut stream, m.id, &result(SEARCH_DONE, 0, ""), &controls)?;
                                continue;
                            }
                            None => {
                                let limit = if size == 0 { usize::MAX } else { size };
                                let limit = limit.min(traits.most.unwrap_or(usize::MAX));
                                for p in found.iter().take(limit) {
                                    out.push(entry(&p.0, &p.1));
                                }
                                let code = if found.len() > limit { 4 } else { 0 };
                                for message in out.drain(..) {
                                    send(&mut stream, m.id, &message, &[])?;
                                }
                                send(&mut stream, m.id, &result(SEARCH_DONE, code, ""), &sorted)?;
                                continue;
                            }
                        }
                    }
                }
                _ => bail!("unexpected operation {:#x}", m.op),
            }
            for message in out {
                send(&mut stream, m.id, &message, &[])?;
            }
        }
    }
}

use fake::{BASE, Protection, READER, person, start};

fn tls() -> crate::sync::trust::Tls {
    crate::sync::trust::Tls::new(native_tls::TlsConnector::new().unwrap())
}

/// The directory's people, read from nothing.
fn people(
    url: &str,
    dir: &Directory,
    login: &Login<'_>,
    tls: &crate::sync::trust::Tls,
) -> Result<Vec<Card>> {
    Ok(refresh(url, dir, login, tls, &[], &State::default())?.cards)
}

fn login(user: &'static str, password: &'static str) -> Login<'static> {
    Login {
        user,
        password,
        kerberos: false,
        external: false,
    }
}

/// A Kerberos context as the fake directory expects it: `first`, then
/// established on the server's "s1"; wrapping is a `W:` prefix.
pub(crate) struct FakeKerberos(pub(crate) &'static [u8]);
impl crate::sync::gss::Context for FakeKerberos {
    fn step(&mut self, input: &[u8]) -> Result<(Vec<u8>, bool)> {
        match input {
            b"" => Ok((self.0.to_vec(), false)),
            b"s1" => Ok((Vec::new(), true)),
            _ => bail!("unexpected token"),
        }
    }
    fn unwrap(&mut self, message: &[u8]) -> Result<Vec<u8>> {
        Ok(message.strip_prefix(b"W:").context("not wrapped")?.to_vec())
    }
    fn wrap(&mut self, message: &[u8]) -> Result<Vec<u8>> {
        Ok([b"W:".as_slice(), message].concat())
    }
}

#[test]
fn kerberos_binds_with_sasl_gssapi_and_the_server_must_prove_itself() {
    let f = start(
        Protection::None,
        vec![person("Ana Silva", "ana@example.org")],
        "pw",
        false,
    );
    let target = url::parse(&format!("ldap://127.0.0.1:{}", f.port)).unwrap();
    let mut session = Session::open(&target, &tls()).unwrap();
    session
        .bind_kerberos(Some(Box::new(FakeKerberos(b"t1"))))
        .unwrap();
    // Signed in: the directory's people can be read.
    let filter = filter::encode("(mail=*)").unwrap();
    let (found, _) = session
        .search(&Query {
            base: BASE,
            scope: Scope::Sub,
            filter: &filter,
            attributes: ATTRIBUTES,
            limit: 10,
            page: 0,
            seconds: TIME_LIMIT,
            values: MAX_VALUES,
        })
        .unwrap();
    assert_eq!(found.len(), 1);
    session.close();
    {
        let seen = f.seen.lock().unwrap();
        // No password and no DN went anywhere; no security layer was chosen.
        assert!(seen.binds.is_empty());
        assert_eq!(seen.sasl[..2], [b"t1".to_vec(), Vec::new()]);
        assert_eq!(seen.sasl[2], b"W:\x01\x00\x00\x00");
    }
    // Plain to this computer: nothing to bind the ticket to.
    let session = Session::open(&target, &tls()).unwrap();
    assert!(session.binding.is_empty());
    // A server saying yes before proving it's the service is refused.
    let mut session = Session::open(&target, &tls()).unwrap();
    let early = session.bind_kerberos(Some(Box::new(FakeKerberos(b"early"))));
    assert!(early.is_err());
}

#[test]
fn directories_without_a_host_are_found_in_dns_within_their_domain() {
    let target = url::parse("ldap:///ou=People,dc=Corp,dc=example").unwrap();
    let asked = std::cell::RefCell::new(Vec::new());
    let srv = |name: &str| -> Result<Vec<(String, u16)>> {
        asked.borrow_mut().push(name.to_owned());
        Ok(vec![
            ("dc2.corp.example".into(), 389),
            ("evil.example.net".into(), 389),
            ("dc1.corp.example".into(), 3268),
            ("dc2.corp.example".into(), 389),
            ("notcorp.example".into(), 389),
        ])
    };
    let found = discover(&target, "", srv).unwrap();
    assert_eq!(asked.borrow().as_slice(), ["_ldap._tcp.corp.example"]);
    let hosts: Vec<(&str, u16)> = found.iter().map(|t| (t.host.as_str(), t.port)).collect();
    assert_eq!(
        hosts,
        [("dc2.corp.example", 389), ("dc1.corp.example", 3268)]
    );
    assert!(found.iter().all(|t| t.security == Security::StartTls));
    assert_eq!(found[0].base, "ou=People,dc=Corp,dc=example");
    // LDAPS: the records' hosts, on LDAPS's port.
    let ldaps = url::parse("ldaps:///dc=corp,dc=example").unwrap();
    let found = discover(&ldaps, "", srv).unwrap();
    assert!(
        found
            .iter()
            .all(|t| t.port == 636 && t.security == Security::Tls)
    );
    // No records, or DNS failing: the domain's own name (Active Directory's
    // domain controllers answer to it), here from the sign-in name.
    let bare = url::parse("ldaps://").unwrap();
    let found = discover(&bare, "ana@AD.Example.org", |_| Ok(vec![])).unwrap();
    assert_eq!(
        (found[0].host.as_str(), found[0].port),
        ("ad.example.org", 636)
    );
    let found = discover(&bare, "ana@ad.example.org", |_| bail!("no DNS")).unwrap();
    assert_eq!(found.len(), 1);
    // Nothing to go by.
    assert!(discover(&bare, "cn=ana", |_| Ok(vec![])).is_err());
    assert!(discover(&url::parse("ldap:///o=x").unwrap(), "", |_| Ok(vec![])).is_err());
    // A host given is used as given, DNS not asked.
    let named = url::parse("ldap://ldap.example.com").unwrap();
    assert_eq!(
        discover(&named, "", |_| bail!("not asked")).unwrap(),
        [named]
    );
    assert_eq!(dn_domain("cn=x,dc=a,dc=b"), Some("a.b".into()));
    assert_eq!(dn_domain("dc=a"), None);
    assert_eq!(dn_domain("dc=a b,dc=c"), None);
}

#[test]
fn a_directory_found_in_dns_is_tried_server_by_server() {
    let f = start(
        Protection::None,
        vec![person("Ana Silva", "ana@example.org")],
        "pw",
        false,
    );
    // The first server doesn't answer; the second does.
    let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let dead = closed.local_addr().unwrap().port();
    drop(closed);
    let targets: Vec<Target> = [dead, f.port]
        .into_iter()
        .map(|port| Target {
            host: "127.0.0.1".into(),
            port,
            security: Security::Plain,
            base: String::new(),
            scope: None,
            filter: String::new(),
        })
        .collect();
    let mut session = Session::open_any(&targets, &tls()).unwrap();
    session.bind(READER, "pw").unwrap();
    assert!(Session::open_any(&targets[..1], &tls()).is_err());
    assert!(Session::open_any(&[], &tls()).is_err());
}

#[test]
fn connecting_signs_in_finds_the_base_and_refuses_bad_passwords() {
    let f = start(
        Protection::None,
        vec![person("Ana Silva", "ana@example.org")],
        "pw",
        false,
    );
    let url = format!("ldap://127.0.0.1:{}", f.port);
    let dir = connect(&url, &login(READER, "pw"), &tls()).unwrap();
    assert_eq!(dir.base, BASE);
    assert_eq!(dir.scope, Scope::Sub);
    assert_eq!(dir.offline, DEFAULT_OFFLINE);
    // The fixture's thread notes the unbind after `connect` has returned:
    // waited for (under load it came after the check).
    let waiting = web_time::Instant::now();
    while f.seen.lock().unwrap().unbinds == 0
        && waiting.elapsed() < std::time::Duration::from_secs(5)
    {
        crate::sys::thread::sleep(std::time::Duration::from_millis(5));
    }
    {
        let seen = f.seen.lock().unwrap();
        assert_eq!(seen.binds, [(READER.to_owned(), "pw".to_owned())]);
        // The root DSE, then the base itself.
        assert_eq!(seen.searches[0].0, "");
        assert_eq!((seen.searches[1].0.as_str(), seen.searches[1].1), (BASE, 0));
        assert_eq!(seen.unbinds, 1);
        assert_eq!(seen.start_tls, 0);
    }
    let wrong = connect(&url, &login(READER, "nope"), &tls()).unwrap_err();
    assert_eq!(
        wrong.to_string(),
        t!("sync-ldap-the-directory-didnt-accept-the-user")
    );
    // A base the URL names, which isn't there.
    let missing = connect(&format!("{url}/dc=other"), &login(READER, "pw"), &tls()).unwrap_err();
    assert!(missing.to_string().contains("dc=other"), "{missing}");
    // The URL's scope and filter are kept.
    let dir = connect(
        &format!("{url}/{BASE}?mail?one?(objectClass=inetOrgPerson)"),
        &login(READER, "pw"),
        &tls(),
    )
    .unwrap();
    assert_eq!(dir.scope, Scope::One);
    assert_eq!(dir.filter, "(objectClass=inetOrgPerson)");
    // A filter that doesn't read is refused before connecting.
    assert!(
        connect(
            &format!("{url}/{BASE}???(cn=a"),
            &login(READER, "pw"),
            &tls()
        )
        .is_err()
    );
}

#[test]
fn a_dn_without_a_password_is_refused_before_it_is_sent() {
    let f = start(Protection::None, vec![], "pw", true);
    let url = format!("ldap://127.0.0.1:{}", f.port);
    assert!(connect(&url, &login(READER, ""), &tls()).is_err());
    assert!(f.seen.lock().unwrap().binds.is_empty());
    // Anonymous: no bind at all.
    let dir = connect(&url, &login("", ""), &tls()).unwrap();
    assert_eq!(dir.base, BASE);
    assert!(f.seen.lock().unwrap().binds.is_empty());
}

#[test]
fn people_are_read_a_page_at_a_time_up_to_the_limit() {
    let everyone: Vec<_> = (0..600)
        .map(|i| person(&format!("Person {i:03}"), &format!("p{i}@example.org")))
        .collect();
    let f = start(Protection::None, everyone, "pw", false);
    let url = format!("ldap://127.0.0.1:{}", f.port);
    let mut dir = connect(&url, &login(READER, "pw"), &tls()).unwrap();
    let cards = people(&url, &dir, &login(READER, "pw"), &tls()).unwrap();
    assert_eq!(cards.len(), 600);
    {
        let seen = f.seen.lock().unwrap();
        // Three pages, each asking with the cookie the last gave.
        assert_eq!(
            seen.cookies,
            [b"".to_vec(), b"250".to_vec(), b"500".to_vec()]
        );
    }
    let ana = &cards[0];
    assert_eq!(ana.name, "Person 000");
    assert_eq!(ana.emails, ["p0@example.org"]);
    assert!(ana.href.starts_with("ldap:uid=person.000,") && ana.uid.starts_with("ldap-"));
    // A smaller limit stops early.
    dir.offline = 300;
    let cards = people(&url, &dir, &login(READER, "pw"), &tls()).unwrap();
    assert_eq!(cards.len(), 300);
    // A search past its size limit keeps what came.
    let some = search(&url, &dir, &login(READER, "pw"), &tls(), "person", 2).unwrap();
    assert_eq!(some.len(), 2);
    // Search only.
    dir.offline = 0;
    assert!(
        people(&url, &dir, &login(READER, "pw"), &tls())
            .unwrap()
            .is_empty()
    );
}

#[test]
fn searching_matches_each_word_and_escapes_what_was_typed() {
    let mut cy = person("Cy Twombly", "cy@example.org");
    cy.1.push((
        "jpegPhoto;binary",
        vec![vec![0xff, 0xd8, 0xff, 0xe0, 1, 2, 3]],
    ));
    cy.1.push((
        "proxyAddresses",
        vec![
            b"smtp:cy.alias@example.org".to_vec(),
            b"SMTP:Cy.Twombly@example.org".to_vec(),
            b"X500:/o=Org".to_vec(),
        ],
    ));
    cy.1.push((
        "postalAddress",
        vec![b"1 Main St$Springfield\\24$USA".to_vec()],
    ));
    cy.1.push(("labeledURI", vec![b"https://cy.example Home page".to_vec()]));
    let f = start(
        Protection::None,
        vec![
            person("Ana Silva", "ana@example.org"),
            person("Bo Ek", "bo@example.org"),
            cy,
        ],
        "pw",
        false,
    );
    let url = format!("ldap://127.0.0.1:{}", f.port);
    let dir = connect(&url, &login(READER, "pw"), &tls()).unwrap();
    let found = search(&url, &dir, &login(READER, "pw"), &tls(), "cy", 50).unwrap();
    assert_eq!(found.len(), 1);
    let cy = &found[0];
    assert_eq!(cy.name, "Cy Twombly");
    assert_eq!(
        cy.emails,
        [
            "cy@example.org",
            "Cy.Twombly@example.org",
            "cy.alias@example.org"
        ]
    );
    assert!(cy.photo.starts_with("data:image/jpeg;base64,"));
    assert_eq!(cy.addresses, ["1 Main St, Springfield$, USA"]);
    assert_eq!(cy.urls, ["https://cy.example"]);
    // Every word must match.
    assert_eq!(
        search(&url, &dir, &login(READER, "pw"), &tls(), "ana silva", 50)
            .unwrap()
            .len(),
        1
    );
    assert!(
        search(&url, &dir, &login(READER, "pw"), &tls(), "ana ek", 50)
            .unwrap()
            .is_empty()
    );
    // What's typed is matched as typed, not read as filter syntax.
    assert!(
        search(&url, &dir, &login(READER, "pw"), &tls(), "*", 50)
            .unwrap()
            .is_empty()
    );
    assert!(
        search(&url, &dir, &login(READER, "pw"), &tls(), "*)(mail=*", 50)
            .unwrap()
            .is_empty()
    );
    let last = f.seen.lock().unwrap().searches.last().unwrap().2.clone();
    assert!(last.windows(9).any(|w| w == b"*)(mail=*"));
    assert!(search(&url, &dir, &login(READER, "pw"), &tls(), "  ", 50).is_err());
}

#[test]
fn a_server_that_hangs_up_says_why() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    crate::sys::thread::spawn(move || {
        let (mut s, _) = listener.accept().unwrap();
        let _ = Message::read(&mut s);
        let mut op = Vec::new();
        ber::constructed(&mut op, EXTENDED_RESPONSE, |c| {
            ber::integer(c, ber::ENUMERATED, 52);
            ber::tlv(c, ber::OCTET_STRING, b"");
            ber::tlv(c, ber::OCTET_STRING, b"shutting\x07 down");
            ber::tlv(c, 0x8a, b"1.3.6.1.4.1.1466.20036");
        });
        send(&mut s, 0, &op, &[]).unwrap();
    });
    let e = connect(
        &format!("ldap://127.0.0.1:{port}"),
        &login(READER, "pw"),
        &tls(),
    )
    .unwrap_err();
    assert!(e.to_string().contains("shutting  down"), "{e}");
}

#[test]
fn a_server_paging_forever_is_stopped() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let pages = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let counted = pages.clone();
    crate::sys::thread::spawn(move || {
        let (mut s, _) = listener.accept().unwrap();
        while let Ok(m) = Message::read(&mut s) {
            if m.op != SEARCH_REQUEST {
                break;
            }
            counted.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            let mut controls = Vec::new();
            ber::constructed(&mut controls, ber::SEQUENCE, |c| {
                ber::tlv(c, ber::OCTET_STRING, PAGED_RESULTS.as_bytes());
                ber::tlv(c, ber::OCTET_STRING, &[0x30, 0x06, 2, 1, 0, 4, 1, b'x']);
            });
            send(&mut s, m.id, &fake::result(SEARCH_DONE, 0, ""), &controls).unwrap();
        }
    });
    let target = url::parse(&format!("ldap://127.0.0.1:{port}")).unwrap();
    let mut session = Session::open(&target, &tls()).unwrap();
    let filter = filter::encode("(mail=*)").unwrap();
    let (found, more) = session
        .search(&Query {
            base: BASE,
            scope: Scope::Sub,
            filter: &filter,
            attributes: ATTRIBUTES,
            limit: 500,
            page: 250,
            seconds: TIME_LIMIT,
            values: MAX_VALUES,
        })
        .unwrap();
    assert!(found.is_empty() && more);
    assert_eq!(pages.load(std::sync::atomic::Ordering::SeqCst), 6);
    assert_eq!(shown("a\u{202e}b\nc"), "a b c");
}

#[test]
fn entries_become_cards() {
    let entry = Entry {
        dn: "CN=Dee Jones,OU=Staff,DC=corp,DC=example".into(),
        attributes: vec![
            ("givenName".into(), vec![b"Dee".to_vec()]),
            ("sn".into(), vec![b"Jones".to_vec()]),
            (
                "MAIL".into(),
                vec![b"dee@corp.example".to_vec(), b"not an address".to_vec()],
            ),
            ("telephoneNumber".into(), vec![b"+1 555 0100".to_vec()]),
            (
                "mobile".into(),
                vec![b"+1 555 0100".to_vec(), b"+1 555 0199".to_vec()],
            ),
            ("company".into(), vec![b"Corp".to_vec()]),
            ("title".into(), vec![b"Engineer".to_vec()]),
            ("street".into(), vec![b"2 Side St".to_vec()]),
            ("l".into(), vec![b"Austin".to_vec()]),
            ("st".into(), vec![b"TX".to_vec()]),
            ("postalCode".into(), vec![b"78701".to_vec()]),
            ("wWWHomePage".into(), vec![b"javascript:alert(1)".to_vec()]),
            (
                "thumbnailPhoto".into(),
                vec![b"\x89PNG\r\n\x1a\nrest".to_vec()],
            ),
        ],
    };
    let c = card(&entry, false).unwrap();
    assert_eq!(c.name, "Dee Jones");
    assert_eq!(c.emails, ["dee@corp.example"]);
    assert_eq!(c.phones, ["+1 555 0100", "+1 555 0199"]);
    assert_eq!((c.org.as_str(), c.title.as_str()), ("Corp", "Engineer"));
    assert_eq!(c.addresses, ["2 Side St, Austin, TX 78701"]);
    assert!(c.urls.is_empty() && c.photo.is_empty());
    assert!(
        card(&entry, true)
            .unwrap()
            .photo
            .starts_with("data:image/png;base64,")
    );
    // The same entry, its DN in another case: the same card.
    let mut again = entry.clone();
    again.dn = again.dn.to_lowercase();
    assert_eq!(card(&again, false).unwrap().uid, c.uid);
    // No way to reach them: not a card.
    let nobody = Entry {
        dn: "cn=x".into(),
        attributes: vec![("cn".into(), vec![b"X".to_vec()])],
    };
    assert!(card(&nobody, false).is_none());
    for bad in ["a@", "@b", "a b@c", "a@b@c", "<a@b>", "a,b@c"] {
        assert!(!plausible_email(bad), "{bad}");
    }
    assert!(plausible_email("a.b+c@d.example"));
    assert_eq!(postal(r"a$b\5Cc$ $d"), r"a, b\c, d");
}

#[test]
fn malformed_answers_are_refused() {
    // An entry whose attribute list isn't a sequence.
    let mut body = Vec::new();
    ber::tlv(&mut body, ber::OCTET_STRING, b"cn=x");
    ber::tlv(&mut body, ber::OCTET_STRING, b"oops");
    assert!(Entry::read(&body).is_err());
    // Values beyond the limits are dropped, not kept.
    let mut body = Vec::new();
    ber::tlv(&mut body, ber::OCTET_STRING, b"cn=x");
    ber::constructed(&mut body, ber::SEQUENCE, |l| {
        ber::constructed(l, ber::SEQUENCE, |a| {
            ber::tlv(a, ber::OCTET_STRING, b"mail");
            ber::constructed(a, ber::SET, |s| {
                for i in 0..100 {
                    ber::tlv(s, ber::OCTET_STRING, format!("m{i}@x.example").as_bytes());
                }
            });
        });
    });
    let e = Entry::read(&body).unwrap();
    assert_eq!(e.values("mail").count(), MAX_VALUES);
    assert!(paged_cookie(&[0x30, 0x03, 0x02, 0x01, 0x00]).is_err());
}

/// Kerberos end to end: a throwaway realm (MIT krb5kdc, `ldap/localhost`
/// in its keytab) and a directory over LDAPS that accepts the ticket
/// through the real GSS-API, requiring it bound to its own certificate.
/// Opt-in: `cargo test -- --ignored kerberos`.
#[cfg(all(unix, not(any(target_os = "android", target_os = "ios"))))]
#[test]
#[ignore = "starts a Kerberos KDC; needs MIT krb5's server tools"]
fn kerberos_signs_in_to_a_directory_bound_to_its_tls_channel() -> Result<()> {
    use crate::sync::gss::imp::acceptor::Acceptor;
    let _realm = crate::sync::gss::tests::realm()?;
    let (cert, acceptor) = crate::manage::backend::protocol_tests_tls()?;
    let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let server = crate::sys::thread::spawn(move || -> Result<bool> {
        let (socket, _) = listener.accept()?;
        let mut tls = acceptor.accept(socket)?;
        let mut kerberos = Acceptor::new()?;
        kerberos.bindings = Some(
            [
                b"tls-server-end-point:".as_slice(),
                crate::sync::sasl::binding(&tls).end_point(),
            ]
            .concat(),
        );
        // RFC 4752 from the server's side: the context, then the offer (no
        // layer, 64 KiB) and the client's choice.
        let reply = |tls: &mut native_tls::TlsStream<_>, id, code, creds: Option<&[u8]>| {
            let mut body = Vec::new();
            ber::integer(&mut body, ber::ENUMERATED, code);
            ber::tlv(&mut body, ber::OCTET_STRING, b"");
            ber::tlv(&mut body, ber::OCTET_STRING, b"");
            if let Some(creds) = creds {
                ber::tlv(&mut body, SERVER_SASL_CREDS, creds);
            }
            let mut op = Vec::new();
            ber::tlv(&mut op, BIND_RESPONSE, &body);
            send(tls, id, &op, &[])
        };
        let token = |m: &Message| -> Result<Vec<u8>> {
            let mut r = ber::Reader::new(&m.body);
            r.expect(ber::INTEGER)?;
            r.expect(ber::OCTET_STRING)?;
            let mut c = r.expect(SASL_CREDENTIALS)?.children();
            ensure!(c.expect(ber::OCTET_STRING)?.text() == "GSSAPI");
            Ok(c.optional(ber::OCTET_STRING)?
                .map(|t| t.body.to_vec())
                .unwrap_or_default())
        };
        let mut m = Message::read(&mut tls)?;
        let mut input = token(&m)?;
        loop {
            let (out, done) = kerberos.step(&input)?;
            if done {
                if !out.is_empty() {
                    reply(&mut tls, m.id, 14, Some(&out))?;
                    m = Message::read(&mut tls)?;
                    ensure!(token(&m)?.is_empty());
                }
                break;
            }
            reply(&mut tls, m.id, 14, Some(&out))?;
            m = Message::read(&mut tls)?;
            input = token(&m)?;
        }
        let offer = kerberos.wrap(&[0x01, 0x00, 0x10, 0x00])?;
        reply(&mut tls, m.id, 14, Some(&offer))?;
        m = Message::read(&mut tls)?;
        let choice = kerberos.unwrap(&token(&m)?)?;
        ensure!(choice.first() == Some(&0x01), "no security layer chosen");
        reply(&mut tls, m.id, 0, None)?;
        Ok(Message::read(&mut tls)?.op == UNBIND_REQUEST)
    });
    let trusted = native_tls::TlsConnector::builder()
        .add_root_certificate(native_tls::Certificate::from_pem(&cert)?)
        .build()?;
    let target = Target {
        host: "localhost".into(),
        port,
        security: Security::Tls,
        base: String::new(),
        scope: None,
        filter: String::new(),
    };
    let mut session = Session::open(&target, &trusted.into())?;
    session.sign_in(&Login {
        kerberos: true,
        ..Default::default()
    })?;
    session.close();
    assert!(server.join().unwrap()?);
    Ok(())
}

/// A directory over LDAPS that asks for a client certificate: the one
/// presented signs in with SASL EXTERNAL, nothing else (no DN, no
/// credentials); a directory without EXTERNAL leaves the connection
/// anonymous, and one refusing the certificate is an error. Without TLS,
/// nothing is sent.
#[test]
fn a_client_certificate_signs_in_with_sasl_external() -> Result<()> {
    use crate::sync::client_tls::tests::made;
    use openssl::ssl::{SslAcceptor, SslMethod, SslVerifyMode};
    // The directory's own, for the name it's reached by.
    let group = openssl::ec::EcGroup::from_curve_name(openssl::nid::Nid::X9_62_PRIME256V1)?;
    let server_key = openssl::pkey::PKey::from_ec_key(openssl::ec::EcKey::generate(&group)?)?;
    let server_cert = {
        let mut name = openssl::x509::X509NameBuilder::new()?;
        name.append_entry_by_text("CN", "localhost")?;
        let name = name.build();
        let mut b = openssl::x509::X509::builder()?;
        b.set_version(2)?;
        b.set_subject_name(&name)?;
        b.set_issuer_name(&name)?;
        b.set_pubkey(&server_key)?;
        b.set_not_before(&*openssl::asn1::Asn1Time::days_from_now(0)?)?;
        b.set_not_after(&*openssl::asn1::Asn1Time::days_from_now(30)?)?;
        let san = openssl::x509::extension::SubjectAlternativeName::new()
            .dns("localhost")
            .build(&b.x509v3_context(None, None))?;
        b.append_extension(san)?;
        b.sign(&server_key, openssl::hash::MessageDigest::sha256())?;
        b.build()
    };
    let (client_cert, client_key) = made("Ana Lima", 30);
    let mut b = SslAcceptor::mozilla_intermediate_v5(SslMethod::tls())?;
    b.set_private_key(&server_key)?;
    b.set_certificate(&server_cert)?;
    let mut roots = openssl::x509::store::X509StoreBuilder::new()?;
    roots.add_cert(client_cert.clone())?;
    b.set_verify_cert_store(roots.build())?;
    b.set_verify(SslVerifyMode::PEER | SslVerifyMode::FAIL_IF_NO_PEER_CERT);
    let acceptor = b.build();
    let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    // Each connection's answer to the bind: success, authMethodNotSupported,
    // invalidCredentials.
    let server = crate::sys::thread::spawn(move || -> Result<Vec<String>> {
        let mut presented = Vec::new();
        for code in [0, 7, 49] {
            let (socket, _) = listener.accept()?;
            socket.set_read_timeout(Some(std::time::Duration::from_secs(5)))?;
            let mut tls = acceptor.accept(socket)?;
            let cn = tls
                .ssl()
                .peer_certificate()
                .and_then(|c| {
                    c.subject_name()
                        .entries_by_nid(openssl::nid::Nid::COMMONNAME)
                        .next()
                        .and_then(|e| e.data().to_string().ok())
                })
                .unwrap_or_default();
            presented.push(cn);
            let m = Message::read(&mut tls)?;
            ensure!(m.op == BIND_REQUEST);
            let mut r = ber::Reader::new(&m.body);
            ensure!(r.expect(ber::INTEGER)?.integer()? == 3);
            ensure!(r.expect(ber::OCTET_STRING)?.body.is_empty(), "no DN");
            let mut c = r.expect(SASL_CREDENTIALS)?.children();
            ensure!(c.expect(ber::OCTET_STRING)?.text() == "EXTERNAL");
            ensure!(c.next()?.is_none(), "no authorization identity");
            send(&mut tls, m.id, &fake::result(BIND_RESPONSE, code, ""), &[])?;
            if code != 49 {
                ensure!(Message::read(&mut tls)?.op == UNBIND_REQUEST);
            }
        }
        Ok(presented)
    });
    let identity = native_tls::Identity::from_pkcs8(
        &client_cert.to_pem()?,
        &client_key.private_key_to_pem_pkcs8()?,
    )?;
    let client = crate::sync::trust::ClientCert::trusting(
        identity,
        vec![native_tls::Certificate::from_pem(&server_cert.to_pem()?)?],
    );
    let tls = crate::sync::trust::Tls::new(native_tls::TlsConnector::new()?)
        .with_client(Some(std::sync::Arc::new(client)));
    let target = Target {
        host: "localhost".into(),
        port,
        security: Security::Tls,
        base: String::new(),
        scope: None,
        filter: String::new(),
    };
    let external = Login {
        external: true,
        ..Default::default()
    };
    for refused in [false, false, true] {
        let mut session = Session::open(&target, &tls)?;
        let signed_in = session.sign_in(&external);
        assert_eq!(signed_in.is_err(), refused, "{signed_in:?}");
        if !refused {
            session.close();
        }
    }
    assert_eq!(server.join().unwrap()?, ["Ana Lima"; 3]);

    // Over a plain connection the certificate was never presented: no
    // EXTERNAL bind is sent.
    let f = start(Protection::None, vec![], "pw", true);
    let plain = Target {
        port: f.port,
        security: Security::Plain,
        ..target
    };
    let mut session = Session::open(&plain, &tls)?;
    assert!(session.sign_in(&external).is_err());
    assert!(f.seen.lock().unwrap().binds.is_empty());
    Ok(())
}
