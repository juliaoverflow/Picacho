//! LibrePGP (draft-koch-librepgp), GnuPG's own branch of OpenPGP, tested
//! with what GnuPG 2.4.9 writes (`librepgp/`, made for these tests).
//!
//! A key GnuPG 2.3 or later makes says it reads the OCB Encrypted Data
//! packet (tag 20, §5.16), so other GnuPG users' mail to it comes in one:
//! pgp opens it when asked to (`nested::unwrap_message`). Version 5 keys and
//! signatures (§5.2.3, §5.5.2), and Kyber, whose keys are version 5, need
//! support in pgp first. None of these are written: §5.2.3.26's features are
//! never read as asking for more than SEIPD v1.
#![cfg(test)]

use super::{Keyring, Protect, Signature, open, protect, reads_seipd_v2};
use base64::Engine as _;
use pgp::packet::PacketTrait as _;
use pgp::types::Tag;
use std::io::Read as _;

const LENA_SECRET: &str = include_str!("librepgp/lena-secret.asc");
const OLGA_PUBLIC: &str = include_str!("librepgp/olga-public.asc");
const VERA_V5_PUBLIC: &str = include_str!("librepgp/vera-v5-public.asc");
const VERA_V5_SECRET: &str = include_str!("librepgp/vera-v5-secret.asc");
/// To Lena from Olga, with GnuPG's own defaults: compressed, in one chunk.
const OCB_SIGNED: &str = include_str!("librepgp/ocb-signed.asc");
/// Not compressed, in chunks of 64 bytes.
const OCB_CHUNKS: &str = include_str!("librepgp/ocb-chunks.asc");
const OCB_SIGNED_BY_V5: &str = include_str!("librepgp/ocb-signed-by-v5.asc");
const TO_V5: &str = include_str!("librepgp/to-v5.asc");
const V5_SIGNATURE: &str = include_str!("librepgp/v5-signature.asc");
const PLAIN: &str = "Content-Type: text/plain; charset=utf-8\r\n\r\nMeet at noon.";

fn lenas() -> Keyring {
    let mut ring = Keyring::default();
    ring.import(LENA_SECRET, "").unwrap();
    ring.import(OLGA_PUBLIC, "").unwrap();
    ring
}

fn mail(from: &str, armored: &str) -> Vec<u8> {
    let armored = armored.replace('\n', "\r\n");
    format!(
        "From: {from}\r\nTo: Lena <lena@example.org>\r\nSubject: Plans\r\nMIME-Version: 1.0\r\nContent-Type: multipart/encrypted; protocol=\"application/pgp-encrypted\"; boundary=\"b\"\r\n\r\n--b\r\nContent-Type: application/pgp-encrypted\r\n\r\nVersion: 1\r\n\r\n--b\r\nContent-Type: application/octet-stream\r\n\r\n{armored}\r\n--b--\r\n"
    )
    .into_bytes()
}

fn binary(armored: &str) -> Vec<u8> {
    let mut out = Vec::new();
    pgp::armor::Dearmor::new(std::io::Cursor::new(armored))
        .read_to_end(&mut out)
        .unwrap();
    out
}

fn armor(binary: &[u8]) -> String {
    let encoded = base64::engine::general_purpose::STANDARD.encode(binary);
    let lines: Vec<&str> = encoded
        .as_bytes()
        .chunks(64)
        .map(|l| std::str::from_utf8(l).unwrap())
        .collect();
    format!(
        "-----BEGIN PGP MESSAGE-----\n\n{}\n-----END PGP MESSAGE-----\n",
        lines.join("\n")
    )
}

/// Mail GnuPG encrypts with OCB opens, its signature checked, as PGP/MIME
/// and as inline PGP.
#[test]
fn ocb_encrypted_mail_opens() {
    let ring = lenas();
    let olga = Signature::Good("Olga <olga@example.org>".into());
    let (readable, verdict) = open(&mail("Olga <olga@example.org>", OCB_SIGNED), &ring).unwrap();
    assert!(verdict.decrypted);
    assert_eq!(verdict.signature, olga);
    assert!(readable.ends_with(b"\r\n\r\nMeet at noon.\r\n"));

    let (readable, verdict) = open(&mail("Olga <olga@example.org>", OCB_CHUNKS), &ring).unwrap();
    assert_eq!(verdict.signature, olga);
    let text = String::from_utf8(readable).unwrap();
    assert!(text.contains("Line 01 of") && text.ends_with("Line 20 of a longer message.\r\n"));

    let inline = format!(
        "From: Olga <olga@example.org>\r\nSubject: Plans\r\nContent-Type: text/plain\r\n\r\n{OCB_SIGNED}"
    );
    let (readable, verdict) = open(inline.as_bytes(), &ring).unwrap();
    assert!(verdict.decrypted);
    assert_eq!(verdict.signature, olga);
    assert!(String::from_utf8_lossy(&readable).contains("Meet at noon."));
}

/// Changed, cut short or with a chunk left out, nothing of it is shown.
#[test]
fn damaged_ocb_mail_shows_nothing() {
    let ring = lenas();
    let whole = binary(OCB_CHUNKS);
    // The session key's packet, then tag 20: a kilobyte (a partial length),
    // and the rest with a two-octet or one-octet length.
    let at = 2 + usize::from(whole[1]);
    assert_eq!((whole[0], &whole[at..at + 2]), (0x84, &[0xd4, 0xea][..]));
    let (first, rest) = whole[at + 2..].split_at(1024);
    let rest = &rest[if rest[0] < 192 { 1 } else { 2 }..];
    let body = &[first, rest].concat()[..];
    let with = |body: &[u8]| {
        let mut out = whole[..at].to_vec();
        out.extend([0xd4, 0xff]);
        out.extend((body.len() as u32).to_be_bytes());
        out.extend(body);
        mail("Olga <olga@example.org>", &armor(&out))
    };
    assert!(open(&with(body), &ring).is_some());
    // Version, cipher, mode, chunk size and nonce; then chunks of 64 bytes,
    // each with its tag of 16; a tag over everything last.
    let (head, chunks) = body.split_at(4 + 15);
    let (chunks, last) = chunks.split_at(chunks.len() - 16);
    for damaged in [
        [head, &chunks[..80 * 3], last].concat(),
        [head, &chunks[..80 * 3]].concat(),
        [head, &chunks[80..], last].concat(),
        [head, &chunks[80..160], &chunks[..80], &chunks[160..], last].concat(),
        [head, chunks].concat(),
        head.to_vec(),
    ] {
        assert!(open(&with(&damaged), &ring).is_none());
    }
    for flipped in [1, 3, 5, 30, body.len() - 1] {
        let mut damaged = body.to_vec();
        damaged[flipped] ^= 1;
        assert!(open(&with(&damaged), &ring).is_none(), "{flipped}");
    }
}

/// Mail to a key that says it reads OCB and version 5 keys is encrypted as
/// OpenPGP has it, which GnuPG reads as well.
#[test]
fn mail_to_a_gnupg_key_stays_openpgp() {
    let ring = lenas();
    let keys = ring.public_keys();
    assert!(keys.iter().all(|k| !reads_seipd_v2(k)));
    let sent = protect(
        b"From: Lena <lena@example.org>\r\nTo: Olga <olga@example.org>\r\nSubject: Re: Plans\r\nContent-Type: text/plain\r\n\r\nFine.\r\n",
        "lena@example.org",
        &["olga@example.org".into()],
        Protect {
            sign: true,
            encrypt: true,
            ..Default::default()
        },
        &ring,
    )
    .unwrap();
    let (armored, _) = crate::manage::crypto::encrypted_part(&sent).unwrap();
    let packets = pgp::packet::PacketParser::new(std::io::Cursor::new(binary(&armored)));
    let tags: Vec<Tag> = packets.map(|p| p.unwrap().tag()).collect();
    assert_eq!(tags.last(), Some(&Tag::SymEncryptedProtectedData));
    assert!(!tags.contains(&Tag::GnupgAeadData));
}

/// What pgp can't read yet fails as a key that isn't there does: a
/// signature is by an unknown key, never bad, and the mail still opens.
#[test]
fn version_5_keys_and_signatures_are_unknown() {
    let mut ring = lenas();
    assert!(ring.import(VERA_V5_PUBLIC, "").is_err());
    assert!(ring.import(VERA_V5_SECRET, "").is_err());
    assert_eq!(ring.list().len(), 2);

    let (readable, verdict) =
        open(&mail("Vera <vera@example.org>", OCB_SIGNED_BY_V5), &ring).unwrap();
    assert!(verdict.decrypted);
    assert_eq!(verdict.signature, Signature::UnknownKey);
    assert!(readable.ends_with(b"Meet at noon.\r\n"));

    let signature = V5_SIGNATURE.replace('\n', "\r\n");
    let signed = format!(
        "From: Vera <vera@example.org>\r\nSubject: Plans\r\nContent-Type: multipart/signed; protocol=\"application/pgp-signature\"; micalg=pgp-sha512; boundary=\"b\"\r\n\r\n--b\r\n{PLAIN}\r\n\r\n--b\r\nContent-Type: application/pgp-signature\r\n\r\n{signature}\r\n--b--\r\n"
    );
    let (_, verdict) = open(signed.as_bytes(), &ring).unwrap();
    assert_eq!(verdict.signature, Signature::UnknownKey);

    assert!(open(&mail("Olga <olga@example.org>", TO_V5), &ring).is_none());
}

/// A signature that can't be read, put first, doesn't hide that another,
/// by a key that's here, doesn't match.
#[test]
fn an_unread_signature_doesnt_hide_a_bad_one() {
    let ring = lenas();
    let sent = protect(
        b"From: Lena <lena@example.org>\r\nTo: Olga <olga@example.org>\r\nSubject: Plans\r\nContent-Type: text/plain\r\n\r\nMeet at noon.\r\n",
        "lena@example.org",
        &["olga@example.org".into()],
        Protect {
            sign: true,
            ..Default::default()
        },
        &ring,
    )
    .unwrap();
    let sent = String::from_utf8(sent).unwrap().replace("\r\n", "\n");
    let start = sent.find("-----BEGIN PGP SIGNATURE-----").unwrap();
    let end = "-----END PGP SIGNATURE-----";
    let end = start + sent[start..].find(end).unwrap() + end.len();
    let known = binary(&sent[start..end]);
    let unread = binary(V5_SIGNATURE);
    for both in [[&unread[..], &known], [&known[..], &unread]] {
        let armored = armor(&both.concat()).replace("PGP MESSAGE", "PGP SIGNATURE");
        let text = format!(
            "From: Lena <lena@example.org>\nContent-Type: text/plain\n\n-----BEGIN PGP SIGNED MESSAGE-----\nHash: SHA512\n\nMeet at dusk.\n{armored}"
        );
        let (_, verdict) = open(text.as_bytes(), &ring).unwrap();
        assert_eq!(verdict.signature, Signature::Bad);
    }
}
