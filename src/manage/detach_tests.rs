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
) -> Result<(Vec<u8>, u16, Seen, crate::sys::thread::JoinHandle<()>)> {
    server_that(capabilities, Appends::Says(appended))
}

/// What a server says of where an APPEND went.
#[derive(Clone, Copy, PartialEq)]
enum Appends {
    /// APPENDUID with this UID.
    Says(u32),
    /// Nothing, and a search finds the copy as UID 60.
    Finds,
    /// `Finds`, but what's there is another message.
    FindsAnother,
    /// Nothing, nor does a search find any.
    Loses,
}

fn server_that(
    capabilities: &'static str,
    appends: Appends,
) -> Result<(Vec<u8>, u16, Seen, crate::sys::thread::JoinHandle<()>)> {
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let seen: Seen = Arc::default();
    let log = seen.clone();
    let handle = crate::sys::thread::spawn(move || {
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
                    // "8:*" names the last message at least.
                    let found = match appends {
                        Appends::Finds | Appends::FindsAnother if upper.contains(":*") => "60",
                        _ => "7",
                    };
                    p.send(&format!("* SEARCH {found}\r\n"));
                } else if upper.starts_with("UID FETCH 60 ") {
                    let copy = match appends {
                        Appends::FindsAnother => RAW.to_vec(),
                        _ => log
                            .lock()
                            .unwrap()
                            .iter()
                            .rev()
                            .find_map(|(_, l)| l.first().cloned())
                            .unwrap(),
                    };
                    p.send(&format!("* 2 FETCH (UID 60 BODY[] {{{}}}\r\n", copy.len()));
                    p.send_bytes(&copy);
                    p.send(")\r\n");
                } else if upper.starts_with("LIST") {
                    p.send("* LIST () \"/\" INBOX\r\n* LIST (\\Trash) \"/\" \"[Gmail]/Trash\"\r\n");
                } else if upper.starts_with("APPEND") || upper.starts_with("UID REPLACE") {
                    assert_eq!(literals.len(), 1, "{command}");
                    if let Appends::Says(uid) = appends {
                        p.send(&format!("{tag} OK [APPENDUID 77 {uid}] Saved\r\n"));
                        continue;
                    }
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
    crate::sys::fs::remove_dir_all(path)?;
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
    crate::sys::fs::remove_dir_all(path)?;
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
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// A server that doesn't say where the copy went: the original goes only
/// once the copy is found and is what was sent.
#[test]
fn imap_copies_that_arent_found_keep_the_original() -> Result<()> {
    for appends in [Appends::Finds, Appends::FindsAnother, Appends::Loses] {
        let (cert, port, seen, handle) =
            server_that("* CAPABILITY IMAP4rev1 UIDPLUS\r\n", appends)?;
        let (b, mut a, path) = backend(&cert)?;
        a.incoming_port = port;
        let old = format!("{}:INBOX:77:7", a.id);
        let m = cached(&b, &a, &old, 7)?;
        let done = b.delete_attachments(&a, &m, &[]);
        b.disconnect(&a.id);
        handle.join().unwrap();
        let found = appends == Appends::Finds;
        assert_eq!(done.is_ok(), found, "{done:?}");
        let erased = commands(&seen).iter().any(|c| c.contains("\\Deleted"));
        assert_eq!(erased, found);
        assert_eq!(b.store.raw(&old)?.is_none(), found);
        drop(b);
        crate::sys::fs::remove_dir_all(path)?;
    }
    Ok(())
}

/// Gmail over IMAP answering with the original's UID kept it instead of
/// the copy: refused, the original never moved or deleted.
#[test]
fn gmail_imap_never_moves_the_original_it_keeps() -> Result<()> {
    let (cert, port, seen, handle) =
        server("* CAPABILITY IMAP4rev1 UIDPLUS MOVE X-GM-EXT-1\r\n", 7)?;
    let (b, mut a, path) = backend(&cert)?;
    a.incoming_port = port;
    let old = format!("{}:INBOX:77:7", a.id);
    let m = cached(&b, &a, &old, 7)?;
    assert!(b.delete_attachments(&a, &m, &[]).is_err());
    b.disconnect(&a.id);
    handle.join().unwrap();
    let all = commands(&seen);
    assert!(
        !all.iter()
            .any(|c| c.contains("MOVE ") || c.contains("EXPUNGE") || c.contains("\\Deleted")),
        "{all:?}"
    );
    assert_eq!(b.store.raw(&old)?.as_deref(), Some(RAW));
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// A POP3 account's mail lives here: detaching saves the attachment into
/// the folder chosen, then rewrites the saved source in place (same id),
/// its note saying where the file went. A folder that isn't there saves
/// nothing and removes nothing.
#[test]
fn pop3_detach_saves_then_rewrites_here() -> Result<()> {
    let dir = crate::sys::temp_dir().join(format!("picacho-detach-{}", uuid::Uuid::new_v4()));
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
    crate::sys::fs::create_dir_all(&out)?;
    let done = b.detach_attachments(
        &a,
        &m,
        std::slice::from_ref(&photo),
        &DetachTo::Folder(out.clone()),
    )?;
    assert_eq!(done.id.as_deref(), Some(id));
    assert_eq!(done.saved, [out.join("photo.png")]);
    let saved = crate::sys::fs::read(out.join("photo.png"))?;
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
    crate::sys::fs::remove_dir_all(dir)?;
    Ok(())
}

/// Where the saved files are put afterwards (Android's document picked,
/// copied from staging) is asked before anything is taken out: a failure
/// there removes nothing, and the note names the place it answers.
#[test]
fn detach_publishes_before_removing() -> Result<()> {
    let dir = crate::sys::temp_dir().join(format!("picacho-detach-{}", uuid::Uuid::new_v4()));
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
        &DetachTo::File(ChosenFile::now(staged.clone())),
        &mut |_| anyhow::bail!("the document couldn't be written"),
    );
    assert!(failed.is_err());
    assert_eq!(b.store.raw(id)?.as_deref(), Some(RAW));

    // An answer that doesn't name each file is refused too.
    let short = b.detach_attachments_then(
        &a,
        &m,
        std::slice::from_ref(&photo),
        &DetachTo::File(ChosenFile::now(staged.clone())),
        &mut |_| Ok(Vec::new()),
    );
    assert!(short.is_err());
    assert_eq!(b.store.raw(id)?.as_deref(), Some(RAW));

    let mut published = Vec::new();
    let done = b.detach_attachments_then(
        &a,
        &m,
        std::slice::from_ref(&photo),
        &DetachTo::File(ChosenFile::now(staged.clone())),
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
    crate::sys::fs::remove_dir_all(dir)?;
    Ok(())
}

/// Encrypted mail is refused before anything is downloaded or sent: its
/// attachments are inside the encryption. Drafts are refused too.
#[test]
fn encrypted_mail_and_drafts_are_refused() -> Result<()> {
    let dir = crate::sys::temp_dir().join(format!("picacho-detach-{}", uuid::Uuid::new_v4()));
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
    crate::sys::fs::remove_dir_all(dir)?;
    Ok(())
}

/// Tuta's mail goes through Tuta's own import, not "isn't available": with
/// no session to ask, nothing is taken out here either.
#[test]
fn tuta_mail_is_rewritten_through_tuta() -> Result<()> {
    let dir = crate::sys::temp_dir().join(format!("picacho-detach-{}", uuid::Uuid::new_v4()));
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
    crate::sys::fs::remove_dir_all(dir)?;
    Ok(())
}

/// Files inside one language of a multilingual message (RFC 8255) are
/// inside a message of their own there: "all" leaves them out, and asking
/// for one says why.
#[test]
fn files_inside_a_language_version_are_left_out() -> Result<()> {
    let pop = Pop::new();
    let version = |language: &str| {
        format!(
            "--m\r\nContent-Language: {language}\r\nContent-Type: message/rfc822\r\n\r\nSubject: {language}\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=i\r\n\r\n--i\r\nContent-Type: text/plain\r\n\r\nHi\r\n--i\r\nContent-Type: text/csv; name={language}.csv\r\n\r\n1,2\r\n--i--\r\n"
        )
    };
    let multilingual = format!(
        "Content-Type: multipart/multilingual; boundary=m\r\n\r\n--m\r\nContent-Type: text/plain\r\n\r\nPreface\r\n{}{}--m--",
        version("en"),
        version("es")
    );
    let raw = mixed(&[
        &multilingual,
        "Content-Type: text/csv; name=all.csv\r\n\r\n3,4",
    ]);
    let m = pop.put("pop:pop:1", &raw);
    let names: Vec<_> = m.attachments().iter().map(|x| x.name.as_str()).collect();
    assert_eq!(names.len(), 2, "{names:?}");
    assert_eq!(names[1], "all.csv");
    let refused = pop.delete(&m, &names[..1]).unwrap_err();
    assert_eq!(
        refused.to_string(),
        t!("manage-detach-inside-a-language-version")
    );
    let done = pop.b.delete_attachments(&pop.a, &m, &[])?;
    assert_eq!(done.names, ["all.csv"]);
    let left = pop.listed("pop:pop:1");
    assert_eq!(left.attachments().len(), 1);
    assert!(pop.b.delete_attachments(&pop.a, &left, &[]).is_err());
    Ok(())
}

/// A POP3 account in a folder of its own, removed when dropped.
pub(super) struct Pop {
    pub(super) b: Backend,
    pub(super) a: Account,
    pub(super) dir: std::path::PathBuf,
}
impl Pop {
    pub(super) fn new() -> Self {
        let dir = crate::sys::temp_dir().join(format!("picacho-detach-{}", uuid::Uuid::new_v4()));
        let store = crate::manage::store::Store::open(&dir.join("db")).unwrap();
        crate::sys::fs::create_dir_all(dir.join("out")).unwrap();
        let mut a = Account::new(Provider::Pop3);
        a.id = "pop".into();
        Self {
            b: Backend::new(Arc::new(store)),
            a,
            dir,
        }
    }
    pub(super) fn put(&self, id: &str, raw: &[u8]) -> Mail {
        let m = parse_message(raw, &self.a, id, Folder::Inbox, "INBOX", 0).unwrap();
        self.b
            .store
            .save_messages(std::slice::from_ref(&m))
            .unwrap();
        self.b.store.save_raw(id, raw).unwrap();
        m
    }
    pub(super) fn raw(&self, id: &str) -> Vec<u8> {
        self.b.store.raw(id).unwrap().unwrap()
    }
    pub(super) fn listed(&self, id: &str) -> Mail {
        self.b.store.message(id).unwrap().unwrap()
    }
    fn delete(&self, m: &Mail, names: &[&str]) -> Result<detach::Detached> {
        self.b.delete_attachments(&self.a, m, &named(m, names))
    }
    fn detach(&self, m: &Mail, names: &[&str]) -> Result<detach::Detached> {
        let to = DetachTo::Folder(self.dir.join("out"));
        self.b.detach_attachments(&self.a, m, &named(m, names), &to)
    }
    /// The bytes of each file `m` lists, with its name.
    pub(super) fn files(&self, m: &Mail) -> Vec<(String, Vec<u8>)> {
        let of = |x: &Attachment| self.b.attachment(&self.a, m, x.part).unwrap();
        m.attachments()
            .iter()
            .map(|x| (x.name.clone(), of(x)))
            .collect()
    }
}
impl Drop for Pop {
    fn drop(&mut self) {
        let _ = crate::sys::fs::remove_dir_all(&self.dir);
    }
}
/// The attachments of `m` with these names: its first with each.
fn named(m: &Mail, names: &[&str]) -> Vec<Attachment> {
    let of = |name: &&str| m.attachments().iter().find(|x| x.name == **name);
    names.iter().map(|n| of(n).unwrap().clone()).collect()
}
fn mixed(parts: &[&str]) -> Vec<u8> {
    let mut out = "From: ana@example.org\r\nSubject: Files\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=b\r\n\r\n".to_owned();
    for part in parts {
        out.push_str(&format!("--b\r\n{part}\r\n"));
    }
    (out + "--b--\r\n").into_bytes()
}
const CAT: &str = "begin 644 cat.txt\r\n#0V%T\r\n`\r\nend\r\n";

/// Two files detached from one listing, the second after the message was
/// rewritten without the first: each file saved is the one listed, and
/// what goes is what was saved.
#[test]
fn a_file_is_detached_from_the_message_as_it_is_now() -> Result<()> {
    let pop = Pop::new();
    let text = format!("Content-Type: text/plain\r\n\r\nHello\r\n\r\n{CAT}\r\nBye");
    let raw = mixed(&[
        &text,
        "Content-Type: application/pdf; name=x.pdf\r\n\r\n%PDF-real",
    ]);
    let m = pop.put("pop:pop:1", &raw);
    pop.detach(&m, &["cat.txt"])?;
    let done = pop.detach(&m, &["x.pdf"])?;
    assert_eq!(crate::sys::fs::read(&done.saved[0])?, b"%PDF-real");
    let left = pop.listed("pop:pop:1");
    assert!(left.attachments().is_empty());
    assert!(left.body.as_deref().unwrap().contains("Bye"));
    Ok(())
}

/// The same file removed twice, from one listing: the second time it's
/// gone, and another of its name, size and type isn't taken for it.
#[test]
fn a_file_of_the_same_name_is_never_taken_for_another() -> Result<()> {
    let file = |bytes: &str| format!("Content-Type: application/pdf; name=a.pdf\r\n\r\n{bytes}");
    let dog = "begin 644 cat.txt\r\n#1&]G\r\n`\r\nend\r\n";
    let text = format!("Content-Type: text/plain\r\n\r\n{CAT}\r\n{dog}\r\nBye");
    for (raw, name, second) in [
        (
            mixed(&[
                "Content-Type: text/plain\r\n\r\nHi",
                &file("one"),
                &file("two"),
            ]),
            "a.pdf",
            &b"two"[..],
        ),
        (mixed(&[&text]), "cat.txt", b"Dog"),
    ] {
        for detach in [false, true] {
            let pop = Pop::new();
            let m = pop.put("pop:pop:1", &raw);
            let remove = |m: &Mail| {
                if detach {
                    pop.detach(m, &[name])
                } else {
                    pop.delete(m, &[name])
                }
            };
            remove(&m)?;
            let after = pop.raw("pop:pop:1");
            assert!(remove(&m).is_err());
            assert_eq!(pop.raw("pop:pop:1"), after);
            let left = pop.files(&pop.listed("pop:pop:1"));
            assert_eq!(left, [(name.to_owned(), second.to_vec())]);
        }
    }
    Ok(())
}

/// Where an attachment was saved is forgotten once its message is
/// rewritten: its number is another file's then.
#[test]
fn a_saved_file_isnt_opened_for_another() -> Result<()> {
    let pop = Pop::new();
    let text = format!("Content-Type: text/plain\r\n\r\n{CAT}");
    let part = |name: &str| format!("Content-Type: text/plain; name={name}\r\n\r\n{name}");
    let raw = mixed(&[&text, &part("one.txt"), &part("two.txt"), &part("six.txt")]);
    let m = pop.put("pop:pop:1", &raw);
    let saved = pop.dir.join("saved");
    for x in m.attachments() {
        let written = pop.b.attachment_to(&pop.a, &m, x.part, &saved)?;
        let own = pop.dir.join(format!("saved-{}", x.name));
        crate::sys::fs::rename(&saved, &own)?;
        pop.b.note_saved_attachment(&m, x.part, &own, &written);
        pop.b.attachment_file(&pop.a, &m, x.part, &x.name)?;
    }
    pop.delete(&m, &["cat.txt"])?;
    let left = pop.listed("pop:pop:1");
    assert_eq!(left.attachments().len(), 3);
    for x in left.attachments() {
        let opened = pop.b.attachment_file(&pop.a, &left, x.part, &x.name)?;
        assert_eq!(crate::sys::fs::read(opened)?, x.name.as_bytes());
    }
    Ok(())
}

/// Two removals at once, from one listing: one after the other, each
/// either done whole or refused.
#[test]
fn removals_of_one_message_wait_for_each_other() -> Result<()> {
    let pop = Pop::new();
    let part = |n: usize| format!("Content-Type: text/plain; name=f{n}.txt\r\n\r\nfile {n}");
    let parts: Vec<String> = (0..8).map(part).collect();
    let raw = mixed(&parts.iter().map(String::as_str).collect::<Vec<_>>());
    let m = pop.put("pop:pop:1", &raw);
    let gone: Vec<usize> = crate::sys::thread::scope(|s| {
        let pop = &pop;
        let m = &m;
        let run = |n: usize| s.spawn(move || pop.delete(m, &[&format!("f{n}.txt")]).map(|_| n));
        let all: Vec<_> = (0..6).map(run).collect();
        all.into_iter()
            .filter_map(|t| t.join().unwrap().ok())
            .collect()
    });
    assert!(!gone.is_empty());
    let left = pop.files(&pop.listed("pop:pop:1"));
    let expected: Vec<_> = (0..8)
        .filter(|n| !gone.contains(n))
        .map(|n| (format!("f{n}.txt"), format!("file {n}").into_bytes()))
        .collect();
    assert_eq!(left, expected);
    Ok(())
}

/// A file with line feeds of its own beside the one removed stays as it is.
#[test]
fn other_files_keep_their_line_endings() -> Result<()> {
    for encoding in ["binary", "8bit"] {
        let pop = Pop::new();
        let own = format!(
            "Content-Type: application/octet-stream; name=b.bin\r\nContent-Transfer-Encoding: {encoding}\r\n\r\na\nb\n\nc"
        );
        let raw = mixed(&[
            &own,
            "Content-Type: application/pdf; name=x.pdf\r\n\r\n%PDF",
        ]);
        let m = pop.put("pop:pop:1", &raw);
        pop.delete(&m, &["x.pdf"])?;
        let left = pop.files(&pop.listed("pop:pop:1"));
        assert_eq!(left, [("b.bin".to_owned(), b"a\nb\n\nc".to_vec())]);
    }
    Ok(())
}

/// A file taken out of a text signed in the clear: the signature, which
/// can't match any more, goes too, and that's said.
#[test]
fn a_cleartext_signature_goes_with_what_it_covered() -> Result<()> {
    let pop = Pop::new();
    let text = format!(
        "Content-Type: text/plain\r\n\r\nBefore\r\n-----BEGIN PGP SIGNED MESSAGE-----\r\nHash: SHA512\r\n\r\nHello\r\n- - dashed\r\n\r\n{CAT}\r\nBye\r\n-----BEGIN PGP SIGNATURE-----\r\n\r\nabcd\r\n-----END PGP SIGNATURE-----\r\nAfter"
    );
    let m = pop.put("pop:pop:1", &mixed(&[&text]));
    let done = pop.delete(&m, &["cat.txt"])?;
    assert!(done.unsigned);
    let left = pop.listed("pop:pop:1");
    assert!(left.attachments().is_empty());
    let body = left.body.as_deref().unwrap();
    assert!(!body.contains("PGP"), "{body}");
    let lines: Vec<&str> = body.lines().filter(|l| !l.is_empty()).collect();
    assert_eq!(lines, ["Before", "Hello", "- dashed", "Bye", "After"]);
    Ok(())
}

/// Two files of one name detached to the same new file, chosen before
/// either was there: the second never takes the first's place.
#[test]
fn a_detached_file_is_never_written_over() -> Result<()> {
    let pop = Pop::new();
    let mail = |text: &str| {
        mixed(&[
            "Content-Type: text/plain\r\n\r\nHi",
            &format!("Content-Type: application/pdf; name=invoice.pdf\r\n\r\n{text}"),
        ])
    };
    let one = pop.put("pop:pop:1", &mail("first"));
    let two = pop.put("pop:pop:2", &mail("second"));
    let to = DetachTo::File(ChosenFile::now(pop.dir.join("invoice.pdf")));
    pop.b.detach_attachments(&pop.a, &one, &[], &to)?;
    assert!(pop.b.detach_attachments(&pop.a, &two, &[], &to).is_err());
    assert_eq!(crate::sys::fs::read(pop.dir.join("invoice.pdf"))?, b"first");
    assert_eq!(pop.raw("pop:pop:2"), mail("second"));
    Ok(())
}

/// Files of one name detached into one folder at once, each from its own
/// message: every one is there.
#[test]
fn files_detached_together_each_get_a_name() -> Result<()> {
    const AT_ONCE: usize = 8;
    let pop = Pop::new();
    for round in 0..12 {
        let out = pop.dir.join(format!("out{round}"));
        crate::sys::fs::create_dir_all(&out)?;
        let mails: Vec<Mail> = (0..AT_ONCE)
            .map(|n| {
                let file = format!(
                    "Content-Type: application/pdf; name=invoice.pdf\r\n\r\nfile {round} {n}"
                );
                pop.put(&format!("pop:pop:{round}-{n}"), &mixed(&[&file]))
            })
            .collect();
        let to = DetachTo::Folder(out.clone());
        let start = std::sync::Barrier::new(AT_ONCE);
        crate::sys::thread::scope(|s| {
            for m in &mails {
                s.spawn(|| {
                    start.wait();
                    pop.b.detach_attachments(&pop.a, m, &[], &to).unwrap();
                });
            }
        });
        let mut saved: Vec<String> = crate::sys::fs::read_dir(&out)?
            .map(|f| crate::sys::fs::read_to_string(f.unwrap().path()).unwrap())
            .collect();
        saved.sort();
        let wanted: Vec<String> = (0..AT_ONCE).map(|n| format!("file {round} {n}")).collect();
        assert_eq!(saved, wanted);
    }
    Ok(())
}

/// A link left where a file would go isn't written through.
#[cfg(unix)]
#[test]
fn a_detached_file_isnt_written_through_a_link() -> Result<()> {
    let pop = Pop::new();
    let raw = mixed(&["Content-Type: application/pdf; name=a.pdf\r\n\r\nfile"]);
    let m = pop.put("pop:pop:1", &raw);
    let elsewhere = pop.dir.join("elsewhere");
    std::os::unix::fs::symlink(&elsewhere, pop.dir.join("out/a.pdf"))?;
    let done = pop.detach(&m, &["a.pdf"])?;
    assert!(!elsewhere.exists());
    assert_eq!(done.saved, [pop.dir.join("out/a (2).pdf")]);
    Ok(())
}

/// "All" of a message listed by its parts is what that listing named: a
/// file it didn't know of (in the text) isn't taken with them.
#[test]
fn a_file_not_listed_isnt_removed_with_all() -> Result<()> {
    let pop = Pop::new();
    let text = format!("Content-Type: text/plain\r\n\r\nHello\r\n\r\n{CAT}\r\nBye");
    let raw = mixed(&[
        &text,
        "Content-Type: application/pdf; name=x.pdf\r\n\r\n%PDF",
    ]);
    let m = pop.put("pop:pop:1", &raw);
    let mut listed = m.clone();
    let mut pdf = m.attachments()[1].clone();
    pdf.part = 10_000;
    pdf.section = "2".into();
    listed.set_attachments(vec![pdf.clone()]);
    for picked in [&[][..], &[pdf]] {
        assert!(pop.b.delete_attachments(&pop.a, &listed, picked).is_err());
        assert_eq!(pop.raw("pop:pop:1"), raw);
    }
    Ok(())
}

/// The resource fork of a Mac file isn't saved with it: it isn't taken out
/// after either, unless it's deleted.
#[test]
fn a_file_with_a_resource_fork_isnt_detached() -> Result<()> {
    use crate::sync::mime::mac::tests::{apple_header, hqx_file};
    let base64 = |b: &[u8]| {
        use base64::Engine as _;
        base64::engine::general_purpose::STANDARD.encode(b)
    };
    let double = |entries: &[(u32, &[u8])]| {
        format!(
            "Content-Type: multipart/appledouble; boundary=mac\r\n\r\n--mac\r\nContent-Type: application/applefile\r\nContent-Transfer-Encoding: base64\r\n\r\n{}\r\n--mac\r\nContent-Type: application/pdf; name=a.pdf\r\n\r\n%PDF\r\n--mac--",
            base64(&apple_header(entries))
        )
    };
    let info = [0u8; 32];
    for (part, name, whole) in [
        (double(&[(9, &info), (2, b"icons")]), "a.pdf", false),
        (double(&[(9, &info), (2, b"")]), "a.pdf", true),
        (
            format!(
                "Content-Type: application/mac-binhex40; name=\"a.hqx\"\r\n\r\n{}",
                String::from_utf8(hqx_file(b"a.txt", b"TEXT", b"text"))?
            ),
            "a.txt",
            true,
        ),
    ] {
        let pop = Pop::new();
        let raw = mixed(&[&part]);
        let m = pop.put("pop:pop:1", &raw);
        assert_eq!(pop.detach(&m, &[name]).is_ok(), whole, "{part}");
        if !whole {
            assert_eq!(pop.raw("pop:pop:1"), raw);
            assert_eq!(crate::sys::fs::read_dir(pop.dir.join("out"))?.count(), 0);
            pop.delete(&m, &[name])?;
        }
    }
    Ok(())
}
