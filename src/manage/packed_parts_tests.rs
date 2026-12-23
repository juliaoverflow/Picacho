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
    let parts: std::collections::HashMap<&str, Vec<u8>> = [
        ("1", TEXT_WITH_FILE.as_bytes().to_vec()),
        ("2", base64(&winmail)),
        ("3.1", base64(&header)),
        ("3.2", base64(b"jpeg")),
        ("4", hqx),
        ("5", base64(b"not a stream")),
    ]
    .into();
    let file = |mime: &str, name: &str, encoding: &str, size: usize| {
        let (kind, subtype) = mime.split_once('/').unwrap();
        format!(
            "(\"{kind}\" \"{subtype}\" (\"name\" \"{name}\") NIL NIL \"{encoding}\" {size} NIL (\"attachment\" (\"filename\" \"{name}\")) NIL NIL)"
        )
    };
    let structure = format!(
        "((\"text\" \"plain\" (\"charset\" \"utf-8\") NIL NIL \"7bit\" 60 7 NIL NIL NIL NIL){}({}{} \"appledouble\" (\"boundary\" \"d\") NIL NIL NIL){}{}{} \"mixed\" (\"boundary\" \"b\") NIL NIL NIL)",
        file(
            "application/ms-tnef",
            "winmail.dat",
            "base64",
            parts["2"].len()
        ),
        file(
            "application/applefile",
            "photo.jpg",
            "base64",
            parts["3.1"].len()
        ),
        file("image/jpeg", "photo.jpg", "base64", parts["3.2"].len()),
        file(
            "application/mac-binhex40",
            "letter.hqx",
            "7bit",
            parts["4"].len()
        ),
        file(
            "application/ms-tnef",
            "broken.dat",
            "base64",
            parts["5"].len()
        ),
        // Larger than a stream is read: not asked for.
        file("application/ms-tnef", "huge.dat", "base64", 400_000_000),
    );
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let server = std::thread::spawn(move || {
        let mut fetched = Vec::new();
        'connections: while let Some(mut p) = Peer::accept(&listener, &acceptor) {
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
                        fetched.push(section.to_owned());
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
                    break 'connections;
                } else {
                    panic!("Unexpected IMAP command: {command}");
                }
                p.ok(&tag);
            }
        }
        fetched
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
    let m = b.read(&a, &listed)?;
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
    let bytes = |i: usize| b.attachment(&a, &m, m.attachments()[i].part);
    for (i, expected) in expected.iter().enumerate() {
        assert_eq!(bytes(i)?, *expected, "{}", names[i]);
    }
    assert_eq!(m.attachments()[1].size, 8);
    let saved = path.join("plan.txt");
    let written = b.attachment_to(&a, &m, m.attachments()[1].part, &saved)?;
    assert_eq!(
        (written.size, std::fs::read(&saved)?),
        (8, b"the plan".to_vec())
    );
    let small = m.attachments()[..5].to_vec();
    let mut five = m.clone();
    five.set_attachments(small);
    b.store.save_messages(std::slice::from_ref(&five))?;
    let forwarded = b.forward_files(&a, &five, "f")?;
    let read: Vec<_> = forwarded
        .iter()
        .map(|f| std::fs::read(f).unwrap())
        .collect();
    assert_eq!(read, expected);
    b.store.save_messages(std::slice::from_ref(&m))?;
    // Read again: as it was saved, nothing fetched to list it.
    let again = b.read(&a, &m)?;
    assert_eq!(again.attachments().len(), names.len());
    b.disconnect(&a.id);
    let _ = std::net::TcpStream::connect(("127.0.0.1", port));
    let fetched = server.join().unwrap_or_default();
    let count = |section: &str| fetched.iter().filter(|s| *s == section).count();
    assert_eq!(
        count("5"),
        1,
        "a part that can't be opened isn't asked for again: {fetched:?}"
    );
    drop(b);
    std::fs::remove_dir_all(path)?;
    Ok(())
}
