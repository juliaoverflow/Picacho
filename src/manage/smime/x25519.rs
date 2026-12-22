//! RFC 8418: X25519 (and X448) key agreement for EnvelopedData and
//! AuthEnvelopedData. OpenSSL's CMS_encrypt takes such a certificate but
//! writes a recipient info with no key derivation or algorithms in it (as
//! of 4.1), so those recipients are written and read here, and all others
//! by OpenSSL.
use super::der;
use super::keys::Algorithm;
use super::token::{self, Hash, PrivateOps};
use anyhow::{Context as _, Result, bail, ensure};
use openssl::asn1::Asn1Time;
use openssl::cipher::CipherRef;
use openssl::cipher_ctx::{CipherCtx, CipherCtxFlags};
use openssl::derive::Deriver;
use openssl::pkey::{HasPublic, Id, PKey, PKeyRef, Private};
use openssl::stack::{Stack, StackRef};
use openssl::symm::Cipher;
use openssl::x509::X509;
use zeroize::Zeroizing;

/// `[2]`, constructed.
const CONTEXT_2: u8 = 0xa2;

/// RFC 8418 §7: dhSinglePass-stdDH-hkdf-sha256-scheme and -sha512-scheme,
/// 1.2.840.113549.1.9.16.3.19 and 21.
const HKDF_SHA256_SCHEME: &[u8] = &[
    0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x09, 0x10, 0x03, 0x13,
];
const HKDF_SHA512_SCHEME: &[u8] = &[
    0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x09, 0x10, 0x03, 0x15,
];
/// RFC 3565 §2.3.2: id-aes128-wrap and id-aes256-wrap.
const AES128_WRAP: &[u8] = &[0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x01, 0x05];
const AES256_WRAP: &[u8] = &[0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x01, 0x2d];

/// RFC 8418 §8: the SMIMECapabilities for X25519 with HKDF and SHA-256, the
/// scheme's parameter naming the key wrap.
pub(super) fn capabilities() -> [Vec<u8>; 2] {
    [AES256_WRAP, AES128_WRAP].map(|wrap| {
        der::encode(
            der::SEQUENCE,
            &[
                &der::oid(HKDF_SHA256_SCHEME),
                &der::encode(der::SEQUENCE, &[&der::oid(wrap)]),
            ],
        )
    })
}

/// A private key kept here, for key agreement: EC, X25519 or X448.
pub(super) struct AgreementKey<'a>(pub &'a PKeyRef<Private>);

impl PrivateOps for AgreementKey<'_> {
    fn sign(&self, _: &[u8]) -> Result<Vec<u8>> {
        bail!("a key agreement key doesn't sign")
    }
    fn rsa_decrypt(&self, _: &[u8], _: Option<Hash>) -> Result<Vec<u8>> {
        bail!("a key agreement key doesn't decrypt")
    }
    fn ecdh(&self, point: &[u8]) -> Result<Vec<u8>> {
        let peer = match self.0.id() {
            // The length is checked: 32 octets for X25519, 56 for X448.
            id @ (Id::X25519 | Id::X448) => PKey::public_key_from_raw_bytes(point, id)?,
            _ => {
                let own = self.0.ec_key()?;
                let mut ctx = openssl::bn::BigNumContext::new()?;
                let point = openssl::ec::EcPoint::from_bytes(own.group(), point, &mut ctx)?;
                PKey::from_ec_key(openssl::ec::EcKey::from_public_key(own.group(), &point)?)?
            }
        };
        let mut deriver = Deriver::new(self.0)?;
        deriver.set_peer(&peer)?;
        // RFC 8418 §2: an all-zero secret (a peer's key of small order) is
        // refused, which OpenSSL does.
        Ok(deriver.derive_to_vec()?)
    }
}

/// RFC 8418 §2.2: the key-encryption key, HKDF over the shared secret with
/// the ukm, where there is one, as its salt.
pub(super) fn hkdf(
    hash: Hash,
    secret: &[u8],
    ukm: Option<&[u8]>,
    info: &[u8],
    len: usize,
) -> Result<Zeroizing<Vec<u8>>> {
    let mut out = Zeroizing::new(vec![0; len]);
    let mut ctx = openssl::pkey_ctx::PkeyCtx::new_id(Id::HKDF)?;
    ctx.derive_init()?;
    ctx.set_hkdf_md(match hash {
        Hash::Sha1 => openssl::md::Md::sha1(),
        Hash::Sha256 => openssl::md::Md::sha256(),
        Hash::Sha384 => openssl::md::Md::sha384(),
        Hash::Sha512 => openssl::md::Md::sha512(),
    })?;
    ctx.set_hkdf_key(secret)?;
    if let Some(ukm) = ukm {
        ctx.set_hkdf_salt(ukm)?;
    }
    ctx.add_hkdf_info(info)?;
    ctx.derive(Some(&mut out))?;
    Ok(out)
}

/// RFC 5753 §7.2: the DER ECC-CMS-SharedInfo for a key of `bits` for the
/// key wrap `wrap` (an OID's content octets, AES's: no parameters).
pub(super) fn shared_info(wrap: &[u8], ukm: Option<&[u8]>, bits: u32) -> Vec<u8> {
    let mut parts = der::encode(der::SEQUENCE, &[&der::oid(wrap)]);
    if let Some(ukm) = ukm {
        parts.extend(der::encode(
            der::CONTEXT_0,
            &[&der::encode(der::OCTET_STRING, &[ukm])],
        ));
    }
    parts.extend(der::encode(
        CONTEXT_2,
        &[&der::encode(der::OCTET_STRING, &[&bits.to_be_bytes()])],
    ));
    der::encode(der::SEQUENCE, &[&parts])
}

/// AES key wrap (RFC 3394) with `kek`. Through a cipher context, which
/// OpenSSL wipes: `openssl::aes::AesKey` leaves its key schedule behind.
fn wrap_context(kek: &[u8]) -> Result<(CipherCtx, &'static CipherRef)> {
    use openssl::cipher::Cipher;
    let cipher = match kek.len() {
        16 => Cipher::aes_128_wrap(),
        24 => Cipher::aes_192_wrap(),
        32 => Cipher::aes_256_wrap(),
        _ => bail!("a bad key-encryption key"),
    };
    let mut ctx = CipherCtx::new()?;
    ctx.set_flags(CipherCtxFlags::FLAG_WRAP_ALLOW);
    Ok((ctx, cipher))
}

fn wrap(kek: &[u8], key: &[u8]) -> Result<Vec<u8>> {
    let (mut ctx, cipher) = wrap_context(kek)?;
    ctx.encrypt_init(Some(cipher), Some(kek), None)?;
    let mut out = vec![0; key.len() + 8];
    let len = ctx.cipher_update(key, Some(&mut out))?;
    ensure!(len == out.len(), "the key couldn't be wrapped");
    Ok(out)
}

pub(super) fn unwrap(kek: &[u8], wrapped: &[u8]) -> Result<Zeroizing<Vec<u8>>> {
    ensure!(
        wrapped.len() >= 24 && wrapped.len().is_multiple_of(8),
        "a wrapped key of the wrong length"
    );
    let (mut ctx, cipher) = wrap_context(kek)?;
    ctx.decrypt_init(Some(cipher), Some(kek), None)?;
    let mut out = Zeroizing::new(vec![0; wrapped.len()]);
    let len = ctx
        .cipher_update(wrapped, Some(&mut out))
        .map_err(|_| anyhow::anyhow!("the key couldn't be unwrapped"))?;
    out.truncate(len);
    Ok(out)
}

/// A KeyAgreeRecipientInfo (RFC 8418 §3.2) giving `cert`, an X25519 or
/// X448 one, the content key `cek`: an ephemeral key of its own, HKDF, and
/// AES-256 key wrap. `ukm` is optional (§3.2) and adds nothing where the
/// ephemeral key is never used twice (§9), so mail is sent without: Bouncy
/// Castle (1.86) leaves it out of the HKDF's salt, and couldn't read it.
pub(super) fn recipient_info(cert: &X509, cek: &[u8], ukm: Option<&[u8]>) -> Result<Vec<u8>> {
    let algorithm = Algorithm::of(cert);
    let (id, scheme, hash) = match algorithm {
        // RFC 8551 §2.3: X25519 with HKDF-256.
        Algorithm::X25519 => (Id::X25519, HKDF_SHA256_SCHEME, Hash::Sha256),
        Algorithm::X448 => (Id::X448, HKDF_SHA512_SCHEME, Hash::Sha512),
        _ => bail!("not an X25519 or X448 certificate"),
    };
    let ephemeral = {
        let mut ctx = openssl::pkey_ctx::PkeyCtx::new_id(id)?;
        ctx.keygen_init()?;
        ctx.keygen()?
    };
    let theirs = cert.public_key()?.raw_public_key()?;
    let secret = Zeroizing::new(AgreementKey(&ephemeral).ecdh(&theirs)?);
    let info = shared_info(AES256_WRAP, ukm, 256);
    let kek = hkdf(hash, &secret, ukm, &info, 32)?;
    let wrapped = wrap(&kek, cek)?;

    let encoded = cert.to_der()?;
    let (issuer, serial) = der::issuer_and_serial(&encoded).map_err(|e| anyhow::anyhow!("{e}"))?;
    let originator = der::encode(
        der::CONTEXT_1,
        &[
            &der::encode(der::SEQUENCE, &[&der::oid(algorithm.oid())]),
            &der::encode(der::BIT_STRING, &[&[0], &ephemeral.raw_public_key()?]),
        ],
    );
    let ukm =
        ukm.map(|ukm| der::encode(der::CONTEXT_1, &[&der::encode(der::OCTET_STRING, &[ukm])]));
    Ok(der::encode(
        der::CONTEXT_1,
        &[
            &der::unsigned_integer(&[3]),
            &der::encode(der::CONTEXT_0, &[&originator]),
            ukm.as_deref().unwrap_or_default(),
            &der::encode(
                der::SEQUENCE,
                &[
                    &der::oid(scheme),
                    &der::encode(der::SEQUENCE, &[&der::oid(AES256_WRAP)]),
                ],
            ),
            &der::encode(
                der::SEQUENCE,
                &[&der::encode(
                    der::SEQUENCE,
                    &[
                        &der::encode(
                            der::SEQUENCE,
                            &[issuer, &der::encode(der::INTEGER, &[serial])],
                        ),
                        &der::encode(der::OCTET_STRING, &[&wrapped]),
                    ],
                )],
            ),
        ],
    ))
}

pub(super) fn ephemeral_ec() -> Result<PKey<Private>> {
    let group = openssl::ec::EcGroup::from_curve_name(openssl::nid::Nid::X9_62_PRIME256V1)?;
    Ok(PKey::from_ec_key(openssl::ec::EcKey::generate(&group)?)?)
}

/// A certificate for `key`, only to hand it to OpenSSL's CMS functions,
/// which take keys in certificates. It never leaves this process.
pub(super) fn throwaway_certificate<T: HasPublic>(
    key: &PKeyRef<T>,
    signer: &PKeyRef<Private>,
) -> Result<X509> {
    let mut serial = openssl::bn::BigNum::new()?;
    serial.rand(128, openssl::bn::MsbOption::ONE, false)?;
    let mut name = openssl::x509::X509NameBuilder::new()?;
    name.append_entry_by_text("CN", "throwaway")?;
    let name = name.build();
    let mut b = X509::builder()?;
    b.set_version(2)?;
    let serial = serial.to_asn1_integer()?;
    b.set_serial_number(&serial)?;
    b.set_subject_name(&name)?;
    b.set_issuer_name(&name)?;
    b.set_pubkey(key)?;
    let (from, until) = (Asn1Time::days_from_now(0)?, Asn1Time::days_from_now(1)?);
    b.set_not_before(&from)?;
    b.set_not_after(&until)?;
    b.sign(signer, openssl::hash::MessageDigest::sha256())?;
    Ok(b.build())
}

/// `content` encrypted to `recipients`, some of them X25519 or X448, as a
/// DER ContentInfo. OpenSSL encrypts it to the others and to a throwaway EC
/// key; the content key read back with that key is then given to the X25519
/// ones, and the throwaway key's recipient info left out of the message.
fn encrypt_mixed(recipients: &StackRef<X509>, content: &[u8], cipher: Cipher) -> Result<Vec<u8>> {
    let bad = |e: der::Error| anyhow::anyhow!("{e}");
    let throwaway_key = ephemeral_ec()?;
    let throwaway = throwaway_certificate(&throwaway_key, &throwaway_key)?;
    let throwaway_der = throwaway.to_der()?;
    let mut by_openssl = Stack::new()?;
    let mut here: Vec<X509> = Vec::new();
    for cert in recipients {
        if Algorithm::of(cert).montgomery() {
            here.push(cert.to_owned());
        } else {
            by_openssl.push(cert.to_owned())?;
        }
    }
    by_openssl.push(throwaway.clone())?;
    let encrypted = openssl::cms::CmsContentInfo::encrypt(
        &by_openssl,
        content,
        cipher,
        openssl::cms::CMSOptions::BINARY,
    )?
    .to_der()?;

    let (kind, enveloped) = der::content_info(&encrypted).map_err(bad)?;
    let mut fields = enveloped.children().map_err(bad)?;
    let mut out: Vec<Vec<u8>> = Vec::new();
    let mut given = false;
    while !fields.is_empty() {
        let field = fields.read().map_err(bad)?;
        // EnvelopedData and AuthEnvelopedData have one SET: recipientInfos.
        // Their version stays right: it was counted with the throwaway's
        // KeyAgreeRecipientInfo, the same kind as those that replace it.
        if field.tag != der::SET || given {
            out.push(field.raw.to_vec());
            continue;
        }
        let mut infos: Vec<Vec<u8>> = Vec::new();
        let mut cek = None;
        let mut each = field.children().map_err(bad)?;
        while !each.is_empty() {
            let info = each.read().map_err(bad)?;
            let ours = if info.tag == der::CONTEXT_1 {
                let ops = AgreementKey(&throwaway_key);
                token::agreed_key(&info, &throwaway_der, &throwaway, &ops)?
            } else {
                None
            };
            match ours {
                Some(key) => cek = Some(key),
                None => infos.push(info.raw.to_vec()),
            }
        }
        let cek = cek.context("OpenSSL left a recipient out")?;
        ensure!(cek.len() == 32, "a content key of the wrong length");
        for cert in &here {
            infos.push(recipient_info(cert, &cek, None)?);
        }
        out.push(der::set_of(&infos));
        given = true;
    }
    ensure!(given, "no recipients in OpenSSL's message");
    let parts: Vec<&[u8]> = out.iter().map(Vec::as_slice).collect();
    Ok(der::encode(
        der::SEQUENCE,
        &[
            &der::oid(kind),
            &der::encode(der::CONTEXT_0, &[&der::encode(der::SEQUENCE, &parts)]),
        ],
    ))
}

/// `content` encrypted to `recipients` with the AES-256 `cipher`, as a DER
/// ContentInfo: by OpenSSL, X25519 and X448 recipients here.
pub(super) fn encrypt(
    recipients: &StackRef<X509>,
    content: &[u8],
    cipher: Cipher,
) -> Result<Vec<u8>> {
    ensure!(!recipients.is_empty(), "no one to encrypt to");
    if recipients.iter().any(|c| Algorithm::of(c).montgomery()) {
        return encrypt_mixed(recipients, content, cipher);
    }
    Ok(openssl::cms::CmsContentInfo::encrypt(
        recipients,
        content,
        cipher,
        openssl::cms::CMSOptions::BINARY,
    )?
    .to_der()?)
}
