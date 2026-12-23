//! OBJECTID+ (`sync::imap_objectid`) against a server without RFC 8474's
//! OBJECTID.
use super::extension_tests::Peer;
use super::protocol_tests::{backend, tls_fixture};
use super::*;
use std::net::TcpListener;

/// Whose the inbox is, as the server says it.
type Whose = Arc<Mutex<Option<&'static str>>>;
/// Its certificate, its port and the commands it heard.
type Served = (Vec<u8>, u16, Arc<Mutex<Vec<String>>>);

fn serve(own: Whose) -> Result<Served> {
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let heard: Arc<Mutex<Vec<String>>> = Arc::default();
    let seen = heard.clone();
    crate::sys::thread::spawn(move || {
        while let Some(mut p) = Peer::accept(&listener, &acceptor) {
            let mut shared = false;
            while let Some((tag, command, _)) = p.command() {
                let upper = command.to_ascii_uppercase();
                seen.lock().unwrap().push(command.clone());
                let own = *own.lock().unwrap();
                let account = if shared { "u2" } else { own.unwrap_or("u1") };
                if upper == "CAPABILITY" {
                    p.send("* CAPABILITY IMAP4rev1 OBJECTID+ LIST-STATUS UIDPLUS\r\n");
                } else if upper == "STATUS INBOX (OBJECTID)" {
                    if own.is_none() {
                        p.send(&format!("{tag} BAD unknown status item\r\n"));
                        continue;
                    }
                    p.send("* ENABLED OBJECTID+\r\n");
                    p.send(&format!(
                        "* STATUS INBOX (OBJECTID (MAILBOXID F0 ACCOUNTID {account}))\r\n"
                    ));
                } else if upper.starts_with("LIST") {
                    for (name, id, whose) in
                        [("INBOX", "F0", own.unwrap_or("u1")), ("Team", "F0", "u2")]
                    {
                        let ids = match own {
                            Some(_) => format!(" OBJECTID (MAILBOXID {id} ACCOUNTID {whose})"),
                            None => String::new(),
                        };
                        p.send(&format!("* LIST () \"/\" {name}\r\n* STATUS {name} (UIDVALIDITY 42 UIDNEXT 8 MESSAGES 1{ids})\r\n"));
                    }
                } else if upper.starts_with("SELECT") {
                    shared = upper.contains("TEAM");
                    let account = if shared { "u2" } else { own.unwrap_or("u1") };
                    p.send(
                        "* 1 EXISTS\r\n* OK [UIDVALIDITY 42] stable\r\n* OK [UIDNEXT 8] next\r\n",
                    );
                    if own.is_some() {
                        p.send(&format!(
                            "* OK [OBJECTID (MAILBOXID F0 ACCOUNTID {account})] ids\r\n"
                        ));
                    }
                } else if upper.starts_with("UID SEARCH") {
                    p.send("* SEARCH 7\r\n");
                } else if upper.starts_with("UID FETCH") {
                    let header = "From: ana@example.com\r\nSubject: Hi OBJECTID (EMAILID M9)\r\nMessage-ID: <a@x>\r\n\r\n";
                    let ids = match own {
                        Some(_) => " OBJECTID (EMAILID M1 THREADID T1)",
                        None => "",
                    };
                    p.send(&format!(
                        "* 1 FETCH (UID 7 FLAGS () RFC822.SIZE 100 INTERNALDATE \"01-Dec-2026 10:00:00 +0000\"{ids} BODY[HEADER.FIELDS (FROM SUBJECT MESSAGE-ID)] {{{}}}\r\n{header})\r\n",
                        header.len()
                    ));
                } else if upper == "LOGOUT" {
                    p.send(&format!("* BYE\r\n{tag} OK done\r\n"));
                    break;
                }
                p.ok(&tag);
            }
        }
    });
    Ok((cert, port, heard))
}

#[test]
fn ids_are_read_and_kept_apart_by_account() -> Result<()> {
    let own: Whose = Arc::new(Mutex::new(Some("u1")));
    let (cert, port, heard) = serve(own.clone())?;
    let (b, mut a, path) = backend(&cert)?;
    a.incoming_port = port;
    b.store.save_account(&a)?;
    let inbox = b.sync(&a, Folder::Inbox, 50)?;
    let team = b.sync(&a, Mailbox::Remote("Team".into()), 50)?;
    assert_eq!(&*inbox[0].subject, "Hi OBJECTID (EMAILID M9)");
    let ids = |m: &Mail| (m.email_id().to_owned(), m.thread_id().to_owned());
    assert_eq!(ids(&inbox[0]), ("M1".into(), "oid:T1".into()));
    // The same id in someone else's folder is another message.
    assert_eq!(ids(&team[0]).0, "");
    let kept = |name: &str| {
        b.store
            .mailbox_state(&a.id, name)
            .unwrap()
            .unwrap()
            .mailbox_id
    };
    assert_eq!((kept("INBOX"), kept("Team")), ("F0".into(), "u2-F0".into()));
    let heard = heard.lock().unwrap().join("\n");
    assert!(
        heard.contains(" OBJECTID BODY.PEEK") && heard.contains("MESSAGES OBJECTID)"),
        "{heard}"
    );
    assert!(!heard.contains("EMAILID"), "{heard}");

    // The account's ids start over: none of the old ones are kept.
    *own.lock().unwrap() = Some("u9");
    b.disconnect(&a.id);
    b.store.ids_belong_to(&a.id, "u9")?;
    let row = b.store.message(&inbox[0].id)?.unwrap();
    assert_eq!(row.email_id(), "");
    assert_eq!(kept("INBOX"), "");
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

#[test]
fn a_server_that_refuses_is_read_without_ids() -> Result<()> {
    let (cert, port, heard) = serve(Arc::default())?;
    let (b, mut a, path) = backend(&cert)?;
    a.incoming_port = port;
    b.store.save_account(&a)?;
    let inbox = b.sync(&a, Folder::Inbox, 50)?;
    assert_eq!(inbox[0].email_id(), "");
    b.disconnect(&a.id);
    let heard = heard.lock().unwrap();
    assert_eq!(heard.iter().filter(|c| c.contains("OBJECTID")).count(), 1);
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}
