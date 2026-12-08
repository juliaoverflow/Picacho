use super::*;
use std::prelude::v1::test;

/// No conversation split or merged by hand.
fn none() -> ThreadOverrides {
    ThreadOverrides::default()
}

fn mail(id: &str, subject: &str, message_id: &str, references: &str, date: i64) -> Mail {
    let mut m = Mail {
        id: id.into(),
        account: "acct".into(),
        subject: subject.into(),
        message_id: message_id.into(),
        date,
        ..Default::default()
    };
    m.set_references(references);
    m
}

#[test]
fn conversation_subjects_ignore_prefixes() {
    assert_eq!(conversation_subject("Re: RE: Fwd: Plans"), "plans");
    assert_eq!(conversation_subject("AW: Plans"), "plans");
    assert_eq!(conversation_subject("Re[2]: Plans"), "plans");
    assert_eq!(conversation_subject("Reading list"), "reading list");
    assert_eq!(conversation_subject("RÉF : x"), "réf : x");
    assert_eq!(conversation_subject("RÉF: Équipe"), "équipe");
    assert_eq!(conversation_subject("Re (3): Plans "), "plans");
    assert_eq!(
        conversation_subject("Re[2] no colon here at all"),
        "re[2] no colon here at all"
    );
}

/// The stem borrows the subject as written; replies are told by a prefix
/// taken off; subjects compare in any case.
#[test]
fn subject_stems_compare_in_any_case() {
    assert_eq!(subject_stem("  Re: FWD: Plans B "), "Plans B");
    assert!(has_reply_prefix("Re: Plans"));
    assert!(!has_reply_prefix(" Plans "));
    assert!(same_subject("Plans B", "plans b"));
    assert!(same_subject("ÉQUIPE", "équipe"));
    assert!(!same_subject("Plans", "Plans B"));
    assert!(may_be_conversation("Re: Équipe", "ÉQUIPE"));
}

/// The quick check never rules out a subject that matches.
#[test]
fn the_quick_subject_check_keeps_every_match() {
    let subjects = [
        "Plans",
        "Re: Plans",
        "  RE:  fwd: PLANS  ",
        "Re[2]: Plans",
        "Re (3): plans",
        "AW: Plans",
        "Réf: Plans",
        "Re: Café plans",
        "Re: CAFÉ PLANS",
        "Plans B",
        "Other plans",
        "Re: ",
        "",
        "Re: İstanbul",
        "Re: KK plans",
        "Re: ΣΟΦΙΑΣ",
        "σοφιας",
        "🎁 Sale!",
        "Re: 🎁 SALE!",
        "Fwd: Café",
        "cafÉ",
        "Straße",
        "STRASSE",
    ];
    for subject in subjects {
        for other in subjects {
            let key = conversation_subject(other);
            if conversation_subject(subject) == key {
                assert!(may_be_conversation(subject, &key), "{subject:?} / {key:?}");
            }
        }
    }
    assert!(!may_be_conversation("Re: Lunch", "plans"));
    assert!(!may_be_conversation("Plans B", "plans"));
    // Text that isn't ASCII is ruled out too, without lowercasing it whole.
    assert!(!may_be_conversation("🎁 Sale ends", "🎁 sale!"));
    assert!(may_be_conversation("RE: 🎁 SALE!", "🎁 sale!"));
}

#[test]
fn a_conversation_gathers_replies_oldest_first() {
    let messages = [
        mail("3", "Re: Plans", "<c@x>", "<a@x> <b@x>", 300),
        mail("other", "Plans", "<o@x>", "", 50),
        mail("1", "Plans", "<a@x>", "", 100),
        mail("2", "Re: Plans", "<b@x>", "<a@x>", 200),
        // The same message under another label shows once.
        mail("2-copy", "Re: Plans", "<b@x>", "<a@x>", 200),
        mail("lunch", "Lunch", "<l@x>", "", 250),
    ];
    let rows = conversation(
        &crate::manage::model::refs(&messages),
        &messages[0],
        &none(),
    );
    let ids: Vec<&str> = rows.iter().map(|&i| messages[i].id.as_str()).collect();
    // A message with the subject joins a reply's conversation by subject
    // (one of the two is a reply), and copies count once.
    assert_eq!(ids, ["other", "1", "2", "3"]);
    let rows = conversation(
        &crate::manage::model::refs(&messages),
        &messages[5],
        &none(),
    );
    assert_eq!(rows, [5]);
}

#[test]
fn server_thread_ids_settle_it() {
    let mut a = mail("a", "Report", "<a@x>", "", 1);
    let mut b = mail("b", "Re: Report", "<b@x>", "<a@x>", 2);
    a.set_thread_id("T1");
    b.set_thread_id("T2");
    let messages = [a, b];
    // Gmail's thread ids differ: other conversations, references aside.
    assert_eq!(
        conversation(
            &crate::manage::model::refs(&messages),
            &messages[0],
            &none()
        ),
        [0]
    );
}

/// Replies are listed under what they answer, depth first, oldest first.
#[test]
fn a_conversation_is_arranged_by_replies() {
    let messages = [
        mail("root", "Plans", "<a@x>", "", 100),
        mail("b", "Re: Plans", "<b@x>", "<a@x>", 200),
        mail("c", "Re: Plans", "<c@x>", "<a@x>", 300),
        // Answers b, though c came between.
        mail("d", "Re: Plans", "<d@x>", "<a@x> <b@x>", 400),
        // Its parent (<gone@x>) wasn't loaded: under the nearest that was.
        mail("e", "Re: Plans", "<e@x>", "<a@x> <c@x> <gone@x>", 500),
        // Joined by subject alone: a branch of its own.
        mail("f", "Re: Plans", "<f@x>", "", 600),
    ];
    let rows: Vec<usize> = (0..messages.len()).collect();
    let tree = reply_tree(&crate::manage::model::refs(&messages), &rows);
    let shown: Vec<(&str, usize)> = tree
        .iter()
        .map(|r| (messages[r.index].id.as_str(), r.depth))
        .collect();
    assert_eq!(
        shown,
        [
            ("root", 0),
            ("b", 1),
            ("d", 2),
            ("c", 1),
            ("e", 2),
            ("f", 0)
        ]
    );
    assert_eq!(tree[2].parent, Some(1));
    assert_eq!(tree[0].parent, None);
}

/// References that loop list each message once; a deep chain doesn't
/// recurse.
#[test]
fn looping_references_and_deep_chains() {
    let messages = [
        mail("a", "Loop", "<a@x>", "<b@x>", 1),
        mail("b", "Re: Loop", "<b@x>", "<a@x>", 2),
        mail("self", "Re: Loop", "<s@x>", "<s@x>", 3),
    ];
    let rows: Vec<usize> = (0..messages.len()).collect();
    let tree = reply_tree(&crate::manage::model::refs(&messages), &rows);
    let shown: Vec<(&str, usize)> = tree
        .iter()
        .map(|r| (messages[r.index].id.as_str(), r.depth))
        .collect();
    assert_eq!(shown, [("self", 0), ("a", 0), ("b", 1)]);
    let chain: Vec<Mail> = (0..20_000)
        .map(|i| {
            let refs = if i == 0 {
                String::new()
            } else {
                format!("<{}@x>", i - 1)
            };
            mail(&i.to_string(), "Chain", &format!("<{i}@x>"), &refs, i)
        })
        .collect();
    let rows: Vec<usize> = (0..chain.len()).collect();
    let tree = reply_tree(&crate::manage::model::refs(&chain), &rows);
    assert_eq!(tree.len(), 20_000);
    assert_eq!(tree.last().unwrap().depth, 19_999);
}
