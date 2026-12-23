//! IMAP servers that leave things out, refuse some, or say more than was
//! asked: leaving a folder without UNSELECT, PERMANENTFLAGS, drafts that
//! can't be expunged, `[ALERT]`s, second FETCH replies, folder sizes, older
//! mail's flags without CONDSTORE, UIDs that don't last, and junk marks
//! that contradict each other.
use super::imap_minor_tests::fixture;
use super::protocol_tests::expand;
use super::*;
use std::sync::Mutex as StdMutex;

fn finish(b: Backend, a: &Account, path: std::path::PathBuf) -> Result<()> {
    b.disconnect(&a.id);
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}
const HEADER: &str = "From: Ana <ana@example.com>\r\nDate: Sat, 24 Oct 2026 10:00:00 +0000\r\n";
/// A FETCH reply of message `uid` as a listing asks for it.
fn listed(uid: u32, flags: &str) -> String {
    let header = format!("{HEADER}Message-ID: <{uid}@example.com>\r\n\r\n");
    format!(
        "* {uid} FETCH (UID {uid} FLAGS ({flags}) RFC822.SIZE {} BODY[HEADER] {{{}}}\r\n{header})\r\n",
        100 + uid,
        header.len()
    )
}

/// Leaving a folder removes nothing on a server without UNSELECT: CLOSE
/// comes only after EXAMINE, and not at all where that is refused.
#[test]
fn leaving_a_folder_expunges_nothing() -> Result<()> {
    for refuses in [false, true] {
        let (b, a, path, server) =
            fixture("* CAPABILITY IMAP4rev1\r\n", move |p, tag, command, _| {
                if command.starts_with("SELECT") {
                    p.send("* OK [UIDVALIDITY 7] ok\r\n");
                } else if command.starts_with("EXAMINE") && refuses {
                    p.send(&format!("{tag} NO not now\r\n"));
                    return true;
                }
                false
            })?;
        b.with_imap(&a, |c| {
            c.select("Work")?;
            c.leave("Work")
        })?;
        finish(b, &a, path)?;
        let seen = server.join().unwrap();
        let mut expected = vec!["SELECT \"Work\"", "EXAMINE \"Work\""];
        if !refuses {
            expected.push("CLOSE");
        }
        assert_eq!(seen, expected);
    }
    Ok(())
}

/// A label the mailbox lists among its PERMANENTFLAGS can be set though it
/// takes no new ones, others can't; without PERMANENTFLAGS, any can.
#[test]
fn labels_go_by_what_the_mailbox_keeps() -> Result<()> {
    for (flags, work, home) in [
        ("* OK [PERMANENTFLAGS (\\Seen work)] ok\r\n", true, false),
        ("* OK [PERMANENTFLAGS (\\Seen)] ok\r\n", false, false),
        ("", true, true),
    ] {
        let (b, a, path, server) =
            fixture("* CAPABILITY IMAP4rev1\r\n", move |p, _, command, _| {
                if command.starts_with("LIST") {
                    p.send("* LIST () \"/\" INBOX\r\n");
                } else if command.starts_with("SELECT") {
                    p.send(&format!("* 1 EXISTS\r\n* OK [UIDVALIDITY 7] ok\r\n{flags}"));
                } else if command.starts_with("UID SEARCH") {
                    p.send("* SEARCH 5\r\n");
                } else if command.starts_with("UID FETCH") {
                    p.send(&listed(5, ""));
                }
                false
            })?;
        let m = b.sync(&a, Folder::Inbox, 300)?[0].clone();
        // One refused before anything is sent keeps the connection's
        // place in this one-connection fixture: asked last.
        let label = |name: &str| {
            b.change_many(
                &a,
                std::slice::from_ref(&m),
                Change::Label(name.into(), true),
            )
        };
        assert_eq!(label("Work").is_ok(), work, "{flags}");
        if work {
            assert_eq!(label("Home").is_ok(), home, "{flags}");
        }
        finish(b, &a, path)?;
        let stores = server
            .join()
            .unwrap()
            .into_iter()
            .filter(|c| c.starts_with("UID STORE"))
            .count();
        assert_eq!(stores, usize::from(work) + usize::from(home));
    }
    Ok(())
}

/// Without UIDPLUS, an earlier copy of a draft can't be expunged while
/// another app's message is marked deleted. The new copy counts as
/// uploaded, the old one is marked, and it goes once that is possible.
#[test]
fn drafts_that_cant_be_expunged_dont_pile_up() -> Result<()> {
    #[derive(Default)]
    struct Drafts {
        /// UID, source, marked deleted.
        mail: Vec<(u32, String, bool)>,
        next: u32,
    }
    let world = Arc::new(StdMutex::new(Drafts {
        mail: vec![(1, "Subject: Theirs\r\n\r\nx".into(), true)],
        next: 2,
    }));
    let folder = world.clone();
    let (b, a, path, server) = fixture("* CAPABILITY IMAP4rev1\r\n", move |p, _, command, raw| {
        let mut w = folder.lock().unwrap();
        let found = |mail: &[(u32, String, bool)], keep: &dyn Fn(&(u32, String, bool)) -> bool| {
            let uids: String = mail
                .iter()
                .filter(|m| keep(m))
                .map(|m| format!(" {}", m.0))
                .collect();
            format!("* SEARCH{uids}\r\n")
        };
        if command.starts_with("LIST") {
            p.send("* LIST () \"/\" INBOX\r\n* LIST (\\Drafts) \"/\" Drafts\r\n");
        } else if command.starts_with("SELECT") {
            p.send("* OK [UIDVALIDITY 42] ok\r\n");
        } else if command == "UID SEARCH UNDELETED" {
            p.send(&found(&w.mail, &|m| !m.2));
        } else if command == "UID SEARCH DELETED" {
            p.send(&found(&w.mail, &|m| m.2));
        } else if let Some(id) = command.strip_prefix("UID SEARCH HEADER X-Picacho-Draft ") {
            let id = id.trim_matches('"');
            p.send(&found(&w.mail, &|m| m.1.contains(id)));
        } else if let Some(rest) = command.strip_prefix("UID FETCH ") {
            let wanted = expand(rest.split(' ').next().unwrap());
            for (uid, raw, _) in w.mail.iter().filter(|m| wanted.contains(&m.0)) {
                let id = raw.lines().find(|l| l.starts_with("X-Picacho-Draft"));
                let header = format!("{}\r\n\r\n", id.unwrap_or_default());
                p.send(&format!(
                    "* 1 FETCH (UID {uid} BODY[HEADER] {{{}}}\r\n{header})\r\n",
                    header.len()
                ));
            }
        } else if command.starts_with("APPEND") {
            let uid = w.next;
            w.next += 1;
            w.mail
                .push((uid, String::from_utf8_lossy(&raw).into_owned(), false));
        } else if let Some(rest) = command.strip_prefix("UID STORE ") {
            let (set, item) = rest.split_once(' ').unwrap();
            assert_eq!(item, "+FLAGS.SILENT (\\Deleted)");
            let set = expand(set);
            for m in w.mail.iter_mut().filter(|m| set.contains(&m.0)) {
                m.2 = true;
            }
        } else if command == "EXPUNGE" {
            w.mail.retain(|m| !m.2);
        } else {
            panic!("Unexpected IMAP command: {command}");
        }
        false
    })?;
    let mut d = Draft {
        id: "mine".into(),
        account: a.id.clone(),
        to: "bo@example.com".into(),
        subject: "Plans".into(),
        body: "First".into(),
        ..Draft::default()
    };
    b.store.save_draft(&d)?;
    b.sync_drafts(&a)?;
    d = b.store.draft("mine")?.unwrap();
    assert_eq!(d.remote.as_ref().unwrap().uid, 2);
    d.body = "Second".into();
    b.store.save_draft(&d)?;
    for _ in 0..3 {
        b.sync_drafts(&a)?;
    }
    let now = || -> Vec<(u32, bool)> {
        let w = world.lock().unwrap();
        w.mail.iter().map(|m| (m.0, m.2)).collect()
    };
    assert_eq!(b.store.draft("mine")?.unwrap().remote.unwrap().uid, 3);
    assert_eq!(b.store.drafts(&a.id)?.len(), 1);
    assert_eq!(now(), [(1, true), (2, true), (3, false)]);
    // The other app expunges or restores its message: the old copy goes.
    world.lock().unwrap().mail.remove(0);
    b.sync_drafts(&a)?;
    assert_eq!(now(), [(3, false)]);
    // Discarded, it goes too, and doesn't come back meanwhile.
    world
        .lock()
        .unwrap()
        .mail
        .push((9, "Subject: Theirs\r\n\r\nx".into(), true));
    b.discard_draft("mine")?;
    b.sync_drafts(&a)?;
    assert!(b.store.drafts(&a.id)?.is_empty());
    assert_eq!(now(), [(3, true), (9, true)]);
    finish(b, &a, path)?;
    server.join().unwrap();
    Ok(())
}

/// Alerts are told from any command's reply, a refused one's too, once a
/// day each, together, and where notifications are off.
#[test]
fn alerts_are_told_wherever_they_come() -> Result<()> {
    let (b, mut a, path, server) = fixture("* CAPABILITY IMAP4rev1\r\n", |p, tag, command, _| {
        if command.starts_with("LIST") {
            p.send("* OK [ALERT] Down at 18:00\r\n* LIST () \"/\" INBOX\r\n");
            p.send(&format!("{tag} OK [ALERT] Mailbox nearly full\r\n"));
            return true;
        }
        p.send("* BYE [ALERT] Going down now\r\n");
        p.send(&format!("{tag} NO [ALERT] Password expires\r\n"));
        true
    })?;
    a.sync.notify = false;
    let told = Arc::new(StdMutex::new(Vec::new()));
    let heard = told.clone();
    b.on_proton_notice(move |a, _, body| {
        assert!(a.sync.notify);
        heard.lock().unwrap().push(body.to_owned());
    });
    for _ in 0..2 {
        b.with_imap(&a, |c| c.names(true).map(drop))?;
    }
    assert!(b.with_imap(&a, |c| c.select("INBOX").map(drop)).is_err());
    assert_eq!(
        *told.lock().unwrap(),
        [
            "Down at 18:00\nMailbox nearly full",
            "Going down now\nPassword expires"
        ]
    );
    finish(b, &a, path)?;
    server.join().unwrap();
    Ok(())
}

/// An operation that fails without breaking its connection ends it with
/// LOGOUT (the fixture returns only then, or when the socket closes).
#[test]
fn failed_operations_log_out() -> Result<()> {
    let (cert, acceptor) = super::protocol_tests::tls_fixture()?;
    let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let server = crate::sys::thread::spawn(move || {
        let mut p = super::extension_tests::Peer::accept(&listener, &acceptor).unwrap();
        let mut seen = Vec::new();
        while let Some((tag, command, _)) = p.command() {
            let word = command.split(' ').next().unwrap().to_owned();
            match word.as_str() {
                "CAPABILITY" => p.send("* CAPABILITY IMAP4rev1\r\n"),
                "SELECT" => {
                    p.send(&format!("{tag} NO no such mailbox\r\n"));
                    seen.push(word);
                    continue;
                }
                _ => {}
            }
            p.ok(&tag);
            seen.push(word);
        }
        seen
    });
    let (b, mut a, path) = super::protocol_tests::backend(&cert)?;
    a.incoming_port = port;
    assert!(b.with_imap(&a, |c| c.select("Gone").map(drop)).is_err());
    let seen = server.join().unwrap();
    assert_eq!(seen[seen.len() - 2..], ["SELECT", "LOGOUT"]);
    finish(b, &a, path)
}

/// A message's flags changing while it's fetched come as a second reply:
/// the latest hold, and a part is found past them.
#[test]
fn second_replies_about_a_message_are_taken() -> Result<()> {
    let (b, a, path, server) = fixture("* CAPABILITY IMAP4rev1\r\n", |p, _, command, _| {
        if command.starts_with("LIST") {
            p.send("* LIST () \"/\" INBOX\r\n");
        } else if command.starts_with("SELECT") {
            p.send("* 1 EXISTS\r\n* OK [UIDVALIDITY 7] ok\r\n");
        } else if command.starts_with("UID SEARCH") {
            p.send("* SEARCH 5\r\n");
        } else if command.contains("BODY.PEEK[2]") {
            p.send("* 5 FETCH (UID 5 FLAGS (\\Seen))\r\n");
            p.send("* 5 FETCH (UID 5 BODY[2] {4}\r\naGk=)\r\n");
        } else if command.contains("HEADER") {
            p.send(&listed(5, ""));
        } else {
            p.send("* 5 FETCH (UID 5 FLAGS (\\Flagged))\r\n");
            p.send("* 5 FETCH (UID 5 FLAGS (\\Seen))\r\n");
        }
        false
    })?;
    b.sync(&a, Folder::Inbox, 300)?;
    // No UIDNEXT: searched whole again, its flags alone read.
    let again = b.sync(&a, Folder::Inbox, 300)?;
    assert_eq!(again.len(), 1);
    assert!(!again[0].unread && !again[0].starred);
    let leaf = crate::sync::transport::Leaf {
        section: "2".into(),
        encoding: "base64".into(),
        size: 4,
        ..Default::default()
    };
    let part = b.with_imap(&a, |c| {
        let ext = c.extensions()?;
        crate::sync::transport::fetch_part(&mut c.session, &ext, 5, &leaf, 100)
    })?;
    assert_eq!(part, b"hi");
    finish(b, &a, path)?;
    server.join().unwrap();
    Ok(())
}

/// A folder whose STATUS is refused is left out of the sizes.
#[test]
fn a_refused_folder_size_leaves_the_others() -> Result<()> {
    let (b, a, path, server) = fixture(
        "* CAPABILITY IMAP4rev1 STATUS=SIZE\r\n",
        |p, tag, command, _| {
            if command.starts_with("LIST") {
                p.send("* LIST () \"/\" INBOX\r\n* LIST () \"/\" Locked\r\n");
            } else if command.contains("Locked") {
                p.send(&format!("{tag} NO [NOPERM] no\r\n"));
                return true;
            } else {
                p.send("* STATUS INBOX (SIZE 4096)\r\n");
            }
            false
        },
    )?;
    let folders = b.server_folder_sizes(&a)?.expect("STATUS=SIZE");
    assert_eq!(folders.iter().map(|f| f.bytes).collect::<Vec<_>>(), [4096]);
    finish(b, &a, path)?;
    server.join().unwrap();
    Ok(())
}

/// Without CONDSTORE, mail older than a check reads the flags of shows
/// what was read and starred elsewhere, asking only about what differs.
#[test]
fn older_mails_marks_follow_the_server() -> Result<()> {
    let changed = Arc::new(StdMutex::new(false));
    let server_changed = changed.clone();
    let (b, a, path, server) = fixture("* CAPABILITY IMAP4rev1\r\n", move |p, _, command, _| {
        let changed = *server_changed.lock().unwrap();
        let flags = |uid: u32| match uid {
            1 if changed => "\\Seen",
            2 if changed => "\\Flagged",
            3 if changed => "Work",
            _ => "",
        };
        if command.starts_with("LIST") {
            p.send("* LIST () \"/\" INBOX\r\n");
        } else if command.starts_with("SELECT") {
            p.send("* 4 EXISTS\r\n* OK [UIDVALIDITY 7] ok\r\n* OK [UIDNEXT 5] ok\r\n");
        } else if command == "UID SEARCH UNSEEN" {
            p.send(if changed {
                "* SEARCH 2 3 4\r\n"
            } else {
                "* SEARCH 1 2 3 4\r\n"
            });
        } else if command == "UID SEARCH FLAGGED" {
            p.send(if changed {
                "* SEARCH 2\r\n"
            } else {
                "* SEARCH\r\n"
            });
        } else if command.starts_with("UID SEARCH") {
            p.send("* SEARCH 1 2 3 4\r\n");
        } else if let Some(rest) = command.strip_prefix("UID FETCH ") {
            for uid in expand(rest.split(' ').next().unwrap()) {
                if command.contains("HEADER") {
                    p.send(&listed(uid, flags(uid)));
                } else {
                    p.send(&format!(
                        "* {uid} FETCH (UID {uid} FLAGS ({}))\r\n",
                        flags(uid)
                    ));
                }
            }
        }
        false
    })?;
    // The first check caches all four; later ones look at the newest.
    b.sync(&a, Folder::Inbox, 300)?;
    *changed.lock().unwrap() = true;
    b.sync(&a, Folder::Inbox, 1)?;
    let mark = |uid: u32| -> Result<(bool, bool)> {
        let m = b.store.message(&format!("{}:INBOX:7:{uid}", a.id))?;
        let m = m.unwrap();
        Ok((m.unread, m.starred))
    };
    assert_eq!(mark(1)?, (false, false));
    assert_eq!(mark(2)?, (true, true));
    assert_eq!(mark(3)?, (true, false));
    let labels = b.store.message(&format!("{}:INBOX:7:3", a.id))?.unwrap();
    assert_eq!(labels.labels(), ["Work"]);
    // Not compared again at once.
    b.sync(&a, Folder::Inbox, 1)?;
    finish(b, &a, path)?;
    let seen = server.join().unwrap();
    let count = |c: &str| seen.iter().filter(|s| *s == c).count();
    assert_eq!(count("UID SEARCH UNSEEN"), 1, "{seen:?}");
    assert_eq!(count("UID FETCH 1:3 (UID FLAGS)"), 1, "{seen:?}");
    Ok(())
}

/// Where UIDs don't last, mail already here is kept under its new ones,
/// with its source, rather than listed and downloaded again.
#[test]
fn mail_is_kept_where_uids_dont_last() -> Result<()> {
    let mut selects = 0;
    let (b, a, path, server) = fixture("* CAPABILITY IMAP4rev1\r\n", move |p, _, command, _| {
        // Each SELECT: another UIDVALIDITY, and UIDs moved up by ten.
        let shift = |uid: u32| uid + selects * 10;
        if command.starts_with("LIST") {
            p.send("* LIST () \"/\" INBOX\r\n");
        } else if command.starts_with("SELECT") {
            selects += 1;
            p.send(&format!(
                "* 2 EXISTS\r\n* OK [UIDVALIDITY {}] ok\r\n* NO [UIDNOTSTICKY] Non-persistent UIDs\r\n",
                100 + selects
            ));
        } else if command.starts_with("UID SEARCH") {
            p.send(&format!("* SEARCH {} {}\r\n", shift(1), shift(2)));
        } else if command.starts_with("UID FETCH") {
            for n in [1, 2] {
                let uid = shift(n);
                p.send(&listed(n, "").replace(&format!("(UID {n} "), &format!("(UID {uid} ")));
            }
        }
        false
    })?;
    let first = b.sync(&a, Folder::Inbox, 300)?;
    let one = first.iter().find(|m| m.uid == 11).unwrap();
    b.store.save_raw(&one.id, b"Subject: kept\r\n\r\nHi\r\n")?;
    let again = b.sync(&a, Folder::Inbox, 300)?;
    let mut uids: Vec<u32> = again.iter().map(|m| m.uid).collect();
    uids.sort_unstable();
    assert_eq!(uids, [21, 22]);
    assert!(b.store.message(&one.id)?.is_none());
    assert_eq!(
        b.store.raw(&format!("{}:INBOX:102:21", a.id))?.as_deref(),
        Some(&b"Subject: kept\r\n\r\nHi\r\n"[..])
    );
    finish(b, &a, path)?;
    let seen = server.join().unwrap();
    let listings = seen.iter().filter(|c| c.contains("REPLY-TO")).count();
    assert_eq!(listings, 1, "{seen:?}");
    Ok(())
}

/// A message marked both junk and not has both taken off; moving mail to
/// Spam takes the other off before marking it.
#[test]
fn contradicting_junk_marks_are_cleared() -> Result<()> {
    let (b, a, path, server) = fixture("* CAPABILITY IMAP4rev1 MOVE\r\n", |p, _, command, _| {
        if command.starts_with("LIST") {
            p.send("* LIST () \"/\" INBOX\r\n* LIST (\\Junk) \"/\" Junk\r\n");
        } else if command.starts_with("SELECT") {
            p.send("* 2 EXISTS\r\n* OK [UIDVALIDITY 7] ok\r\n");
        } else if command.starts_with("UID SEARCH") {
            p.send("* SEARCH 5 6\r\n");
        } else if command.starts_with("UID FETCH") {
            p.send(&listed(5, "$junk $NotJunk"));
            p.send(&listed(6, "$NotJunk"));
        }
        false
    })?;
    let mail = b.sync(&a, Folder::Inbox, 300)?;
    let six = mail.iter().find(|m| m.uid == 6).unwrap().clone();
    b.change_many(&a, &[six], Change::Move(Folder::Junk))?;
    finish(b, &a, path)?;
    let stores: Vec<String> = server
        .join()
        .unwrap()
        .into_iter()
        .filter(|c| c.starts_with("UID STORE"))
        .collect();
    assert_eq!(
        stores,
        [
            "UID STORE 5 -FLAGS.SILENT ($Junk $NotJunk)",
            "UID STORE 6 -FLAGS.SILENT ($NotJunk)",
            "UID STORE 6 +FLAGS.SILENT ($Junk)",
        ]
    );
    Ok(())
}

/// Where UIDs don't last, mail is opened and changed after another folder
/// was: found again by its Message-ID and size, by a search or, where the
/// server finds nothing so, by reading them all.
#[test]
fn mail_is_found_again_where_uids_dont_last() -> Result<()> {
    for searches in [true, false] {
        let mut selects = 0;
        let (b, a, path, server) =
            fixture("* CAPABILITY IMAP4rev1\r\n", move |p, _, command, _| {
                let shift = |n: u32| n + selects * 10;
                if command.starts_with("LIST") {
                    p.send("* LIST () \"/\" INBOX\r\n* LIST () \"/\" Other\r\n");
                } else if command.starts_with("SELECT") {
                    selects += 1;
                    p.send(&format!(
                        "* 2 EXISTS\r\n* OK [UIDVALIDITY {}] ok\r\n* NO [UIDNOTSTICKY] no\r\n",
                        100 + selects
                    ));
                } else if command.contains("HEADER Message-ID") {
                    assert!(command.contains("<1@example.com>"), "{command}");
                    p.send(&if searches {
                        format!("* SEARCH {}\r\n", shift(1))
                    } else {
                        "* SEARCH\r\n".to_owned()
                    });
                } else if command.starts_with("UID SEARCH") {
                    p.send(&format!("* SEARCH {} {}\r\n", shift(1), shift(2)));
                } else if command.ends_with("(UID BODY.PEEK[])") {
                    assert!(command.starts_with(&format!("UID FETCH {} ", shift(1))));
                    let raw = format!("{HEADER}Message-ID: <1@example.com>\r\n\r\nHi\r\n");
                    p.send(&format!(
                        "* 1 FETCH (UID {} BODY[] {{{}}}\r\n{raw})\r\n",
                        shift(1),
                        raw.len()
                    ));
                } else if command.starts_with("UID FETCH") {
                    for n in [1, 2] {
                        let uid = shift(n);
                        p.send(
                            &listed(n, "").replace(&format!("(UID {n} "), &format!("(UID {uid} ")),
                        );
                    }
                } else if let Some(rest) = command.strip_prefix("UID STORE ") {
                    assert_eq!(rest, format!("{} +FLAGS.SILENT (\\Flagged)", shift(1)));
                }
                false
            })?;
        let mail = b.sync(&a, Folder::Inbox, 300)?;
        let one = mail.iter().find(|m| m.uid == 11).unwrap().clone();
        let elsewhere = || b.with_imap(&a, |c| c.select("Other").map(drop));
        elsewhere()?;
        let read = b.read(&a, &one)?;
        assert_eq!(read.id, one.id);
        assert!(read.body.as_deref().unwrap_or_default().contains("Hi"));
        elsewhere()?;
        b.change(&a, &one, Change::Star(true))?;
        let kept = b.store.message(&one.id)?.unwrap();
        assert!(kept.starred && kept.uid == 11);
        finish(b, &a, path)?;
        server.join().unwrap();
    }
    Ok(())
}

/// A watch that is stopped ends its IDLE and logs out.
#[test]
fn stopped_watches_say_goodbye() -> Result<()> {
    let (cert, acceptor) = super::protocol_tests::tls_fixture()?;
    let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let (idling, waits) = std::sync::mpsc::channel();
    let server = crate::sys::thread::spawn(move || {
        let mut p = super::extension_tests::Peer::accept(&listener, &acceptor).unwrap();
        while let Some(line) = p.line() {
            let line = line.trim_end();
            if line == "DONE" {
                return p.line().unwrap_or_default();
            }
            let (tag, command) = line.split_once(' ').unwrap();
            match command.split(' ').next().unwrap() {
                "CAPABILITY" => p.send("* CAPABILITY IMAP4rev1 IDLE\r\n"),
                "LIST" => p.send("* LIST () \"/\" INBOX\r\n"),
                "EXAMINE" => p.send("* OK [UIDVALIDITY 7] ok\r\n"),
                "IDLE" => {
                    p.send("+ idling\r\n");
                    idling.send(()).unwrap();
                    continue;
                }
                _ => {}
            }
            p.ok(tag);
        }
        String::new()
    });
    let (b, mut a, path) = super::protocol_tests::backend(&cert)?;
    a.incoming_port = port;
    let b = Arc::new(b);
    b.watch_inbox(&a, |_| {});
    waits.recv_timeout(std::time::Duration::from_secs(20))?;
    // The go-ahead read, so the watch is waiting.
    crate::sys::thread::sleep(std::time::Duration::from_millis(300));
    b.stop_watching(&a.id);
    let last = server.join().unwrap();
    assert!(last.trim_end().ends_with(" LOGOUT"), "{last:?}");
    drop(b);
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}

/// Where UIDs don't last, mail without a Message-ID is told by its size,
/// sender and date, and work that goes on across selections (moving an
/// account's mail) keeps to the messages it listed, copies alike included.
#[test]
fn mail_without_an_id_is_followed_where_uids_dont_last() -> Result<()> {
    use super::changed_uids::Followed;
    let mut selects = 0;
    // Sizes: the last two are copies alike.
    let mail = Arc::new(StdMutex::new(vec![(1, 100), (2, 200), (3, 300), (4, 300)]));
    let there = mail.clone();
    let (b, a, path, server) = fixture("* CAPABILITY IMAP4rev1\r\n", move |p, _, command, _| {
        let mail = there.lock().unwrap().clone();
        let shift = |n: u32| n + selects * 10;
        if command.starts_with("LIST") {
            p.send("* LIST () \"/\" INBOX\r\n");
        } else if command.starts_with("SELECT") {
            selects += 1;
            p.send(&format!(
                "* {} EXISTS\r\n* OK [UIDVALIDITY {}] ok\r\n* NO [UIDNOTSTICKY] no\r\n",
                mail.len(),
                100 + selects
            ));
        } else if command.starts_with("UID SEARCH") {
            assert!(!command.contains("Message-ID"));
            let uids: String = mail
                .iter()
                .map(|(n, _)| format!(" {}", shift(*n)))
                .collect();
            p.send(&format!("* SEARCH{uids}\r\n"));
        } else if command.starts_with("UID FETCH") {
            for (n, size) in mail {
                p.send(&format!(
                    "* {n} FETCH (UID {} FLAGS () RFC822.SIZE {size} BODY[HEADER] {{{}}}\r\n{HEADER}\r\n)\r\n",
                    shift(n),
                    HEADER.len() + 2
                ));
            }
        }
        false
    })?;
    let first = b.sync(&a, Folder::Inbox, 300)?;
    let two = first.iter().find(|m| m.uid == 12).unwrap().clone();
    let elsewhere = || b.with_imap(&a, |c| c.select("Other").map(drop));
    elsewhere()?;
    let found = b.with_imap(&a, |c| Ok(c.here(&two)?.1))?;
    assert_eq!((found.uid, &found.id), (32, &two.id));
    let mut followed = b.with_imap(&a, |c| {
        let selected = c.select("INBOX")?;
        Followed::new(c, &selected)
    })?;
    let now = |followed: &mut Followed, uids: &[u32]| {
        b.with_imap(&a, |c| {
            let selected = c.select("INBOX")?;
            followed.now(c, &selected, uids)
        })
    };
    assert_eq!(
        now(&mut followed, &[41, 43, 44])?,
        [(41, 51), (43, 53), (44, 54)]
    );
    // One copy removed as handled: the other is still the other.
    followed.removed(&[43]);
    mail.lock().unwrap().remove(2);
    assert_eq!(now(&mut followed, &[43, 44])?, [(44, 64)]);
    finish(b, &a, path)?;
    server.join().unwrap();
    Ok(())
}

/// Where UIDs don't last, a draft isn't uploaded again with every check,
/// one written elsewhere stays one, and one discarded here goes there.
#[test]
fn drafts_are_followed_where_uids_dont_last() -> Result<()> {
    let foreign = "From: QA <qa@example.com>\r\nSubject: Theirs\r\n\r\nx\r\n";
    let world = Arc::new(StdMutex::new(vec![foreign.to_owned()]));
    let folder = world.clone();
    let mut selects = 0;
    let appends = Arc::new(StdMutex::new(0));
    let appended = appends.clone();
    let (b, a, path, server) = fixture(
        "* CAPABILITY IMAP4rev1 UIDPLUS\r\n",
        move |p, _, command, raw| {
            let mut mail = folder.lock().unwrap();
            let base = 1 + selects * 100;
            if command.starts_with("LIST") {
                p.send("* LIST () \"/\" INBOX\r\n* LIST (\\Drafts) \"/\" Drafts\r\n");
            } else if command.starts_with("SELECT") {
                selects += 1;
                p.send(&format!(
                    "* OK [UIDVALIDITY {selects}] ok\r\n* NO [UIDNOTSTICKY] no\r\n"
                ));
            } else if command.starts_with("UID SEARCH") {
                let id = command.strip_prefix("UID SEARCH HEADER X-Picacho-Draft ");
                let id = id.map(|id| id.trim_matches('"').to_owned());
                let uids: String = (base..)
                    .zip(mail.iter())
                    .filter(|(_, raw)| id.as_ref().is_none_or(|id| raw.contains(id)))
                    .map(|(uid, _)| format!(" {uid}"))
                    .collect();
                p.send(&format!("* SEARCH{uids}\r\n"));
            } else if let Some(rest) = command.strip_prefix("UID FETCH ") {
                let wanted = expand(rest.split(' ').next().unwrap());
                for (uid, raw) in (base..)
                    .zip(mail.iter())
                    .filter(|(u, _)| wanted.contains(u))
                {
                    p.send(&format!(
                        "* 1 FETCH (UID {uid} FLAGS () RFC822.SIZE {} BODY[] {{{}}}\r\n{raw})\r\n",
                        raw.len(),
                        raw.len()
                    ));
                }
            } else if command.starts_with("APPEND") {
                *appended.lock().unwrap() += 1;
                mail.push(String::from_utf8_lossy(&raw).into_owned());
            } else if let Some(set) = command.strip_prefix("UID EXPUNGE ") {
                let gone = expand(set);
                let mut uid = base;
                mail.retain(|_| {
                    uid += 1;
                    !gone.contains(&(uid - 1))
                });
            }
            false
        },
    )?;
    let mine = Draft {
        id: "mine".into(),
        account: a.id.clone(),
        to: "bo@example.com".into(),
        subject: "Plans".into(),
        body: "First".into(),
        ..Draft::default()
    };
    b.store.save_draft(&mine)?;
    for _ in 0..3 {
        b.sync_drafts(&a)?;
        assert_eq!(b.store.drafts(&a.id)?.len(), 2);
    }
    assert_eq!(
        (*appends.lock().unwrap(), world.lock().unwrap().len()),
        (1, 2)
    );
    b.discard_draft("mine")?;
    b.sync_drafts(&a)?;
    let left = b.store.drafts(&a.id)?;
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].subject, "Theirs");
    assert_eq!(*world.lock().unwrap(), [foreign]);
    // Deleted elsewhere: gone here too.
    world.lock().unwrap().clear();
    b.sync_drafts(&a)?;
    assert!(b.store.drafts(&a.id)?.is_empty());
    finish(b, &a, path)?;
    server.join().unwrap();
    Ok(())
}
