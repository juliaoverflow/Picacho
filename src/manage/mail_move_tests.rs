use super::super::extension_tests::Peer;
use super::super::protocol_tests::{backend, tls_fixture};
use super::*;
use std::collections::BTreeMap;
use std::net::TcpListener;
use std::sync::Mutex as StdMutex;

const DATE: &str = "05-Nov-2026 10:00:00 +0000";

#[derive(Clone, Debug)]
struct Msg {
    uid: u32,
    raw: String,
    flags: Vec<String>,
    internal: String,
}
#[derive(Default)]
struct Box_ {
    validity: u32,
    next: u32,
    msgs: Vec<Msg>,
}
#[derive(Default)]
struct World {
    /// Name to its LIST attributes, in LIST order.
    names: Vec<(String, String)>,
    boxes: BTreeMap<String, Box_>,
    /// APPENDs answered NO [THROTTLED] before any is taken.
    throttle_appends: usize,
    /// CREATEs refused.
    refuse_create: bool,
    /// APPENDs kept, then the connection dropped before the answer.
    drop_after_append: usize,
    /// Commands after sign-in.
    log: Vec<String>,
}
impl World {
    fn folder(&mut self, name: &str, attributes: &str) {
        self.names.push((name.into(), attributes.into()));
        if !attributes.contains("Noselect") {
            self.boxes.insert(
                name.into(),
                Box_ {
                    validity: 7,
                    next: 1,
                    msgs: Vec::new(),
                },
            );
        }
    }
    fn put(&mut self, name: &str, raw: &str, flags: &[&str], internal: &str) -> u32 {
        let b = self.boxes.get_mut(name).unwrap();
        let uid = b.next;
        b.next += 1;
        b.msgs.push(Msg {
            uid,
            raw: raw.replace('\n', "\r\n"),
            flags: flags.iter().map(|f| (*f).to_owned()).collect(),
            internal: internal.into(),
        });
        uid
    }
    fn subjects(&self, name: &str) -> Vec<String> {
        let mut out: Vec<String> = self.boxes[name]
            .msgs
            .iter()
            .map(|m| {
                m.raw
                    .lines()
                    .find_map(|l| l.strip_prefix("Subject: "))
                    .unwrap_or_default()
                    .trim()
                    .to_owned()
            })
            .collect();
        out.sort();
        out
    }
    fn find(&self, name: &str, subject: &str) -> Msg {
        self.boxes[name]
            .msgs
            .iter()
            .find(|m| m.raw.contains(&format!("Subject: {subject}\r\n")))
            .cloned()
            .unwrap_or_else(|| panic!("{subject} isn't in {name}"))
    }
}

fn message(id: Option<&str>, subject: &str) -> String {
    let id = id
        .map(|i| format!("Message-ID: <{i}>\n"))
        .unwrap_or_default();
    format!(
        "From: Ann <ann@example.com>\nTo: qa@example.com\nSubject: {subject}\nDate: Wed, 4 Nov 2026 09:00:00 +0000\n{id}\nHello from {subject}.\n"
    )
}

fn unquote(s: &str) -> String {
    s.trim().trim_matches('"').to_owned()
}

/// UIDs in an IMAP set ("1:3,7", "4:*") among `uids`.
fn in_set(set: &str, uids: &[u32]) -> Vec<u32> {
    let max = uids.iter().copied().max().unwrap_or(0);
    let mut out = Vec::new();
    for part in set.split(',') {
        let bound = |s: &str| {
            if s == "*" {
                max
            } else {
                s.parse::<u32>().unwrap()
            }
        };
        let (lo, hi) = match part.split_once(':') {
            Some((a, b)) => (bound(a), bound(b)),
            None => (bound(part), bound(part)),
        };
        let (lo, hi) = (lo.min(hi), lo.max(hi));
        out.extend(uids.iter().copied().filter(|u| (lo..=hi).contains(u)));
    }
    out.sort_unstable();
    out.dedup();
    out
}

fn header_fields(raw: &str, fields: &[&str]) -> String {
    let head = raw.split("\r\n\r\n").next().unwrap_or_default();
    let mut out: String = head
        .split("\r\n")
        .filter(|l| {
            l.split_once(':')
                .is_some_and(|(n, _)| fields.iter().any(|f| f.eq_ignore_ascii_case(n)))
        })
        .map(|l| format!("{l}\r\n"))
        .collect();
    out.push_str("\r\n");
    out
}

/// Serves `world` over loopback TLS until `stop`, one connection at a time.
fn serve(
    world: Arc<StdMutex<World>>,
    stop: Arc<AtomicBool>,
    acceptor: native_tls::TlsAcceptor,
) -> Result<u16> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    crate::sys::thread::spawn(move || {
        while !stop.load(Ordering::Relaxed) {
            let Some(mut p) = Peer::accept(&listener, &acceptor) else {
                continue;
            };
            let mut selected = String::new();
            while let Some((tag, command, literal)) = p.command() {
                let upper = command.to_ascii_uppercase();
                let mut w = world.lock().unwrap();
                if !upper.starts_with("LOGIN") && upper != "NOOP" && upper != "CAPABILITY" {
                    w.log.push(command.clone());
                }
                let mut status = "OK done".to_owned();
                if upper == "CAPABILITY" {
                    p.send("* CAPABILITY IMAP4rev1 UIDPLUS MOVE\r\n");
                } else if upper.starts_with("LIST \"\" \"*\"") || upper.starts_with("LIST \"\" *") {
                    for (name, attributes) in &w.names {
                        p.send(&format!("* LIST ({attributes}) \"/\" \"{name}\"\r\n"));
                    }
                } else if upper.starts_with("LIST") || upper.starts_with("SUBSCRIBE") {
                } else if upper.starts_with("SELECT") || upper.starts_with("EXAMINE") {
                    selected = unquote(command.split_once(' ').unwrap().1);
                    let b = &w.boxes[&selected];
                    p.send(&format!(
                        "* {} EXISTS\r\n* OK [UIDVALIDITY {}] ok\r\n* OK [UIDNEXT {}] ok\r\n",
                        b.msgs.len(),
                        b.validity,
                        b.next
                    ));
                    status = "OK [READ-WRITE] done".into();
                } else if upper.starts_with("CREATE") {
                    if w.refuse_create {
                        status = "NO not now".into();
                    } else {
                        let name = unquote(command.split_once(' ').unwrap().1);
                        w.folder(&name, "\\HasNoChildren");
                    }
                } else if upper.starts_with("UID SEARCH") {
                    let b = &w.boxes[&selected];
                    let uids: Vec<u32> = b.msgs.iter().map(|m| m.uid).collect();
                    let found = match upper.strip_prefix("UID SEARCH UID ") {
                        Some(set) => in_set(set.trim(), &uids),
                        None => uids,
                    };
                    let found: Vec<String> = found.iter().map(u32::to_string).collect();
                    p.send(&format!("* SEARCH {}\r\n", found.join(" ")));
                } else if upper.starts_with("UID FETCH") {
                    let set = command.split_whitespace().nth(2).unwrap();
                    let b = &w.boxes[&selected];
                    let uids: Vec<u32> = b.msgs.iter().map(|m| m.uid).collect();
                    let wanted = in_set(set, &uids);
                    for (seq, m) in b.msgs.iter().enumerate() {
                        if !wanted.contains(&m.uid) {
                            continue;
                        }
                        let mut items = format!("UID {}", m.uid);
                        if upper.contains("FLAGS") {
                            items += &format!(" FLAGS ({})", m.flags.join(" "));
                        }
                        if upper.contains("INTERNALDATE") {
                            items += &format!(" INTERNALDATE \"{}\"", m.internal);
                        }
                        if upper.contains("RFC822.SIZE") {
                            items += &format!(" RFC822.SIZE {}", m.raw.len());
                        }
                        if upper.contains("HEADER.FIELDS") {
                            let h =
                                header_fields(&m.raw, &["MESSAGE-ID", "DATE", "FROM", "SUBJECT"]);
                            items += &format!(
                                " BODY[HEADER.FIELDS (MESSAGE-ID DATE FROM SUBJECT)] {{{}}}\r\n{h}",
                                h.len()
                            );
                        } else if upper.contains("BODY.PEEK[]") {
                            items += &format!(" BODY[] {{{}}}\r\n{}", m.raw.len(), m.raw);
                        }
                        p.send(&format!("* {} FETCH ({items})\r\n", seq + 1));
                    }
                } else if upper.starts_with("APPEND") {
                    if w.throttle_appends > 0 {
                        w.throttle_appends -= 1;
                        status = "NO [THROTTLED] slow down".into();
                    } else {
                        let rest = command[7..].trim();
                        let (name, rest) = if let Some(r) = rest.strip_prefix('"') {
                            let end = r.find('"').unwrap();
                            (r[..end].to_owned(), &r[end + 1..])
                        } else {
                            let (n, r) = rest.split_once(' ').unwrap();
                            (n.to_owned(), r)
                        };
                        let flags: Vec<&str> = rest
                            .split_once('(')
                            .and_then(|(_, r)| r.split_once(')'))
                            .map(|(f, _)| f.split_whitespace().collect())
                            .unwrap_or_default();
                        let internal = rest.split('"').nth(1).unwrap_or(DATE).to_owned();
                        let raw = String::from_utf8(literal).unwrap();
                        let validity = w.boxes[&name].validity;
                        let b = w.boxes.get_mut(&name).unwrap();
                        let uid = b.next;
                        b.next += 1;
                        b.msgs.push(Msg {
                            uid,
                            raw,
                            flags: flags.iter().map(|f| (*f).to_owned()).collect(),
                            internal,
                        });
                        status = format!("OK [APPENDUID {validity} {uid}] done");
                        if w.drop_after_append > 0 {
                            w.drop_after_append -= 1;
                            break;
                        }
                    }
                } else if upper.starts_with("UID STORE") {
                    let set = command.split_whitespace().nth(2).unwrap().to_owned();
                    let b = w.boxes.get_mut(&selected).unwrap();
                    let uids: Vec<u32> = b.msgs.iter().map(|m| m.uid).collect();
                    let wanted = in_set(&set, &uids);
                    for m in b.msgs.iter_mut().filter(|m| wanted.contains(&m.uid)) {
                        if upper.contains("\\DELETED") {
                            m.flags.push("\\Deleted".into());
                        }
                    }
                } else if upper.starts_with("UID EXPUNGE") {
                    let set = command.split_whitespace().nth(2).unwrap().to_owned();
                    let b = w.boxes.get_mut(&selected).unwrap();
                    let uids: Vec<u32> = b.msgs.iter().map(|m| m.uid).collect();
                    let wanted = in_set(&set, &uids);
                    b.msgs.retain(|m| {
                        !(wanted.contains(&m.uid) && m.flags.iter().any(|f| f == "\\Deleted"))
                    });
                } else if upper.starts_with("UID MOVE") {
                    let mut words = command.splitn(4, ' ');
                    let set = words.nth(2).unwrap().to_owned();
                    let to = unquote(words.next().unwrap());
                    let b = w.boxes.get_mut(&selected).unwrap();
                    let uids: Vec<u32> = b.msgs.iter().map(|m| m.uid).collect();
                    let wanted = in_set(&set, &uids);
                    let (moving, staying): (Vec<Msg>, Vec<Msg>) =
                        b.msgs.drain(..).partition(|m| wanted.contains(&m.uid));
                    b.msgs = staying;
                    for m in moving {
                        let t = w.boxes.get_mut(&to).unwrap();
                        let uid = t.next;
                        t.next += 1;
                        t.msgs.push(Msg { uid, ..m });
                    }
                } else if upper == "LOGOUT" {
                    p.send(&format!("* BYE\r\n{tag} OK done\r\n"));
                    break;
                } else if !upper.starts_with("LOGIN") && upper != "NOOP" {
                    status = "BAD unexpected".into();
                    eprintln!("unexpected IMAP command: {command}");
                }
                drop(w);
                p.send(&format!("{tag} {status}\r\n"));
            }
        }
    });
    Ok(port)
}

struct Fixture {
    b: Backend,
    from: Account,
    to: Account,
    source: Arc<StdMutex<World>>,
    destination: Arc<StdMutex<World>>,
    stop: Arc<AtomicBool>,
    ports: [u16; 2],
    path: std::path::PathBuf,
}
impl Drop for Fixture {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        for port in self.ports {
            let _ = std::net::TcpStream::connect(("127.0.0.1", port));
        }
        let _ = crate::sys::fs::remove_dir_all(&self.path);
    }
}

fn fixture(source: World, destination: World, gmail: bool) -> Result<Fixture> {
    let stop = Arc::new(AtomicBool::new(false));
    let source = Arc::new(StdMutex::new(source));
    let destination = Arc::new(StdMutex::new(destination));
    let (cert, acceptor) = tls_fixture()?;
    let from_port = serve(source.clone(), stop.clone(), acceptor.clone())?;
    let to_port = serve(destination.clone(), stop.clone(), acceptor)?;
    let (b, mut from, path) = backend(&cert)?;
    if gmail {
        from.provider = Provider::Gmail;
    }
    from.incoming_port = from_port;
    let mut to = Account::new(Provider::Imap);
    to.email = "new@example.net".into();
    to.incoming_host = "localhost".into();
    to.smtp_host = "localhost".into();
    to.incoming_port = to_port;
    b.store.save_account(&from)?;
    b.store.save_account(&to)?;
    Ok(Fixture {
        b,
        from,
        to,
        source,
        destination,
        stop,
        ports: [from_port, to_port],
        path,
    })
}

const QUICK: Pace = Pace {
    first: Duration::from_millis(10),
    longest: Duration::from_millis(40),
    tries: 5,
};

#[test]
fn keys_are_message_ids_or_a_digest_of_the_headers() {
    assert_eq!(
        key_of(b"Message-ID:  <a.1@x>\r\nSubject: s\r\n\r\n").as_deref(),
        Some("m:a.1@x")
    );
    assert_eq!(message_id_key("a.1@x").as_deref(), Some("m:a.1@x"));
    let no_id = key_of(b"Subject: s\r\nFrom: a@x\r\n\r\n").unwrap();
    assert!(no_id.starts_with("h:"));
    assert_eq!(key_of(b"From: a@x\r\nSubject: s\r\n\r\n").unwrap(), no_id);
    assert_ne!(key_of(b"Subject: t\r\nFrom: a@x\r\n\r\n").unwrap(), no_id);
    assert_eq!(key_of(b"X-Other: 1\r\n\r\n"), None);
    assert_eq!(message_id_key("<>"), Some("m:<>".into()));
    assert_eq!(message_id_key("  "), None);
}

#[test]
fn gmail_folders_are_offered_with_all_mail_and_trash_last() {
    let names = [
        Name::for_test("INBOX", "/", &[]),
        Name::for_test("[Gmail]", "/", &["\\Noselect"]),
        Name::for_test("[Gmail]/All Mail", "/", &["\\All"]),
        Name::for_test("[Gmail]/Drafts", "/", &["\\Drafts"]),
        Name::for_test("[Gmail]/Sent Mail", "/", &["\\Sent"]),
        Name::for_test("[Gmail]/Starred", "/", &["\\Flagged"]),
        Name::for_test("[Gmail]/Trash", "/", &["\\Trash"]),
        Name::for_test("Work", "/", &[]),
        Name::for_test("Work/Clients", "/", &[]),
    ];
    let offered = source_folders(&names, Provider::Gmail);
    let shown: Vec<(&str, Vec<&str>, bool)> = offered
        .iter()
        .map(|f| {
            (
                f.remote.as_str(),
                f.path.iter().map(String::as_str).collect(),
                f.catch_all,
            )
        })
        .collect();
    assert_eq!(
        shown,
        [
            ("INBOX", vec![Folder::Inbox.label()], false),
            ("[Gmail]/Sent Mail", vec![Folder::Sent.label()], false),
            ("[Gmail]/All Mail", vec![Folder::Archive.label()], true),
            ("[Gmail]/Trash", vec![Folder::Trash.label()], true),
            ("Work", vec!["Work"], false),
            ("Work/Clients", vec!["Work", "Clients"], false),
        ]
    );
}

/// Gmail to another IMAP server: a copy per label, archived mail into
/// Archive once, marks and arrival dates kept, what's there already left
/// out, and running it again copies nothing.
#[test]
fn gmail_labels_become_folders_and_nothing_is_copied_twice() -> Result<()> {
    let mut source = World::default();
    for (name, attributes) in [
        ("INBOX", "\\HasNoChildren"),
        ("[Gmail]", "\\Noselect"),
        ("[Gmail]/All Mail", "\\All"),
        ("[Gmail]/Drafts", "\\Drafts"),
        ("[Gmail]/Sent Mail", "\\Sent"),
        ("[Gmail]/Trash", "\\Trash"),
        ("Work", "\\HasChildren"),
        ("Work/Clients", "\\HasNoChildren"),
    ] {
        source.folder(name, attributes);
    }
    let one = message(Some("one@x"), "One");
    let two = message(Some("two@x"), "Two");
    let three = message(None, "Three");
    let four = message(Some("four@x"), "Four");
    let five = message(Some("five@x"), "Five");
    let draft = message(Some("draft@x"), "Draft");
    let trashed = message(Some("trashed@x"), "Trashed");
    source.put("INBOX", &one, &["\\Seen", "\\Flagged"], DATE);
    source.put("INBOX", &two, &["\\Answered"], DATE);
    source.put("Work", &two, &["\\Answered"], DATE);
    source.put(
        "Work/Clients",
        &four,
        &["\\Seen"],
        "01-Feb-2020 08:30:00 +0000",
    );
    source.put("[Gmail]/Sent Mail", &five, &["\\Seen"], DATE);
    source.put("[Gmail]/Trash", &trashed, &["\\Seen"], DATE);
    for (raw, flags) in [
        (&one, &["\\Seen", "\\Flagged"][..]),
        (&two, &["\\Answered"]),
        (&three, &["\\Seen"]),
        (&four, &["\\Seen"]),
        (&five, &["\\Seen"]),
        (&draft, &["\\Seen", "\\Draft"]),
    ] {
        source.put("[Gmail]/All Mail", raw, flags, DATE);
    }
    let mut destination = World::default();
    for (name, attributes) in [
        ("INBOX", "\\HasNoChildren"),
        ("Sent", "\\Sent"),
        ("Trash", "\\Trash"),
        ("Archive", "\\Archive"),
    ] {
        destination.folder(name, attributes);
    }
    destination.put("INBOX", &one, &["\\Seen"], DATE);
    let f = fixture(source, destination, true)?;

    let folders = f.b.mail_move_folders(&f.from)?;
    assert_eq!(
        folders.len(),
        6,
        "{folders:?} {:?}",
        f.source.lock().unwrap().log
    );
    let job = f.b.start_mail_move(&f.from, &f.to, folders, false, false)?;
    assert_eq!(
        job.folders
            .iter()
            .map(|m| m.folder.remote.as_str())
            .collect::<Vec<_>>(),
        [
            "INBOX",
            "[Gmail]/Sent Mail",
            "Work",
            "Work/Clients",
            "[Gmail]/All Mail",
            "[Gmail]/Trash"
        ]
    );
    let progress = MoveProgress::default();
    let cancel = AtomicBool::new(false);
    let done = f.b.run_mail_move(&f.from.id, &progress, &cancel, QUICK)?;
    assert!(done.finished(), "{:?}", done.first_error());
    assert_eq!((done.copied(), done.already(), done.skipped()), (6, 5, 1));
    {
        let d = f.destination.lock().unwrap();
        assert_eq!(d.subjects("INBOX"), ["One", "Two"]);
        assert_eq!(d.subjects("Work"), ["Two"]);
        assert_eq!(d.subjects("Work/Clients"), ["Four"]);
        assert_eq!(d.subjects("Sent"), ["Five"]);
        assert_eq!(d.subjects("Archive"), ["Three"]);
        assert_eq!(d.subjects("Trash"), ["Trashed"]);
        let two = d.find("INBOX", "Two");
        assert_eq!(two.flags, ["\\Answered"]);
        let four = d.find("Work/Clients", "Four");
        assert_eq!(four.flags, ["\\Seen"]);
        assert_eq!(four.internal, "01-Feb-2020 08:30:00 +0000");
    }
    // Copying leaves the source as it was.
    assert_eq!(f.source.lock().unwrap().subjects("INBOX"), ["One", "Two"]);

    // Again, from the start: everything is there already.
    let job = f.b.start_mail_move(
        &f.from,
        &f.to,
        f.b.mail_move_folders(&f.from)?,
        false,
        false,
    )?;
    assert!(!job.finished());
    let again = f.b.run_mail_move(&f.from.id, &progress, &cancel, QUICK)?;
    assert!(again.finished());
    assert_eq!(again.copied(), 0);
    assert_eq!(
        f.destination.lock().unwrap().subjects("INBOX"),
        ["One", "Two"]
    );
    Ok(())
}

/// Moving: a server limiting requests is waited for, a folder that can't
/// be made stops only itself, the move takes up where it stopped without
/// reading finished folders again, and moved mail leaves the source.
#[test]
fn a_move_waits_for_limits_resumes_and_empties_the_source() -> Result<()> {
    let mut source = World::default();
    source.folder("INBOX", "\\HasNoChildren");
    source.folder("Projects", "\\HasNoChildren");
    for n in 1..=3 {
        source.put(
            "INBOX",
            &message(Some(&format!("in{n}@x")), &format!("In {n}")),
            if n == 1 { &["\\Seen"][..] } else { &[] },
            DATE,
        );
    }
    source.put("Projects", &message(Some("p@x"), "Plan"), &[], DATE);
    let mut destination = World::default();
    destination.folder("INBOX", "\\HasNoChildren");
    destination.throttle_appends = 2;
    destination.refuse_create = true;
    let f = fixture(source, destination, false)?;

    let folders = f.b.mail_move_folders(&f.from)?;
    f.b.start_mail_move(&f.from, &f.to, folders, true, false)?;
    // A second move out of the same account waits for this one.
    assert!(
        f.b.start_mail_move(&f.from, &f.to, f.b.mail_move_folders(&f.from)?, true, false)
            .is_err()
    );
    let progress = MoveProgress::default();
    let cancel = AtomicBool::new(false);
    let first = f.b.run_mail_move(&f.from.id, &progress, &cancel, QUICK)?;
    assert!(!first.finished());
    assert!(first.folders[0].finished);
    assert!(first.folders[1].error.is_some());
    assert_eq!(first.copied(), 3);
    {
        let d = f.destination.lock().unwrap();
        assert_eq!(d.subjects("INBOX"), ["In 1", "In 2", "In 3"]);
        assert_eq!(d.find("INBOX", "In 1").flags, ["\\Seen"]);
        assert!(d.find("INBOX", "In 2").flags.is_empty());
    }
    assert!(f.source.lock().unwrap().subjects("INBOX").is_empty());
    assert_eq!(f.b.mail_moves().len(), 1);

    f.destination.lock().unwrap().refuse_create = false;
    f.source.lock().unwrap().log.clear();
    let second = f.b.run_mail_move(&f.from.id, &progress, &cancel, QUICK)?;
    assert!(second.finished(), "{:?}", second.first_error());
    assert_eq!(second.copied(), 4);
    let log = f.source.lock().unwrap().log.clone();
    assert!(
        !log.iter()
            .any(|c| c.to_ascii_uppercase().starts_with("SELECT \"INBOX\"")),
        "{log:?}"
    );
    assert_eq!(f.destination.lock().unwrap().subjects("Projects"), ["Plan"]);
    assert!(f.source.lock().unwrap().subjects("Projects").is_empty());

    f.b.forget_mail_move(&f.from.id)?;
    assert!(f.b.mail_moves().is_empty());
    Ok(())
}

/// Stop ends a move at once, kept to take up later.
#[test]
fn a_stopped_move_is_kept() -> Result<()> {
    let mut source = World::default();
    source.folder("INBOX", "\\HasNoChildren");
    source.put("INBOX", &message(Some("a@x"), "A"), &[], DATE);
    let mut destination = World::default();
    destination.folder("INBOX", "\\HasNoChildren");
    let f = fixture(source, destination, false)?;
    f.b.start_mail_move(
        &f.from,
        &f.to,
        f.b.mail_move_folders(&f.from)?,
        false,
        false,
    )?;
    let cancel = AtomicBool::new(true);
    let stopped =
        f.b.run_mail_move(&f.from.id, &MoveProgress::default(), &cancel, QUICK)?;
    assert!(!stopped.finished());
    assert_eq!(stopped.copied(), 0);
    cancel.store(false, Ordering::Relaxed);
    let done =
        f.b.run_mail_move(&f.from.id, &MoveProgress::default(), &cancel, QUICK)?;
    assert!(done.finished());
    assert_eq!(f.destination.lock().unwrap().subjects("INBOX"), ["A"]);
    Ok(())
}

/// Moving out of Gmail: a label's messages lose that label, and what is
/// left in All Mail goes to Trash once copied.
#[test]
fn moving_out_of_gmail_takes_labels_off_and_trashes_all_mail() -> Result<()> {
    let mut source = World::default();
    for (name, attributes) in [
        ("INBOX", "\\HasNoChildren"),
        ("[Gmail]", "\\Noselect"),
        ("[Gmail]/All Mail", "\\All"),
        ("[Gmail]/Trash", "\\Trash"),
    ] {
        source.folder(name, attributes);
    }
    let kept = message(Some("kept@x"), "Kept");
    let archived = message(Some("archived@x"), "Archived");
    source.put("INBOX", &kept, &[], DATE);
    source.put("[Gmail]/All Mail", &kept, &[], DATE);
    source.put("[Gmail]/All Mail", &archived, &["\\Seen"], DATE);
    let mut destination = World::default();
    destination.folder("INBOX", "\\HasNoChildren");
    destination.folder("Archive", "\\Archive");
    let f = fixture(source, destination, true)?;
    let folders: Vec<SourceFolder> =
        f.b.mail_move_folders(&f.from)?
            .into_iter()
            .filter(|f| f.standard != Some(Folder::Trash))
            .collect();
    f.b.start_mail_move(&f.from, &f.to, folders, true, false)?;
    let done = f.b.run_mail_move(
        &f.from.id,
        &MoveProgress::default(),
        &AtomicBool::new(false),
        QUICK,
    )?;
    assert!(done.finished(), "{:?}", done.first_error());
    let d = f.destination.lock().unwrap();
    assert_eq!(d.subjects("INBOX"), ["Kept"]);
    assert_eq!(d.subjects("Archive"), ["Archived"]);
    let s = f.source.lock().unwrap();
    assert!(s.subjects("INBOX").is_empty());
    assert!(s.subjects("[Gmail]/All Mail").is_empty());
    assert_eq!(s.subjects("[Gmail]/Trash"), ["Archived", "Kept"]);
    Ok(())
}

/// An API account (set up by `api`, at `port`) moving into an IMAP
/// server serving `destination`.
struct ApiFixture {
    b: Backend,
    from: Account,
    to: Account,
    destination: Arc<StdMutex<World>>,
    stop: Arc<AtomicBool>,
    port: u16,
    path: std::path::PathBuf,
}
impl Drop for ApiFixture {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        let _ = std::net::TcpStream::connect(("127.0.0.1", self.port));
        let _ = crate::sys::fs::remove_dir_all(&self.path);
    }
}

fn api_fixture(from: Account, destination: World) -> Result<ApiFixture> {
    let stop = Arc::new(AtomicBool::new(false));
    let destination = Arc::new(StdMutex::new(destination));
    let (cert, acceptor) = tls_fixture()?;
    let port = serve(destination.clone(), stop.clone(), acceptor)?;
    let path = crate::sys::temp_dir().join(format!("picacho-move-{}", uuid::Uuid::new_v4()));
    let mut b = Backend::new(Arc::new(Store::open(&path)?));
    b.test_certificate = Some(cert);
    b.test_secret = Some(Secret {
        password: "fixture-password".into(),
        access_token: "token".into(),
        expires_at: chrono::Utc::now().timestamp() + 3600,
        ..Default::default()
    });
    let mut to = Account::new(Provider::Imap);
    to.email = "new@example.net".into();
    to.incoming_host = "localhost".into();
    to.smtp_host = "localhost".into();
    to.incoming_port = port;
    b.store.save_account(&from)?;
    b.store.save_account(&to)?;
    Ok(ApiFixture {
        b,
        from,
        to,
        destination,
        stop,
        port,
        path,
    })
}

fn imap_destination() -> World {
    let mut w = World::default();
    for (name, attributes) in [
        ("INBOX", "\\HasNoChildren"),
        ("Sent", "\\Sent"),
        ("Archive", "\\Archive"),
        ("Trash", "\\Trash"),
        ("Junk", "\\Junk"),
    ] {
        w.folder(name, attributes);
    }
    w
}

/// Moving out of Gmail through its API: a copy per label, archived mail
/// into Archive once, marks kept, then the labels come off and All Mail
/// goes to Trash.
#[test]
fn gmail_api_mail_moves_label_by_label() -> Result<()> {
    use crate::sync::gmail::tests::{Fake, serve as serve_gmail};
    let mut fake = Fake::new();
    fake.labels
        .push(("Label_1".into(), "Receipts".into(), false));
    let lunch = fake.add("Lunch", &["INBOX", "UNREAD", "Label_1"], 5);
    let plans = fake.add("Plans", &["INBOX", "STARRED"], 10);
    let receipt = fake.add("Receipt", &["Label_1"], 20);
    let old = fake.add("Old news", &["IMPORTANT"], 30);
    let sent = fake.add("Sent note", &["SENT"], 40);
    let (server, fake) = serve_gmail(fake);
    let mut from = Account::new(Provider::Gmail);
    from.api = true;
    from.oauth = true;
    from.client_id = "client".into();
    from.email = "qa@example.com".into();
    from.incoming_host = "127.0.0.1".into();
    from.incoming_port = server.port;
    let f = api_fixture(from, imap_destination())?;
    assert!(Backend::can_move_out(&f.from));

    let folders: Vec<SourceFolder> =
        f.b.mail_move_folders(&f.from)?
            .into_iter()
            .filter(|f| !matches!(f.standard, Some(Folder::Trash | Folder::Junk)))
            .collect();
    assert_eq!(
        folders.iter().map(SourceFolder::label).collect::<Vec<_>>(),
        [
            Folder::Inbox.label(),
            Folder::Sent.label(),
            Folder::Archive.label(),
            "Receipts"
        ]
    );
    f.b.start_mail_move(&f.from, &f.to, folders, true, false)?;
    let done = f.b.run_mail_move(
        &f.from.id,
        &MoveProgress::default(),
        &AtomicBool::new(false),
        QUICK,
    )?;
    assert!(done.finished(), "{:?}", done.first_error());
    {
        let d = f.destination.lock().unwrap();
        assert_eq!(d.subjects("INBOX"), ["Lunch", "Plans"]);
        assert_eq!(d.subjects("Receipts"), ["Lunch", "Receipt"]);
        assert_eq!(d.subjects("Sent"), ["Sent note"]);
        assert_eq!(d.subjects("Archive"), ["Old news"]);
        assert!(d.find("INBOX", "Lunch").flags.is_empty());
        assert_eq!(d.find("INBOX", "Plans").flags, ["\\Seen", "\\Flagged"]);
    }
    let g = fake.lock().unwrap();
    for id in [&lunch, &plans, &receipt, &old, &sent] {
        let labels = &g.message(id).unwrap().labels;
        assert!(labels.contains(&"TRASH".into()), "{labels:?}");
        assert!(
            !labels.contains(&"INBOX".into()) && !labels.contains(&"Label_1".into()),
            "{labels:?}"
        );
    }
    Ok(())
}

/// Microsoft 365 through Graph: standard folders into the destination's
/// own, a folder inside the inbox at the top, and running it again after
/// it finished copies nothing.
#[test]
fn graph_mail_is_copied_once() -> Result<()> {
    use crate::sync::graph::tests::{Fake, serve as serve_graph};
    let mut fake = Fake::new();
    let projects = fake.folder("Projects", "f-inbox");
    fake.add("Budget", "inbox", 5);
    fake.add("Agenda", "sentitems", 10);
    fake.add("Plan", &projects, 20);
    let (server, _fake) = serve_graph(fake);
    let mut from = Account::new(Provider::Outlook);
    from.api = true;
    from.client_id = "client".into();
    from.email = "qa@example.com".into();
    from.incoming_host = "127.0.0.1".into();
    from.incoming_port = server.port;
    let f = api_fixture(from, imap_destination())?;
    let folders = f.b.mail_move_folders(&f.from)?;
    assert!(
        folders.iter().any(|f| f.path == ["Projects"]),
        "{folders:?}"
    );
    f.b.start_mail_move(&f.from, &f.to, folders.clone(), false, false)?;
    let progress = MoveProgress::default();
    let cancel = AtomicBool::new(false);
    let done = f.b.run_mail_move(&f.from.id, &progress, &cancel, QUICK)?;
    assert!(done.finished(), "{:?}", done.first_error());
    assert_eq!(done.copied(), 3);
    {
        let d = f.destination.lock().unwrap();
        assert_eq!(d.subjects("INBOX"), ["Budget"]);
        assert_eq!(d.subjects("Sent"), ["Agenda"]);
        assert_eq!(d.subjects("Projects"), ["Plan"]);
    }
    f.b.start_mail_move(&f.from, &f.to, folders, false, false)?;
    let again = f.b.run_mail_move(&f.from.id, &progress, &cancel, QUICK)?;
    assert!(again.finished(), "{:?}", again.first_error());
    assert_eq!((again.copied(), again.already()), (0, 3));
    Ok(())
}

/// Into Gmail through its API: what its label has already isn't added
/// again.
#[test]
fn gmail_api_destinations_are_asked_what_they_have() -> Result<()> {
    use crate::sync::gmail::tests::{Fake, serve as serve_gmail};
    let mut fake = Fake::new();
    let here = fake.add("Here already", &["INBOX"], 5);
    let raw = String::from_utf8(fake.message(&here).unwrap().raw.clone())?;
    let (server, fake) = serve_gmail(fake);
    let mut source = World::default();
    source.folder("INBOX", "\\HasNoChildren");
    source.put("INBOX", &raw.replace("\r\n", "\n"), &["\\Seen"], DATE);
    source.put("INBOX", &message(Some("new@x"), "New"), &[], DATE);
    let mut to = Account::new(Provider::Gmail);
    to.api = true;
    to.oauth = true;
    to.client_id = "client".into();
    to.email = "qa@example.com".into();
    to.incoming_host = "127.0.0.1".into();
    to.incoming_port = server.port;
    let mut f = fixture(source, World::default(), false)?;
    f.to = to;
    f.b.store.save_account(&f.to)?;
    f.b.test_secret = Some(Secret {
        password: "fixture-password".into(),
        access_token: "token".into(),
        expires_at: chrono::Utc::now().timestamp() + 3600,
        ..Default::default()
    });
    let folders = f.b.mail_move_folders(&f.from)?;
    f.b.start_mail_move(&f.from, &f.to, folders, false, false)?;
    let done = f.b.run_mail_move(
        &f.from.id,
        &MoveProgress::default(),
        &AtomicBool::new(false),
        QUICK,
    )?;
    assert!(done.finished(), "{:?}", done.first_error());
    assert_eq!((done.copied(), done.already()), (1, 1));
    assert_eq!(fake.lock().unwrap().messages.len(), 2);
    Ok(())
}

/// Exchange through EWS: moved mail is copied, then deleted there.
#[test]
fn exchange_mail_moves_out() -> Result<()> {
    use crate::sync::ews::tests::{Fake, serve as serve_ews};
    let mut fake = Fake::new("fixture-password");
    let projects = fake.folder("Projects", "f-inbox");
    let budget = fake.add("Budget", "f-inbox", 5);
    let plan = fake.add("Plan", &projects, 20);
    let (server, fake) = serve_ews(fake);
    let mut from = Service::Exchange.account("qa@corp.example").unwrap();
    from.username = "CORP\\qa".into();
    from.incoming_host = "127.0.0.1".into();
    from.incoming_port = server.port;
    from.smtp_host = "127.0.0.1".into();
    let f = api_fixture(from, imap_destination())?;
    let folders: Vec<SourceFolder> =
        f.b.mail_move_folders(&f.from)?
            .into_iter()
            .filter(|f| matches!(f.standard, Some(Folder::Inbox) | None))
            .collect();
    f.b.start_mail_move(&f.from, &f.to, folders, true, false)?;
    let done = f.b.run_mail_move(
        &f.from.id,
        &MoveProgress::default(),
        &AtomicBool::new(false),
        QUICK,
    )?;
    assert!(done.finished(), "{:?}", done.first_error());
    {
        let d = f.destination.lock().unwrap();
        assert_eq!(d.subjects("INBOX"), ["Budget"]);
        assert_eq!(d.subjects("Projects"), ["Plan"]);
    }
    let e = fake.lock().unwrap();
    assert!(e.item(&budget).is_none() && e.item(&plan).is_none());
    Ok(())
}

/// A connection dropped after the destination kept a message, before it
/// said so: the folder is asked again, and the message isn't added twice.
#[test]
fn a_message_kept_as_the_connection_dropped_is_not_added_again() -> Result<()> {
    let mut source = World::default();
    source.folder("INBOX", "\\HasNoChildren");
    source.put("INBOX", &message(Some("a@x"), "A"), &[], DATE);
    source.put("INBOX", &message(None, "B"), &[], DATE);
    let mut destination = World::default();
    destination.folder("INBOX", "\\HasNoChildren");
    destination.drop_after_append = 2;
    let f = fixture(source, destination, false)?;
    f.b.start_mail_move(
        &f.from,
        &f.to,
        f.b.mail_move_folders(&f.from)?,
        false,
        false,
    )?;
    let done = f.b.run_mail_move(
        &f.from.id,
        &MoveProgress::default(),
        &AtomicBool::new(false),
        QUICK,
    )?;
    assert!(done.finished(), "{:?}", done.first_error());
    assert_eq!(done.copied(), 2);
    assert_eq!(f.destination.lock().unwrap().subjects("INBOX"), ["A", "B"]);
    Ok(())
}

/// Out of zero-access Pinal Mail: each message opened here and copied
/// with its marks, then deleted there.
#[test]
fn zero_access_mail_moves_out() -> Result<()> {
    use super::super::zero_access_tests::{Fake, mail, serve as serve_za, setup};
    use crate::sync::za::crypto::{self, KeyRing};
    let (private, public) = crypto::keypair();
    let mut ring = KeyRing::default();
    ring.insert(1, private);
    let mut fake = Fake::new(public);
    fake.deliver("INBOX", &mail("Budget", "The numbers."), 1);
    fake.deliver("Projects", &mail("Plan", "Next steps."), 1);
    let (server, fake) = serve_za(fake);
    let (mut b, from, path) = setup(&server.base, &ring)?;
    let stop = Arc::new(AtomicBool::new(false));
    let destination = Arc::new(StdMutex::new(imap_destination()));
    let (cert, acceptor) = tls_fixture()?;
    let port = serve(destination.clone(), stop.clone(), acceptor)?;
    b.test_certificate = Some(cert);
    if let Some(secret) = b.test_secret.as_mut() {
        secret.password = "fixture-password".into();
    }
    let mut to = Account::new(Provider::Imap);
    to.email = "new@example.net".into();
    to.incoming_host = "localhost".into();
    to.smtp_host = "localhost".into();
    to.incoming_port = port;
    b.store.save_account(&to)?;
    let result = (|| -> Result<()> {
        assert!(Backend::can_move_out(&from));
        let folders: Vec<SourceFolder> = b
            .mail_move_folders(&from)?
            .into_iter()
            .filter(|f| matches!(f.standard, Some(Folder::Inbox) | None))
            .collect();
        assert_eq!(folders.len(), 2, "{folders:?}");
        b.start_mail_move(&from, &to, folders, true, false)?;
        let done = b.run_mail_move(
            &from.id,
            &MoveProgress::default(),
            &AtomicBool::new(false),
            QUICK,
        )?;
        assert!(done.finished(), "{:?}", done.first_error());
        let d = destination.lock().unwrap();
        assert_eq!(d.subjects("INBOX"), ["Budget"]);
        assert_eq!(d.subjects("Projects"), ["Plan"]);
        assert!(d.find("INBOX", "Budget").raw.contains("The numbers."));
        assert!(fake.lock().unwrap().messages.is_empty());
        Ok(())
    })();
    stop.store(true, Ordering::Relaxed);
    let _ = std::net::TcpStream::connect(("127.0.0.1", port));
    let _ = crate::sys::fs::remove_dir_all(&path);
    result
}
