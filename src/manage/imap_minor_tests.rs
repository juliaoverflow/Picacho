//! Smaller IMAP extension pieces over loopback TLS: MESSAGELIMIT and
//! SAVELIMIT (RFC 9738), CONDSTORE's UNCHANGEDSINCE and QRESYNC's VANISHED
//! (RFC 7162), PREVIEW (LAZY) (RFC 8970), BINARY APPEND and partial BINARY
//! fetches (RFC 3516), URLAUTH's RESETKEY and plain URLFETCH (RFC 4467),
//! RLIST and LIST's selection options (RFC 2193, RFC 5258, RFC 6154),
//! GETQUOTA, SETQUOTA and STATUS DELETED (RFC 9208), and ANONYMOUS and
//! NTLM sign-in.
use super::extension_tests::Peer;
use super::protocol_tests::{backend, tls_fixture};
use super::*;
use std::net::TcpListener;
use std::path::PathBuf;

/// A loopback server answering `CAPABILITY` with `caps` and LOGIN with OK;
/// every other command goes to `reply` (with its first literal), which
/// sends what it likes and says whether it sent the tagged reply itself.
/// Returns what the backend needs, and the commands seen (but LOGIN,
/// CAPABILITY and LOGOUT) on its one connection.
pub(super) fn fixture(
    caps: &'static str,
    mut reply: impl FnMut(&mut Peer, &str, &str, Vec<u8>) -> bool + Send + 'static,
) -> Result<(
    Backend,
    Account,
    PathBuf,
    crate::sys::thread::JoinHandle<Vec<String>>,
)> {
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let server = crate::sys::thread::spawn(move || {
        let mut seen = Vec::new();
        // One connection: a failed operation drops it, which ends this.
        if let Some(mut p) = Peer::accept(&listener, &acceptor) {
            while let Some((tag, command, literal)) = p.command() {
                let upper = command.to_ascii_uppercase();
                if upper == "CAPABILITY" {
                    p.send(caps);
                } else if upper.starts_with("LOGIN") || upper == "NOOP" {
                } else if upper == "LOGOUT" {
                    p.send(&format!("* BYE\r\n{tag} OK done\r\n"));
                    return seen;
                } else {
                    seen.push(command.clone());
                    if reply(&mut p, &tag, &command, literal) {
                        continue;
                    }
                }
                p.ok(&tag);
            }
        }
        seen
    });
    let (b, mut a, path) = backend(&cert)?;
    a.incoming_port = port;
    Ok((b, a, path, server))
}

/// The literals after a command's first (MULTIAPPEND's further messages):
/// each `{n}` ending what was read so far is asked for and read.
fn more_literals(p: &mut Peer, command: &mut String) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    while command.ends_with('}')
        && let Some(open) = command.rfind('{')
        && let Ok(n) = command[open + 1..command.len() - 1].parse::<usize>()
    {
        p.send("+ go ahead\r\n");
        out.push(p.bytes(n));
        command.truncate(open);
        command.push_str(p.line().unwrap_or_default().trim_end());
    }
    out
}

fn mail(a: &Account, folder: &str, validity: u32, uid: u32) -> Mail {
    Mail {
        id: format!("{}:{folder}:{validity}:{uid}", a.id),
        account: a.id.as_str().into(),
        folder: if folder == "INBOX" {
            Folder::Inbox
        } else {
            Folder::Other
        },
        remote_folder: folder.into(),
        uid,
        subject: format!("Message {uid}"),
        unread: true,
        date: 1_790_000_000,
        ..Mail::default()
    }
}

/// RFC 9738 §3.1: a FETCH the server stops short (`[MESSAGELIMIT 2
/// lowest]`) is asked again below the lowest UID it reached, and every
/// row comes whole, even where the replies outgrow the tap's copy (the
/// tagged code is read from its last line).
#[test]
fn messagelimit_takes_fetches_up_where_they_stopped() -> Result<()> {
    let big = "x".repeat(40 * 1024);
    let (b, a, path, server) = fixture(
        "* CAPABILITY IMAP4rev1 MESSAGELIMIT=2\r\n",
        move |p, tag, command, _| {
            let rows = |p: &mut Peer, uids: &[u32]| {
                for uid in uids {
                    let header = format!("Subject: {uid}\r\nX-Big: {big}\r\n\r\n");
                    p.send(&format!(
                        "* {uid} FETCH (UID {uid} BODY[HEADER] {{{}}}\r\n{header})\r\n",
                        header.len()
                    ));
                }
            };
            match command {
                "UID FETCH 1:5 (UID BODY.PEEK[HEADER])" => {
                    rows(p, &[5, 4]);
                    p.send(&format!("{tag} OK [MESSAGELIMIT 2 4] Too many\r\n"));
                }
                "UID FETCH 1:3 (UID BODY.PEEK[HEADER])" => {
                    rows(p, &[3, 2]);
                    p.send(&format!("{tag} OK [MESSAGELIMIT 2 2] Too many\r\n"));
                }
                "UID FETCH 1 (UID BODY.PEEK[HEADER])" => {
                    rows(p, &[1]);
                    p.send(&format!("{tag} OK done\r\n"));
                }
                other => panic!("Unexpected IMAP command: {other}"),
            }
            true
        },
    )?;
    let rows = b.with_imap(&a, |c| {
        assert_eq!(c.batch(100, false), 2);
        c.fetch_rows("1:5", "(UID BODY.PEEK[HEADER])")
    })?;
    let mut uids: Vec<u32> = rows.iter().map(|r| r.uid).collect();
    uids.sort_unstable();
    assert_eq!(uids, [1, 2, 3, 4, 5]);
    assert!(
        rows.iter()
            .all(|r| r.header.as_ref().unwrap().len() > 40 * 1024)
    );
    b.disconnect(&a.id);
    assert_eq!(server.join().unwrap().len(), 3);
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// RFC 9738 §3.2: MULTIAPPEND names no more messages than SAVELIMIT; a
/// batch goes in as many commands as it takes, a message holding NULs as
/// literal8 (BINARY, RFC 3516 §4.4). Where a later command fails, what the
/// earlier ones added is listed and said, so it isn't added again.
#[test]
fn savelimit_splits_a_batch_and_keeps_what_went() -> Result<()> {
    let (b, a, path, server) = fixture(
        "* CAPABILITY IMAP4rev1 MULTIAPPEND UIDPLUS BINARY SAVELIMIT=2\r\n",
        |p, tag, command, literal| {
            let upper = command.to_ascii_uppercase();
            if upper.starts_with("LIST") {
                p.send("* LIST () \"/\" INBOX\r\n* LIST () \"/\" Imported\r\n");
                return false;
            }
            assert!(upper.starts_with("APPEND \"IMPORTED\""), "{command}");
            let mut command = command.to_owned();
            let mut literals = vec![literal];
            literals.extend(more_literals(p, &mut command));
            let first = String::from_utf8_lossy(&literals[0]).into_owned();
            match (
                literals.len(),
                first.contains("Imported 1"),
                first.contains("Imported 3"),
            ) {
                (2, true, _) => p.send(&format!("{tag} OK [APPENDUID 7 11:12] Saved\r\n")),
                (2, _, true) => {
                    // The second message holds a NUL: sent as literal8.
                    assert!(command.contains("~"), "{command}");
                    assert!(literals[1].contains(&0));
                    p.send(&format!("{tag} OK [APPENDUID 7 13:14] Saved\r\n"));
                }
                _ => p.send(&format!("{tag} NO [OVERQUOTA] Full\r\n")),
            }
            true
        },
    )?;
    let raw = |n: u32, body: &[u8]| {
        let mut raw = format!("Subject: Imported {n}\r\nMessage-ID: <{n}@x>\r\n\r\n").into_bytes();
        raw.extend_from_slice(body);
        raw
    };
    let marks = archive::ServerMarks::default();
    let items: Vec<archive::Imported> = [
        raw(1, b"one"),
        raw(2, b"two"),
        raw(3, b"three"),
        raw(4, b"fo\0ur"),
        raw(5, b"five"),
    ]
    .into_iter()
    .map(|r| archive::Imported::of_server(r, marks, None))
    .collect();
    let imported = Mailbox::Remote("Imported".into());
    let e = b
        .import_batch(&a, &imported, &items)
        .expect_err("the third command is refused");
    let partly = e
        .downcast_ref::<super::connection::PartlyAppended>()
        .expect("what went is said");
    assert_eq!(partly.added, 4);
    for uid in 11..=14 {
        assert!(
            b.store
                .message(&format!("{}:Imported:7:{uid}", a.id))?
                .is_some(),
            "{uid}"
        );
    }
    b.disconnect(&a.id);
    let seen = server.join().unwrap();
    let appends = seen.iter().filter(|c| c.starts_with("APPEND")).count();
    assert_eq!(appends, 3, "{seen:?}");
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// RFC 7162 §3.1.3: a change made offline is sent with UNCHANGEDSINCE the
/// HIGHESTMODSEQ the cache had seen; a message another app changed since
/// (`[MODIFIED …]`) keeps that, and the cache takes its marks from the
/// server. One the replay changed itself gets a later change all the same.
#[test]
fn offline_changes_keep_what_changed_elsewhere() -> Result<()> {
    let (b, a, path, server) = fixture(
        "* CAPABILITY IMAP4rev1 CONDSTORE UIDPLUS\r\n",
        |p, tag, command, _| {
            let upper = command.to_ascii_uppercase();
            if upper.starts_with("LIST") {
                p.send("* LIST () \"/\" INBOX\r\n");
            } else if upper.starts_with("SELECT") {
                p.send(
                    "* 2 EXISTS\r\n* OK [UIDVALIDITY 5] ok\r\n* OK [UIDNEXT 9] ok\r\n\
                     * OK [HIGHESTMODSEQ 20] ok\r\n",
                );
            } else if command == "UID STORE 7:8 (UNCHANGEDSINCE 10) +FLAGS.SILENT (\\Seen)" {
                p.send("* 1 FETCH (UID 7 MODSEQ (21))\r\n");
                p.send(&format!(
                    "{tag} OK [MODIFIED 8] Conditional STORE failed\r\n"
                ));
                return true;
            } else if command == "UID FETCH 8 (UID FLAGS)" {
                p.send("* 2 FETCH (UID 8 FLAGS (\\Flagged) MODSEQ (15))\r\n");
            } else if command == "UID STORE 7 (UNCHANGEDSINCE 10) +FLAGS.SILENT (\\Flagged)" {
                // Changed since by the replay itself.
                p.send(&format!(
                    "{tag} OK [MODIFIED 7] Conditional STORE failed\r\n"
                ));
                return true;
            } else if command == "UID STORE 7 +FLAGS.SILENT (\\Flagged)" {
            } else {
                panic!("Unexpected IMAP command: {command}");
            }
            false
        },
    )?;
    let (seven, eight) = (mail(&a, "INBOX", 5, 7), mail(&a, "INBOX", 5, 8));
    b.store.save_messages(&[seven.clone(), eight.clone()])?;
    b.store.save_mailbox_state(
        &a.id,
        "INBOX",
        Some(&crate::manage::store::MailboxState {
            validity: 5,
            uid_next: 9,
            exists: 2,
            modseq: Some(10),
            days: a.sync.days,
            ..Default::default()
        }),
    )?;
    {
        let lock = b.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        b.queue_offline(&a, &[seven.clone(), eight.clone()], &Change::Read(true))?;
        let now = b.store.message(&seven.id)?.unwrap();
        b.queue_offline(&a, &[now], &Change::Star(true))?;
    }
    // Shown at once, before the server has it.
    assert!(!b.store.message(&eight.id)?.unwrap().unread);
    b.with_imap(&a, |c| b.replay_offline(c, &a))?;
    let seven = b.store.message(&seven.id)?.unwrap();
    assert!(!seven.unread && seven.starred);
    // Read elsewhere? No: starred elsewhere, and still unread there.
    let eight = b.store.message(&eight.id)?.unwrap();
    assert!(eight.unread && eight.starred);
    // The queue is empty: what the replay changed isn't kept.
    assert_eq!(b.store.preference(&offline::replayed_key(&a.id)), None);
    b.disconnect(&a.id);
    let seen = server.join().unwrap();
    assert!(
        seen.iter()
            .any(|c| c == "UID STORE 7 +FLAGS.SILENT (\\Flagged)"),
        "{seen:?}"
    );
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// A server refusing QRESYNC's SELECT parameters is selected plainly,
/// and the check asks `UID FETCH 1:* … (CHANGEDSINCE … VANISHED)` (RFC
/// 7162 §3.2.6): changed flags and removals come without a full search.
/// New mail's preview is asked LAZY (RFC 8970 §3.1).
#[test]
fn a_refused_resync_asks_changes_and_removals_by_fetch() -> Result<()> {
    let (b, a, path, server) = fixture(
        "* CAPABILITY IMAP4rev1 CONDSTORE QRESYNC ENABLE PREVIEW\r\n",
        |p, tag, command, _| {
            let upper = command.to_ascii_uppercase();
            if upper.starts_with("ENABLE") {
                p.send("* ENABLED QRESYNC\r\n");
            } else if upper.starts_with("LIST") {
                p.send("* LIST () \"/\" INBOX\r\n");
            } else if upper.starts_with("SELECT") && upper.contains("QRESYNC") {
                assert_eq!(command, "SELECT \"INBOX\" (QRESYNC (5 10 1:3 (2,3 2,3)))");
                p.send(&format!("{tag} BAD Not today\r\n"));
                return true;
            } else if upper.starts_with("SELECT") {
                p.send(
                    "* 3 EXISTS\r\n* OK [UIDVALIDITY 5] ok\r\n* OK [UIDNEXT 10] ok\r\n\
                     * OK [HIGHESTMODSEQ 12] ok\r\n",
                );
            } else if upper.starts_with("UID FETCH 9:* ") {
                assert!(command.contains(" PREVIEW (LAZY) "), "{command}");
                let header = "From: a@example.com\r\nSubject: New\r\n\r\n";
                p.send(&format!(
                    "* 3 FETCH (UID 9 FLAGS () RFC822.SIZE 40 INTERNALDATE \"01-Nov-2026 10:00:00 +0000\" PREVIEW NIL BODY[HEADER.FIELDS (FROM)] {{{}}}\r\n{header})\r\n",
                    header.len()
                ));
            } else if command == "UID FETCH 1:* (UID FLAGS) (CHANGEDSINCE 10 VANISHED)" {
                p.send(
                    "* VANISHED (EARLIER) 2\r\n* 2 FETCH (UID 3 FLAGS (\\Seen) MODSEQ (12))\r\n",
                );
            } else if !upper.starts_with("UID SEARCH") && !upper.starts_with("UID THREAD") {
                panic!("Unexpected IMAP command: {command}");
            }
            false
        },
    )?;
    let rows: Vec<Mail> = (1..=3).map(|uid| mail(&a, "INBOX", 5, uid)).collect();
    b.store.save_messages(&rows)?;
    b.store.save_mailbox_state(
        &a.id,
        "INBOX",
        Some(&crate::manage::store::MailboxState {
            validity: 5,
            uid_next: 9,
            exists: 3,
            modseq: Some(10),
            days: a.sync.days,
            ..Default::default()
        }),
    )?;
    let synced = b.sync(&a, Folder::Inbox, 300)?;
    let mut uids: Vec<u32> = synced.iter().map(|m| m.uid).collect();
    uids.sort_unstable();
    assert_eq!(uids, [1, 3, 9]);
    assert!(!synced.iter().find(|m| m.uid == 3).unwrap().unread);
    b.disconnect(&a.id);
    let seen = server.join().unwrap();
    assert!(
        !seen.iter().any(|c| c.starts_with("UID SEARCH")),
        "{seen:?}"
    );
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// URLAUTH without URLAUTH=BINARY: URLFETCH gives a part in its transfer
/// encoding, decoded here where it's unmistakably base64; RESETKEY
/// revokes every link (RFC 4467).
#[test]
fn links_fetch_plainly_and_can_all_be_revoked() -> Result<()> {
    use base64::Engine as _;
    let file: Vec<u8> = (0..200u8).collect();
    let encoded = base64::engine::general_purpose::STANDARD.encode(&file);
    let lines: Vec<&str> = encoded
        .as_bytes()
        .chunks(76)
        .map(|c| std::str::from_utf8(c).unwrap())
        .collect();
    let body = format!("{}\r\n", lines.join("\r\n"));
    let (b, a, path, server) = fixture(
        "* CAPABILITY IMAP4rev1 URLAUTH\r\n",
        move |p, _, command, _| {
            if let Some(url) = command.strip_prefix("URLFETCH ") {
                p.send(&format!(
                    "* URLFETCH {url} {{{}}}\r\n{body}\r\n",
                    body.len()
                ));
            } else if command != "RESETKEY" {
                panic!("Unexpected IMAP command: {command}");
            }
            false
        },
    )?;
    let url = "imap://qa@localhost/INBOX;UIDVALIDITY=5/;UID=7/;SECTION=2;URLAUTH=anonymous:internal:0123456789abcdef0123456789abcdef";
    assert_eq!(b.fetch_url_part(&a, url)?, Some(file));
    b.reset_url_keys(&a)?;
    b.disconnect(&a.id);
    let seen = server.join().unwrap();
    assert_eq!(seen, [format!("URLFETCH \"{url}\""), "RESETKEY".to_owned()]);
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// RFC 9208: the inbox's quota roots, a root named without its limits
/// asked alone (GETQUOTA), and a new storage limit set (SETQUOTA) keeping
/// the root's limit on messages, then read back.
#[test]
fn storage_limits_are_read_and_set() -> Result<()> {
    let (b, a, path, server) = fixture(
        "* CAPABILITY IMAP4rev1 QUOTA QUOTASET QUOTA=RES-STORAGE QUOTA=RES-MESSAGE\r\n",
        {
            let mut limit = 100;
            move |p, _, command, _| {
                match command {
                    "GETQUOTAROOT INBOX" => p.send(
                        "* QUOTAROOT INBOX \"\" archive\r\n* QUOTA \"\" (STORAGE 10 512)\r\n",
                    ),
                    "GETQUOTA \"archive\"" => p.send(&format!(
                        "* QUOTA archive (STORAGE 5 {limit} MESSAGE 3 1000)\r\n"
                    )),
                    "SETQUOTA \"archive\" (STORAGE 2048 MESSAGE 1000)" => limit = 2048,
                    other => panic!("Unexpected IMAP command: {other}"),
                }
                false
            }
        },
    )?;
    let roots = b.quota_roots(&a)?;
    let named: Vec<(&str, Option<u64>)> = roots
        .iter()
        .map(|r| (r.name.as_str(), r.quota.map(|q| q.limit_kib)))
        .collect();
    assert_eq!(named, [("", Some(512)), ("archive", Some(100))]);
    let set = b.set_storage_limit(&a, "archive", Some(2048))?;
    assert_eq!(
        set.quota.map(|q| (q.limit_kib, q.messages)),
        Some((2048, Some((3, 1000))))
    );
    b.disconnect(&a.id);
    server.join().unwrap();
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// RFC 9208 §4.2: folder sizes come with how many messages are marked
/// deleted and the storage they take, where the server says.
#[test]
fn folder_sizes_say_what_is_marked_deleted() -> Result<()> {
    if !crate::sync::transport::reads_status_size()
        || !crate::sync::transport::reads_status_deleted()
    {
        return Ok(());
    }
    let (b, a, path, server) = fixture(
        "* CAPABILITY IMAP4rev1 STATUS=SIZE QUOTA QUOTA=RES-MESSAGE QUOTA=RES-STORAGE\r\n",
        |p, _, command, _| {
            if command.starts_with("LIST") {
                p.send("* LIST () \"/\" INBOX\r\n");
            } else {
                assert_eq!(command, "STATUS \"INBOX\" (SIZE DELETED DELETED-STORAGE)");
                p.send("* STATUS INBOX (SIZE 4096 DELETED 2 DELETED-STORAGE 3)\r\n");
            }
            false
        },
    )?;
    let folders = b.server_folder_sizes(&a)?.expect("STATUS=SIZE");
    assert_eq!(folders.len(), 1);
    assert_eq!(
        (
            folders[0].bytes,
            folders[0].deleted,
            folders[0].deleted_bytes
        ),
        (4096, Some(2), Some(3 * 1024))
    );
    b.disconnect(&a.id);
    server.join().unwrap();
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// RFC 2193: a server with MAILBOX-REFERRALS lists its mailboxes on other
/// servers too: RLIST without LIST-EXTENDED, and RLSUB for subscriptions.
#[test]
fn remote_mailboxes_are_listed_with_rlist() -> Result<()> {
    let (b, mut a, path, server) = fixture(
        "* CAPABILITY IMAP4rev1 MAILBOX-REFERRALS\r\n",
        |p, _, command, _| {
            match command {
                "RLIST \"\" \"*\"" => {
                    p.send("* LIST () \"/\" INBOX\r\n* LIST () \"/\" Elsewhere\r\n")
                }
                "RLSUB \"\" \"*\"" => p.send("* LSUB () \"/\" Elsewhere\r\n"),
                other => panic!("Unexpected IMAP command: {other}"),
            }
            false
        },
    )?;
    a.sync.subscribed_only = true;
    let folders = b.with_imap(&a, |c| Ok(custom_folders(c.names(true)?)))?;
    let listed: Vec<(&str, Option<bool>)> = folders
        .iter()
        .map(|f| (f.name.as_str(), f.subscribed))
        .collect();
    assert_eq!(listed, [("Elsewhere", Some(true))]);
    b.disconnect(&a.id);
    server.join().unwrap();
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// With LIST-EXTENDED, mailboxes on other servers come with the REMOTE
/// selection option (RFC 5258 §3.1); a standard folder needed before the
/// folders are listed is found by the SPECIAL-USE selection option alone
/// (RFC 6154 §3).
#[test]
fn selection_options_list_remote_and_special_use_folders() -> Result<()> {
    let (b, a, path, server) = fixture(
        "* CAPABILITY IMAP4rev1 LIST-EXTENDED SPECIAL-USE MAILBOX-REFERRALS\r\n",
        |p, _, command, _| {
            match command {
                "LIST (SPECIAL-USE) \"\" \"*\" RETURN (SPECIAL-USE)" => {
                    p.send("* LIST (\\Sent) \"/\" \"Sent Mail\"\r\n")
                }
                "LIST (REMOTE) \"\" \"*\" RETURN (SPECIAL-USE SUBSCRIBED)" => p.send(
                    "* LIST (\\Subscribed) \"/\" INBOX\r\n* LIST (\\Remote) \"/\" Elsewhere\r\n",
                ),
                other => panic!("Unexpected IMAP command: {other}"),
            }
            false
        },
    )?;
    let sent = b.with_imap(&a, |c| c.standard_folder(Provider::Imap, Folder::Sent))?;
    assert_eq!(sent, "Sent Mail");
    let folders = b.with_imap(&a, |c| Ok(custom_folders(c.names(true)?)))?;
    assert!(folders.iter().any(|f| f.name == "Elsewhere"));
    b.disconnect(&a.id);
    let seen = server.join().unwrap();
    assert_eq!(seen.len(), 2, "{seen:?}");
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// RFC 3516 §4.1: part of a part decoded by the server, by offset and
/// count; a part it can't decode is said so (`None`), not an error.
#[test]
fn binary_parts_come_decoded_in_pieces() -> Result<()> {
    let (b, a, path, server) =
        fixture("* CAPABILITY IMAP4rev1 BINARY\r\n", |p, tag, command, _| {
            match command {
                "UID FETCH 7 (UID BINARY.PEEK[2]<4.4>)" => {
                    p.send("* 1 FETCH (UID 7 BINARY[2]<4> ~{4}\r\nef\0h)\r\n")
                }
                "UID FETCH 7 (UID BINARY.PEEK[3]<0.4>)" => {
                    p.send(&format!("{tag} NO [UNKNOWN-CTE] Can't decode\r\n"));
                    return true;
                }
                other => panic!("Unexpected IMAP command: {other}"),
            }
            false
        })?;
    let (piece, refused) = b.with_imap(&a, |c| {
        Ok((
            crate::sync::transport::fetch_binary_range(&mut c.session, 7, "2", 4, 4)?,
            crate::sync::transport::fetch_binary_range(&mut c.session, 7, "3", 0, 4)?,
        ))
    })?;
    assert_eq!(piece.as_deref(), Some(&b"ef\0h"[..]));
    assert_eq!(refused, None);
    b.disconnect(&a.id);
    server.join().unwrap();
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// RFC 4505: the user `anonymous` signs in with ANONYMOUS where the
/// server offers it, its password the trace; no LOGIN is sent.
#[test]
fn anonymous_signs_in_with_a_trace() -> Result<()> {
    let (b, mut a, path, server) = fixture(
        "* CAPABILITY IMAP4rev1 SASL-IR LOGINDISABLED AUTH=ANONYMOUS AUTH=PLAIN\r\n",
        |_, _, command, _| {
            assert!(command.starts_with("AUTHENTICATE ANONYMOUS "), "{command}");
            false
        },
    )?;
    a.username = "anonymous".into();
    let mut b = b;
    b.set_test_secret(Secret {
        password: " guest@example.org\n".into(),
        ..Default::default()
    });
    b.with_imap(&a, |_| Ok(()))?;
    b.disconnect(&a.id);
    let seen = server.join().unwrap();
    assert_eq!(
        seen,
        [format!(
            "AUTHENTICATE ANONYMOUS {}",
            crate::sync::sasl::encode(b"guest@example.org")
        )]
    );
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// A server refusing LOGIN and offering only NTLM among password
/// mechanisms is signed in to with NTLMv2: NEGOTIATE with the command
/// (SASL-IR), the CHALLENGE answered with AUTHENTICATE for the account.
#[test]
fn ntlm_signs_in_where_nothing_else_is_offered() -> Result<()> {
    let (b, a, path, server) = fixture(
        "* CAPABILITY IMAP4rev1 SASL-IR LOGINDISABLED AUTH=NTLM\r\n",
        |p, tag, command, _| {
            let negotiate = command
                .strip_prefix("AUTHENTICATE NTLM ")
                .expect("NTLM with its first message");
            let negotiate = crate::sync::sasl::decode(negotiate).unwrap();
            assert!(negotiate.starts_with(b"NTLMSSP\0\x01\0\0\0"));
            // MS-NLMP §2.2.1.2: a CHALLENGE with Unicode and no target info.
            let mut challenge = b"NTLMSSP\0".to_vec();
            challenge.extend_from_slice(&2u32.to_le_bytes());
            challenge.extend_from_slice(&[0; 8]);
            challenge.extend_from_slice(&0x0008_8201u32.to_le_bytes());
            challenge.extend_from_slice(b"\x01\x23\x45\x67\x89\xab\xcd\xef");
            challenge.extend_from_slice(&[0; 16]);
            p.send(&format!("+ {}\r\n", crate::sync::sasl::encode(&challenge)));
            let answer = p.line().unwrap();
            let answer = crate::sync::sasl::decode(answer.trim_end()).unwrap();
            assert!(answer.starts_with(b"NTLMSSP\0\x03\0\0\0"));
            p.send(&format!("{tag} OK signed in\r\n"));
            true
        },
    )?;
    b.with_imap(&a, |_| Ok(()))?;
    b.disconnect(&a.id);
    assert_eq!(server.join().unwrap().len(), 1);
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// A replay cut short keeps what it changed (`offline::replayed_key`):
/// resumed, a later change to such a message is the replay's own doing,
/// not another app's, and is stored though the server says it changed.
#[test]
fn a_resumed_replay_knows_what_it_changed_before() -> Result<()> {
    let (b, a, path, server) = fixture(
        "* CAPABILITY IMAP4rev1 CONDSTORE UIDPLUS\r\n",
        |p, tag, command, _| {
            let upper = command.to_ascii_uppercase();
            if upper.starts_with("LIST") {
                p.send("* LIST () \"/\" INBOX\r\n");
            } else if upper.starts_with("SELECT") {
                p.send(
                    "* 1 EXISTS\r\n* OK [UIDVALIDITY 5] ok\r\n* OK [UIDNEXT 9] ok\r\n\
                     * OK [HIGHESTMODSEQ 20] ok\r\n",
                );
            } else if command == "UID STORE 7 (UNCHANGEDSINCE 10) +FLAGS.SILENT (\\Flagged)" {
                p.send(&format!(
                    "{tag} OK [MODIFIED 7] Conditional STORE failed\r\n"
                ));
                return true;
            } else if command != "UID STORE 7 +FLAGS.SILENT (\\Flagged)" {
                panic!("Unexpected IMAP command: {command}");
            }
            false
        },
    )?;
    let seven = mail(&a, "INBOX", 5, 7);
    b.store.save_messages(std::slice::from_ref(&seven))?;
    b.store.save_mailbox_state(
        &a.id,
        "INBOX",
        Some(&crate::manage::store::MailboxState {
            validity: 5,
            uid_next: 9,
            exists: 1,
            modseq: Some(10),
            days: a.sync.days,
            ..Default::default()
        }),
    )?;
    {
        let lock = b.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        b.queue_offline(&a, std::slice::from_ref(&seven), &Change::Star(true))?;
    }
    // An earlier run marked it read before the connection dropped.
    let key = offline::replayed_key(&a.id);
    b.store.set_preference(&key, r#"["INBOX:5:7"]"#)?;
    b.with_imap(&a, |c| b.replay_offline(c, &a))?;
    assert!(b.store.message(&seven.id)?.unwrap().starred);
    assert_eq!(b.store.preference(&key), None);
    b.disconnect(&a.id);
    let seen = server.join().unwrap();
    assert!(
        seen.iter()
            .any(|c| c == "UID STORE 7 +FLAGS.SILENT (\\Flagged)"),
        "{seen:?}"
    );
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// Signing in again after UNAUTHENTICATE goes to the server the connection
/// is to (a login referral's, where one was followed), whatever the
/// account's setting says now: NTLM's answer names that one.
#[test]
fn signing_in_again_names_the_connections_own_server() -> Result<()> {
    let names = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let heard = names.clone();
    let (b, mut a, path, server) = fixture(
        "* CAPABILITY IMAP4rev1 UNAUTHENTICATE SASL-IR LOGINDISABLED AUTH=NTLM\r\n",
        move |p, tag, command, _| {
            if command == "UNAUTHENTICATE" {
                return false;
            }
            assert!(command.starts_with("AUTHENTICATE NTLM "), "{command}");
            let mut challenge = b"NTLMSSP\0".to_vec();
            challenge.extend_from_slice(&2u32.to_le_bytes());
            challenge.extend_from_slice(&[0; 8]);
            challenge.extend_from_slice(&0x0008_8201u32.to_le_bytes());
            challenge.extend_from_slice(&[1, 2, 3, 4, 5, 6, 7, 8]);
            challenge.extend_from_slice(&[0; 16]);
            p.send(&format!("+ {}\r\n", crate::sync::sasl::encode(&challenge)));
            let answer = p.line().unwrap();
            let answer = crate::sync::sasl::decode(answer.trim_end()).unwrap();
            let utf16 =
                |s: &str| -> Vec<u8> { s.encode_utf16().flat_map(u16::to_le_bytes).collect() };
            let spn = utf16("imap/localhost");
            heard
                .lock()
                .unwrap()
                .push(answer.windows(spn.len()).any(|w| w == spn.as_slice()));
            p.send(&format!("{tag} OK signed in\r\n"));
            true
        },
    )?;
    b.with_imap(&a, |_| Ok(()))?;
    // The setting changed since the connection was made.
    a.incoming_host = "elsewhere.example".into();
    assert!(b.sign_in_again(&a, "new secret"));
    b.disconnect(&a.id);
    server.join().unwrap();
    assert_eq!(*names.lock().unwrap(), [true, true]);
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}
