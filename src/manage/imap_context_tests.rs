//! Newer IMAP extensions over loopback TLS: threads by the best algorithm
//! offered (THREAD=REFS, RFC 5256), folder subscriptions, attachments
//! converted by the server (CONVERT, RFC 5259), parts fetched by URL
//! (URLAUTH=BINARY, RFC 5524), and lists the server keeps current
//! (CONTEXT=SORT and CONTEXT=SEARCH, RFC 5267).
use super::extension_tests::Peer;
use super::protocol_tests::{backend, end_server, tls_fixture};
use super::*;
use std::{net::TcpListener, sync::mpsc, time::Duration};

/// Threads, subscriptions, CONVERT and URLFETCH on a server without
/// LIST-EXTENDED: subscriptions come from LSUB.
#[test]
fn threads_subscriptions_conversions_and_urls() -> Result<()> {
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let server = crate::sys::thread::spawn(move || {
        let mut seen = Vec::new();
        let mut subscribed: Vec<String> = vec!["Projects".into()];
        while let Some(mut p) = Peer::accept(&listener, &acceptor) {
            while let Some((tag, command, _)) = p.command() {
                let upper = command.to_ascii_uppercase();
                if upper == "CAPABILITY" {
                    p.send("* CAPABILITY IMAP4rev1 SORT THREAD=ORDEREDSUBJECT THREAD=REFERENCES THREAD=REFS CONVERT BINARY URLAUTH URLAUTH=BINARY\r\n");
                } else if upper.starts_with("LOGIN") || upper.starts_with("NOOP") {
                } else if upper.starts_with("LIST") {
                    p.send("* LIST () \"/\" INBOX\r\n");
                    p.send("* LIST () \"/\" Projects\r\n");
                    p.send("* LIST () \"/\" Old\r\n");
                } else if upper.starts_with("LSUB") {
                    seen.push(command.clone());
                    for name in &subscribed {
                        p.send(&format!("* LSUB () \"/\" {name}\r\n"));
                    }
                } else if let Some(name) = upper.strip_prefix("SUBSCRIBE ") {
                    seen.push(command.clone());
                    let name = command[command.len() - name.len()..].trim_matches('"');
                    subscribed.push(name.to_owned());
                } else if upper.starts_with("UNSUBSCRIBE ") {
                    seen.push(command.clone());
                    let name = command["UNSUBSCRIBE ".len()..].trim_matches('"');
                    subscribed.retain(|n| n != name);
                } else if upper.starts_with("SELECT") || upper.starts_with("EXAMINE") {
                    p.send("* 3 EXISTS\r\n* OK [UIDVALIDITY 9] v\r\n* OK [UIDNEXT 8] n\r\n");
                } else if upper.starts_with("UID THREAD") {
                    seen.push(command.clone());
                    p.send("* THREAD (3 5)(7)\r\n");
                } else if upper == "UID FETCH 7 (UID BODYSTRUCTURE)" {
                    p.send("* 1 FETCH (UID 7 BODYSTRUCTURE ((\"TEXT\" \"PLAIN\" (\"CHARSET\" \"utf-8\") NIL NIL \"7BIT\" 5 1 NIL NIL NIL NIL)(\"APPLICATION\" \"VND.APPLE.PAGES\" (\"NAME\" \"plan.pages\") NIL NIL \"BASE64\" 100 NIL (\"ATTACHMENT\" (\"FILENAME\" \"plan.pages\")) NIL NIL) \"MIXED\" (\"BOUNDARY\" \"x\") NIL NIL NIL))\r\n");
                } else if upper.starts_with("UID CONVERT") {
                    seen.push(command.clone());
                    if upper.contains("AVAILABLECONVERSIONS[2]") {
                        p.send(&format!("* 1 CONVERTED (TAG \"{tag}\") (UID 7 AVAILABLECONVERSIONS[2] ((\"text/plain\" \"application/pdf\")))\r\n"));
                    } else {
                        p.send(&format!(
                            "* 1 CONVERTED (TAG \"{tag}\") (UID 7 BINARY[2] ~{{8}}\r\n%PDF-1.7)\r\n"
                        ));
                    }
                } else if upper.starts_with("URLFETCH") {
                    seen.push(command.clone());
                    p.send("* URLFETCH \"imap://qa@localhost/INBOX/;UID=7/;SECTION=2;URLAUTH=anonymous:internal:0123\" (BINARY ~{5}\r\nhe\0lo)\r\n");
                } else if upper == "LOGOUT" {
                    p.send(&format!("* BYE bye\r\n{tag} OK done\r\n"));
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
    let mail = |uid: u32| Mail {
        id: format!("{}:INBOX:9:{uid}", a.id),
        account: a.id.as_str().into(),
        folder: Folder::Inbox,
        remote_folder: "INBOX".into(),
        uid,
        subject: format!("Message {uid}"),
        ..Default::default()
    };
    b.store.save_messages(&[mail(3), mail(5), mail(7)])?;
    // THREAD=REFS, the best of the three offered.
    b.with_imap(&a, |c| {
        c.select("INBOX")?;
        b.thread_mailbox(c, &a, "INBOX", 9)
    })?;
    let thread = |uid: u32| {
        b.store
            .message(&format!("{}:INBOX:9:{uid}", a.id))
            .unwrap()
            .unwrap()
            .thread_id()
            .to_owned()
    };
    assert_eq!(thread(3), "t:INBOX:9:3");
    assert_eq!(thread(5), "t:INBOX:9:3");
    assert_eq!(thread(7), "", "a message alone is no conversation");
    // Subscriptions: IMAP accounts have them too.
    assert!(Backend::can_subscribe_folders(&a));
    assert_eq!(b.subscribed_remote_folders(&a)?, ["Projects"]);
    let folders = b.subscribe_remote_folder(&a, "Old", true)?;
    let state = |folders: &[RemoteFolder], name: &str| {
        folders
            .iter()
            .find(|f| f.name == name)
            .and_then(|f| f.subscribed)
    };
    assert_eq!(state(&folders, "Old"), Some(true));
    assert_eq!(state(&folders, "Projects"), Some(true));
    let folders = b.subscribe_remote_folder(&a, "Projects", false)?;
    assert_eq!(state(&folders, "Projects"), Some(false));
    assert_eq!(state(&b.store.folders(&a.id), "Projects"), Some(false));
    assert!(b.subscribe_remote_folder(&a, "Gone", true).is_err());
    // CONVERT: the attachment as a PDF, its section from the structure.
    assert!(b.offers_conversion(&a));
    let mut m = mail(7);
    m.set_attachments(vec![Attachment {
        name: "plan.pages".into(),
        size: 75,
        mime: "application/vnd.apple.pages".into(),
        part: 1,
        section: String::new(),
        encoding: String::new(),
    }]);
    let item = crate::manage::attachments::Item {
        mail: Arc::new(m),
        index: 0,
    };
    let converted = b
        .converted_attachment(&a, &item)?
        .expect("the server converts it");
    assert_eq!(converted.mime, "application/pdf");
    assert_eq!(converted.bytes, b"%PDF-1.7");
    // URLAUTH=BINARY: a part by its authorized URL, decoded.
    let url = "imap://qa@localhost/INBOX/;UID=7/;SECTION=2;URLAUTH=anonymous:internal:0123";
    assert_eq!(b.fetch_url_part(&a, url)?.as_deref(), Some(&b"he\0lo"[..]));
    assert!(
        b.fetch_url_part(&a, "imap://qa@localhost/INBOX/;UID=7")
            .is_err()
    );
    end_server(&b, &a);
    let seen = server.join().unwrap();
    assert!(
        seen.iter()
            .any(|c| c.starts_with("UID THREAD REFS UTF-8 SINCE ")),
        "{seen:?}"
    );
    assert!(seen.contains(&"SUBSCRIBE \"Old\"".to_owned()), "{seen:?}");
    assert!(
        seen.contains(&"UNSUBSCRIBE \"Projects\"".to_owned()),
        "{seen:?}"
    );
    assert!(
        seen.contains(&"UID CONVERT 7 (NIL) (AVAILABLECONVERSIONS[2])".to_owned()),
        "{seen:?}"
    );
    assert!(
        seen.contains(&"UID CONVERT 7 (\"application/pdf\") BINARY[2]".to_owned()),
        "{seen:?}"
    );
    assert!(
        seen.contains(&format!("URLFETCH (\"{url}\" BINARY)")),
        "{seen:?}"
    );
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// How a fixture connection's live list goes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Script {
    /// CONTEXT=SORT: the order, then a message added, then one removed.
    Order,
    /// No CONTEXT: nothing to keep current.
    Without,
    /// CONTEXT=SEARCH: a search, then a message that came to match it.
    Search,
}

/// One fixture connection for a live list: what it was sent.
fn live_connection(p: &mut Peer, script: Script) -> Vec<String> {
    let mut seen = Vec::new();
    let mut context = String::new();
    let mut idles = 0;
    let mut opened = 0;
    while let Some((tag, command, _)) = p.command() {
        let upper = command.to_ascii_uppercase();
        if upper == "CAPABILITY" {
            p.send(match script {
                Script::Without => "* CAPABILITY IMAP4rev1 IDLE SORT ESEARCH\r\n",
                _ => "* CAPABILITY IMAP4rev1 IDLE SORT SORT=DISPLAY ESEARCH ESORT CONTEXT=SORT CONTEXT=SEARCH\r\n",
            });
        } else if upper.starts_with("LOGIN") {
        } else if upper.starts_with("LIST") {
            p.send("* LIST () \"/\" INBOX\r\n");
        } else if upper.starts_with("EXAMINE") {
            p.send("* 3 EXISTS\r\n* OK [UIDVALIDITY 9] v\r\n");
        } else if upper.starts_with("UID SORT RETURN (ALL UPDATE)")
            || upper.starts_with("UID SEARCH RETURN (ALL UPDATE)")
        {
            seen.push(command.clone());
            context = tag.clone();
            opened += 1;
            let all = if opened == 1 { "5,3,7" } else { "4,5,9,7" };
            p.send(&format!("* ESEARCH (TAG \"{tag}\") UID ALL {all}\r\n"));
        } else if upper == "IDLE" {
            p.send("+ idling\r\n");
            idles += 1;
            match (script, idles) {
                (Script::Order, 1) => {
                    // Another context's update first: not this list's.
                    p.send("* ESEARCH (TAG \"zz9\") UID ADDTO (1 100)\r\n");
                    p.send(&format!(
                        "* 4 EXISTS\r\n* ESEARCH (TAG \"{context}\") UID ADDTO (2 9)\r\n"
                    ));
                }
                (Script::Order, 2) => p.send(&format!(
                    "* ESEARCH (TAG \"{context}\") UID REMOVEFROM (0 3)\r\n"
                )),
                // A place past the end: the order is asked for again.
                (Script::Order, 3) => p.send(&format!(
                    "* ESEARCH (TAG \"{context}\") UID ADDTO (99 4)\r\n"
                )),
                (Script::Search, 1) => p.send(&format!(
                    "* ESEARCH (TAG \"{context}\") UID ADDTO (0 12)\r\n"
                )),
                _ => {}
            }
            match p.line() {
                Some(done) => {
                    seen.push(done.trim_end().to_owned());
                    p.ok(&tag);
                }
                None => break,
            }
            continue;
        } else if upper.starts_with("CANCELUPDATE") {
            seen.push(command.clone());
        } else if upper == "LOGOUT" {
            p.send(&format!("* BYE bye\r\n{tag} OK done\r\n"));
            break;
        } else {
            panic!("Unexpected IMAP command: {command}");
        }
        p.ok(&tag);
    }
    seen
}

/// RFC 5267: a sorted list and a search kept current by the server's
/// ADDTO and REMOVEFROM while its connection waits in IDLE; ended with
/// CANCELUPDATE; told unsupported where the server can't.
#[test]
fn servers_keep_orders_and_searches_current() -> Result<()> {
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let server = crate::sys::thread::spawn(move || {
        let mut seen = Vec::new();
        for script in [Script::Order, Script::Without, Script::Search] {
            let Some(mut p) = Peer::accept(&listener, &acceptor) else {
                break;
            };
            seen.push(live_connection(&mut p, script));
        }
        seen
    });
    let (b, mut a, path) = backend(&cert)?;
    a.incoming_port = port;
    let b = Arc::new(b);
    let inbox = Mailbox::from(Folder::Inbox);
    let wait = |rx: &mpsc::Receiver<LiveEvent>| {
        rx.recv_timeout(Duration::from_secs(10))
            .expect("the live list told")
    };
    let order = |event: LiveEvent| match event {
        LiveEvent::Order(o) => {
            assert_eq!(o.prefix, format!("{}:INBOX:9:", a.id));
            assert_eq!(o.remote, "INBOX");
            o.uids
        }
        other => panic!("not an order: {other:?}"),
    };
    // The server's order, kept current.
    let (tx, rx) = mpsc::channel();
    b.keep_live(
        &a,
        inbox.clone(),
        LiveQuery::Order {
            by: SortBy::Sender,
            descending: false,
        },
        move |e| drop(tx.send(e)),
    );
    assert_eq!(order(wait(&rx)), [5, 3, 7]);
    assert_eq!(order(wait(&rx)), [5, 9, 3, 7]);
    assert_eq!(order(wait(&rx)), [5, 9, 7]);
    assert_eq!(order(wait(&rx)), [4, 5, 9, 7]);
    assert!(b.keeps_live());
    // A server without CONTEXT: said so, once the next list is asked.
    let (tx, rx) = mpsc::channel();
    let search = LiveQuery::Search {
        query: "from:boss".into(),
        filter: None,
    };
    b.keep_live(&a, inbox.clone(), search.clone(), move |e| drop(tx.send(e)));
    assert_eq!(wait(&rx), LiveEvent::Unsupported);
    // A search kept current: told its matches changed.
    b.stop_live();
    let (tx, rx) = mpsc::channel();
    b.keep_live(&a, inbox.clone(), search, move |e| drop(tx.send(e)));
    assert_eq!(wait(&rx), LiveEvent::Matches);
    // Virtual mailboxes have no server context.
    let (tx, rx) = mpsc::channel();
    b.keep_live(
        &a,
        Mailbox::from(Folder::All),
        LiveQuery::Order {
            by: SortBy::Size,
            descending: true,
        },
        move |e| drop(tx.send(e)),
    );
    assert_eq!(wait(&rx), LiveEvent::Unsupported);
    b.stop_live();
    assert!(!b.keeps_live());
    let seen = server.join().unwrap();
    let ordered = &seen[0];
    let sort = "UID SORT RETURN (ALL UPDATE) (DISPLAYFROM REVERSE DATE) US-ASCII ALL";
    assert_eq!(ordered[0], sort);
    // The lost context was cancelled before the order was asked again.
    let cancelled = ordered
        .iter()
        .position(|c| c.starts_with("CANCELUPDATE \""))
        .expect("cancelled");
    assert_eq!(ordered[cancelled + 1], sort, "{ordered:?}");
    assert!(
        seen[1].is_empty(),
        "nothing asked without CONTEXT: {:?}",
        seen[1]
    );
    assert!(
        seen[2][0].starts_with("UID SEARCH RETURN (ALL UPDATE) "),
        "{:?}",
        seen[2]
    );
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}
