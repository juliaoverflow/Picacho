//! The formats of Pinal's zero-access storage (`za.js`, as Picacho Server's
//! `src/za.rs` writes them), on this device: HPKE base mode with
//! DHKEM(X25519, HKDF-SHA256), HKDF-SHA256 and AES-256-GCM (RFC 9180),
//! `wrap`, chunked files (`PZA1`), sealed messages (`PZM1`, or `PZM2` for a
//! folder key) and sealed calendar objects and cards (`PZD1`, `PZD2`), and
//! folder key records (ZERO-ACCESS.md §3: a key per mailbox `m<id>` or
//! collection `c<id>`, its private half sealed to the service key, with a
//! MAC). The known-answer tests at the end open what the server sealed
//! (`tests/fixtures/za-vectors.json` and `za-folder-vectors.json`, made with
//! its own functions), so the two can't drift apart.
//!
//! Every length read from the network is checked before it is used, and
//! keys and opened content keys are zeroized when dropped.
use aes_gcm::{
    Aes256Gcm, KeyInit, Nonce,
    aead::{Aead, AeadInOut, Payload},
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
/// Magic of a message sealed to a folder key: "PZM2" | version (u32) |
/// folder length (u8) | folder | ek length (u16) | ek | PZA1 file.
const MESSAGE_MAGIC_FOLDER: &[u8; 4] = b"PZM2";
/// Magic of a sealed calendar object, card or file (`PZD1`).
const DAV_MAGIC: &[u8; 4] = b"PZD1";
/// Magic of one sealed to a collection's folder key: "PZD2" | version
/// (u32) | folder length (u8) | folder | id (16) | ek length (u16) | ek |
/// PZA1 file.
const DAV_MAGIC_FOLDER: &[u8; 4] = b"PZD2";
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
/// HPKE `info` of a folder record's sealed private key.
pub const FOLDER_INFO: &str = "pinal-za/v1 folder";
/// HKDF `info` of the key a folder record's MAC is made with.
pub const FOLDER_MAC_INFO: &str = "pinal-za/v1 folder-mac";
/// HPKE `info` of a folder key registration challenge.
pub const CHALLENGE_INFO: &str = "pinal-za/v1 folder-challenge";
/// The highest key version (versions are a u32 in headers).
pub const MOST_VERSION: u64 = u32::MAX as u64;

/// A folder name: 1 to 64 letters, digits, `-` and `_` (`m<id>` for a
/// mailbox, `c<id>` for a calendar or address book).
pub fn valid_folder(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// Which key a content key is sealed to: the mail service key (by
/// version), or a folder key (by folder and version).
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum KeyRef {
    Service(u64),
    Folder(String, u64),
}
impl KeyRef {
    pub fn version(&self) -> u64 {
        match self {
            KeyRef::Service(v) | KeyRef::Folder(_, v) => *v,
        }
    }
    pub fn folder(&self) -> Option<&str> {
        match self {
            KeyRef::Service(_) => None,
            KeyRef::Folder(f, _) => Some(f),
        }
    }
    /// From a listing's `fv` and `folder` (checked: a folder name, a
    /// version within u32).
    pub fn from_parts(fv: u64, folder: Option<&str>) -> Result<Self> {
        ensure!(fv <= MOST_VERSION, t!("zero-access-unexpected-answer"));
        match folder {
            None => Ok(KeyRef::Service(fv)),
            Some(f) if valid_folder(f) => Ok(KeyRef::Folder(f.to_owned(), fv)),
            Some(_) => Err(anyhow!(t!("zero-access-unexpected-answer"))),
        }
    }
}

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
    // The key expanded once, and each chunk sealed where it's written.
    let cipher = Aes256Gcm::new_from_slice(&key[..]).expect("32-byte key");
    for i in 0..count {
        let piece =
            &plaintext[(i * CHUNK).min(plaintext.len())..((i + 1) * CHUNK).min(plaintext.len())];
        let nonce = file_nonce(&prefix, i, i + 1 == count).expect("chunk index within u32");
        let at = out.len();
        out.extend_from_slice(piece);
        let tag = cipher
            .encrypt_inout_detached(
                &Nonce::try_from(&nonce[..]).expect("12 bytes"),
                &header,
                (&mut out[at..]).into(),
            )
            .expect("AES-GCM seals any length this side of 64 GiB");
        out.extend_from_slice(&tag);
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
    // The key expanded once, and each chunk opened where it's written.
    let cipher = Aes256Gcm::new_from_slice(&key[..]).expect("32-byte key");
    for (i, sealed) in body.chunks(chunk + TAG).enumerate() {
        ensure!(sealed.len() >= TAG, Unopenable);
        let nonce = file_nonce(&data[5..12], i, i + 1 == count)?;
        let (text, tag) = sealed.split_at(sealed.len() - TAG);
        let tag = aes_gcm::Tag::try_from(tag).map_err(|_| anyhow!(Unopenable))?;
        let at = out.len();
        out.extend_from_slice(text);
        cipher
            .decrypt_inout_detached(
                &Nonce::try_from(&nonce[..]).map_err(|_| anyhow!("bad nonce"))?,
                header,
                (&mut out[at..]).into(),
                &tag,
            )
            .map_err(|_| anyhow!(Unopenable))?;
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
/// this device; and the folder keys opened with them from their records
/// (in memory only: the records are the server's to keep). Zeroized when
/// dropped; never printed.
#[derive(Clone, Default)]
pub struct KeyRing {
    keys: BTreeMap<u64, Zeroizing<[u8; 32]>>,
    folders: BTreeMap<(String, u64), Zeroizing<[u8; 32]>>,
}
impl std::fmt::Debug for KeyRing {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("KeyRing")
            .field("versions", &self.keys.keys().collect::<Vec<_>>())
            .field("folders", &self.folders.keys().collect::<Vec<_>>())
            .finish()
    }
}

/// A folder key this device hasn't opened: its record isn't listed (yet),
/// or doesn't open with the service keys it has.
#[derive(Debug)]
pub struct UnknownFolderKey;
impl std::fmt::Display for UnknownFolderKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(t!("zero-access-cant-be-opened"))
    }
}
impl std::error::Error for UnknownFolderKey {}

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
        for (f, k) in &other.folders {
            self.folders.insert(f.clone(), k.clone());
        }
    }
    /// A folder key opened from its record.
    pub fn insert_folder(&mut self, folder: &str, version: u64, private: Zeroizing<[u8; 32]>) {
        self.folders.insert((folder.to_owned(), version), private);
    }
    /// Whether this ring holds the key `key` names.
    pub fn has(&self, key: &KeyRef) -> bool {
        self.private_for(key).is_ok()
    }
    /// The folder keys it holds: (folder, version).
    pub fn folder_keys(&self) -> impl Iterator<Item = (&str, u64)> + '_ {
        self.folders.keys().map(|(f, v)| (f.as_str(), *v))
    }
    /// The private key `key` names.
    pub fn private_for(&self, key: &KeyRef) -> Result<&[u8; 32]> {
        match key {
            KeyRef::Service(v) => self.private(*v),
            KeyRef::Folder(f, v) => self
                .folders
                .get(&(f.clone(), *v))
                .map(|k| &**k)
                .ok_or_else(|| anyhow!(UnknownFolderKey)),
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
    /// As kept in the keychain: `{"<version>": "<private key, base64url>"}`
    /// (the service keys only: folder keys are opened from their records).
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
    /// The content key sealed (`ek`) to `key` and bound to `aad`.
    pub fn content_key(&self, key: &KeyRef, ek: &[u8], aad: &str) -> Result<Zeroizing<[u8; 32]>> {
        let opened = open(self.private_for(key)?, ek, CONTENT_KEY_INFO, aad)?;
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
    /// The content key sealed to the key it was sealed to.
    pub ek: Vec<u8>,
    /// The index (`index::Index` as JSON), wrapped with the content key.
    pub idx: Vec<u8>,
    /// The source as an encrypted file (`PZA1`).
    pub file: Vec<u8>,
}

/// Seals a message for blob `blob_id` of server account `account`: a
/// fresh content key encrypts the source and its index, and is sealed to
/// `public` (the service key's, or a folder key's).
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
    key: &KeyRef,
    ek: &[u8],
    idx: &[u8],
) -> Result<Zeroizing<Vec<u8>>> {
    let content_key = ring.content_key(key, ek, &item_aad(account, blob_id))?;
    unwrap(
        &hkdf(content_key.as_ref(), META_INFO),
        idx,
        &meta_aad(account, blob_id),
    )
}

/// A stored message's header: the key it names, then where `ek` starts.
fn header_key(
    data: &[u8],
    service: &[u8; 4],
    folder: &[u8; 4],
    err: &'static str,
) -> Result<(KeyRef, usize)> {
    ensure!(data.len() > 8, err);
    let version = u64::from(u32::from_be_bytes(data[4..8].try_into()?));
    if &data[..4] == service {
        return Ok((KeyRef::Service(version), 8));
    }
    ensure!(&data[..4] == folder && data.len() > 9, err);
    let len = usize::from(data[8]);
    ensure!(data.len() > 9 + len, err);
    let name = std::str::from_utf8(&data[9..9 + len])
        .ok()
        .filter(|f| valid_folder(f))
        .context(err)?;
    Ok((KeyRef::Folder(name.to_owned(), version), 9 + len))
}

/// The key, sealed content key and file in a stored message's header
/// (`PZM1`, or `PZM2` naming a folder key).
pub fn message_header(data: &[u8]) -> Result<(KeyRef, &[u8], &[u8])> {
    let err = t!("zero-access-not-a-sealed-message");
    let (key, at) = header_key(data, MESSAGE_MAGIC, MESSAGE_MAGIC_FOLDER, err)?;
    ensure!(data.len() > at + 2, err);
    let ek_len = usize::from(u16::from_be_bytes(data[at..at + 2].try_into()?));
    ensure!(ek_len <= MOST_EK && data.len() > at + 2 + ek_len, err);
    Ok((
        key,
        &data[at + 2..at + 2 + ek_len],
        &data[at + 2 + ek_len..],
    ))
}

/// The bytes a message's header takes before its file: what a byte range
/// must add to reach its first chunks.
pub fn message_header_len(key: &KeyRef, ek_len: usize) -> usize {
    10 + ek_len + key.folder().map_or(0, |f| 1 + f.len())
}

/// A stored message (`PZM1`/`PZM2`, as `GET …/messages/{id}/blob` sends
/// it), opened: its source.
pub fn open_message(ring: &KeyRing, account: i64, blob_id: &str, data: &[u8]) -> Result<Vec<u8>> {
    let (key, ek, file) = message_header(data)?;
    let content_key = ring.content_key(&key, ek, &item_aad(account, blob_id))?;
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
    let (key, ek, file) = message_header(data)?;
    let content_key = ring.content_key(&key, ek, &item_aad(account, blob_id))?;
    decrypt_file_prefix(&content_key, MESSAGE_PART, file)
}

/// The content key of a stored message (sealed to `from`), sealed again
/// to `public` (a move, a key rotation): the new `ek`, the file untouched.
pub fn reseal_key(
    ring: &KeyRing,
    from: &KeyRef,
    ek: &[u8],
    account: i64,
    blob_id: &str,
    public: &[u8; 32],
) -> Result<Vec<u8>> {
    let aad = item_aad(account, blob_id);
    let content_key = ring.content_key(from, ek, &aad)?;
    seal(public, content_key.as_ref(), CONTENT_KEY_INFO, &aad)
}

/// Seals a calendar object or card as Picacho Server does (`seal_dav`) to
/// `public`, the key `key` names: "PZD1" | version (u32) | id (16) | ek
/// length (u16) | ek | PZA1 file for the service key, `PZD2` (the folder
/// after the version) for a folder key; the content key bound to the
/// object's random id.
pub fn seal_dav(public: &[u8; 32], key: &KeyRef, plaintext: &[u8]) -> Result<Vec<u8>> {
    let version = u32::try_from(key.version()).context("key version out of range")?;
    let id = random::<16>();
    let content_key = Zeroizing::new(random::<32>());
    let ek = seal(
        public,
        content_key.as_ref(),
        CONTENT_KEY_INFO,
        &format!("item:dav:{}", hex(&id)),
    )?;
    let mut out = Vec::with_capacity(plaintext.len() + 240);
    match key {
        KeyRef::Service(_) => out.extend_from_slice(DAV_MAGIC),
        KeyRef::Folder(..) => out.extend_from_slice(DAV_MAGIC_FOLDER),
    }
    out.extend_from_slice(&version.to_be_bytes());
    if let KeyRef::Folder(f, _) = key {
        ensure!(valid_folder(f), "bad folder name");
        out.push(f.len() as u8);
        out.extend_from_slice(f.as_bytes());
    }
    out.extend_from_slice(&id);
    out.extend_from_slice(&(ek.len() as u16).to_be_bytes());
    out.extend_from_slice(&ek);
    out.extend(encrypt_file(&content_key, DAV_PART, plaintext));
    Ok(out)
}

/// A sealed calendar object's or card's parts: its key, id, sealed
/// content key and file.
type DavParts<'a> = (KeyRef, &'a [u8], &'a [u8], &'a [u8]);

/// A sealed calendar object's or card's key, id, sealed content key and file.
fn split_dav(data: &[u8]) -> Result<DavParts<'_>> {
    let err = t!("zero-access-not-a-sealed-object");
    let (key, at) = header_key(data, DAV_MAGIC, DAV_MAGIC_FOLDER, err)?;
    ensure!(data.len() > at + 18, err);
    let id = &data[at..at + 16];
    let ek_len = usize::from(u16::from_be_bytes(data[at + 16..at + 18].try_into()?));
    ensure!(ek_len <= MOST_EK && data.len() > at + 18 + ek_len, err);
    Ok((
        key,
        id,
        &data[at + 18..at + 18 + ek_len],
        &data[at + 18 + ek_len..],
    ))
}

/// Whether `data` is a sealed calendar object or card (`PZD1`, `PZD2`).
#[cfg(test)]
pub fn is_sealed_dav(data: &[u8]) -> bool {
    split_dav(data).is_ok()
}

/// The key a sealed calendar object or card is sealed to.
pub fn dav_key(data: &[u8]) -> Result<KeyRef> {
    Ok(split_dav(data)?.0)
}

/// Opens a sealed calendar object or card.
pub fn open_dav(ring: &KeyRing, data: &[u8]) -> Result<Vec<u8>> {
    let (key, id, ek, file) = split_dav(data)?;
    let content_key = ring.content_key(&key, ek, &format!("item:dav:{}", hex(id)))?;
    decrypt_file(&content_key, DAV_PART, file)
}

// Folder keys (ZERO-ACCESS.md §3).

/// What opening a folder record with the service keys found.
pub enum RecordCheck {
    /// Its private key (sealed to service key `under`, its public half the
    /// record's `pub`). `verified`: its MAC is right too, so content may
    /// be sealed to it; one that isn't is only read with.
    Opened {
        private: Zeroizing<[u8; 32]>,
        under: u64,
        verified: bool,
    },
    /// Opened with a service key here, but not a key, or not `pub`'s: not
    /// made by the key's owner. Never used.
    Forged,
    /// Not sealed to a service key this device has.
    Unopened,
}

/// The AAD a folder record's private key is sealed with.
fn folder_aad(folder: &str, version: u64) -> String {
    format!("folder:mail:{folder}:{version}")
}

/// A folder record's MAC with service private key `service`: HMAC-SHA256,
/// keyed by HKDF(service, "pinal-za/v1 folder-mac"), over the canonical
/// JSON (za.js's) of the record without `mac`.
pub fn folder_mac(service: &[u8; 32], record: &serde_json::Value) -> Result<[u8; 32]> {
    use hmac::Mac as _;
    let mut body = record.as_object().context("a record is an object")?.clone();
    body.remove("mac");
    let text = crate::sync::za::grant::canonical(&serde_json::Value::Object(body))?;
    let key = hkdf(service, FOLDER_MAC_INFO);
    let mut mac = <hmac::Hmac<Sha256> as hmac::KeyInit>::new_from_slice(key.as_ref())
        .expect("HMAC takes any key length");
    mac.update(text.as_bytes());
    Ok(mac.finalize().into_bytes().into())
}

/// Opens folder record `folder`.`version` with the service keys in `ring`
/// (the newest first) and checks it.
pub fn check_record(
    ring: &KeyRing,
    folder: &str,
    version: u64,
    record: &serde_json::Value,
) -> RecordCheck {
    let field = |k: &str| {
        record
            .get(k)
            .and_then(|v| v.as_str())
            .and_then(|s| unb64(s).ok())
    };
    let names_itself = record.get("folder").and_then(|v| v.as_str()) == Some(folder)
        && record.get("version").and_then(serde_json::Value::as_u64) == Some(version)
        && record.get("service").and_then(|v| v.as_str()) == Some("mail");
    let (Some(public), Some(sealed)) =
        (field("pub").and_then(|p| array32(&p).ok()), field("sealed"))
    else {
        return RecordCheck::Unopened;
    };
    if !valid_folder(folder) || sealed.len() > 512 {
        return RecordCheck::Unopened;
    }
    let aad = folder_aad(folder, version);
    for under in ring.keys.keys().rev() {
        let service = &ring.keys[under];
        let Ok(opened) = open(service, &sealed, FOLDER_INFO, &aad) else {
            continue;
        };
        let Ok(private) = array32(&opened).map(Zeroizing::new) else {
            return RecordCheck::Forged;
        };
        if public_of(&private).ok() != Some(public) {
            return RecordCheck::Forged;
        }
        let verified = names_itself
            && folder_mac(service, record).is_ok_and(|want| {
                let given = field("mac").unwrap_or_default();
                given.len() == want.len()
                    && given.iter().zip(want).fold(0u8, |d, (a, b)| d | (a ^ b)) == 0
            });
        return RecordCheck::Opened {
            private,
            under: *under,
            verified,
        };
    }
    RecordCheck::Unopened
}

/// A new folder key for `folder`.`version`, and its record: the private
/// half sealed to the service key `service` (version `under` of `ring`),
/// the MAC made with it, `created` its time (seconds).
pub fn make_record(
    ring: &KeyRing,
    under: u64,
    folder: &str,
    version: u64,
    created: i64,
) -> Result<(serde_json::Value, Zeroizing<[u8; 32]>)> {
    ensure!(
        valid_folder(folder) && (1..=MOST_VERSION).contains(&version),
        "bad folder key name"
    );
    let service = ring.private(under)?;
    let (private, public) = keypair();
    let sealed = seal(
        &public_of(service)?,
        &private[..],
        FOLDER_INFO,
        &folder_aad(folder, version),
    )?;
    let mut record = serde_json::json!({
        "v": 1, "service": "mail", "folder": folder, "version": version,
        "pub": b64(&public), "sealed": b64(&sealed), "created": created,
    });
    record["mac"] = serde_json::json!(b64(&folder_mac(service, &record)?));
    Ok((record, private))
}

/// The AAD of a folder key registration challenge, as this device expects
/// it (never the server's word for it).
pub fn challenge_aad(account: i64, folder: &str, version: u64, under: u64, expires: i64) -> String {
    format!("folder-challenge:{account}:{folder}:{version}:{under}:{expires}")
}

/// The answer to a registration challenge (`ZA-Proof`): its nonce, opened
/// with the service key it was sealed to, after its expiry.
pub fn answer_challenge(
    service: &[u8; 32],
    sealed: &[u8],
    aad: &str,
    expires: i64,
) -> Result<String> {
    let nonce = open(service, sealed, CHALLENGE_INFO, aad)?;
    ensure!(nonce.len() == 32, Unopenable);
    Ok(format!("{expires}.{}", b64(&nonce)))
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
            &KeyRef::Service(version),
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
            &open_index(&ring, 7, &id, &KeyRef::Service(2), &s.ek, &s.idx).unwrap()[..],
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
            open_index(&ring, 7, &id, &KeyRef::Service(3), &s.ek, &s.idx)
                .unwrap_err()
                .downcast_ref::<UnknownVersion>()
                .is_some()
        );
        // Resealed to a new key, it opens with that one only.
        let (private2, public2) = keypair();
        let ek2 = reseal_key(&ring, &KeyRef::Service(2), &s.ek, 7, &id, &public2).unwrap();
        ring.insert(3, private2);
        assert!(open_index(&ring, 7, &id, &KeyRef::Service(3), &ek2, &s.idx).is_ok());
        // Calendar objects.
        let sealed = seal_dav(&public, &KeyRef::Service(2), b"BEGIN:VCALENDAR").unwrap();
        assert!(is_sealed_dav(&sealed));
        assert_eq!(dav_key(&sealed).unwrap(), KeyRef::Service(2));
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

    /// A keypair from a seed (fixtures only).
    fn seeded(seed: u8) -> (Zeroizing<[u8; 32]>, [u8; 32]) {
        let (sk, pk) = Kem::derive_keypair(&[seed; 32]);
        (
            Zeroizing::new(array32(&sk.to_bytes()).unwrap()),
            array32(&pk.to_bytes()).unwrap(),
        )
    }

    /// What Picacho Server sealed to folder keys, and a folder record and a
    /// challenge it made, opened here (`tests/fixtures/za-folder-vectors.json`,
    /// printed by the server's `za::za_tests::write_folder_vectors`).
    #[test]
    fn opens_what_picacho_server_sealed_to_folder_keys() {
        let v: serde_json::Value = serde_json::from_str(include_str!(
            "../../../tests/fixtures/za-folder-vectors.json"
        ))
        .unwrap();
        let mut ring = KeyRing::default();
        let service = array32(&unb64(v["private"].as_str().unwrap()).unwrap()).unwrap();
        ring.insert(3, Zeroizing::new(service));
        for (name, version) in [("m7", 2), ("c9", 1)] {
            let record = &v["records"][name];
            match check_record(&ring, name, version, record) {
                RecordCheck::Opened {
                    private,
                    under,
                    verified,
                } => {
                    assert!(verified && under == 3, "{name}");
                    ring.insert_folder(name, version, private);
                }
                _ => panic!("{name}'s record doesn't open"),
            }
        }
        // The row: za1:<account>:m7.2:<ek>:<idx>.
        let row = v["row"].as_str().unwrap();
        let parts: Vec<&str> = row
            .strip_prefix("za1:42:")
            .unwrap()
            .splitn(3, ':')
            .collect();
        assert_eq!(parts[0], "m7.2");
        let key = KeyRef::Folder("m7".into(), 2);
        let blob_id = v["blobKey"].as_str().unwrap().rsplit('/').next().unwrap();
        let index = open_index(
            &ring,
            42,
            blob_id,
            &key,
            &unb64(parts[1]).unwrap(),
            &unb64(parts[2]).unwrap(),
        )
        .unwrap();
        assert!(String::from_utf8_lossy(&index).contains("Folder sealed"));
        let blob = unb64(v["blob"].as_str().unwrap()).unwrap();
        assert_eq!(message_header(&blob).unwrap().0, key);
        let source = open_message(&ring, 42, blob_id, &blob).unwrap();
        assert!(String::from_utf8_lossy(&source).contains("Subject: Folder sealed"));
        // The service key alone doesn't open it.
        let mut service_only = KeyRing::default();
        service_only.insert(3, Zeroizing::new(service));
        assert!(
            open_message(&service_only, 42, blob_id, &blob)
                .unwrap_err()
                .downcast_ref::<UnknownFolderKey>()
                .is_some()
        );
        // A calendar object sealed to c9's key.
        let dav = unb64(v["dav"].as_str().unwrap()).unwrap();
        assert_eq!(dav_key(&dav).unwrap(), KeyRef::Folder("c9".into(), 1));
        assert!(
            String::from_utf8_lossy(&open_dav(&ring, &dav).unwrap())
                .contains("SUMMARY:Folder event")
        );
        // A registration challenge, opened with the AAD this device expects.
        let c = &v["challenge"];
        let expires = c["expires"].as_i64().unwrap();
        let aad = challenge_aad(42, "m7", 3, 3, expires);
        assert_eq!(aad, c["aad"].as_str().unwrap());
        let proof = answer_challenge(
            &service,
            &unb64(c["sealed"].as_str().unwrap()).unwrap(),
            &aad,
            expires,
        )
        .unwrap();
        assert!(proof.starts_with(&format!("{expires}.")));
        // Any other AAD doesn't open it.
        assert!(
            answer_challenge(
                &service,
                &unb64(c["sealed"].as_str().unwrap()).unwrap(),
                &challenge_aad(42, "m8", 3, 3, expires),
                expires
            )
            .is_err()
        );
    }

    /// Prints `tests/fixtures/za-app-folder-vectors.json` of Picacho Server:
    /// a folder record made here, and a message and a calendar object
    /// sealed to its key, which the server opens (its `za_tests`).
    /// `cargo test --locked sync::za::crypto::tests::write_app_folder_vectors -- --ignored --nocapture`
    #[test]
    #[ignore = "prints a fixture for Picacho Server"]
    fn write_app_folder_vectors() {
        let (service, _) = seeded(31);
        let mut ring = KeyRing::default();
        ring.insert(3, service.clone());
        let (record, folder_private) = make_record(&ring, 3, "m7", 2, 1_800_000_000).unwrap();
        let public = public_of(&folder_private).unwrap();
        let key = KeyRef::Folder("m7".into(), 2);
        let blob_id = "0123456789abcdef0123456789abcdef";
        let raw = b"From: Bob <bob@sonoran.exchange>\r\nSubject: Sealed to a folder by the app\r\n\r\nWritten in Picacho, for m7.\r\n";
        let index = br#"{"envelope":"(NIL \"Sealed to a folder by the app\")","bodystructure":"","body":"","subject":"Sealed to a folder by the app","from":"","meta":"","msgid":""}"#;
        let sealed = seal_message(&public, 42, blob_id, raw, index).unwrap();
        let dav = seal_dav(&public, &key, b"BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nUID:app-folder\r\nSUMMARY:From the app, folder keyed\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n").unwrap();
        let v = serde_json::json!({
            "private": b64(&service[..]), "version": 3, "account": 42,
            "record": record, "blobId": blob_id,
            "ek": b64(&sealed.ek), "idx": b64(&sealed.idx), "file": b64(&sealed.file),
            "dav": b64(&dav),
        });
        println!("{}", serde_json::to_string_pretty(&v).unwrap());
    }

    #[test]
    fn folder_records_made_here_check_out_and_forgeries_dont() {
        let (k1, _) = keypair();
        let (k2, _) = keypair();
        let mut ring = KeyRing::default();
        ring.insert(1, k1.clone());
        ring.insert(2, k2.clone());
        let (record, private) = make_record(&ring, 2, "m4", 1, 1_800_000_000).unwrap();
        // The server's shape: sealed is HPKE of a 32-byte key (80 bytes).
        assert_eq!(unb64(record["sealed"].as_str().unwrap()).unwrap().len(), 80);
        match check_record(&ring, "m4", 1, &record) {
            RecordCheck::Opened {
                private: p,
                under,
                verified,
            } => {
                assert_eq!((*p, under, verified), (*private, 2, true));
            }
            _ => panic!("doesn't open"),
        }
        // Changed after its MAC: read with, never sealed to.
        let mut changed = record.clone();
        changed["created"] = serde_json::json!(1);
        assert!(matches!(
            check_record(&ring, "m4", 1, &changed),
            RecordCheck::Opened {
                verified: false,
                ..
            }
        ));
        // Named for another folder or version: sealed with other AAD, unopened.
        assert!(matches!(
            check_record(&ring, "m5", 1, &record),
            RecordCheck::Unopened
        ));
        assert!(matches!(
            check_record(&ring, "m4", 2, &record),
            RecordCheck::Unopened
        ));
        // A pub that isn't its sealed key's: forged.
        let mut other = record.clone();
        other["pub"] = serde_json::json!(b64(&keypair().1));
        assert!(matches!(
            check_record(&ring, "m4", 1, &other),
            RecordCheck::Forged
        ));
        // Without the key it's sealed to: unopened.
        let mut only1 = KeyRing::default();
        only1.insert(1, k1);
        assert!(matches!(
            check_record(&only1, "m4", 1, &record),
            RecordCheck::Unopened
        ));
        // Bad names and versions are refused before anything is made.
        assert!(make_record(&ring, 2, "m/4", 1, 0).is_err());
        assert!(make_record(&ring, 2, "m4", 0, 0).is_err());
        assert!(make_record(&ring, 9, "m4", 1, 0).is_err());
        // The folder key seals and opens messages and objects.
        ring.insert_folder("m4", 1, private.clone());
        let key = KeyRef::Folder("m4".into(), 1);
        let id = blob_id();
        let s = seal_message(
            &public_of(&private).unwrap(),
            7,
            &id,
            b"Subject: x\r\n\r\ny",
            b"{}",
        )
        .unwrap();
        assert_eq!(
            &open_index(&ring, 7, &id, &key, &s.ek, &s.idx).unwrap()[..],
            b"{}"
        );
        let mut stored = b"PZM2".to_vec();
        stored.extend(1u32.to_be_bytes());
        stored.push(2);
        stored.extend(b"m4");
        stored.extend((s.ek.len() as u16).to_be_bytes());
        stored.extend(&s.ek);
        stored.extend(&s.file);
        assert_eq!(message_header(&stored).unwrap().0, key);
        assert_eq!(
            message_header_len(&key, s.ek.len()),
            stored.len() - s.file.len()
        );
        assert_eq!(
            open_message(&ring, 7, &id, &stored).unwrap(),
            b"Subject: x\r\n\r\ny"
        );
        // Resealed from the folder key to the service key.
        let ek2 = reseal_key(&ring, &key, &s.ek, 7, &id, &ring.public(2).unwrap()).unwrap();
        assert!(open_index(&ring, 7, &id, &KeyRef::Service(2), &ek2, &s.idx).is_ok());
        let dav = seal_dav(&public_of(&private).unwrap(), &key, b"BEGIN:VCARD").unwrap();
        assert_eq!(&dav[..4], b"PZD2");
        assert_eq!(dav_key(&dav).unwrap(), key);
        assert_eq!(open_dav(&ring, &dav).unwrap(), b"BEGIN:VCARD");
        // The keychain keeps service keys only; folder keys show by name only.
        let back = KeyRing::from_json(&ring.to_json()).unwrap();
        assert!(!back.has(&key));
        assert!(!format!("{ring:?}").contains(&b64(&private[..])));
        assert_eq!(ring.folder_keys().collect::<Vec<_>>(), [("m4", 1)]);
    }

    #[test]
    fn folder_headers_refuse_hostile_input() {
        let ek = [7u8; 80];
        for magic in [&b"PZM2"[..], b"PZD2"] {
            // Cut short at every byte of the header: refused, never read past.
            let mut h = magic.to_vec();
            h.extend(1u32.to_be_bytes());
            h.push(2);
            h.extend(b"m1");
            if magic == b"PZD2" {
                h.extend([0u8; 16]);
            }
            h.extend((ek.len() as u16).to_be_bytes());
            h.extend(ek);
            h.push(0);
            for n in 0..h.len() {
                assert!(
                    message_header(&h[..n]).is_err() && split_dav(&h[..n]).is_err(),
                    "cut at {n}"
                );
            }
            // A folder name that isn't one, or a length past the data.
            let mut bad = h.clone();
            bad[9] = b'/';
            assert!(message_header(&bad).is_err() && split_dav(&bad).is_err());
            let mut long = h.clone();
            long[8] = 255;
            assert!(message_header(&long).is_err() && split_dav(&long).is_err());
        }
        assert!(KeyRef::from_parts(1, Some("m 1")).is_err());
        assert!(KeyRef::from_parts(MOST_VERSION + 1, None).is_err());
        assert_eq!(
            KeyRef::from_parts(2, Some("c3")).unwrap().folder(),
            Some("c3")
        );
        assert!(!valid_folder("") && !valid_folder(&"a".repeat(65)) && valid_folder("m12"));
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
