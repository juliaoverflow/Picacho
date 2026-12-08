use super::script::{self, Script, body_text, clean, language_tag, one_line, word_at};
use super::*;
use crate::manage::model::{Folder, Mail};

fn texts(script: &Script) -> Vec<&str> {
    script.utterances.iter().map(|u| u.text.as_str()).collect()
}

#[test]
fn speeds_step_within_what_is_offered() {
    assert_eq!(Rate::default(), Rate::NORMAL);
    assert_eq!(Rate::NORMAL.faster(), Rate::new(125));
    assert_eq!(Rate::NORMAL.slower(), Rate::new(75));
    assert_eq!(Rate::new(300).faster(), Rate::new(300));
    assert_eq!(Rate::new(50).slower(), Rate::new(50));
    // Between steps (set by hand, or by a later version): to the next one.
    assert_eq!(Rate::new(110).faster(), Rate::new(125));
    assert_eq!(Rate::new(110).slower(), Rate::NORMAL);
    // Out of range: held to it.
    assert_eq!(Rate::new(10), Rate::new(50));
    assert_eq!(Rate::new(9000).hundredths(), 300);
    assert!((Rate::new(150).factor() - 1.5).abs() < f32::EPSILON);
}

#[test]
fn speeds_are_labelled_with_as_few_decimals_as_they_need() {
    crate::i18n::in_language("en", || {
        assert_eq!(Rate::NORMAL.label(), "1×");
        assert_eq!(Rate::new(150).label(), "1.5×");
        assert_eq!(Rate::new(125).label(), "1.25×");
        assert_eq!(Rate::new(50).label(), "0.5×");
    });
    crate::i18n::in_language("de", || assert_eq!(Rate::new(175).label(), "1,75×"));
}

#[test]
fn settings_are_kept_and_read_back_holding_the_speed_to_its_range() {
    let settings: Settings = serde_json::from_str(r#"{"rate":4000,"quoted":true}"#).unwrap();
    assert_eq!(settings.rate, Rate::new(300));
    assert!(settings.quoted);
    let settings: Settings = serde_json::from_str("{}").unwrap();
    assert_eq!(settings, Settings::default());
    assert_eq!(
        serde_json::to_string(&Settings {
            rate: Rate::new(150),
            quoted: false
        })
        .unwrap(),
        r#"{"rate":150,"quoted":false}"#
    );
}

#[test]
fn links_are_named_by_their_site() {
    crate::i18n::in_language("en", links_in_english);
}

fn links_in_english() {
    assert_eq!(
        clean("See https://www.example.com/a/b?c=d#e for more."),
        "See link to example.com for more."
    );
    assert_eq!(
        clean("Read it at www.Example.org/path."),
        "Read it at link to example.org."
    );
    assert_eq!(
        clean("<https://news.example.net/x>, then"),
        "link to news.example.net, then"
    );
    assert_eq!(clean("(www.example.com)"), "(link to example.com)");
    // Not a link that can be parsed: left out rather than spelled.
    assert_eq!(clean("broken http://:80/x here"), "broken here");
}

#[test]
fn rules_codes_and_invisible_marks_are_left_out() {
    assert_eq!(clean("Hi\n---------\nthere"), "Hi there");
    assert_eq!(clean("= = ====== end"), "= = end");
    assert_eq!(clean("Wow!!!!"), "Wow");
    assert_eq!(clean("a\u{200B}b\u{2068}c\u{2069} d\u{00AD}e"), "abc de");
    assert_eq!(
        clean("Your code: a8F3kQ9zX2mN7pL4vB6cR1tY5wE0uI8oP3sDk2J9 and more"),
        "Your code: and more"
    );
    // Long words are words.
    let long = "Donaudampfschifffahrtsgesellschaftskapitänsmütze";
    assert_eq!(clean(long), long);
    // Numbers stay: dates, prices, phone numbers.
    assert_eq!(clean("Call 555-0100 by 12/03."), "Call 555-0100 by 12/03.");
}

#[test]
fn prose_is_read_as_sentences_list_items_and_paragraphs() {
    let mut s = Script::new("t");
    s.prose(
        "Hi Ana,\n\nThe meeting moved to Friday. Bring the slides!\n\n- Milk\n- Eggs\n1. First\n2. Second",
        Some("en"),
    );
    assert_eq!(
        texts(&s),
        [
            "Hi Ana,",
            "The meeting moved to Friday.",
            "Bring the slides!",
            "Milk",
            "Eggs",
            "1. First",
            "2. Second"
        ]
    );
    assert!(
        s.utterances
            .iter()
            .all(|u| u.language.as_deref() == Some("en"))
    );
}

#[test]
fn lines_wrapped_by_a_mailer_are_joined_and_short_lines_kept_apart() {
    let mut s = Script::new("t");
    s.prose(
        "This sentence was wrapped by a plain text mailer at about\nseventy characters, as they do.\nOrder #123\nShipped today",
        None,
    );
    assert_eq!(
        texts(&s),
        [
            "This sentence was wrapped by a plain text mailer at about seventy characters, as they do.",
            "Order #123",
            "Shipped today"
        ]
    );
}

#[test]
fn fragments_go_with_the_next_sentence() {
    let mut s = Script::new("t");
    s.line("Hi! I have news. See you.", None);
    assert_eq!(texts(&s), ["Hi! I have news.", "See you."]);
    let mut s = Script::new("t");
    s.line("It works. A.", None);
    assert_eq!(texts(&s), ["It works. A."]);
}

#[test]
fn long_sentences_are_cut_at_a_comma_or_a_space() {
    let clause = "word ".repeat(40);
    let sentence = format!("{}, {}", clause.trim(), clause.trim());
    let mut s = Script::new("t");
    s.line(&sentence, None);
    assert!(s.len() >= 2);
    assert!(
        s.utterances
            .iter()
            .all(|u| u.text.chars().count() <= script::UTTERANCE_CHARS)
    );
    assert!(s.utterances[0].text.ends_with(','));
    // Text without spaces is cut where it must be.
    let japanese = "あ".repeat(script::UTTERANCE_CHARS * 2 + 10);
    let mut s = Script::new("t");
    s.line(&japanese, Some("ja"));
    assert_eq!(s.len(), 3);
    assert_eq!(
        s.utterances[0].text.chars().count(),
        script::UTTERANCE_CHARS
    );
    assert_eq!(
        s.utterances
            .iter()
            .map(|u| u.text.as_str())
            .collect::<String>(),
        japanese
    );
}

#[test]
fn sentences_of_scripts_without_spaces_are_found() {
    let mut s = Script::new("t");
    s.line("今日は晴れです。明日は雨でしょう。", Some("ja"));
    assert_eq!(texts(&s), ["今日は晴れです。", "明日は雨でしょう。"]);
}

#[test]
fn a_script_is_held_to_its_bounds_and_says_so() {
    let mut s = Script::new("t");
    let sentence = format!("{}.", "word ".repeat(50).trim());
    for _ in 0..(script::SCRIPT_BYTES / sentence.len() + 10) {
        s.line(&sentence, None);
    }
    assert!(s.cut);
    let kept: usize = s.utterances.iter().map(|u| u.text.len()).sum();
    assert!(kept <= script::SCRIPT_BYTES);
    s.finish(Some("en"));
    let last = s.utterances.last().unwrap();
    assert_eq!(last.text, clean(t!("read-aloud-cut")));
    assert_eq!(last.language.as_deref(), Some("en"));
    let mut s = Script::new("t");
    for i in 0..script::UTTERANCES + 5 {
        s.line(&format!("Line {i}."), None);
    }
    assert_eq!(s.len(), script::UTTERANCES);
}

#[test]
fn nothing_speakable_is_left_out() {
    let mut s = Script::new("t");
    s.prose("...\n\n— — —\n\n🎉\n\n* * *", None);
    assert_eq!(texts(&s), ["🎉"]);
}

#[test]
fn titles_and_languages_are_cleaned() {
    let long = "x".repeat(400);
    assert!(one_line(&long, 160).chars().count() <= 161);
    assert_eq!(Script::new("  Re:\n Lunch\t ").title, "Re: Lunch");
    assert_eq!(language_tag("de"), Some("de".into()));
    assert_eq!(language_tag("pt_BR"), Some("pt-BR".into()));
    assert_eq!(language_tag("zh-Hant-TW"), Some("zh-Hant-TW".into()));
    assert_eq!(language_tag("en\nSET"), None);
    assert_eq!(language_tag("x"), None);
    assert_eq!(language_tag("12"), None);
    assert_eq!(language_tag("en-"), None);
    assert_eq!(language_tag(&"a".repeat(20)), None);
}

#[test]
fn words_are_found_from_where_they_start() {
    assert_eq!(word_at("Hello there", 6), Some((6, 11)));
    assert_eq!(word_at("Hello there", 0), Some((0, 5)));
    assert_eq!(word_at("Hello", 9), None);
    assert_eq!(word_at("añb", 2), None, "not on a character's start");
    let long = "x".repeat(200);
    assert_eq!(word_at(&long, 0), Some((0, 64)));
}

fn mail(subject: &str, body: &str) -> Mail {
    Mail {
        id: "m1".into(),
        sender: "Ana Silva".into(),
        from: "ana@example.org".into(),
        subject: subject.into(),
        date: 1_764_000_000,
        body: body.into(),
        folder: Folder::Inbox,
        ..Default::default()
    }
}

#[test]
fn a_message_is_read_with_its_sender_subject_date_and_new_text() {
    crate::i18n::in_language("en", || {
        let m = mail(
            "Lunch",
            "Thursday works for me. See you there.\n\nAna\n-- \nAna Silva\nExample Corp\n\nOn Mon, Bo wrote:\n> Can we meet?\n",
        );
        let s = script::message(&m, false);
        let all = texts(&s);
        assert_eq!(s.title, "Lunch");
        assert_eq!(all[0], "From Ana Silva.");
        assert_eq!(all[1], "Subject: Lunch.");
        assert!(all[2].starts_with("Received "), "{all:?}");
        assert!(all.contains(&"Thursday works for me."));
        assert!(all.contains(&"See you there."));
        assert!(!all.iter().any(|t| t.contains("Can we meet")), "{all:?}");
        assert!(!all.iter().any(|t| t.contains("Example Corp")), "{all:?}");
        // The headers in the interface's language, the text in its own.
        assert_eq!(s.utterances[0].language.as_deref(), Some("en"));

        let s = script::message(&m, true);
        assert!(texts(&s).iter().any(|t| t.contains("Can we meet")));
    });
}

#[test]
fn a_message_in_another_language_is_read_by_its_voice() {
    let m = mail(
        "Treffen",
        "Hallo Ana, wir treffen uns morgen um zehn Uhr im Büro. Bitte bring die Unterlagen mit, damit wir alles besprechen können.",
    );
    let s = script::message(&m, false);
    let body = s
        .utterances
        .iter()
        .find(|u| u.text.starts_with("Hallo"))
        .unwrap();
    assert_eq!(body.language.as_deref(), Some("de"));
}

#[test]
fn html_is_read_as_shown_without_its_quote() {
    let mut m = mail("Hi", "");
    m.html = crate::manage::model::OptText::from(Some(
        "<html><head><style>p{color:red}</style><script>alert(1)</script></head><body>\
         <p>Visit <a href='https://example.com/x'>https://example.com/x</a> today.</p>\
         <div class='gmail_quote'>On Monday Bo wrote: old text</div></body></html>"
            .into(),
    ));
    let text = body_text(&m, false);
    assert!(text.contains("today"), "{text}");
    assert!(!text.contains("old text"), "{text}");
    assert!(!text.contains("alert"), "{text}");
    assert!(!text.contains("color"), "{text}");
    let s = script::message(&m, false);
    assert!(texts(&s).contains(&"Visit link to example.com today."));
    assert!(body_text(&m, true).contains("old text"));
}

#[test]
fn a_message_only_quoting_is_read_whole() {
    let m = mail("Fwd", "> Forwarded words only\n> and more\n");
    let text = body_text(&m, false);
    assert!(text.contains("Forwarded words only"), "{text}");
    assert!(!text.contains('>'));
}

#[test]
fn an_empty_message_says_so_and_a_sent_one_says_when_it_was_sent() {
    crate::i18n::in_language("en", || {
        let mut m = mail("", "");
        m.folder = Folder::Sent;
        m.sender.clear();
        let s = script::message(&m, false);
        let all = texts(&s);
        assert_eq!(s.title, "No subject");
        assert_eq!(all[0], "From ana@example.org.");
        assert!(all.contains(&"No subject"));
        assert!(all.iter().any(|t| t.starts_with("Sent ")), "{all:?}");
        assert_eq!(all.last(), Some(&"This message has no text."));
    });
}

#[test]
fn availability_is_told_without_starting_anything() {
    // Whatever this computer has, asking is quick and doesn't fail.
    let started = std::time::Instant::now();
    let _ = availability();
    assert!(started.elapsed() < std::time::Duration::from_secs(2));
}
