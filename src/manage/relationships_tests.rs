use super::*;
use std::sync::Arc;

fn mail(id: &str, folder: Folder, from: &str, to: &str, date: i64) -> Mail {
    Mail {
        id: id.into(),
        account: "acct".into(),
        folder,
        from: from.into(),
        sender: from.split('@').next().unwrap_or_default().into(),
        to: to.into(),
        subject: format!("Mail {id}"),
        message_id: format!("<{id}@x>"),
        date,
        ..Mail::default()
    }
}

fn backend() -> Result<(std::path::PathBuf, Backend)> {
    let dir = crate::sys::temp_dir().join(format!("picacho-crm-{}", uuid::Uuid::new_v4()));
    let store = Store::open_with_keys(&dir, Arc::new(crate::manage::vault::MemoryKeys::default()))?;
    let b = Backend::new(Arc::new(store));
    let mut a = Account::new(Provider::Imap);
    a.id = "acct".into();
    a.email = "me@example.com".into();
    b.store.save_account(&a)?;
    Ok((dir, b))
}

#[test]
fn domains_and_companies() {
    assert_eq!(domain_of("Ana@ACME.com").as_deref(), Some("acme.com"));
    assert_eq!(domain_of("nobody"), None);
    assert_eq!(company_domain("ana@gmail.com"), None);
    assert_eq!(company_domain("ana@acme.com").as_deref(), Some("acme.com"));
    assert!(at_domain("ana@acme.com", "acme.com"));
    assert!(at_domain("bo@eu.acme.com", "acme.com"));
    assert!(!at_domain("eve@notacme.com", "acme.com"));
    assert!(!at_domain("eve@acme.com.evil", "acme.com"));
}

#[test]
fn due_from_the_last_mail_or_when_set() {
    let day = 86_400;
    let c = Cadence {
        address: "ana@acme.com".into(),
        days: 30,
        since: 100 * day,
        ..Cadence::default()
    };
    // Never written to: a period after it was set.
    assert_eq!(c.due(None), 130 * day);
    // Written to long before: due a period after that mail.
    assert_eq!(c.due(Some(10 * day)), 40 * day);
    assert_eq!(c.due(Some(120 * day)), 150 * day);
    // Marked done later than the mail.
    let done = Cadence {
        touched: 140 * day,
        ..c.clone()
    };
    assert_eq!(done.due(Some(120 * day)), 170 * day);
    // Snoozed past it.
    let snoozed = Cadence {
        snoozed_until: 200 * day,
        ..c.clone()
    };
    assert_eq!(snoozed.due(Some(120 * day)), 200 * day);

    let t = Touch {
        cadence: c.clone(),
        last_written: Some(10 * day),
        due: 40 * day,
    };
    assert!(t.nudge(41 * day));
    assert!(!t.nudge(39 * day));
    assert_eq!(t.days_left(41 * day), -1);
    let nudged = Touch {
        cadence: Cadence {
            nudged: 41 * day,
            ..c
        },
        ..t
    };
    assert!(!nudged.nudge(50 * day));
    // A whole period on, still due: nudged again.
    assert!(nudged.nudge(71 * day));
}

#[test]
fn a_company_from_cards_mail_and_meetings() {
    let now = 1_000_000;
    let cards = vec![
        Card {
            uid: "c1".into(),
            name: "Ana Ruiz".into(),
            emails: vec!["ana@acme.com".into()],
            org: "Acme".into(),
            ..Card::default()
        },
        Card {
            uid: "c2".into(),
            name: "Eve".into(),
            emails: vec!["eve@notacme.com".into()],
            ..Card::default()
        },
    ];
    let mut cc = mail(
        "m2",
        Folder::Sent,
        "me@example.com",
        "ana@acme.com",
        now - 10,
    );
    cc.set_cc("\"Bo Li\" <bo@eu.acme.com>".to_string());
    let mut reply = mail(
        "m3",
        Folder::Inbox,
        "ana@acme.com",
        "me@example.com",
        now - 5,
    );
    reply.subject = "Re: Mail m2".into();
    reply.message_id = "<m3@x>".into();
    let older = mail(
        "m1",
        Folder::Inbox,
        "ana@acme.com",
        "me@example.com",
        now - 100,
    );
    let event = |uid: &str, start: i64, who: &str| Event {
        uid: uid.into(),
        summary: uid.into(),
        start,
        end: start + 60,
        attendees: vec![crate::sync::ical::Attendee {
            email: who.into(),
            ..Default::default()
        }],
        ..Event::default()
    };
    let agenda = vec![
        event("before", now - 500, "bo@eu.acme.com"),
        event("other", now + 50, "eve@notacme.com"),
        event("ahead", now + 100, "ana@acme.com"),
    ];
    let c = company("acme.com", &cards, vec![reply, cc, older], agenda, now);
    assert_eq!(c.name, "Acme");
    assert_eq!(
        c.people
            .iter()
            .map(|p| (p.address.as_str(), p.card.is_some(), p.mail))
            .collect::<Vec<_>>(),
        [("ana@acme.com", true, 3), ("bo@eu.acme.com", false, 1)]
    );
    assert_eq!(c.people[1].name, "Bo Li");
    // The reply and what it answers are one conversation.
    assert_eq!(
        c.threads.iter().map(|m| m.id.as_str()).collect::<Vec<_>>(),
        ["m3", "m1"]
    );
    assert_eq!(c.upcoming.len(), 1);
    assert_eq!(c.upcoming[0].uid, "ahead");
    assert_eq!(c.past[0].uid, "before");

    let more = [
        Card {
            uid: "c3".into(),
            name: "Cy".into(),
            emails: vec!["cy@acme.com".into(), "cy@gmail.com".into()],
            ..Card::default()
        },
        Card {
            uid: "g".into(),
            emails: vec!["team@acme.com".into()],
            group: true,
            ..Card::default()
        },
    ];
    assert_eq!(
        companies(cards.iter().chain(&more)),
        [
            CompanyRow {
                domain: "acme.com".into(),
                name: "Acme".into(),
                people: 2,
            },
            CompanyRow {
                domain: "notacme.com".into(),
                name: String::new(),
                people: 1,
            },
        ]
    );
}

#[test]
fn keeping_in_touch_follows_sent_mail_and_nudges_once() -> Result<()> {
    let (dir, b) = backend()?;
    let now = chrono::Utc::now().timestamp();
    let day = 86_400;
    b.store.save_messages(&[
        mail(
            "s1",
            Folder::Sent,
            "me@example.com",
            "Ana <ana@acme.com>",
            now - 40 * day,
        ),
        // Her mail to you isn't you writing to her.
        mail(
            "i1",
            Folder::Inbox,
            "ana@acme.com",
            "me@example.com",
            now - day,
        ),
        mail(
            "s2",
            Folder::Sent,
            "me@example.com",
            "bo@acme.com",
            now - 2 * day,
        ),
    ])?;
    assert_eq!(
        b.store.last_written_to("ANA@acme.com", &["acct".into()])?,
        Some(now - 40 * day)
    );
    assert_eq!(
        b.store.last_written_to("ana@acme.com", &["other".into()])?,
        None
    );
    assert_eq!(
        b.store
            .mail_at_domain("acme.com", &["acct".into()], 10)?
            .iter()
            .map(|m| m.id.as_str())
            .collect::<Vec<_>>(),
        ["i1", "s2", "s1"]
    );

    b.set_keep_in_touch("Ana@acme.com", "Ana", Some(30))?;
    b.set_keep_in_touch("bo@acme.com", "", Some(30))?;
    let status = b.keep_in_touch_status()?;
    assert_eq!(status[0].cadence.address, "ana@acme.com");
    assert!(status[0].overdue(now));
    assert!(!status[1].overdue(now));

    let (nudged, _) = b.claim_nudges(now)?;
    assert_eq!(nudged.len(), 1);
    assert!(b.claim_nudges(now + 60)?.0.is_empty());

    b.snooze_keep_in_touch("ana@acme.com")?;
    assert!(!b.keep_in_touch_status()?[1].overdue(now));
    b.touched_keep_in_touch("ana@acme.com")?;
    let ana = b
        .keep_in_touch_status()?
        .into_iter()
        .find(|t| t.cadence.address == "ana@acme.com")
        .unwrap();
    assert!(ana.days_left(now) >= 29);

    // Another computer's list wins, but a nudge given here stays given.
    let here = b.keep_in_touch();
    let nudged_here = here
        .iter()
        .find(|c| c.address == "ana@acme.com")
        .unwrap()
        .nudged;
    let theirs = vec![Cadence {
        address: "ana@acme.com".into(),
        days: 7,
        since: now,
        ..Cadence::default()
    }];
    let shared = serde_json::to_string(&theirs)?;
    assert!(b.take_shared_keep_in_touch(Some(&shared))?);
    let taken = b.keep_in_touch();
    assert_eq!(taken.len(), 1);
    assert_eq!(taken[0].days, 7);
    assert_eq!(taken[0].nudged, nudged_here);
    assert!(!b.take_shared_keep_in_touch(Some(&serde_json::to_string(&taken)?))?);
    assert_eq!(
        crate::manage::backend::settings_sync::Group::of(PREFERENCE),
        Some(crate::manage::backend::settings_sync::Group::Organizing)
    );

    b.set_keep_in_touch("ana@acme.com", "", None)?;
    assert!(!b.take_shared_keep_in_touch(None)?);
    assert!(b.keep_in_touch().is_empty());
    assert!(b.store.preference(PREFERENCE).is_none());
    drop(b);
    let _ = crate::sys::fs::remove_dir_all(dir);
    Ok(())
}
