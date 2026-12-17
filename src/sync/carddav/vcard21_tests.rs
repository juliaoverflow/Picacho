use super::*;
use crate::sync::carddav::{Card, parse_vcard_bytes, parse_vcards, write_vcard, write_vcards21};

/// A tiny base64 picture, as a phone writes it: folded without
/// indentation and ended by a blank line.
const PHOTO_21: &str = "PHOTO;BASE64;JPEG:/9j/4AAAAAAAAAAAAAAA\r\nAAAAAAAAAAAAAAAAAAAA\r\nAAAAAAAAAAAAAAAAAAAA\r\n\r\n";

fn nokia() -> String {
    format!(
        "BEGIN:VCARD\r\nVERSION:2.1\r\nN;CHARSET=UTF-8;ENCODING=QUOTED-PRINTABLE:L=C3=B3pez;Ana;;;\r\nFN:Ana L=\r\nTEL;HOME;VOICE:+34 600 111 222\r\nTEL;WORK;PREF;VOICE:+34 911 000 000\r\nEMAIL;INTERNET:ana@home.example\r\nEMAIL;INTERNET;PREF:ana@work.example\r\nADR;WORK;ENCODING=QUOTED-PRINTABLE;CHARSET=ISO-8859-1:;;Calle Mayor 1=\r\n, 2=BA;Madrid;;28013;Espa=F1a\r\nNOTE;ENCODING=QUOTED-PRINTABLE:First line=0D=0ASecond, with a comma\r\n{PHOTO_21}UID:ana-21\r\nEND:VCARD\r\n"
    )
}

#[test]
fn only_cards_saying_version_2_1_are_vcard21() {
    assert!(is_vcard21(&nokia()));
    assert!(is_vcard21("BEGIN:VCARD\nversion:2.1\nEND:VCARD\n"));
    assert!(!is_vcard21(
        "BEGIN:VCARD\r\nVERSION:3.0\r\nNOTE:VERSION:2.1\r\nEND:VCARD\r\n"
    ));
    assert!(!is_vcard21("BEGIN:VCARD\r\nVERSION:4.0\r\nEND:VCARD\r\n"));
}

/// vCard 2.1 §2.4: bare parameters are TYPEs, ENCODINGs and VALUEs; the
/// preferred address and number come first; quoted-printable values in
/// their CHARSET; base64 data folded without indentation.
#[test]
fn bare_parameters_and_encodings_are_read() {
    let card = parse_vcards(&nokia()).remove(0);
    // Not quoted-printable: a last `=` is the value's own.
    assert_eq!(card.name, "Ana L=");
    assert_eq!(card.uid, "ana-21");
    assert_eq!(card.emails, ["ana@work.example", "ana@home.example"]);
    assert_eq!(card.phones, ["+34 911 000 000", "+34 600 111 222"]);
    assert_eq!(card.addresses, ["Calle Mayor 1, 2º, Madrid, 28013, España"]);
    assert_eq!(card.note, "First line\nSecond, with a comma");
    let data: String = PHOTO_21
        .split_once(':')
        .unwrap()
        .1
        .chars()
        .filter(|c| !c.is_ascii_whitespace())
        .collect();
    assert_eq!(card.photo, format!("data:image/jpeg;base64,{data}"));
    assert!(
        card.photo_bytes()
            .is_some_and(|b| b.starts_with(&[0xFF, 0xD8]))
    );
    // Kept as vCard 3.0, so a server is sent 3.0.
    let kept = &card.vcard;
    assert!(kept.contains("VERSION:3.0\r\n"), "{kept}");
    assert!(
        kept.contains("TEL;TYPE=WORK,PREF,VOICE:+34 911 000 000\r\n"),
        "{kept}"
    );
    assert!(
        kept.contains("EMAIL;TYPE=INTERNET,PREF:ana@work.example\r\n"),
        "{kept}"
    );
    assert!(kept.contains("N:López;Ana;;;\r\n"), "{kept}");
    assert!(
        kept.contains("NOTE:First line\\nSecond\\, with a comma\r\n"),
        "{kept}"
    );
    assert!(kept.contains("PHOTO;TYPE=JPEG;ENCODING=b:/9j/"), "{kept}");
    assert!(
        !kept.to_ascii_uppercase().contains("QUOTED-PRINTABLE"),
        "{kept}"
    );
    assert!(!kept.contains("CHARSET"), "{kept}");
    let written = write_vcard(&card);
    assert!(
        written.starts_with("BEGIN:VCARD\r\nVERSION:3.0\r\n"),
        "{written}"
    );
    assert!(written.contains("ADR;TYPE=WORK:;;Calle Mayor 1\\, 2º;Madrid;;28013;España\r\n"));
}

/// CHARSET says how a value is read even where it isn't quoted-printable:
/// a file's lines may each be in another.
#[test]
fn eight_bit_values_are_read_in_their_charset() {
    let mut bytes: Vec<u8> = b"BEGIN:VCARD\r\nVERSION:2.1\r\nN;CHARSET=ISO-8859-1:Mu".to_vec();
    bytes.extend(b"\xF1oz;Jos\xE9\r\nFN;CHARSET=SHIFT_JIS:");
    bytes.extend(encoding_rs::SHIFT_JIS.encode("山田太郎").0.iter());
    bytes.extend("\r\nNOTE:Ünïcödé as UTF-8\r\nTEL;CELL:+81 90\r\nEND:VCARD\r\n".as_bytes());
    // A 3.0 card's CHARSET is read too, then left out.
    bytes.extend(b"BEGIN:VCARD\r\nVERSION:3.0\r\nFN;CHARSET=windows-1250:Ji\x9Ai\r\nEMAIL:jisi@example.cz\r\nEND:VCARD\r\n");
    let cards = parse_vcard_bytes(&bytes);
    assert_eq!(cards.len(), 2);
    assert_eq!(cards[0].name, "山田太郎");
    assert_eq!(cards[0].note, "Ünïcödé as UTF-8");
    assert!(
        cards[0].vcard.contains("N:Muñoz;José"),
        "{}",
        cards[0].vcard
    );
    assert_eq!(cards[1].name, "Jiši");
    assert!(!cards[1].vcard.contains("CHARSET"), "{}", cards[1].vcard);
    // UTF-16 by its byte order mark.
    let mut utf16 = vec![0xFF, 0xFE];
    for unit in "BEGIN:VCARD\r\nVERSION:2.1\r\nFN:Zoë\r\nTEL:1\r\nEND:VCARD\r\n".encode_utf16() {
        utf16.extend(unit.to_le_bytes());
    }
    assert_eq!(parse_vcard_bytes(&utf16)[0].name, "Zoë");
}

/// §2.6.4: AGENT's card is nested in the person's, and isn't a contact of
/// its own: it's kept as 3.0's AGENT value (RFC 2426 §3.5.4). A card
/// missing its END ends where the next begins.
#[test]
fn agents_are_kept_and_cards_without_end_end_at_the_next() {
    let text = "BEGIN:VCARD\r\nVERSION:2.1\r\nFN:Boss\r\nTEL:1\r\nAGENT:\r\nBEGIN:VCARD\r\nVERSION:2.1\r\nFN;CHARSET=UTF-8;ENCODING=QUOTED-PRINTABLE:Ren=C3=A9e\r\nTEL;WORK:2\r\nEND:VCARD\r\nEMAIL:boss@example.org\r\nEND:VCARD\r\nBEGIN:VCARD\r\nVERSION:2.1\r\nFN:No End\r\nTEL:3\r\nBEGIN:VCARD\r\nVERSION:2.1\r\nFN:Next\r\nTEL:4\r\nAGENT:BEGIN:VCARD\r\nFN:Inline\r\nEND:VCARD\r\nEND:VCARD\r\n";
    let cards = parse_vcards(text);
    let names: Vec<&str> = cards.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(names, ["Boss", "No End", "Next"]);
    assert_eq!(cards[0].emails, ["boss@example.org"]);
    assert_eq!(cards[0].phones, ["1"]);
    let boss = &cards[0].vcard;
    assert!(
        boss.contains(
            "AGENT:BEGIN:VCARD\\nVERSION:3.0\\nFN:Renée\\nTEL\\;TYPE=WORK:2\\nEND:VCARD\r\n"
        ),
        "{boss}"
    );
    assert!(
        cards[2]
            .vcard
            .contains("AGENT:BEGIN:VCARD\\nFN:Inline\\nEND:VCARD"),
        "{}",
        cards[2].vcard
    );
    // Kept as the card is saved to a server, and written back nested.
    let saved = write_vcard(&cards[0]);
    assert!(saved.contains("Ren"), "{saved}");
    let back = parse_vcards(&saved).remove(0);
    let out = write_vcards21(&[back]);
    assert!(
        out.contains("\r\nAGENT:\r\nBEGIN:VCARD\r\nVERSION:2.1\r\nFN;CHARSET=UTF-8;ENCODING=QUOTED-PRINTABLE:Ren=C3=A9e\r\nTEL;WORK:2\r\nEND:VCARD\r\nEMAIL:boss@example.org\r\n"),
        "{out}"
    );
    let again = parse_vcards(&out);
    assert_eq!(again.len(), 1, "{out}");
    assert_eq!(again[0].name, "Boss");
    assert!(again[0].vcard.contains("FN:Renée"), "{}", again[0].vcard);
}

/// An agent given by address stays one; an agent's card can't end the
/// person's early, and nesting is bounded.
#[test]
fn agent_addresses_and_unruly_agents() {
    let text = "BEGIN:VCARD\r\nVERSION:2.1\r\nFN:Boss\r\nTEL:1\r\nAGENT;VALUE=URL:https://example.org/ana.vcf\r\nEND:VCARD\r\n";
    let card = parse_vcards(text).remove(0);
    assert!(
        card.vcard
            .contains("AGENT;VALUE=uri:https://example.org/ana.vcf"),
        "{}",
        card.vcard
    );
    let out = write_vcards21(&[card]);
    assert!(
        out.contains("\r\nAGENT;VALUE=URL:https://example.org/ana.vcf\r\n"),
        "{out}"
    );
    // Two cards in one value: only the first is written; one unended is ended.
    let two = "BEGIN:VCARD\r\nVERSION:3.0\r\nFN:P\r\nTEL:1\r\nAGENT:BEGIN:VCARD\\nFN:A\\nEND:VCARD\\nBEGIN:VCARD\\nFN:Evil\\nEND:VCARD\r\nAGENT:BEGIN:VCARD\\nFN:Open\r\nNOTE:after\r\nEND:VCARD\r\n";
    let out = from_v3(two);
    assert!(!out.contains("Evil"), "{out}");
    assert!(
        out.contains("FN:Open\r\nEND:VCARD\r\nNOTE:after\r\n"),
        "{out}"
    );
    let read = parse_vcards(&out);
    assert_eq!(read.len(), 1, "{out}");
    assert_eq!(read[0].note, "after");
    // Deeply nested agents: those past the bound are left out.
    let mut deep = String::new();
    for i in 0..10 {
        deep.push_str(&format!(
            "BEGIN:VCARD\r\nVERSION:2.1\r\nFN:L{i}\r\nAGENT:\r\n"
        ));
    }
    for _ in 0..10 {
        deep.push_str("END:VCARD\r\n");
    }
    let converted = from_text(&deep);
    assert!(
        converted.contains("L4") && !converted.contains("L6"),
        "{converted}"
    );
    assert_eq!(parse_vcards(&deep).len(), 1);
}

/// Cards imported from a 2.1 file before it was turned on reading kept
/// its text: saving one sends 3.0.
#[test]
fn a_card_kept_as_2_1_is_written_as_3_0() {
    let card = Card {
        name: "Ana L=".into(),
        emails: vec!["ana@work.example".into()],
        vcard: nokia(),
        ..Default::default()
    };
    let written = write_vcard(&card);
    assert!(written.contains("VERSION:3.0\r\n"), "{written}");
    assert!(!written.contains("VERSION:2.1"), "{written}");
    assert!(!written.contains("QUOTED-PRINTABLE"), "{written}");
    assert!(
        !written.contains("EMAIL;TYPE=INTERNET:ana@home.example"),
        "{written}"
    );
}

fn ana() -> Card {
    Card {
        uid: "ana".into(),
        name: "Ana María López".into(),
        emails: vec!["ana@work.example".into(), "ana@home.example".into()],
        phones: vec!["+34 911 000 000".into()],
        org: "Acme; Research".into(),
        note: "Línea uno\nLine two, long enough that the quoted-printable value is broken over more than one line".into(),
        addresses: vec!["Calle Mayor 1, Madrid, M, 28013, España".into()],
        birthday: "1990-01-31".into(),
        photo: "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==".into(),
        nicknames: vec!["Anita".into()],
        title: "Jefa".into(),
        impps: vec!["xmpp:ana@example.org".into(), "sip:ana@example.org".into()],
        urls: vec!["https://example.org/ana?a=1&b=2".into()],
        pronouns: vec!["she/her".into()],
        related: vec![("spouse".into(), "Bo".into())],
        ..Default::default()
    }
}

/// vCard 2.1 as written: VERSION 2.1, bare types, quoted-printable UTF-8
/// for text that isn't short ASCII, lines of at most 76 octets, base64
/// pictures folded and ended by a blank line, the rest as `X-`.
#[test]
fn cards_are_written_as_vcard21() {
    let source = "BEGIN:VCARD\r\nVERSION:3.0\r\nFN:Ana María López\r\nN:López;Ana María;;;\r\nEMAIL;TYPE=INTERNET,pref:ana@work.example\r\nitem1.EMAIL;TYPE=INTERNET,home:ana@home.example\r\nitem1.X-ABLabel:Casa\r\nTEL;TYPE=WORK,VOICE:+34 911 000 000\r\nTEL;TYPE=textphone:+34 1\r\nUID:ana\r\nEND:VCARD\r\n";
    let card = parse_vcards(source).remove(0);
    let out = write_vcards21(std::slice::from_ref(&card));
    assert!(out.starts_with("BEGIN:VCARD\r\nVERSION:2.1\r\n"), "{out}");
    assert!(
        out.contains("\r\nEMAIL;INTERNET;PREF:ana@work.example\r\n"),
        "{out}"
    );
    assert!(
        out.contains("\r\nitem1.EMAIL;INTERNET;HOME:ana@home.example\r\n"),
        "{out}"
    );
    assert!(
        out.contains("\r\nTEL;WORK;VOICE:+34 911 000 000\r\n"),
        "{out}"
    );
    assert!(out.contains("\r\nTEL;X-TEXTPHONE:+34 1\r\n"), "{out}");
    assert!(
        out.contains(
            "\r\nFN;CHARSET=UTF-8;ENCODING=QUOTED-PRINTABLE:Ana Mar=C3=ADa L=C3=B3pez\r\n"
        ),
        "{out}"
    );
    assert!(!out.contains("TYPE="), "{out}");

    let out = write_vcards21(&[ana()]);
    for line in out.split("\r\n") {
        assert!(line.len() <= 76, "{line:?}");
    }
    assert!(out.contains("\r\nPHOTO;ENCODING=BASE64;PNG:iVBOR"), "{out}");
    assert!(
        out.contains("\r\n\r\n"),
        "base64 ends with a blank line: {out}"
    );
    assert!(out.contains("\r\nX-JABBER:ana@example.org\r\n"), "{out}");
    assert!(out.contains("\r\nX-IMPP:sip:ana@example.org\r\n"), "{out}");
    assert!(out.contains("\r\nX-PRONOUNS:she/her\r\n"), "{out}");
    assert!(out.contains("\r\nX-RELATED;TYPE=spouse:Bo\r\n"), "{out}");
    assert!(out.contains("\r\nORG:Acme\\; Research\r\n"), "{out}");
    assert!(out.contains("=0D=0ALine two"), "{out}");
    assert!(!out.contains("PRONOUNS:she") || out.contains("X-PRONOUNS"));
}

/// What 2.1 writes reads back as the same cards.
#[test]
fn vcard21_written_reads_back_as_the_same_cards() {
    let group = Card {
        uid: "g".into(),
        name: "Friends".into(),
        group: true,
        members: vec!["ana".into()],
        ..Default::default()
    };
    let cards = vec![ana(), group];
    let out = write_vcards21(&cards);
    let back = parse_vcards(&out);
    assert_eq!(back.len(), 2, "{out}");
    for (before, after) in cards.iter().zip(&back) {
        let mut after = after.clone();
        after.vcard.clear();
        after.model = before.model;
        assert_eq!(&after, before, "{out}");
    }
    // Saved to a server, the card read back is 3.0 again.
    let saved = write_vcard(&back[0]);
    assert!(
        saved.contains("VERSION:3.0") && saved.contains("PRONOUNS:she/her"),
        "{saved}"
    );
}

/// A 4.0 card (a book that took only that) is written in 2.1's terms too.
#[test]
fn vcard4_cards_are_written_as_vcard21() {
    let v4 = "BEGIN:VCARD\r\nVERSION:4.0\r\nFN:Bo\r\nEMAIL;PREF=1:bo@example.se\r\nTEL;VALUE=uri;TYPE=cell:tel:+46-8-123\r\nPHOTO:data:image/jpeg;base64,/9j/AAAA\r\nADR;TYPE=home;LABEL=\"Storgatan 1^n111 22 Stockholm\":;;Storgatan 1;Stockholm;;111 22;\r\nGEO:geo:59.3,18.0\r\nN;PHONETIC=ipa:bu;;;;\r\nKIND:group\r\nMEMBER:urn:uuid:ana\r\nEND:VCARD\r\n";
    let out = from_v3(v4);
    assert!(out.contains("VERSION:2.1\r\n"), "{out}");
    assert!(out.contains("\r\nEMAIL;PREF:bo@example.se\r\n"), "{out}");
    assert!(out.contains("\r\nTEL;CELL:+46-8-123\r\n"), "{out}");
    assert!(
        out.contains("\r\nPHOTO;ENCODING=BASE64;JPEG:/9j/AAAA\r\n\r\n"),
        "{out}"
    );
    assert!(
        out.contains("\r\nADR;HOME:;;Storgatan 1;Stockholm;;111 22;\r\n"),
        "{out}"
    );
    assert!(
        out.contains(
            "\r\nLABEL;HOME;ENCODING=QUOTED-PRINTABLE:Storgatan 1=0D=0A111 22 Stockholm\r\n"
        ),
        "{out}"
    );
    assert!(out.contains("\r\nGEO:59.3,18.0\r\n"), "{out}");
    assert!(!out.contains("PHONETIC") && !out.contains(":bu;"), "{out}");
    assert!(
        out.contains("\r\nX-ADDRESSBOOKSERVER-KIND:group\r\n"),
        "{out}"
    );
    assert!(
        out.contains("\r\nX-ADDRESSBOOKSERVER-MEMBER:urn:uuid:ana\r\n"),
        "{out}"
    );
    let back = parse_vcards(&out).remove(0);
    assert_eq!(back.photo, "data:image/jpeg;base64,/9j/AAAA");
    assert!(back.vcard.contains("GEO:59.3;18.0"), "{}", back.vcard);
}

/// Quoted-printable soft breaks never split an `=XX`, and a value ending
/// in a space keeps it.
#[test]
fn quoted_printable_lines_break_between_escapes() {
    let mut out = String::new();
    let text = "ñ".repeat(60) + " ";
    write_value("NOTE", &text, &mut out);
    for line in out.trim_end().split("\r\n") {
        assert!(line.len() <= 76, "{line}");
        let body = line.trim_end_matches('=');
        let tail = body.rsplit('=').next().unwrap_or_default();
        assert!(body.ends_with("NOTE") || tail.len() == 2, "{line}");
    }
    assert!(out.trim_end().ends_with("=20"), "{out}");
    let card = format!("BEGIN:VCARD\r\nVERSION:2.1\r\nFN:X\r\nTEL:1\r\n{out}END:VCARD\r\n");
    assert_eq!(parse_vcards(&card)[0].note.trim_end(), "ñ".repeat(60));
}

/// A card saying 3.0 with 2.1's bare picture parameters (some phones
/// write them so) still has its photo.
#[test]
fn bare_photo_parameters_are_read_in_any_version() {
    let text = "BEGIN:VCARD\r\nVERSION:3.0\r\nFN:Cy\r\nEMAIL:cy@example.org\r\nPHOTO;BASE64;TYPE=image/png:iVBORw0KGgo\r\n =\r\nEND:VCARD\r\n";
    let card = parse_vcards(text).remove(0);
    assert_eq!(card.photo, "data:image/png;base64,iVBORw0KGgo=");
}

/// Long lines of many pieces are joined in linear time.
#[test]
fn long_folded_values_are_read_quickly() {
    let mut text = String::from(
        "BEGIN:VCARD\r\nVERSION:2.1\r\nFN:Big\r\nTEL:1\r\nPHOTO;ENCODING=BASE64;JPEG:",
    );
    for _ in 0..200_000 {
        text.push_str("\r\nAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA");
    }
    text.push_str("\r\n\r\nEND:VCARD\r\n");
    let started = std::time::Instant::now();
    let cards = parse_vcards(&text);
    assert_eq!(cards.len(), 1);
    assert_eq!(
        cards[0].photo.len(),
        "data:image/jpeg;base64,".len() + 8_000_000
    );
    assert!(started.elapsed() < std::time::Duration::from_secs(20));
}
