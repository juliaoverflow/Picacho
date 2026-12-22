use super::*;
use crate::sync::sieve::{Field, Match, Rule};

fn rule(act: Act) -> Rule {
    Rule {
        field: Field::From,
        value: "shop@example.com".into(),
        matching: Match::Contains,
        act,
        ..Rule::default()
    }
}

#[test]
fn rules_file_into_protons_names_and_read_back_as_written() -> Result<()> {
    let filters = Filters {
        rules: vec![
            rule(Act::Label("Receipts".into())),
            rule(Act::Folder("\\Junk".into())),
            rule(Act::Folder("Work/Clients".into())),
            rule(Act::MarkRead),
        ],
        vacation: Vacation {
            on: true,
            body: "Away".into(),
            ..Vacation::default()
        },
        ..Filters::default()
    };
    let run = proton_run(&filters)?;
    assert_eq!(run.rules[0].act, Act::Folder("Receipts".into()));
    assert_eq!(run.rules[1].act, Act::Folder("spam".into()));
    assert_eq!(run.rules[2].act, Act::Folder("Work/Clients".into()));
    assert!(!run.vacation.on, "the away reply is the auto-responder");
    let shown = Filters {
        vacation: Vacation::default(),
        ..filters.clone()
    };
    let extensions: Vec<String> = PROTON_SIEVE.iter().map(|s| (*s).to_owned()).collect();
    let text = crate::sync::sieve::script_showing(&run, &shown, &extensions, &[])?;
    assert!(text.contains("fileinto \"Receipts\";"), "{text}");
    assert!(text.contains("fileinto \"spam\";"), "{text}");
    assert!(!text.contains("vacation :"), "{text}");
    let theirs = px::ProtonFilter {
        id: "2".into(),
        name: "Newsletters".into(),
        enabled: true,
        sieve: "require \"fileinto\";\nfileinto \"x\";".into(),
    };
    let ours = px::ProtonFilter {
        id: "1".into(),
        name: FILTER_NAME.into(),
        enabled: true,
        sieve: text,
    };
    let state = proton_state(&[ours, theirs], None);
    assert_eq!(state.filters.rules, filters.rules, "labels shown as labels");
    assert!(state.active && state.scripted && state.reply_apart);
    assert_eq!(
        state.kept_elsewhere, 1,
        "Proton's other filters keep running"
    );
    assert!(state.has("fileinto") && !state.has("include"));
    // Sent isn't a folder Proton's filters file into.
    assert!(
        proton_run(&Filters {
            rules: vec![rule(Act::Folder("\\Sent".into()))],
            ..Filters::default()
        })
        .is_err()
    );
    Ok(())
}

#[test]
fn only_a_rule_less_filter_is_taken_away() {
    assert!(no_rules(&Filters::default()));
    assert!(no_rules(&Filters {
        vacation: Vacation {
            on: true,
            body: "x".into(),
            ..Vacation::default()
        },
        ..Filters::default()
    }));
    assert!(!no_rules(&Filters {
        rules: vec![rule(Act::MarkRead)],
        ..Filters::default()
    }));
    assert!(!no_rules(&Filters {
        raw: Some("discard;".into()),
        ..Filters::default()
    }));
    assert!(no_rules(&Filters {
        raw: Some("# nothing\n".into()),
        ..Filters::default()
    }));
}

#[test]
fn the_away_reply_is_protons_auto_responder() -> Result<()> {
    let v = Vacation {
        on: true,
        subject: "Away".into(),
        body: "Back soon".into(),
        from: Some("2026-12-24".into()),
        until: Some("2026-12-31".into()),
        days: 7,
        ..Vacation::default()
    };
    let before = AutoResponder {
        zone: "Europe/Paris".into(),
        ..AutoResponder::default()
    };
    let r = responder_of(&v, Some(&before))?;
    assert!(r.is_enabled);
    assert_eq!(r.repeat, repeat::FIXED);
    assert_eq!(r.zone, "Europe/Paris");
    // Midnight in Paris (UTC+1 in December), to the start of January 1.
    assert_eq!(r.start_time, 1_798_066_800);
    assert_eq!(r.end_time, 1_798_758_000);
    assert_eq!(r.message, "<p>Back soon</p>");
    let back = vacation_of(Some(&r));
    assert!(
        super::super::tuta_filters::same_reply(&back, &v),
        "{back:?}"
    );
    // Without dates: until turned off.
    let always = responder_of(
        &Vacation {
            from: None,
            until: None,
            ..v.clone()
        },
        Some(&before),
    )?;
    assert_eq!(always.repeat, repeat::PERMANENT);
    assert_eq!((always.start_time, always.end_time), (0, 0));
    // A weekly schedule set at Proton: on, without dates.
    let weekly = AutoResponder {
        repeat: repeat::WEEKLY,
        is_enabled: true,
        message: "<b>Out</b> Fridays".into(),
        ..before.clone()
    };
    let shown = vacation_of(Some(&weekly));
    assert!(shown.on && shown.from.is_none());
    assert_eq!(shown.body.trim(), "Out Fridays");
    assert_eq!(shown.html.as_deref(), Some("<b>Out</b> Fridays"));
    // The formatted reply stays while its text does.
    assert_eq!(
        responder_of(&shown, Some(&weekly))?.message,
        "<b>Out</b> Fridays"
    );
    assert!(
        responder_of(
            &Vacation {
                on: true,
                ..Vacation::default()
            },
            None
        )
        .is_err(),
        "an empty reply can't be turned on"
    );
    Ok(())
}

#[test]
fn password_protected_links_are_found_in_mail() {
    let html = r#"<p>Open it: <a href="https://mail.proton.me/eo/abc_D-1">here</a></p>"#;
    assert_eq!(
        eo_link(html).as_deref(),
        Some("https://mail.proton.me/eo/abc_D-1")
    );
    assert_eq!(eo_link("see https://example.com/eo/abc"), None);
    assert_eq!(eo_link("nothing here"), None);
}

/// RFC 6134: Proton's contacts under Proton's own name, in the `header`
/// tests it documents; Picacho still shows the rule as written.
#[test]
fn filters_look_in_protons_contacts() -> Result<()> {
    let known = Rule {
        value: sieve_lists::DEFAULT_BOOK.into(),
        matching: Match::List,
        negate: true,
        ..rule(Act::Folder("Strangers".into()))
    };
    let filters = Filters {
        rules: vec![known, rule(Act::MarkRead)],
        ..Filters::default()
    };
    let extensions: Vec<String> = PROTON_SIEVE.iter().map(|s| (*s).to_owned()).collect();
    let text =
        crate::sync::sieve::script_showing(&proton_run(&filters)?, &filters, &extensions, &[])?;
    assert!(
        text.contains("if not header :list \"From\" \":addrbook:personal\" {"),
        "{text}"
    );
    assert!(
        text.contains("address :contains \"from\" \"shop@example.com\""),
        "{text}"
    );
    assert_eq!(crate::sync::sieve::read_script(&text), Some(filters));
    Ok(())
}
