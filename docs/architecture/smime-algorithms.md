# S/MIME with Ed25519, X25519, ML-DSA and ML-KEM

RFC 8419, RFC 8418, RFC 9882, RFC 9936 and RFC 9629, on the OpenSSL already linked.
What each RFC asks for and what is sent is in `docs/SYNCHRONIZATION.md` (S/MIME signature and encryption algorithms).

`manage/smime/keys.rs` names a certificate's algorithm by its OID (`Algorithm::of`) and says what follows: whether it signs or takes message keys, whether it is post-quantum, and whether the linked OpenSSL can do it.
The OID, because an OpenSSL without ML-KEM can't load such a key, and because the openssl crate's `Id` has no value for either post-quantum kind.
`supported` tries a round trip once per run rather than comparing versions: ML-KEM keys came to OpenSSL before its CMS could use them.

| | Written by | Read by |
| --- | --- | --- |
| RSA, EC signatures | `signed_data_preferring`, or CMS_sign (EC alone) | CMS_verify |
| Ed25519, ML-DSA signatures | `signed_data_preferring` with `signatures::scheme` | `signatures::matches` |
| RSA, EC, ML-KEM recipients | CMS_encrypt | CMS_decrypt |
| X25519, X448 recipients | `x25519::recipient_info` | `token::agreed_key` |

- **Signatures**: OpenSSL makes and checks the signature values; `signatures.rs` puts together what they are over. CMS_verify isn't used because OpenSSL 3.0's can't check Ed25519, it needs to know the digest RFC 9882 has receivers ignore, and it accepts identifiers the RFCs forbid. The certificate's chain is still OpenSSL's (`constraints::verified_chain`).
- **ML-KEM**: libcrypto does all of KEMRecipientInfo (encapsulation, HKDF, key wrap, DER).
- **X25519**: CMS_encrypt (4.1) takes an X25519 certificate and writes a recipient info with no algorithms, its key encrypted under the raw shared secret. So `x25519::encrypt` has OpenSSL encrypt to the other recipients and a throwaway EC key, reads the content key back with that key, writes the X25519 recipients' infos, and leaves the throwaway's out. The content is encrypted once, by OpenSSL. Reading goes through `token.rs`, which already took CMS apart for security keys.
- **Tokens**: only RSA and EC keys (`Algorithm::on_tokens`); others on a card are passed over.
- **Content cipher**: `capabilities::content_cipher` picks AES-256 GCM or CBC from what each recipient is `known` to read: the list learned from their signed mail, or their certificate's smimeCapabilities extension (RFC 4262), read from the certificate each time and never stored. `listed` parses both. Which one counts is in `docs/SYNCHRONIZATION.md`.

`profile::purpose` sorts certificates into signing, encrypting and encrypting post-quantum, and one replaces another only within its kind.
`Certificates::cert_for` takes an ML-KEM certificate before any other, so two rules in `learning.rs` guard it: a certificate no authority vouches for is never added beside one kept for encrypting, and `drop_given_up` removes an ML-KEM one only on vouched-for mail newer than its holder's last word.

Tests are `modern_tests.rs`, on the RFCs' printed examples (`tests/fixtures/smime/rfc`), Bouncy Castle's messages (`tests/fixtures/smime/bouncy-castle`) and the `openssl` command line.
`rfc4262_tests.rs` has those for certificates that list capabilities.
To try an older OpenSSL: build it statically, then `OPENSSL_STATIC=1 OPENSSL_DIR=<prefix> cargo test -q smime::` with its `openssl` first in `PATH`.
