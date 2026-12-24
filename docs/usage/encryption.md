# OpenPGP, S/MIME and security keys

Keys, certificates, signing, encrypting, reading protected mail.

- **OpenPGP and S/MIME** (Settings → Encryption):
  - OpenPGP keys are imported from armored files. A protected secret key needs its passphrase once, and is then kept unprotected in the system keychain.
  - Keys are found automatically: **Find Key** looks an address up on its domain (WKD, advanced then direct), and on keys.openpgp.org (never on HKP keyservers such as keyserver.ubuntu.com, which list keys under any address without checking it), as Picacho also does before sending encrypted mail to someone without a key.
    A key in a received message's Autocrypt header is kept for its sender. Found keys are marked as such;
    a key you imported never gets replaced.
    Of several keys for someone, one mail can be encrypted to is used; **Find Key** says when the key it found replaces another, or why it isn't used.
    Signed mail you send carries an Autocrypt header with your key.
    The composer shows Autocrypt's recommendation (Autocrypt 1.1 §2.3) for OpenPGP mail as a suggestion only: **Encrypt** when everyone you write to prefers encrypted mail (and you turned on **Ask for encrypted replies** for the From address) or when answering encrypted mail;
    a warning while encrypting to someone whose key is old (their mail has come without Autocrypt for over 35 days) or came only from someone else's message, asked about again before sending;
    and a note when someone has no key yet. **Reset Autocrypt** (on a key marked **From Autocrypt**, or for an address typed under the keys) forgets what a person's Autocrypt headers said and a key only Autocrypt gave, never a key imported, looked up or checked.
  - S/MIME: your certificate and key are imported from a PKCS#12 file (`.p12`, `.pfx`) with its password.
    Others' certificates come from the signed mail they send you (kept automatically), or are imported (`.pem`, `.crt`, `.cer`).
    Signatures are checked against the system's trusted certificate authorities and those trusted for S/MIME in Settings → Network → Certificates.
    One that checks out with a certificate they don't vouch for says so.
    A signature counts as the sender's only when the certificate names the From address (domains and ASCII names in any case, an internationalized domain as written or in `xn--` form, a non-ASCII name exactly as written).
    A signature by a certificate for the Sender address instead (someone sending for the From, such as an assistant) says so, and isn't shown as the From's.
    An authority's limits on the domains it may certify apply to non-ASCII addresses too, by their `xn--` domain.
    A certificate that names no address at all is accepted, and the signature is shown by the name in it.
    Addresses with non-ASCII names are read from the certificate's SmtpUTF8Mailbox entries (RFC 9598).
    A chain with an RSA or DSA key under 2048 bits is shown as too weak to trust, and its certificate isn't kept.
    A certificate whose key is only for signing isn't used to encrypt to (its key usage says so), and with separate signing and encryption certificates of your own, each is used for its job.
    Your signed mail then names your encryption certificate, so others encrypt to it; from others' signed mail, the certificate they name (or, if their signing certificate can't encrypt, their encryption certificate the message carries) is kept for writing to them.
    Certificates with RSA, elliptic-curve (P-256, P-384, P-521), Ed25519, X25519, ML-DSA and ML-KEM keys are read; each one's key is named in the list (**ML-KEM-768 · Post-quantum**).
    Ed25519 and ML-DSA keys only sign, and X25519 and ML-KEM keys only encrypt, so you need a certificate of each kind for your address: import both files.
    With only a signing one you can still send encrypted mail, but can't read your own copy of it in Sent, and drafts marked Encrypt stay on this device.
    With several that sign, mail is signed with the one most people can check: RSA or elliptic-curve, then Ed25519, then ML-DSA. Remove the older one to sign with the newer.
    ML-DSA and ML-KEM (post-quantum) need OpenSSL 3.6 or later on Linux; the other builds have it. Few mail apps can read them yet.
    Mail is encrypted to someone's ML-KEM certificate when you have one of theirs, and to their other one otherwise: nobody is sent post-quantum encryption they have no key for.
    With several of one kind, the one valid longest is used. Your own copy goes to your ML-KEM certificate too, if you have one.
    An ML-KEM certificate of theirs is dropped when they send newer signed mail asking for another; to stop using one yourself, remove it from the list.
    The message itself is always encrypted with AES-256: in its newer GCM mode when everyone it goes to is known to prefer that, from their signed mail or from what their certificate lists, and in CBC mode, which older apps read too, otherwise.
    A message is only as safe from a future quantum computer as its weakest recipient: one to an ML-KEM and an RSA certificate at once can be opened by breaking the RSA one.
    A revocation list a signed message carries, from the signer's authority, is checked as the message is read, and kept so that **Check sender** uses it without fetching.
    Some certificates, usually short-lived ones, say that their authority publishes no revocation (RFC 9608): nothing is looked up for those, **Check sender** says so, and they pass a rule that wants revocation checked.
    One that says so and still names a place to check, or belongs to an authority, isn't valid: it neither signs nor encrypts.
  - Reading: PGP/MIME (`multipart/encrypted`, `multipart/signed`) and S/MIME (`application/pkcs7-mime` enveloped or signed data, `multipart/signed` with `pkcs7-signature`) mail is decrypted with your keys, its readable content held in memory only, as Pinal Mail's is.
    Unobtrusive signatures (`multipart/mixed` whose one part starts with `Sig` fields) are read too, OpenPGP and S/MIME.
    One that doesn't check out, or whose key you don't have, isn't mentioned: the mail shows as unsigned. Picacho doesn't sign mail this way.
    Mail GnuPG encrypts in LibrePGP's format (OCB) opens too. Mail you send never uses it.
    Keys only GnuPG makes work too: version 5 keys (Ed448 and X448 among them) and GnuPG 2.5's Kyber keys, with X25519, X448 or Brainpool P-256 and P-384.
    Signatures by them are checked, mail to them opens, and mail you send is encrypted to one where its owner has no other key here.
    A version 5 key of your own opens mail, but doesn't sign: only GnuPG could check it. Another key of yours for the address signs instead, here or on a card; **Create a Key** makes one. Picacho neither changes its expiry nor revokes it, and doesn't publish it or send it in Autocrypt headers.
    A version 5 fingerprint can be compared whole, or as `gpg --fingerprint` shows it: the first 50 of its 64 digits.
    A key whose algorithm Picacho doesn't support (Kyber with Brainpool P-512, say) is kept to check signatures; the list says **Can't encrypt to it**, and why.
    Inline PGP (a plain-text body that is cleartext-signed or an armored message) is read too;
    its attachments are kept beside the text, and encrypted ones (`.pgp`, `.gpg`, armored `.asc`) are decrypted and shown under their own names.
    The message's details say who signed it, or that the signature doesn't match. A protected subject (protected headers) replaces the "..." shown outside.
  - Sending: the composer's **Sign** and **Encrypt** buttons, shown once you have a key or certificate.
    With both kinds, a button switches between OpenPGP and S/MIME. Encrypted mail goes to each recipient (Bcc included) and to you, so Sent stays readable here;
    sending stops and says which addresses have no key. With OpenPGP, **Encrypt the subject too** moves the subject inside the encryption (others see "...");
    other headers stay readable. For people whose apps read only inline PGP, the **inline PGP** button (shown with OpenPGP once Sign or Encrypt is on) sends it that way instead of PGP/MIME: the text cleartext-signed, or replaced by an armored encrypted message (signed inside when Sign is on), and each attachment encrypted on its own as `name.pgp`, or, signed only, sent as it is with a detached signature `name.sig`.
    Inline PGP protects no headers, so the subject stays readable, and is for plain text only: sending a formatted message that way stops and says so.
  - **Create a Key** makes a key for the open account's address. **Key type**: **Standard (v4)**, which every OpenPGP app reads;
    **Modern (v6)**, Ed25519 and X25519 (RFC 9580);
    or **Post-quantum** (v6), ML-DSA-65 with Ed25519 for signatures and ML-KEM-768 with X25519 for encryption (RFC 9980), which keeps mail confidential and signatures sound against a future quantum computer as long as either half holds.
    Few mail apps read post-quantum keys yet. Keys made by other apps with ML-KEM-1024 and X448, ML-DSA-87 and Ed448, or SLH-DSA are read and written to as well.
    A key with post-quantum encryption is marked **Post-quantum** in the list. Mail to it is encrypted with its ML-KEM subkey where it also has an older one, and with AES-256 whenever everyone it goes to reads it (all post-quantum keys do).
    Writing to a post-quantum key and an older one at once still works, but only the post-quantum recipients' copy is safe from a quantum computer.
  - **Security keys** (Settings → Encryption → Security keys; on Android, iPhone and iPad too, plugged into the USB-C port or held to the phone, as below): your OpenPGP key on a YubiKey, Nitrokey, Gnuk or other OpenPGP card (**Find Security Keys**, then **Add**), and S/MIME certificates on a YubiKey's PIV, a PIV smart card or another PKCS#11 token (**Add Certificates** with the PIN).
    No module needs choosing: with the module field left empty, Picacho tries the standard OpenSC (`opensc-pkcs11`) and Yubico (`libykcs11`) modules wherever their installers and the system's packages put them (Linux's library folders and those p11-kit's system configuration names, Flatpak's `/app/lib`, NixOS, Homebrew and MacPorts, Program Files), then PIV cards themselves over the smart card service with no module installed (certificates of the authentication, signature, key management, card authentication and retired slots;
    RSA 1024 to 4096 bits, EC P-256 and P-384), the first that finds certificates for an email address.
    A wrong PIN stops there, so it costs one try only; a PIV PIN that isn't 6 to 8 characters isn't sent at all.
    Only one key is ever sent the PIN at a time: keys whose certificates are added already are passed over without it (each module's view of the same YubiKey too), so with two keys connected, **Add Certificates** adds the first new one, and again (with that key's PIN) the next.
    A module's path is entered only for another kind of token (an HSM, another vendor's card).
    The private key stays on the key, which signs and decrypts; only its certificate is kept.
    A card's certificate is found among your keys, at the card's URL, or on keys.openpgp.org by the card's fingerprints;
    otherwise import it first. The PIN, entered in Settings or above a message encrypted to the key (**Unlock**), is kept in memory only until unused for 30 minutes, **Lock**, or Picacho locks;
    each wrong PIN counts toward the key blocking it, and the card says how many tries are left.
    A key that wants a touch blinks while signing or decrypting. OpenPGP cards and PIV cards without a module need the system's smart card service (pcsc-lite's pcscd on Linux;
    a Flatpak needs `--socket=pcsc`). Card keys aren't renewed or given revocation certificates here (their secret part is on the card);
    drafts are sealed to them as to any key of yours.
  - On phones and tablets: a key plugged into the USB-C port (Android's USB host, asking permission for it once;
    an iPhone's or iPad's USB-C through the system's smart card support, in builds signed with Apple's smart card entitlement, which Apple grants on request: `PICACHO_IOS_SMARTCARD=1` with `scripts/bundle-ios.sh`;
    other builds use keys held to the iPhone only, and iPads none) or held to the phone (NFC: flat against the back of an Android phone, near the top of an iPhone, which shows its own sheet;
    iPads have no NFC). No module is loaded: OpenPGP cards and PIV cards are read directly, and **Add Certificates** has no module field.
    A key is asked for only while you wait on it: **Find Security Keys**, **Add**, **Add Certificates**, **Unlock**, sending signed or encrypted mail, and **Read with Security Key** above a message encrypted to it (a key unlocked but not at hand: hold it to the phone or plug it in, and the message is read).
    An Android phone shows what to do, with **Cancel**, until the key is there or 45 seconds pass;
    a key held to the phone is used for a few seconds more, so the message is read at once after unlocking.
    Nothing reads a key in the background (notifications, summaries, search). Plugged-in keys must exchange whole APDUs over USB (CCID), as YubiKey, Nitrokey, Gnuk, SoloKeys and Token2 keys do;
    other card readers are refused.
  - Drafts marked Encrypt are uploaded to the server's Drafts sealed to your own key: OpenPGP drafts to your OpenPGP key (the subject hidden too when chosen), S/MIME drafts to your certificate. They open on other devices with the same key or certificate. Drafts without a key or certificate of yours to seal them with stay on this device.
- **Share your public key** (Settings → Encryption): save armored keys, **Publish on keys.openpgp.org** (which emails each address a confirmation link before listing it), **Publish on Keyserver…** for an HKP (`https://`/`hkps://`) keyserver, `keyserver.ubuntu.com` unless another is typed (after a confirmation: such servers list every address on the key at once, without asking, and can't remove it), or **Export for WKD…**, which writes a folder per domain holding `.well-known/openpgpkey/hu/…` and `policy` (the direct method) to put in that domain's web root;
  each address's file has only that address's user ID.
- OpenPGP keys found automatically aren't verified by anyone: they are whatever the domain, keyserver or sender's mail offered.
  They're marked "not checked" in Settings → Encryption until you check them: **Check…** shows the key's fingerprint, grouped to read out and as an `OPENPGP4FPR:` QR code, and **Compare** takes the fingerprint its owner gave you (pasted from anywhere;
  the whole 40 characters must match, spaces, colons and case aside), marking it checked when it matches and warning when it doesn't.
  **They Match** marks it after comparing in person. Your own key's **Show** displays yours the same way, for others to check.
  The "Message sent" notice names the recipients encrypted to with unchecked keys.
  Protected headers cover the subject, In-Reply-To, References, Reply-To and Keywords;
  From, To, Cc and Date stay outside, since delivery needs them.
- **Hide calendar and address book names** (Settings → Accounts, on a zero-access Pinal Mail account whose calendars or contacts are used here): seals their names and colors on this device, so Pinal's servers can't read them.
  Names already sealed stay sealed when it's turned off.
