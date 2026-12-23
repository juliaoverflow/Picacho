use super::*;
use crate::manage::model::Folder;
use crate::manage::store::Store;
use std::io::{BufRead, BufReader, Write};
use std::sync::Arc;

/// A backend on a store of its own, and an account on it.
fn backend() -> Result<(Backend, Account, std::path::PathBuf)> {
    let path = crate::sys::temp_dir().join(format!("picacho-imip-{}", uuid::Uuid::new_v4()));
    let mut b = Backend::new(Arc::new(Store::open(&path)?));
    b.test_secret = Some(crate::manage::model::Secret {
        password: "secret".into(),
        ..Default::default()
    });
    // Bo's domain vouches for his mail (DMARC); no one else's does.
    b.test_dmarc_pass = vec!["bo@example.se".into()];
    let mut a = Account::new(crate::manage::model::Provider::Pop3);
    a.email = "ana@example.org".into();
    a.name = "Ana".into();
    Ok((b, a, path))
}

/// A message from `from` carrying `calendar`, kept as downloaded.
fn mail(b: &Backend, a: &Account, id: &str, from: &str, calendar: &str) -> Result<Mail> {
    let raw = format!(
        "From: {from}\r\nTo: ana@example.org\r\nSubject: x\r\nMessage-ID: <{id}@x>\r\nMIME-Version: 1.0\r\nContent-Type: text/calendar; charset=utf-8\r\n\r\n{calendar}"
    );
    let m = crate::sync::mime::parse_message(raw.as_bytes(), a, id, Folder::Inbox, "INBOX", 1)?;
    b.store.save_download(&m, raw.as_bytes())?;
    Ok(m)
}

fn journal(method: &str, uid: &str, summary: &str, organizer: Option<&str>) -> String {
    let organizer = organizer.map_or(String::new(), |o| format!("ORGANIZER:mailto:{o}\r\n"));
    format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nMETHOD:{method}\r\nBEGIN:VJOURNAL\r\nUID:{uid}\r\nDTSTAMP:20261201T090000Z\r\nSUMMARY:{summary}\r\nDESCRIPTION:Text\r\n{organizer}END:VJOURNAL\r\nEND:VCALENDAR\r\n"
    )
}

#[test]
fn notes_by_mail_are_added_and_withdrawn_by_their_organizer_only() -> Result<()> {
    let (b, a, path) = backend()?;
    let nb = b.default_notebook();
    let published = mail(
        &b,
        &a,
        "n1",
        "bo@example.se",
        &journal("PUBLISH", "minutes", "Minutes", Some("bo@example.se")),
    )?;
    b.add_note_from_mail(&a, &published)?;
    let note = b.user_note(&nb, "minutes").expect("added");
    assert_eq!(note.journal.summary, "Minutes");
    assert!(!note.journal.source.contains("METHOD"));
    // Someone else can't replace it, naming Bo or themselves.
    let forged = mail(
        &b,
        &a,
        "n2",
        "eve@evil.example",
        &journal("PUBLISH", "minutes", "Changed", Some("bo@example.se")),
    )?;
    assert!(b.add_note_from_mail(&a, &forged).is_err());
    let forged = mail(
        &b,
        &a,
        "n3",
        "eve@evil.example",
        &journal("CANCEL", "minutes", "x", Some("eve@evil.example")),
    )?;
    assert!(b.remove_cancelled_note(&a, &forged).is_err());
    assert_eq!(
        b.user_note(&nb, "minutes").unwrap().journal.summary,
        "Minutes"
    );
    // Bo, vouched for, may.
    let update = mail(
        &b,
        &a,
        "n4",
        "bo@example.se",
        &journal(
            "PUBLISH",
            "minutes",
            "Minutes, final",
            Some("bo@example.se"),
        ),
    )?;
    b.add_note_from_mail(&a, &update)?;
    assert_eq!(
        b.user_note(&nb, "minutes").unwrap().journal.summary,
        "Minutes, final"
    );
    let withdrawn = mail(
        &b,
        &a,
        "n5",
        "bo@example.se",
        &journal("CANCEL", "minutes", "x", Some("bo@example.se")),
    )?;
    let cal = b.invitation(&a, &withdrawn)?.unwrap();
    assert!(b.mailed_item_kept(&cal));
    b.remove_cancelled_note(&a, &withdrawn)?;
    assert!(b.user_note(&nb, "minutes").is_none());
    assert!(!b.mailed_item_kept(&cal));
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

#[test]
fn a_note_of_your_own_isnt_replaced_by_mail() -> Result<()> {
    let (b, a, path) = backend()?;
    let nb = b.default_notebook();
    let own = mail(
        &b,
        &a,
        "o1",
        "bo@example.se",
        &journal("PUBLISH", "mine", "Mine", None),
    )?;
    b.add_note_from_mail(&a, &own)?;
    let again = mail(
        &b,
        &a,
        "o2",
        "bo@example.se",
        &journal("PUBLISH", "mine", "Theirs", Some("bo@example.se")),
    )?;
    assert!(b.add_note_from_mail(&a, &again).is_err());
    assert_eq!(b.user_note(&nb, "mine").unwrap().journal.summary, "Mine");
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

const REQUEST: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nMETHOD:REQUEST\r\nBEGIN:VFREEBUSY\r\nUID:fb-1\r\nDTSTAMP:20261201T090000Z\r\nDTSTART:20261201T000000Z\r\nDTEND:20261208T000000Z\r\nORGANIZER;CN=Bo:mailto:bo@example.se\r\nATTENDEE:mailto:ana@example.org\r\nEND:VFREEBUSY\r\nEND:VCALENDAR\r\n";

#[test]
fn free_busy_goes_only_to_who_asked() -> Result<()> {
    let (b, a, path) = backend()?;
    // Eve asks, naming Bo, to have Ana's times sent to him.
    let forged = mail(&b, &a, "f1", "eve@evil.example", REQUEST)?;
    let e = b.answer_free_busy(&a, &forged).unwrap_err();
    assert!(format!("{e:#}").contains("eve@evil.example"), "{e:#}");
    // Bo's address, but his domain doesn't vouch for this one.
    let (mut b2, a2, path2) = backend()?;
    b2.test_dmarc_pass.clear();
    let unvouched = mail(&b2, &a2, "f2", "bo@example.se", REQUEST)?;
    assert!(b2.answer_free_busy(&a2, &unvouched).is_err());
    // An answer, or a message without a request, isn't answered.
    let reply = mail(
        &b,
        &a,
        "f3",
        "bo@example.se",
        &REQUEST.replace("METHOD:REQUEST", "METHOD:REPLY"),
    )?;
    assert!(b.answer_free_busy(&a, &reply).is_err());
    drop((b, b2));
    crate::sys::fs::remove_dir_all(path)?;
    crate::sys::fs::remove_dir_all(path2)?;
    Ok(())
}

/// An SMTP server over TLS that takes one message and hands it back.
fn smtp_sink(
    acceptor: native_tls::TlsAcceptor,
) -> Result<(u16, crate::sys::thread::JoinHandle<String>)> {
    let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let server = crate::sys::thread::spawn(move || {
        let (socket, _) = listener.accept().unwrap();
        socket
            .set_read_timeout(Some(std::time::Duration::from_secs(10)))
            .unwrap();
        let mut r = BufReader::new(acceptor.accept(socket).unwrap());
        r.get_mut().write_all(b"220 localhost ESMTP\r\n").unwrap();
        let mut delivered = String::new();
        let mut line = String::new();
        loop {
            line.clear();
            if r.read_line(&mut line).unwrap() == 0 {
                break;
            }
            let response = if line.starts_with("EHLO") {
                "250-localhost\r\n250 AUTH PLAIN\r\n"
            } else if line.starts_with("AUTH") {
                "235 OK\r\n"
            } else if line.starts_with("MAIL") || line.starts_with("RCPT") || line == "NOOP\r\n" {
                delivered.push_str(&line);
                "250 OK\r\n"
            } else if line == "DATA\r\n" {
                r.get_mut().write_all(b"354 Go\r\n").unwrap();
                loop {
                    let mut data = String::new();
                    r.read_line(&mut data).unwrap();
                    if data == ".\r\n" {
                        break;
                    }
                    delivered.push_str(&data);
                }
                "250 Queued\r\n"
            } else if line == "QUIT\r\n" {
                r.get_mut().write_all(b"221 Bye\r\n").unwrap();
                break;
            } else {
                panic!("Unexpected SMTP command: {line}")
            };
            r.get_mut().write_all(response.as_bytes()).unwrap();
        }
        delivered
    });
    Ok((port, server))
}

#[test]
fn free_busy_is_sent_to_who_asked() -> Result<()> {
    use base64::Engine as _;
    let (cert, acceptor) = crate::manage::backend::protocol_tests_tls()?;
    let (port, server) = smtp_sink(acceptor)?;
    let (mut b, mut a, path) = backend()?;
    b.test_certificate = Some(cert);
    a.smtp_host = "localhost".into();
    a.smtp_port = port;
    a.smtp_tls = Some(true);
    let asked = mail(&b, &a, "f4", "bo@example.se", REQUEST)?;
    let (from, to) = b.answer_free_busy(&a, &asked)?;
    assert!(to > from && to - from <= imip::MOST_FREE_BUSY_DAYS * 86_400);
    let sent = server.join().unwrap();
    assert!(sent.contains("RCPT TO:<bo@example.se>"), "{sent}");
    assert!(sent.contains("method=REPLY"));
    // The calendar part, decoded.
    let part = sent
        .split("Content-Transfer-Encoding: base64\r\n\r\n")
        .nth(2)
        .and_then(|p| p.split("\r\n--").next())
        .unwrap()
        .replace("\r\n", "");
    let calendar = String::from_utf8(base64::engine::general_purpose::STANDARD.decode(part)?)?;
    assert!(calendar.contains("BEGIN:VFREEBUSY"), "{calendar}");
    assert!(calendar.contains("UID:fb-1"));
    assert!(calendar.contains("ATTENDEE;CN=Ana:mailto:ana@example.org"));
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

const TASK: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nMETHOD:PUBLISH\r\nBEGIN:VTODO\r\nUID:report\r\nDTSTAMP:20261201T090000Z\r\nSUMMARY:Write the report\r\nDUE:20261210T170000Z\r\nORGANIZER:mailto:bo@example.se\r\nEND:VTODO\r\nEND:VCALENDAR\r\n";

#[test]
fn tasks_by_mail_are_added_and_cancelled_by_their_organizer_only() -> Result<()> {
    let (port, _server) = crate::sync::dav::test_server(64, move |method, _, _| {
        match method {
        "PROPFIND" => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:response><d:href>/cal/</d:href><d:propstat><d:prop><d:resourcetype><d:collection/><c:calendar/></d:resourcetype><c:supported-calendar-component-set><c:comp name=\"VEVENT\"/><c:comp name=\"VTODO\"/></c:supported-calendar-component-set></d:prop></d:propstat></d:response></d:multistatus>".into()),
        "PUT" => ("201 Created", String::new()),
        "DELETE" => ("204 No Content", String::new()),
        _ => ("404 Not Found", String::new()),
    }
    });
    let (b, a, path) = backend()?;
    b.store.set_preference(
        "calendar_server",
        &serde_json::to_string(&crate::sync::caldav::Server {
            url: format!("http://127.0.0.1:{port}"),
            user: "ana".into(),
            ..Default::default()
        })?,
    )?;
    let cals = crate::sync::caldav::calendars(
        &b.calendar_server().unwrap(),
        "secret",
        b.tls_connector()?.into(),
    )?;
    b.store
        .set_preference("calendars", &serde_json::to_string(&cals)?)?;
    let published = mail(&b, &a, "t1", "bo@example.se", TASK)?;
    b.add_task_from_mail(&a, &published)?;
    let kept = b.calendar_tasks();
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].event.summary, "Write the report");
    // Eve can't rewrite or cancel it.
    let forged = mail(
        &b,
        &a,
        "t2",
        "eve@evil.example",
        &TASK.replace("Write the report", "Wire money"),
    )?;
    assert!(b.add_task_from_mail(&a, &forged).is_err());
    let cancel = TASK
        .replace("METHOD:PUBLISH", "METHOD:CANCEL")
        .replace("END:VTODO", "STATUS:CANCELLED\r\nEND:VTODO");
    let forged = mail(&b, &a, "t3", "eve@evil.example", &cancel)?;
    assert!(b.remove_cancelled_task(&a, &forged).is_err());
    assert_eq!(b.calendar_tasks()[0].event.summary, "Write the report");
    // A cancelled task isn't added; Bo's cancellation takes it out.
    let cancelled = mail(&b, &a, "t4", "bo@example.se", &cancel)?;
    assert!(b.add_task_from_mail(&a, &cancelled).is_err());
    assert!(b.mailed_item_kept(&b.invitation(&a, &cancelled)?.unwrap()));
    b.remove_cancelled_task(&a, &cancelled)?;
    assert!(b.calendar_tasks().is_empty());
    // Answering needs a request to answer.
    assert!(
        b.answer_task(&a, &published, ical::PartStat::Accepted)
            .is_err()
    );
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// RFC 10051 §9.1: a task assigned to you that you couldn't do tells its
/// organizer (PARTSTAT=FAILED), from its card or from the Tasks view.
#[test]
fn a_failed_assigned_task_tells_its_organizer() -> Result<()> {
    use crate::manage::backend::calendar::tasks::TaskStatus;
    let (port, _server) = crate::sync::dav::test_server(64, move |method, _, _| {
        match method {
        "PROPFIND" => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:response><d:href>/cal/</d:href><d:propstat><d:prop><d:resourcetype><d:collection/><c:calendar/></d:resourcetype><c:supported-calendar-component-set><c:comp name=\"VTODO\"/></c:supported-calendar-component-set></d:prop></d:propstat></d:response></d:multistatus>".into()),
        "PUT" => ("201 Created", String::new()),
        _ => ("404 Not Found", String::new()),
    }
    });
    let (cert, acceptor) = crate::manage::backend::protocol_tests_tls()?;
    let (mut b, mut a, path) = backend()?;
    b.test_certificate = Some(cert);
    a.smtp_host = "localhost".into();
    a.smtp_tls = Some(true);
    b.store.set_preference(
        "calendar_server",
        &serde_json::to_string(&crate::sync::caldav::Server {
            url: format!("http://127.0.0.1:{port}"),
            user: "ana".into(),
            ..Default::default()
        })?,
    )?;
    let cals = crate::sync::caldav::calendars(
        &b.calendar_server().unwrap(),
        "secret",
        b.tls_connector()?.into(),
    )?;
    b.store
        .set_preference("calendars", &serde_json::to_string(&cals)?)?;
    let assigned = TASK.replace("METHOD:PUBLISH", "METHOD:REQUEST").replace(
        "END:VTODO",
        "ATTENDEE;PARTSTAT=NEEDS-ACTION:mailto:ana@example.org\r\nEND:VTODO",
    );
    let request = mail(&b, &a, "t5", "bo@example.se", &assigned)?;
    let sent = |b: &Backend, a: &mut Account, act: &dyn Fn(&Backend, &Account)| -> Result<String> {
        let (port, server) = smtp_sink(acceptor.clone())?;
        a.smtp_port = port;
        b.store.save_account(a)?;
        act(b, a);
        Ok(server.join().unwrap())
    };
    // Accepted from its card: kept, to do.
    let accepted = sent(&b, &mut a, &|b, a| {
        b.answer_task(a, &request, ical::PartStat::Accepted)
            .unwrap();
    })?;
    assert!(accepted.contains("RCPT TO:<bo@example.se>"), "{accepted}");
    assert_ne!(b.calendar_tasks()[0].event.status, "FAILED");
    // Marked failed on the Board: Bo is told, and Ana's part says so.
    let failed = sent(&b, &mut a, &|b, _| {
        assert!(b.set_task_status("report", TaskStatus::Failed).unwrap());
    })?;
    assert!(failed.contains("RCPT TO:<bo@example.se>"), "{failed}");
    assert!(
        failed.contains("Subject: Failed: Write the report"),
        "{failed}"
    );
    let kept = b.calendar_tasks().remove(0).event;
    assert_eq!(kept.status, "FAILED");
    assert!(kept.source.contains("PARTSTAT=FAILED"), "{}", kept.source);
    assert_eq!(b.invitation_answer("report"), Some(ical::PartStat::Failed));
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// RFC 10051 §10.4: an assignee's answer to a task you organize is noted
/// on it, and its TASK-MODE completes or fails it.
#[test]
fn answers_to_tasks_you_organize_follow_their_task_mode() -> Result<()> {
    let (port, _server) = crate::sync::dav::test_server(64, move |method, _, _| {
        match method {
        "PROPFIND" => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:response><d:href>/cal/</d:href><d:propstat><d:prop><d:resourcetype><d:collection/><c:calendar/></d:resourcetype><c:supported-calendar-component-set><c:comp name=\"VTODO\"/></c:supported-calendar-component-set></d:prop></d:propstat></d:response></d:multistatus>".into()),
        "PUT" => ("201 Created", String::new()),
        _ => ("404 Not Found", String::new()),
    }
    });
    let (mut b, a, path) = backend()?;
    b.test_dmarc_pass = vec!["bo@example.se".into(), "cy@example.se".into()];
    b.store.save_account(&a)?;
    b.store.set_preference(
        "calendar_server",
        &serde_json::to_string(&crate::sync::caldav::Server {
            url: format!("http://127.0.0.1:{port}"),
            user: "ana".into(),
            ..Default::default()
        })?,
    )?;
    let cals = crate::sync::caldav::calendars(
        &b.calendar_server().unwrap(),
        "secret",
        b.tls_connector()?.into(),
    )?;
    b.store
        .set_preference("calendars", &serde_json::to_string(&cals)?)?;
    let organized = |uid: &str, mode: &str, due: &str| {
        format!(
            "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VTODO\r\nUID:{uid}\r\nDTSTAMP:20261201T090000Z\r\n\
SUMMARY:Move\r\n{due}TASK-MODE:{mode}\r\nORGANIZER:mailto:ana@example.org\r\n\
ATTENDEE;PARTSTAT=ACCEPTED:mailto:bo@example.se\r\nATTENDEE;PARTSTAT=ACCEPTED:mailto:cy@example.se\r\n\
END:VTODO\r\nEND:VCALENDAR\r\n"
        )
    };
    let tasks = [
        organized("move", "AUTOMATIC", ""),
        organized("late", "AUTOMATIC-FAILURE", "DUE:20200101T000000Z\r\n"),
    ]
    .iter()
    .flat_map(|t| ical::parse_tasks(t))
    .collect();
    b.import_tasks(tasks, None, None)?;
    let reply = |who: &str, status: &str| {
        format!(
            "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nMETHOD:REPLY\r\nBEGIN:VTODO\r\nUID:move\r\nDTSTAMP:20261202T090000Z\r\n\
ORGANIZER:mailto:ana@example.org\r\nATTENDEE;PARTSTAT={status}:mailto:{who}\r\nEND:VTODO\r\nEND:VCALENDAR\r\n"
        )
    };
    let kept = |b: &Backend, uid: &str| {
        b.calendar_tasks()
            .into_iter()
            .chain(b.completed_tasks())
            .find(|t| t.event.uid == uid)
            .unwrap()
            .event
    };
    // Someone else can't answer for Bo.
    let forged = mail(
        &b,
        &a,
        "r0",
        "eve@evil.example",
        &reply("bo@example.se", "COMPLETED"),
    )?;
    assert!(b.apply_task_reply(&a, &forged).is_err());
    // Bo's done; Cy isn't yet.
    let bo = mail(
        &b,
        &a,
        "r1",
        "bo@example.se",
        &reply("bo@example.se", "COMPLETED"),
    )?;
    assert_eq!(b.apply_task_reply(&a, &bo)?, "bo@example.se: completed");
    let t = kept(&b, "move");
    assert!(!t.completed);
    assert!(
        t.source.contains("PARTSTAT=COMPLETED:mailto:bo@example.se"),
        "{}",
        t.source
    );
    // Cy couldn't: AUTOMATIC fails it.
    let cy = mail(
        &b,
        &a,
        "r2",
        "cy@example.se",
        &reply("cy@example.se", "FAILED"),
    )?;
    b.apply_task_reply(&a, &cy)?;
    assert_eq!(kept(&b, "move").status, "FAILED");
    // Past due undone: failed by the sweep, once.
    assert_eq!(b.fail_overdue_tasks()?, 1);
    assert_eq!(kept(&b, "late").status, "FAILED");
    assert_eq!(b.fail_overdue_tasks()?, 0);
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}
