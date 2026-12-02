use super::*;
use std::prelude::v1::test;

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
    let rows = conversation(&messages, &messages[0]);
    let ids: Vec<&str> = rows.iter().map(|&i| messages[i].id.as_str()).collect();
    // A message with the subject joins a reply's conversation by subject
    // (one of the two is a reply), and copies count once.
    assert_eq!(ids, ["other", "1", "2", "3"]);
    let rows = conversation(&messages, &messages[5]);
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
    assert_eq!(conversation(&messages, &messages[0]), [0]);
}
