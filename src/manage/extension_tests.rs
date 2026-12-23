//! IMAP extensions and SMTP options over loopback TLS: what the app sends
//! to servers that offer them, and how it behaves on servers that don't.
use super::protocol_tests::{backend, end_server, tls_fixture};
use super::*;
use flate2::{Compress, Compression, Decompress, FlushCompress, FlushDecompress};
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    time::Duration,
};

/// The server side of one fixture connection: TLS, optionally compressed
/// once COMPRESS is accepted, reading IMAP commands with their literals.
pub(super) struct Peer {
    tls: native_tls::TlsStream<TcpStream>,
    plain: Vec<u8>,
    deflate: Option<(Compress, Decompress)>,
}
impl Peer {
    pub(super) fn accept(
        listener: &TcpListener,
        acceptor: &native_tls::TlsAcceptor,
    ) -> Option<Self> {
        let (socket, _) = listener.accept().ok()?;
        socket.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
        let tls = acceptor.accept(socket).ok()?;
        let mut peer = Self {
            tls,
            plain: Vec::new(),
            deflate: None,
        };
        peer.send("* OK fixture ready\r\n");
        Some(peer)
    }
    fn fill(&mut self) -> bool {
        let mut buf = [0; 16 * 1024];
        let n = match self.tls.read(&mut buf) {
            Ok(0) | Err(_) => return false,
            Ok(n) => n,
        };
        match &mut self.deflate {
            None => self.plain.extend_from_slice(&buf[..n]),
            Some((_, inflate)) => {
                let mut input = &buf[..n];
                loop {
                    let mut out = vec![0; 64 * 1024];
                    let (before_in, before_out) = (inflate.total_in(), inflate.total_out());
                    inflate
                        .decompress(input, &mut out, FlushDecompress::Sync)
                        .unwrap();
                    let used = (inflate.total_in() - before_in) as usize;
                    let made = (inflate.total_out() - before_out) as usize;
                    self.plain.extend_from_slice(&out[..made]);
                    input = &input[used..];
                    if (input.is_empty() && made < out.len()) || (used == 0 && made == 0) {
                        break;
                    }
                }
            }
        }
        true
    }
    pub(super) fn line(&mut self) -> Option<String> {
        loop {
            if let Some(i) = self.plain.iter().position(|b| *b == b'\n') {
                let line: Vec<u8> = self.plain.drain(..=i).collect();
                return Some(String::from_utf8_lossy(&line).into_owned());
            }
            if !self.fill() {
                return None;
            }
        }
    }
    pub(super) fn bytes(&mut self, n: usize) -> Vec<u8> {
        while self.plain.len() < n && self.fill() {}
        let n = n.min(self.plain.len());
        self.plain.drain(..n).collect()
    }
    pub(super) fn send(&mut self, text: &str) {
        self.send_bytes(text.as_bytes());
    }
    /// A client gone meanwhile isn't an error: `line` ends then.
    pub(super) fn send_bytes(&mut self, data: &[u8]) {
        match &mut self.deflate {
            None => drop(self.tls.write_all(data)),
            Some((deflate, _)) => {
                let mut out = Vec::new();
                let mut consumed = 0;
                loop {
                    out.reserve(data.len() + 1024);
                    let before = deflate.total_in();
                    deflate
                        .compress_vec(&data[consumed..], &mut out, FlushCompress::Sync)
                        .unwrap();
                    consumed += (deflate.total_in() - before) as usize;
                    if consumed == data.len() && out.len() < out.capacity() {
                        break;
                    }
                }
                let _ = self.tls.write_all(&out);
            }
        }
    }
    fn compress(&mut self) {
        self.deflate = Some((
            Compress::new(Compression::default(), false),
            Decompress::new(false),
        ));
    }
    /// The next command as (tag, command), and a trailing literal (`{n}`).
    pub(super) fn command(&mut self) -> Option<(String, String, Vec<u8>)> {
        let line = self.line()?;
        let line = line.trim_end();
        let (tag, command) = line.split_once(' ')?;
        let (tag, mut command) = (tag.to_owned(), command.to_owned());
        let mut literal = Vec::new();
        if let Some(open) = command.rfind('{')
            && command.ends_with('}')
            && let Ok(n) = command[open + 1..command.len() - 1].parse::<usize>()
        {
            self.send("+ go ahead\r\n");
            literal = self.bytes(n);
            // The rest of the command line (normally nothing) after it.
            let rest = self.line().unwrap_or_default();
            command.truncate(open);
            command.push_str(rest.trim_end());
        }
        Some((tag, command, literal))
    }
    pub(super) fn ok(&mut self, tag: &str) {
        self.send(&format!("{tag} OK done\r\n"));
    }
}

/// A server with ID, COMPRESS, NAMESPACE, QUOTA, ACL and SPECIAL-USE: the
/// app introduces itself, compresses the session, puts new folders in the
/// personal namespace, reports storage, refuses what ACL says it can't do,
/// and signs in with the account's user name.
#[test]
fn capable_server_extensions_are_used() -> Result<()> {
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let server = crate::sys::thread::spawn(move || {
        let mut seen = Vec::new();
        let mut compressed = 0;
        while let Some(mut p) = Peer::accept(&listener, &acceptor) {
            while let Some((tag, command, _)) = p.command() {
                let upper = command.to_ascii_uppercase();
                seen.push(command.clone());
                if upper.starts_with("LOGIN") {
                    // An atom or a quoted string: the account's user name.
                    assert!(
                        command.starts_with("LOGIN qa-user ")
                            || command.starts_with("LOGIN \"qa-user\""),
                        "{command}"
                    );
                } else if upper == "CAPABILITY" {
                    p.send("* CAPABILITY IMAP4rev1 ID COMPRESS=DEFLATE NAMESPACE QUOTA ACL SPECIAL-USE APPENDLIMIT=100000\r\n");
                } else if upper.starts_with("ID ") {
                    assert!(command.contains("\"Picacho\""), "{command}");
                    p.send("* ID NIL\r\n");
                } else if upper == "COMPRESS DEFLATE" {
                    p.ok(&tag);
                    p.compress();
                    compressed += 1;
                    continue;
                } else if upper.starts_with("LIST") {
                    // SPECIAL-USE's attributes come in the plain listing;
                    // RETURN needs LIST-EXTENDED, which this server lacks.
                    assert_eq!(command, "LIST \"\" \"*\"");
                    p.send("* LIST (\\HasChildren) \".\" INBOX\r\n");
                    p.send("* LIST (\\Sent) \".\" \"INBOX.Sent\"\r\n");
                    p.send("* LIST () \".\" \"INBOX.Receipts\"\r\n");
                    p.send("* LIST () \".\" \"Archive\"\r\n");
                    p.send("* LIST () \".\" \"Projects\"\r\n");
                } else if upper == "NAMESPACE" {
                    p.send("* NAMESPACE ((\"INBOX.\" \".\")) NIL NIL\r\n");
                } else if upper.starts_with("MYRIGHTS \"PROJECTS\"") {
                    p.send("* MYRIGHTS \"Projects\" lrswik\r\n");
                } else if upper.starts_with("MYRIGHTS") {
                    p.send("* MYRIGHTS \"INBOX.Receipts\" lrswi\r\n");
                } else if upper.starts_with("CREATE") || upper.starts_with("SUBSCRIBE") {
                } else if upper == "GETQUOTAROOT INBOX" {
                    p.send("* QUOTAROOT INBOX \"\"\r\n* QUOTA \"\" (STORAGE 512 2048)\r\n");
                } else if upper == "GETQUOTAROOT \"ARCHIVE\"" {
                    // The archive has a root of its own, fuller than the
                    // inbox's: that one shows.
                    p.send("* QUOTAROOT Archive \"archive\"\r\n* QUOTA \"archive\" (STORAGE 900 1000)\r\n");
                } else if upper == "GETQUOTAROOT \"INBOX.SENT\"" {
                    p.send(&format!("{tag} NO no quota root\r\n"));
                    continue;
                } else if upper == "LOGOUT" {
                    p.send(&format!("* BYE\r\n{tag} OK done\r\n"));
                    break;
                } else {
                    panic!("Unexpected IMAP command: {command}");
                }
                p.ok(&tag);
            }
        }
        (seen, compressed)
    });
    let (b, mut a, path) = backend(&cert)?;
    a.incoming_port = port;
    a.username = "qa-user".into();
    // NAMESPACE puts new folders inside the inbox, although a folder
    // ("Archive") sits beside it.
    b.create_remote_folder(&a, None, "Travel")?;
    // Without the right to make folders inside it, nothing is sent.
    let refused = b
        .create_remote_folder(&a, Some("INBOX.Receipts"), "2026")
        .unwrap_err();
    assert!(format!("{refused:#}").contains("permission"), "{refused:#}");
    // Where it may, it does; the rights are asked once, not per folder.
    b.create_remote_folder(&a, Some("Projects"), "2025")?;
    b.create_remote_folder(&a, Some("Projects"), "2026")?;
    assert_eq!(
        b.quota(&a)?,
        Some(Quota {
            used_kib: 900,
            limit_kib: 1000,
            ..Quota::default()
        })
    );
    end_server(&b, &a);
    let (seen, compressed) = server.join().unwrap();
    let creates: Vec<_> = seen.iter().filter(|c| c.starts_with("CREATE")).collect();
    assert_eq!(
        creates,
        [
            "CREATE \"INBOX.Travel\"",
            "CREATE \"Projects.2025\"",
            "CREATE \"Projects.2026\""
        ]
    );
    let asked = seen
        .iter()
        .filter(|c| c.starts_with("MYRIGHTS \"Projects\""))
        .count();
    assert_eq!(asked, 1, "{seen:?}");
    // Each sign-in introduced itself and compressed what followed.
    let logins = seen.iter().filter(|c| c.starts_with("LOGIN")).count();
    assert_eq!(compressed, logins);
    assert_eq!(seen.iter().filter(|c| c.starts_with("ID ")).count(), logins);
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// Without MOVE, mail moves by COPY and removing just those messages (UID
/// EXPUNGE). Permanent deletion and emptying Trash do the same. Without
/// UIDPLUS, where EXPUNGE would also remove other deleted mail, nothing is
/// changed.
#[test]
fn moves_and_deletion_expunge_only_the_named_mail() -> Result<()> {
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let server = crate::sys::thread::spawn(move || {
        let mut seen = Vec::new();
        for uidplus in [true, false] {
            let Some(mut p) = Peer::accept(&listener, &acceptor) else {
                break;
            };
            while let Some((tag, command, _)) = p.command() {
                let upper = command.to_ascii_uppercase();
                if upper == "CAPABILITY" {
                    p.send(if uidplus {
                        "* CAPABILITY IMAP4rev1 UIDPLUS\r\n"
                    } else {
                        "* CAPABILITY IMAP4rev1\r\n"
                    });
                } else if upper.starts_with("LIST") {
                    p.send("* LIST () \"/\" INBOX\r\n* LIST (\\Trash) \"/\" Trash\r\n* LIST () \"/\" Receipts\r\n");
                } else if upper.starts_with("SELECT") {
                    p.send("* 3 EXISTS\r\n* OK [UIDVALIDITY 42] stable\r\n");
                } else if upper == "UID SEARCH ALL" {
                    p.send("* SEARCH 4 5\r\n");
                } else if upper == "UID SEARCH DELETED" {
                    // Another app left a message marked for deletion.
                    p.send("* SEARCH 3\r\n");
                } else if upper == "LOGOUT" {
                    p.send(&format!("* BYE\r\n{tag} OK done\r\n"));
                    break;
                } else if !upper.starts_with("LOGIN") {
                    seen.push(command);
                }
                p.ok(&tag);
            }
        }
        seen
    });
    let (b, mut a, path) = backend(&cert)?;
    a.incoming_port = port;
    let mail = |folder: Folder, remote: &str, uid: u32| Mail {
        id: format!("{}:{remote}:42:{uid}", a.id),
        account: a.id.as_str().into(),
        folder,
        remote_folder: remote.into(),
        uid,
        ..Mail::default()
    };
    let (inbox, trash, other) = (
        mail(Folder::Inbox, "INBOX", 7),
        mail(Folder::Trash, "Trash", 9),
        mail(Folder::Inbox, "INBOX", 8),
    );
    b.store
        .save_messages(&[inbox.clone(), trash.clone(), other.clone()])?;
    b.change(&a, &inbox, Change::MoveTo("Receipts".into()))?;
    b.delete_forever(&a, std::slice::from_ref(&trash))?;
    assert!(b.store.message(&trash.id)?.is_none());
    assert_eq!(b.empty_mailbox(&a, Folder::Trash)?, 2);
    b.disconnect(&a.id);
    // Without UIDPLUS another message is already marked: refused, unchanged.
    let refused = b
        .change(&a, &other, Change::MoveTo("Receipts".into()))
        .unwrap_err();
    assert!(
        format!("{refused:#}").contains("already marked"),
        "{refused:#}"
    );
    assert!(b.store.message(&other.id)?.is_some());
    let seen = server.join().unwrap();
    assert_eq!(
        seen,
        [
            "UID COPY 7 \"Receipts\"",
            "UID STORE 7 +FLAGS.SILENT (\\Deleted)",
            "UID EXPUNGE 7",
            "UID STORE 9 +FLAGS.SILENT (\\Deleted)",
            "UID EXPUNGE 9",
            "UID STORE 4:5 +FLAGS.SILENT (\\Deleted)",
            "UID EXPUNGE 4:5",
        ]
    );
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

const HEADER: &str = "From: Ana <ana@example.com>\r\nSubject: Receipt\r\nDate: Sat, 24 Oct 2026 10:00:00 +0000\r\nMessage-ID: <r@example.com>\r\n\r\n";

/// Labels sync from Gmail (X-GM-LABELS) and from keywords elsewhere, and
/// are set with the matching STORE. Keywords that aren't atoms, and new
/// keywords where the server doesn't keep them, are refused unsent.
#[test]
fn labels_come_from_gmail_labels_or_keywords() -> Result<()> {
    for gmail in [true, false] {
        let (cert, acceptor) = tls_fixture()?;
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let port = listener.local_addr()?.port();
        let server = crate::sys::thread::spawn(move || {
            let mut stores = Vec::new();
            while let Some(mut p) = Peer::accept(&listener, &acceptor) {
                while let Some((tag, command, _)) = p.command() {
                    let upper = command.to_ascii_uppercase();
                    if upper.starts_with("LOGIN") {
                    } else if upper == "CAPABILITY" {
                        p.send(if gmail {
                            "* CAPABILITY IMAP4rev1 X-GM-EXT-1 MOVE\r\n"
                        } else {
                            "* CAPABILITY IMAP4rev1 MOVE\r\n"
                        });
                    } else if upper.starts_with("LIST") {
                        p.send("* LIST () \"/\" INBOX\r\n");
                    } else if upper.starts_with("SELECT") {
                        p.send("* 1 EXISTS\r\n* OK [UIDVALIDITY 42] stable\r\n* OK [UIDNEXT 8] next\r\n");
                        // Only the first keyword server keeps new keywords.
                        p.send(if gmail || stores.is_empty() {
                            "* OK [PERMANENTFLAGS (\\Seen \\Flagged \\*)] kept\r\n"
                        } else {
                            "* OK [PERMANENTFLAGS (\\Seen \\Flagged)] kept\r\n"
                        });
                    } else if upper.starts_with("UID SEARCH") {
                        p.send("* SEARCH 7\r\n");
                    } else if upper.starts_with("UID FETCH") {
                        let labels = if gmail {
                            " X-GM-MSGID 99 X-GM-LABELS (\\Important \"Receipts\" Caf&AOk- \"Tax \\\"24\\\"\")"
                        } else {
                            ""
                        };
                        let flags = if gmail {
                            "\\Seen"
                        } else {
                            "\\Seen $Forwarded Work"
                        };
                        if upper.contains("HEADER") {
                            p.send(&format!(
                                "* 1 FETCH (UID 7 FLAGS ({flags}){labels} RFC822.SIZE 100 BODY[HEADER] {{{}}}\r\n{HEADER})\r\n",
                                HEADER.len()
                            ));
                        } else {
                            p.send(&format!("* 1 FETCH (UID 7 FLAGS ({flags}){labels})\r\n"));
                        }
                    } else if upper.starts_with("UID STORE") {
                        stores.push(command);
                    } else if upper == "LOGOUT" {
                        p.send(&format!("* BYE\r\n{tag} OK done\r\n"));
                        break;
                    } else {
                        panic!("Unexpected IMAP command: {command}");
                    }
                    p.ok(&tag);
                }
            }
            stores
        });
        let (b, mut a, path) = backend(&cert)?;
        a.incoming_port = port;
        if gmail {
            a.provider = Provider::Gmail;
            a.service = Service::Gmail;
        }
        let synced = b.sync(&a, Folder::Inbox, 300)?;
        let m = &synced[0];
        if gmail {
            assert_eq!(m.labels(), ["Caf&AOk-", "Receipts", "Tax \"24\""]);
        } else {
            // Mail apps' own keywords aren't labels.
            assert_eq!(m.labels(), ["Work"]);
        }
        let m = b.change(&a, m, Change::Label("Urgent".into(), true))?;
        assert!(m.has_label("Urgent"), "{:?}", m.labels());
        let cached = b.store.message(&m.id)?.unwrap();
        assert!(cached.has_label("Urgent"));
        if gmail {
            // Labels travel as Gmail names them (modified UTF-7).
            b.change(&a, &m, Change::Label("Caf&AOk-".into(), false))?;
        } else {
            let spaced = b
                .change(&a, &m, Change::Label("two words".into(), true))
                .unwrap_err();
            assert!(
                format!("{spaced:#}").contains("can't contain"),
                "{spaced:#}"
            );
            // The server stops keeping new keywords.
            b.disconnect(&a.id);
            let kept = b
                .change(&a, &m, Change::Label("Later".into(), true))
                .unwrap_err();
            assert!(
                format!("{kept:#}").contains("doesn't allow new labels"),
                "{kept:#}"
            );
            // Removing still works.
            b.change(&a, &m, Change::Label("Urgent".into(), false))?;
        }
        end_server(&b, &a);
        let stores = server.join().unwrap();
        if gmail {
            assert_eq!(
                stores,
                [
                    "UID STORE 7 +X-GM-LABELS (\"Urgent\")",
                    "UID STORE 7 -X-GM-LABELS (\"Caf&AOk-\")",
                ]
            );
        } else {
            assert_eq!(
                stores,
                [
                    "UID STORE 7 +FLAGS.SILENT (Urgent)",
                    "UID STORE 7 -FLAGS.SILENT (Urgent)",
                ]
            );
        }
        drop(b);
        crate::sys::fs::remove_dir_all(path)?;
    }
    Ok(())
}

/// Drafts go both ways with the server's Drafts folder: written here, they
/// are uploaded (a new version replaces the old); written elsewhere, they
/// appear here; deleted or sent on one side, they go from the other.
#[test]
fn drafts_sync_with_the_drafts_folder() -> Result<()> {
    use std::sync::{Arc, Mutex};
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    // The server's Drafts folder, shared with the test.
    let foreign = "From: QA <qa@example.com>\r\nTo: bo@example.com\r\nSubject: From my phone\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=b\r\n\r\n--b\r\nContent-Type: text/plain\r\n\r\nWritten elsewhere.\r\n--b\r\nContent-Type: image/png; name=dot.png\r\nContent-Disposition: attachment; filename=dot.png\r\nContent-Transfer-Encoding: base64\r\n\r\naGVsbG8=\r\n--b--\r\n";
    let drafts: FixtureFolder = Arc::new(Mutex::new(vec![(1, foreign.as_bytes().to_vec())]));
    let folder = drafts.clone();
    // Whether the server searches by header; without, the app reads the
    // newest messages' headers instead.
    let header_search = Arc::new(std::sync::atomic::AtomicBool::new(true));
    let searches = header_search.clone();
    // Another app saves a draft just as Picacho uploads its first.
    let racer = "From: QA <qa@example.com>\r\nSubject: Saved elsewhere at once\r\n\r\nHi\r\n";
    let server = crate::sys::thread::spawn(move || {
        let mut next = 2;
        let mut raced = false;
        'connections: while let Some(mut p) = Peer::accept(&listener, &acceptor) {
            while let Some((tag, command, literal)) = p.command() {
                let upper = command.to_ascii_uppercase();
                let mut drafts = folder.lock().unwrap();
                if upper.starts_with("LOGIN") || upper.starts_with("UID STORE") {
                } else if upper == "CAPABILITY" {
                    p.send("* CAPABILITY IMAP4rev1 UIDPLUS\r\n");
                } else if upper.starts_with("LIST") {
                    p.send("* LIST () \"/\" INBOX\r\n* LIST (\\Drafts) \"/\" Drafts\r\n");
                } else if upper.starts_with("SELECT") {
                    p.send(&format!(
                        "* {} EXISTS\r\n* OK [UIDVALIDITY 42] stable\r\n",
                        drafts.len()
                    ));
                } else if upper == "UID SEARCH UNDELETED" {
                    let uids: String = drafts.iter().map(|(u, _)| format!(" {u}")).collect();
                    p.send(&format!("* SEARCH{uids}\r\n"));
                } else if let Some(id) = upper.strip_prefix("UID SEARCH HEADER X-PICACHO-DRAFT ") {
                    if !searches.load(std::sync::atomic::Ordering::SeqCst) {
                        p.send(&format!("{tag} BAD not searchable\r\n"));
                        continue;
                    }
                    let id = id.trim_matches('"').to_ascii_lowercase();
                    let uids: String = drafts
                        .iter()
                        .filter(|(_, raw)| {
                            String::from_utf8_lossy(raw)
                                .to_ascii_lowercase()
                                .contains(&format!("x-picacho-draft: {id}"))
                        })
                        .map(|(u, _)| format!(" {u}"))
                        .collect();
                    p.send(&format!("* SEARCH{uids}\r\n"));
                } else if let Some(range) = upper.strip_prefix("UID SEARCH UID ") {
                    let from: u32 = range.trim_end_matches(":*").parse().unwrap();
                    let highest = drafts.iter().map(|(u, _)| *u).max();
                    let uids: String = drafts
                        .iter()
                        .map(|(u, _)| *u)
                        .filter(|u| *u >= from || Some(*u) == highest)
                        .map(|u| format!(" {u}"))
                        .collect();
                    p.send(&format!("* SEARCH{uids}\r\n"));
                } else if upper.starts_with("UID FETCH") {
                    let set = command.split(' ').nth(2).unwrap();
                    let wanted = super::protocol_tests::expand(set);
                    let headers_only = upper.contains("HEADER.FIELDS");
                    for (uid, raw) in drafts.iter().filter(|(u, _)| wanted.contains(u)) {
                        let data: Vec<u8> = if headers_only {
                            let text = String::from_utf8_lossy(raw);
                            let header: String = text
                                .lines()
                                .filter(|l| l.starts_with("X-Picacho-Draft"))
                                .map(|l| format!("{l}\r\n"))
                                .collect();
                            format!("{header}\r\n").into_bytes()
                        } else {
                            raw.clone()
                        };
                        let section = if headers_only {
                            "BODY[HEADER.FIELDS (X-PICACHO-DRAFT)]"
                        } else {
                            "BODY[]"
                        };
                        p.send(&format!(
                            "* {uid} FETCH (UID {uid} {section} {{{}}}\r\n",
                            data.len()
                        ));
                        p.send_bytes(&data);
                        p.send(")\r\n");
                    }
                } else if upper.starts_with("APPEND") {
                    assert!(command.contains("\\Draft"), "{command}");
                    drafts.push((next, literal));
                    next += 1;
                    if !raced {
                        raced = true;
                        drafts.push((next, racer.as_bytes().to_vec()));
                        next += 1;
                    }
                } else if let Some(set) = upper.strip_prefix("UID EXPUNGE ") {
                    let gone = super::protocol_tests::expand(set);
                    drafts.retain(|(u, _)| !gone.contains(u));
                } else if upper == "LOGOUT" {
                    p.send(&format!("* BYE\r\n{tag} OK done\r\n"));
                    break 'connections;
                } else {
                    panic!("Unexpected IMAP command: {command}");
                }
                p.ok(&tag);
            }
        }
    });
    let (b, mut a, path) = backend(&cert)?;
    a.incoming_port = port;
    let mine = Draft {
        id: "draft-here".into(),
        account: a.id.clone(),
        to: "ana@example.com".into(),
        bcc: "secret@example.com".into(),
        subject: "Written here".into(),
        body: "First version".into(),
        ..Draft::default()
    };
    b.store.save_draft(&mine)?;
    assert_eq!(b.sync_drafts(&a)?, 1, "the draft written elsewhere appears");
    let local = b.store.drafts(&a.id)?;
    assert_eq!(local.len(), 2);
    let phone = local.iter().find(|d| d.subject == "From my phone").unwrap();
    assert_eq!(phone.to, "bo@example.com");
    assert!(phone.body.contains("Written elsewhere."));
    assert_eq!(crate::sys::fs::read(&phone.attachments[0])?, b"hello");
    let uploaded = |drafts: &FixtureFolder| {
        drafts
            .lock()
            .unwrap()
            .iter()
            .filter(|(_, raw)| String::from_utf8_lossy(raw).contains("X-Picacho-Draft: draft-here"))
            .map(|(_, raw)| String::from_utf8_lossy(raw).into_owned())
            .collect::<Vec<_>>()
    };
    let copies = uploaded(&drafts);
    assert_eq!(copies.len(), 1);
    assert!(copies[0].contains("First version") && copies[0].contains("Bcc: secret@example.com"));
    // The other app's draft, saved at once with a higher UID, isn't taken
    // for Picacho's upload.
    let racer_uid = |drafts: &FixtureFolder| {
        drafts
            .lock()
            .unwrap()
            .iter()
            .find(|(_, raw)| raw.as_slice() == racer.as_bytes())
            .map(|(u, _)| *u)
    };
    let raced = racer_uid(&drafts).expect("the other app's draft is there");
    let remote = b.store.draft("draft-here")?.unwrap().remote.unwrap();
    assert_ne!(remote.uid, raced);
    // The next sync takes it in as a draft written elsewhere.
    assert_eq!(b.sync_drafts(&a)?, 1);
    assert_eq!(drafts.lock().unwrap().len(), 3);
    // Unchanged drafts aren't uploaded again; a new version replaces the
    // old, also on a server that can't search by header.
    b.sync_drafts(&a)?;
    assert_eq!(drafts.lock().unwrap().len(), 3);
    header_search.store(false, std::sync::atomic::Ordering::SeqCst);
    let mut edited = b.store.draft("draft-here")?.unwrap();
    edited.body = "Second version".into();
    b.store.save_draft(&edited)?;
    b.sync_drafts(&a)?;
    let copies = uploaded(&drafts);
    assert_eq!(copies.len(), 1);
    assert!(copies[0].contains("Second version"));
    assert_eq!(racer_uid(&drafts), Some(raced), "another app's draft stays");
    // Marked Encrypt: the server's copy is replaced by one sealed to your
    // OpenPGP key, its subject hidden too; it reads back on another device.
    let me = crate::manage::openpgp::test_key("QA <qa@example.com>", "");
    let mut ring = crate::manage::openpgp::Keyring::default();
    ring.import(&me.to_armored_string(Default::default())?, "")?;
    b.set_keyring(ring)?;
    let mut sealed = b.store.draft("draft-here")?.unwrap();
    sealed.encrypt = true;
    sealed.encrypt_subject = true;
    sealed.body = "Secret plans".into();
    b.store.save_draft(&sealed)?;
    b.sync_drafts(&a)?;
    let copies = uploaded(&drafts);
    assert_eq!(copies.len(), 1, "the readable copy is replaced");
    assert!(copies[0].contains("multipart/encrypted") && copies[0].contains("Subject: ..."));
    assert!(!copies[0].contains("Secret plans") && !copies[0].contains("Written here"));
    let sealed_uid = b.store.draft("draft-here")?.unwrap().remote.unwrap().uid;
    // Another device (here: this one, without its copy) opens it.
    b.store.delete_draft("draft-here")?;
    b.sync_drafts(&a)?;
    let back = b
        .store
        .drafts(&a.id)?
        .into_iter()
        .find(|d| d.subject == "Written here")
        .expect("the sealed draft opens");
    assert!(
        back.body.contains("Secret plans") && back.encrypt && back.encrypt_subject,
        "{back:?}"
    );
    assert_eq!(back.remote.as_ref().unwrap().uid, sealed_uid);
    // With S/MIME instead: sealed to your certificate, and read back.
    let mut certs = crate::manage::smime::Certificates::default();
    certs.import_identity(
        &crate::manage::smime::test_identity("qa@example.com", ""),
        "",
    )?;
    b.set_certificates(certs)?;
    let mut smime = back.clone();
    smime.smime = true;
    smime.body = "Certificate secret".into();
    b.store.save_draft(&smime)?;
    b.sync_drafts(&a)?;
    let copies = uploaded(&drafts);
    assert_eq!(copies.len(), 1);
    assert!(copies[0].contains("enveloped-data") && !copies[0].contains("Certificate secret"));
    b.store.delete_draft(&back.id)?;
    b.sync_drafts(&a)?;
    let back = b
        .store
        .drafts(&a.id)?
        .into_iter()
        .find(|d| d.subject == "Written here")
        .expect("the S/MIME draft opens");
    assert!(
        back.smime && back.encrypt && back.body.contains("Certificate secret"),
        "{back:?}"
    );
    // Deleted here: gone from the server.
    b.discard_draft(&phone.id)?;
    let saved_elsewhere = b
        .store
        .drafts(&a.id)?
        .into_iter()
        .find(|d| d.subject == "Saved elsewhere at once")
        .unwrap();
    b.discard_draft(&saved_elsewhere.id)?;
    b.sync_drafts(&a)?;
    assert_eq!(drafts.lock().unwrap().len(), 1);
    // Sent from another device: gone from here, as it was unchanged.
    drafts.lock().unwrap().clear();
    assert_eq!(b.sync_drafts(&a)?, 1);
    assert!(b.store.drafts(&a.id)?.is_empty());
    b.disconnect(&a.id);
    server.join().unwrap();
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// A fixture mailbox: (uid, message) pairs.
type FixtureFolder = std::sync::Arc<std::sync::Mutex<Vec<(u32, Vec<u8>)>>>;

/// One SMTP exchange with a fixture server, returning the commands it saw
/// and the message.
fn smtp_exchange(
    ehlo: &'static str,
    a: impl FnOnce(&mut Account),
    draft: Draft,
) -> Result<(Result<Vec<String>>, Vec<String>, String)> {
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let server = crate::sys::thread::spawn(move || {
        let mut commands = Vec::new();
        let mut message = Vec::new();
        let Ok((socket, _)) = listener.accept() else {
            return (commands, String::new());
        };
        socket
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        // Plain until STARTTLS, as on port 587.
        let mut plain = BufReader::new(socket);
        plain.get_mut().write_all(b"220 fixture ESMTP\r\n").unwrap();
        let mut line = String::new();
        plain.read_line(&mut line).unwrap();
        assert!(line.starts_with("EHLO"));
        plain
            .get_mut()
            .write_all(b"250-fixture\r\n250 STARTTLS\r\n")
            .unwrap();
        line.clear();
        plain.read_line(&mut line).unwrap();
        assert_eq!(line, "STARTTLS\r\n");
        plain.get_mut().write_all(b"220 go\r\n").unwrap();
        let mut r = BufReader::new(acceptor.accept(plain.into_inner()).unwrap());
        loop {
            line.clear();
            if r.read_line(&mut line).unwrap_or(0) == 0 {
                break;
            }
            commands.push(line.trim_end().to_owned());
            let reply: &str = if line.starts_with("EHLO") {
                ehlo
            } else if line.starts_with("AUTH") {
                "235 ok\r\n"
            } else if line.starts_with("MAIL") || line.starts_with("RCPT") {
                "250 ok\r\n"
            } else if line == "DATA\r\n" {
                r.get_mut().write_all(b"354 go\r\n").unwrap();
                loop {
                    let mut data = Vec::new();
                    r.read_until(b'\n', &mut data).unwrap();
                    if data == b".\r\n" {
                        break;
                    }
                    message.extend(data);
                }
                "250 queued\r\n"
            } else if line == "QUIT\r\n" {
                r.get_mut().write_all(b"221 bye\r\n").unwrap();
                break;
            } else {
                "500 what\r\n"
            };
            r.get_mut().write_all(reply.as_bytes()).unwrap();
        }
        (commands, String::from_utf8_lossy(&message).into_owned())
    });
    let (b, mut account, path) = backend(&cert)?;
    account.provider = Provider::Pop3;
    account.smtp_port = port;
    a(&mut account);
    let draft = Draft {
        account: account.id.clone(),
        ..draft
    };
    let attachment = path.join("dot.png");
    crate::sys::fs::write(&attachment, b"\x89PNG")?;
    let draft = Draft {
        attachments: vec![attachment],
        ..draft
    };
    let result = b.send_noting(&account, &draft);
    let (commands, message) = server.join().unwrap();
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok((result, commands, message))
}

/// The server's SIZE limit is read and kept to; delivery receipts (DSN),
/// read receipts, Reply-To and attachment types go out as asked.
#[test]
fn smtp_limits_receipts_and_reply_to() -> Result<()> {
    let draft = Draft {
        id: "receipts".into(),
        to: "ana@example.com".into(),
        subject: "Receipts".into(),
        body: "Hello".into(),
        reply_to: "Desk <desk@example.com>".into(),
        ..Draft::default()
    };
    let (result, commands, message) = smtp_exchange(
        "250-fixture\r\n250-SIZE 10000000\r\n250-DSN\r\n250 AUTH PLAIN\r\n",
        |a| {
            a.read_receipts = true;
            a.delivery_receipts = true;
            a.username = "qa-login".into();
        },
        draft.clone(),
    )?;
    assert!(result?.is_empty());
    let mail = commands
        .iter()
        .find(|c| c.starts_with("MAIL FROM"))
        .unwrap();
    assert!(
        mail.contains("SIZE=") && mail.contains("RET=HDRS") && mail.contains("ENVID=receipts"),
        "{mail}"
    );
    // RFC 4954 §5: signed in, MAIL FROM names who submits.
    assert!(mail.contains(" AUTH=qa@example.com"), "{mail}");
    let rcpt = commands.iter().find(|c| c.starts_with("RCPT TO")).unwrap();
    assert!(rcpt.contains("NOTIFY=SUCCESS,FAILURE,DELAY"), "{rcpt}");
    let auth = commands
        .iter()
        .find(|c| c.starts_with("AUTH PLAIN"))
        .unwrap();
    use base64::Engine;
    let credentials = base64::engine::general_purpose::STANDARD
        .decode(auth.split(' ').nth(2).unwrap())
        .unwrap();
    assert!(String::from_utf8_lossy(&credentials).contains("qa-login"));
    assert!(
        message.contains("Reply-To: Desk <desk@example.com>"),
        "{message}"
    );
    assert!(message.contains("Disposition-Notification-To: <qa@example.com>"));
    assert!(message.contains("Content-Type: image/png"), "{message}");
    // Too large for the server: refused before anything is sent.
    let (result, commands, _) = smtp_exchange(
        "250-fixture\r\n250-SIZE 100\r\n250 AUTH PLAIN\r\n",
        |_| {},
        draft.clone(),
    )?;
    let refused = result.unwrap_err();
    assert!(
        format!("{refused:#}").contains("accepts up to"),
        "{refused:#}"
    );
    assert!(!commands.iter().any(|c| c.starts_with("MAIL")));
    // Receipts asked for where the server can't: sent anyway, with a note.
    let (result, commands, _) = smtp_exchange(
        "250-fixture\r\n250 AUTH PLAIN\r\n",
        |a| a.delivery_receipts = true,
        draft,
    )?;
    assert!(result?[0].contains("delivery receipts"));
    assert!(!commands.iter().any(|c| c.contains("NOTIFY")));
    Ok(())
}

/// The inbox watch waits in IDLE and reports what the server announces,
/// then ends promptly when stopped.
#[test]
fn idle_reports_new_mail() -> Result<()> {
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    // How many IDLEs the server has had, for the test to check.
    let idles = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let counted = idles.clone();
    let server = crate::sys::thread::spawn(move || {
        let mut seen = Vec::new();
        let Some(mut p) = Peer::accept(&listener, &acceptor) else {
            return seen;
        };
        while let Some((tag, command, _)) = p.command() {
            let upper = command.to_ascii_uppercase();
            seen.push(command.clone());
            if upper == "CAPABILITY" {
                p.send("* CAPABILITY IMAP4rev1 IDLE\r\n");
            } else if upper.starts_with("EXAMINE") {
                p.send("* 1 EXISTS\r\n* OK [UIDVALIDITY 42] stable\r\n");
            } else if upper == "IDLE" {
                p.send("+ idling\r\n");
                let n = counted.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
                crate::sys::thread::sleep(Duration::from_millis(200));
                if n == 1 {
                    // A keepalive in this server's words: no new mail.
                    p.send("* OK Still connected\r\n");
                } else if n == 2 {
                    p.send("* 2 EXISTS\r\n");
                }
                // Waits for DONE (or the client going away).
                match p.line() {
                    Some(done) => {
                        seen.push(done.trim_end().to_owned());
                        p.ok(&tag);
                    }
                    None => break,
                }
                continue;
            } else if upper == "LOGOUT" {
                p.send(&format!("* BYE\r\n{tag} OK done\r\n"));
                break;
            }
            p.ok(&tag);
        }
        seen
    });
    let (b, mut a, path) = backend(&cert)?;
    a.incoming_port = port;
    let b = Arc::new(b);
    let (tx, rx) = std::sync::mpsc::channel();
    b.watch_inbox(&a, move |_| {
        let _ = tx.send(());
    });
    rx.recv_timeout(Duration::from_secs(10))
        .expect("the new mail was reported");
    assert!(
        idles.load(std::sync::atomic::Ordering::SeqCst) >= 2,
        "the keepalive wasn't reported as new mail"
    );
    assert_eq!(b.watching(), [a.id.clone()]);
    let started = web_time::Instant::now();
    b.stop_watching(&a.id);
    let seen = server.join().unwrap();
    assert!(
        started.elapsed() < Duration::from_secs(5),
        "stopping waits for nothing"
    );
    assert!(seen.contains(&"EXAMINE \"INBOX\"".to_owned()), "{seen:?}");
    assert!(seen.iter().filter(|c| *c == "IDLE").count() >= 1);
    assert!(
        seen.contains(&"DONE".to_owned()),
        "the first IDLE ended to report: {seen:?}"
    );
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// Attachments of a server draft that share a name are each kept, as
/// their own files.
#[test]
fn same_named_attachments_get_their_own_files() {
    let mut used = std::collections::HashSet::new();
    assert_eq!(distinct_name("scan.pdf", &mut used), "scan.pdf");
    assert_eq!(distinct_name("Scan.PDF", &mut used), "Scan (2).PDF");
    assert_eq!(distinct_name("scan.pdf", &mut used), "scan (3).pdf");
    assert_eq!(distinct_name("notes", &mut used), "notes");
    assert_eq!(distinct_name("notes", &mut used), "notes (2)");
}

/// What a scripted SMTP server saw: its commands, the message, and how the
/// sign-in went.
struct SmtpSeen {
    commands: Vec<String>,
    message: Vec<u8>,
    signed_in: bool,
}

/// A server offering `ehlo` after STARTTLS. With PIPELINING it answers MAIL
/// only once it has read `recipients` RCPTs as well, as a client that
/// pipelines sends them; one that waits for each reply stalls and fails.
fn scripted_smtp(
    ehlo: &'static str,
    recipients: usize,
    a: impl FnOnce(&mut Account),
    draft: Draft,
) -> Result<(Result<Vec<String>>, SmtpSeen)> {
    scripted_smtp_with(ehlo, recipients, a, draft, |b, a, d| b.send_noting(a, d))
}

/// As `scripted_smtp`, sending with `send` (the draft is saved first).
fn scripted_smtp_with<T>(
    ehlo: &'static str,
    recipients: usize,
    a: impl FnOnce(&mut Account),
    draft: Draft,
    send: impl FnOnce(&Backend, &Account, &Draft) -> Result<T>,
) -> Result<(Result<T>, SmtpSeen)> {
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let pipelining = ehlo.contains("PIPELINING");
    let server = crate::sys::thread::spawn(move || {
        let mut seen = SmtpSeen {
            commands: Vec::new(),
            message: Vec::new(),
            signed_in: false,
        };
        let Ok((socket, _)) = listener.accept() else {
            return seen;
        };
        socket
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        let mut plain = BufReader::new(socket);
        plain.get_mut().write_all(b"220 fixture ESMTP\r\n").unwrap();
        let mut line = String::new();
        plain.read_line(&mut line).unwrap();
        plain
            .get_mut()
            .write_all(b"250-fixture\r\n250 STARTTLS\r\n")
            .unwrap();
        line.clear();
        plain.read_line(&mut line).unwrap();
        plain.get_mut().write_all(b"220 go\r\n").unwrap();
        let mut r = BufReader::new(acceptor.accept(plain.into_inner()).unwrap());
        let next = |r: &mut BufReader<native_tls::TlsStream<TcpStream>>| -> Option<String> {
            let mut line = String::new();
            (r.read_line(&mut line).unwrap_or(0) > 0).then(|| line.trim_end().to_owned())
        };
        use base64::Engine as _;
        let b64 = base64::engine::general_purpose::STANDARD;
        while let Some(command) = next(&mut r) {
            seen.commands.push(command.clone());
            let reply: String = if command.starts_with("EHLO") {
                ehlo.into()
            } else if command == "AUTH CRAM-MD5" {
                let challenge = "<1896.697170952@fixture>";
                write!(r.get_mut(), "334 {}\r\n", b64.encode(challenge)).unwrap();
                let answer = b64.decode(next(&mut r).unwrap()).unwrap();
                let answer = String::from_utf8(answer).unwrap();
                use hmac::{KeyInit, Mac};
                let mut mac =
                    <hmac::Hmac<md5::Md5> as KeyInit>::new_from_slice(b"fixture-password").unwrap();
                mac.update(challenge.as_bytes());
                let digest: String = mac
                    .finalize()
                    .into_bytes()
                    .iter()
                    .map(|b| format!("{b:02x}"))
                    .collect();
                seen.signed_in = answer == format!("qa@example.com {digest}");
                if seen.signed_in {
                    "235 ok\r\n"
                } else {
                    "535 no\r\n"
                }
                .into()
            } else if command == "AUTH LOGIN" {
                r.get_mut().write_all(b"334 VXNlcm5hbWU6\r\n").unwrap();
                let user = b64.decode(next(&mut r).unwrap()).unwrap();
                r.get_mut().write_all(b"334 UGFzc3dvcmQ6\r\n").unwrap();
                let password = b64.decode(next(&mut r).unwrap()).unwrap();
                seen.signed_in = user == b"qa@example.com" && password == b"fixture-password";
                if seen.signed_in {
                    "235 ok\r\n"
                } else {
                    "535 no\r\n"
                }
                .into()
            } else if command.starts_with("AUTH PLAIN") {
                seen.signed_in = true;
                "235 ok\r\n".into()
            } else if command.starts_with("MAIL") {
                if pipelining {
                    for _ in 0..recipients {
                        let rcpt = next(&mut r).unwrap();
                        assert!(rcpt.starts_with("RCPT"), "{rcpt}");
                        seen.commands.push(rcpt);
                    }
                    "250 ok\r\n".repeat(recipients + 1)
                } else {
                    "250 ok\r\n".into()
                }
            } else if command.starts_with("RCPT") {
                "250 ok\r\n".into()
            } else if let Some(size) = command.strip_prefix("BDAT ") {
                let n: usize = size.split(' ').next().unwrap().parse().unwrap();
                let mut chunk = vec![0; n];
                r.read_exact(&mut chunk).unwrap();
                seen.message.extend(chunk);
                "250 chunk ok\r\n".into()
            } else if command == "DATA" {
                r.get_mut().write_all(b"354 go\r\n").unwrap();
                loop {
                    let mut data = Vec::new();
                    r.read_until(b'\n', &mut data).unwrap();
                    if data == b".\r\n" {
                        break;
                    }
                    if data.starts_with(b"..") {
                        data.remove(0);
                    }
                    seen.message.extend(data);
                }
                "250 queued\r\n".into()
            } else if command == "QUIT" {
                r.get_mut().write_all(b"221 bye\r\n").unwrap();
                break;
            } else {
                "500 what\r\n".into()
            };
            r.get_mut().write_all(reply.as_bytes()).unwrap();
        }
        seen
    });
    let (b, mut account, path) = backend(&cert)?;
    account.provider = Provider::Pop3;
    account.smtp_port = port;
    a(&mut account);
    let draft = Draft {
        account: account.id.clone(),
        ..draft
    };
    b.store.save_draft(&draft)?;
    let result = send(&b, &account, &draft);
    let seen = server.join().unwrap();
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok((result, seen))
}

/// PIPELINING sends the sender and recipients at once, CHUNKING sends the
/// message in BDAT chunks without dot-stuffing, REQUIRETLS goes with MAIL
/// when asked for (and nothing is sent where it isn't offered), and the
/// best sign-in the server offers is used: CRAM-MD5 when it's all there is,
/// LOGIN before it.
#[test]
fn smtp_pipelining_chunking_requiretls_and_sign_in_methods() -> Result<()> {
    let draft = Draft {
        id: "modern".into(),
        to: "ana@example.com, bo@example.com".into(),
        subject: "Pipelined".into(),
        body: ".A line starting with a dot".into(),
        ..Draft::default()
    };
    let (result, seen) = scripted_smtp(
        "250-fixture\r\n250-PIPELINING\r\n250-CHUNKING\r\n250-REQUIRETLS\r\n250 AUTH CRAM-MD5\r\n",
        2,
        |a| a.require_tls = true,
        draft.clone(),
    )?;
    result?;
    assert!(seen.signed_in, "{:?}", seen.commands);
    let mail = seen
        .commands
        .iter()
        .find(|c| c.starts_with("MAIL"))
        .unwrap();
    assert!(mail.ends_with(" REQUIRETLS"), "{mail}");
    assert!(
        seen.commands
            .iter()
            .any(|c| c.starts_with("BDAT ") && c.ends_with(" LAST"))
    );
    assert!(!seen.commands.iter().any(|c| c == "DATA"));
    let message = String::from_utf8_lossy(&seen.message);
    assert!(message.contains("Subject: Pipelined"), "{message}");
    // BDAT sends the message as it is: the dot isn't doubled.
    assert!(message.contains("\r\n.A line starting"), "{message}");
    // Encryption all the way asked for, where the server can't promise it.
    let (result, seen) = scripted_smtp(
        "250-fixture\r\n250 AUTH PLAIN\r\n",
        1,
        |a| a.require_tls = true,
        draft.clone(),
    )?;
    assert!(format!("{:#}", result.unwrap_err()).contains("REQUIRETLS"));
    assert!(!seen.commands.iter().any(|c| c.starts_with("MAIL")));
    // An older server: one command at a time, DATA, and LOGIN over CRAM-MD5.
    let (result, seen) = scripted_smtp(
        "250-fixture\r\n250 AUTH CRAM-MD5 LOGIN\r\n",
        2,
        |_| {},
        draft,
    )?;
    result?;
    assert!(seen.signed_in);
    assert!(
        seen.commands.contains(&"AUTH LOGIN".to_owned()),
        "{:?}",
        seen.commands
    );
    assert!(seen.commands.iter().any(|c| c == "DATA"));
    assert!(String::from_utf8_lossy(&seen.message).contains("\r\n.A line starting"));
    Ok(())
}

/// Copies for Sent that couldn't be saved when a message went out wait and
/// are saved with a later check: one already there (found by Message-ID)
/// isn't saved twice, and one the server refuses waits for the next try.
#[test]
fn sent_copies_that_failed_are_saved_later_once() -> Result<()> {
    use std::sync::{Arc, Mutex};
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let sent: FixtureFolder = Arc::new(Mutex::new(vec![(
        1,
        b"Message-ID: <first@example.com>\r\nSubject: Already here\r\n\r\nHi\r\n".to_vec(),
    )]));
    let folder = sent.clone();
    let server = crate::sys::thread::spawn(move || {
        let mut appends = 0;
        let mut connections = 0;
        while connections < 2 {
            let Some(mut p) = Peer::accept(&listener, &acceptor) else {
                break;
            };
            connections += 1;
            while let Some((tag, command, literal)) = p.command() {
                let upper = command.to_ascii_uppercase();
                let mut sent = folder.lock().unwrap();
                if upper.starts_with("LOGIN") {
                } else if upper == "CAPABILITY" {
                    p.send("* CAPABILITY IMAP4rev1 UIDPLUS\r\n");
                } else if upper.starts_with("LIST") {
                    // No Drafts folder: the draft sync stops after the copies.
                    p.send("* LIST () \"/\" INBOX\r\n* LIST (\\Sent) \"/\" Sent\r\n");
                } else if upper.starts_with("SELECT") {
                    p.send(&format!(
                        "* {} EXISTS\r\n* OK [UIDVALIDITY 7] stable\r\n",
                        sent.len()
                    ));
                } else if let Some(id) = upper.strip_prefix("UID SEARCH HEADER MESSAGE-ID ") {
                    let id = id.trim_matches('"').to_ascii_lowercase();
                    let uids: String = sent
                        .iter()
                        .filter(|(_, raw)| {
                            String::from_utf8_lossy(raw)
                                .to_ascii_lowercase()
                                .contains(&id)
                        })
                        .map(|(u, _)| format!(" {u}"))
                        .collect();
                    p.send(&format!("* SEARCH{uids}\r\n"));
                } else if upper.starts_with("APPEND") {
                    appends += 1;
                    // The first try fails, as a full mailbox or a dropped
                    // connection would.
                    if appends == 1 {
                        p.send(&format!("{tag} NO [OVERQUOTA] try later\r\n"));
                        continue;
                    }
                    assert!(command.contains("\\Seen"), "{command}");
                    let uid = sent.len() as u32 + 1;
                    sent.push((uid, literal));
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
    b.queue_sent_copy(
        &a.id,
        b"Message-ID: <first@example.com>\r\nSubject: Already here\r\n\r\nHi\r\n",
    )?;
    b.queue_sent_copy(
        &a.id,
        b"Message-ID: <second@example.com>\r\nSubject: New\r\n\r\nHello\r\n",
    )?;
    assert_eq!(b.queued_sent_copies(&a.id), 2);
    b.sync_drafts(&a)?;
    // The first was there already; the second was refused and waits.
    assert_eq!(b.queued_sent_copies(&a.id), 1);
    assert_eq!(sent.lock().unwrap().len(), 1);
    b.disconnect(&a.id);
    b.sync_drafts(&a)?;
    assert_eq!(b.queued_sent_copies(&a.id), 0);
    let saved = sent.lock().unwrap();
    assert_eq!(saved.len(), 2);
    assert!(String::from_utf8_lossy(&saved[1].1).contains("<second@example.com>"));
    drop(saved);
    b.disconnect(&a.id);
    server.join().unwrap();
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// A sending address with its own outgoing server sends through it, signed
/// in with its own name, as itself; the mailbox's server isn't used.
#[test]
fn other_addresses_send_through_their_own_server() -> Result<()> {
    let draft = Draft {
        id: "as-desk".into(),
        to: "ana@example.com".into(),
        subject: "From the desk".into(),
        body: "Hello".into(),
        identity: "desk".into(),
        ..Draft::default()
    };
    let (result, seen) = scripted_smtp(
        "250-fixture\r\n250 AUTH PLAIN\r\n",
        1,
        |a| {
            a.identities = vec![crate::manage::model::Identity {
                id: "desk".into(),
                email: "desk@shop.example".into(),
                name: "Shop Desk".into(),
                reply_to: String::new(),
                smtp: Some(crate::manage::model::OutgoingServer {
                    host: "localhost".into(),
                    port: a.smtp_port,
                    username: "desk-login".into(),
                    tls: None,
                }),
                ..Default::default()
            }];
            // Nothing listens here: the mailbox's server mustn't be used.
            a.smtp_port = 1;
        },
        draft,
    )?;
    result?;
    use base64::Engine as _;
    let auth = seen
        .commands
        .iter()
        .find(|c| c.starts_with("AUTH PLAIN "))
        .unwrap();
    let credentials = base64::engine::general_purpose::STANDARD
        .decode(auth.split(' ').nth(2).unwrap())
        .unwrap();
    assert_eq!(credentials, b"\0desk-login\0fixture-password");
    let mail = seen
        .commands
        .iter()
        .find(|c| c.starts_with("MAIL"))
        .unwrap();
    assert!(mail.starts_with("MAIL FROM:<desk@shop.example>"), "{mail}");
    let message = String::from_utf8_lossy(&seen.message);
    assert!(
        message.contains("desk@shop.example") && !message.contains("qa@example.com"),
        "{message}"
    );
    Ok(())
}

/// Sending addresses are kept with their account; the account's own
/// address, a duplicate or an invalid one isn't taken.
#[test]
fn sending_addresses_are_saved_and_removed() -> Result<()> {
    use crate::manage::model::Identity;
    let (b, a, path) = backend(&[])?;
    b.store.save_account(&a)?;
    let desk = Identity {
        id: "desk".into(),
        email: " desk@shop.example ".into(),
        name: "Shop Desk".into(),
        ..Identity::default()
    };
    let saved = b.save_identity(&a.id, desk.clone(), None)?;
    assert_eq!(saved.identities.len(), 1);
    assert_eq!(saved.identities[0].email, "desk@shop.example");
    let stored = b
        .store
        .accounts()?
        .into_iter()
        .find(|x| x.id == a.id)
        .unwrap();
    assert_eq!(stored.identities, saved.identities);
    // Changing it keeps one.
    let renamed = Identity {
        name: "Front Desk".into(),
        ..desk.clone()
    };
    assert_eq!(
        b.save_identity(&a.id, renamed, None)?.identities[0].name,
        "Front Desk"
    );
    for wrong in [
        Identity {
            id: "x".into(),
            email: "DESK@shop.example".into(),
            ..Identity::default()
        },
        Identity {
            id: "y".into(),
            email: a.email.clone(),
            ..Identity::default()
        },
        Identity {
            id: "z".into(),
            email: "not an address".into(),
            ..Identity::default()
        },
    ] {
        assert!(b.save_identity(&a.id, wrong, None).is_err());
    }
    assert!(b.remove_identity(&a.id, "desk")?.identities.is_empty());
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// A server listing MOVE, UIDPLUS, ESEARCH, NAMESPACE, SPECIAL-USE and
/// LIST-STATUS: searches go by ESEARCH; the listing brings each folder's
/// counters, subscriptions and a shared namespace's folders; moved and
/// saved mail is placed under the UIDs the server gave it (COPYUID,
/// APPENDUID).
#[test]
fn listing_subscriptions_shared_folders_and_new_uids() -> Result<()> {
    listing_fixture(
        "* CAPABILITY IMAP4rev1 CONDSTORE MOVE UIDPLUS ESEARCH ENABLE NAMESPACE SPECIAL-USE LIST-STATUS\r\n",
    )
}

/// The same from a server speaking only IMAP4rev2, whose base protocol has
/// all of those without listing them.
#[test]
fn imap4rev2_only_servers_get_the_same() -> Result<()> {
    listing_fixture("* CAPABILITY IMAP4rev2 CONDSTORE\r\n")
}

fn listing_fixture(capabilities: &'static str) -> Result<()> {
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let server = crate::sys::thread::spawn(move || {
        let mut seen = Vec::new();
        let Some(mut p) = Peer::accept(&listener, &acceptor) else {
            return seen;
        };
        while let Some((tag, command, literal)) = p.command() {
            let upper = command.to_ascii_uppercase();
            seen.push(command.clone());
            if upper == "CAPABILITY" {
                p.send(capabilities);
            } else if upper == "NAMESPACE" {
                // RFC 2342 §5.4: a second personal namespace, with its
                // own delimiter, listed apart.
                p.send("* NAMESPACE ((\"\" \"/\")(\"#mh/\" \".\")) ((\"Other Users/\" \"/\")) ((\"Shared/\" \"/\"))\r\n");
            } else if upper.starts_with("LIST \"\" \"*\"") {
                assert_eq!(
                    command,
                    "LIST \"\" \"*\" RETURN (SPECIAL-USE SUBSCRIBED STATUS (UIDVALIDITY UIDNEXT MESSAGES HIGHESTMODSEQ))"
                );
                p.send("* LIST (\\Subscribed) \"/\" INBOX\r\n");
                p.send("* STATUS INBOX (UIDVALIDITY 77 UIDNEXT 9 MESSAGES 3 HIGHESTMODSEQ 40)\r\n");
                p.send("* LIST (\\Sent \\Subscribed) \"/\" Sent\r\n");
                p.send("* LIST (\\Subscribed) \"/\" Receipts\r\n");
                p.send("* STATUS Receipts (UIDVALIDITY 77 UIDNEXT 101 MESSAGES 4 HIGHESTMODSEQ 12)\r\n");
                p.send("* LIST () \"/\" Old\r\n");
                p.send("* LIST (\\HasChildren) \"/\" Projects\r\n");
                p.send("* LIST (\\Subscribed) \"/\" Projects/2026\r\n");
            } else if upper == "LIST (SUBSCRIBED RECURSIVEMATCH) \"\" \"*\"" {
                // RFC 5258 §3.5: a folder holding subscribed ones, itself
                // not subscribed, comes with CHILDINFO.
                p.send("* LIST (\\Subscribed) \"/\" INBOX\r\n");
                p.send("* LIST () \"/\" Projects (\"CHILDINFO\" (\"SUBSCRIBED\"))\r\n");
                p.send("* LIST (\\Subscribed) \"/\" Projects/2026\r\n");
                p.send("* LIST (\\Subscribed) \"/\" Receipts\r\n");
            } else if upper.starts_with("LIST \"\" \"SHARED/*\"") {
                p.send("* LIST (\\Noselect) \"/\" Shared\r\n");
                p.send("* LIST (\\Noselect) \"/\" Shared/team\r\n");
                p.send("* LIST (\\Subscribed) \"/\" Shared/team/Projects\r\n");
            } else if upper.starts_with("LIST \"\" \"#MH/*\"") {
                p.send("* LIST (\\Subscribed) \".\" \"#mh/inbox.drafts\"\r\n");
            } else if upper.starts_with("LIST \"\" \"OTHER USERS/*\"") {
            } else if upper.starts_with("SELECT") {
                p.send(
                    "* 3 EXISTS\r\n* OK [UIDVALIDITY 77] stable\r\n* OK [HIGHESTMODSEQ 40] ok\r\n",
                );
            } else if upper.starts_with("UID MOVE") {
                p.send("* OK [COPYUID 77 7 101] Moved\r\n* 1 EXPUNGE\r\n");
            } else if upper.starts_with("UID SEARCH") {
                assert!(upper.starts_with("UID SEARCH RETURN (ALL) "), "{command}");
                p.send(&format!("* ESEARCH (TAG \"{tag}\") UID\r\n"));
            } else if upper.starts_with("APPEND") {
                assert!(!literal.is_empty());
                p.send(&format!("{tag} OK [APPENDUID 77 55] Saved\r\n"));
                continue;
            } else if upper == "LOGOUT" {
                p.send(&format!("* BYE\r\n{tag} OK done\r\n"));
                break;
            } else if !upper.starts_with("LOGIN") && !upper.starts_with("NOOP") {
                panic!("Unexpected IMAP command: {command}");
            }
            p.ok(&tag);
        }
        seen
    });
    let (b, mut a, path) = backend(&cert)?;
    a.incoming_port = port;
    a.sync.subscribed_only = true;
    let (folders, shown) = b.with_imap(&a, |c| {
        let names = c.names(true)?;
        Ok((custom_folders(names), shown_folders(names)))
    })?;
    let listed: Vec<(&str, &str, usize, Option<bool>)> = folders
        .iter()
        .map(|f| (f.name.as_str(), f.label.as_str(), f.depth, f.subscribed))
        .collect();
    // "Old" isn't subscribed: listed for the window to leave out (and
    // Settings to offer), but neither checked nor searched; the shared
    // folder sits at the top, naming the path to it, its parents being
    // placeholders. "Projects" isn't subscribed but holds a folder that
    // is (RECURSIVEMATCH's CHILDINFO): shown, to hold it.
    assert_eq!(
        listed,
        [
            // Shown with "/" between levels, whatever the delimiter.
            ("#mh/inbox.drafts", "#mh/inbox/drafts", 0, Some(true)),
            ("Old", "Old", 0, Some(false)),
            ("Projects", "Projects", 0, Some(false)),
            ("Projects/2026", "2026", 1, Some(true)),
            ("Receipts", "Receipts", 0, Some(true)),
            (
                "Shared/team/Projects",
                "Shared/team/Projects",
                0,
                Some(true)
            )
        ]
    );
    let shown: Vec<&str> = shown.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(
        shown,
        [
            "#mh/inbox.drafts",
            "Projects",
            "Projects/2026",
            "Receipts",
            "Shared/team/Projects"
        ]
    );
    // The listing's counters tell an unchanged folder from a changed one.
    b.store.save_mailbox_state(
        &a.id,
        "Receipts",
        Some(&crate::manage::store::MailboxState {
            validity: 77,
            uid_next: 101,
            exists: 4,
            modseq: Some(12),
            days: a.sync.days,
            ..Default::default()
        }),
    )?;
    assert!(b.with_imap(&a, |c| Ok(b.unchanged(c, &a, "Receipts")))?);
    assert!(!b.with_imap(&a, |c| Ok(b.unchanged(c, &a, "INBOX")))?);
    // A moved message shows in its new folder under its new UID.
    let moved = Mail {
        id: format!("{}:INBOX:77:7", a.id),
        account: a.id.as_str().into(),
        folder: Folder::Inbox,
        remote_folder: "INBOX".into(),
        uid: 7,
        subject: "Receipt".into(),
        ..Mail::default()
    };
    b.store.save_messages(std::slice::from_ref(&moved))?;
    b.change(&a, &moved, Change::MoveTo("Receipts".into()))?;
    assert!(b.store.message(&moved.id)?.is_none());
    let placed = b
        .store
        .message(&format!("{}:Receipts:77:101", a.id))?
        .expect("placed under its new UID");
    assert_eq!(
        (placed.uid, placed.remote_folder.as_str()),
        (101, "Receipts")
    );
    assert_eq!(placed.subject, "Receipt");
    // A sent copy saved in Sent is there at once, searched for by ESEARCH.
    let raw = b"From: qa@example.com\r\nTo: r@example.com\r\nSubject: Sent copy\r\nMessage-ID: <sent@example.com>\r\nDate: Sat, 24 Oct 2026 10:00:00 +0000\r\n\r\nHello.\r\n";
    b.with_imap(&a, |c| b.file_sent_copy(c, &a, raw))?;
    let sent = b
        .store
        .message(&format!("{}:Sent:77:55", a.id))?
        .expect("saved under its new UID");
    assert_eq!(sent.folder, Folder::Sent);
    assert!(!sent.unread);
    b.disconnect(&a.id);
    let seen = server.join().unwrap();
    assert!(
        seen.iter().any(|c| c == "UID MOVE 7 \"Receipts\""),
        "{seen:?}"
    );
    assert!(!seen.iter().any(|c| c.starts_with("ENABLE")), "{seen:?}");
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// A server offering UIDONLY (RFC 9586) has it turned on where the IMAP
/// parser reads its UIDFETCH replies (Picacho-Patches' imap-codec patch
/// 0007), and not otherwise: sync, flag changes and deletion work either
/// way, never naming a message by sequence number.
#[test]
fn uidonly_is_enabled_only_where_uidfetch_is_read() -> Result<()> {
    uidonly_fixture(crate::sync::transport::reads_uidfetch())
}

/// With UIDONLY on, messages come back as UIDFETCH (numbered by UID,
/// without a UID item) and removals as VANISHED.
#[test]
fn uidonly_servers_report_messages_by_uid() -> Result<()> {
    assert!(crate::sync::transport::reads_uidfetch());
    uidonly_fixture(true)
}

fn uidonly_fixture(expect_uidonly: bool) -> Result<()> {
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let server = crate::sys::thread::spawn(move || {
        let mut seen = Vec::new();
        let mut uidonly = false;
        'connections: while let Some(mut p) = Peer::accept(&listener, &acceptor) {
            while let Some((tag, command, _)) = p.command() {
                let upper = command.to_ascii_uppercase();
                seen.push(command.clone());
                // UIDONLY refuses anything numbered by sequence (RFC 9586 §3).
                let numbered = ["FETCH ", "STORE ", "SEARCH ", "COPY ", "MOVE "]
                    .iter()
                    .any(|c| upper.starts_with(c));
                if uidonly && numbered {
                    p.send(&format!("{tag} BAD [UIDREQUIRED] Use UIDs\r\n"));
                    continue;
                }
                if upper.starts_with("LOGIN") {
                } else if upper == "CAPABILITY" {
                    p.send("* CAPABILITY IMAP4rev1 ENABLE UIDONLY UIDPLUS\r\n");
                } else if upper.starts_with("ENABLE ") {
                    if upper.split_ascii_whitespace().any(|w| w == "UIDONLY") {
                        uidonly = true;
                        p.send("* ENABLED UIDONLY\r\n");
                    }
                } else if upper.starts_with("LIST") {
                    p.send("* LIST () \"/\" INBOX\r\n");
                } else if upper.starts_with("SELECT") {
                    p.send(
                        "* 1 EXISTS\r\n* OK [UIDVALIDITY 42] stable\r\n* OK [UIDNEXT 8] next\r\n",
                    );
                } else if upper.starts_with("UID SEARCH") {
                    p.send("* SEARCH 7\r\n");
                } else if upper.starts_with("UID FETCH") {
                    let header = if upper.contains("HEADER") {
                        format!(
                            " RFC822.SIZE 100 BODY[HEADER] {{{}}}\r\n{HEADER}",
                            HEADER.len()
                        )
                    } else {
                        String::new()
                    };
                    p.send(&if uidonly {
                        format!("* 7 UIDFETCH (FLAGS (\\Seen){header})\r\n")
                    } else {
                        format!("* 1 FETCH (UID 7 FLAGS (\\Seen){header})\r\n")
                    });
                } else if upper.starts_with("UID STORE") {
                    // Reported back although SILENT, as another app's
                    // change could be.
                    p.send(if uidonly {
                        "* 7 UIDFETCH (FLAGS ())\r\n"
                    } else {
                        "* 1 FETCH (UID 7 FLAGS ())\r\n"
                    });
                } else if upper.starts_with("UID EXPUNGE") {
                    p.send(if uidonly {
                        "* VANISHED 7\r\n"
                    } else {
                        "* 1 EXPUNGE\r\n"
                    });
                } else if upper == "LOGOUT" {
                    p.send(&format!("* BYE\r\n{tag} OK done\r\n"));
                    break 'connections;
                } else if !upper.starts_with("NOOP") {
                    panic!("Unexpected IMAP command: {command}");
                }
                p.ok(&tag);
            }
        }
        (seen, uidonly)
    });
    let (b, mut a, path) = backend(&cert)?;
    a.incoming_port = port;
    let synced = b.sync(&a, Folder::Inbox, 300)?;
    assert_eq!(synced.len(), 1);
    let m = &synced[0];
    assert_eq!((m.uid, m.subject.as_str(), m.unread), (7, "Receipt", false));
    let m = b.change(&a, m, Change::Read(false))?;
    assert!(m.unread);
    b.delete_forever(&a, std::slice::from_ref(&m))?;
    assert!(b.store.message(&m.id)?.is_none());
    b.disconnect(&a.id);
    let (seen, uidonly) = server.join().unwrap();
    assert_eq!(uidonly, expect_uidonly, "{seen:?}");
    assert!(seen.iter().any(|c| c == "UID EXPUNGE 7"), "{seen:?}");
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// A scheduled message handed to a server with FUTURERELEASE goes now,
/// held until its time (HOLDUNTIL, RFC 4865 §4), or for as long (HOLDFOR)
/// where that time is at the edge of what the server holds; one the
/// server can't hold that long stays scheduled here, with nothing sent.
#[test]
fn scheduled_mail_is_handed_to_a_server_that_holds_it() -> Result<()> {
    let at = chrono::Utc::now().timestamp() + 3600;
    let draft = Draft {
        id: "later".into(),
        to: "ana@example.com".into(),
        subject: "Tomorrow".into(),
        body: "Hello.".into(),
        send_at: Some(at),
        ..Default::default()
    };
    let (handed, seen) = scripted_smtp_with(
        "250-fixture\r\n250-FUTURERELEASE 604800 2030-01-01T00:00:00Z\r\n250 AUTH PLAIN\r\n",
        1,
        |a| a.server_send_later = true,
        draft.clone(),
        |b, a, d| {
            let handed = b.hand_to_server(a, &d.id)?;
            // Sent as far as Picacho is concerned: no longer a draft.
            assert!(b.store.draft(&d.id)?.is_none());
            Ok(handed)
        },
    )?;
    assert!(handed?);
    let mail = seen
        .commands
        .iter()
        .find(|c| c.starts_with("MAIL"))
        .unwrap();
    let until = chrono::DateTime::from_timestamp(at, 0)
        .unwrap()
        .format("%Y-%m-%dT%H:%M:%SZ")
        .to_string();
    assert!(mail.contains(&format!(" HOLDUNTIL={until}")), "{mail}");
    assert!(!mail.contains("HOLDFOR="), "{mail}");

    // At the very end of the server's longest hold: HOLDFOR, which a
    // clock a little off here can't push past it.
    let (handed, seen) = scripted_smtp_with(
        "250-fixture\r\n250-FUTURERELEASE 3700\r\n250 AUTH PLAIN\r\n",
        1,
        |a| a.server_send_later = true,
        draft.clone(),
        |b, a, d| b.hand_to_server(a, &d.id),
    )?;
    assert!(handed?);
    let mail = seen
        .commands
        .iter()
        .find(|c| c.starts_with("MAIL"))
        .unwrap();
    let seconds: u64 = mail
        .split("HOLDFOR=")
        .nth(1)
        .and_then(|s| s.split(' ').next())
        .unwrap()
        .parse()?;
    assert!((3590..=3600).contains(&seconds), "{mail}");

    // Not that far ahead: left at once, the draft still scheduled.
    let (handed, seen) = scripted_smtp_with(
        "250-fixture\r\n250-FUTURERELEASE 600\r\n250 AUTH PLAIN\r\n",
        1,
        |a| a.server_send_later = true,
        draft,
        |b, a, d| {
            let handed = b.hand_to_server(a, &d.id)?;
            assert!(b.store.draft(&d.id)?.is_some());
            Ok(handed)
        },
    )?;
    assert!(!handed?);
    assert!(
        !seen.commands.iter().any(|c| c.starts_with("MAIL")),
        "{:?}",
        seen.commands
    );
    Ok(())
}

/// The server's answers, written and read whole: commands with any number
/// of literals (`{n}` at a line's end), each given a go-ahead.
pub(super) fn command_with_literals(p: &mut Peer) -> Option<(String, String, Vec<Vec<u8>>)> {
    let first = p.line()?;
    let (tag, rest) = first.trim_end().split_once(' ')?;
    let tag = tag.to_owned();
    let mut command = String::new();
    let mut literals = Vec::new();
    let mut line = rest.to_owned();
    loop {
        let size = line
            .rfind('{')
            .filter(|_| line.ends_with('}'))
            .and_then(|open| Some((open, line[open + 1..line.len() - 1].parse::<usize>().ok()?)));
        let Some((open, n)) = size else {
            command.push_str(&line);
            return Some((tag, command, literals));
        };
        // literal8 (`~{n}`, RFC 3516) is read the same, its `~` kept.
        command.push_str(&line[..open]);
        command.push_str("{}");
        p.send("+ go ahead\r\n");
        literals.push(p.bytes(n));
        line = p.line()?.trim_end().to_owned();
    }
}

/// A server with SASL-IR, REPLACE, MULTIAPPEND, CREATE-SPECIAL-USE and
/// STATUS=SIZE: sign-in takes one round trip, a new draft version replaces
/// the old in one command, imported mail goes in one APPEND, a missing
/// Sent folder is made marked as Sent, and storage used is added up.
#[test]
fn newer_extensions_save_round_trips() -> Result<()> {
    use std::sync::{Arc, Mutex};
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let seen: Arc<Mutex<Vec<String>>> = Arc::default();
    let drafts: FixtureFolder = Arc::default();
    let (log, folder) = (seen.clone(), drafts.clone());
    let server = crate::sys::thread::spawn(move || {
        let mut next = 10;
        let mut sent_made = false;
        let mut imported = 0;
        'connections: while let Some(mut p) = Peer::accept(&listener, &acceptor) {
            while let Some((tag, command, literals)) = command_with_literals(&mut p) {
                let upper = command.to_ascii_uppercase();
                log.lock().unwrap().push(command.clone());
                let mut drafts = folder.lock().unwrap();
                if upper == "CAPABILITY" {
                    p.send("* CAPABILITY IMAP4rev1 SASL-IR AUTH=PLAIN LOGINDISABLED UIDPLUS REPLACE MULTIAPPEND CREATE-SPECIAL-USE STATUS=SIZE SPECIAL-USE\r\n");
                } else if let Some(initial) = command.strip_prefix("AUTHENTICATE PLAIN ") {
                    // The credentials came with the command: no go-ahead.
                    assert_eq!(
                        crate::sync::sasl::decode(initial).unwrap(),
                        b"\0qa@example.com\0fixture-password"
                    );
                } else if upper.starts_with("LIST") {
                    p.send("* LIST () \"/\" INBOX\r\n* LIST (\\Drafts) \"/\" Drafts\r\n* LIST () \"/\" Work\r\n");
                    if sent_made {
                        p.send("* LIST (\\Sent) \"/\" Sent\r\n");
                    }
                } else if upper == "CREATE \"SENT\" (USE (\\SENT))" {
                    sent_made = true;
                } else if upper.starts_with("SUBSCRIBE") {
                } else if upper.starts_with("STATUS") {
                    let size = if upper.contains("WORK") { 2048 } else { 1024 };
                    let name = command.split('"').nth(1).unwrap_or("INBOX").to_owned();
                    p.send(&format!("* STATUS \"{name}\" (SIZE {size})\r\n"));
                } else if upper.starts_with("SELECT") {
                    p.send(&format!(
                        "* {} EXISTS\r\n* OK [UIDVALIDITY 42] stable\r\n",
                        drafts.len()
                    ));
                } else if upper.starts_with("UID SEARCH HEADER X-PICACHO-DRAFT ") {
                    let uids: String = drafts.iter().map(|(u, _)| format!(" {u}")).collect();
                    p.send(&format!("* SEARCH{uids}\r\n"));
                } else if upper.starts_with("UID SEARCH") {
                    let uids: String = drafts.iter().map(|(u, _)| format!(" {u}")).collect();
                    p.send(&format!("* SEARCH{uids}\r\n"));
                } else if upper.starts_with("UID FETCH") {
                    let set = command.split(' ').nth(2).unwrap();
                    let wanted = super::protocol_tests::expand(set);
                    for (uid, raw) in drafts.iter().filter(|(u, _)| wanted.contains(u)) {
                        let text = String::from_utf8_lossy(raw);
                        let header: String = text
                            .lines()
                            .filter(|l| l.starts_with("X-Picacho-Draft"))
                            .map(|l| format!("{l}\r\n"))
                            .collect();
                        let data = format!("{header}\r\n");
                        p.send(&format!(
                            "* {uid} FETCH (UID {uid} RFC822.SIZE {} BODY[HEADER.FIELDS (X-PICACHO-DRAFT)] {{{}}}\r\n{data})\r\n",
                            raw.len(),
                            data.len()
                        ));
                    }
                } else if let Some(rest) = upper.strip_prefix("UID REPLACE ") {
                    let old: u32 = rest.split(' ').next().unwrap().parse().unwrap();
                    assert!(command.contains("\\Draft"), "{command}");
                    drafts.retain(|(u, _)| *u != old);
                    drafts.push((next, literals[0].clone()));
                    p.send(&format!("{tag} OK [APPENDUID 42 {next}] Replaced\r\n"));
                    next += 1;
                    continue;
                } else if upper.starts_with("APPEND \"DRAFTS\"") {
                    drafts.push((next, literals[0].clone()));
                    p.send(&format!("{tag} OK [APPENDUID 42 {next}] Saved\r\n"));
                    next += 1;
                    continue;
                } else if upper.starts_with("APPEND \"WORK\"") {
                    // Every message in the one command.
                    imported += literals.len();
                    let first = 100 + imported - literals.len();
                    p.send(&format!(
                        "{tag} OK [APPENDUID 9 {first}:{}] Saved\r\n",
                        100 + imported - 1
                    ));
                    continue;
                } else if upper == "LOGOUT" {
                    p.send(&format!("* BYE\r\n{tag} OK done\r\n"));
                    break 'connections;
                } else {
                    panic!("Unexpected IMAP command: {command}");
                }
                p.ok(&tag);
            }
        }
        imported
    });
    let (b, mut a, path) = backend(&cert)?;
    a.incoming_port = port;
    // Drafts: uploaded, then replaced in one step.
    let mut d = Draft {
        id: "replaced-draft".into(),
        account: a.id.clone(),
        to: "ana@example.com".into(),
        subject: "Plans".into(),
        body: "First".into(),
        ..Draft::default()
    };
    b.store.save_draft(&d)?;
    b.sync_drafts(&a)?;
    let first = b.store.draft(&d.id)?.unwrap().remote.unwrap().uid;
    d = b.store.draft(&d.id)?.unwrap();
    d.body = "Second".into();
    b.store.save_draft(&d)?;
    b.sync_drafts(&a)?;
    let second = b.store.draft(&d.id)?.unwrap().remote.unwrap().uid;
    assert_ne!(first, second);
    {
        let drafts = drafts.lock().unwrap();
        assert_eq!(drafts.len(), 1, "replaced, not added");
        assert!(String::from_utf8_lossy(&drafts[0].1).contains("Second"));
    }
    // Import: three messages, one APPEND, listed at once.
    let dir = crate::sys::temp_dir().join(format!("picacho-import-{}", uuid::Uuid::new_v4()));
    crate::sys::fs::create_dir_all(&dir)?;
    let mbox = dir.join("mail.mbox");
    // Marks from the file (Status, X-Status) go with each; without a
    // Date, the `From ` line's time is the message's date.
    let one = |n: u32| {
        let status = match n {
            2 => "Status: O\n",
            3 => "Status: RO\nX-Status: FD\n",
            _ => "",
        };
        format!(
            "From qa@example.com Sat Nov 21 10:00:00 2026\nFrom: Ana <ana@example.com>\nSubject: Note {n}\nMessage-ID: <n{n}@example.com>\n{status}\nBody {n}\n\n"
        )
    };
    crate::sys::fs::write(&mbox, format!("{}{}{}", one(1), one(2), one(3)))?;
    let moved = b.import_messages(
        &a,
        &Mailbox::Remote("Work".into()),
        &[mbox],
        &std::sync::atomic::AtomicBool::new(false),
    )?;
    assert_eq!((moved.done, moved.skipped, moved.marked_deleted), (3, 0, 1));
    // No QUOTA: the space every mailbox takes, without a limit, where the
    // IMAP parser reads STATUS=SIZE (imap-codec's `ext_status_size`).
    // Before it, nothing is shown, and nothing else fails.
    match b.quota(&a)? {
        Some(q) => assert_eq!((q.used_kib, q.limit_kib), (4, 0), "1 + 1 + 2 KiB"),
        None => assert!(!crate::sync::transport::reads_status_size()),
    }
    // Settings → Storage's breakdown: each mailbox's size, largest first.
    match b.server_folder_sizes(&a)? {
        Some(folders) => {
            let sizes: Vec<(&str, u64)> =
                folders.iter().map(|f| (f.name.as_str(), f.bytes)).collect();
            assert_eq!(sizes, [("Work", 2048), ("Drafts", 1024), ("INBOX", 1024)]);
        }
        None => assert!(!crate::sync::transport::reads_status_size()),
    }
    // No Sent folder: one is made, marked for its use.
    let made = b.with_imap(&a, |c| c.standard_folder(a.provider, Folder::Sent))?;
    assert_eq!(made, "Sent");
    b.disconnect(&a.id);
    let imported = server.join().unwrap();
    assert_eq!(imported, 3);
    let seen = seen.lock().unwrap();
    let appends: Vec<&String> = seen
        .iter()
        .filter(|c| c.starts_with("APPEND \"Work\""))
        .collect();
    assert_eq!(appends.len(), 1, "{seen:?}");
    assert_eq!(
        appends[0],
        "APPEND \"Work\" (\\Seen) \"21-Nov-2026 10:00:00 +0000\" {} () \"21-Nov-2026 10:00:00 +0000\" {} (\\Seen \\Flagged) \"21-Nov-2026 10:00:00 +0000\" {}"
    );
    assert!(
        seen.iter().any(|c| c.starts_with("UID REPLACE")),
        "{seen:?}"
    );
    assert!(
        !seen.iter().any(|c| c.starts_with("UID EXPUNGE")),
        "nothing to remove: {seen:?}"
    );
    assert!(
        !seen.iter().any(|c| c == "AUTHENTICATE PLAIN"),
        "SASL-IR: {seen:?}"
    );
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    crate::sys::fs::remove_dir_all(dir)?;
    Ok(())
}

/// A high-priority message goes with MT-PRIORITY (RFC 6710) and the
/// headers recipients' apps read; a delivery time limit with DELIVERBY
/// (RFC 2852), at least the server's minimum.
#[test]
fn smtp_priority_and_delivery_time_limit() -> Result<()> {
    let draft = Draft {
        id: "urgent".into(),
        to: "ana@example.com".into(),
        subject: "Urgent".into(),
        body: "Now".into(),
        priority: crate::manage::model::Priority::High,
        ..Draft::default()
    };
    let (result, commands, message) = smtp_exchange(
        "250-fixture\r\n250-MT-PRIORITY MIXER\r\n250-DELIVERBY 7200\r\n250 AUTH PLAIN\r\n",
        |a| a.deliver_within_hours = 1,
        draft.clone(),
    )?;
    assert!(result?.is_empty());
    let mail = commands
        .iter()
        .find(|c| c.starts_with("MAIL FROM"))
        .unwrap();
    assert!(mail.contains(" MT-PRIORITY=4"), "{mail}");
    // One hour asked; the server takes no less than two.
    assert!(mail.contains(" BY=7200;R"), "{mail}");
    assert!(
        message.contains("Importance: high") && message.contains("X-Priority: 1"),
        "{message}"
    );
    // A server without them is told neither; the headers still go.
    let (result, commands, message) = smtp_exchange(
        "250-fixture\r\n250 AUTH PLAIN\r\n",
        |a| a.deliver_within_hours = 1,
        draft,
    )?;
    assert!(result?.is_empty());
    let mail = commands
        .iter()
        .find(|c| c.starts_with("MAIL FROM"))
        .unwrap();
    assert!(
        !mail.contains("MT-PRIORITY") && !mail.contains("BY="),
        "{mail}"
    );
    assert!(message.contains("Importance: high"), "{message}");
    Ok(())
}

/// A server offering IMAP4rev2 beside rev1 is switched to rev2 (ENABLE),
/// and an All Mail search goes as one MULTISEARCH with WITHIN's YOUNGER
/// and FUZZY words, its results named by each mailbox's UIDVALIDITY.
#[test]
fn rev2_multisearch_within_and_fuzzy() -> Result<()> {
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let server = crate::sys::thread::spawn(move || {
        let mut seen = Vec::new();
        'connections: while let Some(mut p) = Peer::accept(&listener, &acceptor) {
            while let Some((tag, command, _)) = p.command() {
                let upper = command.to_ascii_uppercase();
                seen.push(command.clone());
                if upper.starts_with("LOGIN") {
                } else if upper == "CAPABILITY" {
                    p.send("* CAPABILITY IMAP4rev1 IMAP4rev2 ENABLE SPECIAL-USE ESEARCH MULTISEARCH WITHIN SEARCH=FUZZY\r\n");
                } else if upper.starts_with("ENABLE") {
                    p.send("* ENABLED IMAP4rev2\r\n");
                } else if upper.starts_with("LIST") {
                    p.send("* LIST () \"/\" INBOX\r\n");
                    p.send("* LIST (\\Archive) \"/\" \"Archive\"\r\n");
                } else if upper == "NAMESPACE" {
                    // rev2 has it: asked once ENABLEd.
                    p.send("* NAMESPACE ((\"\" \"/\")) NIL NIL\r\n");
                } else if upper.starts_with("ESEARCH IN") {
                    p.send("* ESEARCH (TAG \"x\" MAILBOX \"INBOX\" UIDVALIDITY 7) UID COUNT 2 ALL 3:4\r\n");
                    p.send("* ESEARCH (TAG \"x\" MAILBOX \"Archive\" UIDVALIDITY 9) UID COUNT 1 ALL 5\r\n");
                } else if upper == "LOGOUT" {
                    p.send(&format!("* BYE\r\n{tag} OK done\r\n"));
                    break 'connections;
                } else {
                    panic!("Unexpected IMAP command: {command}");
                }
                p.ok(&tag);
            }
        }
        seen
    });
    let (b, mut a, path) = backend(&cert)?;
    a.incoming_port = port;
    // What the search finds is already cached, so nothing is fetched.
    for (remote, validity, uid) in [("INBOX", 7, 3), ("INBOX", 7, 4), ("Archive", 9, 5)] {
        let id = format!("{}:{remote}:{validity}:{uid}", a.id);
        let mut m = parse_message(
            b"Subject: Report\r\n\r\nBody",
            &a,
            &id,
            Folder::Inbox,
            remote,
            uid,
        )?;
        m.date = 1_700_000_000 + i64::from(uid);
        b.store.save_messages(&[m])?;
    }
    let found = b.search_server(&a, &Folder::All.into(), "newer:2d report", 10)?;
    assert_eq!(found.total, 3);
    assert_eq!(found.mails.len(), 3);
    b.disconnect(&a.id);
    let seen = server.join().unwrap();
    let enable = seen.iter().find(|c| c.starts_with("ENABLE")).unwrap();
    assert!(enable.contains("IMAP4rev2"), "{enable}");
    let search = seen.iter().find(|c| c.starts_with("ESEARCH IN")).unwrap();
    assert!(
        search.contains("(mailboxes (\"INBOX\" \"Archive\"))"),
        "{search}"
    );
    assert!(
        search.contains("YOUNGER 172800") && search.contains("FUZZY (TEXT \"report\")"),
        "{search}"
    );
    assert!(
        !seen
            .iter()
            .any(|c| c.starts_with("SELECT") || c.starts_with("EXAMINE")),
        "{seen:?}"
    );
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// Extension replies with literals (RFC 9051 §4.3) are read whole, by
/// their literals' sizes: a NAMESPACE prefix sent as a literal is used; one
/// with a line break inside is read too, not refused, but no mailbox can
/// be named under it, so folders go at the top, without asking LIST "" "".
/// A METADATA value with a line break comes through.
#[test]
fn extension_replies_with_literals_are_read() -> Result<()> {
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let server = crate::sys::thread::spawn(move || {
        let mut seen = Vec::new();
        for readable in [true, false] {
            let Some(mut p) = Peer::accept(&listener, &acceptor) else {
                break;
            };
            while let Some((tag, command, _)) = p.command() {
                let upper = command.to_ascii_uppercase();
                seen.push(command.clone());
                if upper.starts_with("LOGIN")
                    || upper.starts_with("CREATE")
                    || upper.starts_with("SUBSCRIBE")
                {
                } else if upper == "CAPABILITY" {
                    p.send("* CAPABILITY IMAP4rev1 NAMESPACE METADATA\r\n");
                } else if upper == "LIST \"\" \"\"" {
                    p.send("* LIST (\\Noselect) \".\" \"\"\r\n");
                } else if upper.starts_with("LIST") {
                    p.send("* LIST () \".\" INBOX\r\n* LIST () \".\" \"Archive\"\r\n");
                } else if upper == "NAMESPACE" {
                    if readable {
                        p.send("* NAMESPACE (({6}\r\nINBOX. \".\")) NIL NIL\r\n");
                    } else {
                        p.send("* NAMESPACE (({7}\r\nINB\r\nOX \".\")) NIL NIL\r\n");
                    }
                } else if upper.starts_with("GETMETADATA") {
                    p.send("* METADATA \"\" (/shared/comment {14}\r\nLine 1\r\nLine 2 /shared/admin {18}\r\nmailto:a@b.example)\r\n");
                } else if upper == "LOGOUT" {
                    p.send(&format!("* BYE\r\n{tag} OK done\r\n"));
                    break;
                } else {
                    panic!("Unexpected IMAP command: {command}");
                }
                p.ok(&tag);
            }
        }
        seen
    });
    let (b, mut a, path) = backend(&cert)?;
    a.incoming_port = port;
    b.create_remote_folder(&a, None, "Travel")?;
    let notes = b.server_notes(&a)?;
    assert_eq!(notes.comment.as_deref(), Some("Line 1\r\nLine 2"));
    assert_eq!(notes.admin.as_deref(), Some("mailto:a@b.example"));
    b.disconnect(&a.id);
    b.create_remote_folder(&a, None, "Trips")?;
    b.disconnect(&a.id);
    let seen = server.join().unwrap();
    let creates: Vec<_> = seen.iter().filter(|c| c.starts_with("CREATE")).collect();
    assert_eq!(creates, ["CREATE \"INBOX.Travel\"", "CREATE \"Trips\""]);
    assert_eq!(
        seen.iter().filter(|c| *c == "LIST \"\" \"\"").count(),
        0,
        "{seen:?}"
    );
    assert_eq!(seen.iter().filter(|c| *c == "NAMESPACE").count(), 2);
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// RFC 9051 §4.3 (RFC 3501 §4.3): 8-bit search text is never quoted. On a
/// server without LITERAL+ or UTF8=ACCEPT it goes as a synchronizing
/// literal, sent once the server says to go ahead, with CHARSET UTF-8.
#[test]
fn eight_bit_search_text_goes_as_a_synchronizing_literal() -> Result<()> {
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let server = crate::sys::thread::spawn(move || {
        let mut searches = Vec::new();
        let Some(mut p) = Peer::accept(&listener, &acceptor) else {
            return searches;
        };
        while let Some((tag, command, literals)) = command_with_literals(&mut p) {
            let upper = command.to_ascii_uppercase();
            if upper.starts_with("LOGIN") {
            } else if upper == "CAPABILITY" {
                p.send("* CAPABILITY IMAP4rev1\r\n");
            } else if upper.starts_with("LIST") {
                p.send("* LIST () \"/\" INBOX\r\n");
            } else if upper.starts_with("SELECT") {
                p.send("* 2 EXISTS\r\n* OK [UIDVALIDITY 7] ok\r\n* OK [UIDNEXT 9] ok\r\n");
            } else if upper.starts_with("UID SEARCH") {
                searches.push((command.clone(), literals));
                p.send("* SEARCH\r\n");
            } else if upper == "LOGOUT" {
                p.send(&format!("* BYE\r\n{tag} OK done\r\n"));
                break;
            } else {
                panic!("Unexpected IMAP command: {command}");
            }
            p.ok(&tag);
        }
        searches
    });
    let (b, mut a, path) = backend(&cert)?;
    a.incoming_port = port;
    let found = b.search_server(&a, &Folder::Inbox.into(), "café", 10)?;
    assert_eq!(found.total, 0);
    b.disconnect(&a.id);
    let searches = server.join().unwrap();
    assert_eq!(
        searches,
        [(
            "UID SEARCH CHARSET UTF-8 TEXT {}".to_owned(),
            vec!["café".as_bytes().to_vec()]
        )]
    );
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// RFC 9051 §6.3.2: a mailbox the server opens `[READ-ONLY]` isn't
/// changed. Marking, moving and deleting are refused with a plain reason
/// before any STORE, MOVE or EXPUNGE is sent; reading still works.
#[test]
fn read_only_mailboxes_are_not_changed() -> Result<()> {
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let server = crate::sys::thread::spawn(move || {
        let mut seen = Vec::new();
        // A refused change drops its connection: each of the four signs in.
        for _ in 0..4 {
            let Some(mut p) = Peer::accept(&listener, &acceptor) else {
                break;
            };
            while let Some((tag, command, _)) = p.command() {
                let upper = command.to_ascii_uppercase();
                if upper == "CAPABILITY" {
                    p.send("* CAPABILITY IMAP4rev1 UIDPLUS MOVE\r\n");
                } else if upper.starts_with("LIST") {
                    p.send("* LIST () \"/\" INBOX\r\n* LIST () \"/\" Shared\r\n* LIST (\\Trash) \"/\" Trash\r\n");
                } else if upper.starts_with("SELECT") {
                    p.send("* 1 EXISTS\r\n* OK [UIDVALIDITY 42] stable\r\n");
                    p.send(&format!("{tag} OK [READ-ONLY] opened for reading\r\n"));
                    continue;
                } else if upper == "LOGOUT" {
                    p.send(&format!("* BYE\r\n{tag} OK done\r\n"));
                    break;
                } else if !upper.starts_with("LOGIN") {
                    seen.push(command);
                }
                p.ok(&tag);
            }
        }
        seen
    });
    let (b, mut a, path) = backend(&cert)?;
    a.incoming_port = port;
    let m = Mail {
        id: format!("{}:Shared:42:7", a.id),
        account: a.id.as_str().into(),
        folder: Folder::Other,
        remote_folder: "Shared".into(),
        uid: 7,
        ..Mail::default()
    };
    b.store.save_messages(std::slice::from_ref(&m))?;
    for change in [
        Change::Read(true),
        Change::Star(true),
        Change::Move(Folder::Trash),
    ] {
        let refused = b.change(&a, &m, change).unwrap_err();
        assert!(
            format!("{refused:#}").contains("can only be read"),
            "{refused:#}"
        );
    }
    let refused = b.delete_forever(&a, std::slice::from_ref(&m)).unwrap_err();
    assert!(
        format!("{refused:#}").contains("can only be read"),
        "{refused:#}"
    );
    assert!(b.store.message(&m.id)?.is_some());
    end_server(&b, &a);
    let seen = server.join().unwrap();
    assert!(
        !seen.iter().any(|c| {
            let c = c.to_ascii_uppercase();
            c.contains("STORE") || c.contains("MOVE") || c.contains("EXPUNGE") || c.contains("COPY")
        }),
        "{seen:?}"
    );
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// RFC 3503 §3.1: where a mailbox can't keep $MDNSent (PERMANENTFLAGS
/// without `\*`), a declined (or sent) read receipt is remembered here
/// without a STORE, and a later flag check doesn't ask again.
#[test]
fn mdn_sent_is_kept_locally_where_the_server_cannot() -> Result<()> {
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let server = crate::sys::thread::spawn(move || {
        let mut stores = Vec::new();
        'connections: while let Some(mut p) = Peer::accept(&listener, &acceptor) {
            while let Some((tag, command, _)) = p.command() {
                let upper = command.to_ascii_uppercase();
                if upper.starts_with("LOGIN") {
                } else if upper == "CAPABILITY" {
                    p.send("* CAPABILITY IMAP4rev1\r\n");
                } else if upper.starts_with("LIST") {
                    p.send("* LIST () \"/\" INBOX\r\n");
                } else if upper.starts_with("SELECT") {
                    p.send(
                        "* 1 EXISTS\r\n* OK [UIDVALIDITY 42] stable\r\n* OK [UIDNEXT 8] next\r\n",
                    );
                    p.send("* OK [PERMANENTFLAGS (\\Seen \\Flagged)] no keywords\r\n");
                } else if upper.starts_with("UID SEARCH") {
                    p.send("* SEARCH 7\r\n");
                } else if upper.starts_with("UID FETCH") {
                    if upper.contains("HEADER") {
                        let header = "From: Ana <ana@example.com>\r\nDisposition-Notification-To: ana@example.com, bo@example.com\r\nSubject: Read?\r\nDate: Sat, 24 Oct 2026 10:00:00 +0000\r\nMessage-ID: <r@example.com>\r\n\r\n";
                        p.send(&format!(
                            "* 1 FETCH (UID 7 FLAGS (\\Seen) RFC822.SIZE 100 BODY[HEADER] {{{}}}\r\n{header})\r\n",
                            header.len()
                        ));
                    } else {
                        p.send("* 1 FETCH (UID 7 FLAGS (\\Seen))\r\n");
                    }
                } else if upper.starts_with("UID STORE") {
                    stores.push(command);
                } else if upper == "LOGOUT" {
                    p.send(&format!("* BYE\r\n{tag} OK done\r\n"));
                    break 'connections;
                } else {
                    panic!("Unexpected IMAP command: {command}");
                }
                p.ok(&tag);
            }
        }
        stores
    });
    let (b, mut a, path) = backend(&cert)?;
    a.incoming_port = port;
    let synced = b.sync(&a, Folder::Inbox, 300)?;
    let m = &synced[0];
    assert_eq!(m.receipt_to(), "ana@example.com, bo@example.com");
    assert!(!m.mdn_sent);
    b.decline_receipt(&a, m)?;
    assert!(b.store.message(&m.id)?.unwrap().mdn_sent);
    // The server still shows no $MDNSent: it stays handled here.
    let again = b.sync(&a, Folder::Inbox, 300)?;
    assert!(again[0].mdn_sent);
    assert!(b.store.message(&m.id)?.unwrap().mdn_sent);
    b.disconnect(&a.id);
    let stores = server.join().unwrap();
    assert!(stores.is_empty(), "{stores:?}");
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// A fake mailbox of one message (UID 7) whose PERMANENTFLAGS take new
/// keywords where `keywords` says, keeping `$Pinned` as STOREs set it.
/// Answers with the STOREs it was sent.
fn pin_server(
    listener: TcpListener,
    acceptor: native_tls::TlsAcceptor,
    keywords: bool,
) -> crate::sys::thread::JoinHandle<Vec<String>> {
    pin_server_with(listener, acceptor, keywords, "")
}
/// `pin_server`, with `elsewhere` (UIDs, space-separated) pinned on the
/// server outside the sync window, never listed here.
fn pin_server_with(
    listener: TcpListener,
    acceptor: native_tls::TlsAcceptor,
    keywords: bool,
    elsewhere: &'static str,
) -> crate::sys::thread::JoinHandle<Vec<String>> {
    crate::sys::thread::spawn(move || {
        let mut stores = Vec::new();
        let mut pinned = false;
        'connections: while let Some(mut p) = Peer::accept(&listener, &acceptor) {
            while let Some((tag, command, _)) = p.command() {
                let upper = command.to_ascii_uppercase();
                let flags = if pinned {
                    "\\Seen $Pinned Work"
                } else {
                    "\\Seen Work"
                };
                if upper.starts_with("LOGIN") {
                } else if upper == "CAPABILITY" {
                    p.send("* CAPABILITY IMAP4rev1\r\n");
                } else if upper.starts_with("LIST") {
                    p.send("* LIST () \"/\" INBOX\r\n");
                } else if upper.starts_with("SELECT") {
                    p.send(
                        "* 1 EXISTS\r\n* OK [UIDVALIDITY 42] stable\r\n* OK [UIDNEXT 8] next\r\n",
                    );
                    if keywords {
                        p.send("* OK [PERMANENTFLAGS (\\Seen \\Flagged \\*)] keywords\r\n");
                    } else {
                        p.send("* OK [PERMANENTFLAGS (\\Seen \\Flagged)] no keywords\r\n");
                    }
                } else if upper == "UID SEARCH KEYWORD $PINNED" {
                    let uids: Vec<&str> = pinned
                        .then_some("7")
                        .into_iter()
                        .chain(elsewhere.split_whitespace())
                        .collect();
                    let mut line = String::from("* SEARCH");
                    for uid in uids {
                        line.push(' ');
                        line.push_str(uid);
                    }
                    p.send(&format!("{line}\r\n"));
                } else if upper.starts_with("UID SEARCH") {
                    p.send("* SEARCH 7\r\n");
                } else if upper.starts_with("UID FETCH") {
                    if upper.contains("HEADER") {
                        let header = "From: Ana <ana@example.com>\r\nSubject: Keep on top\r\nDate: Sat, 24 Oct 2026 10:00:00 +0000\r\nMessage-ID: <top@example.com>\r\n\r\n";
                        p.send(&format!(
                            "* 1 FETCH (UID 7 FLAGS ({flags}) RFC822.SIZE 100 BODY[HEADER] {{{}}}\r\n{header})\r\n",
                            header.len()
                        ));
                    } else {
                        p.send(&format!("* 1 FETCH (UID 7 FLAGS ({flags}))\r\n"));
                    }
                } else if upper.starts_with("UID STORE") {
                    if upper.contains("$PINNED") {
                        pinned = upper.contains("+FLAGS");
                    }
                    stores.push(command);
                } else if upper == "LOGOUT" {
                    p.send(&format!("* BYE\r\n{tag} OK done\r\n"));
                    break 'connections;
                } else {
                    panic!("Unexpected IMAP command: {command}");
                }
                p.ok(&tag);
            }
        }
        stores
    })
}

/// Pin to Top over IMAP: `$Pinned`, set and cleared with UID STORE, read
/// back with the message's flags (and never shown as a label), apart from
/// its star.
#[test]
fn pins_are_kept_as_an_imap_keyword() -> Result<()> {
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let server = pin_server(listener, acceptor, true);
    let (b, mut a, path) = backend(&cert)?;
    a.incoming_port = port;
    let synced = b.sync(&a, Folder::Inbox, 300)?;
    let m = synced[0].clone();
    assert!(!m.pinned());
    assert_eq!(m.labels(), ["Work"]);
    b.set_pinned(&a, std::slice::from_ref(&m), true, 5)?;
    let row = b.store.message(&m.id)?.unwrap();
    assert!(row.pinned() && !row.starred);
    // Read back from the server, as another mail app set it.
    let again = b.sync(&a, Folder::Inbox, 300)?;
    assert!(again[0].pinned());
    assert_eq!(again[0].labels(), ["Work"], "$Pinned isn't a label");
    assert_eq!(
        b.store
            .pinned_in_folder(&a.id, &Mailbox::Standard(Folder::Inbox).key(), 10)?,
        std::slice::from_ref(&m.id)
    );
    b.set_pinned(&a, &again, false, 5)?;
    assert!(!b.store.message(&m.id)?.unwrap().pinned());
    b.disconnect(&a.id);
    let stores = server.join().unwrap();
    assert_eq!(
        stores,
        [
            "UID STORE 7 +FLAGS.SILENT ($Pinned)",
            "UID STORE 7 -FLAGS.SILENT ($Pinned)"
        ]
    );
    assert!(crate::manage::pins::LocalPins::load(&b.store).is_empty());
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// The folder's limit counts what the server has pinned, also messages
/// this computer never listed (older than the sync window): past it,
/// nothing is stored.
#[test]
fn pins_the_server_has_count_toward_the_limit() -> Result<()> {
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let server = pin_server_with(listener, acceptor, true, "90 91");
    let (b, mut a, path) = backend(&cert)?;
    a.incoming_port = port;
    let m = b.sync(&a, Folder::Inbox, 300)?[0].clone();
    let full = b
        .set_pinned(&a, std::slice::from_ref(&m), true, 2)
        .unwrap_err();
    assert_eq!(
        full.downcast_ref::<crate::manage::pins::FolderFull>(),
        Some(&crate::manage::pins::FolderFull { most: 2 })
    );
    // With room for three, it's pinned.
    b.set_pinned(&a, std::slice::from_ref(&m), true, 3)?;
    b.disconnect(&a.id);
    let stores = server.join().unwrap();
    assert_eq!(stores, ["UID STORE 7 +FLAGS.SILENT ($Pinned)"]);
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// Where a mailbox can't keep `$Pinned` (PERMANENTFLAGS without `\*`),
/// the pin is kept on this computer, without a STORE, and survives the
/// next check; unpinning forgets it.
#[test]
fn pins_are_kept_here_where_the_mailbox_cannot() -> Result<()> {
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let server = pin_server(listener, acceptor, false);
    let (b, mut a, path) = backend(&cert)?;
    a.incoming_port = port;
    let m = b.sync(&a, Folder::Inbox, 300)?[0].clone();
    b.set_pinned(&a, std::slice::from_ref(&m), true, 5)?;
    let again = b.sync(&a, Folder::Inbox, 300)?;
    assert!(!again[0].pinned(), "the server doesn't have it");
    let org = crate::manage::organize::Organizing::load(&b.store);
    assert!(org.is_pinned(&again[0]), "this computer does");
    b.set_pinned(&a, &again, false, 5)?;
    assert!(!crate::manage::organize::Organizing::load(&b.store).is_pinned(&again[0]));
    b.disconnect(&a.id);
    let stores = server.join().unwrap();
    assert!(stores.is_empty(), "{stores:?}");
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// RFC 9051 §6.2.2: an IMAP4rev2 server takes AUTHENTICATE's initial
/// response (RFC 4959) without listing SASL-IR, so sign-in is one round trip.
#[test]
fn imap4rev2_sign_in_sends_the_initial_response() -> Result<()> {
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let server = crate::sys::thread::spawn(move || {
        let mut seen = Vec::new();
        let Some(mut p) = Peer::accept(&listener, &acceptor) else {
            return seen;
        };
        while let Some((tag, command, _)) = p.command() {
            let upper = command.to_ascii_uppercase();
            seen.push(command.clone());
            if upper == "CAPABILITY" {
                p.send("* CAPABILITY IMAP4rev2 AUTH=PLAIN LOGINDISABLED\r\n");
            } else if let Some(initial) = command.strip_prefix("AUTHENTICATE PLAIN ") {
                assert_eq!(
                    crate::sync::sasl::decode(initial).unwrap(),
                    b"\0qa@example.com\0fixture-password"
                );
            } else if upper == "AUTHENTICATE PLAIN" {
                panic!("The initial response was held back: {command}");
            } else if upper.starts_with("LIST") {
                p.send("* LIST () \"/\" INBOX\r\n");
            } else if upper == "NAMESPACE" {
                p.send("* NAMESPACE ((\"\" \"/\")) NIL NIL\r\n");
            } else if upper.starts_with("CREATE") || upper.starts_with("SUBSCRIBE") {
            } else if upper == "LOGOUT" {
                p.send(&format!("* BYE\r\n{tag} OK done\r\n"));
                break;
            } else {
                panic!("Unexpected IMAP command: {command}");
            }
            p.ok(&tag);
        }
        seen
    });
    let (b, mut a, path) = backend(&cert)?;
    a.incoming_port = port;
    b.create_remote_folder(&a, None, "Travel")?;
    b.disconnect(&a.id);
    let seen = server.join().unwrap();
    assert!(
        seen.iter().any(|c| c.starts_with("AUTHENTICATE PLAIN ")),
        "{seen:?}"
    );
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// RFC 8474 §5.1: one message in two mailboxes (the same EMAILID) is
/// downloaded once; the other copy shares its source.
#[test]
fn objectid_copies_download_once() -> Result<()> {
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let body = "From: Ana <ana@example.com>\r\nSubject: Shared\r\nMessage-ID: <s@example.com>\r\n\r\nOne message, two mailboxes.\r\n";
    let server = crate::sys::thread::spawn(move || {
        let mut fetches = Vec::new();
        'connections: while let Some(mut p) = Peer::accept(&listener, &acceptor) {
            while let Some((tag, command, _)) = p.command() {
                let upper = command.to_ascii_uppercase();
                if upper.starts_with("LOGIN") {
                } else if upper == "CAPABILITY" {
                    p.send("* CAPABILITY IMAP4rev1 OBJECTID UIDPLUS\r\n");
                } else if upper.starts_with("LIST") {
                    p.send("* LIST () \"/\" INBOX\r\n* LIST () \"/\" Work\r\n");
                } else if upper.starts_with("SELECT") {
                    p.send("* 1 EXISTS\r\n* OK [UIDVALIDITY 42] stable\r\n");
                } else if upper.starts_with("UID FETCH") && upper.contains("BODY.PEEK[]") {
                    fetches.push(command.clone());
                    p.send(&format!(
                        "* 1 FETCH (UID 7 BODY[] {{{}}}\r\n{body})\r\n",
                        body.len()
                    ));
                } else if upper == "LOGOUT" {
                    p.send(&format!("* BYE\r\n{tag} OK done\r\n"));
                    break 'connections;
                } else {
                    panic!("Unexpected IMAP command: {command}");
                }
                p.ok(&tag);
            }
        }
        fetches
    });
    let (b, mut a, path) = backend(&cert)?;
    a.incoming_port = port;
    a.sync.offline_days = 0;
    // Whole sources, attachments too (`Prefetch::Whole`).
    a.sync.offline_attachments = true;
    let copy = |remote: &str, folder: Folder| {
        let mut m = Mail {
            id: format!("{}:{remote}:42:7", a.id),
            account: a.id.as_str().into(),
            folder,
            remote_folder: remote.into(),
            uid: 7,
            size: 100,
            date: 1_700_000_000,
            ..Mail::default()
        };
        m.set_email_id("M7f3a");
        m
    };
    let (inbox, work) = (copy("INBOX", Folder::Inbox), copy("Work", Folder::Other));
    b.store.save_messages(&[inbox.clone(), work.clone()])?;
    let mut stored = b.download_batch(&a, 10)?;
    stored += b.download_batch(&a, 10)?;
    assert_eq!(stored, 2);
    for m in [&inbox, &work] {
        let raw = b.store.raw(&m.id)?.expect("downloaded");
        assert!(String::from_utf8_lossy(&raw).contains("two mailboxes"));
    }
    b.disconnect(&a.id);
    let fetches = server.join().unwrap();
    assert_eq!(fetches.len(), 1, "{fetches:?}");
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// A message too large to keep is read from its parts (BODYSTRUCTURE,
/// BINARY), and its attachment's size is the decoded one the server gives
/// (BINARY.SIZE, RFC 3516 §4.2), not an estimate from its encoded size.
#[test]
fn large_messages_list_attachments_by_their_decoded_size() -> Result<()> {
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let server = crate::sys::thread::spawn(move || {
        let mut seen = Vec::new();
        'connections: while let Some(mut p) = Peer::accept(&listener, &acceptor) {
            while let Some((tag, command, _)) = p.command() {
                let upper = command.to_ascii_uppercase();
                seen.push(command.clone());
                if upper.starts_with("LOGIN") {
                } else if upper == "CAPABILITY" {
                    p.send("* CAPABILITY IMAP4rev1 BINARY\r\n");
                } else if upper.starts_with("LIST") {
                    p.send("* LIST () \"/\" INBOX\r\n");
                } else if upper.starts_with("SELECT") {
                    p.send("* 1 EXISTS\r\n* OK [UIDVALIDITY 42] stable\r\n");
                } else if upper.contains("BODY.PEEK[HEADER]") {
                    let header = "From: Ana <ana@example.com>\r\nSubject: Big\r\nContent-Type: multipart/mixed; boundary=b\r\n\r\n";
                    p.send(&format!(
                        "* 1 FETCH (UID 7 BODY[HEADER] {{{}}}\r\n{header})\r\n",
                        header.len()
                    ));
                } else if upper.contains("BODYSTRUCTURE") {
                    p.send("* 1 FETCH (UID 7 BODYSTRUCTURE ((\"text\" \"plain\" (\"charset\" \"utf-8\") NIL NIL \"7bit\" 5 1 NIL NIL NIL NIL)(\"application\" \"pdf\" (\"name\" \"big.pdf\") NIL NIL \"base64\" 400000000 NIL (\"attachment\" (\"filename\" \"big.pdf\")) NIL NIL) \"mixed\" (\"boundary\" \"b\") NIL NIL NIL))\r\n");
                } else if upper.contains("BINARY.PEEK[1]") {
                    p.send("* 1 FETCH (UID 7 BINARY[1] ~{5}\r\nHello)\r\n");
                } else if upper.contains("BINARY.SIZE[2]") {
                    p.send("* 1 FETCH (UID 7 BINARY.SIZE[2] 291234567)\r\n");
                } else if upper == "LOGOUT" {
                    p.send(&format!("* BYE\r\n{tag} OK done\r\n"));
                    break 'connections;
                } else {
                    panic!("Unexpected IMAP command: {command}");
                }
                p.ok(&tag);
            }
        }
        seen
    });
    let (b, mut a, path) = backend(&cert)?;
    a.incoming_port = port;
    let m = Mail {
        id: format!("{}:INBOX:42:7", a.id),
        account: a.id.as_str().into(),
        folder: Folder::Inbox,
        remote_folder: "INBOX".into(),
        uid: 7,
        size: 400_001_000,
        ..Mail::default()
    };
    b.store.save_messages(std::slice::from_ref(&m))?;
    let read = b.read(&a, &m)?;
    assert_eq!(read.body.as_deref(), Some("Hello"));
    let attachments = read.attachments();
    assert_eq!(attachments.len(), 1);
    assert_eq!(
        (attachments[0].name.as_str(), attachments[0].size),
        ("big.pdf", 291_234_567)
    );
    b.disconnect(&a.id);
    let seen = server.join().unwrap();
    assert!(
        seen.iter().any(|c| c == "UID FETCH 7 (UID BINARY.SIZE[2])"),
        "{seen:?}"
    );
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// A large attachment of a message too large to keep downloads in pieces
/// (`BODY.PEEK[2]<offset.length>`), each decoded and written to the file as
/// it arrives: base64 split anywhere, and quoted-printable, come out whole.
#[test]
fn large_attachments_download_in_pieces_to_their_file() -> Result<()> {
    use base64::Engine as _;
    let data: Vec<u8> = (0..17_000_000u32)
        .map(|i| (i.wrapping_mul(2654435761) >> 13) as u8)
        .collect();
    let encoded: Vec<u8> = base64::engine::general_purpose::STANDARD
        .encode(&data)
        .as_bytes()
        .chunks(76)
        .flat_map(|l| l.iter().copied().chain(*b"\r\n"))
        .collect();
    // Quoted-printable text with escapes and soft line breaks, as long.
    let line = "Caf=C3=A9 cr=C3=A8me =3D one soft break here =\r\nand the rest of the line.\r\n";
    let qp_source: Vec<u8> = line.repeat(26_000_000 / line.len() + 1).into_bytes();
    let qp_plain = crate::sync::transport::decode_part(&qp_source, "quoted-printable")?;
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let parts = [encoded.clone(), qp_source.clone()];
    let server = crate::sys::thread::spawn(move || {
        let mut pieces = 0;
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
                } else if let Some(rest) = upper.split("BODY.PEEK[").nth(1) {
                    let section: usize = rest[..1].parse().unwrap();
                    let (offset, length) =
                        rest[3..].trim_end_matches(">)").split_once('.').unwrap();
                    let (offset, length): (usize, usize) =
                        (offset.parse().unwrap(), length.parse().unwrap());
                    let part = &parts[section - 2];
                    let piece = &part[offset.min(part.len())..(offset + length).min(part.len())];
                    pieces += 1;
                    p.send(&format!(
                        "* 1 FETCH (UID 7 BODY[{section}]<{offset}> {{{}}}\r\n",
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
        pieces
    });
    let (b, mut a, path) = backend(&cert)?;
    a.incoming_port = port;
    let mut m = Mail {
        id: format!("{}:INBOX:42:7", a.id),
        account: a.id.as_str().into(),
        folder: Folder::Inbox,
        remote_folder: "INBOX".into(),
        uid: 7,
        size: 60_000_000,
        partial: true,
        ..Mail::default()
    };
    let attachment = |part: usize, name: &str, size: usize, encoding: &str| Attachment {
        name: name.into(),
        size,
        mime: "application/octet-stream".into(),
        part,
        section: part.to_string(),
        encoding: encoding.into(),
    };
    m.set_attachments(vec![
        attachment(2, "data.bin", data.len(), "base64"),
        attachment(3, "notes.txt", qp_plain.len(), "quoted-printable"),
    ]);
    b.store.save_messages(std::slice::from_ref(&m))?;
    let file = path.join("data.bin");
    let written = b.attachment_to(&a, &m, 2, &file)?;
    assert_eq!(written.size, data.len() as u64);
    assert!(crate::sys::fs::read(&file)? == data, "base64 decoded whole");
    let notes = path.join("notes.txt");
    b.attachment_to(&a, &m, 3, &notes)?;
    assert!(
        crate::sys::fs::read(&notes)? == qp_plain,
        "quoted-printable decoded whole"
    );
    b.disconnect(&a.id);
    let pieces = server.join().unwrap();
    assert!(pieces >= 6, "fetched in pieces: {pieces}");
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// RFC 4314 §3: a mailbox's access list is read with this sign-in's own
/// rights (MYRIGHTS, then GETACL with `a`), changed (SETACL, DELETEACL,
/// each read again after) and its grantable rights listed (LISTRIGHTS).
/// Without `a` no GETACL is sent; names and rights that can't be sent are
/// refused before anything is; folders resolve as the sidebar names them.
#[test]
fn mailbox_access_lists() -> Result<()> {
    use crate::manage::backend::mailbox_acl::{AclEntry, Grantable, MailboxAcl};
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let server = crate::sys::thread::spawn(move || {
        let mut seen = Vec::new();
        while let Some(mut p) = Peer::accept(&listener, &acceptor) {
            while let Some((tag, command, literal)) = p.command() {
                // A name sent as a literal, shown where it went: before
                // the rest of the line, or last.
                let command = if literal.is_empty() {
                    command
                } else {
                    let shown = format!("<{}>", String::from_utf8_lossy(&literal));
                    match command.split_once("  ") {
                        Some((before, after)) => format!("{before} {shown} {after}"),
                        None => format!("{command}{shown}"),
                    }
                };
                let upper = command.to_ascii_uppercase();
                if upper.starts_with("LOGIN") {
                } else if upper == "CAPABILITY" {
                    p.send("* CAPABILITY IMAP4rev1 ACL RIGHTS=texk\r\n");
                } else if !upper.starts_with("LISTRIGHTS")
                    && (upper.starts_with("LIST") || upper.starts_with("LSUB"))
                {
                    p.send("* LIST (\\HasNoChildren) \"/\" INBOX\r\n* LIST (\\HasNoChildren) \"/\" Team\r\n* LIST (\\HasNoChildren) \"/\" Private\r\n");
                } else if upper.starts_with("MYRIGHTS") {
                    seen.push(command.clone());
                    if command.contains("\"Team\"") {
                        p.send("* MYRIGHTS \"Team\" lrswipkxtecda\r\n");
                    } else if command.contains("\"Private\"") {
                        p.send("* MYRIGHTS \"Private\" lrs\r\n");
                    } else {
                        p.send(&format!("{tag} NO not here\r\n"));
                        continue;
                    }
                } else if upper.starts_with("GETACL") {
                    seen.push(command.clone());
                    if command.contains("\"Team\"") {
                        p.send(
                            "* ACL \"Team\" qa@example.com lrswipkxtecda \"-guest\" w anyone lr\r\n",
                        );
                    } else {
                        p.send(&format!("{tag} NO no admin right\r\n"));
                        continue;
                    }
                } else if upper.starts_with("LISTRIGHTS") {
                    seen.push(command.clone());
                    p.send("* LISTRIGHTS \"Team\" \"bo@example.com\" \"\" l r s w i p k x t e c d a\r\n");
                } else if upper.starts_with("SETACL") || upper.starts_with("DELETEACL") {
                    seen.push(command.clone());
                } else if upper == "LOGOUT" {
                    p.send(&format!("* BYE\r\n{tag} OK done\r\n"));
                    break;
                } else if upper.starts_with("ENABLE")
                    || upper.starts_with("NOOP")
                    || upper.starts_with("ID")
                    || upper.starts_with("NAMESPACE")
                {
                } else {
                    panic!("Unexpected IMAP command: {command}");
                }
                p.ok(&tag);
            }
        }
        seen
    });
    let (b, mut a, path) = backend(&cert)?;
    a.incoming_port = port;
    assert!(!b.offers_mailbox_sharing(&a), "not known before connecting");
    let team = Mailbox::Remote("Team".into());
    let listed = MailboxAcl {
        mailbox: "Team".into(),
        mine: Some("lrswipkxtecda".into()),
        administers: true,
        entries: vec![
            AclEntry {
                identifier: "qa@example.com".into(),
                rights: "lrswipkxtecda".into(),
            },
            AclEntry {
                identifier: "-guest".into(),
                rights: "w".into(),
            },
            AclEntry {
                identifier: "anyone".into(),
                rights: "lr".into(),
            },
        ],
        truncated: false,
        names: Default::default(),
    };
    assert_eq!(b.mailbox_acl(&a, &team)?, listed);
    // Learned on connecting: the server shares mailboxes.
    assert!(b.offers_mailbox_sharing(&a));
    assert_eq!(
        b.set_mailbox_acl(&a, &team, " bo@example.com ", Some("+lrs"))?,
        listed
    );
    b.set_mailbox_acl(&a, &team, "-guest", None)?;
    // Each letter once.
    b.set_mailbox_acl(&a, &team, "bo@example.com", Some("all"))?;
    // Refused before anything is sent.
    assert!(
        b.set_mailbox_acl(&a, &team, "bo@example.com", Some("l r"))
            .is_err()
    );
    assert!(
        b.set_mailbox_acl(&a, &team, "bo\r\nA1 DELETE INBOX", Some("lr"))
            .is_err()
    );
    assert!(b.set_mailbox_acl(&a, &team, "  ", None).is_err());
    assert!(b.mailbox_listrights(&a, &team, "").is_err());
    assert!(
        b.mailbox_acl(&a, &Mailbox::Standard(Folder::Starred))
            .is_err(),
        "a folder made on this computer"
    );
    assert!(
        b.mailbox_acl(&a, &Mailbox::Remote("Gone".into())).is_err(),
        "a folder the server doesn't list"
    );
    let grantable: Grantable = b.mailbox_listrights(&a, &team, "bo@example.com")?.unwrap();
    assert_eq!(grantable.required, "");
    assert_eq!(grantable.groups.len(), 13);
    assert!(grantable.offers('a'));
    // A name that isn't ASCII goes as a literal (no UTF8=ACCEPT here, nor
    // LITERAL+), sent once the server says to go ahead.
    b.set_mailbox_acl(&a, &team, "José", Some("lrs"))?;
    b.mailbox_listrights(&a, &team, "José")?;
    // Without `a`, only this sign-in's own rights are asked.
    let private = b.mailbox_acl(&a, &Mailbox::Remote("Private".into()))?;
    assert_eq!(private.mine.as_deref(), Some("lrs"));
    assert!(!private.administers && private.entries.is_empty());
    // A standard folder by the server's name for it; no MYRIGHTS answer
    // and a refused GETACL: not this sign-in's to see.
    let inbox = b.mailbox_acl(&a, &Mailbox::Standard(Folder::Inbox))?;
    assert_eq!(inbox.mailbox, "INBOX");
    assert_eq!(inbox.mine, None);
    assert!(!inbox.administers && inbox.entries.is_empty());
    end_server(&b, &a);
    let seen = server.join().unwrap();
    let read_team = ["MYRIGHTS \"Team\"", "GETACL \"Team\""];
    let mut wanted: Vec<&str> = read_team.to_vec();
    wanted.push("SETACL \"Team\" \"bo@example.com\" \"+lrs\"");
    wanted.extend(read_team);
    wanted.push("DELETEACL \"Team\" \"-guest\"");
    wanted.extend(read_team);
    wanted.push("SETACL \"Team\" \"bo@example.com\" \"al\"");
    wanted.extend(read_team);
    wanted.push("LISTRIGHTS \"Team\" \"bo@example.com\"");
    wanted.push("SETACL \"Team\" <José> \"lrs\"");
    wanted.extend(read_team);
    wanted.extend([
        "LISTRIGHTS \"Team\" <José>",
        "MYRIGHTS \"Private\"",
        "MYRIGHTS \"INBOX\"",
        "GETACL \"INBOX\"",
    ]);
    assert_eq!(seen, wanted);
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// RFC 4422 §2 and RFC 4616: an IMAP account acting as another identity
/// (a shared mailbox) signs in with PLAIN carrying it, never with LOGIN,
/// which can't. RFC 5464 §4.3: a METADATA value of several lines, or not
/// ASCII, goes as a literal, sent once the server says to go ahead
/// (no LITERAL+ here), its bytes as given.
#[test]
fn imap_acts_as_another_identity_and_writes_metadata_as_literals() -> Result<()> {
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let server = crate::sys::thread::spawn(move || {
        let mut seen = Vec::new();
        'connections: while let Some(mut p) = Peer::accept(&listener, &acceptor) {
            while let Some((tag, command, literal)) = p.command() {
                let upper = command.to_ascii_uppercase();
                if upper == "CAPABILITY" {
                    p.send("* CAPABILITY IMAP4rev1 AUTH=PLAIN AUTH=LOGIN METADATA FILTERS\r\n");
                } else if upper.starts_with("AUTHENTICATE") {
                    seen.push(command.clone());
                    p.send("+ \r\n");
                    use base64::Engine as _;
                    let answer = base64::engine::general_purpose::STANDARD
                        .decode(p.line().unwrap_or_default().trim())
                        .unwrap_or_default();
                    seen.push(String::from_utf8_lossy(&answer).into_owned());
                } else if upper.starts_with("LOGIN") {
                    panic!("LOGIN can't act as another identity: {command}");
                } else if upper.starts_with("SETMETADATA") {
                    seen.push(format!("{command}<{}>", String::from_utf8_lossy(&literal)));
                } else if upper == "LOGOUT" {
                    p.send(&format!("* BYE\r\n{tag} OK done\r\n"));
                    break 'connections;
                } else if upper.starts_with("ENABLE")
                    || upper.starts_with("NOOP")
                    || upper.starts_with("ID")
                    || upper.starts_with("NAMESPACE")
                {
                } else {
                    panic!("Unexpected IMAP command: {command}");
                }
                p.ok(&tag);
            }
        }
        seen
    });
    let (b, mut a, path) = backend(&cert)?;
    a.incoming_port = port;
    a.act_as = " desk ".into();
    assert!(b.save_server_search(&a, "invoices", Some("caf\u{e9}"))?);
    b.disconnect(&a.id);
    let seen = server.join().unwrap();
    assert_eq!(seen[0], "AUTHENTICATE PLAIN");
    assert_eq!(seen[1], "desk\0qa@example.com\0fixture-password");
    assert_eq!(
        seen[2],
        "SETMETADATA \"\" (/private/filters/values/invoices )<TEXT {5}\r\ncaf\u{e9}>"
    );
    assert_eq!(
        seen[3],
        "SETMETADATA \"\" (/private/filters/descriptions/invoices )<caf\u{e9}>"
    );
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// RFC 5034 and RFC 4616: a POP3 account acting as another identity
/// signs in with PLAIN carrying it, never USER/PASS (which can't); a
/// server offering only USER is refused with nothing sent.
#[test]
fn pop3_acts_as_another_identity() -> Result<()> {
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let server = crate::sys::thread::spawn(move || {
        let mut seen = Vec::new();
        for sasl in [true, false] {
            let Ok((socket, _)) = listener.accept() else {
                break;
            };
            socket
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut r = BufReader::new(acceptor.accept(socket).unwrap());
            r.get_mut().write_all(b"+OK ready\r\n").unwrap();
            let mut line = String::new();
            while r.read_line(&mut line).unwrap_or(0) > 0 {
                let command = line.trim_end().to_owned();
                line.clear();
                let reply = if command == "CAPA" {
                    if sasl {
                        "+OK\r\nUSER\r\nSASL PLAIN\r\nUIDL\r\n.\r\n"
                    } else {
                        "+OK\r\nUSER\r\nUIDL\r\n.\r\n"
                    }
                } else if command == "AUTH" {
                    if sasl {
                        "+OK\r\nPLAIN\r\n.\r\n"
                    } else {
                        "-ERR no SASL\r\n"
                    }
                } else if let Some(first) = command.strip_prefix("AUTH PLAIN ") {
                    use base64::Engine as _;
                    let answer = base64::engine::general_purpose::STANDARD
                        .decode(first)
                        .unwrap_or_default();
                    seen.push(String::from_utf8_lossy(&answer).into_owned());
                    "+OK signed in\r\n"
                } else if command == "QUIT" {
                    let _ = r.get_mut().write_all(b"+OK bye\r\n");
                    break;
                } else {
                    seen.push(command.clone());
                    "-ERR no\r\n"
                };
                if r.get_mut().write_all(reply.as_bytes()).is_err() {
                    break;
                }
            }
        }
        seen
    });
    let (b, mut a, path) = backend(&cert)?;
    a.provider = Provider::Pop3;
    a.incoming_port = port;
    a.act_as = "desk".into();
    let mut session = b.pop_login(&a, "fixture-password")?;
    session.quit()?;
    let error = format!("{:#}", b.pop_login(&a, "fixture-password").err().unwrap());
    assert!(error.contains("act as desk"), "{error}");
    let seen = server.join().unwrap();
    assert_eq!(seen, ["desk\0qa@example.com\0fixture-password"]);
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// RFC 5464, 6785, 5257, 5466: the server's notes and what it offers;
/// the filter run on Junk (found by its special use); a message's note;
/// a search kept on the server; folders' notes, asked folder by folder
/// without LIST-METADATA.
#[test]
fn server_notes_folder_filters_message_notes_and_kept_searches() -> Result<()> {
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let server = crate::sys::thread::spawn(move || {
        let mut seen = Vec::new();
        while let Some(mut p) = Peer::accept(&listener, &acceptor) {
            while let Some((tag, command, _)) = p.command() {
                let upper = command.to_ascii_uppercase();
                if upper.starts_with("LOGIN") {
                } else if upper == "CAPABILITY" {
                    p.send("* CAPABILITY IMAP4rev1 METADATA ANNOTATE-EXPERIMENT-1 IMAPSIEVE=sieve://localhost FILTERS SPECIAL-USE\r\n");
                } else if upper.starts_with("LIST") || upper.starts_with("LSUB") {
                    p.send("* LIST (\\HasNoChildren) \"/\" INBOX\r\n* LIST (\\HasNoChildren \\Junk) \"/\" Spam\r\n");
                } else if upper.starts_with("GETMETADATA") {
                    seen.push(command.clone());
                    if command.contains("\"\" (/shared/comment /shared/admin)") {
                        p.send("* METADATA \"\" (/shared/comment \"Maintenance on Sunday\")\r\n");
                    } else if command.contains("\"Spam\" (/shared/imapsieve/script)") {
                        p.send(
                            "* METADATA \"Spam\" (/shared/imapsieve/script \"report-spam\")\r\n",
                        );
                    } else if command.contains("\"Spam\" (/private/comment /shared/comment)") {
                        p.send("* METADATA \"Spam\" (/shared/comment \"Checked weekly\")\r\n");
                    }
                } else if upper.starts_with("SETMETADATA") || upper.starts_with("UID STORE") {
                    seen.push(command.clone());
                } else if upper.starts_with("SELECT") || upper.starts_with("EXAMINE") {
                    p.send("* 1 EXISTS\r\n* OK [UIDVALIDITY 9] v\r\n* OK [UIDNEXT 8] n\r\n");
                } else if upper.starts_with("UID FETCH") {
                    seen.push(command.clone());
                    p.send("* 1 FETCH (UID 7 ANNOTATION (/comment (\"value.priv\" \"Call Bo\" \"value.shared\" NIL)))\r\n");
                } else if upper == "LOGOUT" {
                    p.send(&format!("* BYE\r\n{tag} OK done\r\n"));
                    break;
                } else if upper.starts_with("ENABLE")
                    || upper.starts_with("NOOP")
                    || upper.starts_with("ID")
                {
                } else {
                    panic!("Unexpected IMAP command: {command}");
                }
                p.ok(&tag);
            }
        }
        seen
    });
    let (b, mut a, path) = backend(&cert)?;
    a.incoming_port = port;
    let notes = b.server_notes(&a)?;
    assert_eq!(notes.comment.as_deref(), Some("Maintenance on Sunday"));
    assert!(notes.folder_notes && notes.message_notes && notes.folder_filters);
    assert!(notes.server_searches);
    assert_eq!(
        b.folder_filter(&a, Folder::Junk)?.as_deref(),
        Some("report-spam")
    );
    b.set_folder_filter(&a, Folder::Junk, Some("learn"))?;
    b.set_folder_filter(&a, Folder::Junk, None)?;
    assert!(
        b.set_folder_filter(&a, Folder::Junk, Some("bad\"name"))
            .is_err()
    );
    let mail = Mail {
        id: format!("{}:INBOX:9:7", a.id),
        account: a.id.as_str().into(),
        remote_folder: "INBOX".into(),
        uid: 7,
        ..Default::default()
    };
    assert_eq!(b.message_note(&a, &mail)?.as_deref(), Some("Call Bo"));
    assert!(b.set_message_note(&a, &mail, Some("Done"))?);
    assert!(b.set_message_note(&a, &mail, None)?);
    // A UID from before the mailbox was reset isn't used.
    let stale = Mail {
        id: format!("{}:INBOX:8:7", a.id),
        ..mail.clone()
    };
    assert!(b.set_message_note(&a, &stale, Some("Wrong")).is_err());
    assert!(b.save_server_search(&a, "invoices", Some("invoice"))?);
    assert_eq!(
        b.folder_comments(&a)?,
        [("Spam".to_owned(), "Checked weekly".to_owned())]
    );
    end_server(&b, &a);
    let seen = server.join().unwrap();
    for wanted in [
        "SETMETADATA \"Spam\" (/shared/imapsieve/script \"learn\")",
        "SETMETADATA \"Spam\" (/shared/imapsieve/script NIL)",
        "UID FETCH 7 (ANNOTATION ((/comment) (\"value.priv\" \"value.shared\")))",
        "UID STORE 7 ANNOTATION (/comment (\"value.priv\" \"Done\"))",
        "UID STORE 7 ANNOTATION (/comment (\"value.priv\" NIL))",
        "SETMETADATA \"\" (/private/filters/descriptions/invoices \"invoice\")",
    ] {
        assert!(seen.iter().any(|c| c == wanted), "{wanted} in {seen:#?}");
    }
    assert!(
        seen.iter()
            .any(|c| c.starts_with("SETMETADATA \"\" (/private/filters/values/invoices \"TEXT ")),
        "{seen:#?}"
    );
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// RFC 5466, 5256 and 5957: the searches kept on the server, the
/// person's own and shared ones, are read by name (a description sent as
/// a literal); one is run on a folder with its FILTER key, the newest
/// matches first, and on All Mail and Starred through the account's
/// folders; the folder is ordered by the senders' names shown, ties
/// newest first. A server without SORT=DISPLAY gives no order by name
/// (its SORT orders by address), but does by size.
#[test]
fn kept_searches_run_on_the_server_and_mailboxes_are_sorted_there() -> Result<()> {
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let server = crate::sys::thread::spawn(move || {
        let mut seen = Vec::new();
        let mut connections = 0;
        'connections: while let Some(mut p) = Peer::accept(&listener, &acceptor) {
            connections += 1;
            let display = connections == 1;
            while let Some((tag, command, _)) = p.command() {
                let upper = command.to_ascii_uppercase();
                if upper.starts_with("LOGIN") {
                } else if upper == "CAPABILITY" {
                    p.send(if display {
                        "* CAPABILITY IMAP4rev1 METADATA FILTERS SORT SORT=DISPLAY\r\n"
                    } else {
                        "* CAPABILITY IMAP4rev1 SORT\r\n"
                    });
                } else if upper.starts_with("LIST") || upper.starts_with("LSUB") {
                    p.send("* LIST (\\HasNoChildren) \"/\" INBOX\r\n");
                } else if upper.starts_with("GETMETADATA") {
                    seen.push(command.clone());
                    p.send("* METADATA \"\" (/private/filters/values/work \"FROM boss\" /private/filters/descriptions/work {13}\r\nFrom the boss /private/filters/values/bills \"SUBJECT invoice\" /shared/filters/values/team \"KEYWORD team\")\r\n");
                } else if upper.starts_with("SELECT") || upper.starts_with("EXAMINE") {
                    p.send("* 3 EXISTS\r\n* OK [UIDVALIDITY 9] v\r\n* OK [UIDNEXT 8] n\r\n");
                } else if upper.starts_with("UID SORT") {
                    seen.push(command.clone());
                    if upper.contains("FILTER") {
                        p.send("* SORT 7 5\r\n");
                    } else {
                        p.send("* SORT 5 3 7\r\n");
                    }
                } else if upper == "LOGOUT" {
                    p.send(&format!("* BYE\r\n{tag} OK done\r\n"));
                    if !display {
                        break 'connections;
                    }
                    break;
                } else if upper.starts_with("ENABLE")
                    || upper.starts_with("NOOP")
                    || upper.starts_with("ID")
                {
                } else {
                    panic!("Unexpected IMAP command: {command}");
                }
                p.ok(&tag);
            }
        }
        seen
    });
    let (b, mut a, path) = backend(&cert)?;
    a.incoming_port = port;
    let mail = |uid: u32, date: i64| Mail {
        id: format!("{}:INBOX:9:{uid}", a.id),
        account: a.id.as_str().into(),
        folder: Folder::Inbox,
        remote_folder: "INBOX".into(),
        uid,
        date,
        subject: format!("Message {uid}"),
        ..Default::default()
    };
    b.store
        .save_messages(&[mail(3, 30), mail(5, 50), mail(7, 70)])?;
    let kept = b.kept_searches(&a)?;
    assert_eq!(
        kept,
        [
            KeptSearch {
                name: "bills".into(),
                criteria: "SUBJECT invoice".into(),
                description: None,
                shared: false,
            },
            KeptSearch {
                name: "work".into(),
                criteria: "FROM boss".into(),
                description: Some("From the boss".into()),
                shared: false,
            },
            KeptSearch {
                name: "team".into(),
                criteria: "KEYWORD team".into(),
                description: None,
                shared: true,
            },
        ]
    );
    let inbox = Mailbox::from(Folder::Inbox);
    let found = b.run_server_search(&a, &inbox, "work", 200)?;
    assert_eq!(found.total, 2);
    let uids: Vec<u32> = found.mails.iter().map(|m| m.uid).collect();
    assert_eq!(uids, [7, 5]);
    // All Mail looks in the account's folders (here only INBOX), Starred
    // at their flagged mail; never in Drafts, nor names the server
    // couldn't be asked for.
    let everywhere = b.run_server_search(&a, &Mailbox::from(Folder::All), "work", 200)?;
    assert_eq!(everywhere.mails.len(), 2);
    b.run_server_search(&a, &Mailbox::from(Folder::Starred), "work", 200)?;
    assert!(
        b.run_server_search(&a, &Mailbox::from(Folder::Drafts), "work", 200)
            .is_err()
    );
    assert!(b.run_server_search(&a, &inbox, "two words", 200).is_err());
    assert!(b.run_server_search(&a, &inbox, "tab\tname", 200).is_err());
    let order = b
        .server_order(&a, &inbox, SortBy::Sender, false)?
        .expect("SORT=DISPLAY");
    assert_eq!(order.uids, [5, 3, 7]);
    assert!(order.complete);
    assert_eq!(order.prefix, format!("{}:INBOX:9:", a.id));
    assert_eq!(order.remote, "INBOX");
    // Without SORT=DISPLAY, on a new connection: no order by name from
    // the server, but one by size.
    b.disconnect(&a.id);
    assert!(
        b.server_order(&a, &inbox, SortBy::Recipient, true)?
            .is_none()
    );
    let by_size = b
        .server_order(&a, &inbox, SortBy::Size, true)?
        .expect("SORT");
    assert_eq!(by_size.uids, [5, 3, 7]);
    b.disconnect(&a.id);
    let seen = server.join().unwrap();
    assert_eq!(
        seen,
        [
            "GETMETADATA (MAXSIZE 65536 DEPTH 1) \"\" (/private/filters/values /private/filters/descriptions /shared/filters/values /shared/filters/descriptions)",
            "UID SORT (REVERSE DATE) US-ASCII FILTER \"work\"",
            "UID SORT (REVERSE DATE) US-ASCII FILTER \"work\"",
            "UID SORT (REVERSE DATE) US-ASCII FILTER \"work\" FLAGGED",
            "UID SORT (DISPLAYFROM REVERSE DATE) US-ASCII ALL",
            "UID SORT (REVERSE SIZE REVERSE DATE) US-ASCII ALL",
        ]
    );
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// RFC 8437: a changed password signs the open connection in again
/// (UNAUTHENTICATE, then what the server offers once signed out, the way
/// a new connection chooses: here AUTHENTICATE PLAIN with SASL-IR, LOGIN
/// being disabled), keeping it; the next command goes over the same
/// connection, and asks for the capabilities again.
#[test]
fn a_new_password_signs_the_open_connection_in_again() -> Result<()> {
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let server = crate::sys::thread::spawn(move || {
        let mut seen = Vec::new();
        let mut connections = 0;
        'connections: while let Some(mut p) = Peer::accept(&listener, &acceptor) {
            connections += 1;
            while let Some((tag, command, _)) = p.command() {
                let upper = command.to_ascii_uppercase();
                if upper.starts_with("LOGIN") {
                } else if upper == "CAPABILITY" {
                    seen.push(command.clone());
                    p.send("* CAPABILITY IMAP4rev1 ACL UNAUTHENTICATE SASL-IR LOGINDISABLED AUTH=PLAIN AUTH=NTLM\r\n");
                } else if upper.starts_with("GETACL") {
                    p.send("* ACL \"Team\" qa@example.com lr\r\n");
                } else if upper.starts_with("MYRIGHTS") {
                    p.send("* MYRIGHTS \"Team\" lrsa\r\n");
                } else if upper.starts_with("LIST") || upper.starts_with("LSUB") {
                    p.send("* LIST (\\HasNoChildren) \"/\" Team\r\n");
                } else if upper == "UNAUTHENTICATE" || upper.starts_with("AUTHENTICATE PLAIN") {
                    seen.push(command.clone());
                } else if upper == "LOGOUT" {
                    p.send(&format!("* BYE\r\n{tag} OK done\r\n"));
                    break 'connections;
                } else {
                    panic!("Unexpected IMAP command: {command}");
                }
                p.ok(&tag);
            }
        }
        (seen, connections)
    });
    let (b, mut a, path) = backend(&cert)?;
    a.incoming_port = port;
    let team = Mailbox::Remote("Team".into());
    b.mailbox_acl(&a, &team)?;
    assert!(b.sign_in_again(&a, "new secret"));
    b.mailbox_acl(&a, &team)?;
    b.disconnect(&a.id);
    let (seen, connections) = server.join().unwrap();
    assert_eq!(connections, 1);
    let plain = crate::sync::sasl::encode(format!("\0{}\0new secret", a.login()).as_bytes());
    // After the sign-in's own capability checks: what it offers signed
    // out, then signed in.
    assert!(
        seen.ends_with(&[
            "UNAUTHENTICATE".to_owned(),
            "CAPABILITY".to_owned(),
            format!("AUTHENTICATE PLAIN {plain}"),
            "CAPABILITY".to_owned(),
        ]),
        "{seen:?}"
    );
    // Without an open connection there's nothing to keep.
    assert!(!b.sign_in_again(&a, "new secret"));
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// RFC 5465 §5.4–5.5: the inbox's watch asks to hear of folders made,
/// renamed, deleted or (un)subscribed elsewhere (asking again without them
/// where the server can't, [BADEVENT]). A burst of LIST lines, its own
/// mailbox's among them, asks for one check, and that check lists the
/// folders again: a folder deleted elsewhere is gone from those kept here.
#[test]
fn folder_changes_heard_while_idle_relist_the_folders() -> Result<()> {
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let renamed = Arc::new(AtomicBool::new(false));
    let gone = renamed.clone();
    // Two connections: the watch's, then the check's (which logs out last).
    let mut logouts = 0;
    let server = crate::sys::thread::spawn(move || {
        let mut seen = Vec::new();
        let mut idles = 0;
        'connections: while let Some(mut p) = Peer::accept(&listener, &acceptor) {
            while let Some((tag, command, _)) = p.command() {
                let upper = command.to_ascii_uppercase();
                seen.push(command.clone());
                if upper.starts_with("LOGIN") {
                } else if upper == "CAPABILITY" {
                    p.send("* CAPABILITY IMAP4rev1 IDLE NOTIFY\r\n");
                } else if upper.starts_with("LIST") {
                    p.send("* LIST () \"/\" INBOX\r\n* LIST () \"/\" Work\r\n");
                    if !gone.load(std::sync::atomic::Ordering::SeqCst) {
                        p.send("* LIST () \"/\" Old\r\n");
                    }
                } else if upper.starts_with("EXAMINE") || upper.starts_with("SELECT") {
                    p.send(
                        "* 0 EXISTS\r\n* OK [UIDVALIDITY 42] stable\r\n* OK [UIDNEXT 1] next\r\n",
                    );
                } else if upper.starts_with("NOTIFY SET") && upper.contains("MAILBOXNAME") {
                    p.send(&format!("{tag} NO [BADEVENT (MessageNew MessageExpunge FlagChange MailboxName)] not that\r\n"));
                    continue;
                } else if upper.starts_with("NOTIFY SET") {
                } else if upper.starts_with("UID SEARCH") {
                    p.send("* SEARCH\r\n");
                } else if upper == "IDLE" {
                    p.send("+ idling\r\n");
                    idles += 1;
                    if idles == 1 {
                        crate::sys::thread::sleep(Duration::from_millis(100));
                        // Elsewhere: Old deleted, Work renamed and back, and
                        // a LIST about the watched mailbox itself.
                        gone.store(true, std::sync::atomic::Ordering::SeqCst);
                        p.send("* LIST (\\NonExistent) \"/\" Old\r\n* LIST () \"/\" Work\r\n* LIST () \"/\" INBOX\r\n");
                    }
                    match p.line() {
                        Some(done) => {
                            seen.push(done.trim_end().to_owned());
                            p.ok(&tag);
                        }
                        // The watch stopped by closing its connection.
                        None => {
                            logouts += 1;
                            if logouts == 2 {
                                break 'connections;
                            }
                            continue 'connections;
                        }
                    }
                    continue;
                } else if upper == "LOGOUT" {
                    p.send(&format!("* BYE\r\n{tag} OK done\r\n"));
                    logouts += 1;
                    if logouts == 2 {
                        break 'connections;
                    }
                    continue 'connections;
                } else {
                    panic!("Unexpected IMAP command: {command}");
                }
                p.ok(&tag);
            }
        }
        seen
    });
    let (b, mut a, path) = backend(&cert)?;
    a.incoming_port = port;
    let b = Arc::new(b);
    // Folders as an earlier check kept them.
    b.store.save_folders(
        &a.id,
        &custom_folders(&[
            crate::sync::transport::Name::for_test("Work", "/", &[]),
            crate::sync::transport::Name::for_test("Old", "/", &[]),
        ]),
    )?;
    let (tx, rx) = std::sync::mpsc::channel();
    b.watch_inbox(&a, move |m| {
        let _ = tx.send(m);
    });
    let asked = rx
        .recv_timeout(Duration::from_secs(10))
        .expect("a check was asked for");
    assert_eq!(asked, Mailbox::Standard(Folder::Inbox));
    // One burst, one check.
    crate::sys::thread::sleep(Duration::from_millis(300));
    let more: Vec<Mailbox> = rx.try_iter().collect();
    assert!(more.is_empty(), "the burst asked for one check: {more:?}");
    // That check lists the folders again: Old is gone. (The fixture
    // serves one connection at a time: the watch's ends first.)
    b.stop_watching(&a.id);
    b.sync(&a, asked, 50)?;
    let kept: Vec<String> = b.store.folders(&a.id).into_iter().map(|f| f.name).collect();
    assert_eq!(kept, ["Work"]);
    b.disconnect(&a.id);
    let seen = server.join().unwrap();
    let notify: Vec<&String> = seen
        .iter()
        .filter(|c| c.starts_with("NOTIFY SET"))
        .collect();
    assert_eq!(notify.len(), 2, "{seen:?}");
    assert!(
        notify[0].contains("MailboxName SubscriptionChange"),
        "{notify:?}"
    );
    assert!(!notify[1].contains("MailboxName"), "{notify:?}");
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// RFC 9755 §4 (Appendix B.1): with UTF8=ACCEPT on, a message whose
/// headers are UTF-8 itself is appended with plain APPEND; only a server
/// still following RFC 6855 that refuses it gets APPEND's UTF8 form with a
/// literal8.
#[test]
fn utf8_messages_are_appended_as_utf8() -> Result<()> {
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let server = crate::sys::thread::spawn(move || {
        let mut appends = Vec::new();
        'connections: while let Some(mut p) = Peer::accept(&listener, &acceptor) {
            while let Some((tag, command, literals)) = command_with_literals(&mut p) {
                let upper = command.to_ascii_uppercase();
                if upper.starts_with("LOGIN") {
                } else if upper == "CAPABILITY" {
                    p.send("* CAPABILITY IMAP4rev1 ENABLE UTF8=ACCEPT UIDPLUS\r\n");
                } else if upper.starts_with("ENABLE") {
                    p.send("* ENABLED UTF8=ACCEPT\r\n");
                } else if upper.starts_with("LIST") {
                    p.send("* LIST () \"/\" INBOX\r\n* LIST (\\Sent) \"/\" Sent\r\n");
                } else if upper.starts_with("SELECT") {
                    p.send("* 0 EXISTS\r\n* OK [UIDVALIDITY 42] stable\r\n");
                } else if upper.starts_with("UID SEARCH") {
                    p.send("* SEARCH\r\n");
                } else if upper.starts_with("APPEND") {
                    let refused_plain = !upper.contains("UTF8")
                        && literals
                            .iter()
                            .any(|l: &Vec<u8>| std::str::from_utf8(l).is_ok_and(|t| !t.is_ascii()));
                    appends.push((command.clone(), literals));
                    if refused_plain {
                        // As an RFC 6855 server: 8-bit headers want UTF8.
                        p.send(&format!("{tag} NO [CANNOT] Use APPEND UTF8\r\n"));
                        continue;
                    }
                    p.send(&format!(
                        "{tag} OK [APPENDUID 42 {}] Saved\r\n",
                        appends.len()
                    ));
                    continue;
                } else if upper == "LOGOUT" {
                    p.send(&format!("* BYE\r\n{tag} OK done\r\n"));
                    break 'connections;
                } else {
                    panic!("Unexpected IMAP command: {command}");
                }
                p.ok(&tag);
            }
        }
        appends
    });
    let (b, mut a, path) = backend(&cert)?;
    a.incoming_port = port;
    let international = "From: José <josé@example.com>\r\nSubject: Olá\r\nMessage-ID: <u@example.com>\r\n\r\nCorpo.\r\n";
    let ascii = "From: Ana <ana@example.com>\r\nSubject: Hi\r\nMessage-ID: <a@example.com>\r\n\r\nBody.\r\n";
    b.with_imap(&a, |c| b.file_sent_copy(c, &a, international.as_bytes()))?;
    b.with_imap(&a, |c| b.file_sent_copy(c, &a, ascii.as_bytes()))?;
    b.disconnect(&a.id);
    let appends = server.join().unwrap();
    // Plainly first (RFC 9755), then, refused, with the UTF8 item.
    assert_eq!(appends.len(), 3, "{appends:?}");
    assert!(!appends[0].0.contains("UTF8"), "{:?}", appends[0].0);
    assert_eq!(appends[1].0, "APPEND \"Sent\" (\\Seen) UTF8 (~{})");
    assert_eq!(appends[1].1, [international.as_bytes().to_vec()]);
    assert!(!appends[2].0.contains("UTF8"), "{:?}", appends[2].0);
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// Follow-up reminders on a server with METADATA: the list merges with what
/// another computer shared there (its new wait kept, a wait it stopped
/// stopped here too) and goes back merged; and before reminding, the
/// server is asked whether the overdue message was answered, so a reply
/// not downloaded still ends the wait.
#[test]
fn follow_ups_are_shared_and_replies_found_on_the_server() -> Result<()> {
    use crate::manage::backend::FollowUp;
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let now = chrono::Utc::now().timestamp();
    let ms = chrono::Utc::now().timestamp_millis();
    let waiting = |id: &str, due: i64, changed: i64| FollowUp {
        message_id: id.into(),
        subject: format!("About {id}"),
        to: "ana@example.org".into(),
        sent: now - 3 * 86400,
        due,
        reminded: false,
        changed,
    };
    // Shared by another computer: a new wait, and one it stopped since this
    // computer last saw it.
    let theirs = serde_json::json!({
        "waiting": [waiting("<theirs@me>", now + 86400, ms - 1000)],
        "gone": [{ "message_id": "<stopped@me>", "at": ms + 60_000 }],
    })
    .to_string();
    let server = crate::sys::thread::spawn(move || {
        let mut stored = Some(theirs);
        let mut searches = Vec::new();
        while let Some(mut p) = Peer::accept(&listener, &acceptor) {
            while let Some((tag, command, literal)) = p.command() {
                let upper = command.to_ascii_uppercase();
                if upper == "CAPABILITY" {
                    p.send("* CAPABILITY IMAP4rev1 METADATA\r\n");
                } else if upper.starts_with("LIST") {
                    p.send("* LIST () \"/\" INBOX\r\n* LIST (\\Archive) \"/\" \"Archive\"\r\n");
                } else if upper.starts_with("GETMETADATA") {
                    match &stored {
                        Some(v) => p.send(&format!(
                            "* METADATA \"INBOX\" (/private/vendor/tech.pinal.picacho/follow-ups {{{}}}\r\n{v})\r\n",
                            v.len()
                        )),
                        None => p.send("* METADATA \"INBOX\" (/private/vendor/tech.pinal.picacho/follow-ups NIL)\r\n"),
                    }
                } else if upper.starts_with("SETMETADATA") {
                    stored = if !literal.is_empty() {
                        Some(String::from_utf8_lossy(&literal).into_owned())
                    } else if command.trim_end().ends_with("NIL)") {
                        None
                    } else {
                        let start = command.find("follow-ups \"").unwrap() + "follow-ups \"".len();
                        let end = command.rfind("\")").unwrap();
                        Some(
                            command[start..end]
                                .replace("\\\"", "\"")
                                .replace("\\\\", "\\"),
                        )
                    };
                } else if upper.starts_with("SELECT") || upper.starts_with("EXAMINE") {
                    p.send("* 1 EXISTS\r\n* OK [UIDVALIDITY 7] ok\r\n* OK [UIDNEXT 6] ok\r\n");
                } else if upper.starts_with("UID SEARCH") {
                    searches.push(command.clone());
                    // Ana's answer to the overdue one is in the inbox.
                    if command.contains("<overdue@me>") && searches.len() == 1 {
                        p.send("* SEARCH 5\r\n");
                    } else {
                        p.send("* SEARCH\r\n");
                    }
                } else if upper.starts_with("UID FETCH") {
                    let header =
                        "From: Ana Lima <ana@example.org>\r\nSubject: Re: About it\r\n\r\n";
                    p.send(&format!(
                        "* 1 FETCH (UID 5 BODY[HEADER.FIELDS (FROM SUBJECT AUTO-SUBMITTED X-AUTOREPLY X-AUTORESPOND PRECEDENCE)] {{{}}}\r\n{header})\r\n",
                        header.len()
                    ));
                } else if upper == "LOGOUT" {
                    p.send(&format!("* BYE\r\n{tag} OK done\r\n"));
                    break;
                }
                p.ok(&tag);
            }
        }
        (stored, searches)
    });
    let (b, mut a, path) = backend(&cert)?;
    a.incoming_port = port;
    b.store.save_account(&a)?;
    b.note_follow_up(&a.id, waiting("<overdue@me>", now - 60, 0))?;
    b.note_follow_up(&a.id, waiting("<stopped@me>", now + 86400, 0))?;
    let check = b.check_follow_ups_online(&a, true)?;
    // Answered on the server: not reminded of, no longer waited on.
    assert!(check.due.is_empty(), "{check:?}");
    assert_eq!(check.replied.len(), 1);
    assert_eq!(check.replied[0].0.message_id, "<overdue@me>");
    assert_eq!(check.replied[0].1, "Ana Lima");
    let ids: Vec<String> = b
        .follow_ups(&a.id)
        .into_iter()
        .map(|f| f.message_id)
        .collect();
    assert_eq!(ids, ["<theirs@me>"]);
    b.disconnect(&a.id);
    drop(listener_closer(port));
    let (stored, searches) = server.join().unwrap();
    // What went back: the other computer's wait, and both stops.
    let stored: serde_json::Value = serde_json::from_str(&stored.expect("shared"))?;
    let waiting: Vec<&str> = stored["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["message_id"].as_str().unwrap())
        .collect();
    assert_eq!(waiting, ["<theirs@me>"]);
    let mut gone: Vec<&str> = stored["gone"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| g["message_id"].as_str().unwrap())
        .collect();
    gone.sort();
    assert_eq!(gone, ["<overdue@me>", "<stopped@me>"]);
    // The server's search leaves out mail of the account's own and automatic mail.
    assert!(
        searches[0].contains("HEADER In-Reply-To \"<overdue@me>\""),
        "{searches:?}"
    );
    assert!(
        searches[0].contains("NOT FROM \"")
            && searches[0].contains("NOT HEADER Auto-Submitted auto")
    );
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// Ends a fixture's accept loop: one last connection that closes at once.
fn listener_closer(port: u16) -> Option<TcpStream> {
    TcpStream::connect(("127.0.0.1", port)).ok()
}

/// Follow-up reminders on an IMAP server without METADATA: the list is
/// kept in a note appended to a Picacho folder (made for it), replaced as
/// it changes (one note at a time), and read by another computer.
#[test]
fn follow_ups_are_shared_through_a_note_without_metadata() -> Result<()> {
    use crate::manage::backend::FollowUp;
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let server = crate::sys::thread::spawn(move || {
        let mut folder_made = false;
        // The Picacho folder's messages: (uid, source, deleted).
        let mut notes: Vec<(u32, Vec<u8>, bool)> = Vec::new();
        let mut next = 1;
        let mut selected = String::new();
        while let Some(mut p) = Peer::accept(&listener, &acceptor) {
            while let Some((tag, command, literal)) = p.command() {
                let upper = command.to_ascii_uppercase();
                if upper == "CAPABILITY" {
                    p.send("* CAPABILITY IMAP4rev1 UIDPLUS\r\n");
                } else if upper.starts_with("LIST") {
                    p.send("* LIST () \"/\" INBOX\r\n");
                    if folder_made {
                        p.send("* LIST () \"/\" Picacho\r\n");
                    }
                } else if upper.starts_with("CREATE") {
                    folder_made = command.contains("Picacho");
                } else if upper.starts_with("SELECT") || upper.starts_with("EXAMINE") {
                    selected = command
                        .split_whitespace()
                        .nth(1)
                        .unwrap_or_default()
                        .trim_matches('"')
                        .to_owned();
                    let count = if selected == "Picacho" {
                        notes.iter().filter(|n| !n.2).count()
                    } else {
                        0
                    };
                    p.send(&format!("* {count} EXISTS\r\n* OK [UIDVALIDITY 3] ok\r\n* OK [UIDNEXT {next}] ok\r\n"));
                    p.send(&format!("{tag} OK [READ-WRITE] done\r\n"));
                    continue;
                } else if upper.starts_with("APPEND") {
                    assert!(
                        command.contains("Picacho") && upper.contains("\\SEEN"),
                        "{command}"
                    );
                    notes.push((next, literal, false));
                    p.send(&format!("{tag} OK [APPENDUID 3 {next}] done\r\n"));
                    next += 1;
                    continue;
                } else if upper.starts_with("UID SEARCH") {
                    if selected == "Picacho" && command.contains("X-Picacho-Note") {
                        let uids: Vec<String> = notes
                            .iter()
                            .filter(|n| !n.2)
                            .map(|n| n.0.to_string())
                            .collect();
                        p.send(&format!("* SEARCH {}\r\n", uids.join(" ")));
                    } else {
                        p.send("* SEARCH\r\n");
                    }
                } else if upper.starts_with("UID FETCH") {
                    for (i, (uid, raw, _)) in notes.iter().filter(|n| !n.2).enumerate() {
                        if command.contains(&uid.to_string()) {
                            p.send(&format!(
                                "* {} FETCH (UID {uid} BODY[] {{{}}}\r\n",
                                i + 1,
                                raw.len()
                            ));
                            p.send_bytes(raw);
                            p.send(")\r\n");
                        }
                    }
                } else if upper.starts_with("UID STORE") {
                    let set = command
                        .split_whitespace()
                        .nth(2)
                        .unwrap_or_default()
                        .to_owned();
                    for n in &mut notes {
                        if set.split(',').any(|u| u == n.0.to_string()) {
                            n.2 = true;
                        }
                    }
                } else if upper == "LOGOUT" {
                    p.send(&format!("* BYE\r\n{tag} OK done\r\n"));
                    break;
                }
                p.ok(&tag);
            }
        }
        notes.into_iter().filter(|n| !n.2).collect::<Vec<_>>()
    });
    let now = chrono::Utc::now().timestamp();
    let waiting = |id: &str| FollowUp {
        message_id: id.into(),
        subject: "Plans".into(),
        to: "ana@example.org".into(),
        sent: now - 3600,
        due: now + 86400,
        ..Default::default()
    };
    let (b, mut a, path) = backend(&cert)?;
    a.incoming_port = port;
    b.store.save_account(&a)?;
    b.note_follow_up(&a.id, waiting("<one@me>"))?;
    b.sync_follow_ups(&a, true)?;
    b.note_follow_up(&a.id, waiting("<two@me>"))?;
    b.sync_follow_ups(&a, true)?;
    b.disconnect(&a.id);
    // Another computer.
    let (b2, mut a2, path2) = backend(&cert)?;
    a2.incoming_port = port;
    b2.store.save_account(&a2)?;
    assert!(b2.sync_follow_ups(&a2, true)?);
    let mut ids: Vec<String> = b2
        .follow_ups(&a2.id)
        .into_iter()
        .map(|f| f.message_id)
        .collect();
    ids.sort();
    assert_eq!(ids, ["<one@me>", "<two@me>"]);
    b2.disconnect(&a2.id);
    drop(listener_closer(port));
    let left = server.join().unwrap();
    assert_eq!(left.len(), 1, "one note at a time");
    drop((b, b2));
    crate::sys::fs::remove_dir_all(path)?;
    crate::sys::fs::remove_dir_all(path2)?;
    Ok(())
}

/// Notes on messages on an IMAP server without ANNOTATE or METADATA: kept
/// here, shared through a note in the Picacho folder, read by another
/// computer, and removed there for both.
#[test]
fn message_notes_are_shared_through_a_note_without_annotate() -> Result<()> {
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let server = crate::sys::thread::spawn(move || {
        let mut folder_made = false;
        let mut notes: Vec<(u32, Vec<u8>, bool)> = Vec::new();
        let mut next = 1;
        let mut selected = String::new();
        while let Some(mut p) = Peer::accept(&listener, &acceptor) {
            while let Some((tag, command, literal)) = p.command() {
                let upper = command.to_ascii_uppercase();
                if upper == "CAPABILITY" {
                    p.send("* CAPABILITY IMAP4rev1 UIDPLUS\r\n");
                } else if upper.starts_with("LIST") {
                    p.send("* LIST () \"/\" INBOX\r\n");
                    if folder_made {
                        p.send("* LIST () \"/\" Picacho\r\n");
                    }
                } else if upper.starts_with("CREATE") {
                    folder_made = command.contains("Picacho");
                } else if upper.starts_with("SELECT") || upper.starts_with("EXAMINE") {
                    selected = command
                        .split_whitespace()
                        .nth(1)
                        .unwrap_or_default()
                        .trim_matches('"')
                        .to_owned();
                    let count = if selected == "Picacho" {
                        notes.iter().filter(|n| !n.2).count()
                    } else {
                        0
                    };
                    p.send(&format!("* {count} EXISTS\r\n* OK [UIDVALIDITY 3] ok\r\n* OK [UIDNEXT {next}] ok\r\n"));
                    p.send(&format!("{tag} OK [READ-WRITE] done\r\n"));
                    continue;
                } else if upper.starts_with("APPEND") {
                    assert!(command.contains("Picacho"), "{command}");
                    notes.push((next, literal, false));
                    p.send(&format!("{tag} OK [APPENDUID 3 {next}] done\r\n"));
                    next += 1;
                    continue;
                } else if upper.starts_with("UID SEARCH") {
                    if selected == "Picacho" && command.contains("X-Picacho-Note") {
                        let uids: Vec<String> = notes
                            .iter()
                            .filter(|n| !n.2)
                            .map(|n| n.0.to_string())
                            .collect();
                        p.send(&format!("* SEARCH {}\r\n", uids.join(" ")));
                    } else {
                        p.send("* SEARCH\r\n");
                    }
                } else if upper.starts_with("UID FETCH") {
                    for (i, (uid, raw, _)) in notes.iter().filter(|n| !n.2).enumerate() {
                        if command.contains(&uid.to_string()) {
                            if upper.contains("RFC822.SIZE") {
                                p.send(&format!(
                                    "* {} FETCH (UID {uid} RFC822.SIZE {})\r\n",
                                    i + 1,
                                    raw.len()
                                ));
                                continue;
                            }
                            p.send(&format!(
                                "* {} FETCH (UID {uid} BODY[] {{{}}}\r\n",
                                i + 1,
                                raw.len()
                            ));
                            p.send_bytes(raw);
                            p.send(")\r\n");
                        }
                    }
                } else if upper.starts_with("UID STORE") {
                    let set = command
                        .split_whitespace()
                        .nth(2)
                        .unwrap_or_default()
                        .to_owned();
                    for n in &mut notes {
                        if set.split(',').any(|u| u == n.0.to_string()) {
                            n.2 = true;
                        }
                    }
                } else if upper == "LOGOUT" {
                    p.send(&format!("* BYE\r\n{tag} OK done\r\n"));
                    break;
                }
                p.ok(&tag);
            }
        }
        notes.into_iter().filter(|n| !n.2).collect::<Vec<_>>()
    });
    let (b, mut a, path) = backend(&cert)?;
    a.incoming_port = port;
    b.store.save_account(&a)?;
    let mail = Mail {
        id: format!("{}:INBOX:3:7", a.id),
        account: a.id.as_str().into(),
        remote_folder: "INBOX".into(),
        uid: 7,
        message_id: "<plans@example.org>".into(),
        ..Default::default()
    };
    // The server keeps no notes itself: kept here, and shared.
    assert!(b.set_message_note(&a, &mail, Some("Call Bo\nTuesday"))?);
    assert_eq!(
        b.message_note(&a, &mail)?.as_deref(),
        Some("Call Bo\nTuesday")
    );
    assert!(b.message_note_keys(&a.id).contains("<plans@example.org>"));
    b.share_message_notes(&a, true)?;
    b.disconnect(&a.id);
    // Another computer reads it, by the message's Message-ID (wherever
    // the message is there), and removes it.
    let (b2, mut a2, path2) = backend(&cert)?;
    a2.id = a.id.clone();
    a2.incoming_port = port;
    b2.store.save_account(&a2)?;
    assert!(b2.share_message_notes(&a2, true)?);
    let elsewhere = Mail {
        id: format!("{}:Archive:5:1", a2.id),
        remote_folder: "Archive".into(),
        uid: 1,
        ..mail.clone()
    };
    assert_eq!(
        b2.message_note_here(&a2.id, &elsewhere).as_deref(),
        Some("Call Bo\nTuesday")
    );
    assert!(b2.set_message_note(&a2, &elsewhere, None)?);
    b2.share_message_notes(&a2, true)?;
    b2.disconnect(&a2.id);
    // Gone here too.
    assert!(b.share_message_notes(&a, true)?);
    assert_eq!(b.message_note_here(&a.id, &mail), None);
    // Sharing off: nothing goes to the server.
    b.set_message_notes_shared(false)?;
    assert!(b.set_message_note(&a, &mail, Some("Only here"))?);
    assert!(!b.share_message_notes(&a, true)?);
    b.disconnect(&a.id);
    drop(listener_closer(port));
    let left = server.join().unwrap();
    assert_eq!(left.len(), 1, "one note at a time");
    drop((b, b2));
    crate::sys::fs::remove_dir_all(path)?;
    crate::sys::fs::remove_dir_all(path2)?;
    Ok(())
}

/// A note on a server that keeps notes itself (ANNOTATE), written while it
/// can't be reached: kept here meanwhile, and written to the annotation
/// (several lines, as a literal) the next time the message is opened.
#[test]
fn a_note_written_offline_reaches_the_annotation_later() -> Result<()> {
    let (cert, acceptor) = tls_fixture()?;
    let closed = TcpListener::bind("127.0.0.1:0")?.local_addr()?.port();
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let server = crate::sys::thread::spawn(move || {
        let mut stored: Vec<(String, Vec<u8>)> = Vec::new();
        'connections: while let Some(mut p) = Peer::accept(&listener, &acceptor) {
            while let Some((tag, command, literal)) = p.command() {
                let upper = command.to_ascii_uppercase();
                if upper == "CAPABILITY" {
                    p.send("* CAPABILITY IMAP4rev1 ANNOTATE-EXPERIMENT-1\r\n");
                } else if upper.starts_with("LIST") {
                    p.send("* LIST () \"/\" INBOX\r\n");
                } else if upper.starts_with("SELECT") || upper.starts_with("EXAMINE") {
                    p.send("* 1 EXISTS\r\n* OK [UIDVALIDITY 9] v\r\n* OK [UIDNEXT 8] n\r\n");
                } else if upper.starts_with("UID STORE") {
                    stored.push((command.clone(), literal));
                } else if upper.starts_with("UID FETCH") {
                    p.send("* 1 FETCH (UID 7 ANNOTATION (/comment (\"value.priv\" NIL \"value.shared\" NIL)))\r\n");
                } else if upper == "LOGOUT" {
                    p.send(&format!("* BYE\r\n{tag} OK done\r\n"));
                    break 'connections;
                }
                p.ok(&tag);
            }
        }
        stored
    });
    let (b, mut a, path) = backend(&cert)?;
    a.incoming_port = closed;
    let mail = Mail {
        id: format!("{}:INBOX:9:7", a.id),
        account: a.id.as_str().into(),
        remote_folder: "INBOX".into(),
        uid: 7,
        message_id: "<m@example.org>".into(),
        ..Default::default()
    };
    assert!(b.set_message_note(&a, &mail, Some("one\ntwo"))?);
    assert_eq!(b.message_note(&a, &mail)?.as_deref(), Some("one\ntwo"));
    a.incoming_port = port;
    assert_eq!(b.message_note(&a, &mail)?.as_deref(), Some("one\ntwo"));
    // Nothing waits any more: the annotation has it.
    assert!(
        b.store
            .message_note_entry(&a.id, "<m@example.org>")
            .is_none()
    );
    assert_eq!(
        b.store
            .cached_message_note(&a.id, "<m@example.org>")
            .as_deref(),
        Some("one\ntwo")
    );
    b.disconnect(&a.id);
    let stored = server.join().unwrap();
    assert_eq!(stored.len(), 1, "{stored:?}");
    assert!(
        stored[0].0.contains("ANNOTATION (/comment"),
        "{}",
        stored[0].0
    );
    assert_eq!(stored[0].1, b"one\r\ntwo");
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// Snoozed mail on a server with METADATA, as earlier versions keep it:
/// their array of snoozed messages (without dates) is merged in and kept
/// an array, which they still read; messages no longer snoozed go in an
/// entry of their own beside it.
#[test]
fn snoozes_share_through_metadata_as_earlier_versions_read_them() -> Result<()> {
    use crate::manage::backend::Snoozed;
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let until = chrono::Utc::now().timestamp() + 86400;
    let older = format!(
        r#"[{{"message_id":"<old@x>","subject":"Old","sender":"Ana","until":{until},"folder":"Picacho/Snoozed"}}]"#
    );
    let server = crate::sys::thread::spawn(move || {
        let mut values: Vec<(String, String)> =
            vec![("/private/vendor/tech.pinal.picacho/snoozed".into(), older)];
        while let Some(mut p) = Peer::accept(&listener, &acceptor) {
            while let Some((tag, command, literal)) = p.command() {
                let upper = command.to_ascii_uppercase();
                if upper == "CAPABILITY" {
                    p.send("* CAPABILITY IMAP4rev1 METADATA\r\n");
                } else if upper.starts_with("LIST") {
                    p.send("* LIST () \"/\" INBOX\r\n");
                } else if upper.starts_with("GETMETADATA") {
                    let asked: Vec<&str> = command
                        .split(['(', ')', ' '])
                        .filter(|w| w.starts_with("/private"))
                        .collect();
                    let parts: Vec<String> = asked
                        .iter()
                        .map(|e| match values.iter().find(|(k, _)| k == e) {
                            Some((_, v)) => format!("{e} {{{}}}\r\n{v}", v.len()),
                            None => format!("{e} NIL"),
                        })
                        .collect();
                    p.send(&format!("* METADATA \"INBOX\" ({})\r\n", parts.join(" ")));
                } else if upper.starts_with("SETMETADATA") {
                    let entry = command
                        .split_whitespace()
                        .find(|w| w.starts_with("(/private"))
                        .unwrap()
                        .trim_start_matches('(')
                        .to_owned();
                    values.retain(|(k, _)| *k != entry);
                    let value = if !literal.is_empty() {
                        Some(String::from_utf8_lossy(&literal).into_owned())
                    } else if command.trim_end().ends_with("NIL)") {
                        None
                    } else {
                        let start = command.find(&format!("{entry} \"")).unwrap() + entry.len() + 2;
                        let end = command.rfind("\")").unwrap();
                        Some(
                            command[start..end]
                                .replace("\\\"", "\"")
                                .replace("\\\\", "\\"),
                        )
                    };
                    if let Some(v) = value {
                        values.push((entry, v));
                    }
                } else if upper == "LOGOUT" {
                    p.send(&format!("* BYE\r\n{tag} OK done\r\n"));
                    break;
                }
                p.ok(&tag);
            }
        }
        values
    });
    let (b, mut a, path) = backend(&cert)?;
    a.incoming_port = port;
    b.store.save_account(&a)?;
    let snoozed = |id: &str| Snoozed {
        message_id: id.into(),
        subject: "Here".into(),
        sender: "Bo".into(),
        until,
        folder: "Picacho/Snoozed".into(),
        ids: vec![],
        changed: 0,
        by_server: false,
    };
    // Snoozed here, and one woken here since.
    b.save_snoozed(None, &a.id, &[snoozed("<here@x>"), snoozed("<woken@x>")])?;
    b.save_snoozed(None, &a.id, &[snoozed("<here@x>")])?;
    assert!(b.share_snoozed(&a, true)?);
    let mut ids: Vec<String> = b.snoozed(&a.id).into_iter().map(|s| s.message_id).collect();
    ids.sort();
    assert_eq!(ids, ["<here@x>", "<old@x>"]);
    b.disconnect(&a.id);
    drop(listener_closer(port));
    let values = server.join().unwrap();
    let value = |e: &str| {
        values
            .iter()
            .find(|(k, _)| k.ends_with(e))
            .map(|(_, v)| serde_json::from_str::<serde_json::Value>(v).unwrap())
    };
    let entries = value("/snoozed").expect("kept");
    let mut kept: Vec<&str> = entries
        .as_array()
        .expect("an array, as before")
        .iter()
        .map(|s| s["message_id"].as_str().unwrap())
        .collect();
    kept.sort();
    assert_eq!(kept, ["<here@x>", "<old@x>"]);
    let gone = value("/snoozed-gone").expect("removals beside it");
    assert_eq!(gone[0]["message_id"], "<woken@x>");
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// Attachments don't download ahead of time unless asked for: mail
/// carrying them has its text alone read in the background (its structure
/// first, then just the text part), mail without them downloads whole, and
/// opening the first downloads it whole then. Offline, its text still
/// shows. With Download attachments too, everything downloads whole.
#[test]
fn background_downloads_leave_attachments_until_opened() -> Result<()> {
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let with_pdf = "From: Ana <ana@example.com>\r\nSubject: Invoice\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=b\r\n\r\n--b\r\nContent-Type: text/plain; charset=utf-8\r\n\r\nHello\r\n--b\r\nContent-Type: application/pdf; name=invoice.pdf\r\nContent-Disposition: attachment; filename=invoice.pdf\r\nContent-Transfer-Encoding: base64\r\n\r\nJVBERi0xLjQK\r\n--b--\r\n";
    let plain = "From: Ana <ana@example.com>\r\nSubject: Lunch\r\n\r\nNoon?\r\n";
    let structure_7 = "(\"text\" \"plain\" (\"charset\" \"utf-8\") NIL NIL \"7bit\" 5 1 NIL NIL NIL NIL)(\"application\" \"pdf\" (\"name\" \"invoice.pdf\") NIL NIL \"base64\" 14 NIL (\"attachment\" (\"filename\" \"invoice.pdf\")) NIL NIL) \"mixed\" (\"boundary\" \"b\") NIL NIL NIL";
    let server = crate::sys::thread::spawn(move || {
        let mut seen = Vec::new();
        let mut logouts = 0;
        'connections: while let Some(mut p) = Peer::accept(&listener, &acceptor) {
            while let Some((tag, command, _)) = p.command() {
                let upper = command.to_ascii_uppercase();
                seen.push(command.clone());
                let source = |uid: &str| if uid == "7" { with_pdf } else { plain };
                if upper.starts_with("LOGIN") {
                } else if upper == "CAPABILITY" {
                    p.send("* CAPABILITY IMAP4rev1\r\n");
                } else if upper.starts_with("LIST") {
                    p.send("* LIST () \"/\" INBOX\r\n");
                } else if upper.starts_with("SELECT") {
                    p.send("* 2 EXISTS\r\n* OK [UIDVALIDITY 42] stable\r\n");
                } else if upper.contains("BODYSTRUCTURE") {
                    p.send(&format!(
                        "* 1 FETCH (UID 7 BODYSTRUCTURE ({structure_7}))\r\n"
                    ));
                    p.send("* 2 FETCH (UID 8 BODYSTRUCTURE (\"text\" \"plain\" NIL NIL NIL \"7bit\" 7 1 NIL NIL NIL NIL))\r\n");
                    p.send("* 3 FETCH (UID 9 BODYSTRUCTURE ((\"text\" \"plain\" NIL NIL NIL \"7bit\" 5 1 NIL NIL NIL NIL)(\"application\" \"pdf\" NIL NIL NIL \"base64\" 14 NIL (\"attachment\" (\"filename\" \"x.pdf\")) NIL NIL) \"mixed\" (\"boundary\" \"b\") NIL NIL NIL))\r\n");
                } else if upper.contains("BODY.PEEK[HEADER]") {
                    let header = "From: Ana <ana@example.com>\r\nSubject: Invoice\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=b\r\n\r\n";
                    p.send(&format!(
                        "* 1 FETCH (UID 7 BODY[HEADER] {{{}}}\r\n{header})\r\n",
                        header.len()
                    ));
                } else if upper.contains("BODY.PEEK[1]") {
                    p.send("* 1 FETCH (UID 7 BODY[1] {5}\r\nHello)\r\n");
                } else if upper.contains("BODY.PEEK[]") {
                    let uids = command
                        .split_whitespace()
                        .nth(2)
                        .unwrap_or_default()
                        .to_owned();
                    for (i, uid) in uids.split(',').enumerate() {
                        let body = source(uid);
                        p.send(&format!(
                            "* {} FETCH (UID {uid} BODY[] {{{}}}\r\n{body})\r\n",
                            i + 1,
                            body.len()
                        ));
                    }
                } else if upper == "LOGOUT" {
                    // Once to go offline, and once at the end.
                    p.send(&format!("* BYE\r\n{tag} OK done\r\n"));
                    logouts += 1;
                    if logouts == 2 {
                        break 'connections;
                    }
                    continue 'connections;
                } else {
                    panic!("Unexpected IMAP command: {command}");
                }
                p.ok(&tag);
            }
        }
        seen
    });
    let (b, mut a, path) = backend(&cert)?;
    a.incoming_port = port;
    a.sync.offline_days = 0;
    assert_eq!(prefetch_for(&a), Prefetch::Text, "the default");
    let listed = |uid: u32, size: u32| Mail {
        id: format!("{}:INBOX:42:{uid}", a.id),
        account: a.id.as_str().into(),
        folder: Folder::Inbox,
        remote_folder: "INBOX".into(),
        uid,
        size,
        date: 1_700_000_000 + i64::from(uid),
        unread: true,
        ..Mail::default()
    };
    let (invoice, lunch) = (
        listed(7, with_pdf.len() as u32),
        listed(8, plain.len() as u32),
    );
    b.store.save_messages(&[invoice.clone(), lunch.clone()])?;
    assert_eq!(b.download_batch(&a, 10)?, 2);
    assert_eq!(b.download_batch(&a, 10)?, 0, "nothing is read again");
    // Its text, and what it carries, but not the attachment itself.
    let kept = b.store.message(&invoice.id)?.unwrap();
    assert!(b.store.raw(&invoice.id)?.is_none());
    assert!(kept.partial && kept.unread);
    assert_eq!(kept.body.as_deref(), Some("Hello"));
    assert_eq!(kept.attachments().len(), 1);
    assert_eq!(kept.attachments()[0].name, "invoice.pdf");
    assert!(b.store.raw(&lunch.id)?.is_some(), "no attachments: whole");
    let everything = [(a.id.clone(), i64::MIN, Prefetch::Text)];
    assert_eq!(b.store.download_counts(MAX_MESSAGE, &everything)?, (2, 0));
    // Offline, opening it shows the text read before.
    b.disconnect(&a.id);
    let mut offline = a.clone();
    offline.incoming_port = TcpListener::bind("127.0.0.1:0")?.local_addr()?.port();
    let shown = b.read(&offline, &invoice)?;
    assert_eq!(shown.body.as_deref(), Some("Hello"));
    assert!(b.store.raw(&invoice.id)?.is_none());
    // Opened, it downloads whole, its attachment too.
    let opened = b.read(&a, &kept)?;
    assert!(!opened.partial);
    assert!(b.store.raw(&invoice.id)?.is_some());
    assert!(!b.store.message(&invoice.id)?.unwrap().partial);
    let pdf = b.attachment(&a, &opened, opened.attachments()[0].part)?;
    assert!(pdf.starts_with(b"%PDF"));
    // Asked for ahead of time, attachments download with the rest.
    a.sync.offline_attachments = true;
    assert_eq!(prefetch_for(&a), Prefetch::Whole);
    let receipt = listed(9, 400);
    b.store.save_messages(std::slice::from_ref(&receipt))?;
    assert_eq!(b.download_batch(&a, 10)?, 1);
    assert!(b.store.raw(&receipt.id)?.is_some());
    b.disconnect(&a.id);
    let seen = server.join().unwrap();
    let structures: Vec<&String> = seen
        .iter()
        .filter(|c| c.contains("BODYSTRUCTURE"))
        .collect();
    assert_eq!(
        structures.len(),
        1,
        "one FETCH for both, none once whole: {seen:?}"
    );
    let whole: Vec<&String> = seen.iter().filter(|c| c.contains("BODY.PEEK[]")).collect();
    assert_eq!(
        whole
            .iter()
            .map(|c| c.split_whitespace().nth(2).unwrap())
            .collect::<Vec<_>>(),
        ["8", "7", "9"],
        "{seen:?}"
    );
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// Offline over IMAP: a folder made, mail moved into it, mail deleted for
/// good and a folder deleted show at once and wait. The next connection
/// sends them in order: the new folder is named as the server names it
/// (inside the inbox, NAMESPACE says) and the move into it follows; the
/// folder deleted offline isn't deleted, as mail arrived in it since.
#[test]
fn imap_work_done_offline_waits_for_the_connection() -> Result<()> {
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    // Nothing listens here: the server can't be reached.
    let dead = TcpListener::bind("127.0.0.1:0")?.local_addr()?.port();
    let server = crate::sys::thread::spawn(move || {
        let mut seen = Vec::new();
        let mut created: Vec<String> = Vec::new();
        'connections: while let Some(mut p) = Peer::accept(&listener, &acceptor) {
            while let Some((tag, command, _)) = p.command() {
                let upper = command.to_ascii_uppercase();
                if upper == "CAPABILITY" {
                    p.send("* CAPABILITY IMAP4rev1 UIDPLUS NAMESPACE\r\n");
                } else if upper.starts_with("LIST") {
                    p.send("* LIST () \".\" INBOX\r\n* LIST (\\Trash) \".\" Trash\r\n* LIST () \".\" Receipts\r\n* LIST () \".\" Projects\r\n");
                    for name in &created {
                        p.send(&format!("* LIST () \".\" \"{name}\"\r\n"));
                    }
                } else if upper == "NAMESPACE" {
                    p.send("* NAMESPACE ((\"INBOX.\" \".\")) NIL NIL\r\n");
                } else if upper.starts_with("SELECT \"PROJECTS\"") {
                    // Mail arrived since the folder was last seen.
                    p.send("* 4 EXISTS\r\n* OK [UIDVALIDITY 3] ok\r\n* OK [UIDNEXT 12] next\r\n");
                } else if upper.starts_with("SELECT") {
                    p.send(
                        "* 3 EXISTS\r\n* OK [UIDVALIDITY 42] stable\r\n* OK [UIDNEXT 50] next\r\n",
                    );
                } else if upper == "LOGOUT" {
                    p.send(&format!("* BYE\r\n{tag} OK done\r\n"));
                    break 'connections;
                } else if !upper.starts_with("LOGIN") {
                    if let Some(name) = command.strip_prefix("CREATE ") {
                        created.push(name.trim_matches('"').to_owned());
                    }
                    seen.push(command);
                }
                p.ok(&tag);
            }
        }
        seen
    });
    let (b, mut a, path) = backend(&cert)?;
    a.incoming_port = dead;
    let mail = |folder: Folder, remote: &str, uid: u32| Mail {
        id: format!("{}:{remote}:42:{uid}", a.id),
        account: a.id.as_str().into(),
        folder,
        remote_folder: remote.into(),
        uid,
        ..Mail::default()
    };
    let (inbox, trash) = (
        mail(Folder::Inbox, "INBOX", 7),
        mail(Folder::Trash, "Trash", 9),
    );
    b.store.save_messages(&[inbox.clone(), trash.clone()])?;
    let listed = |name: &str| RemoteFolder {
        name: name.into(),
        label: name.into(),
        depth: 0,
        nestable: true,
        subscribed: None,
    };
    b.store
        .save_folders(&a.id, &[listed("Receipts"), listed("Projects")])?;
    b.store.save_mailbox_state(
        &a.id,
        "Projects",
        Some(&crate::manage::store::MailboxState {
            validity: 3,
            uid_next: 10,
            exists: 2,
            ..Default::default()
        }),
    )?;

    // Offline: each shows at once.
    let made = b.create_remote_folder(&a, None, "Travel")?;
    assert!(made.folders.iter().any(|f| f.name == "Travel"));
    let moved = b.change(&a, &inbox, Change::MoveTo("Travel".into()))?;
    assert_eq!(moved.remote_folder, "Travel");
    b.delete_forever(&a, std::slice::from_ref(&trash))?;
    assert!(b.store.message(&trash.id)?.is_none());
    let left = b.delete_remote_folder(&a, "Projects")?;
    assert!(left.iter().all(|f| f.name != "Projects"));
    assert_eq!(b.queued_messages(&a.id), 4);

    // Online: the next change sends them first.
    a.incoming_port = port;
    b.create_remote_folder(&a, None, "Later")?;
    assert_eq!(b.queued_messages(&a.id), 0);
    let problems = b.offline_problems(&a.id);
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].contains("Projects"), "{problems:?}");
    let folders: Vec<String> = b.store.folders(&a.id).into_iter().map(|f| f.name).collect();
    assert!(folders.contains(&"INBOX.Travel".to_owned()), "{folders:?}");
    assert!(
        folders.contains(&"Projects".to_owned()),
        "kept: {folders:?}"
    );
    assert!(!folders.contains(&"Travel".to_owned()), "{folders:?}");
    assert!(
        b.store
            .message(&inbox.id)?
            .is_none_or(|m| m.remote_folder == "INBOX.Travel"),
        "the mail moved into it isn't left in a folder that isn't there"
    );
    b.disconnect(&a.id);
    let seen = server.join().unwrap();
    let wanted = [
        "CREATE \"INBOX.Travel\"",
        "UID COPY 7 \"INBOX.Travel\"",
        "UID EXPUNGE 7",
        "UID STORE 9 +FLAGS.SILENT (\\Deleted)",
        "UID EXPUNGE 9",
        "CREATE \"INBOX.Later\"",
    ];
    let mut at = 0;
    for w in wanted {
        let found = seen[at..]
            .iter()
            .position(|c| c == w)
            .unwrap_or_else(|| panic!("{w} not sent in order: {seen:?}"));
        at += found + 1;
    }
    assert!(
        !seen
            .iter()
            .any(|c| c.to_ascii_uppercase().starts_with("DELETE")),
        "{seen:?}"
    );
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// Encrypted Settings Sync between two computers on a server with
/// METADATA: what's kept there is sealed (no setting or address readable),
/// the list in the clear becomes the marker, a computer without the
/// passphrase stops sharing in the clear and asks for it, and with it takes
/// the settings (workspaces naming its own account). A list too long for
/// an annotation goes in a note, the annotation pointing at it, and back
/// once it fits again (the note removed).
#[test]
fn encrypted_settings_sync_between_two_computers() -> Result<()> {
    use crate::manage::backend::settings_sync::{Group, SyncProblem};
    use crate::manage::workspaces::Workspaces;
    use std::sync::Mutex;
    #[derive(Default)]
    struct Server {
        values: Vec<(String, String)>,
        folder_made: bool,
        /// The Picacho folder's messages: (uid, source, deleted).
        notes: Vec<(u32, Vec<u8>, bool)>,
    }
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let state = Arc::new(Mutex::new(Server::default()));
    let shared = state.clone();
    let server = crate::sys::thread::spawn(move || {
        let mut next = 1;
        while let Some(mut p) = Peer::accept(&listener, &acceptor) {
            let mut selected = String::new();
            while let Some((tag, command, literal)) = p.command() {
                let upper = command.to_ascii_uppercase();
                let mut s = shared.lock().unwrap();
                if upper == "CAPABILITY" {
                    p.send("* CAPABILITY IMAP4rev1 METADATA UIDPLUS\r\n");
                } else if upper.starts_with("LIST") {
                    p.send("* LIST () \"/\" INBOX\r\n");
                    if s.folder_made {
                        p.send("* LIST () \"/\" Picacho\r\n");
                    }
                } else if upper.starts_with("CREATE") {
                    s.folder_made |= command.contains("Picacho");
                } else if upper.starts_with("GETMETADATA") {
                    let asked: Vec<&str> = command
                        .split(['(', ')', ' '])
                        .filter(|w| w.starts_with("/private"))
                        .collect();
                    let parts: Vec<String> = asked
                        .iter()
                        .map(|e| match s.values.iter().find(|(k, _)| k == e) {
                            Some((_, v)) => format!("{e} {{{}}}\r\n{v}", v.len()),
                            None => format!("{e} NIL"),
                        })
                        .collect();
                    p.send(&format!("* METADATA \"INBOX\" ({})\r\n", parts.join(" ")));
                } else if upper.starts_with("SETMETADATA") {
                    let entry = command
                        .split_whitespace()
                        .find(|w| w.starts_with("(/private"))
                        .unwrap()
                        .trim_start_matches('(')
                        .to_owned();
                    s.values.retain(|(k, _)| *k != entry);
                    if !command.trim_end().ends_with("NIL)") {
                        let start = command.find(&format!("{entry} \"")).unwrap() + entry.len() + 2;
                        let end = command.rfind("\")").unwrap();
                        let value = command[start..end]
                            .replace("\\\"", "\"")
                            .replace("\\\\", "\\");
                        s.values.push((entry, value));
                    }
                } else if upper.starts_with("SELECT") || upper.starts_with("EXAMINE") {
                    selected = command
                        .split_whitespace()
                        .nth(1)
                        .unwrap_or_default()
                        .trim_matches('"')
                        .to_owned();
                    let count = if selected == "Picacho" {
                        s.notes.iter().filter(|n| !n.2).count()
                    } else {
                        0
                    };
                    p.send(&format!(
                        "* {count} EXISTS\r\n* OK [UIDVALIDITY 3] ok\r\n* OK [UIDNEXT {next}] ok\r\n"
                    ));
                    p.send(&format!("{tag} OK [READ-WRITE] done\r\n"));
                    continue;
                } else if upper.starts_with("APPEND") {
                    assert!(command.contains("Picacho"), "{command}");
                    s.notes.push((next, literal, false));
                    p.send(&format!("{tag} OK [APPENDUID 3 {next}] done\r\n"));
                    next += 1;
                    continue;
                } else if upper.starts_with("UID SEARCH") {
                    let kind = command
                        .split("X-Picacho-Note \"")
                        .nth(1)
                        .and_then(|k| k.split('"').next())
                        .unwrap_or_default()
                        .to_owned();
                    let mark = format!("X-Picacho-Note: {kind}\r\n");
                    let uids: Vec<String> = s
                        .notes
                        .iter()
                        .filter(|n| selected == "Picacho" && !n.2)
                        .filter(|n| String::from_utf8_lossy(&n.1).contains(&mark))
                        .map(|n| n.0.to_string())
                        .collect();
                    p.send(&format!("* SEARCH {}\r\n", uids.join(" ")));
                } else if upper.starts_with("UID FETCH") {
                    let set = super::protocol_tests::expand(
                        command.split_whitespace().nth(2).unwrap_or_default(),
                    );
                    for (i, (uid, raw, _)) in s.notes.iter().filter(|n| !n.2).enumerate() {
                        if set.contains(uid) {
                            p.send(&format!(
                                "* {} FETCH (UID {uid} BODY[] {{{}}}\r\n",
                                i + 1,
                                raw.len()
                            ));
                            p.send_bytes(raw);
                            p.send(")\r\n");
                        }
                    }
                } else if upper.starts_with("UID STORE") {
                    let set = super::protocol_tests::expand(
                        command.split_whitespace().nth(2).unwrap_or_default(),
                    );
                    for n in &mut s.notes {
                        if set.contains(&n.0) {
                            n.2 = true;
                        }
                    }
                } else if upper == "LOGOUT" {
                    p.send(&format!("* BYE\r\n{tag} OK done\r\n"));
                    break;
                }
                drop(s);
                p.ok(&tag);
            }
        }
    });
    // Two computers, each with its own store (keys in memory: never this
    // computer's keychain) and its own id for the same account.
    let computer = || -> Result<(Backend, Account, std::path::PathBuf)> {
        let path = crate::sys::temp_dir().join(format!("pinal-sync-{}", uuid::Uuid::new_v4()));
        let store = Arc::new(Store::open_with_keys(
            &path,
            Arc::new(crate::manage::vault::MemoryKeys::default()),
        )?);
        let mut b = Backend::new(store);
        b.test_certificate = Some(cert.clone());
        b.test_secret = Some(Secret {
            password: "fixture-password".into(),
            ..Default::default()
        });
        let mut a = Account::new(Provider::Imap);
        a.email = "qa@example.com".into();
        a.incoming_host = "localhost".into();
        a.smtp_host = "localhost".into();
        a.incoming_port = port;
        b.store.save_account(&a)?;
        Ok((b, a, path))
    };
    let groups = [Group::Appearance, Group::Workspaces, Group::Notebooks];
    let passphrase = "correct horse battery staple";
    let value_of = |entry: &str| {
        state
            .lock()
            .unwrap()
            .values
            .iter()
            .find(|(k, _)| k.ends_with(entry))
            .map(|(_, v)| v.clone())
    };

    // The first computer encrypts its settings.
    let (b1, a1, path1) = computer()?;
    b1.set_settings_sync(&a1.id, &groups)?;
    b1.store.set_preference("theme", "dark")?;
    let mut ws = Workspaces::default();
    let work = ws.add("Work");
    ws.get_mut(&work).unwrap().accounts = Some([a1.id.clone()].into());
    b1.store
        .set_preference("workspaces", &serde_json::to_string(&ws)?)?;
    let plans = b1.add_user_note(&crate::manage::backend::journal::NoteDraft {
        title: "Secret plans".into(),
        body: "Surprise party".into(),
        ..Default::default()
    })?;
    b1.set_settings_sync_passphrase(passphrase)?;
    b1.sync_settings(true)?;
    b1.disconnect(&a1.id);
    assert_eq!(b1.settings_sync_status().problem, None);
    let notebooks = value_of("/notebooks-sealed").expect("notebooks kept sealed");
    assert!(notebooks.starts_with("PICACHO-SYNC1."), "{notebooks}");
    for secret in ["Secret", "Surprise"] {
        assert!(!notebooks.contains(secret), "{secret} readable");
    }
    let sealed = value_of("/settings-sealed").expect("kept sealed");
    assert!(sealed.starts_with("PICACHO-SYNC1."), "{sealed}");
    for secret in ["dark", "qa@example.com", "Work"] {
        assert!(!sealed.contains(secret), "{secret} readable");
    }
    let plain = value_of("/settings").expect("the marker");
    assert!(plain.contains("settings-sync-encrypted") && !plain.contains("dark"));

    // The second, without the passphrase: asks for it, and shares nothing
    // in the clear meanwhile.
    let (b2, a2, path2) = computer()?;
    b2.set_settings_sync(&a2.id, &groups)?;
    b2.store.set_preference("theme", "light")?;
    assert!(!b2.sync_settings(true)?);
    b2.disconnect(&a2.id);
    assert_eq!(
        b2.settings_sync_status().problem,
        Some(SyncProblem::NeedsPassphrase)
    );
    assert!(!value_of("/settings").unwrap().contains("light"));
    // With it: the first computer's settings, its workspace showing this
    // computer's own account.
    b2.set_settings_sync_passphrase(passphrase)?;
    assert!(b2.sync_settings(true)?);
    b2.disconnect(&a2.id);
    assert_eq!(b2.settings_sync_status().problem, None);
    assert_eq!(b2.store.preference("theme").as_deref(), Some("dark"));
    // The first computer's notes, in its "Notes" on this computer; one
    // deleted here is deleted there.
    let local = crate::manage::backend::journal::DEFAULT_LOCAL;
    let taken_note = b2.user_note(local, plans.uid()).expect("note taken");
    assert_eq!(taken_note.journal.description, "Surprise party");
    b2.delete_user_note(local, plans.uid())?;
    b2.sync_settings(true)?;
    b2.disconnect(&a2.id);
    b1.sync_settings(true)?;
    b1.disconnect(&a1.id);
    assert!(b1.user_note(local, plans.uid()).is_none());
    // A notebook deleted on the second while the first added a note to it:
    // the first keeps it and writes it at once, so the second takes it
    // back by its own name, in one look.
    let trip = b1.create_notebook(crate::manage::backend::journal::LOCAL_SOURCE, "Trip")?;
    b1.add_user_note(&crate::manage::backend::journal::NoteDraft {
        title: "Day 1".into(),
        notebook: trip.id.clone(),
        ..Default::default()
    })?;
    b1.sync_settings(true)?;
    b1.disconnect(&a1.id);
    b2.sync_settings(true)?;
    b2.disconnect(&a2.id);
    assert_eq!(b2.user_notes(Some(&trip.id)).len(), 1);
    b2.delete_notebook(&trip.id)?;
    b2.sync_settings(true)?;
    b2.disconnect(&a2.id);
    b1.add_user_note(&crate::manage::backend::journal::NoteDraft {
        title: "Day 2".into(),
        notebook: trip.id.clone(),
        ..Default::default()
    })?;
    b1.sync_settings(true)?;
    b1.disconnect(&a1.id);
    b2.sync_settings(true)?;
    b2.disconnect(&a2.id);
    assert_eq!(
        b2.notebook(&trip.id).map(|nb| nb.name).as_deref(),
        Some("Trip")
    );
    let titles: Vec<String> = b2
        .user_notes(Some(&trip.id))
        .iter()
        .map(|n| n.title())
        .collect();
    assert_eq!(titles, ["Day 2"]);
    let taken = Workspaces::load(&b2.store);
    assert_eq!(
        taken.get(&work).unwrap().accounts,
        Some([a2.id.clone()].into())
    );

    // Too long for an annotation: a note, pointed at.
    let mut x: u64 = 0x9e37_79b9_7f4a_7c15;
    let long: String = (0..40_000)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            format!("{:x}", x & 0xffff)
        })
        .collect();
    b1.store.set_preference("custom-theme", &long)?;
    b1.sync_settings(true)?;
    b1.disconnect(&a1.id);
    assert_eq!(
        value_of("/settings-sealed").as_deref(),
        Some(r#"{"in_note":true}"#)
    );
    let live = |s: &Server| s.notes.iter().filter(|n| !n.2).count();
    assert_eq!(live(&state.lock().unwrap()), 1, "one note");
    b2.sync_settings(true)?;
    b2.disconnect(&a2.id);
    assert_eq!(
        b2.store.preference("custom-theme").as_deref(),
        Some(long.as_str())
    );
    // Short again: back in the annotation, the note removed.
    b2.store.remove_preference("custom-theme")?;
    {
        // Changed here after joining: stamped later than the first's.
        crate::sys::thread::sleep(Duration::from_millis(5));
    }
    b2.sync_settings(true)?;
    b2.disconnect(&a2.id);
    let sealed = value_of("/settings-sealed").unwrap();
    assert!(sealed.starts_with("PICACHO-SYNC1."), "{sealed}");
    assert_eq!(live(&state.lock().unwrap()), 0);
    b1.sync_settings(true)?;
    b1.disconnect(&a1.id);
    assert!(b1.store.preference("custom-theme").is_none());

    // A new passphrase on the first: written again with it at once.
    let kid = |v: &str| v.split('.').nth(1).map(str::to_owned);
    let before = value_of("/settings-sealed").unwrap();
    let renewed = "a different long passphrase";
    b1.set_settings_sync_passphrase(renewed)?;
    b1.sync_settings(true)?;
    b1.disconnect(&a1.id);
    let after = value_of("/settings-sealed").unwrap();
    assert_ne!(kid(&before), kid(&after));
    // The second can't read it, and writes nothing over it…
    b2.store.set_preference("theme", "light")?;
    b2.sync_settings(true)?;
    b2.disconnect(&a2.id);
    assert_eq!(
        b2.settings_sync_status().problem,
        Some(SyncProblem::WrongPassphrase)
    );
    assert_eq!(
        value_of("/settings-sealed").as_deref(),
        Some(after.as_str())
    );
    // …until it has the new one.
    b2.set_settings_sync_passphrase(renewed)?;
    b2.sync_settings(true)?;
    b2.disconnect(&a2.id);
    assert_eq!(b2.settings_sync_status().problem, None);

    drop(listener_closer(port));
    server.join().unwrap();
    drop((b1, b2));
    crate::sys::fs::remove_dir_all(path1)?;
    crate::sys::fs::remove_dir_all(path2)?;
    Ok(())
}
