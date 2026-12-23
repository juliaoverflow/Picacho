//! What one message may unpack to, and what is listed where a part isn't
//! unpacked, or what it says isn't shown.
use super::*;
use crate::manage::model::{Account, Folder, Mail, Provider};
use crate::sync::mime::mac::tests::hqx_file;
use crate::sync::mime::tnef::tests::{Tnef, text_property};
use crate::sync::mime::{parse_message, part_bytes};
use base64::Engine as _;

fn read(raw: &[u8]) -> Mail {
    let a = Account::new(Provider::Imap);
    parse_message(raw, &a, "id", Folder::Inbox, "INBOX", 1).unwrap()
}
fn names(m: &Mail) -> Vec<&str> {
    m.attachments().iter().map(|a| a.name.as_str()).collect()
}
fn mixed(parts: &[String]) -> Vec<u8> {
    let mut out =
        "Subject: x\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=b\r\n\r\n"
            .to_owned();
    for part in parts {
        out.push_str(&format!("--b\r\n{part}\r\n"));
    }
    out.push_str("--b--\r\n");
    out.into_bytes()
}
fn encoded(ctype: &str, bytes: &[u8]) -> String {
    format!(
        "Content-Type: {ctype}\r\nContent-Transfer-Encoding: base64\r\n\r\n{}",
        base64::engine::general_purpose::STANDARD.encode(bytes)
    )
}
/// Each listed file gives the bytes its size says.
fn check(raw: &[u8], m: &Mail) {
    let parsed = mailparse::parse_mail(raw).unwrap();
    for a in m.attachments() {
        let bytes = part_bytes(&parsed, a.part).unwrap();
        assert!(bytes.len().abs_diff(a.size) <= 2, "{}", a.name);
    }
}

/// Files are counted over the message, not over each part: past the most,
/// a part is left as it came, its numbers and the others' the same.
#[test]
fn a_message_unpacks_so_many_files_in_all() {
    let texts = vec![
        format!(
            "Content-Type: text/plain\r\n\r\n{}",
            "begin 644 a\r\n!``\r\n`\r\nend\r\n".repeat(200)
        );
        40
    ];
    let raw = mixed(&texts);
    let m = read(&raw);
    assert_eq!(m.attachments().len(), 400);
    // What isn't unpacked is still there to read.
    assert!(m.body.as_deref().unwrap().contains("begin 644 a"));
    check(&raw, &m);
    let mut stream = Tnef::new(1252);
    for _ in 0..200 {
        stream = stream.plain_file(b"n.txt", b"n");
    }
    let raw = mixed(&vec![
        encoded(
            "application/ms-tnef; name=winmail.dat",
            &stream.build()
        );
        10
    ]);
    let m = read(&raw);
    let whole = names(&m).iter().filter(|n| **n == "winmail.dat").count();
    assert_eq!((m.attachments().len(), whole), (408, 8));
    check(&raw, &m);
}

/// BinHex writes repeated bytes in next to nothing: what a message's files
/// decode to is counted by what they say they hold.
#[test]
fn a_message_decodes_so_much_binhex_in_all() {
    let one = mac::MAX_DECODED / 5 * 2;
    let file = String::from_utf8(hqx_file(b"zeros", b"BINA", &vec![0; one])).unwrap();
    assert!(file.len() * 20 < one);
    let part = format!("Content-Type: application/mac-binhex40; name=z.hqx\r\n\r\n{file}");
    let raw = mixed(&vec![part; 5]);
    let m = read(&raw);
    assert_eq!(names(&m), ["zeros", "zeros", "z.hqx", "z.hqx", "z.hqx"]);
    check(&raw, &m);
    // Nor in a part that is sent in uuencode, or packed in another.
    let stream = Tnef::new(1252)
        .plain_file(b"z.hqx", file.as_bytes())
        .build();
    let raw = mixed(&[encoded("application/ms-tnef; name=winmail.dat", &stream)]);
    let m = read(&raw);
    assert_eq!(names(&m), ["z.hqx"]);
    check(&raw, &m);
}

/// The text in winmail.dat is shown, or winmail.dat is listed: also where
/// the message says something after it, and whatever the part's type.
#[test]
fn a_text_only_winmail_dat_has_never_vanishes() {
    let footer = "Content-Type: text/plain\r\n\r\nUnsubscribe here.".to_owned();
    let ctype = "application/ms-tnef; name=winmail.dat";
    let text = Tnef::new(1252).message(&[text_property(0x1000, "The body")]);
    let raw = mixed(&[encoded(ctype, &text.clone().build()), footer.clone()]);
    let m = read(&raw);
    assert_eq!(m.body.as_deref(), Some("Unsubscribe here."));
    assert_eq!(names(&m), ["winmail.dat"]);
    check(&raw, &m);
    // Beside a file, in its place among the others.
    let with_file = text.clone().plain_file(b"a.txt", b"first").build();
    let raw = mixed(&[
        encoded(ctype, &with_file),
        footer.clone(),
        encoded("image/png; name=b.png", b"png"),
    ]);
    let m = read(&raw);
    assert_eq!(names(&m), ["a.txt", "winmail.dat", "b.png"]);
    check(&raw, &m);
    // Said by the message as well, there's nothing to miss.
    let raw = mixed(&[
        encoded(ctype, &with_file),
        "Content-Type: text/plain\r\n\r\nThe body".into(),
    ]);
    assert_eq!(names(&read(&raw)), ["a.txt"]);

    let html = Tnef::new(1252).message(&[text_property(0x1013, "<p>Rich</p>")]);
    let raw = mixed(&[encoded("text/plain; name=winmail.dat", &html.build())]);
    let m = read(&raw);
    assert_eq!(m.html.as_deref(), Some("<p>Rich</p>"));
    assert!(m.attachments().is_empty());
}

/// A text winmail.dat has beside one the message says first, or beside
/// another winmail.dat's: what isn't shown is listed.
#[test]
fn a_text_after_the_messages_own_never_vanishes() {
    let ctype = "application/ms-tnef; name=winmail.dat";
    let stream = |text: &str| {
        Tnef::new(1252)
            .message(&[text_property(0x1000, text)])
            .plain_file(b"a.txt", b"first")
            .build()
    };
    let notice = |text: &str| format!("Content-Type: text/plain\r\n\r\n{text}");
    let raw = mixed(&[
        notice("This is the list."),
        encoded(ctype, &stream("The terms are strict.")),
    ]);
    let m = read(&raw);
    assert_eq!(names(&m), ["a.txt", "winmail.dat"]);
    check(&raw, &m);
    // The same words, set otherwise, are said.
    let raw = mixed(&[
        notice("* The terms\r\nare <https://example.org> strict."),
        encoded(ctype, &stream("The terms are strict.")),
    ]);
    assert_eq!(names(&read(&raw)), ["a.txt"]);
    let raw = mixed(&[
        encoded(ctype, &stream("First text")),
        encoded(ctype, &stream("Second text")),
    ]);
    let m = read(&raw);
    assert_eq!(m.body.as_deref().map(str::trim), Some("First text"));
    assert_eq!(names(&m), ["a.txt", "a.txt", "winmail.dat"]);
}

/// BinHex is counted over all of a multilingual message's versions.
#[test]
fn versions_in_other_languages_share_the_binhex_limit() {
    let one = mac::MAX_DECODED / 5 * 2;
    let file = String::from_utf8(hqx_file(b"zeros", b"BINA", &vec![0; one])).unwrap();
    let hqx = format!("Content-Type: application/mac-binhex40; name=z.hqx\r\n\r\n{file}");
    let mut raw = "Subject: x\r\nMIME-Version: 1.0\r\nContent-Type: multipart/multilingual; boundary=m\r\n\r\n--m\r\nContent-Type: text/plain\r\n\r\nHi\r\n".to_owned();
    for language in ["en", "es", "de", "ja", "fr"] {
        raw.push_str(&format!("--m\r\nContent-Language: {language}\r\nContent-Type: message/rfc822\r\n\r\nSubject: s\r\nMIME-Version: 1.0\r\n{hqx}\r\n"));
    }
    raw.push_str("--m--\r\n");
    let parsed = mailparse::parse_mail(raw.as_bytes()).unwrap();
    let mut found = Content::default();
    super::super::read_content(
        &parsed,
        true,
        ReadAs::default(),
        0,
        &|_, i| Some(i),
        &mut found,
    );
    assert!(found.decoded <= mac::MAX_DECODED, "{}", found.decoded);
    assert!(found.decoded > 0);
}

/// A linked file says where it is beside its name, in HTML too.
#[test]
fn a_link_says_its_host() {
    let mut content = Content {
        html: Some("<p>Hi</p>".into()),
        ..Content::default()
    };
    let link = (
        "https://bank.com/a.pdf".to_owned(),
        "https://evil.example/x".to_owned(),
    );
    add_links(&[link], &mut content);
    let html = content.html.unwrap();
    assert!(
        html.ends_with("https://bank.com/a.pdf</a> (evil.example)</p>"),
        "{html}"
    );
}
