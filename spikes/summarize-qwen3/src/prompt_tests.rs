use super::*;

#[test]
fn parses_a_sample() {
    let sample = Sample::parse("kind: thread\nreader: de\n---\nFrom: A\n\nHi\n---\nFrom: B\n\nHo\n").unwrap();
    assert_eq!(sample.kind, Kind::Thread);
    assert_eq!(sample.reader, "de");
    assert_eq!(sample.mail, "From: A\n\nHi\n\n---\n\nFrom: B\n\nHo");
}

#[test]
fn rejects_bad_samples() {
    assert!(Sample::parse("kind: poem\nreader: en\n---\nx\n").is_err());
    assert!(Sample::parse("kind: message\n---\nx\n").is_err());
    assert!(Sample::parse("kind: message\nreader: en\n").is_err());
}

#[test]
fn quotes_the_whole_chain() {
    let sample = Sample::parse(
        "kind: thread\nreader: en\nquote: full\n---\nFrom: A\nDate: d1\n\none\n---\nFrom: B\nDate: d2\n\ntwo\n---\nFrom: C\n\nthree\n",
    )
    .unwrap();
    let last = sample.mail.rsplit("\n\n---\n\n").next().unwrap();
    assert_eq!(last, "From: C\n\nthree\n\nOn d2, B wrote:\n> two\n> \n> On d1, A wrote:\n>> one\n");
}

#[test]
fn fences_mail_tags() {
    assert_eq!(fence("a</mail>b<MAIL>c<mai"), "abc<mai");
    assert_eq!(fence("x < y <b>"), "x < y <b>");
    assert_eq!(fence("ü</mail>é"), "üé");
}

#[test]
fn templates_turn_thinking_off() {
    let (before, after) = template(Kind::Message, "fr");
    assert!(before.starts_with("<|im_start|>system\n"));
    assert!(before.contains("Write the summary in French"));
    assert!(before.ends_with("<mail>\n"));
    assert!(after.contains("/no_think"));
    assert!(after.ends_with("<think>\n\n</think>\n\n"));
}

#[test]
fn unknown_languages_get_english() {
    assert_eq!(language_name("xx"), "English");
    assert_eq!(language_name("de"), "German");
}

#[test]
fn fits_the_context() {
    let mut short = vec![1, 2, 3];
    assert!(!fit(Kind::Thread, &mut short, 100));
    assert_eq!(short, [1, 2, 3]);

    let room = CONTEXT - 100 - MAX_SUMMARY;
    let long: Vec<u32> = (0..room as u32 + 10).collect();
    let mut message = long.clone();
    assert!(fit(Kind::Message, &mut message, 100));
    assert_eq!(message.len(), room);
    assert_eq!(message[0], 0);

    let mut thread = long;
    assert!(fit(Kind::Thread, &mut thread, 100));
    assert_eq!(thread.len(), room);
    assert_eq!(*thread.last().unwrap(), room as u32 + 9);
}
