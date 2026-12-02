//! The formats of Pinal's zero-access storage (`za.js`, as Picacho Server's
//! `src/za.rs` writes them), on this device: HPKE base mode with
//! DHKEM(X25519, HKDF-SHA256), HKDF-SHA256 and AES-256-GCM (RFC 9180),
//! `wrap`, chunked files (`PZA1`), sealed messages (`PZM1`) and sealed
//! calendar objects and cards (`PZD1`). The known-answer tests at the end
//! open what the server sealed (`tests/fixtures/za-vectors.json`, made with
//! its own functions), so the two can't drift apart.
//!
//! Every length read from the network is checked before it is used, and
//! keys and opened content keys are zeroized when dropped.
use aes_gcm::{
    Aes256Gcm, KeyInit, Nonce,
    aead::{Aead, Payload},
};
use anyhow::{Context, Result, anyhow, ensure};
use base64::Engine as _;
use hpke::{
    Deserializable, Kem as _, OpModeR, OpModeS, Serializable, aead::AesGcm256, kdf::HkdfSha256,
    kem::X25519HkdfSha256,
};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use zeroize::Zeroizing;

type Kem = X25519HkdfSha256;
type PrivateKey = <Kem as hpke::Kem>::PrivateKey;
type PublicKey = <Kem as hpke::Kem>::PublicKey;
type EncappedKey = <Kem as hpke::Kem>::EncappedKey;

/// Plaintext bytes per chunk of an encrypted file.
const CHUNK: usize = 64 * 1024;
/// AES-GCM's tag.
const TAG: usize = 16;
/// "PZA1" | 01 | nonce prefix (7) | chunk size (u32).
const HEADER: usize = 16;
/// The largest chunk size a file may say it has (za.js allows 16 MiB).
const MOST_CHUNK: usize = 16 << 20;
/// An X25519 public key and the HPKE encapsulation (32 bytes each).
const KEY: usize = 32;
/// The most bytes a sealed content key may take in a header: HPKE's
/// encapsulated key, the 32-byte content key and its tag, with room.
const MOST_EK: usize = 1024;

/// Magic of a sealed message as stored (Picacho Server's `PZM1`).
const MESSAGE_MAGIC: &[u8; 4] = b"PZM1";
/// Magic of a sealed calendar object, card or file (`PZD1`).
const DAV_MAGIC: &[u8; 4] = b"PZD1";
/// Magic of an encrypted file (`PZA1`).
const FILE_MAGIC: &[u8; 4] = b"PZA1";

/// HPKE `info` of a sealed content key.
pub const CONTENT_KEY_INFO: &str = "pinal-za/v1 content-key";
/// HKDF `info` of the key a message's index is wrapped with.
pub const META_INFO: &str = "pinal-za/v1 meta";
/// The encrypted file part a message's source is.
pub const MESSAGE_PART: &str = "original";
/// The encrypted file part a calendar object or card is.
pub const DAV_PART: &str = "dav";

pub fn b64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
}
/// Base64url, padded or not (za.js writes it without).
pub fn unb64(s: &str) -> Result<Vec<u8>> {
    Ok(base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(s.trim_end_matches('='))?)
}
fn array32(b: &[u8]) -> Result<[u8; 32]> {
    b.try_into().ok().context("expected 32 bytes")
}

/// HKDF-SHA256 with no salt, 32 bytes out.
pub fn hkdf(ikm: &[u8], info: &str) -> Zeroizing<[u8; 32]> {
    let mut out = Zeroizing::new([0u8; 32]);
    hkdf::Hkdf::<Sha256>::new(None, ikm)
        .expand(info.as_bytes(), out.as_mut())
        .expect("32 bytes is a valid HKDF-SHA256 length");
    out
}

fn random<const N: usize>() -> [u8; N] {
    rand::random::<[u8; N]>()
}

fn gcm_seal(key: &[u8; 32], nonce: &[u8; 12], plaintext: &[u8], aad: &[u8]) -> Vec<u8> {
    Aes256Gcm::new_from_slice(key)
        .expect("32-byte key")
        .encrypt(
            &Nonce::try_from(&nonce[..]).expect("12 bytes"),
            Payload {
                msg: plaintext,
                aad,
            },
        )
        .expect("AES-GCM seals any length this side of 64 GiB")
}
fn gcm_open(key: &[u8; 32], nonce: &[u8], ciphertext: &[u8], aad: &[u8]) -> Result<Vec<u8>> {
    let nonce = Nonce::try_from(nonce).map_err(|_| anyhow!("bad nonce"))?;
    Aes256Gcm::new_from_slice(key)
        .expect("32-byte key")
        .decrypt(
            &nonce,
            Payload {
                msg: ciphertext,
                aad,
            },
        )
        .map_err(|_| anyhow!(Unopenable))
}

/// What can't be opened with the keys this device has: tampered with, or
/// sealed to other keys.
#[derive(Debug)]
pub struct Unopenable;
impl std::fmt::Display for Unopenable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(t!("zero-access-cant-be-opened"))
    }
}
impl std::error::Error for Unopenable {}

/// `wrap` from za.js: 01 | nonce (12) | AES-256-GCM(key, secret, aad).
pub fn wrap(key: &[u8; 32], secret: &[u8], aad: &str) -> Vec<u8> {
    let nonce = random::<12>();
    let mut out = Vec::with_capacity(13 + secret.len() + TAG);
    out.push(1u8);
    out.extend_from_slice(&nonce);
    out.extend(gcm_seal(key, &nonce, secret, aad.as_bytes()));
    out
}
pub fn unwrap(key: &[u8; 32], wrapped: &[u8], aad: &str) -> Result<Zeroizing<Vec<u8>>> {
    ensure!(wrapped.len() >= 13 + TAG && wrapped[0] == 1, Unopenable);
    Ok(Zeroizing::new(gcm_open(
        key,
        &wrapped[1..13],
        &wrapped[13..],
        aad.as_bytes(),
    )?))
}

/// HPKE single-shot seal to `public` (base mode): encapsulated key, then
/// ciphertext.
pub fn seal(public: &[u8; 32], plaintext: &[u8], info: &str, aad: &str) -> Result<Vec<u8>> {
    let pk = PublicKey::from_bytes(public).map_err(|_| anyhow!("bad public key"))?;
    let mut rng = rand08::rngs::OsRng;
    let (enc, ct) = hpke::single_shot_seal::<AesGcm256, HkdfSha256, Kem, _>(
        &OpModeS::Base,
        &pk,
        info.as_bytes(),
        plaintext,
        aad.as_bytes(),
        &mut rng,
    )
    .map_err(|_| anyhow!("HPKE seal failed"))?;
    let mut out = enc.to_bytes().to_vec();
    out.extend(ct);
    Ok(out)
}
/// Opens what `seal` sealed to the public half of `private`.
pub fn open(
    private: &[u8; 32],
    sealed: &[u8],
    info: &str,
    aad: &str,
) -> Result<Zeroizing<Vec<u8>>> {
    ensure!(sealed.len() >= KEY + TAG, Unopenable);
    let sk = PrivateKey::from_bytes(private).map_err(|_| anyhow!("bad private key"))?;
    let enc = EncappedKey::from_bytes(&sealed[..KEY]).map_err(|_| anyhow!(Unopenable))?;
    hpke::single_shot_open::<AesGcm256, HkdfSha256, Kem>(
        &OpModeR::Base,
        &sk,
        &enc,
        info.as_bytes(),
        &sealed[KEY..],
        aad.as_bytes(),
    )
    .map(Zeroizing::new)
    .map_err(|_| anyhow!(Unopenable))
}

/// A fresh X25519 keypair: (private, public).
pub fn keypair() -> (Zeroizing<[u8; 32]>, [u8; 32]) {
    let (sk, pk) = Kem::gen_keypair(&mut rand08::rngs::OsRng);
    let private = Zeroizing::new(array32(&sk.to_bytes()).expect("32-byte X25519 key"));
    let public = array32(&pk.to_bytes()).expect("32-byte X25519 key");
    (private, public)
}
/// The public half of an X25519 private key.
pub fn public_of(private: &[u8; 32]) -> Result<[u8; 32]> {
    let sk = PrivateKey::from_bytes(private).map_err(|_| anyhow!("bad private key"))?;
    array32(&Kem::sk_to_pk(&sk).to_bytes())
}

fn file_nonce(prefix: &[u8], index: usize, last: bool) -> Result<[u8; 12]> {
    let mut n = [0u8; 12];
    n[..7].copy_from_slice(prefix);
    let index = u32::try_from(index).context("file too large")?;
    n[7..11].copy_from_slice(&index.to_be_bytes());
    n[11] = u8::from(last);
    Ok(n)
}

/// za.js `encryptFile`: "PZA1" | 01 | prefix (7) | chunk (u32), then each
/// 64 KiB chunk sealed with the header as AAD, the last one marked in its
/// nonce (so a file cut short at a chunk boundary doesn't open).
pub fn encrypt_file(content_key: &[u8; 32], part: &str, plaintext: &[u8]) -> Vec<u8> {
    let key = hkdf(content_key, &format!("pinal-za/v1 file:{part}"));
    let prefix = random::<7>();
    let mut header = [0u8; HEADER];
    header[..4].copy_from_slice(FILE_MAGIC);
    header[4] = 1;
    header[5..12].copy_from_slice(&prefix);
    header[12..].copy_from_slice(&(CHUNK as u32).to_be_bytes());
    let count = plaintext.len().div_ceil(CHUNK).max(1);
    let mut out = Vec::with_capacity(HEADER + plaintext.len() + count * TAG);
    out.extend_from_slice(&header);
    for i in 0..count {
        let piece =
            &plaintext[(i * CHUNK).min(plaintext.len())..((i + 1) * CHUNK).min(plaintext.len())];
        let nonce = file_nonce(&prefix, i, i + 1 == count).expect("chunk index within u32");
        out.extend(gcm_seal(&key, &nonce, piece, &header));
    }
    out
}

/// Opens an encrypted file. Its plaintext is never larger than its
/// ciphertext, so what it allocates is bounded by what was downloaded.
pub fn decrypt_file(content_key: &[u8; 32], part: &str, data: &[u8]) -> Result<Vec<u8>> {
    ensure!(
        data.len() >= HEADER + TAG && &data[..4] == FILE_MAGIC && data[4] == 1,
        t!("zero-access-not-an-encrypted-file")
    );
    let header = &data[..HEADER];
    let chunk = u32::from_be_bytes(data[12..16].try_into()?) as usize;
    ensure!(
        (1024..=MOST_CHUNK).contains(&chunk),
        t!("zero-access-not-an-encrypted-file")
    );
    let key = hkdf(content_key, &format!("pinal-za/v1 file:{part}"));
    let body = &data[HEADER..];
    let count = body.len().div_ceil(chunk + TAG).max(1);
    let mut out = Vec::with_capacity(body.len().saturating_sub(count * TAG));
    for (i, sealed) in body.chunks(chunk + TAG).enumerate() {
        ensure!(sealed.len() >= TAG, Unopenable);
        let nonce = file_nonce(&data[5..12], i, i + 1 == count)?;
        out.extend(gcm_open(&key, &nonce, sealed, header)?);
    }
    Ok(out)
}

/// The first chunks of an encrypted file, opened: every whole chunk in
/// `data`, a prefix of the file. Each chunk is authenticated, so what this
/// gives is the file's own first bytes; a chunk cut short is left out, and
/// none is taken for the last (the rest of the file may follow).
pub fn decrypt_file_prefix(content_key: &[u8; 32], part: &str, data: &[u8]) -> Result<Vec<u8>> {
    ensure!(
        data.len() >= HEADER && &data[..4] == FILE_MAGIC && data[4] == 1,
        t!("zero-access-not-an-encrypted-file")
    );
    let header = &data[..HEADER];
    let chunk = u32::from_be_bytes(data[12..16].try_into()?) as usize;
    ensure!(
        (1024..=MOST_CHUNK).contains(&chunk),
        t!("zero-access-not-an-encrypted-file")
    );
    let key = hkdf(content_key, &format!("pinal-za/v1 file:{part}"));
    let mut out = Vec::new();
    for (i, sealed) in data[HEADER..].chunks_exact(chunk + TAG).enumerate() {
        out.extend(gcm_open(
            &key,
            &file_nonce(&data[5..12], i, false)?,
            sealed,
            header,
        )?);
    }
    Ok(out)
}

/// Where a plaintext offset of an encrypted file ends up: the ciphertext
/// bytes (header included) that hold its first `plain` bytes, by chunk.
pub fn file_bytes_for(plain: usize) -> usize {
    HEADER + plain.div_ceil(CHUNK) * (CHUNK + TAG)
}

/// The mail service's private keys, by version: what a key grant gave
/// this device. Zeroized when dropped; never printed.
#[derive(Clone, Default)]
pub struct KeyRing {
    keys: BTreeMap<u64, Zeroizing<[u8; 32]>>,
}
impl std::fmt::Debug for KeyRing {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("KeyRing")
            .field("versions", &self.keys.keys().collect::<Vec<_>>())
            .finish()
    }
}

/// A version the device has no key for: sealed after a rotation it hasn't
/// been granted (sign in again for a fresh grant).
#[derive(Debug)]
pub struct UnknownVersion(pub u64);
impl std::fmt::Display for UnknownVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&t!("zero-access-unknown-key-version", version = self.0))
    }
}
impl std::error::Error for UnknownVersion {}

impl KeyRing {
    pub fn insert(&mut self, version: u64, private: Zeroizing<[u8; 32]>) {
        self.keys.insert(version, private);
    }
    pub fn is_empty(&self) -> bool {
        self.keys.is_empty()
    }
    /// Takes `other`'s keys in, over any of the same versions.
    pub fn merge(&mut self, other: &KeyRing) {
        for (v, k) in &other.keys {
            self.keys.insert(*v, k.clone());
        }
    }
    /// Forgets the keys of `versions`.
    pub fn forget(&mut self, versions: &[u64]) {
        self.keys.retain(|v, _| !versions.contains(v));
    }
    pub fn versions(&self) -> impl Iterator<Item = u64> + '_ {
        self.keys.keys().copied()
    }
    pub fn private(&self, version: u64) -> Result<&[u8; 32]> {
        self.keys
            .get(&version)
            .map(|k| &**k)
            .ok_or_else(|| anyhow!(UnknownVersion(version)))
    }
    pub fn public(&self, version: u64) -> Result<[u8; 32]> {
        public_of(self.private(version)?)
    }
    /// As kept in the keychain: `{"<version>": "<private key, base64url>"}`.
    pub fn to_json(&self) -> Zeroizing<String> {
        let map: BTreeMap<String, String> = self
            .keys
            .iter()
            .map(|(v, k)| (v.to_string(), b64(&k[..])))
            .collect();
        Zeroizing::new(serde_json::to_string(&map).expect("a map of strings serializes"))
    }
    pub fn from_json(text: &str) -> Result<Self> {
        let map: BTreeMap<String, Zeroizing<String>> = serde_json::from_str(text)?;
        let mut ring = Self::default();
        for (v, k) in map {
            let raw = Zeroizing::new(unb64(&k)?);
            ring.insert(v.parse()?, Zeroizing::new(array32(&raw)?));
        }
        Ok(ring)
    }
    /// The content key sealed (`ek`) to `version` and bound to `aad`.
    pub fn content_key(&self, version: u64, ek: &[u8], aad: &str) -> Result<Zeroizing<[u8; 32]>> {
        let opened = open(self.private(version)?, ek, CONTENT_KEY_INFO, aad)?;
        Ok(Zeroizing::new(array32(&opened)?))
    }
}

/// The AAD binding a message's content key to its stored blob.
pub fn item_aad(account: i64, blob_id: &str) -> String {
    format!("item:z/{account}/{blob_id}")
}
/// The AAD binding a message's index to its stored blob.
pub fn meta_aad(account: i64, blob_id: &str) -> String {
    format!("meta:z/{account}/{blob_id}")
}

/// A sealed message's parts, as `POST /v1/mail/za/messages` takes them.
pub struct SealedMessage {
    /// The content key sealed to the service key.
    pub ek: Vec<u8>,
    /// The index (`index::Index` as JSON), wrapped with the content key.
    pub idx: Vec<u8>,
    /// The source as an encrypted file (`PZA1`).
    pub file: Vec<u8>,
}

/// Seals a message for blob `blob_id` of server account `account`: a
/// fresh content key encrypts the source and its index, and is sealed to
/// the service's `public` key.
pub fn seal_message(
    public: &[u8; 32],
    account: i64,
    blob_id: &str,
    raw: &[u8],
    index_json: &[u8],
) -> Result<SealedMessage> {
    let content_key = Zeroizing::new(random::<32>());
    let ek = seal(
        public,
        content_key.as_ref(),
        CONTENT_KEY_INFO,
        &item_aad(account, blob_id),
    )?;
    let idx = wrap(
        &hkdf(content_key.as_ref(), META_INFO),
        index_json,
        &meta_aad(account, blob_id),
    );
    let file = encrypt_file(&content_key, MESSAGE_PART, raw);
    Ok(SealedMessage { ek, idx, file })
}

/// A listed message's index, opened: its JSON.
pub fn open_index(
    ring: &KeyRing,
    account: i64,
    blob_id: &str,
    version: u64,
    ek: &[u8],
    idx: &[u8],
) -> Result<Zeroizing<Vec<u8>>> {
    let content_key = ring.content_key(version, ek, &item_aad(account, blob_id))?;
    unwrap(
        &hkdf(content_key.as_ref(), META_INFO),
        idx,
        &meta_aad(account, blob_id),
    )
}

/// The version and sealed content key in a stored message's header.
pub fn message_header(data: &[u8]) -> Result<(u64, &[u8], &[u8])> {
    ensure!(
        data.len() > 10 && &data[..4] == MESSAGE_MAGIC,
        t!("zero-access-not-a-sealed-message")
    );
    let version = u64::from(u32::from_be_bytes(data[4..8].try_into()?));
    let ek_len = usize::from(u16::from_be_bytes(data[8..10].try_into()?));
    ensure!(
        ek_len <= MOST_EK && data.len() > 10 + ek_len,
        t!("zero-access-not-a-sealed-message")
    );
    Ok((version, &data[10..10 + ek_len], &data[10 + ek_len..]))
}

/// A stored message (`PZM1`, as `GET …/messages/{id}/blob` sends it),
/// opened: its source.
pub fn open_message(ring: &KeyRing, account: i64, blob_id: &str, data: &[u8]) -> Result<Vec<u8>> {
    let (version, ek, file) = message_header(data)?;
    let content_key = ring.content_key(version, ek, &item_aad(account, blob_id))?;
    decrypt_file(&content_key, MESSAGE_PART, file)
}

/// The first bytes of a stored message's source, from a prefix of it
/// (`PZM1` header, sealed key and the first chunks of its file).
pub fn open_message_prefix(
    ring: &KeyRing,
    account: i64,
    blob_id: &str,
    data: &[u8],
) -> Result<Vec<u8>> {
    let (version, ek, file) = message_header(data)?;
    let content_key = ring.content_key(version, ek, &item_aad(account, blob_id))?;
    decrypt_file_prefix(&content_key, MESSAGE_PART, file)
}

/// The content key of a stored message, sealed again to `public` (key
/// rotation): the new `ek`, the file untouched.
pub fn reseal_key(
    ring: &KeyRing,
    version: u64,
    ek: &[u8],
    account: i64,
    blob_id: &str,
    public: &[u8; 32],
) -> Result<Vec<u8>> {
    let aad = item_aad(account, blob_id);
    let content_key = ring.content_key(version, ek, &aad)?;
    seal(public, content_key.as_ref(), CONTENT_KEY_INFO, &aad)
}

/// Seals a calendar object or card as Picacho Server does (`seal_dav`):
/// "PZD1" | version (u32) | id (16) | ek length (u16) | ek | PZA1 file,
/// the content key bound to the object's random id.
pub fn seal_dav(public: &[u8; 32], version: u64, plaintext: &[u8]) -> Result<Vec<u8>> {
    let version = u32::try_from(version).context("key version out of range")?;
    let id = random::<16>();
    let content_key = Zeroizing::new(random::<32>());
    let ek = seal(
        public,
        content_key.as_ref(),
        CONTENT_KEY_INFO,
        &format!("item:dav:{}", hex(&id)),
    )?;
    let mut out = Vec::with_capacity(plaintext.len() + 160);
    out.extend_from_slice(DAV_MAGIC);
    out.extend_from_slice(&version.to_be_bytes());
    out.extend_from_slice(&id);
    out.extend_from_slice(&(ek.len() as u16).to_be_bytes());
    out.extend_from_slice(&ek);
    out.extend(encrypt_file(&content_key, DAV_PART, plaintext));
    Ok(out)
}

/// Whether `data` is a sealed calendar object or card.
pub fn is_sealed_dav(data: &[u8]) -> bool {
    data.len() > 26 && &data[..4] == DAV_MAGIC
}

/// The key version a sealed calendar object or card is sealed to.
pub fn dav_version(data: &[u8]) -> Result<u64> {
    ensure!(is_sealed_dav(data), t!("zero-access-not-a-sealed-object"));
    Ok(u64::from(u32::from_be_bytes(data[4..8].try_into()?)))
}

/// Opens a sealed calendar object or card.
pub fn open_dav(ring: &KeyRing, data: &[u8]) -> Result<Vec<u8>> {
    let version = dav_version(data)?;
    let id = &data[8..24];
    let ek_len = usize::from(u16::from_be_bytes(data[24..26].try_into()?));
    ensure!(
        ek_len <= MOST_EK && data.len() > 26 + ek_len,
        t!("zero-access-not-a-sealed-object")
    );
    let content_key = ring.content_key(
        version,
        &data[26..26 + ek_len],
        &format!("item:dav:{}", hex(id)),
    )?;
    decrypt_file(&content_key, DAV_PART, &data[26 + ek_len..])
}

pub fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    bytes
        .iter()
        .fold(String::with_capacity(bytes.len() * 2), |mut s, b| {
            let _ = write!(s, "{b:02x}");
            s
        })
}

/// A keyed hash, as the server keeps Message-IDs and calendar UIDs of a
/// zero-access account: `z:` and 40 hex digits of SHA-256("<label>:<account>:<value>").
fn keyed_hash(label: &str, account: i64, value: &str) -> String {
    if value.is_empty() {
        return String::new();
    }
    let digest = Sha256::digest(format!("pinal-za/v1 {label}:{account}:{value}"));
    format!("z:{}", &hex(&digest)[..40])
}
/// A Message-ID as the server keeps it (threading).
pub fn hash_msgid(account: i64, msgid: &str) -> String {
    keyed_hash("msgid", account, msgid)
}
/// A calendar object's or card's UID as the server keeps it.
pub fn hash_uid(account: i64, uid: &str) -> String {
    keyed_hash("dav-uid", account, uid)
}

/// 32 random lowercase hex digits: the name of a blob an app stores.
pub fn blob_id() -> String {
    hex(&random::<16>())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vectors() -> serde_json::Value {
        serde_json::from_str(include_str!("../../../tests/fixtures/za-vectors.json")).unwrap()
    }
    fn ring(v: &serde_json::Value, version: u64) -> KeyRing {
        let mut ring = KeyRing::default();
        let private = unb64(v["private"].as_str().unwrap()).unwrap();
        ring.insert(version, Zeroizing::new(array32(&private).unwrap()));
        ring
    }

    #[test]
    fn opens_what_picacho_server_sealed() {
        let v = vectors();
        let ring = ring(&v, 3);
        assert_eq!(b64(&ring.public(3).unwrap()), v["public"].as_str().unwrap());
        // The row: za1:<account>:<version>:<ek>:<idx>.
        let row = v["row"].as_str().unwrap();
        let parts: Vec<&str> = row.strip_prefix("za1:").unwrap().splitn(4, ':').collect();
        let (account, version): (i64, u64) = (parts[0].parse().unwrap(), parts[1].parse().unwrap());
        let blob_key = v["blobKey"].as_str().unwrap();
        let blob_id = blob_key.rsplit('/').next().unwrap();
        let index = open_index(
            &ring,
            account,
            blob_id,
            version,
            &unb64(parts[2]).unwrap(),
            &unb64(parts[3]).unwrap(),
        )
        .unwrap();
        let index: serde_json::Value = serde_json::from_slice(&index).unwrap();
        assert_eq!(index, v["summary"]);
        let source = open_message(
            &ring,
            account,
            blob_id,
            &unb64(v["blob"].as_str().unwrap()).unwrap(),
        )
        .unwrap();
        assert!(source.starts_with(b"From: Amy <amy@example.test>"));
        // Bound to its blob: another name doesn't open it.
        assert!(
            open_message(
                &ring,
                account,
                "00",
                &unb64(v["blob"].as_str().unwrap()).unwrap()
            )
            .is_err()
        );
        assert!(
            open_message(
                &ring,
                account + 1,
                blob_id,
                &unb64(v["blob"].as_str().unwrap()).unwrap()
            )
            .is_err()
        );
        // A card the server sealed.
        let card = open_dav(&ring, &unb64(v["dav"].as_str().unwrap()).unwrap()).unwrap();
        assert!(card.starts_with(b"BEGIN:VCARD"));
        // Hashes and the lower layers.
        assert_eq!(hash_msgid(42, ""), "");
        assert_eq!(hash_uid(42, "c1"), v["uidHash"].as_str().unwrap());
        let ck = array32(&unb64(v["contentKey"].as_str().unwrap()).unwrap()).unwrap();
        assert_eq!(b64(&hkdf(&ck, META_INFO)[..]), v["hkdf"].as_str().unwrap());
        assert_eq!(
            &unwrap(
                &ck,
                &unb64(v["wrapped"].as_str().unwrap()).unwrap(),
                "aad:x"
            )
            .unwrap()[..],
            b"secret"
        );
        let file = decrypt_file(
            &ck,
            MESSAGE_PART,
            &unb64(v["file"].as_str().unwrap()).unwrap(),
        )
        .unwrap();
        assert_eq!(file, vec![0xab; 65_600], "two chunks, the last one short");
    }

    #[test]
    fn hash_msgid_matches_the_server_for_a_raw_id() {
        // The server hashes the Message-ID as `summarize` reads it.
        let v = vectors();
        let msgid = v["summary"]["msgid"].as_str().unwrap();
        assert!(!msgid.is_empty());
        assert_eq!(hash_msgid(42, msgid), v["msgid"].as_str().unwrap());
    }

    #[test]
    fn sealed_here_opens_here_and_nowhere_else() {
        let (private, public) = keypair();
        let mut ring = KeyRing::default();
        ring.insert(2, private);
        let raw = b"Subject: hi\r\n\r\nbody".repeat(10_000);
        let id = blob_id();
        assert_eq!(id.len(), 32);
        let s = seal_message(&public, 7, &id, &raw, br#"{"subject":"hi"}"#).unwrap();
        assert_eq!(
            &open_index(&ring, 7, &id, 2, &s.ek, &s.idx).unwrap()[..],
            br#"{"subject":"hi"}"#
        );
        // As the server stores it: PZM1 | version | ek length | ek | file.
        let mut stored = b"PZM1".to_vec();
        stored.extend(2u32.to_be_bytes());
        stored.extend((s.ek.len() as u16).to_be_bytes());
        stored.extend(&s.ek);
        stored.extend(&s.file);
        assert_eq!(open_message(&ring, 7, &id, &stored).unwrap(), raw);
        // Another version, or no such version, doesn't open.
        assert!(
            open_index(&ring, 7, &id, 3, &s.ek, &s.idx)
                .unwrap_err()
                .downcast_ref::<UnknownVersion>()
                .is_some()
        );
        // Resealed to a new key, it opens with that one only.
        let (private2, public2) = keypair();
        let ek2 = reseal_key(&ring, 2, &s.ek, 7, &id, &public2).unwrap();
        ring.insert(3, private2);
        assert!(open_index(&ring, 7, &id, 3, &ek2, &s.idx).is_ok());
        // Calendar objects.
        let sealed = seal_dav(&public, 2, b"BEGIN:VCALENDAR").unwrap();
        assert!(is_sealed_dav(&sealed));
        assert_eq!(dav_version(&sealed).unwrap(), 2);
        assert_eq!(open_dav(&ring, &sealed).unwrap(), b"BEGIN:VCALENDAR");
        // Keys survive the keychain.
        let back = KeyRing::from_json(&ring.to_json()).unwrap();
        assert_eq!(back.versions().collect::<Vec<_>>(), vec![2, 3]);
        assert_eq!(back.public(2).unwrap(), public);
        assert!(!format!("{back:?}").contains(&b64(back.private(2).unwrap())));
    }

    #[test]
    fn a_files_first_chunks_open_alone() {
        let ck = [4u8; 32];
        let plain: Vec<u8> = (0..CHUNK * 3 + 100).map(|i| (i % 251) as u8).collect();
        let file = encrypt_file(&ck, "x", &plain);
        // Two whole chunks and part of the third: the two.
        let prefix = &file[..file_bytes_for(CHUNK * 2) + 50];
        assert_eq!(
            decrypt_file_prefix(&ck, "x", prefix).unwrap(),
            &plain[..CHUNK * 2]
        );
        assert_eq!(file_bytes_for(1), HEADER + CHUNK + TAG);
        // A short last chunk is left out; a whole last one doesn't open as
        // one that isn't last (the whole file opens with `decrypt_file`).
        assert_eq!(
            decrypt_file_prefix(&ck, "x", &file).unwrap().len(),
            CHUNK * 3
        );
        let even = encrypt_file(&ck, "x", &plain[..CHUNK * 2]);
        assert!(decrypt_file_prefix(&ck, "x", &even).is_err());
        // Tampered with: refused.
        let mut bad = prefix.to_vec();
        bad[HEADER + 3] ^= 1;
        assert!(decrypt_file_prefix(&ck, "x", &bad).is_err());
    }

    #[test]
    fn hostile_input_is_refused_not_trusted() {
        let (private, public) = keypair();
        let mut ring = KeyRing::default();
        ring.insert(1, private);
        // Truncated and oversized headers.
        assert!(message_header(b"PZM1").is_err());
        let mut long = b"PZM1\0\0\0\x01\xff\xff".to_vec();
        long.extend([0u8; 64]);
        assert!(message_header(&long).is_err());
        assert!(open_dav(&ring, b"PZD1\0\0\0\x01xxxxxxxxxxxxxxxx\xff\xffzz").is_err());
        // Chunk sizes outside what za.js writes.
        let ck = [9u8; 32];
        let mut file = encrypt_file(&ck, "x", b"hello");
        file[12..16].copy_from_slice(&(u32::MAX).to_be_bytes());
        assert!(decrypt_file(&ck, "x", &file).is_err());
        // A file cut at a chunk boundary: its new last chunk isn't marked last.
        let big = encrypt_file(&ck, "x", &[1u8; CHUNK * 2]);
        assert!(decrypt_file(&ck, "x", &big[..HEADER + CHUNK + TAG]).is_err());
        assert_eq!(decrypt_file(&ck, "x", &big).unwrap().len(), CHUNK * 2);
        // A flipped bit anywhere.
        let mut s = seal(&public, b"k", "i", "a").unwrap();
        let last = s.len() - 1;
        s[last] ^= 1;
        assert!(open(ring.private(1).unwrap(), &s, "i", "a").is_err());
        assert!(unwrap(&ck, &[1, 2, 3], "a").is_err());
        assert!(KeyRing::from_json(r#"{"1":"short"}"#).is_err());
    }
}
