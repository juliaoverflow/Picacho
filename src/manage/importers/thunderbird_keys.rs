//! Thunderbird's OpenPGP keys (Thunderbird 78 and later, which keeps them
//! itself with RNP): `pubring.gpg` and `secring.gpg` in the profile, binary
//! keyrings, and in `openpgp.sqlite` what was decided about each other
//! person's key (accepted, verified, rejected, or nothing yet).
//!
//! Thunderbird protects your secret keys with a passphrase it made
//! itself, kept in `encrypted-openpgp-passphrase.txt`, encrypted with the
//! profile's NSS key store (`key4.db`) as its saved passwords are: with
//! the Primary Password where one is set. `nss` opens it the way NSS does
//! (PBES2 with PBKDF2-SHA256 and AES-256, or the older SHA-1 and 3DES), so
//! keys come in unlocked as Picacho keeps them; keys given a passphrase
//! of their own open with the passphrase typed.
use super::*;
use crate::manage::openpgp::{Acceptance, KeysImported};
use std::collections::HashMap;
use zeroize::Zeroizing;

/// The largest keyring file read.
const MAX_KEYRING: u64 = 64 * 1024 * 1024;
/// The most acceptance decisions read.
const MAX_DECISIONS: usize = 200_000;

/// The keys in profile `dir`, counted: `None` where it has none.
pub(super) fn found(dir: &Path) -> Option<FoundKeys> {
    let public = read_keyring(&dir.join("pubring.gpg")).unwrap_or_default();
    let secret = read_keyring(&dir.join("secring.gpg")).unwrap_or_default();
    if public.is_empty() && secret.is_empty() {
        return None;
    }
    let (public, secret) = crate::manage::openpgp::count_keyrings(&public, &secret);
    if public + secret == 0 {
        return None;
    }
    Some(FoundKeys {
        dir: dir.to_owned(),
        public,
        secret,
        protected: dir.join("encrypted-openpgp-passphrase.txt").is_file(),
    })
}

/// A keyring file's bytes, if it's one of a keyring's size.
fn read_keyring(path: &Path) -> Option<Vec<u8>> {
    let meta = crate::sys::fs::symlink_metadata(path).ok()?;
    if !meta.is_file() || meta.len() > MAX_KEYRING {
        return None;
    }
    crate::sys::fs::read(path).ok()
}

/// What was decided about each key (by fingerprint, uppercase hex).
fn decisions(dir: &Path) -> HashMap<String, Acceptance> {
    let mut out = HashMap::new();
    let path = dir.join("openpgp.sqlite");
    if !path.is_file() {
        return out;
    }
    let Ok(db) = open_foreign_sqlite(&path) else {
        return out;
    };
    let Ok(mut q) = db.prepare("SELECT fpr, decision FROM acceptance_decision") else {
        return out;
    };
    let Ok(rows) = q.query_map([], |r| {
        Ok((
            r.get::<_, Option<String>>(0)?,
            r.get::<_, Option<String>>(1)?,
        ))
    }) else {
        return out;
    };
    for (fpr, decision) in rows.flatten().take(MAX_DECISIONS) {
        let (Some(fpr), Some(decision)) = (fpr, decision) else {
            continue;
        };
        let accepted = match decision.as_str() {
            "verified" | "unverified" => Acceptance::Accepted,
            "rejected" => Acceptance::Rejected,
            _ => Acceptance::Undecided,
        };
        out.insert(fpr.trim().to_ascii_uppercase(), accepted);
    }
    out
}

/// The passphrase Thunderbird made for your keys, opened with the Primary
/// Password `password` (empty where none is set). `Ok(None)`: the profile
/// has none (its keys have passphrases of their own, or none).
fn generated_passphrase(dir: &Path, password: &str) -> Result<Option<Zeroizing<String>>> {
    let file = dir.join("encrypted-openpgp-passphrase.txt");
    let Ok(meta) = crate::sys::fs::symlink_metadata(&file) else {
        return Ok(None);
    };
    ensure!(
        meta.is_file() && meta.len() <= 64 * 1024,
        t!("manage-importers-thunderbird-keys-unreadable")
    );
    let text = crate::sys::fs::read_to_string(&file)?;
    let opened = nss::decrypt(&dir.join("key4.db"), text.trim(), password)?;
    let passphrase = String::from_utf8(opened.to_vec())
        .map_err(|_| anyhow::anyhow!(t!("manage-importers-thunderbird-keys-unreadable")))?;
    Ok(Some(Zeroizing::new(passphrase)))
}

/// Adds the keys of Thunderbird profile `dir` to `ring`: your secret keys
/// (opened with the passphrase Thunderbird made, else `password`, else as
/// they are), other people's keys as Thunderbird had them accepted,
/// rejected (left out) or not decided yet (kept as found, unverified).
/// `password` is the profile's Primary Password where one is set, and a
/// key's own passphrase.
pub(crate) fn import(
    ring: &mut crate::manage::openpgp::Keyring,
    keys: &FoundKeys,
    password: &str,
) -> Result<KeysImported> {
    let public = read_keyring(&keys.dir.join("pubring.gpg")).unwrap_or_default();
    let secret = read_keyring(&keys.dir.join("secring.gpg")).unwrap_or_default();
    let mut passphrases: Vec<Zeroizing<String>> = Vec::new();
    let mut needs_password = false;
    if !secret.is_empty() {
        // Without a Primary Password first, then with the one typed.
        let generated = match generated_passphrase(&keys.dir, "") {
            Err(e) if nss::is_wrong_password(&e) && !password.is_empty() => {
                generated_passphrase(&keys.dir, password)
            }
            other => other,
        };
        match generated {
            Ok(Some(p)) => passphrases.push(p),
            Ok(None) => {}
            // The Primary Password is needed (or the one typed isn't it):
            // what was typed may still be a key's own passphrase.
            Err(e) if nss::is_wrong_password(&e) => needs_password = true,
            // Unreadable: the keys open only with a passphrase typed.
            Err(e) => eprintln!("Picacho: Thunderbird's key passphrase: {e:#}"),
        }
    }
    if !password.is_empty() {
        passphrases.push(Zeroizing::new(password.to_owned()));
    }
    passphrases.push(Zeroizing::new(String::new()));
    let decided = decisions(&keys.dir);
    let tried: Vec<&str> = passphrases.iter().map(|p| p.as_str()).collect();
    let mut done = ring.import_keyrings(&public, &secret, &tried, &|fp| {
        decided.get(fp).copied().unwrap_or(Acceptance::Undecided)
    })?;
    done.needs_password = needs_password && done.locked > 0;
    Ok(done)
}

/// NSS's key store (`key4.db`) and its Secret Decoder Ring: what
/// Thunderbird and Firefox encrypt their saved secrets with.
pub(super) mod nss {
    use super::*;
    use hmac::{KeyInit as _, Mac as _};
    use sha1::Digest as _;

    /// The most PBKDF2 iterations followed (NSS writes 10 000; a file of
    /// anywhere mustn't keep Picacho busy for minutes).
    const MAX_ITERATIONS: u64 = 1_000_000;

    const PBE_SHA1_3DES: &[u8] = &[
        0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x0C, 0x05, 0x01, 0x03,
    ];
    const PBES2: &[u8] = &[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x05, 0x0D];
    const PBKDF2: &[u8] = &[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x05, 0x0C];
    const HMAC_SHA256: &[u8] = &[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x02, 0x09];
    const AES_256_CBC: &[u8] = &[0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x01, 0x2A];
    const DES_EDE3_CBC: &[u8] = &[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x03, 0x07];

    /// The error a wrong (or missing) Primary Password gives.
    #[derive(Debug)]
    pub(crate) struct WrongPassword;
    impl std::fmt::Display for WrongPassword {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str(t!("manage-importers-thunderbird-primary-password"))
        }
    }
    impl std::error::Error for WrongPassword {}

    pub(crate) fn is_wrong_password(e: &anyhow::Error) -> bool {
        e.downcast_ref::<WrongPassword>().is_some()
    }

    fn unreadable() -> anyhow::Error {
        anyhow::anyhow!(t!("manage-importers-thunderbird-keys-unreadable"))
    }

    /// One DER element: its tag, its contents, and what follows it.
    pub(super) fn element(input: &[u8]) -> Result<(u8, &[u8], &[u8])> {
        let (&tag, rest) = input.split_first().ok_or_else(unreadable)?;
        let (&first, rest) = rest.split_first().ok_or_else(unreadable)?;
        let (len, rest) = if first < 0x80 {
            (usize::from(first), rest)
        } else {
            let n = usize::from(first & 0x7F);
            // Definite lengths of up to four bytes only.
            ensure!((1..=4).contains(&n) && rest.len() >= n, unreadable());
            let len = rest[..n]
                .iter()
                .fold(0usize, |acc, &b| (acc << 8) | usize::from(b));
            (len, &rest[n..])
        };
        ensure!(rest.len() >= len, unreadable());
        Ok((tag, &rest[..len], &rest[len..]))
    }

    /// The contents of an element of `tag`, and what follows it.
    pub(super) fn expect(input: &[u8], tag: u8) -> Result<(&[u8], &[u8])> {
        let (found, value, rest) = element(input)?;
        ensure!(found == tag, unreadable());
        Ok((value, rest))
    }

    const SEQUENCE: u8 = 0x30;
    const OCTETS: u8 = 0x04;
    const OID: u8 = 0x06;
    const INTEGER: u8 = 0x02;

    fn integer(value: &[u8]) -> Result<u64> {
        ensure!(!value.is_empty() && value.len() <= 8, unreadable());
        Ok(value.iter().fold(0u64, |acc, &b| (acc << 8) | u64::from(b)))
    }

    /// SHA-1, then HMAC-SHA1, as NSS's PKCS#5 v1 key derivation for 3DES
    /// (`pbeWithSha1AndTripleDES-CBC`) has them.
    fn moz_3des(
        global_salt: &[u8],
        password: &[u8],
        entry_salt: &[u8],
        data: &[u8],
    ) -> Result<Vec<u8>> {
        type HmacSha1 = hmac::Hmac<sha1::Sha1>;
        let hp = Zeroizing::new(
            sha1::Sha1::new()
                .chain_update(global_salt)
                .chain_update(password)
                .finalize()
                .to_vec(),
        );
        let mut pes = entry_salt.to_vec();
        pes.resize(20.max(entry_salt.len()), 0);
        let chp = Zeroizing::new(
            sha1::Sha1::new()
                .chain_update(&*hp)
                .chain_update(entry_salt)
                .finalize()
                .to_vec(),
        );
        let mac = |parts: &[&[u8]]| -> Result<Vec<u8>> {
            let mut m = HmacSha1::new_from_slice(&chp).map_err(|_| unreadable())?;
            for p in parts {
                m.update(p);
            }
            Ok(m.finalize().into_bytes().to_vec())
        };
        let k1 = Zeroizing::new(mac(&[&pes, entry_salt])?);
        let tk = Zeroizing::new(mac(&[&pes])?);
        let k2 = Zeroizing::new(mac(&[&tk, entry_salt])?);
        let k = Zeroizing::new([k1.as_slice(), k2.as_slice()].concat());
        let (key, iv) = (&k[..24], &k[k.len() - 8..]);
        openssl::symm::decrypt(openssl::symm::Cipher::des_ede3_cbc(), key, Some(iv), data)
            .map_err(|_| unreadable())
    }

    /// An item NSS encrypted with the key store's password (an
    /// `EncryptedPrivateKeyInfo`-like structure): its plaintext.
    pub(super) fn pbe_decrypt(
        der: &[u8],
        global_salt: &[u8],
        password: &[u8],
    ) -> Result<Zeroizing<Vec<u8>>> {
        let (outer, _) = expect(der, SEQUENCE)?;
        let (algorithm, rest) = expect(outer, SEQUENCE)?;
        let (ciphertext, _) = expect(rest, OCTETS)?;
        let (oid, params) = expect(algorithm, OID)?;
        if oid == PBE_SHA1_3DES {
            let (params, _) = expect(params, SEQUENCE)?;
            let (entry_salt, _) = expect(params, OCTETS)?;
            return Ok(Zeroizing::new(moz_3des(
                global_salt,
                password,
                entry_salt,
                ciphertext,
            )?));
        }
        ensure!(oid == PBES2, unreadable());
        let (params, _) = expect(params, SEQUENCE)?;
        let (kdf, rest) = expect(params, SEQUENCE)?;
        let (cipher, _) = expect(rest, SEQUENCE)?;
        let (kdf_oid, kdf_params) = expect(kdf, OID)?;
        ensure!(kdf_oid == PBKDF2, unreadable());
        let (kdf_params, _) = expect(kdf_params, SEQUENCE)?;
        let (salt, rest) = expect(kdf_params, OCTETS)?;
        let (iterations, mut rest) = expect(rest, INTEGER)?;
        let iterations = integer(iterations)?;
        ensure!((1..=MAX_ITERATIONS).contains(&iterations), unreadable());
        let mut key_len = 32;
        if let Ok((len, more)) = expect(rest, INTEGER) {
            key_len = integer(len)? as usize;
            rest = more;
        }
        if !rest.is_empty() {
            let (prf, _) = expect(rest, SEQUENCE)?;
            let (prf_oid, _) = expect(prf, OID)?;
            ensure!(prf_oid == HMAC_SHA256, unreadable());
        }
        ensure!(key_len == 32, unreadable());
        let (cipher_oid, iv) = expect(cipher, OID)?;
        ensure!(cipher_oid == AES_256_CBC, unreadable());
        let (iv, _) = expect(iv, OCTETS)?;
        // NSS writes the IV's own DER header into it, short of two bytes.
        let iv: Vec<u8> = match iv.len() {
            14 => [&[0x04, 0x0E][..], iv].concat(),
            16 => iv.to_vec(),
            _ => return Err(unreadable()),
        };
        let hashed = Zeroizing::new(
            sha1::Sha1::new()
                .chain_update(global_salt)
                .chain_update(password)
                .finalize()
                .to_vec(),
        );
        let mut key = Zeroizing::new(vec![0u8; key_len]);
        openssl::pkcs5::pbkdf2_hmac(
            &hashed,
            salt,
            iterations as usize,
            openssl::hash::MessageDigest::sha256(),
            &mut key,
        )
        .map_err(|_| unreadable())?;
        openssl::symm::decrypt(
            openssl::symm::Cipher::aes_256_cbc(),
            &key,
            Some(&iv),
            ciphertext,
        )
        .map(Zeroizing::new)
        .map_err(|_| unreadable())
    }

    /// Opens `blob` (base64, as the Secret Decoder Ring writes it) with the
    /// key it names in key store `key4`, whose password is `password`.
    pub(crate) fn decrypt(key4: &Path, blob: &str, password: &str) -> Result<Zeroizing<Vec<u8>>> {
        use base64::Engine as _;
        let db = open_foreign_sqlite(key4).map_err(|_| unreadable())?;
        let (global_salt, check): (Vec<u8>, Vec<u8>) = db
            .query_row(
                "SELECT item1, item2 FROM metaData WHERE id = 'password'",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .map_err(|_| unreadable())?;
        // The password opens "password-check", or it's the wrong one.
        let checked = pbe_decrypt(&check, &global_salt, password.as_bytes());
        match checked {
            Ok(text) if text.starts_with(b"password-check") => {}
            _ => return Err(WrongPassword.into()),
        }
        let compact: String = blob.chars().filter(|c| !c.is_whitespace()).collect();
        let der = base64::engine::general_purpose::STANDARD
            .decode(compact)
            .map_err(|_| unreadable())?;
        let (outer, _) = expect(&der, SEQUENCE)?;
        let (key_id, rest) = expect(outer, OCTETS)?;
        let (algorithm, rest) = expect(rest, SEQUENCE)?;
        let (ciphertext, _) = expect(rest, OCTETS)?;
        let (oid, iv) = expect(algorithm, OID)?;
        let (iv, _) = expect(iv, OCTETS)?;
        let mut q = db
            .prepare("SELECT a11, a102 FROM nssPrivate")
            .map_err(|_| unreadable())?;
        let rows = q
            .query_map([], |r| {
                Ok((
                    r.get::<_, Option<Vec<u8>>>(0)?,
                    r.get::<_, Option<Vec<u8>>>(1)?,
                ))
            })
            .map_err(|_| unreadable())?;
        let mut key = None;
        for (wrapped, id) in rows.flatten().take(10_000) {
            if let (Some(wrapped), Some(id)) = (wrapped, id)
                && id == key_id
            {
                key = Some(pbe_decrypt(&wrapped, &global_salt, password.as_bytes())?);
                break;
            }
        }
        let key = key.ok_or_else(unreadable)?;
        let (cipher, key) = if oid == DES_EDE3_CBC {
            ensure!(key.len() >= 24 && iv.len() == 8, unreadable());
            (openssl::symm::Cipher::des_ede3_cbc(), &key[..24])
        } else if oid == AES_256_CBC {
            ensure!(key.len() >= 32 && iv.len() == 16, unreadable());
            (openssl::symm::Cipher::aes_256_cbc(), &key[..32])
        } else {
            return Err(unreadable());
        };
        openssl::symm::decrypt(cipher, key, Some(iv), ciphertext)
            .map(Zeroizing::new)
            .map_err(|_| unreadable())
    }
}

#[cfg(test)]
#[path = "thunderbird_keys_tests.rs"]
mod tests;
