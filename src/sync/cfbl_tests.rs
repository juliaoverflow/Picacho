use super::*;
use std::prelude::v1::test;

fn signed(domain: &str, headers: &str) -> DkimSignature {
    DkimSignature {
        domain: domain.into(),
        headers: headers.split(':').map(str::to_owned).collect(),
        partial: false,
    }
}

const ALL: &str = "Subject:From:To:Message-ID:CFBL-Feedback-ID:CFBL-Address";
const WITHOUT: &str = "Subject:From:To:Message-ID";

fn message(from: &str, cfbl: &str) -> String {
    format!(
        "Return-Path: <sender@mailer.example.com>\r\n\
From: Awesome Newsletter <{from}>\r\n\
To: receiver@example.org\r\n\
Subject: Super awesome deals for you\r\n\
{cfbl}\
Message-ID: <a37e51bf@mailer.example.com>\r\n\
\r\n\
This is a super awesome newsletter.\r\n"
    )
}

fn addresses(from: &str, cfbl: &str, signatures: &[DkimSignature]) -> Vec<String> {
    read(message(from, cfbl).as_bytes(), signatures)
        .map(|f| f.addresses.into_iter().map(|a| a.address).collect())
        .unwrap_or_default()
}

/// §3.1.1 and §3.1.2's examples, and what falls short of them.
#[test]
fn the_senders_own_address_needs_its_domains_signature() {
    let news = "newsletter@example.com";
    let own = "CFBL-Address: fbl@example.com; report=arf\r\n";
    let to = |from: &str, field: &str, d: &str, h: &str| addresses(from, field, &[signed(d, h)]);
    assert_eq!(to(news, own, "example.com", ALL), ["fbl@example.com"]);
    let child = "CFBL-Address: fbl@mailer.example.com; report=arf\r\n";
    let mailer = "newsletter@mailer.example.com";
    assert_eq!(
        to(mailer, child, "example.com", ALL),
        ["fbl@mailer.example.com"]
    );
    assert_eq!(
        to(news, child, "example.com", ALL),
        ["fbl@mailer.example.com"]
    );
    // No signature that verified, someone else's, a host's under the From
    // domain, a public suffix's, or a name that only ends alike.
    assert!(addresses(news, own, &[]).is_empty());
    for d in [
        "other.example",
        "mailer.example.com",
        "com",
        "ample.com",
        "badexample.com",
    ] {
        assert!(to(news, own, d, ALL).is_empty(), "{d}");
    }
    // §3.1.4: the field isn't covered.
    assert!(to(news, own, "example.com", WITHOUT).is_empty());
    // Signed only at its start.
    let partial = DkimSignature {
        partial: true,
        ..signed("example.com", ALL)
    };
    assert!(addresses(news, own, &[partial]).is_empty());
}

/// §3.1.3: a third party's address needs its own signature and the From
/// domain's, which may have been there before the fields were.
#[test]
fn a_third_partys_address_needs_both_signatures() {
    let news = "newsletter@example.com";
    let field = "CFBL-Address: fbl@saas-mailer.example; report=arf\r\n";
    let to = |signatures: &[DkimSignature]| !addresses(news, field, signatures).is_empty();
    let third = signed("saas-mailer.example", ALL);
    assert!(to(&[third.clone(), signed("example.com", ALL)]));
    assert!(to(&[signed("example.com", WITHOUT), third.clone()]));
    assert!(!to(std::slice::from_ref(&third)));
    assert!(!to(&[signed("example.com", ALL)]));
    assert!(!to(&[third.clone(), signed("other.example", ALL)]));
    assert!(!to(&[
        signed("saas-mailer.example", WITHOUT),
        signed("example.com", ALL)
    ]));
    // The parent of the From domain is another domain: one signature,
    // though it matches both, isn't the two asked for.
    let parent = "CFBL-Address: fbl@example.com\r\n";
    let from = "news@mail.example.com";
    let one = signed("example.com", ALL);
    assert!(addresses(from, parent, std::slice::from_ref(&one)).is_empty());
    assert_eq!(
        addresses(from, parent, &[one, signed("mail.example.com", ALL)]),
        ["fbl@example.com"]
    );
}

/// §3.1.4, §3.2: each address gets a report, but one put above those that
/// were signed isn't covered (RFC 6376 §5.4.2), nor is a feedback id.
#[test]
fn only_signed_fields_count() {
    let news = "newsletter@example.com";
    let two = "CFBL-Address: a@example.com; report=xarf\r\nCFBL-Address: b@example.com\r\n";
    let once = signed("example.com", ALL);
    let twice = signed("example.com", &format!("{ALL}:cfbl-address"));
    assert_eq!(
        addresses(news, two, std::slice::from_ref(&once)),
        ["b@example.com"]
    );
    assert_eq!(
        addresses(news, two, &[twice]),
        ["a@example.com", "b@example.com"]
    );
    let id = "CFBL-Address: fbl@example.com\r\nCFBL-Feedback-ID: 1:2\r\n";
    assert_eq!(
        addresses(news, id, std::slice::from_ref(&once)),
        ["fbl@example.com"]
    );
    let no_id = signed("example.com", "From:CFBL-Address");
    assert!(addresses(news, id, &[no_id]).is_empty());
    let added = format!("CFBL-Feedback-ID: 9\r\n{id}");
    assert!(addresses(news, &added, &[once]).is_empty());
}

#[test]
fn addresses_are_bounded_and_listed_once() {
    let mut fields = "CFBL-Address: FBL@example.com\r\nCFBL-Address: fbl@example.com\r\n".repeat(2);
    for i in 0..50 {
        fields.push_str(&format!("CFBL-Address: a{i}@example.com\r\n"));
    }
    let many = signed("example.com", &["CFBL-Address"; 60].join(":"));
    let found = addresses("news@example.com", &fields, &[many]);
    assert_eq!(found.len(), MAX_ADDRESSES);
    assert_eq!(found[..2], ["FBL@example.com", "a0@example.com"]);
}

/// §5.1's syntax.
#[test]
fn the_field_is_read_strictly() {
    let read = |v: &str| address(v).map(|a| (a.address, a.xarf));
    let fbl = |xarf| Some(("fbl@example.com".to_owned(), xarf));
    assert_eq!(read("fbl@example.com"), fbl(false));
    assert_eq!(read("fbl@example.com; report=arf"), fbl(false));
    assert_eq!(
        read("(us (you)) fbl@example.com ; (a;b)  report=xarf"),
        fbl(true)
    );
    // ARF is what every address takes.
    assert_eq!(read("fbl@example.com; report=XARF"), fbl(false));
    assert_eq!(read("fbl@example.com; report=pdf"), fbl(false));
    assert_eq!(
        address("fbl@bücher.example").unwrap().domain,
        "xn--bcher-kva.example"
    );
    for bad in [
        "",
        "fbl",
        "@example.com",
        "fbl@localhost",
        "fbl@co.uk",
        "fbl@[192.0.2.1]",
        "<fbl@example.com>",
        "a@example.com, b@example.com",
        "a@b@example.com",
        "fbl@example.com report=arf",
        "\"a b\" @example.com",
        "\"a b\"c@example.com",
        "\"a b\"@c@example.com",
        "\"a b@example.com",
        "\"\"@example.com",
        "\"a>b\"@example.com",
        "\"a\\<b\"@example.com",
        "\"a\tb\"@example.com",
        "\"é\"@example.com",
        "\"a\u{202e}b\"@example.com",
        "\"a b\"",
    ] {
        assert_eq!(read(bad), None, "{bad}");
    }
    assert_eq!(read(&format!("{}@example.com", "a".repeat(300))), None);
    assert_eq!(read(&format!("\"{} \"@example.com", "a".repeat(64))), None);
}

/// §5.1 takes RFC 5322's addr-spec, whose local part may be quoted.
#[test]
fn quoted_local_parts_are_kept_quoted_only_where_they_must_be() {
    let read = |v: &str| address(v).map(|a| (a.address, a.xarf)).unwrap();
    let kept = |v: &str| {
        assert_eq!(read(v), (v.to_owned(), false));
    };
    kept(r#""a b"@example.com"#);
    kept(r#""a@b"@example.com"#);
    kept(r#""a,b;c:(d)"@example.com"#);
    kept(r#""a\"b\\c"@example.com"#);
    kept(r#""a..b"@example.com"#);
    assert_eq!(
        read(r#"(us) "f\bl;x" (it; "s)@example.com (c) ; report=xarf"#),
        (r#""fbl;x"@example.com"#.to_owned(), true)
    );
    // Quoted for nothing, it's the same address as without.
    assert_eq!(read(r#""f\bl.x"@example.com"#).0, "fbl.x@example.com");
    let twice = "CFBL-Address: \"fbl\"@example.com\r\nCFBL-Address: fbl@example.com\r\n";
    let both = signed("example.com", &format!("{ALL}:CFBL-Address"));
    assert_eq!(
        addresses("a@example.com", twice, &[both]),
        ["fbl@example.com"]
    );
}

/// Who the message is from must be told for sure.
#[test]
fn one_from_with_one_address() {
    let sign = [signed("example.com", ALL)];
    let cfbl = "CFBL-Address: fbl@example.com\r\n";
    let two = message("a@example.com", &format!("{cfbl}From: b@other.example\r\n"));
    assert_eq!(read(two.as_bytes(), &sign), None);
    let list = message("a@example.com>, <b@example.com", cfbl);
    assert_eq!(read(list.as_bytes(), &sign), None);
    // A domain that isn't one would put its words in the report.
    let cfbl = "CFBL-Address: fbl@evil.example\r\n";
    let sign = [signed("evil.example", ALL), signed("evil.example", ALL)];
    let named = |from: &str| read(message(from, cfbl).as_bytes(), &sign).is_some();
    assert!(named("x@evil.example"));
    assert!(!named("x@I approve the transfer. .evil.example"));
    assert!(!named("x@a\rb.evil.example"));
}

/// §3.5, §8.3: the Message-ID and the feedback id, folded as it came, and
/// nothing else.
#[test]
fn identifiers_are_kept_as_they_came() {
    let sign = [signed("example.com", ALL)];
    let cfbl = "CFBL-Address: fbl@example.com\r\ncfbl-feedback-id: 3789e1ae\r\n\t63f9e64a\r\n";
    let found = read(message("a@example.com", cfbl).as_bytes(), &sign).unwrap();
    assert_eq!(found.from_domain, "example.com");
    assert_eq!(
        String::from_utf8(found.identifiers).unwrap(),
        "Message-ID: <a37e51bf@mailer.example.com>\r\nCFBL-Feedback-ID: 3789e1ae\r\n\t63f9e64a\r\n"
    );
    // Nothing to name the message by.
    let bare = "From: a@example.com\r\nCFBL-Address: fbl@example.com\r\n\r\nHi\r\n";
    assert_eq!(read(bare.as_bytes(), &sign), None);
    let long = format!("{cfbl}CFBL-Feedback-ID: {}\r\n", "x".repeat(2000));
    let twice = [signed("example.com", &format!("{ALL}:CFBL-Feedback-ID"))];
    assert_eq!(
        read(message("a@example.com", &long).as_bytes(), &twice),
        None
    );
}
