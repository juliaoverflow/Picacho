use super::*;

const CARD: &str = "BEGIN:VCARD\r\nVERSION:4.0\r\nFN:Bo\r\nUID:b1\r\n\
item1.EMAIL;PREF=1:bo@example.org\r\nitem1.X-PM-SIGN:true\r\nitem1.X-PM-SCHEME:pgp-inline\r\n\
EMAIL:Bo@Work.example\r\nitem2.X-ABLabel:Work\r\nEND:VCARD\r\n";

fn of<'a>(each: &'a [(String, ContactPgp)], email: &str) -> &'a ContactPgp {
    &each.iter().find(|(e, _)| e == email).unwrap().1
}

#[test]
fn each_addresss_settings_are_read() {
    let each = read_each(CARD);
    assert_eq!(
        each.iter().map(|(e, _)| e.as_str()).collect::<Vec<_>>(),
        ["bo@example.org", "bo@work.example"]
    );
    assert_eq!(
        *of(&each, "bo@example.org"),
        ContactPgp {
            sign: Some(true),
            scheme: Some(Scheme::Inline),
            ..Default::default()
        }
    );
    assert_eq!(*of(&each, "bo@work.example"), ContactPgp::default());
    assert!(read_each("BEGIN:VCARD\r\nFN:X\r\nEND:VCARD\r\n").is_empty());
    // Keys Proton found itself: X-PM-ENCRYPT-UNTRUSTED; the format.
    let card = "BEGIN:VCARD\r\nitem1.EMAIL:a@x.org\r\nitem1.X-PM-ENCRYPT-UNTRUSTED:FALSE\r\nitem1.X-PM-MIMETYPE:text/plain\r\nEND:VCARD\r\n";
    let a = read_each(card);
    assert_eq!(a[0].1.encrypt, Some(false));
    assert_eq!(a[0].1.mime, Some(Mime::Plain));
}

/// Each address gets its own settings, in a group of its own (never one
/// another line already uses); unset ones are taken off; an address not
/// given keeps its own; the rest of the card stays as it was.
#[test]
fn settings_are_written_for_each_address() {
    let pgp = ContactPgp {
        encrypt: Some(true),
        scheme: Some(Scheme::Mime),
        mime: Some(Mime::Html),
        ..Default::default()
    };
    let each = vec![
        ("bo@example.org".to_owned(), pgp),
        ("bo@work.example".to_owned(), pgp),
    ];
    let written = apply(CARD, &each, &[]);
    assert!(written.contains("item3.EMAIL:Bo@Work.example"), "{written}");
    assert!(written.contains("item2.X-ABLabel:Work"), "{written}");
    for g in ["item1", "item3"] {
        assert!(
            written.contains(&format!("{g}.X-PM-ENCRYPT:true")),
            "{written}"
        );
        assert!(
            written.contains(&format!("{g}.X-PM-ENCRYPT-UNTRUSTED:true")),
            "{written}"
        );
        assert!(
            written.contains(&format!("{g}.X-PM-SCHEME:pgp-mime")),
            "{written}"
        );
        assert!(
            written.contains(&format!("{g}.X-PM-MIMETYPE:text/html")),
            "{written}"
        );
    }
    assert!(!written.contains("X-PM-SIGN"), "{written}");
    assert!(
        written.starts_with("BEGIN:VCARD\r\nVERSION:4.0\r\n"),
        "{written}"
    );
    assert_eq!(read_each(&written), each);
    // Written again, nothing changes.
    assert_eq!(apply(&written, &each, &[]), written);
    // One address back to Proton's defaults; the other keeps its own.
    let one = apply(
        &written,
        &[("bo@work.example".to_owned(), ContactPgp::default())],
        &[],
    );
    let read = read_each(&one);
    assert_eq!(*of(&read, "bo@work.example"), ContactPgp::default());
    assert_eq!(*of(&read, "bo@example.org"), pgp);
}

#[test]
fn keys_are_pinned_once_where_none_is() {
    let pgp = ContactPgp {
        encrypt: Some(true),
        ..Default::default()
    };
    let each = vec![("bo@example.org".to_owned(), pgp)];
    let pins = [
        ("Bo@Example.org".to_owned(), vec![1u8, 2, 3]),
        ("nobody@example.org".to_owned(), vec![4u8]),
        ("bo@work.example".to_owned(), vec![0u8; MAX_KEY + 1]),
    ];
    let written = apply(CARD, &each, &pins);
    assert!(
        written.contains("item1.KEY;PREF=1:data:application/pgp-keys;base64,AQID"),
        "{written}"
    );
    assert_eq!(written.matches(".KEY").count(), 1, "{written}");
    assert!(pinned(&written, "bo@example.org"));
    assert!(!pinned(&written, "bo@work.example"));
    assert_eq!(of(&read_each(&written), "bo@example.org").pinned, 1);
    // Already pinned: not again.
    assert_eq!(apply(&written, &each, &pins).matches(".KEY").count(), 1);
}

/// Groups are matched without regard to case, and written as the
/// address's own is, so Proton reads the settings with it.
#[test]
fn groups_keep_their_case() {
    let card = "BEGIN:VCARD\r\nVERSION:4.0\r\nItem1.EMAIL:a@x.org\r\nITEM1.X-PM-SIGN:true\r\nEND:VCARD\r\n";
    assert_eq!(read_each(card)[0].1.sign, Some(true));
    let written = apply(
        card,
        &[(
            "a@x.org".to_owned(),
            ContactPgp {
                sign: Some(false),
                ..Default::default()
            },
        )],
        &[],
    );
    assert!(written.contains("Item1.X-PM-SIGN:false"), "{written}");
    assert!(!written.contains("ITEM1"), "{written}");
}
