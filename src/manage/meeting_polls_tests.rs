use super::*;
use std::sync::Arc;

const H: i64 = 3600;

fn poll(slots: usize) -> Poll {
    let start = chrono::Utc::now().timestamp() + 7 * 86_400;
    Poll {
        id: "abc234".into(),
        account: "acct".into(),
        title: "Planning".into(),
        length: H,
        zone: "Europe/Berlin".into(),
        slots: (0..slots as i64).map(|i| start + i * 2 * H).collect(),
        attendees: vec!["ana@example.org".into(), "bo@example.org".into()],
        created: chrono::Utc::now().timestamp() - 60,
        closes: start - 86_400,
        ..Default::default()
    }
}

#[test]
fn the_token_is_found_in_any_case_and_only_whole() {
    assert_eq!(
        id_in_subject("Re: Pick a time: Planning (#ABC234)").as_deref(),
        Some("abc234")
    );
    assert_eq!(id_in_subject("(#abc23) (#abc2345)"), None);
    assert_eq!(id_in_subject("(# abc234)"), None);
    assert_eq!(
        id_in_subject("(#xyz) then (#k2m3n4)").as_deref(),
        Some("k2m3n4")
    );
    let id = new_id();
    assert_eq!(id.len(), ID_LENGTH);
    assert_eq!(
        id_in_subject(&format!("x (#{id})")).as_deref(),
        Some(id.as_str())
    );
}

#[test]
fn ballots_are_read_from_numbered_lines_and_lists() {
    let text =
        "Thanks!\n\n1. Mon 14 Dec, 10:00 – 11:00: yes\n2) Tue: NO\n- 3 maybe\n4. 12:30 – 13:30\n";
    assert_eq!(
        read_ballot(text, 4),
        Some(vec![
            Some(Answer::Yes),
            Some(Answer::No),
            Some(Answer::Maybe),
            None
        ])
    );
    assert_eq!(
        read_ballot("Yes: 1, 3\nno 2", 3),
        Some(vec![Some(Answer::Yes), Some(Answer::No), Some(Answer::Yes)])
    );
    // Marks people use.
    assert_eq!(
        read_ballot("1 ✓\n2 ✗\n3 ?", 3),
        Some(vec![
            Some(Answer::Yes),
            Some(Answer::No),
            Some(Answer::Maybe)
        ])
    );
}

#[test]
fn quoted_lines_and_later_answers_dont_count() {
    let text = "1. no\n\nOn Monday Ana wrote:\n> 1. yes\n> 2. yes\n1. yes\n";
    assert_eq!(read_ballot(text, 2), Some(vec![Some(Answer::No), None]));
    // Times out of range, a clock read as a number, nothing answered.
    assert_eq!(read_ballot("7. yes\n12:30 yes", 3), None);
    assert_eq!(read_ballot("See you then.", 3), None);
}

#[test]
fn the_answer_form_reads_back_as_it_was_written() {
    let p = poll(3);
    assert_eq!(
        read_ballot(&p.ballot_form(Some(1)), 3),
        Some(vec![Some(Answer::No), Some(Answer::Yes), Some(Answer::No)])
    );
    assert_eq!(
        read_ballot(&p.ballot_form(None), 3),
        Some(vec![Some(Answer::Yes); 3])
    );
    let link = p.answer_link("me@example.com", None);
    assert!(link.starts_with("mailto:me%40example.com?subject=Re%3A%20"));
    assert!(!link.contains([' ', '\n', '\r']));
    assert!(link.contains("%28%23abc234%29"));
}

#[test]
fn the_message_lists_every_time_and_links_each() {
    let p = poll(2);
    let (plain, html) = p.message("me@example.com", "Rae");
    assert!(plain.contains("1. ") && plain.contains("2. "));
    assert_eq!(html.matches("href=\"mailto:").count(), 3);
    assert!(!html.contains("<script"));
    assert!(p.subject().ends_with("(#abc234)"));
}

#[test]
fn the_best_time_has_fewest_nos_then_most_yeses() {
    let mut p = poll(3);
    let now = chrono::Utc::now().timestamp();
    use Answer::*;
    assert!(p.record("Ana@Example.org", now, vec![Some(Yes), Some(Yes), Some(No)]));
    assert!(p.record(
        "bo@example.org",
        now,
        vec![Some(No), Some(Maybe), Some(Yes)]
    ));
    assert_eq!(p.best(now, &[]), Some(1));
    // You're busy then now: the next best.
    let busy = [(p.slots[1], p.slots[1] + 60)];
    assert_eq!(p.best(now, &busy), Some(0));
    // Past times aren't chosen.
    assert_eq!(p.best(p.slots[2], &[]), None);
    // A time nobody can make isn't chosen.
    let mut nobody = poll(2);
    nobody.record("ana@example.org", now, vec![Some(No), Some(No)]);
    assert_eq!(nobody.best(now, &[]), None);
}

#[test]
fn a_newer_ballot_replaces_an_older_one_from_the_poll_s_people_only() {
    let mut p = poll(2);
    use Answer::*;
    assert!(p.record("ana@example.org", 100, vec![Some(Yes), None]));
    assert!(!p.record("ana@example.org", 50, vec![Some(No), None]));
    assert!(!p.record("ana@example.org", 100, vec![Some(Yes), None]));
    assert!(p.record("ana@example.org", 200, vec![Some(No), Some(Yes)]));
    assert_eq!(p.ballots.len(), 1);
    assert_eq!(p.tallies()[1].yes, 1);
    assert!(!p.record("eve@example.org", 300, vec![Some(Yes), Some(Yes)]));
    assert!(!p.record("bo@example.org", 300, vec![Some(Yes)]));
}

#[test]
fn a_poll_settles_when_everyone_answered_or_it_closed() {
    let mut p = poll(2);
    let now = chrono::Utc::now().timestamp();
    assert!(!p.settled(p.closes + 1));
    p.record("ana@example.org", now, vec![Some(Answer::Yes), None]);
    assert!(!p.settled(now));
    assert!(p.settled(p.closes));
    p.record("bo@example.org", now, vec![None, Some(Answer::Yes)]);
    assert!(p.settled(now));
}

#[test]
fn suggested_times_are_at_most_two_a_day() {
    let d = chrono::NaiveDate::from_ymd_opt(2027, 1, 12).unwrap();
    let at =
        |h: u32| super::super::scheduling::at_minutes(d, h * 60, super::super::scheduling::here());
    let windows = [(at(9), at(17)), (at(18), at(19))];
    let slots = suggest_slots(&windows, H, 5);
    assert_eq!(slots, vec![at(9), at(10)]);
    let next = d.succ_opt().unwrap();
    let at2 = |h: u32| {
        super::super::scheduling::at_minutes(next, h * 60, super::super::scheduling::here())
    };
    let both = [(at(9), at(10)), (at2(9), at2(17))];
    assert_eq!(suggest_slots(&both, H, 2), vec![at(9), at2(9)]);
}

#[test]
fn replies_by_mail_settle_a_poll_for_you_to_pick() -> Result<()> {
    let dir = crate::sys::temp_dir().join(format!("picacho-polls-{}", uuid::Uuid::new_v4()));
    let store = Store::open_with_keys(&dir, Arc::new(crate::manage::vault::MemoryKeys::default()))?;
    let b = Backend::new(Arc::new(store));
    let mut a = Account::new(Provider::Imap);
    a.id = "acct".into();
    a.email = "me@example.com".into();
    b.store.save_account(&a)?;
    b.save_meeting_polls(&[poll(2)])?;
    let now = chrono::Utc::now().timestamp();
    let reply = |id: &str, from: &str, subject: &str, body: &str| Mail {
        id: id.into(),
        account: "acct".into(),
        folder: Folder::Inbox,
        remote_folder: "INBOX".into(),
        from: from.into(),
        subject: subject.into(),
        message_id: format!("<{id}@x>"),
        date: now,
        body: body.into(),
        ..Mail::default()
    };
    b.store.save_messages(&[
        reply(
            "r1",
            "ana@example.org",
            "Re: Pick a time: Planning (#ABC234)",
            "1. yes\n2. no",
        ),
        // Not one of the poll's people, nor its token.
        reply(
            "r2",
            "eve@example.org",
            "Re: Planning (#abc234)",
            "1. no\n2. yes",
        ),
        reply("r3", "bo@example.org", "Re: Planning", "2. yes"),
        // Your own copy.
        reply("r4", "me@example.com", "Re: Planning (#abc234)", "2. yes"),
    ])?;
    let check = b.check_meeting_polls()?;
    assert_eq!(check.answers, 1);
    assert!(check.ready.is_empty());
    assert_eq!(b.meeting_polls()[0].state, State::Open);
    b.store.save_messages(&[reply(
        "r5",
        "bo@example.org",
        "Re: Pick a time: Planning (#abc234)",
        "yes: 1\nno: 2",
    )])?;
    let check = b.check_meeting_polls()?;
    assert_eq!(check.ready, ["Planning"]);
    assert_eq!(b.meeting_polls()[0].state, State::Ready { slot: 0 });
    // Checked again: nothing new.
    assert!(b.check_meeting_polls()?.is_empty());
    b.cancel_meeting_poll("abc234")?;
    assert_eq!(b.meeting_polls()[0].state, State::Cancelled);
    b.forget_meeting_poll("abc234")?;
    assert!(b.meeting_polls().is_empty());
    drop(b);
    let _ = crate::sys::fs::remove_dir_all(dir);
    Ok(())
}

#[test]
fn polls_are_checked_before_sending_anything() -> Result<()> {
    let dir = crate::sys::temp_dir().join(format!("picacho-polls-{}", uuid::Uuid::new_v4()));
    let store = Store::open_with_keys(&dir, Arc::new(crate::manage::vault::MemoryKeys::default()))?;
    let b = Backend::new(Arc::new(store));
    let mut a = Account::new(Provider::Imap);
    a.id = "acct".into();
    a.email = "me@example.com".into();
    b.store.save_account(&a)?;
    let later = chrono::Utc::now().timestamp() + 86_400;
    let new = NewPoll {
        account: "acct".into(),
        title: "Planning".into(),
        length: H,
        slots: vec![later, later + H],
        attendees: vec!["ana@example.org".into()],
        days_open: 3,
        ..Default::default()
    };
    let refused = |new: NewPoll| b.start_meeting_poll(new).is_err();
    assert!(refused(NewPoll {
        title: " ".into(),
        ..new.clone()
    }));
    assert!(refused(NewPoll {
        attendees: vec!["me@example.com".into()],
        ..new.clone()
    }));
    assert!(refused(NewPoll {
        attendees: vec!["not an address".into()],
        ..new.clone()
    }));
    assert!(refused(NewPoll {
        slots: vec![later],
        ..new.clone()
    }));
    assert!(refused(NewPoll {
        account: "gone".into(),
        ..new
    }));
    assert!(b.meeting_polls().is_empty());
    drop(b);
    let _ = crate::sys::fs::remove_dir_all(dir);
    Ok(())
}

#[test]
fn a_poll_another_process_claimed_isnt_sent_again() -> Result<()> {
    let dir = crate::sys::temp_dir().join(format!("picacho-polls-{}", uuid::Uuid::new_v4()));
    let store = Store::open_with_keys(&dir, Arc::new(crate::manage::vault::MemoryKeys::default()))?;
    let b = Backend::new(Arc::new(store));
    let now = chrono::Utc::now().timestamp();
    let claimed = Poll {
        id: "claim2".into(),
        auto_send: true,
        state: State::Scheduling {
            slot: 0,
            since: now,
        },
        ..poll(2)
    };
    let stale = Poll {
        id: "stale2".into(),
        state: State::Scheduling {
            slot: 1,
            since: now - CLAIM_FOR - 60,
        },
        ..poll(2)
    };
    b.save_meeting_polls(&[claimed, stale])?;
    let check = b.check_meeting_polls()?;
    assert!(check.scheduled.is_empty() && check.failed.is_empty());
    let polls = b.meeting_polls();
    assert_eq!(
        polls[0].state,
        State::Scheduling {
            slot: 0,
            since: now
        }
    );
    // Its process gone: left for you to pick.
    assert_eq!(polls[1].state, State::Ready { slot: 1 });
    // Picking a time someone is sending now is refused.
    assert!(b.schedule_meeting_poll("claim2", 1).is_err());
    drop(b);
    let _ = crate::sys::fs::remove_dir_all(dir);
    Ok(())
}

/// The poll goes out as a VPOLL too; a calendar app's REPLY counts as the
/// voter's ballot, its votes by the times' numbers, only for that voter.
#[test]
fn a_vpoll_reply_is_a_ballot() {
    let p = poll(3);
    let v = p.vpoll("me@example.org", "Me");
    assert_eq!(v.uid, p.vpoll_uid());
    assert_eq!(v.items.len(), 3);
    assert_eq!(v.items[1].id, 2);
    assert_eq!(v.items[1].event.start, p.slots[1]);
    assert_eq!(v.items[1].event.end, p.slots[1] + H);
    let text = ical::vpoll::request(&v, false);
    let sent = ical::parse(&text).polls.remove(0);
    assert_eq!(sent.voters.len(), 3);
    let votes = [
        ical::vpoll::Vote {
            item: 1,
            response: 90,
            ..Default::default()
        },
        ical::vpoll::Vote {
            item: 3,
            response: 10,
            ..Default::default()
        },
    ];
    let reply = ical::vpoll::reply(&sent, "ana@example.org", "Ana", &votes).unwrap();
    let answer = ical::parse(&reply).polls.remove(0);
    assert_eq!(
        p.ballot_in(&answer, "ana@example.org"),
        Some(vec![Some(Answer::Yes), None, Some(Answer::No)])
    );
    // Sent by someone else, or about another poll: not a ballot.
    assert_eq!(p.ballot_in(&answer, "bo@example.org"), None);
    let other = ical::vpoll::Poll {
        uid: "elsewhere".into(),
        ..answer
    };
    assert_eq!(p.ballot_in(&other, "ana@example.org"), None);
}

/// A calendar app's REPLY in mail is a ballot noted as from a calendar
/// app (its outcome goes back as a VPOLL), and its REFRESH is answered
/// once; a poll decided says its winner.
#[test]
fn calendar_apps_votes_and_refreshes_are_read_from_mail() -> Result<()> {
    let dir = crate::sys::temp_dir().join(format!("picacho-polls-{}", uuid::Uuid::new_v4()));
    let store = Store::open_with_keys(&dir, Arc::new(crate::manage::vault::MemoryKeys::default()))?;
    let b = Backend::new(Arc::new(store));
    let mut a = Account::new(Provider::Imap);
    a.id = "acct".into();
    a.email = "me@example.com".into();
    b.store.save_account(&a)?;
    let p = poll(2);
    b.save_meeting_polls(std::slice::from_ref(&p))?;
    let sent = ical::parse(&ical::vpoll::request(&p.vpoll("me@example.com", ""), false))
        .polls
        .remove(0);
    let vote = ical::vpoll::reply(
        &sent,
        "ana@example.org",
        "Ana",
        &[ical::vpoll::Vote {
            item: 2,
            response: 100,
            ..Default::default()
        }],
    )?;
    let refresh = vote
        .replace("METHOD:REPLY", "METHOD:REFRESH")
        .replace("ana@example.org", "bo@example.org");
    let now = chrono::Utc::now().timestamp();
    for (id, from, calendar) in [
        ("v1", "ana@example.org", &vote),
        ("v2", "bo@example.org", &refresh),
    ] {
        let m = Mail {
            id: id.into(),
            account: "acct".into(),
            folder: Folder::Inbox,
            remote_folder: "INBOX".into(),
            from: from.into(),
            subject: format!("Re: {}", p.subject()),
            message_id: format!("<{id}@x>"),
            date: now,
            has_attachments: true,
            body: "".into(),
            ..Mail::default()
        };
        b.store.save_messages(std::slice::from_ref(&m))?;
        let raw = format!(
            "From: {from}\r\nTo: me@example.com\r\nSubject: x\r\nMessage-ID: <{id}@x>\r\nMIME-Version: 1.0\r\nContent-Type: text/calendar; charset=utf-8\r\n\r\n{calendar}"
        );
        b.store.save_raw(id, raw.as_bytes())?;
    }
    let check = b.check_meeting_polls()?;
    assert_eq!(check.answers, 1);
    let kept = b.meeting_polls().remove(0);
    assert_eq!(kept.ballots[0].voter, "ana@example.org");
    assert!(kept.ballots[0].by_calendar);
    assert_eq!(kept.ballots[0].answers, [None, Some(Answer::Yes)]);
    // The REFRESH is claimed once, whether its answer went or not.
    assert_eq!(kept.refreshed, ["<v2@x>"]);
    b.check_meeting_polls()?;
    assert_eq!(b.meeting_polls()[0].refreshed.len(), 1);
    // Decided: CONFIRMED with its winner, by the time's number.
    let decided = ical::parse(&ical::vpoll::request(
        &p.vpoll_decided("me@example.com", "", 1),
        false,
    ))
    .polls
    .remove(0);
    assert_eq!(decided.status, "CONFIRMED");
    assert_eq!(decided.winner, Some(2));
    assert!(decided.closed());
    drop(b);
    let _ = crate::sys::fs::remove_dir_all(dir);
    Ok(())
}
