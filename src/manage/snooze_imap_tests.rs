use super::*;
use crate::manage::backend::extension_tests::Peer;
use crate::manage::backend::protocol_tests::{backend, tls_fixture};
use std::{net::TcpListener, path::PathBuf};

/// (mailbox, uid, Message-ID, read)
type Row = (String, u32, String, bool);

/// An IMAP server that snoozes mail itself: what it holds and heard.
#[derive(Default)]
struct Fake {
    capability: &'static str,
    /// A mailbox marked `\Snoozed`, made at the first snooze where missing.
    marked: Option<&'static str>,
    /// Refuses to snooze.
    refuses: bool,
    rows: Vec<Row>,
    next: u32,
    heard: Vec<String>,
}

impl Fake {
    fn new(capability: &'static str, marked: Option<&'static str>) -> Self {
        Self {
            capability,
            marked,
            rows: [7, 8]
                .map(|uid| ("INBOX".into(), uid, format!("<m{uid}@x>"), true))
                .to_vec(),
            next: 30,
            ..Self::default()
        }
    }
    fn moved(&mut self, from: &str, to: &str, set: &str) -> String {
        let uids = crate::manage::backend::protocol_tests::expand(set);
        let mut new = Vec::new();
        for r in self
            .rows
            .iter_mut()
            .filter(|r| r.0 == from && uids.contains(&r.1))
        {
            self.next += 1;
            *r = (to.into(), self.next, r.2.clone(), r.3);
            new.push(self.next.to_string());
        }
        format!("* OK [COPYUID 42 {set} {}] moved\r\n", new.join(","))
    }
    /// The server's clock reaches the time: everything snoozed is back.
    fn wakes(&mut self) {
        let marked = self.marked.unwrap();
        for r in self.rows.iter_mut().filter(|r| r.0 == marked) {
            self.next += 1;
            *r = ("INBOX".into(), self.next, r.2.clone(), false);
        }
    }
    fn answer(&mut self, selected: &mut String, command: &str) -> (String, &'static str) {
        let upper = command.to_ascii_uppercase();
        let words: Vec<&str> = command.split(' ').collect();
        let mailbox = |s: &str| s.trim_matches('"').to_owned();
        let mut out = String::new();
        if upper == "CAPABILITY" {
            out = format!(
                "* CAPABILITY IMAP4rev1 UIDPLUS MOVE {}\r\n",
                self.capability
            );
        } else if upper.starts_with("LIST") {
            out.push_str("* LIST () \"/\" INBOX\r\n* LIST () \"/\" Picacho\r\n");
            out.push_str("* LIST () \"/\" \"Picacho/Snoozed\"\r\n");
            if let Some(m) = self.marked {
                out.push_str(&format!("* LIST (\\Snoozed) \"/\" \"{m}\"\r\n"));
            }
        } else if upper.starts_with("SELECT") {
            *selected = mailbox(&command[7..]);
            let n = self.rows.iter().filter(|r| r.0 == *selected).count();
            out = format!("* {n} EXISTS\r\n* OK [UIDVALIDITY 42] stable\r\n");
        } else if upper.starts_with("UID SEARCH") {
            let hits: Vec<String> = self
                .rows
                .iter()
                .filter(|r| r.0 == *selected && command.contains(&r.2))
                .filter(|r| !upper.contains("UNSEEN") || !r.3)
                .map(|r| r.1.to_string())
                .collect();
            out = format!("* SEARCH {}\r\n", hits.join(" "));
        } else if upper.starts_with("UID SNOOZE") {
            self.heard.push(command.to_owned());
            if self.refuses {
                return (out, "NO [CANNOT] not these");
            }
            let to = *self.marked.get_or_insert("Snoozed");
            out = self.moved(selected, to, words[2]);
        } else if upper.starts_with("UID MOVE") {
            self.heard.push(command.to_owned());
            let to = mailbox(&words[3..].join(" "));
            if self.marked == Some(to.as_str()) && self.capability.contains("SNOOZE") {
                return (out, "NO [CANNOT] only SNOOZE puts messages there");
            }
            out = self.moved(selected, &to, words[2]);
        } else if upper.starts_with("UID STORE") {
            let uids = crate::manage::backend::protocol_tests::expand(words[2]);
            for r in self.rows.iter_mut() {
                r.3 &= !(r.0 == *selected && uids.contains(&r.1) && upper.contains("-FLAGS"));
            }
        }
        (out, "OK done")
    }
    fn places(&self) -> Vec<(&str, &str, bool)> {
        let mut out: Vec<_> = self
            .rows
            .iter()
            .map(|r| (r.2.as_str(), r.0.as_str(), r.3))
            .collect();
        out.sort_unstable();
        out
    }
}

struct Fixture {
    b: Backend,
    a: Account,
    path: PathBuf,
    server: Arc<Mutex<Fake>>,
}
impl Drop for Fixture {
    fn drop(&mut self) {
        self.b.disconnect(&self.a.id);
        let _ = crate::sys::fs::remove_dir_all(&self.path);
    }
}

fn start(fake: Fake) -> Result<(Fixture, Vec<Mail>)> {
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let server = Arc::new(Mutex::new(fake));
    let shared = server.clone();
    crate::sys::thread::spawn(move || {
        while let Some(mut p) = Peer::accept(&listener, &acceptor) {
            let mut selected = String::new();
            while let Some((tag, command, _)) = p.command() {
                if command.eq_ignore_ascii_case("LOGOUT") {
                    p.send(&format!("* BYE\r\n{tag} OK done\r\n"));
                    break;
                }
                let (out, end) = shared.lock().unwrap().answer(&mut selected, &command);
                p.send(&format!("{out}{tag} {end}\r\n"));
            }
        }
    });
    let (b, mut a, path) = backend(&cert)?;
    a.incoming_port = port;
    b.store.save_account(&a)?;
    let mails: Vec<Mail> = [7, 8]
        .map(|uid| Mail {
            id: format!("{}:INBOX:42:{uid}", a.id),
            account: a.id.as_str().into(),
            folder: Folder::Inbox,
            remote_folder: "INBOX".into(),
            uid,
            message_id: format!("<m{uid}@x>"),
            ..Mail::default()
        })
        .to_vec();
    b.store.save_messages(&mails)?;
    Ok((Fixture { b, a, path, server }, mails))
}

/// Makes the snoozes kept here due `ago` seconds ago.
fn due(f: &Fixture, ago: i64) -> Result<()> {
    let mut list = f.b.snoozed(&f.a.id);
    for s in &mut list {
        s.until = chrono::Utc::now().timestamp() - ago;
    }
    f.b.store_snoozed(&f.a.id, &list, &[])
}

const SNOOZED: &str = "Snoozed";
/// 2033-05-18 03:33:20 UTC.
const LATER: i64 = 2_000_000_000;

#[test]
fn the_server_snoozes_mail_and_brings_it_back() -> Result<()> {
    // The mailbox is there already, or made by the server.
    for marked in [Some(SNOOZED), None] {
        let (f, mails) = start(Fake::new("SNOOZE", marked))?;
        assert_eq!(f.b.snooze(&f.a, &mails, LATER)?, SNOOZED);
        assert_eq!(
            f.server.lock().unwrap().heard,
            [r#"UID SNOOZE 7,8 "18-May-2033 03:33:20 +0000" -FLAGS (\Seen) "INBOX""#]
        );
        let kept = f.b.snoozed(&f.a.id);
        assert_eq!(kept.len(), 2);
        assert!(kept.iter().all(|s| s.by_server && s.folder == SNOOZED));
        // It shows there before that folder's next check, not in the inbox.
        let there = format!("{}:Snoozed:42:31", f.a.id);
        assert!(f.b.store.message(&there)?.is_some());
        assert!(f.b.store.message(&mails[0].id)?.is_none());

        // Due, but the server hasn't got to it: left to it.
        due(&f, 5)?;
        assert!(f.b.wake_due(&f.a)?.is_empty());
        assert_eq!(f.b.snoozed(&f.a.id).len(), 2);
        // Once it has, they're back, with nothing moved from here.
        f.server.lock().unwrap().wakes();
        assert_eq!(f.b.wake_due(&f.a)?.len(), 2);
        assert!(f.b.snoozed(&f.a.id).is_empty());
        assert_eq!(f.server.lock().unwrap().heard.len(), 1);
    }
    Ok(())
}

#[test]
fn another_time_goes_to_the_server_and_can_be_undone() -> Result<()> {
    let (f, mails) = start(Fake::new("SNOOZE", Some(SNOOZED)))?;
    f.b.snooze(&f.a, &mails[..1], LATER)?;
    let previous = f.b.snoozed(&f.a.id);
    let there =
        f.b.store
            .message(&format!("{}:Snoozed:42:31", f.a.id))?
            .unwrap();
    f.b.snooze(&f.a, std::slice::from_ref(&there), LATER + 60)?;
    assert_eq!(f.b.snoozed(&f.a.id)[0].until, LATER + 60);
    assert!(
        f.b.store
            .message(&format!("{}:Snoozed:42:32", f.a.id))?
            .is_some()
    );
    let moved = [Moved {
        before: there,
        change: Change::MoveTo(SNOOZED.into()),
        pinned_here: false,
    }];
    f.b.undo_snooze(&f.a, &moved, &["<m7@x>".into()], &previous)?;
    assert_eq!(f.b.snoozed(&f.a.id)[0].until, LATER);
    let heard = f.server.lock().unwrap().heard.clone();
    let times: Vec<&str> = heard
        .iter()
        .filter_map(|h| h.split(" +0000").next())
        .collect();
    assert_eq!(
        times,
        [
            "UID SNOOZE 7 \"18-May-2033 03:33:20",
            "UID SNOOZE 31 \"18-May-2033 03:34:20",
            "UID SNOOZE 32 \"18-May-2033 03:33:20"
        ]
    );
    Ok(())
}

#[test]
fn unsnoozing_is_a_move_and_so_is_mail_the_server_forgot() -> Result<()> {
    let (f, mails) = start(Fake::new("SNOOZE", Some(SNOOZED)))?;
    f.b.snooze(&f.a, &mails, LATER)?;
    let woken = f.b.unsnooze(&f.a, &["<m7@x>".into()])?;
    assert_eq!(woken.len(), 1);
    assert_eq!(
        f.server.lock().unwrap().places(),
        [("<m7@x>", "INBOX", false), ("<m8@x>", SNOOZED, true)]
    );
    // Long past its time.
    due(&f, LATE + 5)?;
    assert_eq!(f.b.wake_due(&f.a)?.len(), 1);
    assert_eq!(
        f.server.lock().unwrap().places(),
        [("<m7@x>", "INBOX", false), ("<m8@x>", "INBOX", false)]
    );
    Ok(())
}

#[test]
fn mail_moved_out_by_hand_is_forgotten() -> Result<()> {
    let (f, mails) = start(Fake::new("SNOOZE", Some(SNOOZED)))?;
    f.b.snooze(&f.a, &mails[..1], LATER)?;
    f.server.lock().unwrap().rows[0].0 = "Picacho".into();
    due(&f, 5)?;
    assert!(f.b.wake_due(&f.a)?.is_empty());
    assert!(f.b.snoozed(&f.a.id).is_empty());
    Ok(())
}

#[test]
fn elsewhere_mail_is_moved_as_before() -> Result<()> {
    for (capability, refuses, marked, folder) in [
        ("IDLE", false, None, "Picacho/Snoozed"),
        ("IDLE", false, Some(SNOOZED), SNOOZED),
        ("SNOOZE", true, None, "Picacho/Snoozed"),
    ] {
        let mut fake = Fake::new(capability, marked);
        fake.refuses = refuses;
        let (f, mails) = start(fake)?;
        assert_eq!(f.b.snooze(&f.a, &mails, LATER)?, folder);
        assert!(f.b.snoozed(&f.a.id).iter().all(|s| !s.by_server));
        due(&f, 5)?;
        assert_eq!(f.b.wake_due(&f.a)?.len(), 2);
        let s = f.server.lock().unwrap();
        assert!(s.places().iter().all(|p| p.1 == "INBOX" && !p.2));
        assert_eq!(s.heard.iter().any(|h| h.starts_with("UID SNOOZE")), refuses);
    }
    Ok(())
}

/// `PICACHO_LIVE_SNOOZE=port,ca.pem cargo test live_imap_snooze --
/// --ignored`: against a server that has SNOOZE (Picacho Server with
/// `imap.snooze` on), at localhost, whose qa@example.com (`fixture-password`)
/// has a read message in the inbox.
#[test]
#[ignore]
fn live_imap_snooze() -> Result<()> {
    let Ok(spec) = std::env::var("PICACHO_LIVE_SNOOZE") else {
        return Ok(());
    };
    let (port, cert) = spec.split_once(',').unwrap();
    let (b, mut a, path) = backend(&crate::sys::fs::read(cert)?)?;
    a.incoming_port = port.parse()?;
    b.store.save_account(&a)?;
    let inbox = b.sync(&a, Folder::Inbox, 50)?;
    let mail = inbox.iter().find(|m| !m.unread).expect("a read message");
    let now = || chrono::Utc::now().timestamp();
    let folder = b.snooze(&a, std::slice::from_ref(mail), now() + 3600)?;
    assert!(b.snoozed(&a.id)[0].by_server);
    // Again where it waits now, for sooner.
    let there = b.sync(&a, Mailbox::Remote(folder.clone()), 50)?;
    let waiting = there
        .iter()
        .find(|m| m.message_id == mail.message_id)
        .expect("in the snoozed folder");
    let until = now() + 3;
    assert_eq!(b.snooze(&a, std::slice::from_ref(waiting), until)?, folder);
    let mut woken = Vec::new();
    for _ in 0..40 {
        crate::sys::thread::sleep(std::time::Duration::from_secs(1));
        if now() >= until {
            woken = b.wake_due(&a)?;
        }
        if !woken.is_empty() {
            break;
        }
    }
    assert_eq!(woken.len(), 1);
    let back = b.sync(&a, Folder::Inbox, 50)?;
    let back = back.iter().find(|m| m.message_id == mail.message_id);
    assert!(back.expect("back in the inbox").unread);
    // And brought back at once.
    let back = back.unwrap();
    b.snooze(&a, std::slice::from_ref(back), now() + 3600)?;
    assert_eq!(
        b.unsnooze(&a, &[mail.message_id.trim().to_owned()])?.len(),
        1
    );
    assert!(b.snoozed(&a.id).is_empty());
    b.disconnect(&a.id);
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}
