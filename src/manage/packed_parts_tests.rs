use super::super::extension_tests::Peer;
use super::super::protocol_tests::{backend, tls_fixture};
use super::*;
use crate::sync::mime::tnef::tests::Tnef;
use base64::Engine as _;
use std::net::TcpListener;

/// "Cat" uuencoded, in text.
const TEXT_WITH_FILE: &str = "Hello\r\n\r\nbegin 644 cat.txt\r\n#0V%T\r\n`\r\nend\r\n\r\nBye\r\n";

fn base64(bytes: &[u8]) -> Vec<u8> {
    base64::engine::general_purpose::STANDARD
        .encode(bytes)
        .as_bytes()
        .chunks(76)
        .flat_map(|l| l.iter().copied().chain(*b"\r\n"))
        .collect()
}

/// How an attachment is described in a message's BODYSTRUCTURE.
fn file(mime: &str, name: &str, encoding: &str, size: usize) -> String {
    let (kind, subtype) = mime.split_once('/').unwrap();
    format!(
        "(\"{kind}\" \"{subtype}\" (\"name\" \"{name}\") NIL NIL \"{encoding}\" {size} NIL (\"attachment\" (\"filename\" \"{name}\")) NIL NIL)"
    )
}
/// A message of `Hello` and these.
fn text_and(files: &[String]) -> String {
    format!(
        "((\"text\" \"plain\" (\"charset\" \"utf-8\") NIL NIL \"7bit\" 5 1 NIL NIL NIL NIL){} \"mixed\" (\"boundary\" \"b\") NIL NIL NIL)",
        files.concat()
    )
}

/// An IMAP server with one message too large to download whole, its parts
/// given by their sections, and an account of it.
struct Large {
    b: Backend,
    a: Account,
    listed: Mail,
    path: std::path::PathBuf,
    server: Option<crate::sys::thread::JoinHandle<()>>,
    /// The sections downloaded.
    fetched: Arc<Mutex<Vec<String>>>,
}
impl Large {
    /// `may` says whether a section is given now, or refused.
    fn new(
        structure: String,
        parts: Vec<(&'static str, Vec<u8>)>,
        mut may: impl FnMut(&str) -> bool + Send + 'static,
    ) -> Result<Self> {
        let parts: std::collections::HashMap<&str, Vec<u8>> = parts.into_iter().collect();
        let fetched = Arc::new(Mutex::new(Vec::new()));
        let seen = fetched.clone();
        let (cert, acceptor) = tls_fixture()?;
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let port = listener.local_addr()?.port();
        let server = crate::sys::thread::spawn(move || {
            while let Some(mut p) = Peer::accept(&listener, &acceptor) {
                while let Some((tag, command, _)) = p.command() {
                    let upper = command.to_ascii_uppercase();
                    if upper.starts_with("LOGIN") {
                    } else if upper == "CAPABILITY" {
                        p.send("* CAPABILITY IMAP4rev1\r\n");
                    } else if upper.starts_with("LIST") {
                        p.send("* LIST () \"/\" INBOX\r\n");
                    } else if upper.starts_with("SELECT") || upper.starts_with("EXAMINE") {
                        p.send("* 1 EXISTS\r\n* OK [UIDVALIDITY 42] stable\r\n");
                    } else if upper.contains("BODYSTRUCTURE") {
                        p.send(&format!("* 1 FETCH (UID 7 BODYSTRUCTURE {structure})\r\n"));
                    } else if upper.contains("BODY.PEEK[HEADER]") {
                        let header = "From: Ana <ana@example.com>\r\nSubject: Files\r\n\r\n";
                        p.send(&format!(
                            "* 1 FETCH (UID 7 BODY[HEADER] {{{}}}\r\n{header})\r\n",
                            header.len()
                        ));
                    } else if let Some(rest) = upper.split("BODY.PEEK[").nth(1) {
                        let (section, rest) = rest.split_once(']').unwrap();
                        let part = &parts[section];
                        let offset: usize = rest
                            .strip_prefix('<')
                            .and_then(|r| r.split_once('.'))
                            .map_or(0, |(n, _)| n.parse().unwrap());
                        if offset == 0 {
                            seen.lock().unwrap().push(section.to_owned());
                        }
                        if !may(section) {
                            p.send(&format!("{tag} NO not now\r\n"));
                            continue;
                        }
                        let piece = &part[offset.min(part.len())..];
                        p.send(&format!(
                            "* 1 FETCH (UID 7 BODY[{section}] {{{}}}\r\n",
                            piece.len()
                        ));
                        p.send_bytes(piece);
                        p.send(")\r\n");
                    } else if upper == "LOGOUT" {
                        p.send(&format!("* BYE\r\n{tag} OK done\r\n"));
                        break;
                    } else {
                        panic!("Unexpected IMAP command: {command}");
                    }
                    p.ok(&tag);
                }
            }
        });
        let (b, mut a, path) = backend(&cert)?;
        a.incoming_port = port;
        let listed = Mail {
            id: format!("{}:INBOX:42:7", a.id),
            account: a.id.as_str().into(),
            folder: Folder::Inbox,
            remote_folder: "INBOX".into(),
            uid: 7,
            size: 500_000_000,
            ..Mail::default()
        };
        b.store.save_messages(std::slice::from_ref(&listed))?;
        Ok(Self {
            b,
            a,
            listed,
            path,
            server: Some(server),
            fetched,
        })
    }
    fn count(&self, section: &str) -> usize {
        let fetched = self.fetched.lock().unwrap();
        fetched.iter().filter(|s| *s == section).count()
    }
    /// The name and bytes of each file of `m`.
    fn files(&self, m: &Mail) -> Result<Vec<(String, Vec<u8>)>> {
        m.attachments()
            .iter()
            .map(|x| Ok((x.name.clone(), self.b.attachment(&self.a, m, x.part)?)))
            .collect()
    }
}
impl Drop for Large {
    fn drop(&mut self) {
        self.b.disconnect(&self.a.id);
        let _ = std::net::TcpStream::connect(("127.0.0.1", self.a.incoming_port));
        let served = self.server.take().map(crate::sys::thread::JoinHandle::join);
        let _ = crate::sys::fs::remove_dir_all(&self.path);
        if !crate::sys::thread::panicking() {
            assert!(served.is_some_and(|s| s.is_ok()));
        }
    }
}
fn names(m: &Mail) -> Vec<&str> {
    m.attachments().iter().map(|x| x.name.as_str()).collect()
}

/// A message too large to download whole, over IMAP: the files in its
/// winmail.dat, its uuencoded text and its Mac files are its attachments,
/// each part fetched once to list them and again to give one.
#[test]
fn packed_parts_of_a_large_message_open() -> Result<()> {
    let winmail = Tnef::new(1252)
        .plain_file(b"plan.txt", b"the plan")
        .plain_file(b"run.exe", b"MZ")
        .build();
    let header =
        crate::sync::mime::mac::tests::apple_header(&[(3, b"photo.jpg"), (2, b"resources")]);
    let hqx = crate::sync::mime::mac::tests::hqx_file(b"Letter", b"TEXT", b"Dear Bo");
    let parts = vec![
        ("1", TEXT_WITH_FILE.as_bytes().to_vec()),
        ("2", base64(&winmail)),
        ("3.1", base64(&header)),
        ("3.2", base64(b"jpeg")),
        ("4", hqx),
        ("5", base64(b"not a stream")),
    ];
    let size = |section: &str| {
        let part = parts.iter().find(|(s, _)| *s == section);
        part.unwrap().1.len()
    };
    let structure = format!(
        "((\"text\" \"plain\" (\"charset\" \"utf-8\") NIL NIL \"7bit\" 60 7 NIL NIL NIL NIL){}({}{} \"appledouble\" (\"boundary\" \"d\") NIL NIL NIL){}{}{} \"mixed\" (\"boundary\" \"b\") NIL NIL NIL)",
        file("application/ms-tnef", "winmail.dat", "base64", size("2")),
        file("application/applefile", "photo.jpg", "base64", size("3.1")),
        file("image/jpeg", "photo.jpg", "base64", size("3.2")),
        file("application/mac-binhex40", "letter.hqx", "7bit", size("4")),
        file("application/ms-tnef", "broken.dat", "base64", size("5")),
        // Larger than a stream is read: not asked for.
        file("application/ms-tnef", "huge.dat", "base64", 400_000_000),
    );
    let large = Large::new(structure, parts, |_| true)?;
    let (b, a, listed) = (&large.b, &large.a, &large.listed);
    let m = b.read(a, listed)?;
    let names: Vec<&str> = m.attachments().iter().map(|x| x.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "cat.txt",
            "plan.txt",
            "run.exe",
            "photo.jpg",
            "Letter",
            "broken.dat",
            "huge.dat"
        ]
    );
    assert_eq!(m.body.as_deref().map(str::trim), Some("Hello\r\n\r\nBye"));
    assert!(opened::runs_code(names[2]));
    let expected: [&[u8]; 5] = [b"Cat", b"the plan", b"MZ", b"jpeg", b"Dear Bo"];
    let bytes = |i: usize| b.attachment(a, &m, m.attachments()[i].part);
    for (i, expected) in expected.iter().enumerate() {
        assert_eq!(bytes(i)?, *expected, "{}", names[i]);
    }
    assert_eq!(m.attachments()[1].size, 8);
    let saved = large.path.join("plan.txt");
    let written = b.attachment_to(a, &m, m.attachments()[1].part, &saved)?;
    assert_eq!(
        (written.size, crate::sys::fs::read(&saved)?),
        (8, b"the plan".to_vec())
    );
    let small = m.attachments()[..5].to_vec();
    let mut five = m.clone();
    five.set_attachments(small);
    b.store.save_messages(std::slice::from_ref(&five))?;
    let forwarded = b.forward_files(a, &five, "f")?;
    let read: Vec<_> = forwarded
        .iter()
        .map(|f| crate::sys::fs::read(f).unwrap())
        .collect();
    assert_eq!(read, expected);
    b.store.save_messages(std::slice::from_ref(&m))?;
    // Read again: as it was saved, nothing fetched to list it.
    let again = b.read(a, &m)?;
    assert_eq!(again.attachments().len(), names.len());
    assert_eq!(
        large.count("5"),
        1,
        "a part that can't be opened isn't asked for again"
    );
    Ok(())
}

/// Each part is opened once, and its files numbered apart from any other
/// part's, whatever couldn't be downloaded before.
#[test]
fn parts_are_listed_the_same_each_time() -> Result<()> {
    use crate::sync::mime::mac::tests::{apple_header, hqx_file};
    let mut damaged = Tnef::new(1252).plain_file(b"a.txt", b"first").build();
    damaged.extend([2, 1, 2, 3, 4, 5]);
    let hqx = "application/mac-binhex40";
    let structure = text_and(&[
        file("application/applefile", "photo.jpg", "base64", 100),
        file("image/jpeg", "photo.jpg", "base64", 8),
        file(hqx, "letter.hqx", "7bit", 100),
        file(hqx, "memo.hqx", "7bit", 100),
        file("application/ms-tnef", "winmail.dat", "base64", 100),
    ]);
    let header = apple_header(&[(3, b"photo.jpg"), (2, b"resources")]);
    let parts = vec![
        ("1", b"Hello".to_vec()),
        ("2", base64(&header)),
        ("3", base64(b"jpeg")),
        ("4", hqx_file(b"Letter", b"TEXT", b"Dear Bo")),
        ("5", hqx_file(b"Memo", b"TEXT", b"To all")),
        ("6", base64(&damaged)),
    ];
    let mut refused = false;
    let large = Large::new(structure, parts, move |section| {
        section != "5" || std::mem::replace(&mut refused, true)
    })?;
    let first = large.b.read(&large.a, &large.listed)?;
    let expected = ["photo.jpg", "Letter", "memo.hqx", "a.txt", "winmail.dat"];
    assert_eq!(names(&first), expected);
    for _ in 0..3 {
        let m = large.b.read(&large.a, &first)?;
        let mut files = large.files(&m)?;
        assert_eq!(
            files.pop().unwrap(),
            ("winmail.dat".into(), damaged.clone())
        );
        let expected: [(&str, &[u8]); 4] = [
            ("photo.jpg", b"jpeg"),
            ("Letter", b"Dear Bo"),
            ("Memo", b"To all"),
            ("a.txt", b"first"),
        ];
        let expected = expected.map(|(name, bytes)| (name.to_owned(), bytes.to_vec()));
        assert_eq!(files, expected);
        large.fetched.lock().unwrap().retain(|s| s == "2");
    }
    assert_eq!(large.count("2"), 1);
    Ok(())
}

/// Parts are downloaded to be listed up to a limit; one past it once the
/// person opens it.
#[test]
fn a_larger_part_is_opened_when_asked() -> Result<()> {
    let tnef = |name: &[u8]| base64(&Tnef::new(1252).plain_file(name, b"inside").build());
    let part = |name, size| file("application/ms-tnef", name, "base64", size);
    let structure = text_and(&[
        part("one.dat", 20_000_000),
        part("two.dat", 40_000_000),
        part("bad.dat", 40_000_000),
    ]);
    let parts = vec![
        ("1", b"Hello".to_vec()),
        ("2", tnef(b"a.txt")),
        ("3", tnef(b"b.txt")),
        ("4", base64(b"not a stream")),
    ];
    let large = Large::new(structure, parts, |_| true)?;
    let (b, a) = (&large.b, &large.a);
    let m = b.read(a, &large.listed)?;
    assert_eq!(names(&m), ["a.txt", "two.dat", "bad.dat"]);
    assert_eq!((large.count("3"), large.count("4")), (0, 0));
    assert!(b.open_packed(a, &m, m.attachments()[0].part)?.is_none());
    assert!(b.open_packed(a, &m, m.attachments()[2].part)?.is_none());
    let opened = b.open_packed(a, &m, m.attachments()[1].part)?.unwrap();
    assert_eq!(names(&opened), ["a.txt", "b.txt", "bad.dat"]);
    let again = b.read(a, &m)?;
    assert_eq!(names(&again), names(&opened));
    assert_eq!(large.files(&again)?[1].1, b"inside");
    Ok(())
}

/// Other work on the account goes on while a part is downloaded, and what
/// it changes stays.
#[test]
fn the_account_isnt_held_while_parts_download() -> Result<()> {
    let stream = Tnef::new(1252).plain_file(b"a.txt", b"first").build();
    let structure = text_and(&[file("application/ms-tnef", "winmail.dat", "base64", 100)]);
    let parts = vec![("1", b"Hello".to_vec()), ("2", base64(&stream))];
    let (asked, waiting) = std::sync::mpsc::channel();
    let (go, going) = std::sync::mpsc::channel::<()>();
    let large = Large::new(structure, parts, move |section| {
        if section == "2" {
            let _ = asked.send(());
            let _ = going.recv_timeout(Duration::from_secs(20));
        }
        true
    })?;
    let unread = Mail {
        unread: true,
        ..large.listed.clone()
    };
    large.b.store.save_messages(std::slice::from_ref(&unread))?;
    let read = crate::sys::thread::scope(|s| {
        let read = s.spawn(|| large.b.read(&large.a, &unread));
        waiting.recv_timeout(Duration::from_secs(20)).unwrap();
        let free = large.b.account_lock(&large.a.id).try_lock().is_ok();
        let mut seen = large.b.store.message(&unread.id).unwrap().unwrap();
        seen.unread = false;
        large.b.store.save_messages(&[seen]).unwrap();
        go.send(()).unwrap();
        assert!(free);
        read.join().unwrap()
    })?;
    assert_eq!(names(&read), ["a.txt"]);
    assert!(!large.b.store.message(&unread.id)?.unwrap().unread);
    Ok(())
}
