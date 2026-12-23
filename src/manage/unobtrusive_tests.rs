use super::*;
use crate::manage::{openpgp, smime};
use openssl::x509::{X509, store::X509StoreBuilder};

/// The draft's Appendix A, with the keys it names: draft-bre-openpgp-samples'
/// and RFC 9216's.
macro_rules! fixture {
    ($name:literal) => {
        include_str!(concat!("../../tests/fixtures/unobtrusive/", $name))
    };
}
const ALICE_BOB: &str = fixture!("alice-bob.eml");
const DAVID_ALICE: &str = fixture!("david-alice.eml");
const ALICE_DAVID: &str = fixture!("alice-david.eml");
const TWO_KEYS: &str = fixture!("alice-two-keys.eml");
const CARLOS_DANA: &str = fixture!("carlos-dana.eml");
const ALICE: &str = fixture!("alice-v4.asc");
const ALICE_V6: &str = fixture!("alice-v6.asc");
const DAVID: &str = fixture!("david.asc");

fn crlf(text: &str) -> Vec<u8> {
    text.replace('\n', "\r\n").into_bytes()
}
fn ring(keys: &[&str]) -> openpgp::Keyring {
    let mut ring = openpgp::Keyring::default();
    for key in keys {
        assert_eq!(ring.import(key, "").unwrap(), 1);
    }
    ring
}

#[test]
fn the_drafts_openpgp_messages_are_signed() {
    let all = ring(&[ALICE, ALICE_V6, DAVID]);
    for (message, who, body) in [
        (ALICE_BOB, "Alice Lovelace", "delete it promptly."),
        (DAVID_ALICE, "David Deluxe", "All the best,"),
        (ALICE_DAVID, "Alice Lovelace", "logo.png"),
        (TWO_KEYS, "Alice Lovelace", "acknowledgements"),
    ] {
        // Also as saved with bare line feeds.
        for raw in [crlf(message), message.as_bytes().to_vec()] {
            let (readable, verdict) = openpgp::open(&raw, &all).expect("signed");
            assert!(
                matches!(&verdict.signature, openpgp::Signature::Good(w) if w.contains(who)),
                "{verdict:?}"
            );
            assert_eq!(verdict.from_mismatch, None);
            let text = String::from_utf8(readable).unwrap();
            assert!(text.contains(body) && !text.contains("Sig:"), "{text}");
            assert_eq!(text.matches("\r\nSubject: ").count(), 1, "{text}");
            assert_eq!(text.matches("From: ").count(), 1, "{text}");
        }
    }
}

/// §6.6: one signature that checks out is enough.
#[test]
fn either_of_two_keys_will_do() {
    for key in [ALICE, ALICE_V6] {
        let opened = openpgp::open(&crlf(TWO_KEYS), &ring(&[key]));
        assert!(matches!(
            opened.unwrap().1.signature,
            openpgp::Signature::Good(_)
        ));
    }
    let broken = TWO_KEYS.replacen("wnUEABYKAB0W", "wnUEABYKAB0X", 1);
    assert_ne!(broken, TWO_KEYS);
    assert!(openpgp::open(&crlf(&broken), &ring(&[ALICE, ALICE_V6])).is_some());
}

/// §6.5: nothing is said of a signature that fails, or of one by a key
/// that isn't here or is someone else's.
#[test]
fn a_signature_that_fails_is_no_signature() {
    let all = ring(&[ALICE, DAVID]);
    let changed = ALICE_BOB.replace("delete it promptly", "send me your password");
    assert_eq!(openpgp::open(&crlf(&changed), &all), None);
    assert_eq!(openpgp::open(&crlf(ALICE_BOB), &ring(&[DAVID])), None);
    let posing = ALICE_BOB.replace("alice@openpgp.example", "mallory@openpgp.example");
    assert_eq!(openpgp::open(&crlf(&posing), &all), None);
}

/// §5.5: line ends, and empty lines at the end, may change on the way.
#[test]
fn line_ends_may_change_on_the_way() {
    let more = ALICE_BOB.replace("--913--\n", "--913--\n\n\n\n");
    let fewer = ALICE_BOB.replace("--913--\n\n", "--913--\n");
    for message in [more, fewer] {
        assert_ne!(message, ALICE_BOB);
        assert!(openpgp::open(&crlf(&message), &ring(&[ALICE])).is_some());
    }
}

/// §6.1 and §6.7: where a signature counts.
#[test]
fn only_the_messages_own_leading_fields_count() {
    assert!(find(&crlf(ALICE_BOB)).is_some());
    let (head, body) = ALICE_BOB.split_once("\n\n").unwrap();
    let extra = "--5d6\nContent-Type: text/plain\n\nBuy now.\n--5d6--";
    for (why, message) in [
        (
            "another kind",
            ALICE_BOB.replace("multipart/mixed", "multipart/related"),
        ),
        ("two parts", ALICE_BOB.replace("--5d6--", extra)),
        ("not closed", ALICE_BOB.replace("--5d6--", "")),
        ("no hp", ALICE_BOB.replace("; hp=\"clear\"", "")),
        (
            "hp=cipher",
            ALICE_BOB.replace("hp=\"clear\"", "hp=\"cipher\""),
        ),
        (
            "a field before it",
            ALICE_BOB.replace("Sig: t=p", "X-A: b\nSig: t=p"),
        ),
        (
            "another sender outside",
            ALICE_BOB.replacen("alice@openpgp.example", "eve@openpgp.example", 1),
        ),
        (
            "two senders outside",
            ALICE_BOB.replacen("MIME-Version", "From: eve@openpgp.example\nMIME-Version", 1),
        ),
        (
            "inside another part",
            format!(
                "{}\n\n--x\n{head}\n\n{body}\n--x--\n",
                head.replace("5d6", "x")
            ),
        ),
        ("unknown type", ALICE_BOB.replace("t=p", "t=x")),
        ("not base64", ALICE_BOB.replace("b=wnUE", "b=*nUE")),
    ] {
        assert_eq!(find(&crlf(&message)), None, "{why}");
    }
}

#[test]
fn the_drafts_cms_message_is_signed() {
    let mut store = X509StoreBuilder::new().unwrap();
    store
        .add_cert(X509::from_pem(fixture!("lamps-ed25519-ca.pem").as_bytes()).unwrap())
        .unwrap();
    let trusting = store.build();
    let nobody = X509StoreBuilder::new().unwrap().build();
    let certs = smime::Certificates::default();
    let raw = crlf(CARLOS_DANA);
    let (readable, verdict, signer) = smime::open_with(&raw, &certs, &trusting).unwrap();
    assert_eq!(
        verdict.signature,
        smime::Signature::Good("carlos@smime.example".into())
    );
    assert!(signer.is_some());
    let text = String::from_utf8(readable).unwrap();
    assert!(
        text.contains("Ahoy Dana--") && !text.contains("Sig:"),
        "{text}"
    );
    assert_eq!(text.matches("\r\nSubject: ").count(), 1, "{text}");
    // Changed, or by a certificate nobody vouches for: unsigned mail.
    let changed = String::from_utf8(raw.clone())
        .unwrap()
        .replace("Thursday", "Friday");
    assert!(smime::open_with(changed.as_bytes(), &certs, &trusting).is_none());
    assert!(smime::open_with(&raw, &certs, &nobody).is_none());
}
