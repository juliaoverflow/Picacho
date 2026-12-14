use super::*;

const CARD: &str = "BEGIN:VCARD\r\nVERSION:4.0\r\nFN:Bo\r\nUID:b1\r\n\
item1.EMAIL;PREF=1:bo@example.org\r\nitem1.X-PM-SIGN:true\r\nitem1.X-PM-SCHEME:pgp-inline\r\n\
EMAIL:bo@work.example\r\nitem2.X-ABLabel:Work\r\nEND:VCARD\r\n";

#[test]
fn settings_are_read_from_the_first_address_that_has_them() {
    assert_eq!(
        read(CARD),
        ContactPgp {
            encrypt: None,
            sign: Some(true),
            scheme: Some(Scheme::Inline),
            pinned: 0,
        }
    );
    assert_eq!(
        read("BEGIN:VCARD\r\nFN:X\r\nEND:VCARD\r\n"),
        ContactPgp::default()
    );
    // Keys Proton found itself: X-PM-ENCRYPT-UNTRUSTED.
    let untrusted =
        "BEGIN:VCARD\r\nitem1.EMAIL:a@x.org\r\nitem1.X-PM-ENCRYPT-UNTRUSTED:FALSE\r\nEND:VCARD\r\n";
    assert_eq!(read(untrusted).encrypt, Some(false));
}

/// Every address gets the settings, in a group of its own (never one
/// another line already uses); unset ones are taken off; the rest of the
/// card stays as it was.
#[test]
fn settings_are_written_for_every_address() {
    let pgp = ContactPgp {
        encrypt: Some(true),
        sign: None,
        scheme: Some(Scheme::Mime),
        pinned: 0,
    };
    let written = apply(CARD, &pgp, &[]);
    assert!(written.contains("item3.EMAIL:bo@work.example"), "{written}");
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
    }
    assert!(!written.contains("X-PM-SIGN"), "{written}");
    assert!(!written.contains("pgp-inline"), "{written}");
    assert!(
        written.starts_with("BEGIN:VCARD\r\nVERSION:4.0\r\n"),
        "{written}"
    );
    assert_eq!(read(&written), ContactPgp { pinned: 0, ..pgp });
    // Written again, nothing changes.
    assert_eq!(apply(&written, &pgp, &[]), written);
    // Back to Proton's defaults.
    let plain = apply(&written, &ContactPgp::default(), &[]);
    assert!(!plain.contains("X-PM-"), "{plain}");
}

#[test]
fn keys_are_pinned_once_where_none_is() {
    let pgp = ContactPgp {
        encrypt: Some(true),
        ..Default::default()
    };
    let pins = [
        ("Bo@Example.org".to_owned(), vec![1u8, 2, 3]),
        ("nobody@example.org".to_owned(), vec![4u8]),
        ("bo@work.example".to_owned(), vec![0u8; MAX_KEY + 1]),
    ];
    let written = apply(CARD, &pgp, &pins);
    assert!(
        written.contains("item1.KEY;PREF=1:data:application/pgp-keys;base64,AQID"),
        "{written}"
    );
    assert_eq!(written.matches(".KEY").count(), 1, "{written}");
    assert!(pinned(&written, "bo@example.org"));
    assert!(!pinned(&written, "bo@work.example"));
    assert_eq!(read(&written).pinned, 1);
    // Already pinned: not again.
    assert_eq!(apply(&written, &pgp, &pins).matches(".KEY").count(), 1);
}

/// Groups are matched without regard to case, and written as the
/// address's own is, so Proton reads the settings with it.
#[test]
fn groups_keep_their_case() {
    let card = "BEGIN:VCARD\r\nVERSION:4.0\r\nItem1.EMAIL:a@x.org\r\nITEM1.X-PM-SIGN:true\r\nEND:VCARD\r\n";
    assert_eq!(read(card).sign, Some(true));
    let written = apply(
        card,
        &ContactPgp {
            sign: Some(false),
            ..Default::default()
        },
        &[],
    );
    assert!(written.contains("Item1.X-PM-SIGN:false"), "{written}");
    assert!(!written.contains("ITEM1"), "{written}");
}
