use crate::manage::model::{Account, Folder, Mail, Provider};
use crate::sync::mime::strip::{Removal, Stripped, strip};
use crate::sync::mime::tnef::tests::{Tnef, carrying, rtf, text_property};
use crate::sync::mime::{parse_message, part_bytes};

const TNEF: &str = "application/ms-tnef; name=\"winmail.dat\"";

fn read(raw: &[u8]) -> Mail {
    let a = Account::new(Provider::Imap);
    parse_message(raw, &a, "id", Folder::Inbox, "INBOX", 1).unwrap()
}
fn names(m: &Mail) -> Vec<&str> {
    m.attachments().iter().map(|a| a.name.as_str()).collect()
}
/// `raw` without the attachments named.
fn without(raw: &[u8], gone: &[&str]) -> Stripped {
    let when = chrono::DateTime::parse_from_rfc3339("2026-11-29T10:30:00+01:00").unwrap();
    let m = read(raw);
    let removals: Vec<Removal> = m
        .attachments()
        .iter()
        .filter(|a| gone.contains(&a.name.as_str()))
        .map(|a| Removal {
            part: a.part,
            saved_as: None,
        })
        .collect();
    assert_eq!(removals.len(), gone.len());
    let out = strip(raw, &removals, &when).unwrap();
    assert_eq!(out.names, gone);
    let text = String::from_utf8_lossy(&out.raw);
    for name in gone {
        assert!(text.contains(&format!("Deleted: {name}")), "{text}");
    }
    out
}
fn bytes(raw: &[u8], m: &Mail, name: &str) -> Vec<u8> {
    let at = m.attachments().iter().find(|a| a.name == name).unwrap();
    part_bytes(&mailparse::parse_mail(raw).unwrap(), at.part).unwrap()
}

/// winmail.dat loses the file and nothing else: its other attributes are
/// the ones they were.
#[test]
fn a_file_goes_from_winmail_dat_alone() {
    let start = Tnef::new(1252).message(&[text_property(0x1000, "In here alone")]);
    let stream = start
        .clone()
        .plain_file(b"a.txt", b"first")
        .file(b"b.txt", b"second", &[text_property(0x3707, "b long.txt")])
        .plain_file(b"c.txt", b"third\r\n")
        .build();
    let raw = carrying(&stream, None, TNEF);
    let out = without(&raw, &["b long.txt"]);
    let m = read(&out.raw);
    assert_eq!(names(&m), ["a.txt", "c.txt"]);
    assert_eq!(bytes(&out.raw, &m, "c.txt"), b"third\r\n");
    assert_eq!(m.body.as_deref().map(str::trim), Some("In here alone"));
    let left = mailparse::parse_mail(&out.raw).unwrap();
    let mut leaves = Vec::new();
    crate::sync::mime::collect_leaves(&left, &mut leaves);
    let expected = start
        .clone()
        .plain_file(b"a.txt", b"first")
        .plain_file(b"c.txt", b"third\r\n")
        .build();
    assert_eq!(leaves[0].get_body_raw().unwrap(), expected);
    assert_eq!(leaves[0].ctype.params["name"], "winmail.dat");
    assert!(!out.unsigned);

    // All of them gone: the text only it has stays, and stays shown.
    let out = without(&out.raw, &["a.txt", "c.txt"]);
    let m = read(&out.raw);
    assert!(m.attachments().is_empty(), "{:?}", names(&m));
    assert_eq!(m.body.as_deref().map(str::trim), Some("In here alone"));
}

/// With nothing of use left in it, the part goes too; a text the message
/// says already is no use, another is.
#[test]
fn winmail_dat_goes_with_its_last_file_unless_its_needed() {
    for (rich, listed) in [
        (r"{\rtf1\ansi {\b See} attached.\par}", vec![]),
        (r"{\rtf1\ansi Something else\par}", vec!["winmail.dat"]),
    ] {
        let stream = Tnef::new(1252)
            .message(&[rtf(rich)])
            .plain_file(b"a.txt", b"first")
            .build();
        let raw = carrying(&stream, Some("See attached."), TNEF);
        let out = without(&raw, &["a.txt"]);
        let m = read(&out.raw);
        assert_eq!(names(&m), listed);
        assert_eq!(m.body.as_deref().map(str::trim), Some("See attached."));
    }
}

/// winmail.dat removed as itself (part of it couldn't be read): the text
/// shown from it stays, as the message's own.
#[test]
fn removing_the_part_keeps_a_text_only_it_has() {
    let stream = Tnef::new(1252)
        .message(&[text_property(0x1000, "Año nuevo")])
        .plain_file(b"a.txt", b"first")
        .build();
    let raw = carrying(&stream[..stream.len() - 5], None, TNEF);
    let m = read(&raw);
    assert_eq!(names(&m), ["winmail.dat"]);
    assert_eq!(m.body.as_deref().map(str::trim), Some("Año nuevo"));
    let out = without(&raw, &["winmail.dat"]);
    let m = read(&out.raw);
    assert!(m.attachments().is_empty());
    assert_eq!(m.body.as_deref().map(str::trim), Some("Año nuevo"));
}

/// All that a stream cut short lists, deleted at once: each has its note.
#[test]
fn winmail_dat_goes_with_the_files_listed_beside_it() {
    let stream = Tnef::new(1252)
        .plain_file(b"a.txt", b"first")
        .plain_file(b"b.txt", b"second")
        .build();
    let raw = carrying(&stream[..stream.len() - 5], Some("Hi"), TNEF);
    let out = without(&raw, &["a.txt", "winmail.dat"]);
    let m = read(&out.raw);
    assert!(m.attachments().is_empty());
    assert_eq!(m.body.as_deref().map(str::trim), Some("Hi"));
}

const CAT: &str = "begin 644 cat.txt\r\n#0V%T\r\n`\r\nend\r\n";
const DOG: &str = "begin 644 dog.txt\r\n#1&]G\r\n`\r\nend\r\n";

/// A uuencoded file's block goes; the text around it, and another file's
/// block, stay byte for byte.
#[test]
fn a_uuencoded_file_is_cut_from_the_text() {
    let headers = "From: Ana <ana@example.org>\r\nSubject: Pets\r\nX-Kept: yes\r\nContent-Type: text/plain; charset=iso-8859-1\r\n";
    let mut raw = format!("{headers}\r\nHello ").into_bytes();
    raw.push(0xE9);
    raw.extend(format!("\r\n\r\n{CAT}\r\nand\r\n\r\n{DOG}\r\nBye\r\n").bytes());
    assert_eq!(names(&read(&raw)), ["cat.txt", "dog.txt"]);
    let out = without(&raw, &["cat.txt"]);
    let m = read(&out.raw);
    assert_eq!(names(&m), ["dog.txt"]);
    assert_eq!(bytes(&out.raw, &m, "dog.txt"), b"Dog");
    assert_eq!(m.subject, "Pets");
    assert!(m.body.as_deref().unwrap().starts_with("Hello é\r\n\r\nand"));
    let text = String::from_utf8_lossy(&out.raw);
    assert!(text.starts_with("From: Ana <ana@example.org>\r\nSubject: Pets\r\nX-Kept: yes\r\n"));
    assert_eq!(text.matches("X-Kept").count(), 1);
    assert!(text.contains(DOG) && !text.contains("cat.txt\r\n#"));
    assert!(out.raw.windows(9).any(|w| w == b"Hello \xE9\r\n"));

    let both = without(&raw, &["cat.txt", "dog.txt"]);
    let m = read(&both.raw);
    assert!(m.attachments().is_empty());
    assert!(m.body.as_deref().unwrap().contains("Bye"));
}

/// In an encoded text, the same, however it was encoded.
#[test]
fn an_encoded_text_is_encoded_again() {
    use base64::Engine as _;
    let text = format!("Caf\u{e9}\r\n\r\n{CAT}\r\nBye\r\n");
    let encoded = base64::engine::general_purpose::STANDARD.encode(&text);
    let raw = format!(
        "Subject: x\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=b\r\n\r\n--b\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Transfer-Encoding: base64\r\n\r\n{encoded}\r\n--b\r\nContent-Type: text/plain; name=z.txt\r\n\r\nzed\r\n--b--\r\n"
    );
    let out = without(raw.as_bytes(), &["cat.txt"]);
    let m = read(&out.raw);
    assert_eq!(names(&m), ["z.txt"]);
    assert_eq!(m.body.as_deref(), Some("Café\r\n\r\nBye\r\n"));
    assert_eq!(bytes(&out.raw, &m, "z.txt"), b"zed");
}

/// Signed mail is unwrapped to what it signed, as for any attachment.
#[test]
fn a_signature_over_the_part_goes() {
    let raw = format!(
        "Subject: x\r\nMIME-Version: 1.0\r\nContent-Type: multipart/signed; protocol=\"application/pgp-signature\"; micalg=pgp-sha256; boundary=s\r\n\r\n--s\r\nContent-Type: text/plain\r\n\r\nHi\r\n\r\n{CAT}\r\n--s\r\nContent-Type: application/pgp-signature; name=signature.asc\r\n\r\nabc\r\n--s--\r\n"
    );
    let out = without(raw.as_bytes(), &["cat.txt"]);
    assert!(out.unsigned);
    let text = String::from_utf8(out.raw.clone()).unwrap();
    assert!(!text.contains("multipart/signed") && !text.contains("#0V%T"));
    let m = read(&out.raw);
    assert!(m.attachments().is_empty());
    assert_eq!(m.body.as_deref().map(str::trim), Some("Hi"));
}

/// A part made for a message never takes a boundary that one of the
/// message's starts: the parts around it would end there.
#[test]
fn boundaries_are_apart_from_the_messages() {
    let raw = format!(
        "Subject: x\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=a\r\n\r\n--a\r\nContent-Type: text/plain\r\n\r\nHi\r\n\r\n{CAT}\r\n{DOG}\r\n--a--\r\n"
    );
    for _ in 0..200 {
        let out = without(raw.as_bytes(), &["cat.txt"]);
        assert_eq!(names(&read(&out.raw)), ["dog.txt"]);
    }
}
