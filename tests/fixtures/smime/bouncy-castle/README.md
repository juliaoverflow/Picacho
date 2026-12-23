# Messages written by Bouncy Castle

`x25519-*.pem` and `x448-*.pem` are encrypted to the test certificates here by Bouncy Castle 1.86 (`Interop.java agree`), with the RFC 8418 key derivation and key wrap their names say.
RFC 8418 prints no examples, and `openssl cms` can't encrypt to X25519 certificates, so these check `src/manage/smime/x25519.rs` against someone else's code.
The `ed25519` and `ml-dsa-65` messages are signed by it (`sign`), with signed attributes and without, and `ml-kem-768-*.pem` is encrypted by it (`kem`); `ca.pem` issued their certificates.
`Interop.java` also decrypts and verifies what Picacho writes; it needs bcprov, bcutil and bcpkix on the class path.

`x25519-hkdf-sha256-ukm.pem` was made the same way with the ukm `00 01 … 1f`, then corrected by `salt_ukm.py`: Bouncy Castle leaves the ukm out as HKDF's salt, which RFC 8418 §2.2 requires.
