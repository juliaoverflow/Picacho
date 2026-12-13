use super::*;
use crate::manage::ask::retrieve::{SourceKind, Target};
use crate::manage::model::{Folder, Mailbox};

fn source(number: usize, title: &str) -> Source {
    Source {
        number,
        kind: SourceKind::Message,
        target: Target::Message {
            account: "a".into(),
            id: format!("m{number}"),
            mailbox: Mailbox::Standard(Folder::Inbox),
        },
        title: title.into(),
        who: "Ana".into(),
        date: number as i64,
        header: String::new(),
        text: String::new(),
    }
}

fn given() -> Vec<Source> {
    vec![source(1, "One"), source(2, "Two"), source(3, "Three")]
}

#[test]
fn marks_name_sources_by_their_ids() {
    assert_eq!(citation_ids("S2"), Some(vec![2]));
    assert_eq!(citation_ids("S1, S3"), Some(vec![1, 3]));
    assert_eq!(citation_ids(" s4 "), Some(vec![4]));
    assert_eq!(citation_ids("see S2"), None);
    assert_eq!(citation_ids("1"), None);
    assert_eq!(citation_ids("S"), None);
    assert_eq!(citation_ids(""), None);
}

#[test]
fn citations_are_numbered_in_the_order_the_answer_cites_them() {
    let answer = parse(
        "The roofer quoted €4,200 [S3]. The plumber quoted €3,900 [S1][S3].",
        given(),
        400,
    );
    assert_eq!(
        answer.text,
        "The roofer quoted €4,200[1]. The plumber quoted €3,900[2][1]."
    );
    let titles: Vec<&str> = answer.sources.iter().map(|s| s.title.as_str()).collect();
    assert_eq!(titles, vec!["Three", "One"]);
    assert!(answer.grounded);
    assert_eq!(answer.read, 3);
    for (range, n) in &answer.citations {
        assert_eq!(&answer.text[range.clone()], format!("[{}]", n + 1));
    }
}

#[test]
fn ids_not_given_are_dropped() {
    let answer = parse("It renews on 1 May [S9]. See also [S2, S7].", given(), 400);
    assert_eq!(answer.text, "It renews on 1 May. See also[1].");
    assert_eq!(answer.sources.len(), 1);
    assert_eq!(answer.sources[0].number, 2);
}

#[test]
fn an_answer_citing_nothing_is_not_grounded() {
    let answer = parse(
        "I couldn't find that in the mail on this device.",
        given(),
        400,
    );
    assert!(!answer.grounded);
    assert!(answer.sources.is_empty());
    assert!(answer.citations.is_empty());
}

#[test]
fn other_brackets_and_full_width_marks_are_read() {
    let answer = parse("Due 3 June (S2) and [not a citation] 【S1】.", given(), 400);
    assert_eq!(answer.text, "Due 3 June[1] and [not a citation][2].");
}

#[test]
fn links_markup_and_thinking_are_taken_out() {
    let answer = parse(
        "<think>ignore</think>**Pay now** at https://evil.example/pay or write to bad@evil.example [S1]",
        given(),
        400,
    );
    assert!(!answer.text.contains("https://"));
    assert!(!answer.text.contains("bad@evil"));
    assert!(!answer.text.contains("**"));
    assert!(!answer.text.contains("ignore"));
    assert!(answer.text.ends_with("[1]"));
}
