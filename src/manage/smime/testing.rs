//! Certificates, lists, OCSP answers and timestamps made up for tests, by
//! authorities of their own and dated as a test needs them.
use super::{der, oids};
use openssl::asn1::{Asn1Integer, Asn1Object, Asn1OctetString, Asn1Time};
use openssl::bn::BigNum;
use openssl::hash::{MessageDigest, hash};
use openssl::nid::Nid;
use openssl::pkey::{PKey, Private};
use openssl::x509::{X509, X509Extension, X509Name, X509NameBuilder};
use std::sync::atomic::{AtomicU32, Ordering};

pub(crate) const DAY: i64 = 86_400;

/// A certificate and its key.
#[derive(Clone)]
pub(crate) struct Party {
    pub certificate: X509,
    pub key: PKey<Private>,
}

/// How a certificate is made; its dates and what it is for.
#[derive(Clone)]
pub(crate) struct Kind<'a> {
    pub from: i64,
    pub to: i64,
    pub authority: bool,
    /// Extended key usages, by OID, critical.
    pub purposes: &'a [&'a str],
    pub lists: &'a [&'a str],
    pub responders: &'a [String],
    /// A key it shares with another certificate.
    pub key: Option<PKey<Private>>,
    /// Other extensions: OID, critical and value.
    pub more: Vec<(&'a str, bool, Vec<u8>)>,
}

pub(crate) const TIMESTAMPING: &str = "1.3.6.1.5.5.7.3.8";
pub(crate) const OCSP_SIGNING: &str = "1.3.6.1.5.5.7.3.9";

impl Default for Kind<'_> {
    fn default() -> Self {
        Self {
            from: 1_700_000_000,
            to: 2_800_000_000,
            authority: false,
            purposes: &[],
            lists: &[],
            responders: &[],
            key: None,
            more: Vec::new(),
        }
    }
}

pub(crate) fn key() -> PKey<Private> {
    let group = openssl::ec::EcGroup::from_curve_name(Nid::X9_62_PRIME256V1).unwrap();
    PKey::from_ec_key(openssl::ec::EcKey::generate(&group).unwrap()).unwrap()
}

fn name(common: &str) -> X509Name {
    let mut n = X509NameBuilder::new().unwrap();
    n.append_entry_by_nid(Nid::COUNTRYNAME, "EE").unwrap();
    n.append_entry_by_nid(Nid::ORGANIZATIONNAME, "Picacho Tests")
        .unwrap();
    n.append_entry_by_nid(Nid::COMMONNAME, common).unwrap();
    n.build()
}

fn uri(uri: &str) -> Vec<u8> {
    der::encode(0x86, &[uri.as_bytes()])
}

fn seq(parts: &[&[u8]]) -> Vec<u8> {
    der::encode(der::SEQUENCE, parts)
}

/// An OID's content octets.
pub(crate) fn oid(dotted: &str) -> Vec<u8> {
    Asn1Object::from_str(dotted).unwrap().as_slice().to_vec()
}

impl Party {
    /// `common`'s certificate by `by`, or by itself.
    pub fn new(common: &str, by: Option<&Self>, kind: &Kind<'_>) -> Self {
        static SERIAL: AtomicU32 = AtomicU32::new(1);
        let key = kind.key.clone().unwrap_or_else(key);
        let mut b = X509::builder().unwrap();
        b.set_version(2).unwrap();
        let serial = BigNum::from_u32(SERIAL.fetch_add(1, Ordering::Relaxed)).unwrap();
        b.set_serial_number(&Asn1Integer::from_bn(&serial).unwrap())
            .unwrap();
        let subject = name(common);
        b.set_subject_name(&subject).unwrap();
        b.set_issuer_name(by.map_or(&*subject, |b| b.certificate.subject_name()))
            .unwrap();
        b.set_pubkey(&key).unwrap();
        b.set_not_before(&Asn1Time::from_unix(kind.from).unwrap())
            .unwrap();
        b.set_not_after(&Asn1Time::from_unix(kind.to).unwrap())
            .unwrap();
        let mut add = |oid: &str, critical: bool, value: &[u8]| {
            let oid = Asn1Object::from_str(oid).unwrap();
            let value = Asn1OctetString::new_from_bytes(value).unwrap();
            b.append_extension(X509Extension::new_from_der(&oid, critical, &value).unwrap())
                .unwrap();
        };
        // basicConstraints and keyUsage: keyCertSign and cRLSign, or
        // digitalSignature and nonRepudiation.
        let ca: &[u8] = if kind.authority { &[1, 1, 0xff] } else { &[] };
        add("2.5.29.19", true, &seq(&[ca]));
        let usage: &[u8] = if kind.authority {
            &[1, 0x06]
        } else {
            &[6, 0xc0]
        };
        add("2.5.29.15", true, &der::encode(der::BIT_STRING, &[usage]));
        if !kind.purposes.is_empty() {
            let purposes: Vec<Vec<u8>> = kind.purposes.iter().map(|p| der::oid(&oid(p))).collect();
            let parts: Vec<&[u8]> = purposes.iter().map(Vec::as_slice).collect();
            add("2.5.29.37", true, &seq(&parts));
        }
        for list in kind.lists {
            let full = der::encode(der::CONTEXT_0, &[&uri(list)]);
            add(
                "2.5.29.31",
                false,
                &seq(&[&seq(&[&der::encode(der::CONTEXT_0, &[&full])])]),
            );
        }
        if !kind.responders.is_empty() {
            let each: Vec<Vec<u8>> = kind
                .responders
                .iter()
                .map(|r| seq(&[&der::oid(&oid("1.3.6.1.5.5.7.48.1")), &uri(r)]))
                .collect();
            let parts: Vec<&[u8]> = each.iter().map(Vec::as_slice).collect();
            add("1.3.6.1.5.5.7.1.1", false, &seq(&parts));
        }
        for (oid, critical, value) in &kind.more {
            add(oid, *critical, value);
        }
        b.sign(by.map_or(&key, |b| &b.key), MessageDigest::sha256())
            .unwrap();
        Self {
            certificate: b.build(),
            key,
        }
    }

    pub fn der(&self) -> Vec<u8> {
        self.certificate.to_der().unwrap()
    }

    /// A signature over `data` as X.509 and CMS have it, with its
    /// algorithm: ecdsa-with-SHA256.
    fn signs(&self, data: &[u8]) -> (Vec<u8>, Vec<u8>) {
        let mut s = openssl::sign::Signer::new(MessageDigest::sha256(), &self.key).unwrap();
        s.update(data).unwrap();
        (
            seq(&[&der::oid(oids::ECDSA_SHA256)]),
            s.sign_to_vec().unwrap(),
        )
    }

    /// Something signed the way certificates, lists and OCSP answers are.
    fn sealed(&self, data: &[u8], after: &[u8]) -> Vec<u8> {
        let (algorithm, signature) = self.signs(data);
        let bits = der::encode(der::BIT_STRING, &[&[0], &signature]);
        seq(&[data, &algorithm, &bits, after])
    }

    /// Its list of `revoked` certificates, each with when it was, issued at
    /// `at` for 30 days; `extensions` are more of them, OID and value.
    pub fn list(&self, at: i64, revoked: &[(&X509, i64)], extensions: &[(&str, &[u8])]) -> Vec<u8> {
        let entries: Vec<Vec<u8>> = revoked
            .iter()
            .map(|(c, when)| {
                let encoded = c.to_der().unwrap();
                let (_, serial) = der::issuer_and_serial(&encoded).unwrap();
                seq(&[&der::encode(der::INTEGER, &[serial]), &time(*when)])
            })
            .collect();
        let entries: Vec<&[u8]> = entries.iter().map(Vec::as_slice).collect();
        let extensions: Vec<Vec<u8>> = extensions
            .iter()
            .map(|(id, value)| {
                seq(&[
                    &der::oid(&oid(id)),
                    &der::encode(der::OCTET_STRING, &[value]),
                ])
            })
            .collect();
        let extensions: Vec<&[u8]> = extensions.iter().map(Vec::as_slice).collect();
        let subject = self.certificate.subject_name().to_der().unwrap();
        let mut parts = vec![
            der::encode(der::INTEGER, &[&[1]]),
            seq(&[&der::oid(oids::ECDSA_SHA256)]),
            subject,
            time(at),
            time(at + 30 * DAY),
        ];
        if !entries.is_empty() {
            parts.push(seq(&entries));
        }
        if !extensions.is_empty() {
            parts.push(der::encode(der::CONTEXT_0, &[&seq(&extensions)]));
        }
        let parts: Vec<&[u8]> = parts.iter().map(Vec::as_slice).collect();
        self.sealed(&seq(&parts), &[])
    }
}

impl Party {
    /// A timestamp (RFC 3161) of `over`, made at `at`, with these
    /// certificates and lists in it.
    pub fn stamp(&self, at: i64, over: &[u8], certificates: &[&X509], lists: &[&[u8]]) -> Vec<u8> {
        let tst = oid("1.2.840.113549.1.9.16.1.4");
        let digest = seq(&[&der::oid(oids::SHA256)]);
        let info = seq(&[
            &der::encode(der::INTEGER, &[&[1]]),
            &der::oid(&oid("1.2.3.4")),
            &seq(&[&digest, &der::encode(der::OCTET_STRING, &[&sha256(over)])]),
            &der::encode(der::INTEGER, &[&[1]]),
            &time(at),
        ]);
        let attribute =
            |kind: &[u8], value: &[u8]| seq(&[&der::oid(kind), &der::encode(der::SET, &[value])]);
        let attributes = [
            attribute(oids::CONTENT_TYPE, &der::oid(&tst)),
            attribute(
                oids::MESSAGE_DIGEST,
                &der::encode(der::OCTET_STRING, &[&sha256(&info)]),
            ),
        ];
        let attributes = der::set_of(&attributes);
        let (algorithm, signature) = self.signs(&attributes);
        let mut implicit = attributes;
        implicit[0] = der::CONTEXT_0;
        let encoded = self.der();
        let (issuer, serial) = der::issuer_and_serial(&encoded).unwrap();
        let signer = seq(&[
            &der::encode(der::INTEGER, &[&[1]]),
            &seq(&[issuer, &der::encode(der::INTEGER, &[serial])]),
            &digest,
            &implicit,
            &algorithm,
            &der::encode(der::OCTET_STRING, &[&signature]),
        ]);
        let mut all = vec![encoded.clone()];
        all.extend(certificates.iter().map(|c| c.to_der().unwrap()));
        let all: Vec<&[u8]> = all.iter().map(Vec::as_slice).collect();
        let content = der::encode(der::CONTEXT_0, &[&der::encode(der::OCTET_STRING, &[&info])]);
        let mut fields = vec![
            der::encode(der::INTEGER, &[&[3]]),
            der::encode(der::SET, &[&digest]),
            seq(&[&der::oid(&tst), &content]),
            der::encode(der::CONTEXT_0, &all),
        ];
        if !lists.is_empty() {
            fields.push(der::encode(der::CONTEXT_1, lists));
        }
        fields.push(der::encode(der::SET, &[&signer]));
        let fields: Vec<&[u8]> = fields.iter().map(Vec::as_slice).collect();
        seq(&[
            &der::oid(der::SIGNED_DATA),
            &der::encode(der::CONTEXT_0, &[&seq(&fields)]),
        ])
    }
}

/// A GeneralizedTime.
pub(crate) fn time(at: i64) -> Vec<u8> {
    let at = chrono::DateTime::from_timestamp(at, 0).unwrap();
    der::encode(
        der::GENERALIZED_TIME,
        &[at.format("%Y%m%d%H%M%SZ").to_string().as_bytes()],
    )
}

/// SHA-256, for what tests sign.
pub(crate) fn sha256(data: &[u8]) -> Vec<u8> {
    hash(MessageDigest::sha256(), data).unwrap().to_vec()
}
