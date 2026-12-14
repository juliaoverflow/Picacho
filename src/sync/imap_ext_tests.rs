//! METADATA values (RFC 5464) as a session takes strings.
use super::*;

fn strings(ext: &Extensions, utf8: bool) -> Strings<'_> {
    Strings {
        ext,
        utf8,
        literals: None,
    }
}

/// One line of 7-bit text is quoted (any text once UTF8=ACCEPT is on);
/// several lines, or 8-bit text, go as a literal holding the bytes as
/// given, line breaks of any kind included: one needing no go-ahead with
/// LITERAL+ (or LITERAL- up to 4096 bytes), else a synchronizing one,
/// which needs what sends it.
#[test]
fn metadata_values_go_quoted_or_as_literals() {
    let plain = Extensions::default();
    let plus = Extensions {
        literal_plus: true,
        ..Default::default()
    };
    let minus = Extensions {
        literal_plus: true,
        literal_minus: true,
        ..Default::default()
    };
    assert_eq!(
        metadata_value(r#"{"a":1}"#, &strings(&plain, false)).unwrap(),
        r#""{\"a\":1}""#
    );
    assert_eq!(
        metadata_value("one\ntwo\r\n", &strings(&plus, false)).unwrap(),
        "{9+}\r\none\ntwo\r\n"
    );
    assert_eq!(
        metadata_value("caf\u{e9}", &strings(&plus, false)).unwrap(),
        "{5+}\r\ncaf\u{e9}"
    );
    assert_eq!(
        metadata_value("caf\u{e9}", &strings(&plain, true)).unwrap(),
        "\"caf\u{e9}\""
    );
    // UTF8=ACCEPT doesn't let a line break into a quoted string.
    assert_eq!(
        metadata_value("a\nb", &strings(&plus, true)).unwrap(),
        "{3+}\r\na\nb"
    );
    // LITERAL- takes at most 4096 bytes without a go-ahead.
    let long = format!("{}\n", "x".repeat(4096));
    assert!(metadata_value(&long, &strings(&minus, false)).is_err());
    let literals = crate::sync::stream::Literals::default();
    let with_literals = Strings {
        ext: &minus,
        utf8: false,
        literals: Some(&literals),
    };
    assert_eq!(
        metadata_value(&long, &with_literals).unwrap(),
        format!("{{4097}}\r\n{long}")
    );
    assert!(metadata_value("a\nb", &strings(&plain, false)).is_err());
    // NULs, which no string holds, are left out.
    assert_eq!(
        metadata_value("a\0b", &strings(&plain, false)).unwrap(),
        "\"ab\""
    );
}

/// A literal's bytes are passed over whole: a value holding what looks
/// like another literal's announcement is sent as data.
#[test]
fn metadata_literals_hold_announcements_as_data() {
    let plain = Extensions::default();
    let literals = crate::sync::stream::Literals::default();
    let strings = Strings {
        ext: &plain,
        utf8: false,
        literals: Some(&literals),
    };
    let value = metadata_value("TEXT {5}\r\ncaf\u{e9}", &strings).unwrap();
    let command = format!("SETMETADATA \"\" (/private/x {value})");
    let parts = synchronizing_parts(&command);
    assert_eq!(parts.len(), 3, "one literal");
    assert!(matches!(
        parts[1],
        crate::sync::stream::Part::Literal(b) if b == "TEXT {5}\r\ncaf\u{e9}".as_bytes()
    ));
}
