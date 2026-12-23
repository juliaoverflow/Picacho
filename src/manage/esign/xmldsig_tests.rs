use super::super::xml::{ATTACHMENT, parse};
use super::super::{Coverage, Integrity, Unchecked};
use super::{NoFiles, XmlSignature, may_be_signed, signatures};
use crate::manage::smime::budget::Budget;

macro_rules! fixture {
    ($name:literal) => {
        include_str!(concat!("../../../tests/fixtures/esign/xml/", $name))
    };
}

fn check(text: &str) -> Vec<XmlSignature> {
    assert!(may_be_signed(text));
    let budget = Budget::new();
    signatures(
        &parse(text, ATTACHMENT, &budget).unwrap(),
        &NoFiles,
        &budget,
    )
}

fn one(text: &str) -> (Integrity, Coverage) {
    let found = check(text);
    assert_eq!(found.len(), 1);
    (found[0].integrity, found[0].coverage)
}

const WHOLE: (Integrity, Coverage) = (Integrity::Intact, Coverage::Whole);

fn unchecked(why: Unchecked) -> (Integrity, Coverage) {
    (Integrity::Unchecked(why), Coverage::Unknown)
}

const ALTERED: (Integrity, Coverage) = (Integrity::Altered, Coverage::Unknown);

/// Signed by xmlsec1 (`tests/fixtures/esign/make.py`), with every
/// canonicalization, RSA, RSA-PSS and ECDSA.
#[test]
fn an_enveloped_signature_covers_the_file() {
    for text in [
        fixture!("enveloped.xml"),
        fixture!("enveloped-c14n.xml"),
        fixture!("enveloped-c14n11.xml"),
        fixture!("enveloped-pss.xml"),
        fixture!("plain-dsig.xml"),
        fixture!("stranger.xml"),
    ] {
        assert_eq!(one(text), WHOLE);
        // Any change to what is signed shows.
        for (from, to) in [
            (">1000<", ">9000<"),
            ("currency=\"EUR\"", "currency=\"USD\""),
            ("number=\"17\"", "number=\"18\""),
            ("</inv:Lines>", "</inv:Lines><Extra/>"),
            ("&amp;", "&lt;"),
        ] {
            let changed = text.replacen(from, to, 1);
            assert_ne!(changed, text);
            assert_eq!(one(&changed), ALTERED, "{from}");
        }
        // What canonicalization makes the same doesn't.
        let same = text
            .replacen("<Total currency=\"EUR\">", "<Total  currency='EUR' >", 1)
            .replacen("&#9;", "&#x9;", 1)
            .replace('\n', "\r\n");
        assert_eq!(one(&same), WHOLE);
    }
}

#[test]
fn a_signer_and_what_they_said_are_read() {
    let found = check(fixture!("enveloped.xml"));
    let ana = openssl::x509::X509::from_pem(include_bytes!(
        "../../../tests/fixtures/esign/certs/ana.pem"
    ))
    .unwrap();
    assert!(found[0].certificate.as_ref() == Some(&ana));
    // 14:00 in Tallinn's summer.
    assert_eq!(found[0].claimed, Some(1_780_315_200));
    // XMLDSig without XAdES: no time.
    let plain = check(fixture!("plain-dsig.xml"));
    assert!(plain[0].certificate.is_some() && plain[0].claimed.is_none());
}

#[test]
fn an_enveloping_signature_covers_what_it_carries() {
    for text in [
        fixture!("enveloping.xml"),
        fixture!("enveloping-base64.xml"),
    ] {
        assert_eq!(one(text), WHOLE);
        // Something beside it that isn't signed.
        let more = text.replacen(
            "</ds:Signature>",
            "<ds:Object><Note>And more.</Note></ds:Object></ds:Signature>",
            1,
        );
        assert_eq!(one(&more), (Integrity::Intact, Coverage::Part));
    }
    let changed = fixture!("enveloping.xml").replacen("Agreed.", "Refused.", 1);
    assert_eq!(one(&changed), ALTERED);
}

/// A signature over one element says so, and another element put where it
/// was (signature wrapping) never passes for signed.
#[test]
fn a_signature_over_a_part_never_covers_the_whole() {
    for text in [
        fixture!("part-exclusive.xml"),
        fixture!("part-inclusive.xml"),
    ] {
        const PART: (Integrity, Coverage) = (Integrity::Intact, Coverage::Part);
        assert_eq!(one(text), PART);
        assert_eq!(one(&text.replacen(">1000<", ">9000<", 1)), PART);
        assert_eq!(one(&text.replacen("Café", "Cake", 1)), ALTERED);
        // The signed element moved into the signature, a forged one with
        // another id, or the same, in its place.
        let start = text.find("<inv:Lines").unwrap();
        let end = text.find("</inv:Lines>").unwrap() + "</inv:Lines>".len();
        let lines = &text[start..end];
        let forged = |id: &str| {
            text.replacen(
                lines,
                &format!("<inv:Lines Id=\"{id}\"><Line amount=\"9\"/></inv:Lines>"),
                1,
            )
            .replacen(
                "</ds:Signature>",
                &format!("<ds:Object>{lines}</ds:Object></ds:Signature>"),
                1,
            )
        };
        let moved = one(&forged("other"));
        assert_ne!(moved.1, Coverage::Whole);
        assert_eq!(one(&forged("lines")), unchecked(Unchecked::Damaged));
    }
}

#[test]
fn something_unsigned_inside_a_signature_shows() {
    let text = fixture!("enveloped.xml");
    for more in [
        "<ds:Object><Note>And more.</Note></ds:Object>",
        "<Note xmlns=\"\">And more.</Note>",
    ] {
        let with = text.replacen("</ds:Signature>", &format!("{more}</ds:Signature>"), 1);
        assert_eq!(one(&with), (Integrity::Intact, Coverage::Part));
    }
}

/// Two people signing: each leaves out both signatures, by XPath as signing
/// software writes it. Without that, the second changes what the first
/// signed.
#[test]
fn signatures_side_by_side_are_each_checked() {
    let text = fixture!("two-signers.xml");
    let found = check(text);
    assert_eq!(found.len(), 2);
    for s in &found {
        assert_eq!((s.integrity, s.coverage), WHOLE);
    }
    // A forged third beside them carrying something of its own.
    let third = "<ds:Signature xmlns:ds=\"http://www.w3.org/2000/09/xmldsig#\"><ds:Object><Note/></ds:Object></ds:Signature>";
    let found = check(&text.replacen("</inv:Invoice>", &format!("{third}</inv:Invoice>"), 1));
    assert_eq!(found.len(), 3);
    assert_eq!(found[0].coverage, Coverage::Part);
    assert_eq!(found[1].coverage, Coverage::Part);
    assert_eq!(found[2].integrity, Integrity::Unchecked(Unchecked::Damaged));
    // Another XPath isn't evaluated.
    let other = text.replacen("not(ancestor-or-self::ds:Signature)", "true()", 1);
    assert_ne!(check(&other)[0].integrity, Integrity::Intact);
}

#[test]
fn what_cant_be_checked_is_never_called_good_or_altered() {
    assert_eq!(one(fixture!("sha1.xml")), unchecked(Unchecked::Weak));
    let text = fixture!("enveloped.xml");
    // Another certificate named than the one that signed: signed itself, so
    // the one here was swapped in.
    assert_eq!(
        one(fixture!("other-certificate-named.xml")),
        unchecked(Unchecked::Damaged)
    );
    let start = text.find("<ds:KeyInfo>").unwrap();
    let end = text.find("</ds:KeyInfo>").unwrap() + "</ds:KeyInfo>".len();
    let anonymous = format!("{}{}", &text[..start], &text[end..]);
    assert_eq!(one(&anonymous), unchecked(Unchecked::NoCertificate));
    for (from, to, why) in [
        (
            "xmldsig-more#rsa-sha256",
            "xmldsig-more#unknown",
            Unchecked::Unsupported,
        ),
        ("<ds:SignatureMethod ", "<ds:Unknown ", Unchecked::Damaged),
    ] {
        let to_end = from.replace('<', "</").trim_end().to_owned() + ">";
        let changed = text
            .replacen(from, to, 1)
            .replacen(&to_end, "</ds:Unknown>", 1);
        assert_eq!(one(&changed), unchecked(why), "{from}");
    }
    // A digest in the SignedInfo changed to match: nobody signed it.
    let at = text.find("<ds:DigestValue>").unwrap() + "<ds:DigestValue>".len();
    let mut forged = text.to_owned();
    let other = if &text[at..=at] == "A" { "B" } else { "A" };
    forged.replace_range(at..=at, other);
    assert_eq!(one(&forged), ALTERED);
}

/// A signature element made up around nothing: no reference, a reference to
/// itself, to another file, and to an address.
#[test]
fn hostile_signatures_are_refused_without_harm() {
    let made = |references: &str| {
        format!(
            "<a><ds:Signature xmlns:ds=\"http://www.w3.org/2000/09/xmldsig#\"><ds:SignedInfo><ds:CanonicalizationMethod Algorithm=\"http://www.w3.org/2001/10/xml-exc-c14n#\"/><ds:SignatureMethod Algorithm=\"http://www.w3.org/2001/04/xmldsig-more#rsa-sha256\"/>{references}</ds:SignedInfo><ds:SignatureValue>AAAA</ds:SignatureValue></ds:Signature></a>"
        )
    };
    for references in [
        String::new(),
        "<ds:Reference URI=\"file:///etc/passwd\"/>".to_owned(),
        "<ds:Reference URI=\"#xpointer(/)\"/>".repeat(10_000),
    ] {
        let (integrity, coverage) = one(&made(&references));
        assert!(matches!(integrity, Integrity::Unchecked(_)));
        assert_eq!(coverage, Coverage::Unknown);
    }
    let many = format!("<a>{}</a>", made("").repeat(500));
    assert_eq!(check(&many).len(), super::MAX_SIGNATURES);
}
