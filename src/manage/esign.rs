//! Signatures on documents attached to mail: PDFs (PAdES, ETSI EN 319 142)
//! and XML (XAdES, ETSI EN 319 132), as European businesses and authorities
//! sign them under the eIDAS regulation.
//!
//! Each question is answered on its own and by what was checked, no more:
//! whether what was signed is unchanged (`Integrity`), how much of the file
//! that is (`Coverage`), whose certificate signed it, who vouches for the
//! certificate (`Voucher`), whether it was revoked (`Revocation`), when
//! (`Stamp`), and whether it is a qualified signature (`Qualified`). What
//! can't be told is said to be unknown.
//!
//! Reading mail checks what is here, on this device (`Backend::
//! signed_documents`). Certificates' issuers and the EU's trusted lists are
//! asked only when the person chooses to (`Backend::check_signed_document`).
use crate::manage::smime::document::{self, Outcome, Timestamp};
use crate::manage::smime::revocation::{self, CrlCache, RevocationFetcher, Status};
use openssl::x509::X509;
use std::sync::Arc;

mod c14n;
mod lists;
mod mail;
#[cfg(test)]
mod notice_tests;
mod online;
mod pdf;
#[cfg(test)]
mod review_tests;
#[cfg(test)]
mod testing;
mod trusted_list;
mod xml;
mod xmldsig;

pub use mail::worth_checking;

use lists::Lists;
use trusted_list::Finding;

/// The largest PDF looked at.
const MAX_PDF: usize = 100 << 20;
/// The most bytes a PDF's signatures are checked over together: each is over
/// nearly the whole file.
const MAX_WORK: usize = 1 << 30;
/// How far up a chain revocation is asked.
const MAX_CHAIN: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Integrity {
    /// The signature matches what it covers.
    Intact,
    /// It doesn't: either was changed since.
    Altered,
    Unchecked(Unchecked),
}

/// Why a signature couldn't be checked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unchecked {
    /// Not made as its standard says, or damaged.
    Damaged,
    /// Made in a way Picacho doesn't read.
    Unsupported,
    /// By an algorithm that can be fooled (MD5, SHA-1).
    Weak,
    /// Its signer's certificate isn't with it.
    NoCertificate,
    /// It signs files that aren't in this one.
    OtherFiles,
}

/// How much of the file a signature is over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Coverage {
    /// All of it, signatures aside.
    Whole,
    /// All there was; something was added since.
    AddedTo,
    /// Some of it.
    Part,
    Unknown,
}

/// Who vouches for the signer's certificate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Voucher {
    /// An authority this device trusts, or one added in Settings.
    Device,
    /// A qualified service on a country's EU trusted list.
    List {
        country: String,
        provider: String,
    },
    Nobody,
}

/// What is wrong with the certificate itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    /// It ended, then, and nothing shows the signature is from before.
    Ended(i64),
    NotYetValid,
    /// It says its key is for something else.
    NotForSigning,
    /// Its key, or one above it, is too short.
    WeakKey,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Revocation {
    /// Nobody was asked.
    NotAsked,
    /// Its issuer says it wasn't.
    Good,
    /// A certificate says its issuer publishes none (RFC 9608), and the
    /// others weren't revoked.
    NotPublished,
    Revoked,
    /// Asked, without an answer that says.
    Unknown(String),
}

impl Revocation {
    /// Whether nothing is left to ask: RFC 9608 §4 has a certificate without
    /// published revocation taken as it is.
    fn settled(&self) -> bool {
        matches!(self, Self::Good | Self::NotPublished)
    }
    /// What this and the next certificate up the chain come to together.
    fn and(self, next: Self) -> Self {
        let doubt = |r: &Self| match r {
            Self::Good => 0,
            Self::NotPublished => 1,
            Self::NotAsked | Self::Unknown(_) => 2,
            Self::Revoked => 3,
        };
        if doubt(&next) > doubt(&self) {
            next
        } else {
            self
        }
    }
}

/// A timestamp of the signature that matches it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stamp {
    pub at: i64,
    pub by: String,
    /// The authority is trusted, and its certificate known not to have been
    /// revoked, or is itself on its country's trusted list as a granted
    /// service: the signature was there by then.
    pub proven: bool,
}

/// eIDAS (Regulation (EU) 910/2014), articles 3(12) and 3(27).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Qualified {
    NotAsked,
    /// A qualified electronic signature: a qualified certificate for
    /// signatures, its key in a qualified device, and nothing in doubt.
    Signature,
    Seal,
    /// The certificate is qualified, but its key isn't in such a device.
    CertificateOnly,
    /// Made before eIDAS applied, with a certificate qualified by the
    /// directive then in force (1999/93/EC) and a key in a secure device.
    Former,
    /// The same, its key not in such a device.
    FormerCertificate,
    No,
    Unknown(Doubt),
}

/// Why it isn't known whether a signature is qualified.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Doubt {
    /// The trusted list couldn't be had, or its signature didn't check out.
    NoList,
    /// The list can't say, or doesn't agree with itself.
    List,
    /// The certificate isn't from a country with an EU trusted list.
    NoCountry,
    /// Whether the certificate was revoked isn't known.
    Revocation,
    /// The certificate has ended, or there is something else wrong with it.
    Certificate,
}

/// One signature on a document, with an answer to each question.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DocumentSignature {
    pub integrity: Integrity,
    pub coverage: Coverage,
    /// Whose certificate signed it, and their organization; empty where the
    /// signature doesn't match, as anyone's certificate could be there.
    pub signer: String,
    pub organization: String,
    pub issuer: String,
    /// When the signer's computer said it was.
    pub claimed: Option<i64>,
    pub stamp: Option<Stamp>,
    /// A timestamp that doesn't match, or can't be read.
    pub bad_stamp: bool,
    pub fault: Option<Fault>,
    pub voucher: Voucher,
    pub revocation: Revocation,
    pub qualified: Qualified,
}

/// What was read of a document's signatures, before anyone is asked.
struct Found {
    integrity: Integrity,
    coverage: Coverage,
    certificate: Option<X509>,
    carried: Vec<X509>,
    claimed: Option<i64>,
    stamps: Vec<Timestamp>,
    bad_stamp: bool,
}

/// A signed document: `None` of these is made for one that isn't.
#[derive(Clone)]
pub struct Report {
    found: Arc<Vec<Found>>,
    pub signatures: Vec<DocumentSignature>,
    /// Issuers and trusted lists were asked.
    pub asked: bool,
}

impl std::fmt::Debug for Report {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Report")
            .field("signatures", &self.signatures)
            .field("asked", &self.asked)
            .finish_non_exhaustive()
    }
}

/// Whether an attachment of this type and name may be a signed document of
/// a kind read here.
fn may_be_signed(mime: &str, name: &str) -> bool {
    let mime = mime.to_ascii_lowercase();
    let extension = name
        .rsplit_once('.')
        .map(|(_, e)| e.to_ascii_lowercase())
        .unwrap_or_default();
    matches!(extension.as_str(), "pdf" | "xml" | "xades" | "xsig")
        || matches!(
            mime.as_str(),
            "application/pdf" | "application/x-pdf" | "application/xml" | "text/xml"
        )
        || mime.ends_with("+xml")
}

/// Reads and checks the signatures in `file`; none for one without.
fn read(file: &[u8]) -> Vec<Found> {
    if pdf::is_pdf(file) {
        return if file.len() <= MAX_PDF {
            read_pdf(file)
        } else {
            Vec::new()
        };
    }
    let Some(text) = xml::text_of(file, xml::ATTACHMENT) else {
        return Vec::new();
    };
    if !xmldsig::may_be_signed(&text) {
        return Vec::new();
    }
    let Some(doc) = xml::parse(&text, xml::ATTACHMENT) else {
        // It says it is signed, and can't be read safely (a DTD, or past the
        // limits).
        return vec![Found::unchecked(Unchecked::Unsupported)];
    };
    xmldsig::signatures(&doc)
        .into_iter()
        .map(|s| {
            let (stamps, bad_stamp) = stamps(&s.timestamps);
            Found {
                integrity: s.integrity,
                coverage: s.coverage,
                certificate: s.certificate,
                carried: s.carried,
                claimed: s.claimed,
                stamps,
                bad_stamp,
            }
        })
        .collect()
}

fn read_pdf(file: &[u8]) -> Vec<Found> {
    let signatures = pdf::signatures(file);
    let mut work = MAX_WORK;
    let mut afford = || match work.checked_sub(file.len()) {
        Some(left) => {
            work = left;
            true
        }
        None => false,
    };
    // Document timestamps: over the file as it was, earlier signatures and
    // all.
    let whole: Vec<(usize, Option<Timestamp>)> = signatures
        .iter()
        .filter(|s| s.kind == pdf::Kind::Timestamp)
        .filter_map(|s| {
            let (_, _, end) = s.range.filter(|_| afford())?;
            Some((end, document::timestamp(&s.contents, &s.signed(file)?)))
        })
        .collect();
    signatures
        .iter()
        .filter(|s| s.kind != pdf::Kind::Timestamp)
        .map(|s| {
            if s.kind == pdf::Kind::Other || !afford() {
                return Found::unchecked(Unchecked::Unsupported);
            }
            let (Some(signed), Some((_, _, end))) = (s.signed(file), s.range) else {
                return Found::unchecked(Unchecked::Damaged);
            };
            let cms = document::check(&s.contents, &signed);
            let integrity = match cms.outcome {
                Outcome::Matches => Integrity::Intact,
                Outcome::Differs => Integrity::Altered,
                Outcome::Weak => Integrity::Unchecked(Unchecked::Weak),
                Outcome::Unsupported => Integrity::Unchecked(Unchecked::Unsupported),
                Outcome::Damaged => Integrity::Unchecked(Unchecked::Damaged),
                Outcome::NoCertificate => Integrity::Unchecked(Unchecked::NoCertificate),
            };
            let (mut stamps, mut bad_stamp) = stamps(&cms.timestamps);
            for (_, stamp) in whole.iter().filter(|(e, _)| *e > end) {
                match stamp {
                    Some(stamp) => stamps.push(stamp.clone()),
                    None => bad_stamp = true,
                }
            }
            Found {
                integrity,
                coverage: match integrity {
                    Integrity::Intact if s.to_the_end(file) => Coverage::Whole,
                    Integrity::Intact => Coverage::AddedTo,
                    _ => Coverage::Unknown,
                },
                certificate: cms.certificate,
                carried: cms.carried,
                claimed: cms.claimed.or(s.claimed),
                stamps,
                bad_stamp,
            }
        })
        .collect()
}

/// The timestamps that match what they are of, and whether some don't.
fn stamps(tokens: &[(Vec<u8>, Vec<u8>)]) -> (Vec<Timestamp>, bool) {
    let read: Vec<Timestamp> = tokens
        .iter()
        .filter_map(|(token, over)| document::timestamp(token, over))
        .collect();
    let bad = read.len() < tokens.len();
    (read, bad)
}

impl Found {
    fn unchecked(why: Unchecked) -> Self {
        Self {
            integrity: Integrity::Unchecked(why),
            coverage: Coverage::Unknown,
            certificate: None,
            carried: Vec::new(),
            claimed: None,
            stamps: Vec::new(),
            bad_stamp: false,
        }
    }
}

/// Who is asked about certificates, and what is known without asking.
struct Sources<'a> {
    lists: &'a Lists,
    lists_fetcher: Option<&'a dyn lists::Fetch>,
    crls: CrlCache,
    /// Revocation lists the person added (Settings → Encryption).
    added: Option<crate::manage::smime::CrlCheck>,
    fetcher: Option<&'a dyn RevocationFetcher>,
    now: i64,
}

/// The report on `file`, `None` where it isn't signed.
fn examine(file: &[u8], sources: &Sources<'_>) -> Option<Report> {
    let found = read(file);
    (!found.is_empty()).then(|| Report::of(Arc::new(found), sources))
}

impl Report {
    fn of(found: Arc<Vec<Found>>, sources: &Sources<'_>) -> Self {
        Self {
            signatures: found.iter().map(|f| assess(f, sources)).collect(),
            found,
            asked: sources.fetcher.is_some(),
        }
    }
}

fn assess(found: &Found, sources: &Sources<'_>) -> DocumentSignature {
    let mut out = DocumentSignature {
        integrity: found.integrity,
        coverage: found.coverage,
        signer: String::new(),
        organization: String::new(),
        issuer: String::new(),
        claimed: None,
        stamp: None,
        bad_stamp: false,
        fault: None,
        voucher: Voucher::Nobody,
        revocation: Revocation::NotAsked,
        qualified: Qualified::NotAsked,
    };
    let (Integrity::Intact, Some(certificate)) = (found.integrity, &found.certificate) else {
        return out;
    };
    let carried = &found.carried;
    let subject = certificate.subject_name();
    out.organization = first(subject, openssl::nid::Nid::ORGANIZATIONNAME);
    out.signer = named(subject);
    out.issuer = named(certificate.issuer_name());
    out.claimed = found.claimed;
    out.bad_stamp = found.bad_stamp;
    out.stamp = found
        .stamps
        .iter()
        .map(|s| stamp(s, sources))
        // The earliest that is proven, else the earliest.
        .min_by_key(|s| (!s.proven, s.at));

    // The time to judge the certificate at: when it is shown to have signed,
    // else now.
    let shown = out.stamp.as_ref().filter(|s| s.proven).map(|s| s.at);
    let at = shown.unwrap_or(sources.now);
    let chain = document::trusted_chain(certificate, carried, at);

    let country = trusted_list::country_of_issuer(certificate);
    let list = country
        .as_deref()
        .map(|c| sources.lists.country(c, sources.lists_fetcher, sources.now));
    let mut listed = None;
    let finding = match &list {
        Some(Ok(list)) => {
            let (finding, provider, chain) = list.qualified(certificate, carried, at);
            listed = chain;
            if !matches!(finding, Finding::NotQualified | Finding::Unknown)
                && let Some(provider) = provider
            {
                out.voucher = Voucher::List {
                    country: list.territory.clone(),
                    provider,
                };
            }
            Some(finding)
        }
        _ => None,
    };
    if out.voucher == Voucher::Nobody && chain.is_some() {
        out.voucher = Voucher::Device;
    }

    // The chain to who vouches for it, else to a listed authority.
    let vouched = match out.voucher {
        Voucher::Device => chain,
        _ => listed,
    };
    out.revocation = revoked(vouched.as_deref().unwrap_or_default(), sources);
    let ended = document::unix(certificate.not_after()).unwrap_or(0);
    out.fault = if !document::signs_documents(certificate) {
        Some(Fault::NotForSigning)
    } else if document::weak(certificate, vouched.as_deref().unwrap_or(carried)) {
        Some(Fault::WeakKey)
    } else if document::valid_at(certificate, at) {
        None
    } else if ended < at {
        Some(Fault::Ended(ended))
    } else {
        Some(Fault::NotYetValid)
    };
    out.qualified = match (finding, &list) {
        _ if sources.fetcher.is_none() && finding.is_none() => Qualified::NotAsked,
        (None, None) => Qualified::Unknown(Doubt::NoCountry),
        (None, _) => Qualified::Unknown(Doubt::NoList),
        // An ended certificate matches no service, which says nothing of it.
        (Some(_), _) if out.fault.is_some() => Qualified::Unknown(Doubt::Certificate),
        (Some(Finding::NotQualified), _) => Qualified::No,
        (Some(Finding::Unknown), _) => Qualified::Unknown(Doubt::List),
        (Some(_), _) if !out.revocation.settled() => Qualified::Unknown(Doubt::Revocation),
        (Some(Finding::Signatures { device: true }), _) => Qualified::Signature,
        (Some(Finding::Seals { device: true }), _) => Qualified::Seal,
        (Some(Finding::Former { device: true }), _) => Qualified::Former,
        (Some(Finding::Former { .. }), _) => Qualified::FormerCertificate,
        (Some(Finding::Signatures { .. } | Finding::Seals { .. }), _) => Qualified::CertificateOnly,
    };
    out
}

/// What a timestamp comes to: proven where its authority is vouched for, by
/// this device or its country's list, and wasn't revoked.
fn stamp(found: &Timestamp, sources: &Sources<'_>) -> Stamp {
    let (certificate, carried) = (&found.certificate, &found.carried);
    let chain = document::trusted_chain(certificate, carried, found.at);
    let list = trusted_list::country_of_subject(certificate).and_then(|c| {
        sources
            .lists
            .country(&c, sources.lists_fetcher, sources.now)
            .ok()
    });
    let listed = list
        .as_ref()
        .and_then(|l| l.timestamps(certificate, carried, found.at));
    let by = listed
        .as_ref()
        .map_or_else(|| named(certificate.subject_name()), |(n, _)| n.clone());
    let proven = match listed.map(|(_, chain)| chain).or(chain) {
        Some(chain) if document::weak(certificate, &chain) => false,
        // The list's word on this very certificate is all there is to ask.
        Some(chain) => chain.len() == 1 || revoked(&chain, sources).settled(),
        None => false,
    };
    Stamp {
        at: found.at,
        by,
        proven,
    }
}

/// A name's part of this kind, made safe to show.
fn first(name: &openssl::x509::X509NameRef, nid: openssl::nid::Nid) -> String {
    let text = name
        .entries_by_nid(nid)
        .next()
        .and_then(|e| e.data().to_string().ok())
        .unwrap_or_default();
    crate::sync::apart::clean_name(&text)
}

/// Who a certificate's name is of: its common name, else its organization.
fn named(name: &openssl::x509::X509NameRef) -> String {
    use openssl::nid::Nid;
    [Nid::COMMONNAME, Nid::ORGANIZATIONNAME]
        .into_iter()
        .map(|nid| first(name, nid))
        .find(|n| !n.is_empty())
        .unwrap_or_default()
}

/// Whether the certificate `chain` begins with, or an authority above it,
/// was revoked: `chain` is the one that was verified, and ends with the
/// authority trusted, which isn't asked about. Good only where the issuer of
/// each one before it says so. Without a chain nobody is asked: whatever an
/// authority nobody vouches for says of its certificates is worth nothing.
fn revoked(chain: &[X509], sources: &Sources<'_>) -> Revocation {
    let unknown = |why: String| match sources.fetcher {
        Some(_) => Revocation::Unknown(why),
        None => Revocation::NotAsked,
    };
    let Some(certificate) = chain.first() else {
        return unknown(String::new());
    };
    if sources
        .added
        .as_ref()
        .is_some_and(|crls| document::revoked_by(certificate, chain, crls))
    {
        return Revocation::Revoked;
    }
    if chain.len() < 2 || chain.len() > MAX_CHAIN {
        return unknown(String::new());
    }
    let mut out = Revocation::Good;
    for pair in chain.windows(2) {
        let [subject, issuer] = pair else { break };
        let status =
            revocation::status(subject, issuer, &sources.crls, sources.fetcher, sources.now);
        out = out.and(match status {
            Status::Revoked => return Revocation::Revoked,
            Status::Good => Revocation::Good,
            Status::NotPublished => Revocation::NotPublished,
            Status::Unknown(why) => unknown(why),
        });
    }
    out
}

#[cfg(any(
    test,
    all(debug_assertions, any(target_os = "macos", target_os = "linux"))
))]
impl Report {
    /// Two signatures as the dev driver shows them, before and after asking.
    pub fn staged(asked: bool) -> Self {
        let ana = DocumentSignature {
            integrity: Integrity::Intact,
            coverage: Coverage::AddedTo,
            signer: "Ana Kask".into(),
            organization: "Example OÜ".into(),
            issuer: "Example Qualified CA".into(),
            claimed: Some(1_780_315_200),
            stamp: None,
            bad_stamp: false,
            fault: None,
            voucher: Voucher::Nobody,
            revocation: Revocation::NotAsked,
            qualified: Qualified::NotAsked,
        };
        let listed = DocumentSignature {
            voucher: Voucher::List {
                country: "EE".into(),
                provider: "Example Trust Services".into(),
            },
            revocation: Revocation::Good,
            stamp: Some(Stamp {
                at: 1_780_315_200,
                by: "Example Time".into(),
                proven: true,
            }),
            qualified: Qualified::Signature,
            ..ana.clone()
        };
        let seal = DocumentSignature {
            coverage: Coverage::Whole,
            signer: "Example OÜ".into(),
            qualified: Qualified::Unknown(Doubt::NoList),
            revocation: Revocation::Unknown(String::new()),
            ..ana.clone()
        };
        Self {
            found: Arc::default(),
            signatures: vec![if asked { listed } else { ana }, seal],
            asked,
        }
    }
}

#[cfg(test)]
#[path = "esign/tests.rs"]
mod tests;
