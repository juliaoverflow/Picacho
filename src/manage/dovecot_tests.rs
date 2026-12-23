//! Opt-in comparison with Dovecot and Python's independent protocol clients.
use super::*;
use sha2::{Digest, Sha256};
/// A SHA-256 digest in lowercase hex.
fn sha256_hex(data: impl AsRef<[u8]>) -> String {
    Sha256::digest(data)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
use std::{
    io::{BufRead, BufReader, Write},
    process::{Child, Command, Stdio},
};

struct Server(Child);
impl Drop for Server {
    fn drop(&mut self) {
        // Closing stdin lets the fixture clean up its workers and temporary mail.
        self.0.stdin.take();
        let _ = self.0.wait();
    }
}
fn observe(config: &serde_json::Value) -> Result<serde_json::Value> {
    let mut child = Command::new("python3")
        .args(["scripts/local-mail-server.py", "inspect"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    child
        .stdin
        .take()
        .unwrap()
        .write_all(serde_json::to_string(config)?.as_bytes())?;
    let result = child.wait_with_output()?;
    ensure!(
        result.status.success(),
        "Independent protocol client failed"
    );
    Ok(serde_json::from_slice(&result.stdout)?)
}
/// The local server, offering only `capability` where that isn't empty.
fn start(capability: &str) -> Result<(Server, serde_json::Value)> {
    let child = Command::new("python3")
        .arg("scripts/local-mail-server.py")
        .env("PICACHO_FIXTURE_CAPABILITY", capability)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let mut server = Server(child);
    let mut line = String::new();
    BufReader::new(server.0.stdout.take().unwrap()).read_line(&mut line)?;
    Ok((server, serde_json::from_str(&line)?))
}
#[test]
#[ignore = "requires local Dovecot 2.4, Python 3, OpenSSL and loopback sockets"]
fn dovecot_matches_independent_imap_and_pop_clients() -> Result<()> {
    let (_server, config) = start("")?;
    let cert = crate::sys::fs::read(
        config["certificate"]
            .as_str()
            .context("Missing test certificate")?,
    )?;
    let (b, mut a, path) = protocol_tests::backend(&cert)?;
    a.incoming_port = config["imap"].as_u64().unwrap() as u16;
    let mails = b.sync(&a, Folder::Inbox, 300)?;
    assert_eq!(mails.len(), 3);
    let reference = observe(&config)?;
    for mail in &mails {
        let expected = reference["imap"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["uid"] == mail.uid)
            .unwrap();
        let read = b.read(&a, mail)?;
        assert!(read.body.unwrap().contains(".dot"));
        let raw = b.store.raw(&mail.id)?.unwrap();
        assert_eq!(sha256_hex(&raw), expected["sha256"].as_str().unwrap());
    }
    b.change_many(&a, &mails[..1], Change::Read(true))?;
    b.change_many(&a, &mails[..1], Change::Star(true))?;
    let flags = observe(&config)?;
    let updated = flags["imap"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["uid"] == mails[0].uid)
        .unwrap();
    assert!(updated["flags"].as_str().unwrap().contains("\\Seen"));
    assert!(updated["flags"].as_str().unwrap().contains("\\Flagged"));

    let mut pop = a.clone();
    pop.id = uuid::Uuid::new_v4().to_string();
    pop.provider = Provider::Pop3;
    pop.incoming_port = config["pop3"].as_u64().unwrap() as u16;
    let downloaded = b.sync(&pop, Folder::Inbox, 300)?;
    assert_eq!(downloaded.len(), 3);
    for mail in &downloaded {
        let expected = flags["pop"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| mail.id.ends_with(r["uid"].as_str().unwrap()))
            .unwrap();
        assert_eq!(
            sha256_hex(b.store.raw(&mail.id)?.unwrap()),
            expected["sha256"].as_str().unwrap()
        );
    }
    b.change_many(&pop, &downloaded[..1], Change::Move(Folder::Archive))?;
    assert_eq!(b.sync(&pop, Folder::Inbox, 300)?.len(), 2);
    assert_eq!(b.store.messages(&pop.id, Folder::Archive, 300)?.len(), 1);
    b.change_many(&a, &mails[..1], Change::Move(Folder::Archive))?;
    assert_eq!(b.sync(&a, Folder::Inbox, 300)?.len(), 2);
    assert_eq!(b.sync(&a, Folder::Archive, 300)?.len(), 1);
    assert_eq!(observe(&config)?["imap"].as_array().unwrap().len(), 2);
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// What Picacho does without extensions, on a real server offering bare
/// IMAP4rev1: nothing another app marked deleted is removed by renaming a
/// folder or by drafts, an edited draft has one copy, and what another app
/// did to older mail shows. With all of them, drafts and labels too.
#[test]
#[ignore = "requires local Dovecot 2.4, Python 3, OpenSSL and loopback sockets"]
fn dovecot_matches_without_its_extensions() -> Result<()> {
    for capability in ["IMAP4rev1", ""] {
        let (_server, config) = start(capability)?;
        let cert = crate::sys::fs::read(config["certificate"].as_str().context("certificate")?)?;
        let account = |a: &mut Account| a.incoming_port = config["imap"].as_u64().unwrap() as u16;
        let (b, mut a, path) = protocol_tests::backend(&cert)?;
        account(&mut a);
        // Another app on the same mailbox.
        let (other, mut o, other_path) = protocol_tests::backend(&cert)?;
        account(&mut o);
        let run = |folder: &str, commands: &[&str]| {
            other.with_imap(&o, |c| {
                c.select(folder)?;
                for command in commands {
                    c.session.run_command_and_check_ok(command)?;
                }
                Ok(())
            })
        };
        let bare = !capability.is_empty();
        b.with_imap(&a, |c| {
            let ext = c.extensions()?;
            assert_eq!(
                (ext.uidplus, ext.unselect, ext.condstore),
                (!bare, !bare, !bare)
            );
            Ok(())
        })?;

        // Older mail read, starred and labelled elsewhere.
        assert_eq!(b.sync(&a, Folder::Inbox, 300)?.len(), 3);
        run(
            "INBOX",
            &[
                "UID STORE 1 +FLAGS (\\Seen)",
                "UID STORE 2 +FLAGS (\\Flagged Work)",
            ],
        )?;
        b.sync(&a, Folder::Inbox, 1)?;
        let mail = b.store.messages(&a.id, Folder::Inbox, 300)?;
        let mail = |uid: u32| mail.iter().find(|m| m.uid == uid).unwrap();
        assert!(!mail(1).unread && mail(2).unread && mail(3).unread);
        assert!(mail(2).starred && !mail(1).starred);
        assert_eq!(mail(2).labels(), ["Work"]);
        b.change(&a, mail(3), Change::Label("Home".into(), true))?;

        // A folder left (as renaming it does) keeps what is marked deleted.
        run("INBOX", &["UID COPY 1:3 Archive"])?;
        run("Archive", &["UID STORE 1 +FLAGS (\\Deleted)"])?;
        b.with_imap(&a, |c| {
            assert_eq!(c.select("Archive")?.exists, 3);
            c.leave("Archive")?;
            assert_eq!(c.select("Archive")?.exists, 3);
            Ok(())
        })?;

        // An edited draft, with another app's message marked deleted.
        run("INBOX", &["CREATE Drafts", "UID COPY 1 Drafts"])?;
        run("Drafts", &["UID STORE 1 +FLAGS (\\Deleted)"])?;
        // The folder is new: listed with the next connection.
        b.disconnect(&a.id);
        let mut d = Draft {
            id: "mine".into(),
            account: a.id.clone(),
            to: "bo@example.com".into(),
            subject: "Plans".into(),
            ..Draft::default()
        };
        for body in ["First", "Second", "Third"] {
            d.body = body.into();
            b.store.save_draft(&d)?;
            b.sync_drafts(&a)?;
            b.sync_drafts(&a)?;
            d = b.store.draft("mine")?.unwrap();
        }
        assert_eq!(b.store.drafts(&a.id)?.len(), 1);
        let count = |criteria: &str| {
            b.with_imap(&a, |c| {
                c.select("Drafts")?;
                Ok(c.uid_search(criteria)?.len())
            })
        };
        assert_eq!(count("UNDELETED")?, 1);
        assert_eq!(count("DELETED")?, if bare { 3 } else { 1 });
        // Restored by the other app: the earlier copies go, it stays.
        run("Drafts", &["UID STORE 1 -FLAGS (\\Deleted)"])?;
        b.sync_drafts(&a)?;
        assert_eq!((count("ALL")?, count("DELETED")?), (2, 0));

        // A watch, stopped while it waits.
        let b = Arc::new(b);
        b.watch_inbox(&a, |_| {});
        crate::sys::thread::sleep(std::time::Duration::from_millis(500));
        b.stop_watching(&a.id);
        b.disconnect(&a.id);
        other.disconnect(&o.id);
        crate::sys::fs::remove_dir_all(path)?;
        crate::sys::fs::remove_dir_all(other_path)?;
    }
    Ok(())
}
