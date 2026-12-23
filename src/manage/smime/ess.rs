//! RFC 8550 §4.2: a signer's certificate is the one its signingCertificate
//! (RFC 2634 §5.4) or signingCertificateV2 (RFC 5035 §3) attribute names,
//! where it has one. The attribute is signed, so a certificate swapped in
//! for the one the signer chose, with the same issuer and serial or key
//! id, doesn't pass for theirs.
use super::der;
use openssl::hash::MessageDigest;
use openssl::x509::X509Ref;

/// 1.2.840.113549.1.9.16.2.12 and 1.2.840.113549.1.9.16.2.47.
const SIGNING_CERTIFICATE: &[u8] = &[
    0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x09, 0x10, 0x02, 0x0c,
];
const SIGNING_CERTIFICATE_V2: &[u8] = &[
    0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x09, 0x10, 0x02, 0x2f,
];

/// What a SignerInfo's signed attributes say of its certificate.
#[derive(PartialEq, Eq)]
pub(super) enum Named {
    /// Neither attribute: the SignerIdentifier alone names it.
    Nothing,
    /// The certificate's hash, by this digest.
    Hash(MessageDigest, Vec<u8>),
    /// An attribute that can't be read, or a hash not known here: no
    /// certificate can be told to be the one.
    Unreadable,
}

impl Named {
    /// Whether `cert` may be the signer's certificate.
    pub fn allows(&self, cert: &X509Ref) -> bool {
        match self {
            Self::Nothing => true,
            Self::Hash(digest, hash) => cert
                .digest(*digest)
                .is_ok_and(|d| d.as_ref() == hash.as_slice()),
            Self::Unreadable => false,
        }
    }
}

fn digest_of(oid: &[u8]) -> Option<MessageDigest> {
    const SHA1: &[u8] = &[0x2b, 0x0e, 0x03, 0x02, 0x1a];
    const SHA2: &[u8] = &[0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02];
    match oid {
        SHA1 => Some(MessageDigest::sha1()),
        [prefix @ .., last] if prefix == SHA2 => match last {
            1 => Some(MessageDigest::sha256()),
            2 => Some(MessageDigest::sha384()),
            3 => Some(MessageDigest::sha512()),
            _ => None,
        },
        _ => None,
    }
}

/// The certificate a SignerInfo's signed attributes name. Version 2 wins
/// where both are given (RFC 5035 §3 lets a signer send both).
pub(super) fn named(signer_info: &der::Tlv<'_>) -> Named {
    let (mut v1, mut v2) = (None, None);
    let found = (|| -> Option<()> {
        let mut fields = signer_info.children().ok()?;
        fields.read_tag(der::INTEGER).ok()?;
        fields.read().ok()?;
        fields.read_tag(der::SEQUENCE).ok()?;
        let Some(attributes) = fields.optional(der::CONTEXT_0).ok()? else {
            return Some(());
        };
        let mut attributes = attributes.children().ok()?;
        while !attributes.is_empty() {
            let mut attribute = attributes.read_tag(der::SEQUENCE).ok()?.children().ok()?;
            let kind = attribute.read_tag(der::OID).ok()?.value;
            let values = attribute.read_tag(der::SET).ok()?;
            if kind == SIGNING_CERTIFICATE {
                v1 = Some(first_cert_id(&values, false));
            } else if kind == SIGNING_CERTIFICATE_V2 {
                v2 = Some(first_cert_id(&values, true));
            }
        }
        Some(())
    })();
    if found.is_none() {
        return Named::Unreadable;
    }
    match v2.or(v1) {
        None => Named::Nothing,
        Some(Some((digest, hash))) => Named::Hash(digest, hash),
        Some(None) => Named::Unreadable,
    }
}

/// The first ESSCertID(v2) of a SigningCertificate(V2) attribute's value:
/// the one RFC 2634 §5.4 and RFC 5035 §3 say is the signer's.
fn first_cert_id(values: &der::Tlv<'_>, v2: bool) -> Option<(MessageDigest, Vec<u8>)> {
    let mut values = values.children().ok()?;
    let mut signing_certificate = values.read_tag(der::SEQUENCE).ok()?.children().ok()?;
    let mut certs = signing_certificate
        .read_tag(der::SEQUENCE)
        .ok()?
        .children()
        .ok()?;
    let mut id = certs.read_tag(der::SEQUENCE).ok()?.children().ok()?;
    // ESSCertIDv2's hashAlgorithm is SHA-256 unless given; ESSCertID's
    // hash is always SHA-1.
    let digest = if v2 && id.peek_tag() == Some(der::SEQUENCE) {
        let mut algorithm = id.read_tag(der::SEQUENCE).ok()?.children().ok()?;
        digest_of(algorithm.read_tag(der::OID).ok()?.value)?
    } else if v2 {
        MessageDigest::sha256()
    } else {
        MessageDigest::sha1()
    };
    let hash = id.read_tag(der::OCTET_STRING).ok()?.value.to_vec();
    (hash.len() == digest.size()).then_some((digest, hash))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn signer_info(attributes: &[Vec<u8>]) -> Vec<u8> {
        let sid = der::encode(0x80, &[b"key"]);
        let digest = der::encode(
            der::SEQUENCE,
            &[&der::oid(&[
                0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x01,
            ])],
        );
        let attrs: Vec<&[u8]> = attributes.iter().map(Vec::as_slice).collect();
        der::encode(
            der::SEQUENCE,
            &[
                &[0x02, 0x01, 0x03],
                &sid,
                &digest,
                &der::encode(der::CONTEXT_0, &attrs),
            ],
        )
    }

    fn attribute(kind: &[u8], cert_id: &[u8]) -> Vec<u8> {
        let certs = der::encode(der::SEQUENCE, &[cert_id]);
        let value = der::encode(der::SEQUENCE, &[&certs]);
        der::encode(
            der::SEQUENCE,
            &[&der::oid(kind), &der::encode(der::SET, &[&value])],
        )
    }

    fn named_in(attributes: &[Vec<u8>]) -> Named {
        let raw = signer_info(attributes);
        named(&der::single(&raw).unwrap())
    }

    #[test]
    fn signing_certificate_attributes_name_the_signers_certificate() {
        let pem = crate::sys::fs::read(format!(
            "{}/tests/fixtures/smime/ana.pem",
            env!("CARGO_MANIFEST_DIR")
        ))
        .unwrap();
        let ana = openssl::x509::X509::from_pem(&pem).unwrap();
        let bo = openssl::x509::X509::from_pem(
            &crate::sys::fs::read(format!(
                "{}/tests/fixtures/smime/bo.pem",
                env!("CARGO_MANIFEST_DIR")
            ))
            .unwrap(),
        )
        .unwrap();
        assert!(named_in(&[]) == Named::Nothing);

        let sha1 = ana.digest(MessageDigest::sha1()).unwrap();
        let v1 = attribute(
            SIGNING_CERTIFICATE,
            &der::encode(der::SEQUENCE, &[&der::encode(der::OCTET_STRING, &[&sha1])]),
        );
        let named = named_in(std::slice::from_ref(&v1));
        assert!(named.allows(&ana) && !named.allows(&bo));

        // Version 2: SHA-256 unless it says otherwise, and it wins.
        let sha256 = bo.digest(MessageDigest::sha256()).unwrap();
        let v2 = attribute(
            SIGNING_CERTIFICATE_V2,
            &der::encode(
                der::SEQUENCE,
                &[&der::encode(der::OCTET_STRING, &[&sha256])],
            ),
        );
        let named = named_in(&[v1.clone(), v2]);
        assert!(named.allows(&bo) && !named.allows(&ana));
        let sha512 = ana.digest(MessageDigest::sha512()).unwrap();
        let algorithm = der::encode(
            der::SEQUENCE,
            &[&der::oid(&[
                0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x03,
            ])],
        );
        let v2 = attribute(
            SIGNING_CERTIFICATE_V2,
            &der::encode(
                der::SEQUENCE,
                &[&algorithm, &der::encode(der::OCTET_STRING, &[&sha512])],
            ),
        );
        assert!(named_in(&[v2]).allows(&ana));

        // A hash of the wrong length, or by an unknown algorithm: none.
        let short = attribute(
            SIGNING_CERTIFICATE,
            &der::encode(der::SEQUENCE, &[&der::encode(der::OCTET_STRING, &[b"x"])]),
        );
        assert!(named_in(&[short]) == Named::Unreadable);
        let md5 = der::encode(
            der::SEQUENCE,
            &[&der::oid(&[0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x02, 0x05])],
        );
        let unknown = attribute(
            SIGNING_CERTIFICATE_V2,
            &der::encode(
                der::SEQUENCE,
                &[&md5, &der::encode(der::OCTET_STRING, &[&[0u8; 16]])],
            ),
        );
        assert!(!named_in(&[unknown]).allows(&ana));
    }
}
