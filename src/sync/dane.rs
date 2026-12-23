//! DANE (RFC 6698, with RFC 7671's updates): what a server's TLSA records
//! say of the certificates it shows, enforced on the connections Picacho
//! secures itself (`trust::connect`: IMAP, POP3, SMTP, ManageSieve, LDAP,
//! MTQP) and shown in Settings → Developer → Sync Diagnostics.
//!
//! A server's TLSA records (`_<port>._tcp.<host>`) name the certificate or
//! public key it should show (DANE-EE, PKIX-EE) or the authority that
//! should have issued it (DANE-TA, PKIX-TA), by the whole of it or a hash.
//! They count only when DNSSEC vouches for them, up to the root (see
//! `auth::validating`): unsigned ones are anyone's to forge, and bogus ones
//! are broken or forged.
//!
//! Where they count (`policy`), a connection must match one (`verdict`),
//! else it is refused before anything is sent on it (RFC 6698 §4.1, RFC
//! 7671 §4): DANE-EE's certificate or key alone authenticates the server
//! (§5.1: no names or dates checked, so a self-signed one publishing its
//! key is reached without an exception); DANE-TA's authority must have
//! issued the chain, names checked (§5.2); the PKIX usages also need the
//! usual verification. Records DNSSEC finds bogus refuse the connection.
//! Servers whose zone isn't signed, or whose records are none, unusable
//! or couldn't be looked up (no DNS, Tor, a timeout), are verified as
//! usual: the lookup can only add to what WebPKI or an exception checks.
use super::auth::{Tlsa, Validation};
use anyhow::Result;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use web_time::Instant;

/// How long a TLSA answer is used before it is looked up again.
const KEPT_FOR: Duration = Duration::from_secs(30 * 60);
/// How long a lookup that failed (or found nothing secure) is remembered:
/// connections meanwhile don't wait on DNS again.
const FAILED_FOR: Duration = Duration::from_secs(5 * 60);
/// The most servers whose answers are remembered.
const MAX_KEPT: usize = 256;
/// The most certificates of a chain a TLSA record is matched against.
const MAX_CHAIN: usize = 16;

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

/// What a server's TLSA records ask of a connection to it.
#[derive(Clone, Debug)]
pub(crate) enum Policy {
    /// None that count: the server is verified as usual.
    Usual,
    /// DNSSEC says the records are bogus: no connection (RFC 6698 §4.1).
    Bogus,
    /// Secure records, some usable: the chain must match one. `names`
    /// are the names the certificate may be for (DANE-TA): the server's,
    /// and the one its secure CNAMEs lead to where the records were
    /// found there (RFC 7671 §7).
    Match {
        answer: Arc<Answer>,
        names: Arc<[String]>,
    },
}

impl Policy {
    fn of(answer: Answer, names: Vec<String>) -> Self {
        match answer.validation {
            Validation::Bogus => Self::Bogus,
            Validation::Secure if answer.records.iter().any(Record::understood) => Self::Match {
                answer: Arc::new(answer),
                names: names.into(),
            },
            _ => Self::Usual,
        }
    }
}

impl Answer {
    /// Whether one of its usable records can authenticate a server on its
    /// own, without the usual verification (DANE-TA, DANE-EE).
    pub(crate) fn authenticates(&self) -> bool {
        self.records
            .iter()
            .any(|r| r.understood() && matches!(r.tlsa.usage, 2 | 3))
    }
    /// Whether one of its usable records names an authority (DANE-TA,
    /// PKIX-TA), which takes the chain to it to match.
    pub(crate) fn names_authority(&self) -> bool {
        self.records
            .iter()
            .any(|r| r.understood() && matches!(r.tlsa.usage, 0 | 2))
    }
    /// Whether one of its usable records needs the usual verification too
    /// (PKIX-TA, PKIX-EE).
    pub(crate) fn needs_pkix(&self) -> bool {
        self.records
            .iter()
            .any(|r| r.understood() && matches!(r.tlsa.usage, 0 | 1))
    }
}

/// Whether DANE can apply to `host` (normalized): a DNS name in a public
/// zone. Addresses have no TLSA records, nor do names only this network
/// knows (one label, `localhost`, `.local`, `.home.arpa`) or Tor's
/// `.onion`, whose lookup would leave Tor.
fn applies(host: &str) -> bool {
    !host.is_empty()
        && host.contains('.')
        && host.parse::<std::net::IpAddr>().is_err()
        && ![".localhost", ".local", ".onion", ".home.arpa", ".internal"]
            .iter()
            .any(|suffix| host.ends_with(suffix))
}

type Kept = HashMap<(String, u16), (Instant, Policy)>;
static KEPT: Mutex<Option<Kept>> = Mutex::new(None);

/// What `host`:`port`'s TLSA records ask of a connection (`host`
/// normalized, as `trust::normalize_host` makes it), remembered for a
/// while (`KEPT_FOR`, `FAILED_FOR`).
pub(crate) fn policy(host: &str, port: u16) -> Policy {
    if !applies(host) {
        return Policy::Usual;
    }
    let key = (host.to_owned(), port);
    if let Some((until, policy)) = KEPT
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .and_then(|kept| kept.get(&key))
        && Instant::now() < *until
    {
        return policy.clone();
    }
    let policy = look_up(host, port);
    let lasts = match policy {
        Policy::Match { .. } => KEPT_FOR,
        Policy::Usual | Policy::Bogus => FAILED_FOR,
    };
    let mut kept = KEPT.lock().unwrap_or_else(|e| e.into_inner());
    let kept = kept.get_or_insert_with(HashMap::new);
    if kept.len() >= MAX_KEPT {
        let now = Instant::now();
        kept.retain(|_, (until, _)| *until > now);
        while kept.len() >= MAX_KEPT {
            let Some(soonest) = kept
                .iter()
                .min_by_key(|(_, (until, _))| *until)
                .map(|(k, _)| k.clone())
            else {
                break;
            };
            kept.remove(&soonest);
        }
    }
    kept.insert(key, (Instant::now() + lasts, policy.clone()));
    policy
}

/// Forgets what was looked up for `host`:`port`, so the next connection
/// asks again: after a mismatch, the records may have changed with the
/// server's certificate.
pub(crate) fn forget(host: &str, port: u16) {
    if let Some(kept) = KEPT.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        kept.remove(&(host.to_owned(), port));
    }
}

/// The lookup `policy` makes (RFC 7671 §7): where `host`'s CNAMEs lead
/// elsewhere, every one signed, the records at the name they lead to
/// first, and the certificate may be for either name; where there are
/// none usable there, the records at `host` itself. Bogus records at
/// either refuse. A failed lookup (no DNS, Tor, a timeout) is no records.
/// Run on a thread of its own where this one drives an async runtime,
/// whose thread the lookup's own runtime can't block.
fn look_up(host: &str, port: u16) -> Policy {
    let work = || {
        let expanded = cname_of(host).filter(|t| t != host && applies(t));
        if let Some(target) = &expanded {
            let names = vec![host.to_owned(), target.clone()];
            match tlsa_of(target, port).map(|a| Policy::of(a, names)) {
                Ok(Policy::Usual) | Err(_) => {}
                Ok(found) => return found,
            }
        }
        tlsa_of(host, port)
            .map(|a| Policy::of(a, vec![host.to_owned()]))
            .unwrap_or(Policy::Usual)
    };
    if cfg!(not(test)) && tokio::runtime::Handle::try_current().is_ok() {
        crate::sys::thread::scope(|scope| scope.spawn(work).join().unwrap_or(Policy::Usual))
    } else {
        work()
    }
}

/// Where `host`'s CNAMEs lead, where DNSSEC vouches for every one.
#[cfg(not(test))]
fn cname_of(host: &str) -> Option<String> {
    super::auth::secure_cname_target(host).ok().flatten()
}

#[cfg(not(test))]
fn tlsa_of(host: &str, port: u16) -> Result<Answer> {
    lookup(host, port)
}

/// The answers tests give (`host`, `port`, answer); tests never ask DNS.
#[cfg(test)]
pub(crate) static FAKE: Mutex<Vec<(String, u16, Answer)>> = Mutex::new(Vec::new());
/// The secure CNAME targets tests give (`host`, where it leads).
#[cfg(test)]
pub(crate) static FAKE_CNAMES: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());

#[cfg(test)]
fn cname_of(host: &str) -> Option<String> {
    FAKE_CNAMES
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .find(|(h, _)| h == host)
        .map(|(_, target)| target.clone())
}

#[cfg(test)]
fn tlsa_of(host: &str, port: u16) -> Result<Answer> {
    FAKE.lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .find(|(h, p, _)| h == host && *p == port)
        .map(|(_, _, answer)| answer.clone())
        .ok_or_else(|| anyhow::anyhow!("no answer"))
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

/// Whether the server's certificate (`chain[0]`) was issued through the
/// chain it showed by `chain[authority]`, which stands as the only trust
/// anchor (an intermediate one too: RFC 7671 §5.2), signatures, dates and
/// key usages checked as for a TLS server. Names are the caller's.
fn issued_by(chain: &[Vec<u8>], authority: usize) -> bool {
    issued_through(chain, &chain[authority])
}

/// Whether the server's certificate (`chain[0]`) was issued through the
/// chain it showed by `anchor` (DER), which stands as the only trust
/// anchor, whether or not the server showed it.
fn issued_through(chain: &[Vec<u8>], anchor: &[u8]) -> bool {
    use openssl::x509::store::X509StoreBuilder;
    use openssl::x509::verify::X509VerifyFlags;
    use openssl::x509::{X509, X509PurposeId, X509StoreContext};
    let check = || -> Result<bool> {
        let anchor = X509::from_der(anchor)?;
        let mut store = X509StoreBuilder::new()?;
        store.add_cert(anchor)?;
        store.set_flags(X509VerifyFlags::PARTIAL_CHAIN)?;
        store.set_purpose(X509PurposeId::SSL_SERVER)?;
        let store = store.build();
        let leaf = X509::from_der(&chain[0])?;
        let mut rest = openssl::stack::Stack::new()?;
        for der in &chain[1..] {
            rest.push(X509::from_der(der)?)?;
        }
        let mut context = X509StoreContext::new()?;
        Ok(context.init(&store, &leaf, &rest, |c| c.verify_cert())?)
    };
    check().unwrap_or(false)
}

/// Whether a DANE-TA or PKIX-TA `record` that holds its authority whole
/// (matching type 0) vouches for `chain`, the authority not among what the
/// server showed (RFC 7671 §5.2.2): its certificate (selector 0) stands
/// as the trust anchor; its public key (selector 1) must have signed one
/// of the chain's certificates, which then stands as the anchor (its dates
/// checked with the rest).
fn anchored_by_record(record: &Record, chain: &[Vec<u8>]) -> bool {
    if record.tlsa.matching != 0 {
        return false;
    }
    match record.tlsa.selector {
        0 => issued_through(chain, &record.data),
        1 => {
            let Ok(key) = openssl::pkey::PKey::public_key_from_der(&record.data) else {
                return false;
            };
            chain.iter().enumerate().any(|(at, der)| {
                openssl::x509::X509::from_der(der)
                    .and_then(|c| c.verify(&key))
                    .unwrap_or(false)
                    && issued_by(chain, at)
            })
        }
        _ => false,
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

/// What `answer` says of `chain` (DER, the server's own first) shown by a
/// server known by `hosts` (its name, and where its secure CNAMEs lead),
/// which `pkix_valid` says verifies as usual (for the PKIX usages, 0 and
/// 1).
///
/// - DANE-EE (3) and PKIX-EE (1) name the server's own certificate.
/// - DANE-TA (2) and PKIX-TA (0) name an authority in the chain, which
///   must have issued the server's certificate (`issued_by`); for DANE-TA
///   it must also be for one of `hosts` (RFC 7671 §5.2.2, §7). A
///   self-issued certificate counts as its own authority, as servers that
///   publish their own root do. An authority given whole in the record
///   need not be shown (`anchored_by_record`).
pub(crate) fn verdict(
    answer: &Answer,
    chain: &[Vec<u8>],
    pkix_valid: bool,
    hosts: &[&str],
) -> Verdict {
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
    let chain = &chain[..chain.len().min(MAX_CHAIN)];
    let Some(leaf) = chain.first() else {
        return Verdict::Mismatch;
    };
    let self_issued = x509_parser::parse_x509_certificate(leaf)
        .map(|(_, c)| c.subject() == c.issuer())
        .unwrap_or(false);
    let for_host = super::trust::CertInfo::parse(leaf)
        .is_ok_and(|info| hosts.iter().any(|host| info.matches_host(host)));
    for (index, record) in answer.records.iter().enumerate() {
        if !record.understood() {
            continue;
        }
        let matched = match record.tlsa.usage {
            1 | 3 => names(record, leaf),
            usage => {
                (usage == 0 || for_host)
                    && (chain
                        .iter()
                        .enumerate()
                        .filter(|(at, _)| *at > 0 || self_issued)
                        .any(|(at, der)| names(record, der) && issued_by(chain, at))
                        || anchored_by_record(record, chain))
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
#[path = "dane_tests.rs"]
mod dane_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::Digest as _;

    /// A self-signed server certificate for `name`, which it names as a
    /// DNS name (RFC 9525 counts no common name).
    fn certificate(name: &str) -> Vec<u8> {
        use openssl::{
            asn1::Asn1Time,
            ec::{EcGroup, EcKey},
            hash::MessageDigest,
            nid::Nid,
            pkey::PKey,
            x509::{X509, X509NameBuilder, extension::SubjectAlternativeName},
        };
        let group = EcGroup::from_curve_name(Nid::X9_62_PRIME256V1).unwrap();
        let key = PKey::from_ec_key(EcKey::generate(&group).unwrap()).unwrap();
        let mut subject = X509NameBuilder::new().unwrap();
        subject.append_entry_by_text("CN", name).unwrap();
        let subject = subject.build();
        let mut b = X509::builder().unwrap();
        b.set_version(2).unwrap();
        b.set_subject_name(&subject).unwrap();
        b.set_issuer_name(&subject).unwrap();
        b.set_pubkey(&key).unwrap();
        let now = chrono::Utc::now().timestamp();
        b.set_not_before(&Asn1Time::from_unix(now - 86_400).unwrap())
            .unwrap();
        b.set_not_after(&Asn1Time::from_unix(now + 30 * 86_400).unwrap())
            .unwrap();
        let san = SubjectAlternativeName::new()
            .dns(name)
            .build(&b.x509v3_context(None, None))
            .unwrap();
        b.append_extension(san).unwrap();
        b.sign(&key, MessageDigest::sha256()).unwrap();
        b.build().to_der().unwrap()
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
            verdict(
                &answer(vec![], Validation::Secure),
                &chain,
                true,
                &["mail.example.com"]
            ),
            Verdict::NoRecords
        );
        assert_eq!(
            verdict(
                &answer(vec![ee.clone()], Validation::Insecure),
                &chain,
                true,
                &["mail.example.com"]
            ),
            Verdict::Unsigned
        );
        assert_eq!(
            verdict(
                &answer(vec![ee.clone()], Validation::Bogus),
                &chain,
                true,
                &["mail.example.com"]
            ),
            Verdict::Bogus
        );
        assert_eq!(
            verdict(
                &answer(vec![ee.clone()], Validation::Secure),
                &chain,
                false,
                &["mail.example.com"]
            ),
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
                false,
                &["mail.example.com"]
            ),
            Verdict::Mismatch
        );
        assert_eq!(
            verdict(
                &answer(vec![pkix], Validation::Secure),
                &chain,
                true,
                &["mail.example.com"]
            ),
            Verdict::Matched { index: 0 }
        );
        // A self-signed server publishing itself as its authority.
        let ta = record(2, 0, 1, sha2::Sha256::digest(&der).to_vec());
        assert_eq!(
            verdict(
                &answer(vec![ta], Validation::Secure),
                &chain,
                false,
                &["mail.example.com"]
            ),
            Verdict::Matched { index: 0 }
        );
        let wrong = record(3, 1, 1, vec![1; 32]);
        assert_eq!(
            verdict(
                &answer(vec![wrong], Validation::Secure),
                &chain,
                true,
                &["mail.example.com"]
            ),
            Verdict::Mismatch
        );
        let unknown = record(9, 1, 1, vec![1; 32]);
        assert_eq!(
            verdict(
                &answer(vec![unknown], Validation::Secure),
                &chain,
                true,
                &["mail.example.com"]
            ),
            Verdict::Unusable
        );
        assert_eq!(record(3, 1, 1, vec![0xab, 0x01]).text(), "3 1 1 ab01");
    }
}
