use super::*;

fn folder(id: &str, path: &str, kind: MailSetKind) -> tuta::Folder {
    tuta::Folder {
        id: IdTuple::new("sets", id),
        path: path.into(),
        depth: path.matches('/').count(),
        kind: Some(kind),
        entries: format!("entries-{id}"),
        shared: None,
        system: false,
    }
}
fn folders() -> Vec<tuta::Folder> {
    vec![
        folder("in", "", MailSetKind::Inbox),
        folder("ar", "", MailSetKind::Archive),
        folder("sp", "", MailSetKind::Spam),
        folder("tr", "", MailSetKind::Trash),
        folder("w", "Work/Clients", MailSetKind::Custom),
        folder("l", "Later", MailSetKind::Label),
        tuta::Folder {
            shared: Some("team-group".into()),
            system: true,
            ..folder("t-in", "Team/Inbox", MailSetKind::Custom)
        },
    ]
}
fn rule(field: Field, value: &str, matching: Match, act: Act) -> Rule {
    Rule {
        field,
        value: value.into(),
        matching,
        act,
        stop: true,
        ..Rule::default()
    }
}
fn stored(rules: Vec<InboxRule>) -> Vec<StoredInboxRule> {
    rules
        .into_iter()
        .enumerate()
        .map(|(i, rule)| StoredInboxRule {
            id: IdTuple::new("rules", format!("r{i}")),
            rule,
            wire: Default::default(),
        })
        .collect()
}

#[test]
fn rules_become_inbox_rules_and_come_back() -> Result<()> {
    let f = folders();
    let rules = vec![
        rule(
            Field::From,
            "shop.example",
            Match::Is,
            Act::Folder("Work/Clients".into()),
        ),
        rule(Field::Subject, "invoice", Match::Contains, Act::MarkRead),
        rule(
            Field::Subject,
            "Re: hi",
            Match::Is,
            Act::Label("Later".into()),
        ),
        rule(
            Field::To,
            "qa+*@example.com",
            Match::Matches,
            Act::Folder("\\Archive".into()),
        ),
        rule(
            Field::Recipients,
            "team@example.com",
            Match::Contains,
            Act::Folder("\\Junk".into()),
        ),
        rule(Field::List, "dev.example.org", Match::Contains, Act::Inbox),
        Rule {
            header: "X-Priority".into(),
            ..rule(Field::Header, "1", Match::Contains, Act::MarkRead)
        },
        Rule {
            negate: true,
            ..rule(
                Field::Attachment,
                "",
                Match::Contains,
                Act::Folder("\\Trash".into()),
            )
        },
        rule(Field::Subject, "^\\d+ new$", Match::Regex, Act::MarkRead),
    ];
    let mut made = Vec::new();
    let tuta = tuta_rules(&rules, &f, &mut made)?;
    assert!(made.is_empty(), "the label is there");
    assert_eq!(
        tuta[0].conditions,
        [(ConditionType::FromEquals, "shop.example".to_owned())]
    );
    assert_eq!(
        tuta[0].actions,
        [(ActionType::Move, Some(IdTuple::new("sets", "w")))]
    );
    assert_eq!(tuta[1].conditions[0].1, "invoice");
    assert_eq!(tuta[2].conditions[0].1, "/^Re: hi$/i");
    assert_eq!(tuta[3].conditions[0].1, "/^qa\\+.*@example\\.com$/i");
    assert_eq!(
        tuta[5].conditions[0],
        (
            ConditionType::HeaderContains,
            "/^List-Id:.*dev\\.example\\.org/im".to_owned()
        )
    );
    assert_eq!(tuta[6].conditions[0].1, "X-Priority: 1");
    assert_eq!(tuta[7].conditions[0].0, ConditionType::HasNoAttachment);
    // Read back: the same rules.
    let (state, shown) = tuta_state(&stored(tuta), &f, None);
    assert_eq!(state.filters.rules, rules);
    assert_eq!(shown.len(), rules.len());
    assert_eq!(state.kept_elsewhere, 0);
    assert!(state.reply_apart);
    Ok(())
}

#[test]
fn what_tuta_cant_do_is_refused_and_what_picacho_cant_say_is_kept() {
    let f = folders();
    let refused = [
        rule(Field::From, "a@example.com", Match::Is, Act::Star),
        rule(Field::From, "a@example.com", Match::Is, Act::Discard),
        rule(Field::Body, "sale", Match::Contains, Act::MarkRead),
        rule(Field::LargerThan, "500", Match::Contains, Act::MarkRead),
        Rule {
            negate: true,
            ..rule(Field::From, "a@example.com", Match::Is, Act::MarkRead)
        },
        Rule {
            any: true,
            more: vec![Test {
                field: Field::Subject,
                value: "x".into(),
                ..Test::default()
            }],
            ..rule(Field::From, "a@example.com", Match::Is, Act::MarkRead)
        },
        // A shared mailbox's folder isn't the account's.
        rule(
            Field::From,
            "a",
            Match::Is,
            Act::Folder("Team/Inbox".into()),
        ),
    ];
    for r in refused {
        assert!(
            tuta_rules(std::slice::from_ref(&r), &f, &mut Vec::new()).is_err(),
            "{r:?}"
        );
    }
    // A label not made yet: made first.
    let mut made = Vec::new();
    let new = rule(Field::From, "a", Match::Is, Act::Label("Receipts".into()));
    tuta_rules(&[new], &f, &mut made).unwrap();
    assert_eq!(made, ["Receipts"]);
    // Cc, Bcc, and "exclude from the spam filter" read as Picacho's; a
    // folder that's gone, or a pattern with flags Picacho can't say,
    // is left as it is.
    let rule_of_tuta = |conditions, actions| InboxRule {
        id: None,
        name: "theirs".into(),
        enabled: true,
        conditions,
        actions,
    };
    let theirs = stored(vec![
        rule_of_tuta(
            vec![(ConditionType::CcEquals, "a@example.com".into())],
            vec![(ActionType::MarkRead, None)],
        ),
        rule_of_tuta(
            vec![(ConditionType::BccEquals, "/^list@/i".into())],
            vec![(ActionType::ExcludeFromSpamFilter, None)],
        ),
        rule_of_tuta(
            vec![(ConditionType::FromEquals, "c@example.com".into())],
            vec![(ActionType::Move, Some(IdTuple::new("sets", "gone")))],
        ),
        rule_of_tuta(
            vec![(ConditionType::SubjectContains, "/x/g".into())],
            vec![(ActionType::MarkRead, None)],
        ),
    ]);
    let (state, shown) = tuta_state(&theirs, &f, None);
    assert_eq!(state.kept_elsewhere, 2);
    assert_eq!(shown, [0, 1]);
    assert_eq!(state.filters.rules[0].field, Field::Cc);
    assert_eq!(state.filters.rules[1].field, Field::Bcc);
    assert_eq!(state.filters.rules[1].matching, Match::Regex);
    assert_eq!(state.filters.rules[1].value, "^list@");
    assert_eq!(state.filters.rules[1].act, Act::Inbox);
}

#[test]
fn keeping_mail_in_the_inbox_keeps_it_out_of_spam() -> Result<()> {
    let f = folders();
    let kept = rule(Field::Cc, "boss@example.com", Match::Is, Act::Inbox);
    let tuta = tuta_rules(std::slice::from_ref(&kept), &f, &mut Vec::new())?;
    assert_eq!(
        tuta[0].conditions,
        [(ConditionType::CcEquals, "boss@example.com".to_owned())]
    );
    assert_eq!(
        tuta[0].actions,
        [
            (ActionType::ExcludeFromSpamFilter, None),
            (ActionType::Move, Some(IdTuple::new("sets", "in"))),
        ]
    );
    let (state, _) = tuta_state(&stored(tuta), &f, None);
    assert_eq!(state.filters.rules, [kept], "read back as one action");
    Ok(())
}

#[test]
fn the_away_reply_is_the_out_of_office_reply() -> Result<()> {
    let v = Vacation {
        on: true,
        subject: "Away".into(),
        body: "Back on Monday.\n\nThanks".into(),
        from: Some("2026-12-24".into()),
        until: Some("2026-12-31".into()),
        zone: "+0100".into(),
        days: 7,
        ..Vacation::default()
    };
    let reply = out_of_office(&v)?;
    assert!(reply.enabled);
    assert_eq!(reply.messages.len(), 2, "outside and the organisation");
    assert_eq!(
        reply.messages[0].message,
        "<p>Back on Monday.</p><p>Thanks</p>"
    );
    // Midnight at +0100 on the first day; the end the next day's start.
    assert_eq!(reply.start_ms, Some(1_798_066_800_000));
    assert_eq!(reply.end_ms, Some(1_798_758_000_000));
    let back = vacation_of(Some(&reply), "+0100");
    assert!(same_reply(&back, &v), "{back:?}");
    assert_eq!(back.from.as_deref(), Some("2026-12-24"));
    assert_eq!(back.until.as_deref(), Some("2026-12-31"));
    // An empty reply can't be turned on.
    assert!(
        out_of_office(&Vacation {
            on: true,
            ..Vacation::default()
        })
        .is_err()
    );
    // None set yet: off.
    assert!(!vacation_of(None, "").on);
    Ok(())
}
