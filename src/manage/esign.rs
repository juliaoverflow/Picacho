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
use crate::manage::smime::budget::Budget;
use crate::manage::smime::document;
use crate::manage::smime::evidence::Evidence;
use crate::manage::smime::revocation::{CrlCache, RevocationFetcher};
use openssl::x509::X509;
use std::sync::Arc;

mod asic;
mod c14n;
#[cfg(test)]
mod hostile_tests;
#[cfg(test)]
mod later_tests;
mod lists;
mod mail;
#[cfg(test)]
mod mutation_tests;
#[cfg(test)]
mod notice_tests;
mod online;
mod pdf;
mod pdf_file;
#[cfg(test)]
mod preview_tests;
mod proof;
mod read;
#[cfg(test)]
mod review_tests;
#[cfg(test)]
mod second_review_tests;
#[cfg(test)]
mod testing;
#[cfg(test)]
mod third_review_tests;
mod trusted_list;
mod xades;
mod xml;
mod xmldsig;

pub(in crate::manage) use mail::Decrypted;
pub use mail::worth_checking;

use lists::Lists;
use proof::Proof;
use trusted_list::Finding;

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
    /// Reading it takes more than is spent on a file (`Budget`).
    TooMuch,
    /// A PDF that other readers may find other objects in.
    Ambiguous,
    /// It is large: read once the person asks (`Backend::
    /// check_large_document`).
    NotYet,
}

/// How much of the file a signature is over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Coverage {
    /// All of it, signatures aside.
    Whole,
    /// All there was when it was made; something was added since, and what
    /// shows may not be what was signed.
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
    /// It hadn't been when the document was signed, as its issuer said at
    /// the time or since; what it is now isn't known.
    GoodThen,
    /// It was, then, after the document is shown to have been signed.
    RevokedLater(i64),
    Revoked,
    /// Asked, without an answer that says.
    Unknown(String),
}

impl Revocation {
    /// Whether it is known not to have been revoked when it signed: RFC
    /// 9608 §4 has a certificate without published revocation taken as it
    /// is.
    fn settled(&self) -> bool {
        matches!(
            self,
            Self::Good | Self::NotPublished | Self::GoodThen | Self::RevokedLater(_)
        )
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
    /// The files it is of, where they aren't the attachment itself: those
    /// in a container, or another attachment.
    pub of: Vec<String>,
    /// The files in its container it isn't of.
    pub leaves: Vec<String>,
}

/// What was read of a document's signatures, before anyone is asked.
struct Found {
    integrity: Integrity,
    coverage: Coverage,
    certificate: Option<X509>,
    claimed: Option<i64>,
    evidence: Evidence,
    /// The files it is of, where they aren't the attachment itself, and
    /// those with them that it isn't of.
    of: Vec<String>,
    leaves: Vec<String>,
}

/// A signed document: `None` of these is made for one that isn't.
#[derive(Clone)]
pub struct Report {
    found: Arc<Vec<Found>>,
    pub signatures: Vec<DocumentSignature>,
    /// The name of the file inside, which can be opened
    /// (`Backend::signed_content`).
    pub holds: Option<String>,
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

/// Who is asked about certificates, and what is known without asking.
struct Sources<'a> {
    lists: &'a Lists,
    lists_fetcher: Option<&'a dyn lists::Fetch>,
    crls: CrlCache,
    /// Revocation lists the person added (Settings → Encryption).
    added: Option<crate::manage::smime::CrlCheck>,
    fetcher: Option<&'a dyn RevocationFetcher>,
    now: i64,
    /// What judging one document may take.
    budget: Budget,
}

/// The report on the attachment at `at`, `None` where it isn't signed.
#[cfg(test)]
fn examine(files: &[read::Attached<'_>], at: usize, sources: &Sources<'_>) -> Option<Report> {
    let read = read::read(files, at, &Budget::new());
    (!read.found.is_empty()).then(|| Report::of(Arc::new(read.found), read.holds, sources))
}

impl Report {
    /// Whether it waits to be asked for.
    pub fn not_yet(&self) -> bool {
        self.signatures
            .iter()
            .any(|s| s.integrity == Integrity::Unchecked(Unchecked::NotYet))
    }
    fn of(found: Arc<Vec<Found>>, holds: Option<String>, sources: &Sources<'_>) -> Self {
        let assessed = |f: &Found| {
            // Before and after: each may take long.
            let judged = (!sources.budget.spent()).then(|| assess(f, sources));
            judged
                .filter(|_| !sources.budget.spent())
                .unwrap_or_else(|| assess(&Found::unchecked(Unchecked::TooMuch), sources))
        };
        Self {
            signatures: found.iter().map(assessed).collect(),
            found,
            holds,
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
        of: found.of.clone(),
        leaves: found.leaves.clone(),
    };
    let (Integrity::Intact, Some(certificate)) = (found.integrity, &found.certificate) else {
        return out;
    };
    let mut proof = Proof::new(&found.evidence, sources);
    let pool = found.evidence.pool();
    let carried = &pool;
    let subject = certificate.subject_name();
    out.organization = first(subject, openssl::nid::Nid::ORGANIZATIONNAME);
    out.signer = named(subject);
    out.issuer = named(certificate.issuer_name());
    out.claimed = found.claimed;
    out.bad_stamp = found.evidence.stamps.iter().any(|s| s.read.is_none());
    out.stamp = proof
        .stamps()
        .into_iter()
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
    out.revocation = proof.revocation(vouched.as_deref().unwrap_or_default(), shown);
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
            of: Vec::new(),
            leaves: Vec::new(),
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
            holds: None,
            asked,
        }
    }
}

#[cfg(test)]
#[path = "esign/tests.rs"]
mod tests;
