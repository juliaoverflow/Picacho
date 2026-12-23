//! RFC 9979's keywords over IMAP, against a loopback server: read with a
//! message's flags (never as labels), set and cleared with UID STORE, and
//! a flag's color cleared with its star.
use super::extension_tests::Peer;
use super::protocol_tests::{backend, tls_fixture};
use super::*;
use crate::manage::keywords::{FlagColor, Keywords};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};

/// A mailbox of one starred message (UID 7) carrying RFC 9979 keywords,
/// whose flags follow the STOREs sent, as a server keeps them; its
/// PERMANENTFLAGS take new keywords where `keywords` says. Answers with
/// the STOREs.
fn keyword_server(
    listener: TcpListener,
    acceptor: native_tls::TlsAcceptor,
    keywords: bool,
) -> crate::sys::thread::JoinHandle<Vec<String>> {
    crate::sys::thread::spawn(move || {
        let mut stores = Vec::new();
        let flags = Arc::new(Mutex::new(
            vec![
                "\\Seen",
                "\\Flagged",
                "$MailFlagBit0",
                "$MailFlagBit2",
                "$muted",
                "$istrusted",
                "$HasAttachment",
                "Work",
            ]
            .into_iter()
            .map(str::to_owned)
            .collect::<Vec<String>>(),
        ));
        'connections: while let Some(mut p) = Peer::accept(&listener, &acceptor) {
            while let Some((tag, command, _)) = p.command() {
                let upper = command.to_ascii_uppercase();
                let now = flags.lock().unwrap().join(" ");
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
                } else if upper.starts_with("UID SEARCH") {
                    p.send("* SEARCH 7\r\n");
                } else if upper.starts_with("UID FETCH") {
                    if upper.contains("HEADER") {
                        let header = "From: Ana <ana@example.com>\r\nSubject: Colors\r\nDate: Sat, 24 Oct 2026 10:00:00 +0000\r\nMessage-ID: <colors@example.com>\r\nContent-Type: text/plain\r\n\r\n";
                        p.send(&format!(
                            "* 1 FETCH (UID 7 FLAGS ({now}) RFC822.SIZE 100 BODY[HEADER] {{{}}}\r\n{header})\r\n",
                            header.len()
                        ));
                    } else {
                        p.send(&format!("* 1 FETCH (UID 7 FLAGS ({now}))\r\n"));
                    }
                } else if let Some(rest) = command.strip_prefix("UID STORE 7 ") {
                    let (sign, list) = rest.split_once("FLAGS.SILENT (").unwrap();
                    let named: Vec<String> = list
                        .trim_end_matches(')')
                        .split_whitespace()
                        .map(str::to_owned)
                        .collect();
                    let mut kept = flags.lock().unwrap();
                    kept.retain(|f| !named.iter().any(|n| n.eq_ignore_ascii_case(f)));
                    if sign == "+" {
                        kept.extend(named);
                    }
                    stores.push(command.clone());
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

/// A message's RFC 9979 keywords are read with its flags and kept, not
/// shown as labels: a purple flag, a muted conversation, a sender the
/// server vouches for, an attachment the header alone doesn't show.
/// Following the conversation takes `$muted` off and puts `$followed` on;
/// unstarring takes the flag's color with it (§3.2).
#[test]
fn imap_keywords_are_read_set_and_cleared_with_the_star() -> Result<()> {
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let server = keyword_server(listener, acceptor, true);
    let (b, mut a, path) = backend(&cert)?;
    a.incoming_port = port;
    let m = b.sync(&a, Folder::Inbox, 300)?[0].clone();
    assert_eq!(m.labels(), ["Work"], "keywords aren't labels");
    assert_eq!(m.flag_color(), Some(FlagColor::Purple));
    assert!(m.keywords().muted() && m.keywords().contains(Keywords::IS_TRUSTED));
    assert!(m.has_attachments, "$HasAttachment");

    b.change_many(
        &a,
        std::slice::from_ref(&m),
        Change::Keywords {
            add: Keywords::FOLLOWED,
            remove: Keywords::MUTED,
        },
    )?;
    let row = b.store.message(&m.id)?.unwrap();
    assert!(row.keywords().followed() && !row.keywords().contains(Keywords::MUTED));
    b.change_many(&a, std::slice::from_ref(&row), Change::Star(false))?;
    let row = b.store.message(&m.id)?.unwrap();
    assert!(!row.starred && !row.keywords().intersects(Keywords::FLAG_COLOR));
    // Read back from the server as it keeps them now.
    let again = b.sync(&a, Folder::Inbox, 300)?;
    assert!(again[0].keywords().followed() && !again[0].starred);
    assert_eq!(again[0].flag_color(), None);
    b.disconnect(&a.id);
    assert_eq!(
        server.join().unwrap(),
        [
            "UID STORE 7 -FLAGS.SILENT ($muted)",
            "UID STORE 7 +FLAGS.SILENT ($followed)",
            "UID STORE 7 -FLAGS.SILENT (\\Flagged $MailFlagBit0 $MailFlagBit1 $MailFlagBit2)",
        ]
    );
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// Where a mailbox takes no new keywords, none is added (the mark stays on
/// this computer), but those it has are still taken off.
#[test]
fn imap_keywords_are_only_removed_where_new_ones_arent_kept() -> Result<()> {
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let server = keyword_server(listener, acceptor, false);
    let (b, mut a, path) = backend(&cert)?;
    a.incoming_port = port;
    let m = b.sync(&a, Folder::Inbox, 300)?[0].clone();
    b.change_many(
        &a,
        std::slice::from_ref(&m),
        Change::Keywords {
            add: Keywords::FOLLOWED,
            remove: Keywords::MUTED,
        },
    )?;
    assert!(b.store.message(&m.id)?.unwrap().keywords().followed());
    // The server can't show it, so reading its flags again keeps it here.
    let again = b.sync(&a, Folder::Inbox, 300)?;
    assert!(again[0].keywords().followed());
    assert!(b.store.message(&m.id)?.unwrap().keywords().followed());
    b.disconnect(&a.id);
    assert_eq!(
        server.join().unwrap(),
        ["UID STORE 7 -FLAGS.SILENT ($muted)"]
    );
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// INBOX with one message (UID 7, `$hasmemo`) and a `\Memos` mailbox
/// holding its memo (UID 3) until it's replaced or removed. Answers with
/// the APPENDs (mailbox and flags) and STOREs.
fn memo_server(
    listener: TcpListener,
    acceptor: native_tls::TlsAcceptor,
) -> crate::sys::thread::JoinHandle<Vec<String>> {
    crate::sys::thread::spawn(move || {
        let mut heard = Vec::new();
        let mut selected = String::new();
        let mut memo: Option<(u32, String)> = Some((3, "Call Bo on Tuesday".into()));
        let mut next = 4;
        let mut inbox_flags = "\\Seen $hasmemo".to_owned();
        'connections: while let Some(mut p) = Peer::accept(&listener, &acceptor) {
            while let Some((tag, command, literal)) = p.command() {
                let upper = command.to_ascii_uppercase();
                if upper.starts_with("LOGIN") {
                } else if upper == "CAPABILITY" {
                    p.send("* CAPABILITY IMAP4rev1 UIDPLUS\r\n");
                } else if upper.starts_with("LIST") {
                    p.send("* LIST () \"/\" INBOX\r\n* LIST (\\Memos) \"/\" Memos\r\n");
                } else if upper.starts_with("SELECT") || upper.starts_with("EXAMINE") {
                    selected = if upper.contains("MEMOS") {
                        "Memos"
                    } else {
                        "INBOX"
                    }
                    .into();
                    p.send(
                        "* 1 EXISTS\r\n* OK [UIDVALIDITY 42] stable\r\n* OK [UIDNEXT 8] next\r\n",
                    );
                    p.send("* OK [PERMANENTFLAGS (\\Seen \\Deleted \\*)] keywords\r\n");
                } else if upper.starts_with("UID SEARCH") {
                    if selected == "Memos" {
                        assert!(
                            upper.contains("KEYWORD $MEMO") && upper.contains("<P@EXAMPLE.ORG>")
                        );
                        match &memo {
                            Some((uid, _)) => p.send(&format!("* SEARCH {uid}\r\n")),
                            None => p.send("* SEARCH\r\n"),
                        }
                    } else {
                        p.send("* SEARCH 7\r\n");
                    }
                } else if upper.starts_with("UID FETCH") && selected == "Memos" {
                    let (uid, text) = memo.clone().unwrap();
                    let raw = format!(
                        "From: <ana@example.org>\r\nSubject: Re: Plans\r\nIn-Reply-To: <p@example.org>\r\nContent-Type: text/plain\r\n\r\n{text}\r\n"
                    );
                    if upper.contains("RFC822.SIZE") {
                        p.send(&format!(
                            "* 1 FETCH (UID {uid} RFC822.SIZE {})\r\n",
                            raw.len()
                        ));
                    } else {
                        p.send(&format!(
                            "* 1 FETCH (UID {uid} BODY[] {{{}}}\r\n{raw})\r\n",
                            raw.len()
                        ));
                    }
                } else if upper.starts_with("UID FETCH") {
                    if upper.contains("HEADER") {
                        let header = "From: Ana <ana@example.org>\r\nSubject: Plans\r\nDate: Sat, 24 Oct 2026 10:00:00 +0000\r\nMessage-ID: <p@example.org>\r\n\r\n";
                        p.send(&format!(
                            "* 1 FETCH (UID 7 FLAGS ({inbox_flags}) RFC822.SIZE 100 BODY[HEADER] {{{}}}\r\n{header})\r\n",
                            header.len()
                        ));
                    } else {
                        p.send(&format!("* 1 FETCH (UID 7 FLAGS ({inbox_flags}))\r\n"));
                    }
                } else if upper.starts_with("APPEND") {
                    let raw = String::from_utf8_lossy(&literal).into_owned();
                    assert!(raw.contains("In-Reply-To: <p@example.org>"), "{raw}");
                    heard.push(command.clone());
                    memo = Some((next, "New".into()));
                    next += 1;
                } else if upper.starts_with("UID STORE") {
                    if selected == "INBOX" && upper.contains("-FLAGS.SILENT ($HASMEMO)") {
                        inbox_flags = "\\Seen".into();
                    }
                    heard.push(format!("{selected}: {command}"));
                } else if upper.starts_with("UID EXPUNGE") {
                    if memo
                        .as_ref()
                        .is_some_and(|(uid, _)| command.ends_with(&uid.to_string()))
                    {
                        memo = None;
                    }
                    heard.push(format!("{selected}: {command}"));
                } else if upper == "LOGOUT" {
                    p.send(&format!("* BYE\r\n{tag} OK done\r\n"));
                    break 'connections;
                } else if upper.starts_with("NOOP")
                    || upper.starts_with("ENABLE")
                    || upper.starts_with("ID")
                {
                } else {
                    panic!("Unexpected IMAP command: {command}");
                }
                p.ok(&tag);
            }
        }
        heard
    })
}

/// A memo another mail app keeps on a message (RFC 9979 §5) is its note;
/// editing the note writes a new memo to the `\Memos` mailbox (marked
/// `$memo`, as a reply) and removes the old; removing the note removes the
/// memo and `$hasmemo`. The Memos mailbox isn't a folder.
#[test]
fn memos_are_read_replaced_and_removed_over_imap() -> Result<()> {
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let server = memo_server(listener, acceptor);
    let (b, mut a, path) = backend(&cert)?;
    a.incoming_port = port;
    a.email = "ana@example.org".into();
    let m = b.sync(&a, Folder::Inbox, 300)?[0].clone();
    assert!(m.keywords().contains(Keywords::HAS_MEMO));
    assert_eq!(
        b.message_note(&a, &m)?.as_deref(),
        Some("Call Bo on Tuesday")
    );
    assert!(b.set_message_note(&a, &m, Some("New"))?);
    assert_eq!(b.message_note(&a, &m)?.as_deref(), Some("New"));
    assert!(
        b.message_note_keys(&a.id).is_empty(),
        "no note of Picacho's own"
    );
    assert!(b.set_message_note(&a, &m, None)?);
    assert!(
        !b.store
            .message(&m.id)?
            .unwrap()
            .keywords()
            .contains(Keywords::HAS_MEMO)
    );
    b.disconnect(&a.id);
    let heard = server.join().unwrap();
    assert!(
        heard[0].starts_with("APPEND") && heard[0].contains("Memos") && heard[0].contains("$memo"),
        "{heard:?}"
    );
    assert_eq!(
        heard[1..],
        [
            "Memos: UID STORE 3 +FLAGS.SILENT (\\Deleted)",
            "Memos: UID EXPUNGE 3",
            "Memos: UID STORE 4 +FLAGS.SILENT (\\Deleted)",
            "Memos: UID EXPUNGE 4",
            "INBOX: UID STORE 7 -FLAGS.SILENT ($hasmemo)",
        ]
    );
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}
