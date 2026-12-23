// An Exchange account whose server has ActiveSync and no EWS, against the
// loopback fake (`sync/ews/activesync/tests.rs`), signing in with NTLMv2.
use super::*;
use crate::sync::ews::tests::{Fake, serve};

#[test]
fn an_exchange_server_without_ews_is_reached_through_activesync() -> Result<()> {
    let mut fake = Fake::new("secret");
    fake.ews_off = true;
    fake.eas.policy = Some("P1".into());
    let projects = fake.folder("Projects", "f-inbox");
    let budget = fake.add("Budget", "f-inbox", 5);
    let agenda = fake.add("Agenda", "f-inbox", 10);
    fake.add("Plan", &projects, 20);
    let (server, fake) = serve(fake);
    let (b, mut a, path) = super::ews_tests::setup(server.port)?;
    assert!(!a.activesync());

    // Setting up: EWS isn't there, ActiveSync is, and the account keeps it.
    let secret = Secret {
        password: "secret".into(),
        ..Default::default()
    };
    b.check_ews(&mut a, &secret)?;
    assert!(a.activesync(), "{}", a.ews_url);
    a.validate()?;
    b.store.save_account(&a)?;

    let inbox = b.sync(&a, Folder::Inbox, 50)?;
    assert_eq!(
        inbox.iter().map(|m| m.subject.as_str()).collect::<Vec<_>>(),
        ["Budget", "Agenda"]
    );
    assert_eq!(
        (
            inbox[0].unread,
            inbox[0].sender.as_str(),
            inbox[0].from.as_str()
        ),
        (true, "Bo Berg", "bo@example.se")
    );
    assert_eq!(inbox[0].snippet, "About Budget.");
    assert_eq!(
        b.store
            .folders(&a.id)
            .iter()
            .map(|f| f.name.as_str())
            .collect::<Vec<_>>(),
        ["Inbox/Projects"]
    );
    assert_eq!(
        b.sync(&a, Mailbox::Remote("Inbox/Projects".into()), 50)?
            .len(),
        1
    );

    // Read, flagged and categorized at the server; pins stay here.
    b.change_many(&a, &inbox[..1], Change::Read(true))?;
    b.change_many(&a, &inbox[..1], Change::Star(true))?;
    let now = b.store.message(&inbox[0].id)?.unwrap();
    b.change_many(&a, &[now], Change::Label("Finance".into(), true))?;
    {
        let f = fake.lock().unwrap();
        let m = f.item(&budget).unwrap();
        assert!(m.read && m.flagged);
        assert_eq!(m.categories, ["Finance"]);
    }
    let now = b.store.message(&inbox[0].id)?.unwrap();
    assert!(!now.unread && now.starred && now.labels() == ["Finance"]);

    // Changed and deleted elsewhere.
    {
        let mut f = fake.lock().unwrap();
        f.items.iter_mut().find(|i| i.id == agenda).unwrap().read = true;
    }
    b.sync(&a, Folder::Inbox, 50)?;
    let agenda_row = activesync::row_id(&a, "f-inbox", &agenda);
    assert!(!b.store.message(&agenda_row)?.unwrap().unread);

    // Opened, from its MIME.
    let row = b.store.message(&agenda_row)?.unwrap();
    assert_eq!(
        b.read(&a, &row)?.body.as_deref().map(str::trim),
        Some("About Agenda.")
    );

    // Moved: the row takes its new id, with its source; undo finds it.
    let before = b.store.message(&inbox[0].id)?.unwrap();
    let source = b"From: a@corp.example\r\nSubject: Budget\r\n\r\nThe numbers.\r\n".to_vec();
    b.store.save_raw(&before.id, &source)?;
    b.change_many(
        &a,
        std::slice::from_ref(&before),
        Change::MoveTo("Inbox/Projects".into()),
    )?;
    assert!(b.store.message(&before.id)?.is_none());
    let moved = b
        .store
        .summaries(&a.id, Mailbox::Remote("Inbox/Projects".into()))?;
    let budget_now = moved.iter().find(|m| m.subject == "Budget").unwrap();
    assert!(budget_now.starred);
    assert_eq!(b.store.raw(&budget_now.id)?.as_deref(), Some(&source[..]));
    let undo = vec![Moved {
        before: before.clone(),
        change: Change::MoveTo("Inbox/Projects".into()),
        pinned_here: false,
    }];
    assert_eq!(b.undo_move(&a, &undo)?, 1);
    assert!(
        fake.lock()
            .unwrap()
            .items
            .iter()
            .any(|i| i.subject == "Budget" && i.folder == "f-inbox")
    );

    // Sent, Bcc and all, the copy kept by the server.
    let d = Draft {
        id: "d1".into(),
        account: a.id.clone(),
        to: "ana@example.org".into(),
        bcc: "cy@example.net".into(),
        subject: "Hi".into(),
        body: "Hello".into(),
        ..Default::default()
    };
    b.send(&a, &d)?;
    let sent = String::from_utf8_lossy(&fake.lock().unwrap().sent[0].0).into_owned();
    assert!(sent.contains("Bcc: cy@example.net") && sent.contains("Subject: Hi"));

    // Folders made, renamed and removed; Deleted Items emptied.
    b.create_remote_folder(&a, None, "Receipts")?;
    assert!(b.store.folders(&a.id).iter().any(|f| f.name == "Receipts"));
    let change = b.rename_remote_folder(&a, "Inbox/Projects", "Work")?;
    assert!(
        change
            .moved
            .contains(&("Inbox/Projects".into(), "Inbox/Work".into()))
    );
    b.delete_remote_folder(&a, "Receipts")?;
    assert!(!b.store.folders(&a.id).iter().any(|f| f.name == "Receipts"));
    let row = b.store.message(&agenda_row)?.unwrap();
    b.change_many(&a, &[row], Change::Move(Folder::Trash))?;
    assert!(
        fake.lock()
            .unwrap()
            .items
            .iter()
            .any(|i| i.subject == "Agenda" && i.folder == "f-trash")
    );
    b.sync(&a, Folder::Trash, 50)?;
    assert!(b.empty_mailbox(&a, Folder::Trash)? >= 1);
    assert!(
        !fake
            .lock()
            .unwrap()
            .items
            .iter()
            .any(|i| i.folder == "f-trash")
    );

    // New mail is heard of: Ping, and what polling compares.
    fake.lock().unwrap().eas.news = 1;
    let stop = std::sync::atomic::AtomicBool::new(false);
    assert!(b.eas_ping(&a, &stop)?);
    assert!(!b.eas_ping(&a, &stop)?);
    let before = b.eas_signature(&a)?;
    fake.lock().unwrap().add("Fresh", "f-inbox", 0);
    assert_ne!(b.eas_signature(&a)?, before);

    // What only EWS does says so.
    assert!(!Backend::may_filter(&a));
    assert!(b.ews_shared_mailboxes(&a).is_err());

    // One device, its policy accepted once.
    {
        let f = fake.lock().unwrap();
        assert_eq!(f.eas.devices.len(), 1);
        assert_eq!(f.eas.acknowledged, ["1"]);
    }
    drop(b);
    let _ = crate::sys::fs::remove_file(path);
    Ok(())
}

#[test]
fn an_exchange_account_with_ews_keeps_ews() -> Result<()> {
    let fake = Fake::new("secret");
    let (server, fake) = serve(fake);
    let (b, mut a, path) = super::ews_tests::setup(server.port)?;
    let secret = Secret {
        password: "secret".into(),
        ..Default::default()
    };
    b.check_ews(&mut a, &secret)?;
    assert!(!a.activesync());
    assert!(fake.lock().unwrap().eas.commands.is_empty());
    // A wrong password isn't taken for a server without EWS.
    let wrong = Secret {
        password: "wrong".into(),
        ..Default::default()
    };
    let mut other = a.clone();
    assert!(b.check_ews(&mut other, &wrong).is_err());
    assert!(!other.activesync());
    drop(b);
    let _ = crate::sys::fs::remove_file(path);
    Ok(())
}
