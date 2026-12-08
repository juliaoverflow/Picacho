//! DANE (RFC 6698, with RFC 7671's updates): what a server's TLSA records
//! say of the certificates it shows, for Settings → Developer → Sync Diagnostics.
//!
//! A server's TLSA records (`_<port>._tcp.<host>`) name the certificate or
//! public key it should show (DANE-EE, PKIX-EE) or the authority that
//! should have issued it (DANE-TA, PKIX-TA), by the whole of it or a hash.
//! They count only when DNSSEC vouches for them, up to the root (see
//! `auth::validating`): unsigned ones are anyone's to forge, and bogus ones
//! are broken or forged. Here they are looked up and matched against the
//! chain a probe saw; nothing is refused for them (Picacho connects to its
//! servers with WebPKI or an exception, as before).
use super::auth::{Tlsa, Validation};
use anyhow::Result;

/// One TLSA record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Record {
    pub(crate) tlsa: Tlsa,
    /// Its certificate association data.
    pub(crate) data: Vec<u8>,
}

impl Record {
    /// As DNS zone files write it: `3 1 1 <hex>`.
    pub(crate) fn text(&self) -> String {
        let hex: String = self.data.iter().map(|b| format!("{b:02x}")).collect();
        format!(
            "{} {} {} {}",
            self.tlsa.usage, self.tlsa.selector, self.tlsa.matching, hex
        )
    }
    /// Whether its fields are ones RFC 6698 defines, with data of the
    /// length its matching type gives.
    pub(crate) fn understood(&self) -> bool {
        self.tlsa.usage <= 3
            && self.tlsa.selector <= 1
            && match self.tlsa.matching {
                0 => !self.data.is_empty(),
                1 => self.data.len() == 32,
                2 => self.data.len() == 64,
                _ => false,
            }
    }
}

/// What a server's TLSA records say of the chain it showed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Verdict {
    /// No TLSA records (DNSSEC proved there are none, or the zone isn't
    /// signed and has none).
    NoRecords,
    /// Records, but from a zone DNSSEC doesn't vouch for: they mean nothing.
    Unsigned,
    /// DNSSEC says the records are bogus: broken or forged.
    Bogus,
    /// Secure records, and record `index` matches the chain (and, for the
    /// PKIX usages, the chain verifies as usual).
    Matched { index: usize },
    /// Secure records, none of which matches the chain shown.
    Mismatch,
    /// Secure records, but none that RFC 6698 defines.
    Unusable,
}

/// A server's TLSA answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Answer {
    /// The name looked up.
    pub(crate) name: String,
    pub(crate) records: Vec<Record>,
    pub(crate) validation: Validation,
}

/// The TLSA records of `host`:`port` (TCP), validated.
pub(crate) fn lookup(host: &str, port: u16) -> Result<Answer> {
    let host = host.trim().trim_end_matches('.').to_ascii_lowercase();
    let name = format!("_{port}._tcp.{host}.");
    let (records, validation) = super::auth::tlsa_records(&name)?;
    Ok(Answer {
        name,
        records: records
            .into_iter()
            .map(|(tlsa, data)| Record { tlsa, data })
            .collect(),
        validation,
    })
}

/// The part of a certificate (DER) a selector names: the whole of it (0),
/// or its SubjectPublicKeyInfo (1).
fn selected(der: &[u8], selector: u8) -> Option<Vec<u8>> {
    match selector {
        0 => Some(der.to_vec()),
        1 => {
            let (_, cert) = x509_parser::parse_x509_certificate(der).ok()?;
            Some(cert.tbs_certificate.subject_pki.raw.to_vec())
        }
        _ => None,
    }
}

/// Whether `record` names the certificate `der`.
pub(crate) fn names(record: &Record, der: &[u8]) -> bool {
    use sha2::Digest as _;
    let Some(part) = selected(der, record.tlsa.selector) else {
        return false;
    };
    match record.tlsa.matching {
        0 => part == record.data,
        1 => sha2::Sha256::digest(&part).as_slice() == record.data.as_slice(),
        2 => sha2::Sha512::digest(&part).as_slice() == record.data.as_slice(),
        _ => false,
    }
}

/// What `answer` says of `chain` (DER, the server's own first), which
/// `pkix_valid` says verifies as usual (for the PKIX usages, 0 and 1).
///
/// - DANE-EE (3) and PKIX-EE (1) name the server's own certificate.
/// - DANE-TA (2) and PKIX-TA (0) name an authority in the chain; a
///   self-issued certificate counts as its own authority, as servers that
///   publish their own root do.
pub(crate) fn verdict(answer: &Answer, chain: &[Vec<u8>], pkix_valid: bool) -> Verdict {
    match answer.validation {
        Validation::Bogus => return Verdict::Bogus,
        Validation::Insecure if answer.records.is_empty() => return Verdict::NoRecords,
        Validation::Insecure => return Verdict::Unsigned,
        Validation::Secure if answer.records.is_empty() => return Verdict::NoRecords,
        Validation::Secure => {}
    }
    if !answer.records.iter().any(Record::understood) {
        return Verdict::Unusable;
    }
    let Some(leaf) = chain.first() else {
        return Verdict::Mismatch;
    };
    let self_issued = x509_parser::parse_x509_certificate(leaf)
        .map(|(_, c)| c.subject() == c.issuer())
        .unwrap_or(false);
    for (index, record) in answer.records.iter().enumerate() {
        if !record.understood() {
            continue;
        }
        let matched = match record.tlsa.usage {
            1 | 3 => names(record, leaf),
            _ => {
                chain.iter().skip(1).any(|der| names(record, der))
                    || (self_issued && names(record, leaf))
            }
        };
        let pkix = matches!(record.tlsa.usage, 0 | 1);
        if matched && (!pkix || pkix_valid) {
            return Verdict::Matched { index };
        }
    }
    Verdict::Mismatch
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::Digest as _;

    fn certificate(cn: &str) -> Vec<u8> {
        let (cert, _) = crate::sync::client_tls::tests::made(cn, 30);
        cert.to_der().unwrap()
    }

    fn record(usage: u8, selector: u8, matching: u8, data: Vec<u8>) -> Record {
        Record {
            tlsa: Tlsa {
                usage,
                selector,
                matching,
            },
            data,
        }
    }

    fn answer(records: Vec<Record>, validation: Validation) -> Answer {
        Answer {
            name: "_993._tcp.mail.example.com.".into(),
            records,
            validation,
        }
    }

    #[test]
    fn records_match_by_certificate_or_key_and_hash() {
        let der = certificate("mail.example.com");
        let spki = selected(&der, 1).unwrap();
        assert_ne!(spki, der);
        assert!(names(&record(3, 0, 0, der.clone()), &der));
        assert!(names(
            &record(3, 0, 1, sha2::Sha256::digest(&der).to_vec()),
            &der
        ));
        assert!(names(
            &record(3, 1, 1, sha2::Sha256::digest(&spki).to_vec()),
            &der
        ));
        assert!(names(
            &record(3, 1, 2, sha2::Sha512::digest(&spki).to_vec()),
            &der
        ));
        assert!(!names(&record(3, 1, 1, vec![0; 32]), &der));
        let other = certificate("other.example.com");
        assert!(!names(&record(3, 0, 0, der.clone()), &other));
    }

    #[test]
    fn verdicts_follow_dnssec_and_usage() {
        let der = certificate("mail.example.com");
        let ee = record(
            3,
            1,
            1,
            sha2::Sha256::digest(selected(&der, 1).unwrap()).to_vec(),
        );
        let chain = vec![der.clone()];
        assert_eq!(
            verdict(&answer(vec![], Validation::Secure), &chain, true),
            Verdict::NoRecords
        );
        assert_eq!(
            verdict(
                &answer(vec![ee.clone()], Validation::Insecure),
                &chain,
                true
            ),
            Verdict::Unsigned
        );
        assert_eq!(
            verdict(&answer(vec![ee.clone()], Validation::Bogus), &chain, true),
            Verdict::Bogus
        );
        assert_eq!(
            verdict(&answer(vec![ee.clone()], Validation::Secure), &chain, false),
            Verdict::Matched { index: 0 }
        );
        // PKIX-EE also needs the chain to verify as usual.
        let pkix = Record {
            tlsa: Tlsa {
                usage: 1,
                ..ee.tlsa
            },
            ..ee.clone()
        };
        assert_eq!(
            verdict(
                &answer(vec![pkix.clone()], Validation::Secure),
                &chain,
                false
            ),
            Verdict::Mismatch
        );
        assert_eq!(
            verdict(&answer(vec![pkix], Validation::Secure), &chain, true),
            Verdict::Matched { index: 0 }
        );
        // A self-signed server publishing itself as its authority.
        let ta = record(2, 0, 1, sha2::Sha256::digest(&der).to_vec());
        assert_eq!(
            verdict(&answer(vec![ta], Validation::Secure), &chain, false),
            Verdict::Matched { index: 0 }
        );
        let wrong = record(3, 1, 1, vec![1; 32]);
        assert_eq!(
            verdict(&answer(vec![wrong], Validation::Secure), &chain, true),
            Verdict::Mismatch
        );
        let unknown = record(9, 1, 1, vec![1; 32]);
        assert_eq!(
            verdict(&answer(vec![unknown], Validation::Secure), &chain, true),
            Verdict::Unusable
        );
        assert_eq!(record(3, 1, 1, vec![0xab, 0x01]).text(), "3 1 1 ab01");
    }
}
