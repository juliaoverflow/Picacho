//! Thunderbird's OpenPGP keys: a profile's keyrings, its acceptance
//! decisions, and the passphrase Thunderbird made for your keys, kept in
//! an NSS key store as Thunderbird keeps it (with and without a Primary
//! Password).
use super::*;
use crate::manage::openpgp::{Keyring, key_fingerprint, test_key};
use pgp::composed::SignedPublicKey;
use pgp::ser::Serialize as _;

/// A DER element.
fn der(tag: u8, content: &[u8]) -> Vec<u8> {
    let mut out = vec![tag];
    let len = content.len();
    if len < 0x80 {
        out.push(len as u8);
    } else {
        let bytes: Vec<u8> = len
            .to_be_bytes()
            .iter()
            .copied()
            .skip_while(|b| *b == 0)
            .collect();
        out.push(0x80 | bytes.len() as u8);
        out.extend(bytes);
    }
    out.extend(content);
    out
}

fn seq(parts: &[Vec<u8>]) -> Vec<u8> {
    der(0x30, &parts.concat())
}

const PBES2: &[u8] = &[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x05, 0x0D];
const PBKDF2: &[u8] = &[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x05, 0x0C];
const HMAC_SHA256: &[u8] = &[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x02, 0x09];
const AES_256_CBC: &[u8] = &[0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x01, 0x2A];
const DES_EDE3_CBC: &[u8] = &[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x03, 0x07];
const PBE_SHA1_3DES: &[u8] = &[
    0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x0C, 0x05, 0x01, 0x03,
];

fn sha1(parts: &[&[u8]]) -> Vec<u8> {
    use sha1::Digest as _;
    let mut h = sha1::Sha1::new();
    for p in parts {
        h.update(p);
    }
    h.finalize().to_vec()
}

/// `plain` encrypted as NSS 3.47 and later encrypt with the key store's
/// password: PBES2, PBKDF2-HMAC-SHA256 and AES-256-CBC.
fn pbes2(global_salt: &[u8], password: &str, plain: &[u8]) -> Vec<u8> {
    let salt = [7u8; 32];
    let iv14 = [9u8; 14];
    let iterations = 10_000u32;
    let mut key = [0u8; 32];
    openssl::pkcs5::pbkdf2_hmac(
        &sha1(&[global_salt, password.as_bytes()]),
        &salt,
        iterations as usize,
        openssl::hash::MessageDigest::sha256(),
        &mut key,
    )
    .unwrap();
    let iv = [&[0x04, 0x0E][..], &iv14].concat();
    let ct = openssl::symm::encrypt(openssl::symm::Cipher::aes_256_cbc(), &key, Some(&iv), plain)
        .unwrap();
    seq(&[
        seq(&[
            der(0x06, PBES2),
            seq(&[
                seq(&[
                    der(0x06, PBKDF2),
                    seq(&[
                        der(0x04, &salt),
                        der(0x02, &[0x27, 0x10]),
                        der(0x02, &[32]),
                        seq(&[der(0x06, HMAC_SHA256), der(0x05, &[])]),
                    ]),
                ]),
                seq(&[der(0x06, AES_256_CBC), der(0x04, &iv14)]),
            ]),
        ]),
        der(0x04, &ct),
    ])
}

/// `plain` encrypted as older NSS did: SHA-1 and 3DES (PKCS#5 v1 style).
fn pbe_3des(global_salt: &[u8], password: &str, plain: &[u8]) -> Vec<u8> {
    use hmac::{KeyInit as _, Mac as _};
    type HmacSha1 = hmac::Hmac<sha1::Sha1>;
    let entry_salt = [3u8; 20];
    let hp = sha1(&[global_salt, password.as_bytes()]);
    let chp = sha1(&[&hp, &entry_salt]);
    let mac = |parts: &[&[u8]]| {
        let mut m = HmacSha1::new_from_slice(&chp).unwrap();
        for p in parts {
            m.update(p);
        }
        m.finalize().into_bytes().to_vec()
    };
    let k1 = mac(&[&entry_salt, &entry_salt]);
    let tk = mac(&[&entry_salt]);
    let k2 = mac(&[&tk, &entry_salt]);
    let k = [k1, k2].concat();
    let ct = openssl::symm::encrypt(
        openssl::symm::Cipher::des_ede3_cbc(),
        &k[..24],
        Some(&k[k.len() - 8..]),
        plain,
    )
    .unwrap();
    seq(&[
        seq(&[
            der(0x06, PBE_SHA1_3DES),
            seq(&[der(0x04, &entry_salt), der(0x02, &[1])]),
        ]),
        der(0x04, &ct),
    ])
}

/// A profile's NSS key store, whose password is `password`, and the
/// passphrase file Thunderbird writes with it: `passphrase` encrypted
/// with the store's 3DES key (`aes`: its AES key) by the Secret Decoder
/// Ring.
fn write_nss(dir: &Path, password: &str, passphrase: &str, aes: bool) {
    let global_salt = [5u8; 20];
    let key_id = [0xF8u8; 16];
    let db = rusqlite::Connection::open(dir.join("key4.db")).unwrap();
    db.execute_batch(
        "CREATE TABLE metaData (id PRIMARY KEY UNIQUE ON CONFLICT REPLACE, item1, item2);
         CREATE TABLE nssPrivate (id PRIMARY KEY UNIQUE ON CONFLICT ABORT, a11, a102);",
    )
    .unwrap();
    db.execute(
        "INSERT INTO metaData VALUES ('password', ?1, ?2)",
        rusqlite::params![
            global_salt.to_vec(),
            pbes2(&global_salt, password, b"password-check")
        ],
    )
    .unwrap();
    let (sdr_key, cipher, oid, iv): (Vec<u8>, _, &[u8], Vec<u8>) = if aes {
        (
            vec![0x42; 32],
            openssl::symm::Cipher::aes_256_cbc(),
            AES_256_CBC,
            vec![0x11; 16],
        )
    } else {
        (
            vec![0x24; 24],
            openssl::symm::Cipher::des_ede3_cbc(),
            DES_EDE3_CBC,
            vec![0x11; 8],
        )
    };
    let wrapped = if aes {
        pbes2(&global_salt, password, &sdr_key)
    } else {
        pbe_3des(&global_salt, password, &sdr_key)
    };
    db.execute(
        "INSERT INTO nssPrivate VALUES (1, ?1, ?2)",
        rusqlite::params![wrapped, key_id.to_vec()],
    )
    .unwrap();
    let ct = openssl::symm::encrypt(cipher, &sdr_key, Some(&iv), passphrase.as_bytes()).unwrap();
    let blob = seq(&[
        der(0x04, &key_id),
        seq(&[der(0x06, oid), der(0x04, &iv)]),
        der(0x04, &ct),
    ]);
    use base64::Engine as _;
    crate::sys::fs::write(
        dir.join("encrypted-openpgp-passphrase.txt"),
        base64::engine::general_purpose::STANDARD.encode(blob),
    )
    .unwrap();
}

fn public_bytes(key: &pgp::composed::SignedSecretKey) -> Vec<u8> {
    SignedPublicKey::from(key.clone()).to_bytes().unwrap()
}

/// A profile with your key (protected with the passphrase Thunderbird
/// made) and three other people's: one accepted, one rejected, one not
/// decided about.
fn profile(password: &str, aes: bool) -> (PathBuf, [String; 4]) {
    let dir = crate::sys::temp_dir().join(format!("picacho-tb-keys-{}", uuid::Uuid::new_v4()));
    crate::sys::fs::create_dir_all(&dir).unwrap();
    let generated = "4f2b-generated-by-thunderbird";
    let ana = test_key("Ana <ana@example.org>", generated);
    let bo = test_key("Bo <bo@example.org>", "");
    let cy = test_key("Cy <cy@example.org>", "");
    let dee = test_key("Dee <dee@example.org>", "");
    crate::sys::fs::write(dir.join("secring.gpg"), ana.to_bytes().unwrap()).unwrap();
    let public: Vec<u8> = [&ana, &bo, &cy, &dee]
        .iter()
        .flat_map(|k| public_bytes(k))
        .collect();
    crate::sys::fs::write(dir.join("pubring.gpg"), public).unwrap();
    let fps = [&ana, &bo, &cy, &dee].map(|k| key_fingerprint(&public_bytes(k)).unwrap());
    let db = rusqlite::Connection::open(dir.join("openpgp.sqlite")).unwrap();
    db.execute_batch("CREATE TABLE acceptance_decision (fpr TEXT, decision TEXT);")
        .unwrap();
    db.execute(
        "INSERT INTO acceptance_decision VALUES (?1, 'verified'), (?2, 'rejected'), (?3, 'undecided')",
        rusqlite::params![fps[1], fps[2], fps[3]],
    )
    .unwrap();
    write_nss(&dir, password, generated, aes);
    (dir, fps)
}

#[test]
fn thunderbirds_keys_come_in_unlocked_and_as_accepted() {
    let (dir, fps) = profile("", false);
    let keys = found(&dir).expect("keys");
    assert_eq!((keys.secret, keys.public), (1, 3));
    assert!(keys.protected);
    let mut ring = Keyring::default();
    let done = import(&mut ring, &keys, "").unwrap();
    assert_eq!(
        (
            done.secret,
            done.public,
            done.undecided,
            done.rejected,
            done.locked
        ),
        (1, 1, 1, 1, 0)
    );
    assert!(!done.needs_password);
    // Your key, unlocked: it signs without a passphrase.
    assert!(ring.own_key("ana@example.org").is_some());
    let listed = ring.list();
    let info = |fp: &str| listed.iter().find(|k| k.fingerprint == fp);
    assert!(info(&fps[0]).unwrap().secret);
    assert!(info(&fps[1]).unwrap().verified, "accepted in Thunderbird");
    assert!(info(&fps[2]).is_none(), "rejected in Thunderbird");
    let dee = info(&fps[3]).unwrap();
    assert!(dee.found && !dee.verified, "not decided: unverified");
    assert_eq!(listed.len(), 3, "your key once");
    // Again: the same keys, nothing twice.
    import(&mut ring, &keys, "").unwrap();
    assert_eq!(ring.list().len(), 3);
    let _ = crate::sys::fs::remove_dir_all(dir);
}

#[test]
fn a_primary_password_is_asked_for() {
    let (dir, fps) = profile("primary", true);
    let keys = found(&dir).unwrap();
    let mut ring = Keyring::default();
    // Without it: other people's keys, and yours waits for it.
    let done = import(&mut ring, &keys, "").unwrap();
    assert_eq!((done.secret, done.locked), (0, 1));
    assert!(done.needs_password);
    assert!(ring.list().iter().all(|k| k.fingerprint != fps[0]));
    // A wrong one isn't it either.
    let done = import(&mut ring, &keys, "wrong").unwrap();
    assert_eq!(done.locked, 1);
    // With it, your key comes in.
    let done = import(&mut ring, &keys, "primary").unwrap();
    assert_eq!((done.secret, done.locked), (1, 0));
    assert!(ring.own_key("ana@example.org").is_some());
    let _ = crate::sys::fs::remove_dir_all(dir);
}

/// Keys with a passphrase of their own (no generated one) open with the
/// passphrase typed.
#[test]
fn a_keys_own_passphrase_opens_it() {
    let dir = crate::sys::temp_dir().join(format!("picacho-tb-own-{}", uuid::Uuid::new_v4()));
    crate::sys::fs::create_dir_all(&dir).unwrap();
    let ana = test_key("Ana <ana@example.org>", "mine");
    crate::sys::fs::write(dir.join("secring.gpg"), ana.to_bytes().unwrap()).unwrap();
    crate::sys::fs::write(dir.join("pubring.gpg"), public_bytes(&ana)).unwrap();
    let keys = found(&dir).unwrap();
    assert!(!keys.protected);
    let mut ring = Keyring::default();
    let done = import(&mut ring, &keys, "").unwrap();
    assert_eq!(
        (done.secret, done.locked, done.needs_password),
        (0, 1, false)
    );
    let done = import(&mut ring, &keys, "mine").unwrap();
    assert_eq!(done.secret, 1);
    let _ = crate::sys::fs::remove_dir_all(dir);
}

#[test]
fn damaged_key_stores_are_refused() {
    use nss::{element, pbe_decrypt};
    assert!(element(&[0x30]).is_err());
    assert!(
        element(&[0x30, 0x85, 1, 1, 1, 1, 1]).is_err(),
        "five length bytes"
    );
    assert!(element(&[0x30, 0x05, 1]).is_err(), "longer than it is");
    let (tag, value, rest) = element(&[0x04, 0x01, 0xAA, 0x05]).unwrap();
    assert_eq!((tag, value, rest), (0x04, &[0xAA][..], &[0x05][..]));
    assert!(pbe_decrypt(&[0x30, 0x00], b"", b"").is_err());
    // An iteration count far past NSS's isn't followed.
    let costly = seq(&[
        seq(&[
            der(0x06, PBES2),
            seq(&[
                seq(&[
                    der(0x06, PBKDF2),
                    seq(&[
                        der(0x04, &[1; 32]),
                        der(0x02, &[0x7F, 0xFF, 0xFF, 0xFF]),
                        der(0x02, &[32]),
                    ]),
                ]),
                seq(&[der(0x06, AES_256_CBC), der(0x04, &[0; 14])]),
            ]),
        ]),
        der(0x04, &[0; 16]),
    ]);
    let started = web_time::Instant::now();
    assert!(pbe_decrypt(&costly, b"salt", b"").is_err());
    assert!(started.elapsed() < std::time::Duration::from_secs(1));
    let ok = pbes2(b"salt", "pw", b"hello");
    assert_eq!(&*pbe_decrypt(&ok, b"salt", b"pw").unwrap(), b"hello");
    assert!(pbe_decrypt(&ok, b"salt", b"no").is_err());
    let old = pbe_3des(b"salt", "pw", b"hello");
    assert_eq!(&*pbe_decrypt(&old, b"salt", b"pw").unwrap(), b"hello");
}
