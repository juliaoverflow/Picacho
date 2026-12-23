use super::super::{Keyring, Protect, Signature, open, protect};
use protected_email_bridge::crypto;

/// A throwaway RSA key of 3073 bits, written by rPGP 0.22 and locked with
/// "password": its primes don't fill whole 64-bit limbs, which rPGP 0.23.0
/// gets wrong without Picacho-Patches' patch (rpgp#987).
const RSA_3073: &str = include_str!("rsa3073-locked-secret-key.asc");
const ADDRESS: &str = "rsa3073@example.org";
const PLANS: &[u8] =
    b"From: RSA <rsa3073@example.org>\r\nTo: RSA <rsa3073@example.org>\r\nSubject: Plans\r\nContent-Type: text/plain\r\n\r\nMeet at noon.\r\n";

/// The keyring as the keychain gives it back after a restart.
fn reopened(ring: &Keyring) -> Keyring {
    let ring = serde_json::from_str(&serde_json::to_string(ring).unwrap()).unwrap();
    super::super::forget_parsed_secrets();
    ring
}

fn imported(armored: &str, passphrase: &str) -> Keyring {
    let mut ring = Keyring::default();
    assert_eq!(ring.import(armored, passphrase).unwrap(), 1);
    let ring = reopened(&ring);
    assert_eq!(ring.secret_keys().len(), 1);
    ring
}

fn assert_reads(ring: &Keyring, sent: &[u8]) {
    let (readable, verdict) = open(sent, ring).unwrap();
    assert!(verdict.decrypted);
    assert!(
        matches!(verdict.signature, Signature::Good(_)),
        "{verdict:?}"
    );
    assert!(String::from_utf8_lossy(&readable).contains("Meet at noon."));
}

#[test]
fn an_rsa_key_of_an_unusual_size_survives_import_and_a_password_change() {
    let ring = imported(RSA_3073, "password");
    let how = Protect {
        sign: true,
        encrypt: true,
        ..Default::default()
    };
    let sent = protect(PLANS, ADDRESS, &[ADDRESS.into()], how, &ring).unwrap();
    assert_reads(&ring, &sent);

    // As changing a Proton password does, on the bridge's copy of rPGP.
    let changed = crypto::reprotect_key(RSA_3073, b"password", b"changed").unwrap();
    crypto::UnlockedKey::unlock(&changed, b"changed").unwrap();
    assert!(Keyring::default().import(&changed, "password").is_err());
    let after = imported(&changed, "changed");
    assert_eq!(after.secret, ring.secret);
    assert_reads(&after, &sent);
}
