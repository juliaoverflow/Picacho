//! Attachments taken out of mail whose service makes the copy anew
//! (Microsoft Graph), or may not add it (Gmail), against the loopback
//! fakes: the original is there until a copy that holds everything is.
use super::super::{gmail_tests, graph_tests};
use super::*;
use crate::sync::gmail::tests as fake_gmail;
use crate::sync::graph::tests as fake_graph;

/// `headers`, then text, `more` parts and a PDF named agenda.pdf.
fn message(headers: &str, more: &str) -> Vec<u8> {
    format!(
        "From: Bo Berg <bo@example.se>\r\nTo: qa@example.com\r\nSubject: Agenda\r\nDate: Mon, 02 Mar 2026 10:00:00 +0000\r\nMessage-ID: <agenda@example.se>\r\n{headers}MIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=b\r\n\r\n--b\r\nContent-Type: text/plain; charset=utf-8\r\n\r\nSee the agenda.\r\n{more}--b\r\nContent-Type: application/pdf; name=\"agenda.pdf\"\r\nContent-Disposition: attachment; filename=\"agenda.pdf\"\r\nContent-Transfer-Encoding: base64\r\n\r\nJVBERi0xLjQ=\r\n--b--\r\n"
    )
    .into_bytes()
}
const NOTES: &str = "--b\r\nContent-Type: text/csv; name=\"notes.csv\"\r\nContent-Disposition: attachment; filename=\"notes.csv\"\r\n\r\n1,2\r\n";
const MEETING: &str = "--b\r\nContent-Type: text/calendar; method=REQUEST; charset=utf-8\r\n\r\nBEGIN:VCALENDAR\r\nMETHOD:REQUEST\r\nBEGIN:VEVENT\r\nUID:m1\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";

fn agenda(m: &Mail) -> Vec<Attachment> {
    let found = m.attachments().iter().find(|x| x.name == "agenda.pdf");
    vec![found.unwrap().clone()]
}

/// An Outlook account through Graph with one message in its Inbox, listed
/// and downloaded, in the categories Work.
struct Outlook {
    b: Backend,
    a: Account,
    path: PathBuf,
    fake: Arc<Mutex<fake_graph::Fake>>,
    _server: crate::sync::rest::test_server::Server,
    id: String,
    m: Mail,
}
impl Outlook {
    fn new(raw: &[u8], drops_files: bool) -> Result<Self> {
        let mut fake = fake_graph::Fake::new();
        fake.drops_files = drops_files;
        let id = fake.add("Agenda", "inbox", 5);
        let there = fake.messages.last_mut().unwrap();
        there.raw = raw.to_vec();
        there.categories = vec!["Work".into()];
        let (server, fake) = fake_graph::serve(fake);
        let (b, a, path) = graph_tests::setup(server.port)?;
        let m = b.sync(&a, Folder::Inbox, 50)?.remove(0);
        let m = b.read(&a, &m)?;
        Ok(Self {
            b,
            a,
            path,
            fake,
            _server: server,
            id,
            m,
        })
    }
    fn delete(&self) -> Result<Detached> {
        self.b
            .delete_attachments(&self.a, &self.m, &agenda(&self.m))
    }
    /// The original is where it was as it was, and nothing beside it.
    fn untouched(&self, raw: &[u8]) {
        let fake = self.fake.lock().unwrap();
        assert_eq!(fake.messages.len(), 1);
        assert_eq!(fake.messages[0].id, self.id);
        assert_eq!(fake.messages[0].folder, "f-inbox");
        assert_eq!(fake.messages[0].raw, raw);
        let kept = self.b.store.raw(&self.m.id).unwrap();
        assert_eq!(kept.as_deref(), Some(raw));
    }
}
impl Drop for Outlook {
    fn drop(&mut self) {
        let _ = crate::sys::fs::remove_dir_all(&self.path);
    }
}

/// What Graph keeps of a message made from its parts is all of this one:
/// the copy takes its place with its categories, and the original goes to
/// Deleted Items, not for good.
#[test]
fn graph_keeps_the_original_in_deleted_items() -> Result<()> {
    let raw = message("", NOTES);
    let o = Outlook::new(&raw, false)?;
    let done = o.delete()?;
    let fake = o.fake.lock().unwrap();
    let original = fake.message(&o.id).expect("not deleted for good");
    assert_eq!((original.folder.as_str(), &original.raw), ("f-trash", &raw));
    let copy = fake.messages.iter().find(|m| m.id != o.id).unwrap();
    assert_eq!(copy.folder, "f-inbox");
    assert_eq!(copy.categories, ["Work"]);
    assert_eq!(done.id, Some(graph::row_id(&o.a, &copy.id)));
    let text = String::from_utf8_lossy(&copy.raw);
    assert!(text.contains("notes.csv") && text.contains("Deleted: agenda.pdf"));
    assert!(!text.contains("JVBERi0"));
    Ok(())
}

/// A message Graph would lose something of is refused before anything is
/// added: an invitation without a name, header fields it isn't given, a
/// text beside the HTML.
#[test]
fn graph_refuses_what_it_wouldnt_keep() -> Result<()> {
    let html = "--b\r\nContent-Type: text/html; charset=utf-8\r\n\r\n<p>See the agenda.</p>\r\n";
    for raw in [
        message("", MEETING),
        message("References: <first@example.se>\r\n", ""),
        message("List-Id: <team.example.se>\r\n", ""),
        message("", html),
    ] {
        let o = Outlook::new(&raw, false)?;
        assert!(o.delete().is_err(), "{}", String::from_utf8_lossy(&raw));
        o.untouched(&raw);
        assert_eq!(o.fake.lock().unwrap().next, 2, "nothing added");
    }
    Ok(())
}

/// A copy that came out without a file is taken away again, and the
/// original stays.
#[test]
fn graph_copies_are_read_back() -> Result<()> {
    let raw = message("", NOTES);
    let o = Outlook::new(&raw, true)?;
    assert!(o.delete().is_err());
    o.untouched(&raw);
    Ok(())
}

/// A Gmail account through its API with one message, labelled Work.
fn gmail_with(raw: &[u8], keeps_one: bool, adds: Option<usize>) -> Result<Gmail> {
    let mut fake = fake_gmail::Fake::new();
    fake.labels.push(("Label_1".into(), "Work".into(), false));
    let id = fake.add("Agenda", &["INBOX", "Label_1"], 5);
    fake.messages.last_mut().unwrap().raw = raw.to_vec();
    fake.keeps_one = keeps_one;
    fake.adds = adds;
    let (server, fake) = fake_gmail::serve(fake);
    let (b, a, path) = gmail_tests::setup(server.port)?;
    let m = b.sync(&a, Folder::Inbox, 50)?.remove(0);
    let m = b.read(&a, &m)?;
    Ok(Gmail {
        b,
        a,
        path,
        fake,
        _server: server,
        id,
        m,
    })
}
struct Gmail {
    b: Backend,
    a: Account,
    path: PathBuf,
    fake: Arc<Mutex<fake_gmail::Fake>>,
    _server: crate::sync::rest::test_server::Server,
    id: String,
    m: Mail,
}
impl Drop for Gmail {
    fn drop(&mut self) {
        let _ = crate::sys::fs::remove_dir_all(&self.path);
    }
}

/// Gmail answering with the original instead of adding the copy: refused,
/// and the original is never away, also where adding fails after.
#[test]
fn gmail_never_loses_the_original_it_keeps() -> Result<()> {
    let raw = message("References: <first@example.se>\r\n", NOTES);
    for adds in [None, Some(0)] {
        let g = gmail_with(&raw, true, adds)?;
        let done = g.b.delete_attachments(&g.a, &g.m, &agenda(&g.m));
        assert!(done.is_err());
        let fake = g.fake.lock().unwrap();
        assert_eq!(fake.messages.len(), 1);
        assert_eq!(fake.messages[0].id, g.id);
        assert_eq!(fake.messages[0].raw, raw);
        assert!(fake.messages[0].labels.contains(&"INBOX".to_owned()));
        assert_eq!(g.b.store.raw(&g.m.id)?.as_deref(), Some(&raw[..]));
    }
    Ok(())
}

/// Where Gmail adds the copy, the original goes to its Trash.
#[test]
fn gmail_keeps_the_original_in_trash() -> Result<()> {
    let raw = message("References: <first@example.se>\r\n", MEETING);
    let g = gmail_with(&raw, false, None)?;
    let done = g.b.delete_attachments(&g.a, &g.m, &agenda(&g.m))?;
    assert_eq!(done.names, ["agenda.pdf"]);
    let fake = g.fake.lock().unwrap();
    let original = fake.message(&g.id).expect("not deleted for good");
    assert!(original.labels.contains(&"TRASH".to_owned()));
    let copy = fake.messages.iter().find(|m| m.id != g.id).unwrap();
    assert!(copy.labels.contains(&"INBOX".to_owned()));
    assert!(copy.labels.contains(&"Label_1".to_owned()));
    assert!(String::from_utf8_lossy(&copy.raw).contains("BEGIN:VCALENDAR"));
    Ok(())
}

/// Tuta takes one text and what is an attachment; the notes on files
/// removed are given to it as those.
#[test]
fn tuta_is_given_only_what_it_keeps() -> Result<()> {
    let mut a = Account::new(Provider::Tuta);
    a.id = "tuta".into();
    let html = "--b\r\nContent-Type: text/html\r\n\r\n<p>Hi</p>\r\n";
    let note = "--b\r\nContent-Type: text/x-moz-deleted; name=\"Deleted: a.pdf\"\r\nContent-Disposition: inline; filename=\"Deleted: a.pdf\"\r\n\r\nContent-Disposition: inline;\r\n";
    let list = "List-Id: <team.example.se>\r\n";
    let raw = message(list, &format!("{MEETING}{note}"));
    kept_whole(&a, &raw)?;
    assert!(kept_whole(&a, &message(list, html)).is_err());
    let sent = String::from_utf8(for_service(&a, raw.clone())?)?;
    assert_eq!(
        sent,
        String::from_utf8(raw.clone())?.replacen(
            "inline; filename=\"Deleted",
            "attachment; filename=\"Deleted",
            1
        )
    );
    // As Tuta's importer reads it: the text alone is the body.
    let read = safe_email_bridge::smtp::parse::parse_message(sent.as_bytes(), true)?;
    assert_eq!(read.plain_body.trim(), "See the agenda.");
    assert!(read.rich_body.is_empty());
    assert_eq!(read.attachments.len(), 3);
    // And what was refused: the plain text would be gone.
    let both = message(list, html);
    let read = safe_email_bridge::smtp::parse::parse_message(&both, true)?;
    assert!(!read.rich_body.contains("agenda"));
    // Nothing is made of another account's.
    a.provider = Provider::Imap;
    kept_whole(&a, &both)?;
    assert_eq!(for_service(&a, raw.clone())?, raw);
    Ok(())
}

/// Mail moved to an account whose service makes it anew leaves its
/// original in Trash.
#[test]
fn mail_moved_to_graph_leaves_its_original_in_trash() -> Result<()> {
    let o = Outlook::new(&message("", ""), false)?;
    let mut from = Account::new(Provider::Pop3);
    from.id = "pop".into();
    from.email = "bo@example.com".into();
    let raw = message("References: <first@example.se>\r\n", MEETING);
    let id = "pop:pop:1";
    let m = parse_message(&raw, &from, id, Folder::Inbox, "INBOX", 0)?;
    o.b.store.save_messages(std::slice::from_ref(&m))?;
    o.b.store.save_raw(id, &raw)?;
    let moved =
        o.b.move_to_account(&from, &[m], &o.a, &Folder::Archive.into())?;
    assert_eq!(moved.done, 1);
    assert_eq!(o.b.store.message(id)?.unwrap().folder, Folder::Trash);
    assert_eq!(o.b.store.raw(id)?.as_deref(), Some(&raw[..]));
    // Nor is a whole account's mail taken out for such copies.
    let imap = Account::new(Provider::Imap);
    let folders = vec![super::super::mail_move::SourceFolder {
        remote: "INBOX".into(),
        path: vec!["INBOX".into()],
        standard: Some(Folder::Inbox),
        catch_all: false,
        tag: false,
    }];
    let refused = o.b.start_mail_move(&imap, &o.a, folders, true, false);
    assert!(refused.is_err());
    Ok(())
}
