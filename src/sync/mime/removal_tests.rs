use super::*;
use crate::sync::mime::tnef::tests::{Tnef, text_property};
use base64::Engine as _;

const CAT: &str = "begin 644 cat.txt\r\n#0V%T\r\n`\r\nend\r\n";
const DOG: &str = "begin 644 dog.txt\r\n#1&]G\r\n`\r\nend\r\n";

fn winmail() -> Vec<u8> {
    Tnef::new(1252)
        .message(&[text_property(0x1000, "Only here")])
        .plain_file(b"a.txt", b"first")
        .plain_file(b"b.txt", b"second")
        .build()
}
fn base64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(bytes)
}
fn message(parts: &[&str]) -> String {
    let mut out =
        "Subject: Files\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=b\r\n\r\n"
            .to_owned();
    for part in parts {
        out.push_str(&format!("--b\r\n{part}\r\n"));
    }
    out + "--b--\r\n"
}
fn everything() -> String {
    message(&[
        &format!("Content-Type: text/plain\r\n\r\nHello\r\n{CAT}there\r\n{DOG}Bye"),
        "Content-Type: application/pdf; name=x.pdf\r\n\r\n%PDF-real",
        &format!(
            "Content-Type: application/ms-tnef; name=winmail.dat\r\nContent-Transfer-Encoding: base64\r\n\r\n{}",
            base64(&winmail())
        ),
        "Content-Type: image/png\r\nContent-ID: <p>\r\nContent-Disposition: inline\r\n\r\nPNG",
    ])
}
fn when() -> chrono::DateTime<chrono::FixedOffset> {
    chrono::DateTime::parse_from_rfc3339("2026-12-22T10:00:00Z").unwrap()
}
/// The pick of the one file holding `bytes`.
fn holding(raw: &str, bytes: &[u8]) -> Pick {
    let held = contents(&mailparse::parse_mail(raw.as_bytes()).unwrap());
    let holds = hash(bytes);
    let part = *held.iter().find(|(_, h)| **h == holds).unwrap().0;
    Pick {
        part,
        holds,
        saved_as: None,
    }
}

/// Only what holds the bytes chosen goes, whatever its number.
#[test]
fn a_file_goes_by_what_it_holds() {
    let raw = everything();
    for bytes in [&b"Cat"[..], b"Dog", b"%PDF-real", b"first", b"second"] {
        let pick = holding(&raw, bytes);
        let out = remove(raw.as_bytes(), std::slice::from_ref(&pick), &when()).unwrap();
        let left = contents(&mailparse::parse_mail(&out.raw).unwrap());
        assert!(!left.values().any(|h| *h == pick.holds));
        let other = Pick {
            holds: hash(b"another"),
            ..pick.clone()
        };
        assert!(remove(raw.as_bytes(), &[other], &when()).is_err());
        assert!(remove(raw.as_bytes(), &[pick.clone(), pick], &when()).is_err());
    }
}

/// A rewritten message that lost or changed anything else isn't taken.
#[test]
fn what_else_changed_is_noticed() {
    let raw = everything();
    let before = mailparse::parse_mail(raw.as_bytes()).unwrap();
    let held = contents(&before);
    let winmail = |f: &dyn Fn(Tnef) -> Tnef| base64(&f(Tnef::new(1252)).build());
    let text = |t: Tnef| t.message(&[text_property(0x1000, "Only here")]);
    for bytes in [&b"Cat"[..], b"%PDF-real", b"first"] {
        let picks = [holding(&raw, bytes)];
        let out = remove(raw.as_bytes(), &picks, &when()).unwrap();
        let good = String::from_utf8(out.raw.clone()).unwrap();
        let packed = {
            let at = good.find("name=winmail.dat").unwrap();
            let start = at + good[at..].find("\r\n\r\n").unwrap() + 4;
            let end = start + good[start..].find("\r\n--").unwrap();
            good[start..end].to_owned()
        };
        let mut changed = vec![
            good.replace("Hello", "Hallo"),
            good.replace("there\r\n", ""),
            good.replace("Bye", ""),
            good.replace("#1&]G", "#1&]H"),
            good.replace(DOG, ""),
            good.replace("PNG", "PMG"),
            good.replace("Subject: Files", "Subject: File"),
            good.replace("Deleted: ", "Gone: ")
                .replace("text/x-moz-deleted", "text/plain"),
            raw.clone(),
            // A file of winmail.dat's gone, or its text.
            good.replace(
                &packed,
                &winmail(&|t| text(t).plain_file(b"a.txt", b"first")),
            ),
            good.replace(
                &packed,
                &winmail(&|t| {
                    let t = t.plain_file(b"b.txt", b"second");
                    if bytes == b"first" {
                        t
                    } else {
                        t.plain_file(b"a.txt", b"first")
                    }
                }),
            ),
        ];
        if bytes != b"%PDF-real" {
            changed.push(good.replace("%PDF-real", "%PDF-other"));
        }
        assert!(check(&before, &held, &out, &picks));
        for (i, changed) in changed.into_iter().enumerate() {
            assert_ne!(changed, good, "{i}");
            let out = strip::Stripped {
                raw: changed.into_bytes(),
                names: out.names.clone(),
                unsigned: false,
            };
            assert!(!check(&before, &held, &out, &picks), "{bytes:?} {i}");
        }
    }
}

/// Lines end in CRLF on a server, but never inside a file that has line
/// feeds of its own.
#[test]
fn a_server_gets_crlf_unless_a_file_would_change() {
    let text = "Content-Type: text/plain\r\n\r\nHello\nthere";
    let encoded = "Content-Type: application/pdf; name=x.pdf\r\nContent-Transfer-Encoding: base64\r\n\r\nJVBE\nRi0x";
    let raw = message(&[text, encoded]);
    let out = for_a_server(raw.clone().into_bytes()).unwrap();
    assert_eq!(
        String::from_utf8(out).unwrap(),
        raw.replace("\r\n", "\n").replace('\n', "\r\n")
    );
    for binary in [
        "Content-Type: application/pdf; name=x.pdf\r\nContent-Transfer-Encoding: binary\r\n\r\na\nb",
        "Content-Type: text/csv; name=x.csv\r\n\r\na\nb",
        "Content-Type: image/png\r\nContent-ID: <p>\r\nContent-Transfer-Encoding: binary\r\n\r\na\nb",
    ] {
        assert!(for_a_server(message(&[text, binary]).into_bytes()).is_err());
    }
}

/// A contact made of an Outlook item leaves out what a card has no place
/// for: saved, it isn't taken out after.
#[test]
fn a_converted_item_isnt_detached() {
    use crate::sync::mime::tnef::tests::embedded;
    let contact = Tnef::new(1252)
        .attribute(1, 0x0007_8008, b"IPM.Contact\0")
        .message(&[
            text_property(0x3001, "Ana"),
            text_property(0x3A1C, "+41 31 000 00 00"),
            // PidTagManagerName.
            text_property(0x3A4E, "Bo Berg"),
        ])
        .build();
    let stream = Tnef::new(1252)
        .plain_file(b"a.txt", b"first")
        .object(&[embedded(&contact)])
        .build();
    let raw = message(&[
        "Content-Type: text/plain\r\n\r\nHi",
        &format!(
            "Content-Type: application/ms-tnef; name=winmail.dat\r\nContent-Transfer-Encoding: base64\r\n\r\n{}",
            base64(&stream)
        ),
    ]);
    let parsed = mailparse::parse_mail(raw.as_bytes()).unwrap();
    for (part, holds) in contents(&parsed) {
        if !is_nested(part) {
            continue;
        }
        let first = holds == hash(b"first");
        for saved_as in [None, Some("saved".to_owned())] {
            let detached = saved_as.is_some();
            let pick = Pick {
                part,
                holds,
                saved_as,
            };
            let out = remove(raw.as_bytes(), &[pick], &when());
            assert_eq!(out.is_ok(), first || !detached);
        }
    }
}
