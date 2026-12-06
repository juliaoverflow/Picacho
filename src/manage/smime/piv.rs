//! Native PIV (NIST SP 800-73-4) over PC/SC (`sync/pcsc.rs`): S/MIME
//! identities on a YubiKey's PIV applet or a PIV smart card, with no
//! PKCS#11 module installed (OpenSC, ykcs11). The same reader service the
//! OpenPGP cards use (`openpgp/card.rs`) carries the card's commands.
//!
//! The certificates are read from the card's certificate objects (the
//! authentication, signature, key management and card authentication
//! slots, and the twenty retired key management slots); a certificate for
//! an email address makes an identity whose key is that slot's. The PIN is
//! checked with VERIFY at each use, as a PKCS#11 session logs in; signing,
//! RSA decryption and ECDH happen on the card with GENERAL AUTHENTICATE.
//! RSA padding (PKCS#1 v1.5 for signatures, v1.5 or OAEP for the content
//! key) is applied and checked here, since a PIV card computes the raw RSA
//! operation only.
//!
//! The card is a stranger's device as far as parsing goes: every answer's
//! TLVs are bounds-checked, answers are limited to `MAX_ANSWER`, and a
//! compressed certificate to `MAX_CERTIFICATE`.
use super::token::{Hash, PinRefused, PrivateOps, TokenIdentity, ecdsa_der};
use anyhow::{Context, Result, bail, ensure};
use openssl::x509::X509;
use zeroize::Zeroizing;

/// `TokenIdentity::module` of an identity reached by native PIV rather
/// than through a PKCS#11 module (which is a library's path, never this).
pub const MODULE: &str = "pcsc:piv";

/// The PIV application's identifier (SP 800-73-4 Part 1 §2.2), without
/// its version, as cards are selected by.
const AID: &[u8] = &[0xA0, 0x00, 0x00, 0x03, 0x08, 0x00, 0x00, 0x10, 0x00];

/// Most an answer to one command may be, with its `61xx` continuations:
/// PIV's largest data objects are a few kilobytes (SP 800-73-4 Part 1
/// Appendix A). A card answering more is refused.
pub(super) const MAX_ANSWER: usize = 64 * 1024;
/// Most a certificate stored compressed (YubiKey's CertInfo bit 0) may
/// inflate to; PIV certificates are a few kilobytes.
pub(super) const MAX_CERTIFICATE: usize = 32 * 1024;
/// The PIN's length (SP 800-73-4 Part 2 §3.2.1: six to eight bytes, padded
/// with 0xFF to eight). Checked before it is sent, so a PIN that can't be
/// right never costs one of the card's tries.
const MIN_PIN: usize = 6;
const MAX_PIN: usize = 8;

/// The key slots with their certificate objects (SP 800-73-4 Part 1
/// Table 4b): 9A authentication, 9C digital signature, 9D key management,
/// 9E card authentication, then the retired key management slots 82–95.
pub(super) fn slots() -> impl Iterator<Item = (u8, [u8; 3])> {
    [
        (0x9A, [0x5F, 0xC1, 0x05]),
        (0x9C, [0x5F, 0xC1, 0x0A]),
        (0x9D, [0x5F, 0xC1, 0x0B]),
        (0x9E, [0x5F, 0xC1, 0x01]),
    ]
    .into_iter()
    .chain((0x82u8..=0x95).map(|slot| (slot, [0x5F, 0xC1, 0x0D + (slot - 0x82)])))
}

/// The Card Holder Unique Identifier object, whose GUID names a card.
const CHUID: [u8; 3] = [0x5F, 0xC1, 0x02];

/// Sends one command APDU and gives back the card's answer with its status
/// word. PC/SC's transactions (`CardTransaction`) and, in tests, a
/// software card.
pub(super) trait Apdu {
    fn transmit(&mut self, command: &[u8]) -> Result<Vec<u8>>;
}

type Transaction<'t> = Box<dyn card_backend::CardTransaction + Send + Sync + 't>;

impl Apdu for Transaction<'_> {
    fn transmit(&mut self, command: &[u8]) -> Result<Vec<u8>> {
        // Short APDUs: up to 256 bytes and the status word per answer.
        card_backend::CardTransaction::transmit(self.as_mut(), command, 258)
            .map_err(|e| anyhow::anyhow!("{e}"))
    }
}

/// An answer's data and status word.
pub(super) struct Answer {
    pub data: Vec<u8>,
    pub sw: u16,
}

fn split_status(mut raw: Vec<u8>) -> Result<(Vec<u8>, u16)> {
    ensure!(raw.len() >= 2, "the card's answer has no status word");
    let sw = u16::from_be_bytes([raw[raw.len() - 2], raw[raw.len() - 1]]);
    raw.truncate(raw.len() - 2);
    Ok((raw, sw))
}

/// One command, its data sent in pieces of 255 bytes (command chaining,
/// ISO 7816-4 §5.1.1) where it is longer, its answer gathered from `61xx`
/// continuations (GET RESPONSE). `expect` asks for an answer (Le); VERIFY
/// expects none. The command, which may hold the PIN, is wiped after.
pub(super) fn command<A: Apdu + ?Sized>(
    card: &mut A,
    ins: u8,
    p1: u8,
    p2: u8,
    data: &[u8],
    expect: bool,
) -> Result<Answer> {
    let chunks: Vec<&[u8]> = if data.is_empty() {
        vec![&[]]
    } else {
        data.chunks(255).collect()
    };
    let last = chunks.len() - 1;
    for (i, chunk) in chunks.iter().enumerate() {
        let mut apdu = Zeroizing::new(Vec::with_capacity(chunk.len() + 6));
        apdu.extend_from_slice(&[if i < last { 0x10 } else { 0x00 }, ins, p1, p2]);
        if !chunk.is_empty() {
            // At most 255 by `chunks`.
            apdu.push(chunk.len() as u8);
            apdu.extend_from_slice(chunk);
        }
        if expect || i < last {
            apdu.push(0);
        }
        let (mut out, mut sw) = split_status(card.transmit(&apdu)?)?;
        if i < last {
            ensure!(
                sw == 0x9000,
                t!("security-keys-piv-card-refused", code = format!("{sw:04X}"))
            );
            continue;
        }
        // ISO 7816-4 §5.3.4: the wrong Le; asked again with the one given.
        if sw >> 8 == 0x6C && expect {
            if let Some(le) = apdu.last_mut() {
                *le = (sw & 0xFF) as u8;
            }
            (out, sw) = split_status(card.transmit(&apdu)?)?;
        }
        while sw >> 8 == 0x61 {
            ensure!(
                out.len() <= MAX_ANSWER,
                "the card's answer is longer than a PIV object can be"
            );
            let (more, next) =
                split_status(card.transmit(&[0x00, 0xC0, 0x00, 0x00, (sw & 0xFF) as u8])?)?;
            out.extend_from_slice(&more);
            sw = next;
        }
        ensure!(
            out.len() <= MAX_ANSWER,
            "the card's answer is longer than a PIV object can be"
        );
        return Ok(Answer { data: out, sw });
    }
    unreachable!("there is always a last piece")
}

// --- BER-TLV --------------------------------------------------------------------

/// One BER-TLV of a PIV answer (SP 800-73-4 Part 2 §2.3: tags of up to
/// three bytes, lengths of up to three): its tag, value, and what follows.
/// `None` where the input ends early or a length is of another form.
pub(super) fn tlv(input: &[u8]) -> Option<(u32, &[u8], &[u8])> {
    let (&first, mut rest) = input.split_first()?;
    let mut tag = u32::from(first);
    if first & 0x1F == 0x1F {
        for i in 0.. {
            let (&b, after) = rest.split_first()?;
            rest = after;
            tag = (tag << 8) | u32::from(b);
            if b & 0x80 == 0 {
                break;
            }
            if i == 1 {
                return None;
            }
        }
    }
    let (&l, mut rest) = rest.split_first()?;
    let len = match l {
        0..=0x7F => usize::from(l),
        0x81 => {
            let (&b, after) = rest.split_first()?;
            rest = after;
            usize::from(b)
        }
        0x82 => {
            let bytes = rest.get(..2)?;
            rest = &rest[2..];
            usize::from(u16::from_be_bytes([bytes[0], bytes[1]]))
        }
        _ => return None,
    };
    let value = rest.get(..len)?;
    Some((tag, value, &rest[len..]))
}

/// The value of the first TLV tagged `tag` among those `input` holds side
/// by side.
pub(super) fn find(mut input: &[u8], tag: u32) -> Option<&[u8]> {
    while !input.is_empty() {
        let (t, value, rest) = tlv(input)?;
        if t == tag {
            return Some(value);
        }
        input = rest;
    }
    None
}

/// A BER-TLV with `tag`'s bytes and `value`.
pub(super) fn ber(tag: &[u8], value: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(tag.len() + value.len() + 4);
    out.extend_from_slice(tag);
    match value.len() {
        n @ 0..=0x7F => out.push(n as u8),
        n @ 0x80..=0xFF => out.extend_from_slice(&[0x81, n as u8]),
        n => {
            let n = u16::try_from(n).unwrap_or(u16::MAX);
            out.push(0x82);
            out.extend_from_slice(&n.to_be_bytes());
        }
    }
    out.extend_from_slice(value);
    out
}

// --- The card -------------------------------------------------------------------

/// Selects the PIV application; false where the card has none.
pub(super) fn select<A: Apdu + ?Sized>(card: &mut A) -> Result<bool> {
    let answer = command(card, 0xA4, 0x04, 0x00, AID, true)?;
    Ok(answer.sw == 0x9000)
}

/// A data object's content (the value of its 0x53 container), or `None`
/// where the card has none.
pub(super) fn read_object<A: Apdu + ?Sized>(card: &mut A, tag: [u8; 3]) -> Result<Option<Vec<u8>>> {
    let answer = command(card, 0xCB, 0x3F, 0xFF, &ber(&[0x5C], &tag), true)?;
    if answer.sw != 0x9000 {
        return Ok(None);
    }
    Ok(find(&answer.data, 0x53).map(<[u8]>::to_vec))
}

/// The certificate a certificate object holds (SP 800-73-4 Part 1 Table
/// 10: 0x70 the certificate, 0x71 CertInfo), inflated where CertInfo says
/// it is compressed (gzip, as YubiKeys store large ones).
pub(super) fn certificate_in(object: &[u8]) -> Option<X509> {
    let der = find(object, 0x70)?;
    let info = find(object, 0x71)
        .and_then(|i| i.first().copied())
        .unwrap_or(0);
    if info & 0x01 == 0 {
        return X509::from_der(der).ok();
    }
    use std::io::Read as _;
    let mut inflated = Vec::new();
    flate2::read::GzDecoder::new(der)
        .take(MAX_CERTIFICATE as u64 + 1)
        .read_to_end(&mut inflated)
        .ok()?;
    if inflated.len() > MAX_CERTIFICATE {
        return None;
    }
    X509::from_der(&inflated).ok()
}

/// What names a card from one use to the next: a YubiKey's serial number
/// (its GET SERIAL, `F8`), else the CHUID's GUID (or FASC-N), else the
/// SHA-256 of the first certificate on it. With whether it is a YubiKey.
pub(super) fn serial<A: Apdu + ?Sized>(card: &mut A) -> Result<(String, bool)> {
    let answer = command(card, 0xF8, 0x00, 0x00, &[], true)?;
    if answer.sw == 0x9000 && answer.data.len() == 4 {
        let number = u32::from_be_bytes([
            answer.data[0],
            answer.data[1],
            answer.data[2],
            answer.data[3],
        ]);
        return Ok((number.to_string(), true));
    }
    if let Some(chuid) = read_object(card, CHUID)? {
        let named = find(&chuid, 0x34)
            .filter(|g| g.iter().any(|b| *b != 0))
            .or_else(|| find(&chuid, 0x30).filter(|f| f.iter().any(|b| *b != 0)));
        if let Some(id) = named {
            return Ok((hex(id), false));
        }
    }
    for (_, object) in slots() {
        if let Some(cert) = read_object(card, object)?
            .as_deref()
            .and_then(certificate_in)
        {
            let digest = cert.digest(openssl::hash::MessageDigest::sha256())?;
            return Ok((format!("cert-{}", hex(&digest[..16])), false));
        }
    }
    bail!(t!("security-keys-no-identity-on-the-token"))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Checks the PIN (VERIFY, the PIV application PIN `80`). A wrong one says
/// how many tries are left; one of the wrong length isn't sent.
pub(super) fn verify<A: Apdu + ?Sized>(card: &mut A, pin: &str) -> Result<()> {
    let bytes = pin.as_bytes();
    ensure!(!pin.trim().is_empty(), t!("security-keys-enter-the-pin"));
    ensure!(
        (MIN_PIN..=MAX_PIN).contains(&bytes.len()),
        t!("security-keys-piv-pin-length")
    );
    let mut padded = Zeroizing::new([0xFFu8; MAX_PIN]);
    padded[..bytes.len()].copy_from_slice(bytes);
    let answer = command(card, 0x20, 0x00, 0x80, &padded[..], false)?;
    match answer.sw {
        0x9000 => Ok(()),
        0x6983 | 0x63C0 => Err(PinRefused(t!("security-keys-the-pin-is-blocked").into()).into()),
        sw if sw & 0xFFF0 == 0x63C0 => {
            Err(PinRefused(t!("security-keys-wrong-pin", tries = i64::from(sw & 0x0F))).into())
        }
        sw => bail!(t!(
            "security-keys-piv-card-refused",
            code = format!("{sw:04X}")
        )),
    }
}

/// How a slot's key is used: its slot, PIV algorithm and size in bytes
/// (the modulus, or the curve's field).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Key {
    pub slot: u8,
    pub algorithm: u8,
    pub size: usize,
    pub rsa: bool,
}

impl Key {
    /// The key behind `cert` in `slot` (SP 800-78-4 Table 6-2: RSA 1024,
    /// 2048, 3072 and 4096, ECC P-256 and P-384).
    pub(super) fn of(slot: u8, cert: &X509) -> Result<Self> {
        let public = cert.public_key()?;
        if let Ok(rsa) = public.rsa() {
            let bits = rsa.n().num_bits();
            let algorithm = match bits {
                1024 => 0x06,
                2048 => 0x07,
                3072 => 0x05,
                4096 => 0x16,
                _ => bail!(t!("security-keys-piv-unsupported-key")),
            };
            return Ok(Self {
                slot,
                algorithm,
                size: (bits as usize).div_ceil(8),
                rsa: true,
            });
        }
        let ec = public
            .ec_key()
            .map_err(|_| anyhow::anyhow!(t!("security-keys-piv-unsupported-key")))?;
        let (algorithm, size) = match ec.group().curve_name() {
            Some(openssl::nid::Nid::X9_62_PRIME256V1) => (0x11, 32),
            Some(openssl::nid::Nid::SECP384R1) => (0x14, 48),
            _ => bail!(t!("security-keys-piv-unsupported-key")),
        };
        Ok(Self {
            slot,
            algorithm,
            size,
            rsa: false,
        })
    }
}

/// GENERAL AUTHENTICATE (SP 800-73-4 Part 2 §3.2.4) with the slot's key:
/// `tag` 0x81 a challenge (signing, RSA decryption), 0x85 the other
/// party's point (ECDH). The answer's 0x82 response.
fn authenticate<A: Apdu + ?Sized>(
    card: &mut A,
    key: &Key,
    tag: u8,
    input: &[u8],
) -> Result<Vec<u8>> {
    let body = [ber(&[0x82], &[]), ber(&[tag], input)].concat();
    let data = ber(&[0x7C], &body);
    let answer = command(card, 0x87, key.algorithm, key.slot, &data, true)?;
    match answer.sw {
        0x9000 => {}
        0x6A80 | 0x6A86 => bail!(t!("security-keys-the-key-isnt-on-the-token")),
        sw => bail!(t!(
            "security-keys-piv-card-refused",
            code = format!("{sw:04X}")
        )),
    }
    find(&answer.data, 0x7C)
        .and_then(|d| find(d, 0x82))
        .map(<[u8]>::to_vec)
        .context("the card's answer has no response")
}

/// `bytes` with zeros in front to `len`; longer ones as they are.
fn left_pad(bytes: &[u8], len: usize) -> Vec<u8> {
    let mut out = vec![0u8; len.saturating_sub(bytes.len())];
    out.extend_from_slice(bytes);
    out
}

/// DigestInfo's prefix for SHA-256 (RFC 8017 §9.2, note 1).
const SHA256_DIGEST_INFO: [u8; 19] = [
    0x30, 0x31, 0x30, 0x0d, 0x06, 0x09, 0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x01, 0x05,
    0x00, 0x04, 0x20,
];

/// EMSA-PKCS1-v1_5 (RFC 8017 §9.2) of a SHA-256 digest for a modulus of
/// `k` bytes.
pub(super) fn pkcs1_signature_block(digest: &[u8], k: usize) -> Result<Vec<u8>> {
    let t_len = SHA256_DIGEST_INFO.len() + digest.len();
    ensure!(k >= t_len + 11, "the RSA key is too short");
    let mut em = Vec::with_capacity(k);
    em.extend_from_slice(&[0x00, 0x01]);
    em.resize(k - t_len - 1, 0xFF);
    em.push(0x00);
    em.extend_from_slice(&SHA256_DIGEST_INFO);
    em.extend_from_slice(digest);
    Ok(em)
}

/// RSAES-PKCS1-v1_5 decoding (RFC 8017 §7.2.2): the message in `em`.
pub(super) fn pkcs1_unpad(em: &[u8]) -> Result<Vec<u8>> {
    let bad = || anyhow::anyhow!("the content key couldn't be decrypted");
    if em.len() < 11 || em[0] != 0 || em[1] != 2 {
        return Err(bad());
    }
    let separator = em[2..].iter().position(|b| *b == 0).ok_or_else(bad)?;
    if separator < 8 {
        return Err(bad());
    }
    Ok(em[2 + separator + 1..].to_vec())
}

/// MGF1 (RFC 8017 §B.2.1) of `seed` to `len` bytes.
fn mgf1(hash: Hash, seed: &[u8], len: usize) -> Result<Zeroizing<Vec<u8>>> {
    let mut out = Zeroizing::new(Vec::with_capacity(len + 64));
    let mut counter: u32 = 0;
    while out.len() < len {
        let mut h = openssl::hash::Hasher::new(hash.digest())?;
        h.update(seed)?;
        h.update(&counter.to_be_bytes())?;
        out.extend_from_slice(&h.finish()?);
        counter += 1;
    }
    out.truncate(len);
    Ok(out)
}

/// RSAES-OAEP decoding (RFC 8017 §7.1.2) with an empty label and MGF1
/// over the same hash. Every check is made before any is answered, and
/// all fail alike.
pub(super) fn oaep_unpad(em: &[u8], hash: Hash) -> Result<Vec<u8>> {
    let bad = || anyhow::anyhow!("the content key couldn't be decrypted");
    let h_len = hash.digest().size();
    let k = em.len();
    if k < 2 * h_len + 2 {
        return Err(bad());
    }
    let (masked_seed, masked_db) = em[1..].split_at(h_len);
    let seed_mask = mgf1(hash, masked_db, h_len)?;
    let seed: Zeroizing<Vec<u8>> = Zeroizing::new(
        masked_seed
            .iter()
            .zip(seed_mask.iter())
            .map(|(a, b)| a ^ b)
            .collect(),
    );
    let db_mask = mgf1(hash, &seed, k - h_len - 1)?;
    let db: Zeroizing<Vec<u8>> = Zeroizing::new(
        masked_db
            .iter()
            .zip(db_mask.iter())
            .map(|(a, b)| a ^ b)
            .collect(),
    );
    let label_hash = openssl::hash::hash(hash.digest(), b"")?;
    let mut good = em[0] == 0;
    good &= openssl::memcmp::eq(&db[..h_len], &label_hash);
    // The first byte after the padding's zeros must be 0x01.
    let start = db[h_len..].iter().position(|b| *b != 0).map(|i| i + h_len);
    match start {
        Some(i) if good && db[i] == 0x01 => Ok(db[i + 1..].to_vec()),
        _ => Err(bad()),
    }
}

/// The card's signature over `data` (SHA-256): PKCS#1 v1.5 for RSA, a DER
/// ECDSA-Sig-Value for EC.
pub(super) fn sign_on<A: Apdu + ?Sized>(card: &mut A, key: &Key, data: &[u8]) -> Result<Vec<u8>> {
    let digest = openssl::hash::hash(openssl::hash::MessageDigest::sha256(), data)?;
    if key.rsa {
        let block = pkcs1_signature_block(&digest, key.size)?;
        return Ok(left_pad(&authenticate(card, key, 0x81, &block)?, key.size));
    }
    // ECDSA signs the hash as an integer (FIPS 186-4 §6.4): shorter than
    // the field, it is padded in front; longer, its leftmost bytes.
    let input = if digest.len() >= key.size {
        digest[..key.size].to_vec()
    } else {
        left_pad(&digest, key.size)
    };
    let signature = authenticate(card, key, 0x81, &input)?;
    // PIV answers DER; a card answering r‖s is written as DER here.
    if signature.first() == Some(&0x30) {
        Ok(signature)
    } else {
        ecdsa_der(&signature)
    }
}

/// RSA: the content key `encrypted` holds, unwrapped on the card and
/// unpadded here (PKCS#1 v1.5, or OAEP with `oaep`'s hash).
pub(super) fn rsa_decrypt_on<A: Apdu + ?Sized>(
    card: &mut A,
    key: &Key,
    encrypted: &[u8],
    oaep: Option<Hash>,
) -> Result<Vec<u8>> {
    ensure!(key.rsa, "not an RSA key");
    ensure!(
        !encrypted.is_empty() && encrypted.len() <= key.size,
        "the encrypted key doesn't fit the RSA key"
    );
    let em = Zeroizing::new(left_pad(
        &authenticate(card, key, 0x81, &left_pad(encrypted, key.size))?,
        key.size,
    ));
    match oaep {
        None => pkcs1_unpad(&em),
        Some(hash) => oaep_unpad(&em, hash),
    }
}

/// EC: the shared secret (its x coordinate) with the other party's point.
pub(super) fn ecdh_on<A: Apdu + ?Sized>(card: &mut A, key: &Key, point: &[u8]) -> Result<Vec<u8>> {
    ensure!(!key.rsa, "not an EC key");
    ensure!(
        point.len() == 2 * key.size + 1 && point.first() == Some(&0x04),
        "the other party's point isn't on the card's curve"
    );
    let secret = authenticate(card, key, 0x85, point)?;
    ensure!(
        secret.len() == key.size,
        "the card's shared secret has the wrong length"
    );
    Ok(secret)
}

/// What one card holds for adding.
#[derive(Debug)]
pub(super) enum Card {
    /// No PIV application.
    NotPiv,
    /// No certificate for an email address with a key PIV can use.
    Nothing,
    /// Only identities added already (`Known`): the PIN isn't sent.
    Known,
    /// Its identities; the PIN was checked.
    Found(Vec<TokenIdentity>),
}

/// The identities on one card: its certificates for an email address,
/// each with its slot's key. Only a card with one not in `known` is sent
/// the PIN: a card with nothing new to add costs no PIN try.
pub(super) fn identities_on<A: Apdu + ?Sized>(
    card: &mut A,
    pin: &str,
    known: &super::token::Known,
) -> Result<Card> {
    if !select(card)? {
        return Ok(Card::NotPiv);
    }
    let mut found: Vec<(u8, X509)> = Vec::new();
    for (slot, object) in slots() {
        if let Some(cert) = read_object(card, object)?
            .as_deref()
            .and_then(certificate_in)
            && !super::emails(&cert).is_empty()
            && Key::of(slot, &cert).is_ok()
        {
            found.push((slot, cert));
        }
    }
    if found.is_empty() {
        return Ok(Card::Nothing);
    }
    if found
        .iter()
        .all(|(_, c)| known.contains(&super::fingerprint(c)))
    {
        return Ok(Card::Known);
    }
    let (serial, yubikey) = serial(card)?;
    verify(card, pin)?;
    let label = if yubikey {
        t!("security-keys-piv-yubikey", serial = serial.clone())
    } else {
        t!(
            "security-keys-piv-card",
            serial = serial.chars().take(8).collect::<String>()
        )
    };
    found
        .into_iter()
        .map(|(slot, cert)| {
            Ok(TokenIdentity {
                module: MODULE.to_owned(),
                serial: serial.clone(),
                label: label.clone(),
                key_id: format!("{slot:02x}"),
                chain: String::from_utf8(cert.to_pem()?)?,
            })
        })
        .collect::<Result<Vec<_>>>()
        .map(Card::Found)
}

/// The identities on the first connected PIV card with any not added yet
/// (`known`); only that card is sent the PIN, which is kept. Another new
/// card is added by asking again, with its own PIN.
pub fn discover(pin: &str, known: &super::token::Known) -> Result<Vec<TokenIdentity>> {
    ensure!(!pin.trim().is_empty(), t!("security-keys-enter-the-pin"));
    let mut cards = crate::sync::pcsc::cards().map_err(|e| anyhow::anyhow!("{e}"))?;
    ensure!(!cards.is_empty(), t!("security-keys-insert-the-token"));
    let (mut any_piv, mut any_known) = (false, false);
    for card in &mut cards {
        let Ok(mut tx) = card.transaction(None) else {
            continue;
        };
        match identities_on(&mut tx, pin, known)? {
            Card::NotPiv => {}
            Card::Nothing => any_piv = true,
            Card::Known => any_known = true,
            Card::Found(found) => {
                for identity in &found {
                    crate::manage::hardware::remember_pin(&identity.pin_id(), pin);
                }
                return Ok(found);
            }
        }
    }
    ensure!(!any_known, super::token::AlreadyAdded);
    ensure!(any_piv, t!("security-keys-insert-the-token"));
    Err(super::token::NoIdentity.into())
}

/// Runs `work` on the card `identity` is on, its PIN checked.
fn with_card<T>(
    identity: &TokenIdentity,
    pin: &str,
    work: impl FnOnce(&mut dyn Apdu) -> Result<T>,
) -> Result<T> {
    let mut cards = crate::sync::pcsc::cards().map_err(|e| anyhow::anyhow!("{e}"))?;
    for card in &mut cards {
        let Ok(mut tx) = card.transaction(None) else {
            continue;
        };
        if !select(&mut tx)?
            || serial(&mut tx).ok().map(|(s, _)| s) != Some(identity.serial.clone())
        {
            continue;
        }
        if let Err(e) = verify(&mut tx, pin) {
            // A kept PIN the card refuses (changed elsewhere) would cost a
            // try at every message: it is forgotten, and asked for again.
            if e.downcast_ref::<PinRefused>().is_some() {
                crate::manage::hardware::forget_pin(&identity.pin_id());
            }
            return Err(e);
        }
        return work(&mut tx);
    }
    bail!(t!("security-keys-insert-the-token"))
}

/// The slot and key of an identity on a PIV card.
pub(super) fn key_of(identity: &TokenIdentity) -> Result<Key> {
    let slot = u8::from_str_radix(&identity.key_id, 16)
        .ok()
        .filter(|s| slots().any(|(known, _)| known == *s))
        .with_context(|| t!("security-keys-the-key-isnt-on-the-token"))?;
    let cert = identity
        .certificate()
        .context("the token's certificate can't be read")?;
    Key::of(slot, &cert)
}

/// Checks a PIV card's PIN.
pub fn unlock(identity: &TokenIdentity, pin: &str) -> Result<()> {
    with_card(identity, pin, |_| Ok(()))
}

/// An identity's key on its PIV card, with the PIN kept for it.
pub(super) struct CardKey<'a> {
    pub identity: &'a TokenIdentity,
    pub pin: &'a str,
}

impl PrivateOps for CardKey<'_> {
    fn sign(&self, data: &[u8]) -> Result<Vec<u8>> {
        let key = key_of(self.identity)?;
        with_card(self.identity, self.pin, |card| sign_on(card, &key, data))
    }
    fn rsa_decrypt(&self, encrypted: &[u8], oaep: Option<Hash>) -> Result<Vec<u8>> {
        let key = key_of(self.identity)?;
        with_card(self.identity, self.pin, |card| {
            rsa_decrypt_on(card, &key, encrypted, oaep)
        })
    }
    fn ecdh(&self, point: &[u8]) -> Result<Vec<u8>> {
        let key = key_of(self.identity)?;
        with_card(self.identity, self.pin, |card| ecdh_on(card, &key, point))
    }
}

#[cfg(test)]
#[path = "piv_tests.rs"]
mod tests;
