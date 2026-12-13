use super::*;
use crate::sync::caldav::Journal;
use std::prelude::v1::test;

fn note(notebook: &str, uid: &str, title: &str, body: &str, changed: i64) -> UserNote {
    UserNote {
        notebook: notebook.into(),
        journal: Journal {
            uid: uid.into(),
            summary: title.into(),
            description: body.into(),
            modified: changed,
            ..Default::default()
        },
        ..Default::default()
    }
}

#[test]
fn addresses_read_back_as_written() {
    let uid = "a b/c?d#e@example.com";
    assert_eq!(
        parse_url(&event_url(uid, Some(1_700_000_000))),
        Some((Linked::Event(uid.into()), Some(1_700_000_000)))
    );
    assert_eq!(
        parse_url(&event_url(uid, None)),
        Some((Linked::Event(uid.into()), None))
    );
    assert_eq!(
        parse_url(&task_url("t(1)")),
        Some((Linked::Task("t(1)".into()), None))
    );
    assert_eq!(
        parse_url(&contact_url("c")),
        Some((Linked::Contact("c".into()), None))
    );
    assert_eq!(
        parse_url(&note_url("n")),
        Some((Linked::Note("n".into()), None))
    );
    assert_eq!(
        parse_url("MID:%3Cabc%40x%3E/part"),
        Some((Linked::Mail("abc@x".into()), None))
    );
    assert_eq!(
        parse_url("mailto:Ana@Example.com?subject=hi"),
        Some((Linked::Address("ana@example.com".into()), None))
    );
    assert_eq!(parse_url("https://example.com"), None);
    assert_eq!(parse_url("picacho-note:"), None);
    assert_eq!(parse_url("mailto:a@x,b@y"), None);
}

#[test]
fn links_are_found_in_markdown() {
    let text = format!(
        "# Plan\n\nSee {} and {}, then [the site](https://example.com).\n\n- {}\n\n`[not](picacho-note:x)`",
        markdown_link("Standup", &event_url("s1", None)),
        markdown_link("Ana [CEO]", &contact_url("c 1")),
        markdown_link("Thread", "mid:m1@x"),
    );
    let links = links_in(&text);
    let to: Vec<&Linked> = links.iter().map(|l| &l.to).collect();
    assert_eq!(
        to,
        [
            &Linked::Event("s1".into()),
            &Linked::Contact("c 1".into()),
            &Linked::Mail("m1@x".into()),
        ]
    );
    assert_eq!(links[1].label, "Ana [CEO]");
}

#[test]
fn plain_text_drops_the_marks() {
    let text = "## Agenda\n\n- **Budget** for [Q1](mid:x)\n- `code`\n\nDone ~~now~~.";
    assert_eq!(plain(text), "Agenda\nBudget for Q1\ncode\nDone now.");
}

#[test]
fn markdown_survives_the_editor() {
    let text = format!(
        "## Agenda\n\n- **Budget**\n- *Hiring*\n\nFirst line\nsecond line\n\n> quoted\n\n1. one\n2. two\n\nSee {}.",
        markdown_link("Standup", &event_url("s1", Some(5)))
    );
    let html = to_html(&text);
    assert!(html.contains("picacho-event:s1?at=5"), "{html}");
    let doc = crate::manage::richtext::html::parse(&html, false);
    let back = from_html(&crate::manage::richtext::html::to_html(&doc));
    assert_eq!(links_in(&back), links_in(&text), "{back}");
    assert_eq!(plain(&back), plain(&text), "{back}");
    assert!(!back.contains('\\'), "{back}");
    // Read again, it stays the same.
    let again = from_html(&crate::manage::richtext::html::to_html(
        &crate::manage::richtext::html::parse(&to_html(&back), false),
    ));
    assert_eq!(again, back);
}

#[test]
fn unsafe_addresses_are_dropped_by_the_editor() {
    let html = to_html("[x](javascript:alert(1)) [y](mid:a@b)");
    let doc = crate::manage::richtext::html::parse(&html, false);
    let back = from_html(&crate::manage::richtext::html::to_html(&doc));
    assert!(!back.contains("javascript"), "{back}");
    assert!(back.contains("mid:a@b"), "{back}");
}

#[test]
fn backlinks_list_the_notes_linking_newest_first() {
    let mut from_mail = note("nb", "n3", "From mail", "text", 30);
    from_mail.journal.url = "mid:m2@x".into();
    let notes = vec![
        note(
            "nb",
            "n1",
            "Standup 1",
            &markdown_link("Standup", &event_url("s1", Some(1))),
            10,
        ),
        note(
            "nb",
            "n2",
            "Standup 2",
            &format!(
                "{} {} {}",
                markdown_link("Standup", &event_url("s1", Some(2))),
                markdown_link("Previous", &note_url("n1")),
                markdown_link("Me", &note_url("n2")),
            ),
            20,
        ),
        from_mail,
    ];
    let index = Index::build(&notes);
    let titles = |refs: Vec<&NoteRef>| {
        refs.into_iter()
            .map(|n| n.title.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        titles(index.linking(&[Linked::Event("s1".into())])),
        ["Standup 2", "Standup 1"]
    );
    assert_eq!(
        titles(index.linking(&[Linked::Note("n1".into())])),
        ["Standup 2"]
    );
    assert!(index.linking(&[Linked::Note("n2".into())]).is_empty());
    let thread = thread_links("<m3@x>", "<m1@x> <m2@x>");
    assert_eq!(titles(index.linking(&thread)), ["From mail"]);
    assert_eq!(index.note("n2").map(|n| n.notebook.as_str()), Some("nb"));
}

#[test]
fn a_note_about_something_links_to_it_and_its_email() {
    let d = draft_about(
        "Standup · 12 Dec",
        "Standup",
        &event_url("s1", Some(9)),
        &[("Agenda".into(), "mid:a@x".into())],
        "",
    );
    let links = links_in(&d.body);
    assert_eq!(links.len(), 2);
    assert_eq!(links[0].occurrence, Some(9));
    assert_eq!(links[1].to, Linked::Mail("a@x".into()));
}

#[test]
fn notes_link_to_others_by_their_titles() {
    assert_eq!(
        wiki_titles(
            "See [[Budget]] and [[ trip plan | the trip]], [[budget]] again, [[]] [[a\nb]]"
        ),
        ["Budget", "trip plan"]
    );
    let notes = vec![
        note("nb", "n1", "Budget", "", 10),
        note("nb", "n2", "Trip plan", "", 20),
        // Escaped by the editor as it was saved: still read.
        note(
            "nb",
            "n3",
            "Diary",
            "Spent less on \\[\\[budget\\]\\] and [[Nowhere]].",
            30,
        ),
    ];
    let index = Index::build(&notes);
    let linking: Vec<&str> = index
        .linking(&[Linked::Note("n1".into())])
        .into_iter()
        .map(|n| n.uid.as_str())
        .collect();
    assert_eq!(linking, ["n3"]);
    assert_eq!(
        index.titled("TRIP PLAN").map(|n| n.uid.as_str()),
        Some("n2")
    );
    assert!(index.titled("Nowhere").is_none());
}
