use super::super::{Keyring, Protect, Signature, open, protect};

/// Throwaway unlocked keys from GnuPG 2.4.9 whose secret, or whose signing
/// subkey's, starts with a zero octet, as 1 in 256 does: rPGP 0.23.0 calls
/// that an invalid checksum without Picacho-Patches' patch 0003.
const KEYS: [(&str, &str); 2] = [
    (
        "zero-key@example.org",
        include_str!("ed25519-zero-secret-key.asc"),
    ),
    (
        "zero-subkey@example.org",
        include_str!("ed25519-zero-subkey-secret-key.asc"),
    ),
];

#[test]
fn unlocked_ed25519_keys_that_start_with_a_zero_are_imported_and_sign() {
    for (address, armored) in KEYS {
        let mut ring = Keyring::default();
        assert_eq!(ring.import(armored, "").unwrap(), 1);
        let ring: Keyring = serde_json::from_str(&serde_json::to_string(&ring).unwrap()).unwrap();
        super::super::forget_parsed_secrets();

        let how = Protect {
            sign: true,
            ..Default::default()
        };
        let plain = format!(
            "From: Zero <{address}>\r\nTo: you@example.org\r\nSubject: Plans\r\nContent-Type: text/plain\r\n\r\nMeet at noon.\r\n"
        );
        let sent = protect(plain.as_bytes(), address, &[], how, &ring).unwrap();
        let (_, verdict) = open(&sent, &ring).unwrap();
        assert!(
            matches!(verdict.signature, Signature::Good(_)),
            "{verdict:?}"
        );
    }
}
