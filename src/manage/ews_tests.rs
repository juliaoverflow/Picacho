// An Exchange Server account through Exchange Web Services, against the
// loopback fake (`sync/ews/tests.rs`), signing in with NTLMv2.
use super::*;
use crate::sync::ews::tests::{Fake, serve};

pub(super) fn setup(port: u16) -> Result<(Backend, Account, std::path::PathBuf)> {
    let path = crate::sys::temp_dir().join(format!("picacho-ews-{}", uuid::Uuid::new_v4()));
    let mut b = Backend::new(Arc::new(Store::open(&path)?));
    b.test_secret = Some(Secret {
        password: "secret".into(),
        ..Default::default()
    });
    let mut a = Service::Exchange.account("qa@corp.example").unwrap();
    a.name = "QA".into();
    a.username = "CORP\\qa".into();
    a.incoming_host = "127.0.0.1".into();
    a.incoming_port = port;
    a.smtp_host = "127.0.0.1".into();
    a.validate()?;
    b.store.save_account(&a)?;
    Ok((b, a, path))
}

#[test]
fn exchange_accounts_read_change_and_send_through_ews() -> Result<()> {
    let mut fake = Fake::new("secret");
    let projects = fake.folder("Projects", "f-inbox");
    let budget = fake.add("Budget", "f-inbox", 5);
    let agenda = fake.add("Agenda", "f-inbox", 10);
    fake.add("Plan", &projects, 20);
    let (server, fake) = serve(fake);
    let (b, a, path) = setup(server.port)?;
    assert!(a.ews() && !a.imap() && a.api_sending());

    let inbox = b.sync(&a, Folder::Inbox, 50)?;
    assert_eq!(
        inbox.iter().map(|m| m.subject.as_str()).collect::<Vec<_>>(),
        ["Budget", "Agenda"]
    );
    assert_eq!(
        (inbox[0].unread, inbox[0].sender.as_str()),
        (true, "Bo Berg")
    );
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

    // Read, flagged, categorized, answered.
    b.change_many(&a, &inbox[..1], Change::Read(true))?;
    b.change_many(&a, &inbox[..1], Change::Star(true))?;
    let now = b.store.message(&inbox[0].id)?.unwrap();
    b.change_many(&a, &[now], Change::Label("Finance".into(), true))?;
    let now = b.store.message(&inbox[0].id)?.unwrap();
    b.change_many(&a, &[now], Change::Mark(Mark::Answered))?;
    {
        let f = fake.lock().unwrap();
        let m = f.item(&budget).unwrap();
        assert!(m.read && m.flagged && m.verb == Some(102));
        assert_eq!(m.categories, ["Finance"]);
    }
    let now = b.store.message(&inbox[0].id)?.unwrap();
    assert!(!now.unread && now.starred && now.answered && now.labels() == ["Finance"]);

    // Moved: its row takes the new id, with its downloaded source; undo
    // finds it there.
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
    let budget_now = moved
        .iter()
        .find(|m| m.subject == "Budget")
        .unwrap()
        .clone();
    assert!(budget_now.starred, "kept what it was");
    assert_eq!(
        b.store.raw(&budget_now.id)?.as_deref(),
        Some(&source[..]),
        "its source moved with it"
    );
    assert!(
        fake.lock()
            .unwrap()
            .items
            .iter()
            .any(|i| i.subject == "Budget" && i.folder == projects)
    );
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

    // Changed and deleted elsewhere.
    {
        let mut f = fake.lock().unwrap();
        f.items.iter_mut().find(|i| i.id == agenda).unwrap().read = true;
    }
    b.sync(&a, Folder::Inbox, 50)?;
    assert!(!b.store.message(&ews::row_id(&a, &agenda))?.unwrap().unread);

    // Opened, from its MIME content.
    let row = b.store.message(&ews::row_id(&a, &agenda))?.unwrap();
    assert_eq!(
        b.read(&a, &row)?.body.as_deref().map(str::trim),
        Some("About Agenda.")
    );

    // Sent, Bcc named for Exchange; scheduled mail held by it.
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
    assert!(
        sent.contains("Bcc: cy@example.net") && sent.contains("Subject: Hi"),
        "{sent}"
    );
    let mut held = a.clone();
    held.server_send_later = true;
    let at = chrono::Utc::now().timestamp() + 7200;
    b.store.save_draft(&Draft {
        id: "later".into(),
        account: a.id.clone(),
        to: "ana@example.org".into(),
        subject: "Later".into(),
        body: "x".into(),
        send_at: Some(at),
        ..Default::default()
    })?;
    assert!(b.hand_to_server(&held, "later")?);
    assert_eq!(
        fake.lock().unwrap().sent[1].1.as_deref(),
        Some(crate::sync::ews::ews_time(at).as_str())
    );

    // Drafts both ways.
    b.store.save_draft(&Draft {
        id: "d2".into(),
        account: a.id.clone(),
        to: "ana@example.org".into(),
        subject: "Draft".into(),
        body: "Not yet".into(),
        ..Default::default()
    })?;
    b.sync_drafts(&a)?;
    assert!(
        fake.lock()
            .unwrap()
            .items
            .iter()
            .any(|i| i.folder == "f-drafts" && i.subject == "Draft")
    );
    b.discard_draft("d2")?;
    b.sync_drafts(&a)?;
    assert!(
        !fake
            .lock()
            .unwrap()
            .items
            .iter()
            .any(|i| i.folder == "f-drafts" && i.subject == "Draft")
    );

    // Search, mark all read, folders, empty Deleted Items.
    assert_eq!(
        b.search_server(&a, &Folder::Inbox.into(), "agenda", 10)?
            .total,
        1
    );
    // Nothing Exchange's AQS can be asked, across All Mail: each standard
    // folder is listed, newest first, and narrowed down here.
    fake.lock().unwrap().add("Sent one", "f-sent", 2);
    fake.lock().unwrap().add("New one", "f-inbox", 3);
    let unread = b.search_server(&a, &Folder::All.into(), "is:unread larger:1", 50)?;
    assert!(!unread.mails.is_empty() && unread.mails.iter().all(|m| m.unread));
    assert!(unread.mails.iter().any(|m| m.folder == Folder::Sent));
    assert!(unread.mails.iter().any(|m| m.folder == Folder::Inbox));
    assert!(
        b.search_server(&a, &Folder::All.into(), "is:unread before:2000-01-01", 50)?
            .mails
            .is_empty()
    );
    fake.lock().unwrap().add("Unread", "f-inbox", 1);
    b.mark_all_read(&a, &Folder::Inbox.into())?;
    assert!(
        fake.lock()
            .unwrap()
            .items
            .iter()
            .filter(|i| i.folder == "f-inbox")
            .all(|i| i.read)
    );
    b.create_remote_folder(&a, None, "Receipts")?;
    let change = b.rename_remote_folder(&a, "Inbox/Projects", "Work")?;
    assert!(
        change
            .moved
            .contains(&("Inbox/Projects".into(), "Inbox/Work".into()))
    );
    let row = b.store.message(&ews::row_id(&a, &agenda))?.unwrap();
    b.change_many(&a, &[row], Change::Move(Folder::Trash))?;
    assert!(b.empty_mailbox(&a, Folder::Trash)? >= 1);
    assert!(
        !fake
            .lock()
            .unwrap()
            .items
            .iter()
            .any(|i| i.folder == "f-trash")
    );

    // Imported mail arrives as mail.
    let dir = crate::sys::temp_dir().join(format!("picacho-ews-import-{}", uuid::Uuid::new_v4()));
    crate::sys::fs::create_dir_all(&dir)?;
    let eml = dir.join("old.eml");
    crate::sys::fs::write(
        &eml,
        b"From: x@example.org\r\nSubject: From the archive\r\n\r\nOld.\r\n",
    )?;
    b.import_messages(&a, &Folder::Archive.into(), &[eml], &AtomicBool::new(false))?;
    assert!(
        fake.lock()
            .unwrap()
            .items
            .iter()
            .any(|i| i.subject == "From the archive"
                && i.folder == "f-archive"
                && i.flags & 8 == 0)
    );

    // Inbox rules and Out of Office.
    use crate::sync::sieve::{Act, Field, Filters, Rule, Vacation};
    let wanted = Filters {
        rules: vec![Rule {
            field: Field::From,
            value: "shop".into(),
            act: Act::Folder("Receipts".into()),
            stop: true,
            ..Default::default()
        }],
        vacation: Vacation {
            on: true,
            body: "Away until Monday".into(),
            days: 1,
            ..Default::default()
        },
        include: None,
        raw: None,
        server_reply_off: false,
        mailbox_ids: Default::default(),
    };
    let saved = b.save_filters(&a, &wanted)?;
    assert_eq!(saved.filters.rules, wanted.rules);
    assert!(saved.filters.vacation.on && saved.filters.vacation.body == "Away until Monday");
    b.save_filters(&a, &wanted)?;
    assert_eq!(fake.lock().unwrap().rules.len(), 1, "changed in place");

    // IMAP is never tried.
    assert!(b.with_imap(&a, |_| Ok(())).is_err());
    drop(b);
    let _ = crate::sys::fs::remove_dir_all(dir);
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}

#[test]
fn exchange_calendars_contacts_and_directory_through_ews() -> Result<()> {
    let mut fake = Fake::new("secret");
    fake.items.push(crate::sync::ews::tests::FakeItem {
        id: "cal1".into(),
        folder: "f-cal".into(),
        mime: b"BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:weekly-1\r\nSUMMARY:Weekly\r\nDTSTART:20261130T090000Z\r\nDTEND:20261130T093000Z\r\nRRULE:FREQ=WEEKLY;COUNT=4\r\nORGANIZER:mailto:lead@corp.example\r\nATTENDEE;PARTSTAT=NEEDS-ACTION:mailto:qa@corp.example\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nUID:weekly-1\r\nRECURRENCE-ID:20261207T090000Z\r\nSUMMARY:Weekly (moved)\r\nDTSTART:20261207T100000Z\r\nDTEND:20261207T103000Z\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n".to_vec(),
        subject: "Weekly".into(),
        read: true,
        flagged: false,
        categories: Vec::new(),
        verb: None,
        received: 0,
        flags: 1,
        kind: "CalendarItem",
        deferred: None,
    });
    fake.items.push(crate::sync::ews::tests::FakeItem {
        id: "ct1".into(),
        folder: "f-contacts".into(),
        mime:
            b"BEGIN:VCARD\r\nVERSION:3.0\r\nFN:Ana Lima\r\nEMAIL:ana@example.org\r\nEND:VCARD\r\n"
                .to_vec(),
        subject: "Ana Lima".into(),
        read: true,
        flagged: false,
        categories: Vec::new(),
        verb: None,
        received: 0,
        flags: 1,
        kind: "Contact",
        deferred: None,
    });
    fake.people
        .push(("Cy Park".into(), "cy@corp.example".into()));
    let (server, fake) = serve(fake);
    let (b, a, path) = setup(server.port)?;
    let cancel = Arc::new(AtomicBool::new(false));

    // A series with its changed occurrence, from the item's iCalendar.
    assert_eq!(b.use_mail_account_for_calendar(&a, cancel.clone())?, 1);
    assert!(b.server_schedules());
    let weekly = b.stored_event("weekly-1").unwrap();
    assert_eq!(weekly.event.recurrence, "FREQ=WEEKLY;COUNT=4");
    assert_eq!(weekly.overrides.len(), 1);
    assert_eq!(weekly.href, "ews:cal1");
    // Answered here: answered in the calendar too (the reply went by mail).
    b.file_answer(
        &weekly.event,
        &a.email,
        crate::sync::ical::PartStat::Accepted,
        true,
    )?;
    assert_eq!(
        fake.lock().unwrap().answered,
        [("cal1".to_owned(), "AcceptItem".to_owned())]
    );
    // Its reminder dismissed, then snoozed: at Exchange (in Exchange
    // 2013's schema), and the snooze shared through the account, going
    // off here at its time.
    let reminder = crate::manage::backend::calendar::reminders::ReminderRef {
        uid: "weekly-1".into(),
        start: weekly.event.start,
        end: weekly.event.end,
        fires: weekly.event.start - 900,
        ..Default::default()
    };
    b.dismiss_reminder(&reminder)?;
    let until = chrono::Utc::now().timestamp() + 600;
    b.snooze_reminder(&reminder, until)?;
    assert_eq!(
        fake.lock().unwrap().reminder_actions,
        [
            ("cal1".to_owned(), "Dismiss".to_owned()),
            ("cal1".to_owned(), "Snooze".to_owned())
        ]
    );
    assert!(
        b.due_reminders(until)
            .iter()
            .any(|r| r.reminder.uid == "weekly-1" && r.reminder.fires == until && r.snoozed)
    );
    // Shared for the account's other devices: a note in Picacho's folder,
    // which another computer reads; the snooze goes off there too.
    assert!(
        fake.lock()
            .unwrap()
            .items
            .iter()
            .any(|i| i.subject == "Picacho: dismissed reminders")
    );
    {
        let (b2, a2, path2) = setup(server.port)?;
        // A computer checking its mail knows the account's folders.
        b2.sync(&a2, Folder::Inbox, 50)?;
        b2.use_mail_account_for_calendar(&a2, cancel.clone())?;
        assert!(b2.share_calendar_reminders());
        assert!(
            b2.due_reminders(until)
                .iter()
                .any(|r| r.reminder.uid == "weekly-1" && r.reminder.fires == until)
        );
        drop(b2);
        let _ = crate::sys::fs::remove_dir_all(path2);
    }
    // A new event: made from iCalendar.
    let made = b.save_event(
        crate::sync::ical::Event {
            uid: "new-1".into(),
            summary: "Planning".into(),
            start: 1_796_000_000,
            end: 1_796_003_600,
            ..Default::default()
        },
        None,
    )?;
    assert!(made.href.starts_with("ews:"));
    assert!(
        fake.lock()
            .unwrap()
            .items
            .iter()
            .any(|i| i.kind == "CalendarItem"
                && String::from_utf8_lossy(&i.mime).contains("SUMMARY:Planning"))
    );
    // Changed where Exchange won't keep two with the same UID: the earlier
    // one goes first, and only the changed one stays.
    fake.lock().unwrap().unique_uids = true;
    let changed = b.save_event(
        crate::sync::ical::Event {
            uid: "new-1".into(),
            summary: "Planning (moved)".into(),
            start: 1_796_007_200,
            end: 1_796_010_800,
            ..Default::default()
        },
        None,
    )?;
    assert_ne!(changed.href, made.href);
    {
        let f = fake.lock().unwrap();
        let planning: Vec<String> = f
            .items
            .iter()
            .map(|i| String::from_utf8_lossy(&i.mime).into_owned())
            .filter(|m| m.contains("SUMMARY:Planning"))
            .collect();
        assert_eq!(planning.len(), 1, "{planning:?}");
        assert!(planning[0].contains("SUMMARY:Planning (moved)"));
    }
    b.delete_event("new-1")?;
    assert!(
        !fake
            .lock()
            .unwrap()
            .items
            .iter()
            .any(|i| String::from_utf8_lossy(&i.mime).contains("SUMMARY:Planning"))
    );
    // Busy times.
    let busy = b.free_busy(
        &a.email,
        &["bo@corp.example".into()],
        1_796_000_000,
        1_796_086_400,
    )?;
    assert_eq!(busy[0].busy.len(), 1);
    // Working 8:00 to 17:00 on weekdays, an hour ahead of UTC in winter:
    // away until 7:00 UTC that Monday and from 16:00.
    let monday = 1_795_996_800; // 2026-11-30T00:00Z
    assert_eq!(
        busy[0].away,
        [
            (1_796_000_000, monday + 7 * 3600),
            (monday + 16 * 3600, 1_796_086_400)
        ]
    );

    // Contacts, and the directory.
    assert_eq!(b.use_mail_account_for_contacts(&a, cancel)?, 1);
    assert!(
        b.contacts()
            .iter()
            .any(|c| c.name == "Ana Lima" && c.href == "ews:ct1")
    );
    let saved = b.save_contact(crate::sync::carddav::Card {
        name: "Bo Berg".into(),
        emails: vec!["bo@example.se".into()],
        ..Default::default()
    })?;
    assert!(saved.href.starts_with("ews:"));
    b.delete_contact(&saved.uid)?;
    assert!(
        !fake
            .lock()
            .unwrap()
            .items
            .iter()
            .any(|i| i.kind == "Contact" && i.subject == "Bo Berg")
    );
    assert_eq!(b.search_server_contacts("cy")?, 1);
    assert!(b.contacts().iter().any(|c| c.emails == ["cy@corp.example"]));
    drop(b);
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}

/// Snoozed mail waits in Picacho/Snoozed and comes back to the inbox,
/// unread, though each move gives it a new id.
#[test]
fn exchange_snoozes_and_wakes_mail() -> Result<()> {
    let mut fake = Fake::new("secret");
    fake.add("Later please", "f-inbox", 5);
    let (server, fake) = serve(fake);
    let (b, a, path) = setup(server.port)?;
    let inbox = b.sync(&a, Folder::Inbox, 50)?;
    let until = chrono::Utc::now().timestamp() + 1;
    let folder = b.snooze(&a, &inbox, until)?;
    assert_eq!(folder, "Picacho/Snoozed");
    {
        let f = fake.lock().unwrap();
        let snoozed = f
            .folders
            .iter()
            .find(|x| x.name == "Snoozed")
            .unwrap()
            .id
            .clone();
        assert!(
            f.items
                .iter()
                .any(|i| i.subject == "Later please" && i.folder == snoozed)
        );
    }
    crate::sys::thread::sleep(std::time::Duration::from_millis(1500));
    let woken = b.wake_due(&a)?;
    assert_eq!(woken.len(), 1);
    {
        let f = fake.lock().unwrap();
        let item = f
            .items
            .iter()
            .find(|i| i.subject == "Later please")
            .unwrap();
        assert!(item.folder == "f-inbox" && !item.read);
    }
    let rows = b.store.summaries(&a.id, Mailbox::Standard(Folder::Inbox))?;
    assert!(rows.iter().any(|m| m.subject == "Later please" && m.unread));
    drop(b);
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}

/// New mail is heard of through Exchange's streaming subscription; the
/// mailbox's size is the folders' sizes added up.
#[test]
fn exchange_streams_new_mail_and_says_how_much_it_takes() -> Result<()> {
    let mut fake = Fake::new("secret");
    fake.add("Old", "f-inbox", 5);
    fake.stream = vec!["event"];
    let size: usize = fake.items.iter().map(|i| i.mime.len()).sum();
    let (server, fake) = serve(fake);
    let (b, a, path) = setup(server.port)?;
    let b = Arc::new(b);
    let (tell, heard) = std::sync::mpsc::channel();
    b.watch_inbox(&a, move |m| {
        let _ = tell.send(m);
    });
    let m = heard
        .recv_timeout(std::time::Duration::from_secs(5))
        .expect("heard");
    assert_eq!(m, Mailbox::Standard(Folder::Inbox));
    b.stop_watching(&a.id);
    assert!(fake.lock().unwrap().calls.iter().any(|c| c == "Subscribe"));
    let quota = b.quota(&a)?.expect("a size");
    assert_eq!((quota.used_kib, quota.limit_kib), (size as u64 / 1024, 0));
    drop(b);
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}

/// Follow-up reminders at Exchange: an out-of-office reply is told by its
/// item class; a reply not downloaded is found in the conversation
/// (GetConversationItems) before reminding; the list is kept in a note in a
/// Picacho folder, which another computer reads.
#[test]
fn exchange_follow_ups_find_replies_and_share_through_a_note() -> Result<()> {
    use crate::manage::backend::FollowUp;
    let mut fake = Fake::new("secret");
    let sent = fake.add("Question", "f-sent", 120);
    fake.add("Question", "f-archive", 30);
    let away = fake.add("Out of office", "f-inbox", 10);
    fake.classes
        .push((away, "IPM.Note.Rules.OofTemplate.Microsoft".into()));
    let (server, fake) = serve(fake);
    let (b, a, path) = setup(server.port)?;
    let inbox = b.sync(&a, Folder::Inbox, 50)?;
    assert!(
        inbox
            .iter()
            .all(|m| m.automatic() == (m.subject == "Out of office"))
    );
    b.sync(&a, Folder::Sent, 50)?;
    let now = chrono::Utc::now().timestamp();
    let waiting = |id: &str, subject: &str, due: i64| FollowUp {
        message_id: id.into(),
        subject: subject.into(),
        to: "bo@example.se".into(),
        sent: now - 7200,
        due,
        ..Default::default()
    };
    b.note_follow_up(
        &a.id,
        waiting(&format!("<{sent}@corp.example>"), "Question", now - 60),
    )?;
    b.note_follow_up(&a.id, waiting("<later@corp.example>", "Later", now + 86400))?;
    let check = b.check_follow_ups_online(&a, true)?;
    assert!(check.due.is_empty(), "{check:?}");
    assert_eq!(
        check
            .replied
            .iter()
            .map(|(f, who)| (f.message_id.as_str(), who.as_str()))
            .collect::<Vec<_>>(),
        [(format!("<{sent}@corp.example>").as_str(), "Bo Berg")]
    );
    let notes = fake
        .lock()
        .unwrap()
        .items
        .iter()
        .filter(|i| i.subject == "Picacho: follow-up reminders")
        .count();
    assert_eq!(notes, 1);
    // Another computer learns of the wait still on.
    let (b2, a2, path2) = setup(server.port)?;
    assert!(b2.sync_follow_ups(&a2, true)?);
    let ids: Vec<String> = b2
        .follow_ups(&a2.id)
        .into_iter()
        .map(|f| f.message_id)
        .collect();
    assert_eq!(ids, ["<later@corp.example>"]);
    drop((b, b2));
    let _ = crate::sys::fs::remove_dir_all(path);
    let _ = crate::sys::fs::remove_dir_all(path2);
    Ok(())
}

/// Midnight UTC of a day: an all-day due date.
fn day(y: i32, m: u32, d: u32) -> i64 {
    chrono::NaiveDate::from_ymd_opt(y, m, d)
        .unwrap()
        .and_hms_opt(0, 0, 0)
        .unwrap()
        .and_utc()
        .timestamp()
}

/// Exchange's tasks with its calendars: its Tasks folder and the task
/// folders in it as lists, made, renamed and deleted; tasks made, changed,
/// moved, done and deleted; repeating ones moved on when done, by Exchange
/// or, where it doesn't, by Picacho.
#[test]
fn exchange_tasks_lists_and_repeating_tasks_through_ews() -> Result<()> {
    use crate::manage::backend::calendar::tasks::TaskDraft;
    use crate::sync::ews::tests::FakeTask;
    let mut fake = Fake::new("secret");
    let errands = fake.task_folder("Errands");
    // A weekly task made in Outlook, from Tuesday 1 December.
    let report = fake.add_task(FakeTask {
        folder: "f-tasks".into(),
        subject: "Report".into(),
        due: "2026-12-01T00:00:00Z".into(),
        recurrence: "<t:WeeklyRecurrence><t:Interval>1</t:Interval><t:DaysOfWeek>Tuesday</t:DaysOfWeek></t:WeeklyRecurrence><t:NoEndRecurrence><t:StartDate>2026-12-01</t:StartDate></t:NoEndRecurrence>".into(),
        ..Default::default()
    });
    fake.add_task(FakeTask {
        folder: errands.clone(),
        subject: "Milk".into(),
        categories: vec!["Shop".into()],
        ..Default::default()
    });
    let (server, fake) = serve(fake);
    let (b, a, path) = setup(server.port)?;
    let cancel = Arc::new(AtomicBool::new(false));
    b.use_mail_account_for_calendar(&a, cancel)?;

    // The lists, Tasks first; their tasks.
    let lists = b.task_list_choices();
    assert_eq!(
        lists
            .iter()
            .map(|l| (l.name.as_str(), l.primary))
            .collect::<Vec<_>>(),
        [("Tasks", true), ("Errands", false)]
    );
    let tasks = b.calendar_tasks();
    assert_eq!(tasks.len(), 2);
    let weekly = tasks.iter().find(|t| t.event.summary == "Report").unwrap();
    assert_eq!(weekly.event.recurrence, "FREQ=WEEKLY;BYDAY=TU");
    assert_eq!(
        (weekly.event.start, weekly.event.all_day),
        (day(2026, 12, 1), true)
    );
    assert_eq!(weekly.href, format!("ewstasks:{report}"));
    assert!(b.task_list_repeats(&weekly.calendar));
    // Exchange's own Tasks folder stays; the others can change.
    assert!(!b.task_list_changeable(&lists[0].href));
    assert!(b.task_list_changeable(&lists[1].href));
    assert!(b.rename_task_list(&lists[0].href, "Mine").is_err());

    // A list made, renamed.
    let sources = b.task_list_sources();
    assert_eq!(sources.len(), 1);
    assert!(b.create_task_list(&sources[0], "  ").is_err());
    let home = b.create_task_list(&sources[0], "Home")?;
    assert!(home.href.starts_with("ewstasks:"));
    b.rename_task_list(&home.href, "House")?;
    {
        let f = fake.lock().unwrap();
        let folder = f
            .folders
            .iter()
            .find(|f| home.href.ends_with(&f.id))
            .unwrap();
        assert_eq!(
            (
                folder.name.as_str(),
                folder.class.as_str(),
                folder.parent.as_str()
            ),
            ("House", "IPF.Task", "f-tasks")
        );
    }
    assert!(b.task_lists().iter().any(|l| l.name == "House"));

    // A repeating task made there, with what Exchange has no field for.
    let plants = b.add_task_draft(&TaskDraft {
        summary: "Water plants".into(),
        due: day(2026, 12, 3),
        all_day: true,
        priority: 2,
        tags: vec!["Home".into()],
        url: "mid:plants@example.org".into(),
        list: home.href.clone(),
        repeat: Some("FREQ=WEEKLY".into()),
        ..Default::default()
    })?;
    assert!(plants.event.uid.ends_with("@picacho"));
    // As Exchange keeps it: weekly on the due date's weekday.
    assert_eq!(plants.event.recurrence, "FREQ=WEEKLY;BYDAY=TH");
    assert_eq!(plants.event.priority, 2);
    assert_eq!(plants.event.url, "mid:plants@example.org");
    assert_eq!(plants.event.categories, ["Home"]);
    let plants_id = plants.href.trim_start_matches("ewstasks:").to_owned();
    {
        let f = fake.lock().unwrap();
        let t = f.task(&plants_id).unwrap();
        assert_eq!(t.importance, "High");
        assert!(
            t.recurrence
                .contains("<t:DaysOfWeek>Thursday</t:DaysOfWeek>")
        );
        assert!(
            t.props
                .iter()
                .any(|(n, v)| n == "PicachoUid" && *v == plants.event.uid)
        );
    }
    // A rule Exchange can't keep, or in a list that doesn't repeat, is refused.
    assert!(
        b.add_task_draft(&TaskDraft {
            summary: "Odd".into(),
            due: day(2026, 12, 3),
            all_day: true,
            list: home.href.clone(),
            repeat: Some("FREQ=MONTHLY;BYMONTHDAY=1,15".into()),
            ..Default::default()
        })
        .is_err()
    );

    // Done: Exchange moves it on to next Thursday, leaving a done copy.
    let uid = plants.event.uid.clone();
    b.complete_task(&uid, true)?;
    let now = b
        .calendar_tasks()
        .into_iter()
        .find(|t| t.event.uid == uid)
        .expect("still to do");
    assert_eq!(now.event.start, day(2026, 12, 10));
    assert!(!now.event.completed);
    // Where Exchange leaves it done instead, Picacho moves it on itself.
    fake.lock().unwrap().regenerates = false;
    b.complete_task(&uid, true)?;
    let now = b
        .calendar_tasks()
        .into_iter()
        .find(|t| t.event.uid == uid)
        .expect("still to do");
    assert_eq!(now.event.start, day(2026, 12, 17));
    {
        let f = fake.lock().unwrap();
        let master = f.task(&plants_id).unwrap();
        assert_eq!(master.status, "NotStarted");
        let copies: Vec<&FakeTask> = f
            .tasks
            .iter()
            .filter(|t| t.subject == "Water plants" && t.status == "Completed")
            .collect();
        assert_eq!(copies.len(), 2);
        assert!(copies.iter().all(|c| c.recurrence.is_empty()));
    }
    // The done copies are history of their own, never the task to do.
    b.sync_completed_tasks()?;
    let history = b.completed_tasks();
    let done: Vec<&crate::sync::caldav::Stored> = history
        .iter()
        .filter(|t| t.event.summary == "Water plants")
        .collect();
    assert_eq!(done.len(), 2);
    assert!(done.iter().all(|t| t.event.uid != uid));

    // Moved to another list: moved at Exchange, everything kept.
    let milk = b
        .calendar_tasks()
        .into_iter()
        .find(|t| t.event.summary == "Milk")
        .unwrap();
    let moved = b.edit_task_draft(
        &milk.event.uid,
        &TaskDraft {
            summary: "Milk".into(),
            tags: vec!["Shop".into()],
            list: home.href.clone(),
            ..Default::default()
        },
    )?;
    assert_eq!(moved.event.uid, milk.event.uid);
    assert_eq!(moved.calendar, home.href);
    assert_ne!(moved.href, milk.href);
    assert!(fake.lock().unwrap().calls.contains(&"MoveItem".to_owned()));
    // Stops repeating.
    let plain = b.edit_task_draft(
        &uid,
        &TaskDraft {
            summary: "Water plants".into(),
            due: day(2026, 12, 17),
            all_day: true,
            list: home.href.clone(),
            repeat: Some(String::new()),
            ..Default::default()
        },
    )?;
    assert!(plain.event.recurrence.is_empty());
    assert!(
        fake.lock()
            .unwrap()
            .task(&plants_id)
            .unwrap()
            .recurrence
            .is_empty()
    );

    // Read again from Exchange: as kept.
    b.sync_tasks()?;
    assert!(
        b.calendar_tasks()
            .iter()
            .any(|t| t.event.uid == milk.event.uid && t.calendar == home.href)
    );
    // Deleted.
    b.delete_task(&milk.event.uid)?;
    assert!(
        !fake
            .lock()
            .unwrap()
            .tasks
            .iter()
            .any(|t| t.subject == "Milk")
    );
    // The list deleted, with its tasks.
    b.delete_task_list(&home.href)?;
    assert!(!b.task_lists().iter().any(|l| l.href == home.href));
    assert!(!b.calendar_tasks().iter().any(|t| t.calendar == home.href));
    assert!(!b.completed_tasks().iter().any(|t| t.calendar == home.href));
    assert!(
        !fake
            .lock()
            .unwrap()
            .folders
            .iter()
            .any(|f| home.href.ends_with(&f.id))
    );
    drop(b);
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}

/// An Exchange account's tasks alone, as a task service.
#[test]
fn exchange_tasks_as_a_task_service() -> Result<()> {
    use crate::sync::ews::tests::FakeTask;
    let mut fake = Fake::new("secret");
    fake.add_task(FakeTask {
        folder: "f-tasks".into(),
        subject: "Call Ana".into(),
        ..Default::default()
    });
    let (server, fake) = serve(fake);
    let (b, a, path) = setup(server.port)?;
    assert_eq!(
        b.task_service_accounts()
            .iter()
            .map(|a| a.id.as_str())
            .collect::<Vec<_>>(),
        [a.id.as_str()]
    );
    assert_eq!(
        b.connect_task_service(&a, Arc::new(AtomicBool::new(false)))?,
        1
    );
    // Added: not offered again.
    assert!(b.task_service_accounts().is_empty());
    // Its calendars as a source too: their source leaves the tasks to the
    // task service, so none shows twice.
    b.use_mail_account_for_calendar(&a, Arc::new(AtomicBool::new(false)))?;
    assert_eq!(b.calendar_tasks().len(), 1);
    assert_eq!(b.task_list_choices().len(), 1);
    // And lists are made there alone.
    assert_eq!(b.task_list_sources().len(), 1);
    let (id, server_kept, synced) = b.calendar_sources().into_iter().next().unwrap();
    assert!(server_kept.tasks_only && server_kept.ews_account == a.id);
    assert!(synced.is_some());
    // New tasks go there (its lists are the only ones).
    let t = b.add_task("Book flights", 0)?;
    assert!(t.href.starts_with("ewstasks:"));
    assert_eq!(fake.lock().unwrap().tasks.len(), 2);
    b.complete_task(&t.event.uid, true)?;
    assert_eq!(b.completed_tasks().len(), 1);
    // To do again.
    b.reopen_task(&t.event.uid)?;
    assert_eq!(
        fake.lock()
            .unwrap()
            .tasks
            .iter()
            .filter(|t| t.status == "NotStarted")
            .count(),
        2
    );
    assert_eq!(b.in_calendar_source(&id, || b.sync_tasks())?, 2);
    b.remove_calendar_source(&id)?;
    assert!(b.calendar_tasks().is_empty());
    drop(b);
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}

#[test]
fn exchange_mail_with_attachments_is_read_ahead_without_them() -> Result<()> {
    use super::api_parts::{TEST_PDF, check_text_apart};
    let mut fake = Fake::new("secret");
    let report = fake.add_with_pdf("Report", "f-inbox", TEST_PDF);
    let memo = fake.add_with_pdf("Memo", "f-inbox", TEST_PDF);
    let large = fake.add_with_pdf("Large", "f-inbox", TEST_PDF);
    fake.add("Lunch", "f-inbox", 5);
    let (server, fake) = serve(fake);
    let (b, a, path) = setup(server.port)?;
    b.sync(&a, Folder::Inbox, 50)?;
    let listed = |id: &str| b.store.message(&ews::row_id(&a, id)).unwrap().unwrap();
    let counts = || {
        let f = fake.lock().unwrap();
        (f.raws, f.attachment_reads)
    };
    check_text_apart(
        &b,
        &a,
        [&listed(&report), &listed(&memo), &listed(&large)],
        &counts,
    )?;
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}

/// Programs triage Exchange mail (`automation::triage`), where each move
/// gives an item a new id: the answers say it, a snooze's undo puts the
/// mail back where it was and as it was (not woken, unread, into the
/// inbox), and an archive's undo says which went back.
#[test]
fn programs_triage_exchange_mail_and_put_it_back() -> Result<()> {
    use crate::manage::automation::{
        self as auto, Asked, Host, MessagesRequest, Reply, Request, SnoozeRequest, Triaged,
        UndoRequest,
    };
    struct Agent(Backend);
    impl Host for Agent {
        fn store(&self) -> &Store {
            &self.0.store
        }
        fn answerer(&self) -> auto::Answerer {
            auto::Answerer::CommandLine
        }
        fn lock(&self) -> Reply {
            Reply::Locked { was_locked: false }
        }
        fn sync(&self, _: Option<Vec<String>>) -> Reply {
            Reply::Synced { accounts: vec![] }
        }
        fn open(&self, _: String) -> bool {
            false
        }
        fn backend(&self) -> Option<&Backend> {
            Some(&self.0)
        }
    }
    let mut fake = Fake::new("secret");
    fake.add("Later please", "f-inbox", 5);
    fake.add("Read already", "f-inbox", 10);
    fake.add("Keep", "f-inbox", 15);
    let (server, fake) = serve(fake);
    let (b, a, path) = setup(server.port)?;
    let mut settings = auto::AutomationSettings::load(&b.store);
    settings.scope = Some(auto::Scope::TriageAndDrafts);
    settings.save(&b.store)?;
    let inbox = b.sync(&a, Folder::Inbox, 50)?;
    let row = |subject: &str| inbox.iter().find(|m| m.subject == subject).unwrap().clone();
    b.change_many(&a, &[row("Read already")], Change::Read(true))?;
    let agent = Agent(b);
    let ask = |r: Request| auto::answer(&agent, Asked::new(r));
    let done = |reply: Reply| -> Triaged {
        reply
            .triaged()
            .cloned()
            .unwrap_or_else(|| panic!("triaged: {reply:?}"))
    };
    let item = |subject: &str| {
        let f = fake.lock().unwrap();
        let i = f.items.iter().find(|i| i.subject == subject).unwrap();
        (i.folder.clone(), i.read)
    };
    let (later, read) = (row("Later please").id, row("Read already").id);

    // Snoozed: each says its new id there.
    let snoozed = done(ask(Request::MessageSnooze(SnoozeRequest {
        ids: vec![later.clone(), read.clone()],
        until: chrono::Utc::now().timestamp() + 3600,
    })));
    assert!(snoozed.failed.is_empty(), "{:?}", snoozed.failed);
    assert_eq!(snoozed.affected.len(), 2);
    for m in &snoozed.affected {
        let new = m.new_id.as_deref().expect("a new id");
        assert_ne!(new, m.id);
        let now = agent.0.store.message(new)?.expect("its row there");
        assert_eq!(now.remote_folder, "Picacho/Snoozed");
    }
    assert_ne!(item("Later please").0, "f-inbox");
    assert_eq!(agent.0.snoozed(&a.id).len(), 2);

    // Put back where they were, as they were: not woken unread.
    let token = snoozed.undo.unwrap().token;
    let back = done(ask(Request::MessageUndo(UndoRequest {
        token: token.clone(),
    })));
    assert!(back.failed.is_empty(), "{:?}", back.failed);
    assert_eq!(back.affected.len(), 2);
    assert!(back.affected.iter().all(|m| m.new_id.is_some()));
    assert_eq!(item("Later please"), ("f-inbox".to_owned(), false));
    assert_eq!(item("Read already"), ("f-inbox".to_owned(), true));
    assert!(agent.0.snoozed(&a.id).is_empty());
    let later = back.affected[0].new_id.clone().unwrap();

    // Archived; one brought back by hand meanwhile: the undo says only
    // the other went back.
    let archived = done(ask(Request::MessageArchive(MessagesRequest {
        ids: vec![later.clone(), row("Keep").id],
    })));
    assert_eq!(archived.affected.len(), 2);
    assert_eq!(item("Keep").0, "f-archive");
    let kept = archived.affected[1].new_id.clone().expect("a new id");
    let by_hand = agent.0.store.message(&kept)?.unwrap();
    agent
        .0
        .change_many(&a, &[by_hand], Change::Move(Folder::Inbox))?;
    let back = done(ask(Request::MessageUndo(UndoRequest {
        token: archived.undo.unwrap().token,
    })));
    let ids: Vec<&str> = back.affected.iter().map(|m| m.id.as_str()).collect();
    assert_eq!(ids, [later.as_str()]);
    assert_eq!(back.unchanged, [archived.affected[1].id.clone()]);
    assert_eq!(item("Later please").0, "f-inbox");
    drop(agent);
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}

#[test]
fn a_cards_further_properties_go_to_exchange_web_services() {
    use crate::sync::carddav::fields::{Extras, full_card, further_differ};
    let card = full_card();
    let xml = super::ews::contact_xml(&card);
    // In the schema's order: Body, Categories, ExtendedProperty, then the
    // contact's own.
    let at = |s: &str| xml.find(s).unwrap_or_else(|| panic!("{s} in {xml}"));
    assert!(at("<t:Categories>") < at("<t:ExtendedProperty>"));
    assert!(at("<t:ExtendedProperty>") < at("<t:FileAs>"));
    assert!(at("<t:EmailAddresses>") < at("<t:PhysicalAddresses>"));
    assert!(at("<t:PhysicalAddresses>") < at("<t:PhoneNumbers>"));
    assert!(xml.contains(r#"<t:Entry Key="MobilePhone">+46 70 1</t:Entry>"#));
    assert!(xml.contains(r#"<t:Entry Key="HomePhone">+46 8 2</t:Entry>"#));
    assert!(xml.contains(r#"<t:Entry Key="BusinessFax">+46 8 3</t:Entry>"#));
    assert!(
        xml.contains(
            r#"<t:Entry Key="Home"><t:Street>Storgatan 1</t:Street><t:City>Lund</t:City>"#
        )
    );
    assert!(xml.contains("<t:Profession>Treasurer</t:Profession>"));
    // What the named property holds reads back whole, over what
    // Exchange's own vCard of it says.
    let value = xml
        .split("<t:Value>")
        .nth(1)
        .and_then(|v| v.split("</t:Value>").next())
        .unwrap()
        .replace("&quot;", "\"")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&");
    let mut back = crate::sync::carddav::Card {
        emails: card.emails.clone(),
        phones: card.phones.clone(),
        addresses: card.addresses.clone(),
        model: crate::sync::carddav::fields::MODEL,
        ..Default::default()
    };
    Extras::from_json(&value).unwrap().apply(&mut back);
    assert_eq!(further_differ(&card, &back), None, "{back:#?}");
}
