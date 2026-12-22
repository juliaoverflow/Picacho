//! Delete and Detach Attachment (`detach.rs`) against fixture IMAP servers
//! over loopback TLS, and on mail kept only here (POP3): what is sent, in
//! what order, and what this computer keeps afterwards.
use super::extension_tests::{Peer, command_with_literals};
use super::protocol_tests::{backend, tls_fixture};
use super::*;
use std::net::TcpListener;
use std::sync::{Arc, Mutex};

/// A received message: text, then a PDF and a picture attached.
const RAW: &[u8] = b"From: Ana <ana@example.org>\r\n\
To: qa@example.com\r\n\
Subject: The plan\r\n\
Date: Sat, 24 Oct 2026 10:00:00 +0000\r\n\
Message-ID: <plan@example.org>\r\n\
MIME-Version: 1.0\r\n\
Content-Type: multipart/mixed; boundary=\"b\"\r\n\
\r\n\
--b\r\n\
Content-Type: text/plain; charset=utf-8\r\n\
\r\n\
The plan is attached.\r\n\
--b\r\n\
Content-Type: application/pdf; name=\"plan.pdf\"\r\n\
Content-Disposition: attachment; filename=\"plan.pdf\"\r\n\
Content-Transfer-Encoding: base64\r\n\
\r\n\
JVBERi0xLjQKJcfsj6IKUExBTkRBVEFQTEFOREFUQVBMQU5EQVRBUExBTkRBVEFQTEFO\r\n\
--b\r\n\
Content-Type: image/png; name=\"photo.png\"\r\n\
Content-Disposition: attachment; filename=\"photo.png\"\r\n\
Content-Transfer-Encoding: base64\r\n\
\r\n\
iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGA\r\n\
--b--\r\n";

/// `RAW` cached as message `uid` of the account's INBOX (UIDVALIDITY 77),
/// downloaded, read and starred.
fn cached(b: &Backend, a: &Account, id: &str, uid: u32) -> Result<Mail> {
    let mut m = parse_message(RAW, a, id, Folder::Inbox, "INBOX", uid)?;
    m.unread = false;
    m.starred = true;
    b.store.save_messages(std::slice::from_ref(&m))?;
    b.store.save_raw(&m.id, RAW)?;
    Ok(m)
}

/// What a fixture IMAP server was sent: each command, and each literal.
type Seen = Arc<Mutex<Vec<(String, Vec<Vec<u8>>)>>>;

/// A fixture IMAP server with `capabilities`, holding message 7 of INBOX;
/// an APPEND (or REPLACE) is given `appended` as its new UID.
fn server(
    capabilities: &'static str,
    appended: u32,
) -> Result<(Vec<u8>, u16, Seen, std::thread::JoinHandle<()>)> {
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let seen: Seen = Arc::default();
    let log = seen.clone();
    let handle = std::thread::spawn(move || {
        // One connection: after a failure it closes without LOGOUT.
        if let Some(mut p) = Peer::accept(&listener, &acceptor) {
            while let Some((tag, command, literals)) = command_with_literals(&mut p) {
                let upper = command.to_ascii_uppercase();
                log.lock()
                    .unwrap()
                    .push((command.clone(), literals.clone()));
                if upper == "CAPABILITY" {
                    p.send(capabilities);
                } else if upper.starts_with("SELECT") {
                    p.send("* 1 EXISTS\r\n* OK [UIDVALIDITY 77] stable\r\n* OK [UIDNEXT 8] next\r\n* FLAGS (\\Seen \\Flagged \\Deleted \\Answered)\r\n* OK [PERMANENTFLAGS (\\Seen \\Flagged \\Deleted \\Answered \\*)] ok\r\n");
                } else if upper.starts_with("UID SEARCH") {
                    p.send("* SEARCH 7\r\n");
                } else if upper.starts_with("APPEND") || upper.starts_with("UID REPLACE") {
                    assert_eq!(literals.len(), 1, "{command}");
                    p.send(&format!("{tag} OK [APPENDUID 77 {appended}] Saved\r\n"));
                    continue;
                } else if upper == "LOGOUT" {
                    p.send(&format!("* BYE\r\n{tag} OK done\r\n"));
                    break;
                }
                p.ok(&tag);
            }
        }
    });
    Ok((cert, port, seen, handle))
}

fn commands(seen: &Seen) -> Vec<String> {
    seen.lock()
        .unwrap()
        .iter()
        .map(|(c, _)| c.clone())
        .collect()
}

/// Where UIDPLUS is all there is: the copy without the PDF is appended
/// with the original's marks and date, and only then the original
/// removed, just it (UID EXPUNGE). The copy is listed here at once, under
/// the UID the server gave it, with its source; the original is gone.
#[test]
fn imap_appends_the_copy_then_removes_the_original() -> Result<()> {
    let (cert, port, seen, handle) = server("* CAPABILITY IMAP4rev1 UIDPLUS\r\n", 60)?;
    let (b, mut a, path) = backend(&cert)?;
    a.incoming_port = port;
    let old = format!("{}:INBOX:77:7", a.id);
    let m = cached(&b, &a, &old, 7)?;
    assert_eq!(m.attachments().len(), 2);
    let pdf = m.attachments()[0].clone();
    assert_eq!(pdf.name, "plan.pdf");
    let done = b.delete_attachments(&a, &m, std::slice::from_ref(&pdf))?;
    b.disconnect(&a.id);
    handle.join().unwrap();

    let new = format!("{}:INBOX:77:60", a.id);
    assert_eq!(done.id.as_deref(), Some(new.as_str()));
    assert_eq!(done.names, ["plan.pdf"]);
    assert!(!done.unsigned);
    let all = commands(&seen);
    let append = all
        .iter()
        .position(|c| c.starts_with("APPEND \"INBOX\""))
        .unwrap_or_else(|| panic!("no APPEND: {all:?}"));
    let store = all
        .iter()
        .position(|c| c == "UID STORE 7 +FLAGS.SILENT (\\Deleted)")
        .unwrap_or_else(|| panic!("no STORE: {all:?}"));
    assert!(append < store, "{all:?}");
    assert!(all.iter().any(|c| c == "UID EXPUNGE 7"), "{all:?}");
    assert!(!all.iter().any(|c| c == "EXPUNGE"), "{all:?}");
    // Its marks and the date it was sent, with it.
    let command = &all[append];
    assert!(
        command.contains("\\Seen") && command.contains("\\Flagged"),
        "{command}"
    );
    assert!(!command.contains("\\Answered"), "{command}");
    assert!(
        command.contains("\"24-Oct-2026 10:00:00 +0000\""),
        "{command}"
    );
    let literal = seen.lock().unwrap()[append].1[0].clone();
    let text = String::from_utf8(literal.clone())?;
    assert!(text.contains("text/x-moz-deleted"), "{text}");
    assert!(!text.contains("JVBERi0x"), "{text}");
    assert!(text.contains("iVBORw0KGgo"), "{text}");
    assert!(text.contains("Message-ID: <plan@example.org>"));
    // Every line ends in CRLF, as servers take it.
    assert!(!literal.windows(2).any(|w| w[1] == b'\n' && w[0] != b'\r'));

    // Here: the original gone, the copy listed with its source and marks.
    assert!(b.store.message(&old)?.is_none());
    assert!(b.store.raw(&old)?.is_none());
    let row = b.store.message(&new)?.expect("the copy is listed");
    assert_eq!(row.uid, 60);
    assert!(!row.unread && row.starred);
    assert_eq!(row.date, m.date);
    let names: Vec<&str> = row.attachments().iter().map(|x| x.name.as_str()).collect();
    assert_eq!(names, ["photo.png"]);
    assert_eq!(b.store.raw(&new)?.as_deref(), Some(&literal[..]));
    assert!(done.freed == 0 || (literal.len() as u64) < RAW.len() as u64);
    drop(b);
    std::fs::remove_dir_all(path)?;
    Ok(())
}

/// Where the server has REPLACE (RFC 8508): one command swaps the copy in,
/// and nothing is marked deleted or expunged.
#[test]
fn imap_replace_swaps_the_copy_in_one_step() -> Result<()> {
    let (cert, port, seen, handle) = server("* CAPABILITY IMAP4rev1 UIDPLUS REPLACE\r\n", 61)?;
    let (b, mut a, path) = backend(&cert)?;
    a.incoming_port = port;
    let old = format!("{}:INBOX:77:7", a.id);
    let m = cached(&b, &a, &old, 7)?;
    // Both attachments (none named: all of them).
    let done = b.delete_attachments(&a, &m, &[])?;
    b.disconnect(&a.id);
    handle.join().unwrap();

    assert_eq!(done.names, ["plan.pdf", "photo.png"]);
    let all = commands(&seen);
    let replace = all
        .iter()
        .position(|c| c.starts_with("UID REPLACE 7 \"INBOX\" (\\Seen \\Flagged) \"24-Oct-2026"))
        .unwrap_or_else(|| panic!("no REPLACE: {all:?}"));
    assert!(!all.iter().any(|c| c.starts_with("APPEND")), "{all:?}");
    assert!(!all.iter().any(|c| c.contains("\\Deleted")), "{all:?}");
    assert!(!all.iter().any(|c| c.contains("EXPUNGE")), "{all:?}");
    let literal = seen.lock().unwrap()[replace].1[0].clone();
    let text = String::from_utf8(literal)?;
    assert!(!text.contains("JVBERi0x") && !text.contains("iVBORw0KGgo"));
    let row = b
        .store
        .message(&format!("{}:INBOX:77:61", a.id))?
        .expect("the copy is listed");
    assert!(row.attachments().is_empty());
    assert!(!row.has_attachments);
    assert_eq!(row.body.as_deref(), Some("The plan is attached."));
    assert!(b.store.message(&old)?.is_none());
    drop(b);
    std::fs::remove_dir_all(path)?;
    Ok(())
}

/// A server that answers the APPEND with the original's own UID kept the
/// original rather than the copy: nothing is removed, and this computer
/// keeps the message as it was.
#[test]
fn imap_original_kept_by_the_server_is_never_removed() -> Result<()> {
    let (cert, port, seen, handle) = server("* CAPABILITY IMAP4rev1 UIDPLUS\r\n", 7)?;
    let (b, mut a, path) = backend(&cert)?;
    a.incoming_port = port;
    let old = format!("{}:INBOX:77:7", a.id);
    let m = cached(&b, &a, &old, 7)?;
    let pdf = m.attachments()[0].clone();
    assert!(b.delete_attachments(&a, &m, &[pdf]).is_err());
    b.disconnect(&a.id);
    handle.join().unwrap();
    let all = commands(&seen);
    assert!(all.iter().any(|c| c.starts_with("APPEND")), "{all:?}");
    assert!(!all.iter().any(|c| c.contains("\\Deleted")), "{all:?}");
    assert!(!all.iter().any(|c| c.contains("EXPUNGE")), "{all:?}");
    assert_eq!(b.store.raw(&old)?.as_deref(), Some(RAW));
    assert_eq!(b.store.message(&old)?.unwrap().attachments().len(), 2);
    drop(b);
    std::fs::remove_dir_all(path)?;
    Ok(())
}

/// A POP3 account's mail lives here: detaching saves the attachment into
/// the folder chosen, then rewrites the saved source in place (same id),
/// its note saying where the file went. A folder that isn't there saves
/// nothing and removes nothing.
#[test]
fn pop3_detach_saves_then_rewrites_here() -> Result<()> {
    let dir = std::env::temp_dir().join(format!("picacho-detach-{}", uuid::Uuid::new_v4()));
    let b = Backend::new(Arc::new(crate::manage::store::Store::open(
        &dir.join("db"),
    )?));
    let mut a = Account::new(Provider::Pop3);
    a.id = "pop".into();
    let id = "pop:pop:uidl-1";
    let m = cached(&b, &a, id, 0)?;
    let photo = m.attachments()[1].clone();

    // Nowhere to save: nothing changes.
    let missing = dir.join("missing");
    assert!(
        b.detach_attachments(
            &a,
            &m,
            std::slice::from_ref(&photo),
            &DetachTo::Folder(missing)
        )
        .is_err()
    );
    assert_eq!(b.store.raw(id)?.as_deref(), Some(RAW));

    let out = dir.join("out");
    std::fs::create_dir_all(&out)?;
    let done = b.detach_attachments(
        &a,
        &m,
        std::slice::from_ref(&photo),
        &DetachTo::Folder(out.clone()),
    )?;
    assert_eq!(done.id.as_deref(), Some(id));
    assert_eq!(done.saved, [out.join("photo.png")]);
    let saved = std::fs::read(out.join("photo.png"))?;
    assert!(saved.starts_with(b"\x89PNG"));
    let raw = b.store.raw(id)?.expect("still here");
    let text = String::from_utf8(raw)?;
    assert!(!text.contains("iVBORw0KGgo"));
    assert!(text.contains("AttachmentDetached"));
    assert!(text.contains(&out.join("photo.png").display().to_string()));
    let row = b.store.message(id)?.expect("same row");
    let names: Vec<&str> = row.attachments().iter().map(|x| x.name.as_str()).collect();
    assert_eq!(names, ["plan.pdf"]);
    assert!(row.starred && !row.unread);
    drop(b);
    std::fs::remove_dir_all(dir)?;
    Ok(())
}

/// Where the saved files are put afterwards (Android's document picked,
/// copied from staging) is asked before anything is taken out: a failure
/// there removes nothing, and the note names the place it answers.
#[test]
fn detach_publishes_before_removing() -> Result<()> {
    let dir = std::env::temp_dir().join(format!("picacho-detach-{}", uuid::Uuid::new_v4()));
    let b = Backend::new(Arc::new(crate::manage::store::Store::open(
        &dir.join("db"),
    )?));
    let mut a = Account::new(Provider::Pop3);
    a.id = "pop".into();
    let id = "pop:pop:uidl-1";
    let m = cached(&b, &a, id, 0)?;
    let photo = m.attachments()[1].clone();
    let staged = dir.join("staged.png");

    let failed = b.detach_attachments_then(
        &a,
        &m,
        std::slice::from_ref(&photo),
        &DetachTo::File(staged.clone()),
        &mut |_| anyhow::bail!("the document couldn't be written"),
    );
    assert!(failed.is_err());
    assert_eq!(b.store.raw(id)?.as_deref(), Some(RAW));

    // An answer that doesn't name each file is refused too.
    let short = b.detach_attachments_then(
        &a,
        &m,
        std::slice::from_ref(&photo),
        &DetachTo::File(staged.clone()),
        &mut |_| Ok(Vec::new()),
    );
    assert!(short.is_err());
    assert_eq!(b.store.raw(id)?.as_deref(), Some(RAW));

    let mut published = Vec::new();
    let done = b.detach_attachments_then(
        &a,
        &m,
        std::slice::from_ref(&photo),
        &DetachTo::File(staged.clone()),
        &mut |saved| {
            published = saved.to_vec();
            Ok(vec!["Downloads/photo (1).png".to_owned()])
        },
    )?;
    assert_eq!(published, std::slice::from_ref(&staged));
    assert_eq!(done.saved, [staged]);
    let text = String::from_utf8(b.store.raw(id)?.expect("still here"))?;
    assert!(text.contains("Downloads/photo (1).png"));
    drop(b);
    std::fs::remove_dir_all(dir)?;
    Ok(())
}

/// Encrypted mail is refused before anything is downloaded or sent: its
/// attachments are inside the encryption. Drafts are refused too.
#[test]
fn encrypted_mail_and_drafts_are_refused() -> Result<()> {
    let dir = std::env::temp_dir().join(format!("picacho-detach-{}", uuid::Uuid::new_v4()));
    let b = Backend::new(Arc::new(crate::manage::store::Store::open(
        &dir.join("db"),
    )?));
    let mut a = Account::new(Provider::Pop3);
    a.id = "pop".into();
    let sealed = b"From: a@example.org\r\nSubject: Secret\r\nMIME-Version: 1.0\r\nContent-Type: multipart/encrypted; protocol=\"application/pgp-encrypted\"; boundary=e\r\n\r\n--e\r\nContent-Type: application/pgp-encrypted\r\n\r\nVersion: 1\r\n--e\r\nContent-Type: application/octet-stream; name=\"encrypted.asc\"\r\nContent-Disposition: inline; filename=\"encrypted.asc\"\r\n\r\n-----BEGIN PGP MESSAGE-----\r\nhQEMA\r\n-----END PGP MESSAGE-----\r\n--e--\r\n";
    let id = "pop:pop:sealed";
    let m = parse_message(sealed, &a, id, Folder::Inbox, "INBOX", 0)?;
    assert!(!m.attachments().is_empty());
    b.store.save_messages(std::slice::from_ref(&m))?;
    b.store.save_raw(id, sealed)?;
    assert!(b.attachments_removable(&a, &m).is_some());
    assert!(b.delete_attachments(&a, &m, &[]).is_err());
    assert_eq!(b.store.raw(id)?.as_deref(), Some(&sealed[..]));

    let mut draft = cached(&b, &a, "pop:pop:draft", 0)?;
    draft.folder = Folder::Drafts;
    assert!(b.attachments_removable(&a, &draft).is_some());
    assert!(b.delete_attachments(&a, &draft, &[]).is_err());
    drop(b);
    std::fs::remove_dir_all(dir)?;
    Ok(())
}

/// Tuta's mail goes through Tuta's own import, not "isn't available": with
/// no session to ask, nothing is taken out here either.
#[test]
fn tuta_mail_is_rewritten_through_tuta() -> Result<()> {
    let dir = std::env::temp_dir().join(format!("picacho-detach-{}", uuid::Uuid::new_v4()));
    let mut b = Backend::new(Arc::new(crate::manage::store::Store::open(
        &dir.join("db"),
    )?));
    b.test_secret = Some(Secret::default());
    let mut a = Account::new(Provider::Tuta);
    a.id = "tuta".into();
    let id = "tuta:tuta:L1/E1";
    let m = cached(&b, &a, id, 0)?;
    assert_eq!(b.attachments_removable(&a, &m), None);
    let e = b.delete_attachments(&a, &m, &[]).unwrap_err();
    let said = format!("{e:#}");
    assert!(
        said.contains(t!("sync-tuta-tuta-ended-this-session-sign-in")),
        "{said}"
    );
    assert_eq!(b.store.raw(id)?.as_deref(), Some(RAW));
    assert!(b.store.message(id)?.is_some());
    drop(b);
    std::fs::remove_dir_all(dir)?;
    Ok(())
}

/// Files inside one language of a multilingual message (RFC 8255) are
/// inside a message of their own there: "all" leaves them out, and asking
/// for one says why.
#[test]
fn files_inside_a_language_version_are_left_out() {
    use super::detach::chosen;
    let file = |name: &str, part: usize| Attachment {
        name: name.into(),
        size: 1,
        mime: "application/octet-stream".into(),
        part,
        section: String::new(),
        encoding: String::new(),
    };
    let nested = file("es.pdf", 1 << 20);
    assert!(crate::sync::mime::is_nested(nested.part));
    let mut m = Mail::default();
    m.set_attachments(vec![file("all.csv", 3), nested.clone()]);
    m.set_languages(vec![LanguageVersion {
        tag: "es".into(),
        translation: String::new(),
        shown: true,
    }]);
    let all = chosen(&m, &[]).unwrap();
    let names: Vec<_> = all.iter().map(|x| x.name.as_str()).collect();
    assert_eq!(names, ["all.csv"]);
    let refused = chosen(&m, std::slice::from_ref(&nested)).unwrap_err();
    assert_eq!(
        refused.to_string(),
        t!("manage-detach-inside-a-language-version")
    );
    m.set_attachments(vec![nested]);
    assert!(chosen(&m, &[]).is_err());
}
