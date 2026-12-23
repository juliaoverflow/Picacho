use super::*;
use crate::manage::backend::journal::NoteDraft;
use crate::manage::store::Store;
use crate::sync::carddav::Card;
use std::prelude::v1::test;

fn backend() -> Result<(Backend, std::path::PathBuf)> {
    let path = crate::sys::temp_dir().join(format!("picacho-everywhere-{}", uuid::Uuid::new_v4()));
    Ok((Backend::new(Arc::new(Store::open(&path)?)), path))
}

fn texts(m: &[Range<usize>], text: &str) -> Vec<String> {
    m.iter().map(|r| text[r.clone()].to_owned()).collect()
}

#[test]
fn queries_read_as_words_and_phrases() {
    let t = terms(r#"  Café "Board Meeting" café -- x"#);
    let words: Vec<String> = t.iter().map(|w| w.iter().collect()).collect();
    assert_eq!(words, ["cafe", "board meeting", "x"]);
    assert!(terms(" \" ").is_empty());
}

#[test]
fn words_match_at_word_starts_whatever_their_case_and_accents() {
    let t = terms("plan CAFE");
    let text = "Explanation: the Café planning";
    assert_eq!(texts(&marks(text, &t), text), ["Café", "plan"]);
    // Inside words, in scripts written without spaces.
    let t = terms("会議");
    let text = "明日の会議について";
    assert_eq!(texts(&marks(text, &t), text), ["会議"]);
}

#[test]
fn every_word_must_be_found_and_titles_count_most() {
    let t = terms("budget review");
    assert!(score(&t, &[Field("Budget", 3.), Field("nothing", 1.)]).is_none());
    let in_title = score(&t, &[Field("Budget review", 3.), Field("", 1.)]).unwrap();
    let in_text = score(&t, &[Field("Notes", 3.), Field("the budget review", 1.)]).unwrap();
    let split = score(&t, &[Field("Budget", 3.), Field("a review", 1.)]).unwrap();
    assert!(
        in_title > split && split > in_text,
        "{in_title} {split} {in_text}"
    );
}

#[test]
fn snippets_show_the_words_in_their_text() {
    let t = terms("invoice");
    let long = format!(
        "{} the invoice\n\nis   attached {}",
        "word ".repeat(60),
        "more ".repeat(60)
    );
    let s = snippet(&long, &t);
    assert!(
        s.text.starts_with('…') && s.text.ends_with('…'),
        "{}",
        s.text
    );
    assert!(s.text.contains("the invoice is attached"), "{}", s.text);
    assert_eq!(texts(&s.marks, &s.text), ["invoice"]);
    let s = snippet("No match here", &t);
    assert_eq!(s.text, "No match here");
    assert!(s.marks.is_empty());
}

#[test]
fn everything_is_found_together() -> Result<()> {
    let (b, path) = backend()?;
    let mail = |id: &str, subject: &str, body: &str, date: i64| Mail {
        id: id.into(),
        account: "a".into(),
        folder: Folder::Inbox,
        from: "Ana <ana@example.com>".into(),
        message_id: format!("<{id}@example.com>"),
        subject: subject.into(),
        snippet: body.chars().take(40).collect(),
        body: body.into(),
        date,
        ..Mail::default()
    };
    b.store.save_messages(&[
        mail("a:1", "Quokka census", "Counting them all.", 100),
        mail(
            "a:2",
            "Lunch",
            "We talked about the quokka census for long.",
            200,
        ),
        mail("a:3", "Other", "Nothing.", 300),
    ])?;
    b.add_user_note(&NoteDraft {
        title: "Quokka ideas".into(),
        body: "**Census** next week".into(),
        tags: vec!["field".into()],
        ..Default::default()
    })?;
    b.save_contact(Card {
        uid: "c1".into(),
        name: "Quentin Okka".into(),
        emails: vec!["q@example.com".into()],
        note: "Runs the quokka census".into(),
        ..Default::default()
    })?;
    let found = search(&b, "quokka census", &Scope::new(10))?;
    assert_eq!(found.count(Kind::Mail), 2);
    assert_eq!(found.count(Kind::Note), 1);
    assert_eq!(found.count(Kind::Contact), 1);
    // The subject's match first among mail.
    let mail_titles: Vec<&str> = found
        .hits
        .iter()
        .filter(|h| h.kind == Kind::Mail)
        .map(|h| h.title.text.as_str())
        .collect();
    assert_eq!(mail_titles, ["Quokka census", "Lunch"]);
    // A message found by its text shows the text around the words.
    let lunch = found.hits.iter().find(|h| h.title.text == "Lunch").unwrap();
    assert!(
        lunch.snippet.text.contains("quokka census"),
        "{:?}",
        lunch.snippet
    );
    assert!(!lunch.snippet.marks.is_empty());
    // A note's text without its Markdown.
    let note = found.hits.iter().find(|h| h.kind == Kind::Note).unwrap();
    assert_eq!(note.snippet.text, "Census next week");
    let contact = found.hits.iter().find(|h| h.kind == Kind::Contact).unwrap();
    assert_eq!(contact.title.text, "Quentin Okka");
    assert!(contact.snippet.text.contains("quokka census"));
    // Only some kinds, and only some accounts' mail.
    let mut scope = Scope::new(10);
    scope.kinds = vec![Kind::Note];
    assert_eq!(search(&b, "quokka", &scope)?.hits.len(), 1);
    let mut scope = Scope::new(10);
    scope.accounts = Some(HashSet::from(["b".to_string()]));
    assert_eq!(search(&b, "quokka", &scope)?.count(Kind::Mail), 0);
    assert!(search(&b, "  ", &Scope::new(10))?.hits.is_empty());
    drop(b);
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}
