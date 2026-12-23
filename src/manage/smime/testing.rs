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
        self.sealed_as(data, after, self.signs(data))
    }

    /// The same with SHA-1.
    fn sealed_sha1(&self, data: &[u8], after: &[u8]) -> Vec<u8> {
        let mut s = openssl::sign::Signer::new(MessageDigest::sha1(), &self.key).unwrap();
        s.update(data).unwrap();
        let algorithm = seq(&[&der::oid(&oid("1.2.840.10045.4.1"))]);
        self.sealed_as(data, after, (algorithm, s.sign_to_vec().unwrap()))
    }

    fn sealed_as(
        &self,
        data: &[u8],
        after: &[u8],
        (algorithm, signature): (Vec<u8>, Vec<u8>),
    ) -> Vec<u8> {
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
    /// An OCSP answer (RFC 6960) about `cert`, `issuer`'s, that was so at
    /// `at`: good, or revoked when `revoked` says.
    pub fn answer(&self, cert: &X509, issuer: &X509, at: i64, revoked: Option<i64>) -> Vec<u8> {
        self.answered(cert, issuer, at, revoked, false)
    }

    /// The same, signed with SHA-1.
    pub fn answer_sha1(&self, cert: &X509, issuer: &X509, at: i64) -> Vec<u8> {
        self.answered(cert, issuer, at, None, true)
    }

    fn answered(
        &self,
        cert: &X509,
        issuer: &X509,
        at: i64,
        revoked: Option<i64>,
        sha1_signed: bool,
    ) -> Vec<u8> {
        // As Picacho asks: SHA-1, with NULL parameters.
        let sha1 = seq(&[&der::oid(&oid("1.3.14.3.2.26")), &[der::NULL, 0]]);
        let hashed = |b: &[u8]| hash(MessageDigest::sha1(), b).unwrap().to_vec();
        let encoded = cert.to_der().unwrap();
        let (_, serial) = der::issuer_and_serial(&encoded).unwrap();
        let by = issuer.to_der().unwrap();
        let key = der::subject_key_bits(&by).unwrap();
        let octets = |b: &[u8]| der::encode(der::OCTET_STRING, &[b]);
        let id = seq(&[
            &sha1,
            &octets(&hashed(&issuer.subject_name().to_der().unwrap())),
            &octets(&hashed(key)),
            &der::encode(der::INTEGER, &[serial]),
        ]);
        let status = match revoked {
            Some(when) => der::encode(der::CONTEXT_1, &[&time(when)]),
            None => vec![0x80, 0],
        };
        let single = seq(&[&id, &status, &time(at)]);
        let name = self.certificate.subject_name().to_der().unwrap();
        let data = seq(&[
            &der::encode(der::CONTEXT_1, &[&name]),
            &time(at),
            &seq(&[&single]),
        ]);
        let certs = der::encode(der::CONTEXT_0, &[&seq(&[&self.der()])]);
        let basic = if sha1_signed {
            self.sealed_sha1(&data, &certs)
        } else {
            self.sealed(&data, &certs)
        };
        let kind = der::oid(&oid("1.3.6.1.5.5.7.48.1.1"));
        let bytes = der::encode(der::CONTEXT_0, &[&seq(&[&kind, &octets(&basic)])]);
        seq(&[&der::encode(0x0a, &[&[0]]), &bytes])
    }

    /// A timestamp (RFC 3161) of `over`, made at `at`, with these
    /// certificates and lists in it.
    pub fn stamp(&self, at: i64, over: &[u8], certificates: &[&X509], lists: &[&[u8]]) -> Vec<u8> {
        let info = seq(&[
            &der::encode(der::INTEGER, &[&[1]]),
            &der::oid(&oid("1.2.3.4")),
            &seq(&[
                &seq(&[&der::oid(oids::SHA256)]),
                &der::encode(der::OCTET_STRING, &[&sha256(over)]),
            ]),
            &der::encode(der::INTEGER, &[&[1]]),
            &time(at),
        ]);
        let tst = oid("1.2.840.113549.1.9.16.1.4");
        self.cms(&tst, &info, true, false, certificates, lists)
    }

    /// A detached CMS signature of `content`, its attributes sent and
    /// signed in DER's order or, as some signers do, the other way round.
    pub fn detached(&self, content: &[u8], reversed: bool) -> Vec<u8> {
        self.cms(oids::DATA, content, false, reversed, &[], &[])
    }

    /// `detached`, carrying `count` things that aren't certificates, and an
    /// archive timestamp whose index names as many hashes.
    pub fn crowded(&self, content: &[u8], count: u32) -> Vec<u8> {
        let plain = self.detached(content, false);
        let signed = der::SignedData::parse(&plain).unwrap();
        let signer = signed.signer_infos[0];
        let with = |junk: &[u8], attributes: &[u8]| {
            let signer = seq(&[signer.value, &der::encode(der::CONTEXT_1, &[attributes])]);
            let fields = seq(&[
                &der::encode(der::INTEGER, &[&[1]]),
                &der::encode(der::SET, &[&seq(&[&der::oid(oids::SHA256)])]),
                &seq(&[&der::oid(oids::DATA)]),
                &der::encode(der::CONTEXT_0, &[junk]),
                &der::encode(der::SET, &[&signer]),
            ]);
            seq(&[
                &der::oid(der::SIGNED_DATA),
                &der::encode(der::CONTEXT_0, &[&fields]),
            ])
        };
        let attribute = |kind: &str, value: &[u8]| {
            seq(&[&der::oid(&oid(kind)), &der::encode(der::SET, &[value])])
        };
        // RFC 5652 §10.2.2: other, of a format nobody knows.
        let each = |i: u32| {
            let number = der::encode(der::INTEGER, &[&(i | 1 << 24).to_be_bytes()]);
            der::encode(0xa3, &[&der::oid(&oid("1.2.3.4")), &number])
        };
        // Named from the last to the first, each is looked for the longest.
        let hashes: Vec<u8> = (0..count)
            .rev()
            .flat_map(|i| der::encode(der::OCTET_STRING, &[&sha256(&each(i))]))
            .collect();
        let index = seq(&[
            &seq(&[&der::oid(oids::SHA256)]),
            &seq(&[&hashes]),
            &seq(&[]),
            &seq(&[]),
        ]);
        let token = with(&self.der(), &attribute("0.4.0.19122.1.5", &index));
        let mut junk = self.der();
        junk.extend((0..count).flat_map(each));
        with(&junk, &attribute("0.4.0.1733.2.4", &token))
    }

    fn cms(
        &self,
        kind: &[u8],
        content: &[u8],
        inside: bool,
        reversed: bool,
        certificates: &[&X509],
        lists: &[&[u8]],
    ) -> Vec<u8> {
        let digest = seq(&[&der::oid(oids::SHA256)]);
        let attribute =
            |kind: &[u8], value: &[u8]| seq(&[&der::oid(kind), &der::encode(der::SET, &[value])]);
        let mut attributes = [
            attribute(oids::CONTENT_TYPE, &der::oid(kind)),
            attribute(
                oids::MESSAGE_DIGEST,
                &der::encode(der::OCTET_STRING, &[&sha256(content)]),
            ),
        ];
        attributes.sort();
        if reversed {
            attributes.reverse();
        }
        let attributes = der::encode(der::SET, &attributes.each_ref().map(Vec::as_slice));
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
        let held = der::encode(
            der::CONTEXT_0,
            &[&der::encode(der::OCTET_STRING, &[content])],
        );
        let kind = der::oid(kind);
        let mut fields = vec![
            der::encode(der::INTEGER, &[&[3]]),
            der::encode(der::SET, &[&digest]),
            if inside {
                seq(&[&kind, &held])
            } else {
                seq(&[&kind])
            },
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
