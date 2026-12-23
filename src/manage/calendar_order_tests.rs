use super::*;
use crate::sync::caldav::Calendar;
use std::sync::Mutex as StdMutex;

/// Moving a calendar renumbers the source's own from 0 on the server,
/// writing only those whose number changed, and keeps them in that order
/// here, a delegate's calendar after them.
#[test]
fn a_calendar_moves_on_the_server_and_here() -> Result<()> {
    let written = Arc::new(StdMutex::new(Vec::<(String, String)>::new()));
    let w = written.clone();
    let (port, server) = crate::sync::dav::test_server(2, move |method, path, body| {
        assert_eq!(method, "PROPPATCH");
        let order = body
            .split("<c:calendar-order>")
            .nth(1)
            .and_then(|r| r.split('<').next())
            .unwrap_or_default()
            .to_owned();
        w.lock().unwrap().push((path.to_owned(), order));
        (
            "207 Multi-Status",
            "<d:multistatus xmlns:d=\"DAV:\"/>".into(),
        )
    });
    let base = format!("http://127.0.0.1:{port}");
    let path = crate::sys::temp_dir().join(format!("picacho-order-{}", uuid::Uuid::new_v4()));
    let mut b = Backend::new(Arc::new(Store::open(&path)?));
    b.test_secret = Some(Secret {
        password: "secret".into(),
        ..Default::default()
    });
    b.store.set_preference(
        "calendar_server",
        &serde_json::to_string(&caldav::Server {
            url: base.clone(),
            user: "ana".into(),
            ..Default::default()
        })?,
    )?;
    let cal = |p: &str, order: Option<i64>| Calendar {
        href: format!("{base}/{p}/"),
        name: p.into(),
        writable: true,
        order,
        ..Default::default()
    };
    let cals = vec![
        cal("home", Some(0)),
        cal("work", Some(1)),
        cal("trips", None),
        Calendar {
            delegated_by: "/p/bo/".into(),
            ..cal("bo", None)
        },
    ];
    b.store
        .set_preference("calendars", &serde_json::to_string(&cals)?)?;
    assert!(b.orders_calendar(&format!("{base}/trips/")));
    assert!(!b.orders_calendar(&format!("{base}/bo/")));
    // Trips up past Work: Trips gets 1 and Work 2; Home keeps 0.
    b.move_calendar(&format!("{base}/trips/"), true)?;
    let names: Vec<(String, Option<i64>)> = b
        .calendars()
        .into_iter()
        .map(|c| (c.name, c.order))
        .collect();
    assert_eq!(
        names,
        [
            ("home".to_owned(), Some(0)),
            ("trips".to_owned(), Some(1)),
            ("work".to_owned(), Some(2)),
            ("bo".to_owned(), None),
        ]
    );
    assert_eq!(
        *written.lock().unwrap(),
        [
            ("/trips/".to_owned(), "1".to_owned()),
            ("/work/".to_owned(), "2".to_owned())
        ]
    );
    // The first can't go higher: nothing is written.
    b.move_calendar(&format!("{base}/home/"), true)?;
    // A delegate's isn't the account's to move.
    assert!(b.move_calendar(&format!("{base}/bo/"), false).is_err());
    assert_eq!(server.join().unwrap().len(), 2);
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// A server keeping `/cal/` in an order (RFC 3648), as its listing and
/// ORDERPATCH have it.
#[derive(Default)]
struct Home {
    members: Vec<String>,
    /// `calendar-order`, by member.
    numbers: std::collections::BTreeMap<String, String>,
    /// What ORDERPATCH, then PROPPATCH, are answered with instead.
    refuses: Option<&'static str>,
    refuses_numbers: Option<&'static str>,
}
impl Home {
    fn answer(&mut self, method: &str, path: &str, body: &str) -> (&'static str, String) {
        let texts = |tag: &str| -> Vec<String> {
            body.split(&format!("<{tag}>"))
                .skip(1)
                .filter_map(|r| Some(r.split_once('<')?.0.to_owned()))
                .collect()
        };
        match method {
            "PROPFIND" => {
                let members: String = self
                    .members
                    .iter()
                    .map(|m| {
                        let number = self.numbers.get(m).map_or(String::new(), |n| {
                            format!("<a:calendar-order>{n}</a:calendar-order>")
                        });
                        format!("<d:response><d:href>/cal/{m}/</d:href><d:propstat><d:prop><d:resourcetype><d:collection/><c:calendar/></d:resourcetype><c:supported-calendar-component-set><c:comp name=\"VTODO\"/></c:supported-calendar-component-set>{number}</d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response>")
                    })
                    .collect();
                (
                    "207 Multi-Status",
                    format!(
                        "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\" xmlns:a=\"http://apple.com/ns/ical/\"><d:response><d:href>/cal/</d:href><d:propstat><d:prop><d:resourcetype><d:collection/></d:resourcetype><d:ordering-type><d:href>DAV:custom</d:href></d:ordering-type></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response>{members}</d:multistatus>"
                    ),
                )
            }
            "OPTIONS" => ("200 OK", "DAV: 1, 2, ordered-collections".into()),
            "ORDERPATCH" => {
                assert_eq!(path, "/cal/");
                if let Some(status) = self.refuses {
                    return (status, String::new());
                }
                let segments = texts("d:segment");
                for (pair, before) in segments.chunks(2).zip(
                    body.split("<d:position>")
                        .skip(1)
                        .map(|p| p.starts_with("<d:before>")),
                ) {
                    self.members.retain(|m| *m != pair[0]);
                    let at = self.members.iter().position(|m| *m == pair[1]).unwrap();
                    self.members
                        .insert(if before { at } else { at + 1 }, pair[0].clone());
                }
                ("200 OK", String::new())
            }
            "PROPPATCH" => {
                if let Some(status) = self.refuses_numbers {
                    return (status, String::new());
                }
                let name = path.trim_matches('/').rsplit('/').next().unwrap();
                self.numbers
                    .insert(name.to_owned(), texts("c:calendar-order").remove(0));
                ("200 OK", String::new())
            }
            _ => ("404 Not Found", String::new()),
        }
    }
}

/// An account whose home is `Home`, read once.
struct Ordered {
    b: Backend,
    path: std::path::PathBuf,
    base: String,
    home: Arc<StdMutex<Home>>,
    seen: Arc<StdMutex<Vec<String>>>,
    server: Option<crate::sys::thread::JoinHandle<crate::sync::dav::Seen>>,
}
impl Ordered {
    /// `count`: the requests made, the first listing among them.
    fn new(count: usize, home: Home) -> Result<Self> {
        let home = Arc::new(StdMutex::new(home));
        let seen = Arc::new(StdMutex::new(Vec::new()));
        let (h, s) = (home.clone(), seen.clone());
        let (port, server) = crate::sync::dav::test_server(count, move |method, path, body| {
            s.lock().unwrap().push(format!("{method} {path}"));
            h.lock().unwrap().answer(method, path, body)
        });
        let path = crate::sys::temp_dir().join(format!("picacho-order-{}", uuid::Uuid::new_v4()));
        let mut b = Backend::new(Arc::new(Store::open(&path)?));
        b.test_secret = Some(Secret {
            password: "secret".into(),
            ..Default::default()
        });
        let base = format!("http://127.0.0.1:{port}/cal/");
        b.keep_calendar_server(&caldav::Server {
            url: base.clone(),
            user: "ana".into(),
            ..Default::default()
        })?;
        b.sync_calendar()?;
        seen.lock().unwrap().clear();
        Ok(Self {
            b,
            path,
            base,
            home,
            seen,
            server: Some(server),
        })
    }
    fn with(members: &[&str]) -> Home {
        Home {
            members: members.iter().map(|m| (*m).to_owned()).collect(),
            ..Default::default()
        }
    }
    fn go(&self, name: &str, up: bool) -> Result<()> {
        self.b.move_calendar(&format!("{}{name}/", self.base), up)
    }
    /// The calendars as listed here.
    fn here(&self) -> String {
        let names: Vec<String> = self.b.calendars().into_iter().map(|c| c.name).collect();
        names.join(" ")
    }
    fn there(&self) -> String {
        self.home.lock().unwrap().members.join(" ")
    }
    /// The requests since last asked.
    fn requests(&self) -> Vec<String> {
        std::mem::take(&mut self.seen.lock().unwrap())
    }
    fn end(mut self) -> Result<()> {
        self.server.take().unwrap().join().unwrap();
        drop(self.b);
        crate::sys::fs::remove_dir_all(self.path)?;
        Ok(())
    }
}

/// A calendar moves in its home's order by one ORDERPATCH, no
/// `calendar-order` written, and is listed so when read again.
#[test]
fn a_calendar_moves_in_its_homes_order() -> Result<()> {
    let o = Ordered::new(6, Ordered::with(&["c", "inbox", "a", "b"]))?;
    assert_eq!(o.here(), "c inbox a b");
    o.go("b", true)?;
    assert_eq!(o.requests(), ["OPTIONS /cal/", "ORDERPATCH /cal/"]);
    assert_eq!(
        (o.here(), o.there()),
        ("c inbox b a".into(), "c inbox b a".into())
    );
    o.go("c", false)?;
    assert_eq!(o.there(), "inbox c b a");
    // At the end already: nothing is asked.
    o.go("a", false)?;
    o.b.sync_calendar()?;
    assert_eq!(o.here(), "inbox c b a");
    assert!(o.home.lock().unwrap().numbers.is_empty());
    o.end()
}

/// Where any calendar has a `calendar-order`, that is what's written, and
/// the home isn't asked.
#[test]
fn calendar_order_is_written_where_it_is_used() -> Result<()> {
    let mut home = Ordered::with(&["a", "b", "c"]);
    home.numbers.insert("c".into(), "0".into());
    let o = Ordered::new(4, home)?;
    assert_eq!(o.here(), "c a b");
    o.go("b", true)?;
    assert_eq!(o.requests(), ["PROPPATCH /cal/b/", "PROPPATCH /cal/a/"]);
    o.b.sync_calendar()?;
    assert_eq!((o.here(), o.there()), ("c b a".into(), "a b c".into()));
    o.end()
}

/// A home that refuses ORDERPATCH has `calendar-order` written, as one in
/// no order does.
#[test]
fn a_refused_move_is_written_as_calendar_order() -> Result<()> {
    let mut home = Ordered::with(&["a", "b"]);
    home.refuses = Some("403 Forbidden");
    let o = Ordered::new(6, home)?;
    o.go("b", true)?;
    assert_eq!(
        o.requests(),
        [
            "OPTIONS /cal/",
            "ORDERPATCH /cal/",
            "PROPPATCH /cal/b/",
            "PROPPATCH /cal/a/"
        ]
    );
    o.b.sync_calendar()?;
    assert_eq!((o.here(), o.there()), ("b a".into(), "a b".into()));
    assert!(o.b.order_here().is_none());
    o.end()
}

/// Refused altogether, the order is kept here through later syncs, until
/// another app orders them on the server.
#[test]
fn an_order_the_server_refuses_is_kept_here() -> Result<()> {
    let mut home = Ordered::with(&["a", "b", "c"]);
    home.refuses = Some("405 Method Not Allowed");
    home.refuses_numbers = Some("403 Forbidden");
    let o = Ordered::new(9, home)?;
    o.go("c", true)?;
    assert_eq!(o.here(), "a c b");
    for _ in 0..2 {
        o.b.sync_calendar()?;
        assert_eq!(o.here(), "a c b");
    }
    // One added there comes last, and one deleted goes.
    let set = |members: &[&str]| o.home.lock().unwrap().members = Ordered::with(members).members;
    set(&["a", "new", "b", "c"]);
    o.b.sync_calendar()?;
    assert_eq!(o.here(), "a c b new");
    set(&["new", "b", "c"]);
    o.b.sync_calendar()?;
    assert_eq!(o.here(), "c b new");
    set(&["new", "c", "b"]);
    o.b.sync_calendar()?;
    assert_eq!(o.here(), "new c b");
    assert!(o.b.order_here().is_none());
    o.end()
}

/// A locked home keeps its order for whoever locked it; the next move,
/// once it's unlocked, brings the whole order there.
#[test]
fn a_locked_homes_order_waits_here() -> Result<()> {
    let mut home = Ordered::with(&["a", "b", "c"]);
    home.refuses = Some("423 Locked");
    let o = Ordered::new(7, home)?;
    o.go("b", true)?;
    assert_eq!(o.requests(), ["OPTIONS /cal/", "ORDERPATCH /cal/"]);
    o.b.sync_calendar()?;
    assert_eq!((o.here(), o.there()), ("b a c".into(), "a b c".into()));
    o.home.lock().unwrap().refuses = None;
    o.go("c", true)?;
    assert_eq!((o.here(), o.there()), ("b c a".into(), "b c a".into()));
    o.b.sync_calendar()?;
    assert_eq!(o.here(), "b c a");
    assert!(o.b.order_here().is_none());
    o.end()
}

/// A server busy just now refused nothing: the move fails, and all stays.
#[test]
fn a_busy_server_changes_nothing() -> Result<()> {
    let mut home = Ordered::with(&["a", "b"]);
    home.refuses = Some("503 Service Unavailable");
    let o = Ordered::new(3, home)?;
    assert!(o.go("b", true).is_err());
    assert_eq!((o.here(), o.there()), ("a b".into(), "a b".into()));
    assert!(o.b.order_here().is_none());
    o.end()
}

/// The home's order can only say where calendars directly in it go.
#[test]
fn a_calendar_outside_the_home_is_numbered() {
    let cal = |href: &str, home: &str| Calendar {
        href: href.into(),
        ordered_home: home.into(),
        ..Default::default()
    };
    let home = "https://dav.example/cal/ana/";
    let a = cal("https://dav.example/cal/ana/a/", home);
    // Made here since the last sync, so not marked yet.
    let new = cal("https://dav.example/cal/ana/new/", "");
    assert!(ordered_home(&[&a, &new]).is_some());
    for outside in [
        "https://dav.example/cal/bo/b/",
        "https://other.example/cal/ana/b/",
        "https://dav.example/cal/ana/in/b/",
        "not an address",
    ] {
        assert!(ordered_home(&[&a, &cal(outside, home)]).is_none());
    }
    assert!(ordered_home(&[&new]).is_none());
    let numbered = Calendar {
        order: Some(0),
        ..new
    };
    assert!(ordered_home(&[&a, &numbered]).is_none());
}
