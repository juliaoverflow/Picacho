//! The EU's trusted lists (ETSI TS 119 612): the Commission's list of the
//! countries' lists (LOTL), and each country's list of the services its
//! authority grants qualified status. What they say of a certificate is
//! worked out as ETSI TS 119 615 has it, by the rules of the eIDAS
//! regulation, and for what is from before it applied (1 July 2016) by
//! those of the directive before it (1999/93/EC).
//!
//! A list says anything only once its signature is checked: the LOTL's by a
//! certificate published in the Official Journal (or one that followed from
//! those, pivot by pivot and notice by notice), a country's by one the LOTL
//! names for it.
use super::xml::{self, TRUSTED_LIST};
use super::{Coverage, Integrity, xmldsig};
use crate::manage::smime::budget::Budget;
use crate::manage::smime::document::{self, QcStatements};
use crate::manage::smime::revocation;
use openssl::hash::MessageDigest;
use openssl::x509::{X509, X509Ref};
use roxmltree::Node;
use std::sync::Arc;

pub(super) const LOTL_URL: &str = "https://ec.europa.eu/tools/lotl/eu-lotl.xml";
/// The notice in the Official Journal the certificates below are from.
const JOURNAL_URL: &str = "https://eur-lex.europa.eu/eli/C/2026/1944/oj";
/// SHA-256 of the certificates that may sign the LOTL: Official Journal
/// C/2026/1944 (15 April 2026), §1.
const JOURNAL: [&str; 6] = [
    "c0641c4f7d56c431b1c924742db7fce9c1eef7d7fd212113a2768486b3abcdc5",
    "e0a620fbb6747362bb933ac44169d676a553444716cf5f31605f12a22b8396b1",
    "df7e29360c34b2b8d6d5f40325c1d4d12c9922cecd33b7407674a74b2b3ca1e5",
    "b63d416744e7098bf9ec2caa596a93bc2468e37f8284ba65ecc061711bcbaa18",
    "236103f03a8031ae8f47f9059bf8de38564cdbfebedde4a597d50f8980aa653b",
    "d2064fdd70f6982dcc516b86d9d5c56aea939417c624b2e478c0b29de54f8474",
];
/// How long reading a list may take.
const TIME: std::time::Duration = std::time::Duration::from_secs(60);
/// The most pivots followed from the Journal's certificates to today's.
const MAX_PIVOTS: usize = 32;

const TSL: &str = "http://uri.etsi.org/02231/v2#";
const QUALIFICATIONS: &str =
    "http://uri.etsi.org/TrstSvc/SvcInfoExt/eSigDir-1999-93-EC-TrustedList/#";
/// XAdES' namespace, which the lists' schema takes a type from.
const XADES: &str = "http://uri.etsi.org/01903/v1.3.2#";
const SERVICE: &str = "http://uri.etsi.org/TrstSvc/Svctype/";
const STATUS: &str = "http://uri.etsi.org/TrstSvc/TrustedList/Svcstatus/";
const EXTENSION: &str = "http://uri.etsi.org/TrstSvc/TrustedList/SvcInfoExt/";
/// TS 119 612 §5.5.9.2.3's qualifiers. Another could mean anything.
const QUALIFIERS: [&str; 13] = [
    "QCWithSSCD",
    "QCNoSSCD",
    "QCSSCDStatusAsInCert",
    "QCWithQSCD",
    "QCNoQSCD",
    "QCQSCDStatusAsInCert",
    "QCQSCDManagedOnBehalf",
    "QCForLegalPerson",
    "QCForESig",
    "QCForESeal",
    "QCForWSA",
    "NotQualified",
    "QCStatement",
];
/// 30 June 2016, 22:00 UTC (TS 119 615 PRO-4.4.4-07).
const EIDAS: i64 = 1_467_324_000;

pub(super) fn sha256(certificate: &X509Ref) -> String {
    certificate
        .digest(MessageDigest::sha256())
        .map(|d| d.iter().map(|b| format!("{b:02x}")).collect())
        .unwrap_or_default()
}

/// Certificates by their SHA-256: who may sign a list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Signers(Vec<String>);

/// A notice in the Official Journal, by its address, and the certificates
/// in it that may sign the LOTL.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Journal {
    pub url: String,
    pub signers: Signers,
}

impl Journal {
    /// The one known here.
    pub fn known() -> Self {
        Self::with(Signers(JOURNAL.iter().map(|s| (*s).to_owned()).collect()))
    }
    /// With other certificates in its place (tests).
    pub fn with(signers: Signers) -> Self {
        Self {
            url: JOURNAL_URL.to_owned(),
            signers,
        }
    }
}

impl Signers {
    pub fn of<'a>(certificates: impl IntoIterator<Item = &'a X509>) -> Self {
        Self(certificates.into_iter().map(|c| sha256(c)).collect())
    }
    fn has(&self, certificate: &X509Ref) -> bool {
        self.0.contains(&sha256(certificate))
    }
}

/// A list whose signature was checked.
pub(super) struct List {
    pub territory: String,
    pub sequence: u64,
    /// When the next is due, as seconds since 1970.
    next: Option<i64>,
    /// When it was issued, for one that is the last: it says so by having
    /// an empty NextUpdate (TS 119 612 §5.3.15).
    closed: Option<i64>,
    /// Its signer's certificate.
    signer: X509,
    /// Where the scheme is described: a LOTL's pivots and Journal notices.
    about: Vec<String>,
    pointers: Vec<Pointer>,
    services: Vec<Service>,
    /// Some service couldn't be read: one not found may be there.
    incomplete: bool,
}

/// Where another list is, and who may sign it.
struct Pointer {
    territory: String,
    url: String,
    xml: bool,
    signers: Vec<X509>,
}

/// A service of a qualified trust service provider.
struct Service {
    /// `CA/QC` (qualified certificates) or `TSA/QTST` (qualified timestamps).
    kind: String,
    /// Its provider's names and trade names; the one shown first.
    provider: Arc<Vec<String>>,
    certificates: Vec<X509>,
    /// What it was when: the newest first.
    states: Vec<State>,
}

struct State {
    since: i64,
    status: String,
    /// What it is for (`ForeSignatures`, `ForeSeals`).
    purposes: Vec<String>,
    qualifications: Vec<Qualification>,
    /// A critical extension not understood here.
    unknown: bool,
}

/// Qualifiers (`QCWithQSCD`, `NotQualified`) for the certificates `criteria`
/// match.
struct Qualification {
    qualifiers: Vec<String>,
    criteria: Criteria,
}

enum Criteria {
    All(Vec<Criteria>),
    Any(Vec<Criteria>),
    None(Vec<Criteria>),
    KeyUsage(Vec<(String, bool)>),
    Policies(Vec<String>),
    ExtendedKeyUsage(Vec<String>),
    SubjectAttributes(Vec<String>),
    /// One defined elsewhere.
    Unknown,
}

/// Why a list isn't used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Refused {
    /// Not a trusted list, or one that can't be read.
    Unreadable,
    /// Not signed, all of it, by who may sign it.
    Unsigned,
}

impl List {
    /// Reads a list signed by one of `signers`. What is read is the very
    /// document whose signature was checked.
    pub fn open(bytes: &[u8], signers: &Signers) -> Result<Self, Refused> {
        let budget = Budget::lasting(TIME);
        let text = xml::text_of(bytes, TRUSTED_LIST).ok_or(Refused::Unreadable)?;
        let doc = xml::parse(&text, TRUSTED_LIST, &budget).ok_or(Refused::Unreadable)?;
        let root = doc.root_element();
        if !root.has_tag_name((TSL, "TrustServiceStatusList")) {
            return Err(Refused::Unreadable);
        }
        let mut signatures = xmldsig::signatures(&doc, &xmldsig::NoFiles, &budget);
        let signature = signatures
            .pop()
            .filter(|_| signatures.is_empty())
            .filter(|s| s.integrity == Integrity::Intact && s.coverage == Coverage::Whole)
            .ok_or(Refused::Unsigned)?;
        let signer = signature
            .certificate
            .filter(|c| signers.has(c))
            .ok_or(Refused::Unsigned)?;
        Self::read(root, signer).ok_or(Refused::Unreadable)
    }
    fn read(root: Node<'_, '_>, signer: X509) -> Option<Self> {
        let scheme = child(root, "SchemeInformation")?;
        let pointers = child(scheme, "PointersToOtherTSL")
            .map(|p| children(p, "OtherTSLPointer").filter_map(pointer).collect())
            .unwrap_or_default();
        let mut services = Vec::new();
        let mut incomplete = false;
        for provider in child(root, "TrustServiceProviderList")
            .into_iter()
            .flat_map(|l| children(l, "TrustServiceProvider"))
        {
            let names = Arc::new(provider_names(provider));
            for node in child(provider, "TSPServices")
                .into_iter()
                .flat_map(|s| children(s, "TSPService"))
            {
                let kind = child(node, "ServiceInformation")
                    .and_then(|i| text(i, "ServiceTypeIdentifier"));
                let kind = kind.as_deref().and_then(|k| k.strip_prefix(SERVICE));
                if let Some(kind @ ("CA/QC" | "TSA/QTST")) = kind {
                    match service(node, kind, &names) {
                        Some(service) => services.push(service),
                        None => incomplete = true,
                    }
                }
            }
        }
        Some(Self {
            territory: text(scheme, "SchemeTerritory")?,
            sequence: text(scheme, "TSLSequenceNumber")?.parse().ok()?,
            next: child(scheme, "NextUpdate")
                .and_then(|n| text(n, "dateTime"))
                .and_then(|t| time(&t)),
            closed: child(scheme, "NextUpdate")
                .filter(|n| !n.children().any(|c| c.is_element()))
                .and_then(|_| time(&text(scheme, "ListIssueDateTime")?)),
            signer,
            about: child(scheme, "SchemeInformationURI")
                .into_iter()
                .flat_map(|n| children(n, "URI"))
                .filter_map(xml::text)
                .map(|t| t.trim().to_owned())
                .collect(),
            pointers,
            services,
            incomplete,
        })
    }
    /// Whether it is still by one of `signers`.
    pub fn signed_by(&self, signers: &Signers) -> bool {
        signers.has(&self.signer)
    }
    /// Whether the next list isn't due yet; the last one stays what was so
    /// until it was issued.
    pub fn current(&self, now: i64) -> bool {
        self.closed.is_some() || self.next.is_some_and(|next| now < next)
    }
    /// Where `country`'s list is, and who may sign it.
    pub fn country(&self, country: &str) -> Option<(&str, Signers)> {
        let mut found = self
            .pointers
            .iter()
            .filter(|p| p.xml && p.territory == country);
        let pointer = found.next()?;
        found
            .next()
            .is_none()
            .then(|| (pointer.url.as_str(), Signers::of(&pointer.signers)))
    }
}

/// Gives the pivot at an address, as the opener it is given reads it.
pub(super) type Pivots<'a> = dyn FnMut(&str, &dyn Fn(&[u8]) -> Option<List>) -> Option<List> + 'a;

/// The LOTL in `bytes`, its signer's certificate traced to the Official
/// Journal's (TS 119 615 §4.1.4), each pivot between had from `pivot`; and
/// the notice that has come out since, where it names one.
pub(super) fn open_lotl(
    bytes: &[u8],
    journal: &Journal,
    pivot: &mut Pivots<'_>,
) -> Result<(List, Option<Journal>), Refused> {
    // Opened by whoever signed it first, to learn which pivots there are:
    // nothing it says counts until they are followed.
    let lotl = self_signed(bytes)?;
    if lotl.territory != "EU" {
        return Err(Refused::Unreadable);
    }
    let journal_at = lotl
        .about
        .iter()
        .position(|u| *u == journal.url)
        .ok_or(Refused::Unsigned)?;
    let is_pivot = |u: &&String| u.starts_with("https://") && u.ends_with(".xml");
    let pivots: Vec<&String> = lotl.about[..journal_at].iter().filter(is_pivot).collect();
    if pivots.len() > MAX_PIVOTS {
        return Err(Refused::Unsigned);
    }
    // The oldest is signed by one of the Journal's, each next by one of
    // those the one before it names.
    let mut signers = journal.signers.clone();
    let mut named = Vec::new();
    for url in pivots.into_iter().rev() {
        let pivot =
            pivot(url, &|bytes| List::open(bytes, &signers).ok()).ok_or(Refused::Unsigned)?;
        signers = own_signers(&pivot)?;
        if !signers.has(&pivot.signer) {
            return Err(Refused::Unsigned);
        }
        named.push((url, signers.clone()));
    }
    let own = own_signers(&lotl)?;
    if !signers.has(&lotl.signer) || !own.has(&lotl.signer) {
        return Err(Refused::Unsigned);
    }
    // PRO-4.1.4-17: a newer notice stands before the one known. Its
    // certificates are those of the pivot right after it, or, where nothing
    // has changed since it came out, the LOTL's own. Where neither is so
    // they are only in the notice.
    let next = lotl.about[..journal_at]
        .iter()
        .position(|u| u.starts_with("https://") && !u.ends_with(".xml"))
        .and_then(|at| {
            let after = named.iter().find(|(url, _)| **url == lotl.about[at + 1]);
            let signers = match after {
                Some((_, signers)) => signers.clone(),
                None if at == 0 => own,
                None => return None,
            };
            Some(Journal {
                url: lotl.about[at].clone(),
                signers,
            })
        });
    Ok((lotl, next))
}

/// Who a LOTL says may sign it.
fn own_signers(lotl: &List) -> Result<Signers, Refused> {
    lotl.country("EU")
        .map(|(_, signers)| signers)
        .ok_or(Refused::Unsigned)
}

/// A list by whoever signed it.
fn self_signed(bytes: &[u8]) -> Result<List, Refused> {
    let budget = Budget::lasting(TIME);
    let text = xml::text_of(bytes, TRUSTED_LIST).ok_or(Refused::Unreadable)?;
    let doc = xml::parse(&text, TRUSTED_LIST, &budget).ok_or(Refused::Unreadable)?;
    let signer = xmldsig::signatures(&doc, &xmldsig::NoFiles, &budget)
        .into_iter()
        .find_map(|s| s.certificate)
        .ok_or(Refused::Unsigned)?;
    List::open(bytes, &Signers::of([&signer]))
}

fn child<'a, 'i>(node: Node<'a, 'i>, name: &str) -> Option<Node<'a, 'i>> {
    xml::child(node, TSL, name)
}
fn children<'a, 'i>(node: Node<'a, 'i>, name: &str) -> impl Iterator<Item = Node<'a, 'i>> {
    xml::children(node, TSL, name)
}
fn text(node: Node<'_, '_>, name: &str) -> Option<String> {
    Some(xml::text(child(node, name)?)?.trim().to_owned())
}
fn time(text: &str) -> Option<i64> {
    chrono::DateTime::parse_from_rfc3339(text)
        .ok()
        .map(|t| t.timestamp())
}

/// The certificates of a ServiceDigitalIdentity.
fn identities(node: Node<'_, '_>) -> Vec<X509> {
    children(node, "DigitalId")
        .filter_map(|id| child(id, "X509Certificate"))
        .filter_map(|c| X509::from_der(&xml::base64(c)?).ok())
        .collect()
}

fn pointer(node: Node<'_, '_>) -> Option<Pointer> {
    let more = child(node, "AdditionalInformation")?;
    let other = || children(more, "OtherInformation");
    Some(Pointer {
        territory: other().find_map(|o| text(o, "SchemeTerritory"))?,
        url: text(node, "TSLLocation")?,
        xml: other().any(|o| {
            o.descendants()
                .filter(|n| n.tag_name().name() == "MimeType")
                .filter_map(xml::text)
                .any(|t| t.trim() == "application/vnd.etsi.tsl+xml")
        }),
        signers: child(node, "ServiceDigitalIdentities")
            .into_iter()
            .flat_map(|n| children(n, "ServiceDigitalIdentity"))
            .flat_map(identities)
            .collect(),
    })
}

/// A provider's names and trade names in every language, the English name
/// first where there is one.
fn provider_names(provider: Node<'_, '_>) -> Vec<String> {
    let Some(information) = child(provider, "TSPInformation") else {
        return Vec::new();
    };
    let mut names: Vec<(bool, String)> = ["TSPName", "TSPTradeName"]
        .iter()
        .filter_map(|tag| child(information, tag))
        .flat_map(|n| children(n, "Name"))
        .filter_map(|n| {
            let language = n.attribute(("http://www.w3.org/XML/1998/namespace", "lang"));
            Some((language != Some("en"), xml::text(n)?.trim().to_owned()))
        })
        .collect();
    names.sort_by_key(|(other, _)| *other);
    names.into_iter().map(|(_, name)| name).collect()
}

/// `None` where any of it can't be read, its history included.
fn service(node: Node<'_, '_>, kind: &str, provider: &Arc<Vec<String>>) -> Option<Service> {
    let information = child(node, "ServiceInformation")?;
    let mut states = vec![state(information)?];
    for instance in child(node, "ServiceHistory")
        .into_iter()
        .flat_map(|h| children(h, "ServiceHistoryInstance"))
    {
        states.push(state(instance)?);
    }
    Some(Service {
        kind: kind.to_owned(),
        provider: provider.clone(),
        certificates: identities(child(information, "ServiceDigitalIdentity")?),
        states,
    })
}

fn state(node: Node<'_, '_>) -> Option<State> {
    let mut out = State {
        since: time(&text(node, "StatusStartingTime")?)?,
        status: text(node, "ServiceStatus")?
            .strip_prefix(STATUS)?
            .to_owned(),
        purposes: Vec::new(),
        qualifications: Vec::new(),
        unknown: false,
    };
    for extension in child(node, "ServiceInformationExtensions")
        .into_iter()
        .flat_map(|e| children(e, "Extension"))
    {
        let mut understood = false;
        for content in extension.children().filter(Node::is_element) {
            if content.has_tag_name((TSL, "AdditionalServiceInformation")) {
                understood = true;
                let purpose =
                    text(content, "URI").and_then(|u| u.strip_prefix(EXTENSION).map(str::to_owned));
                out.purposes.extend(purpose);
            } else if content.has_tag_name((QUALIFICATIONS, "Qualifications")) {
                understood = true;
                for element in xml::children(content, QUALIFICATIONS, "QualificationElement") {
                    out.qualifications.push(qualification(element));
                }
            } else {
                // These say nothing of how certificates are qualified.
                understood |= matches!(
                    content.tag_name().name(),
                    "TakenOverBy" | "ExpiredCertsRevocationInfo"
                );
            }
        }
        out.unknown |= !understood && extension.attribute("Critical") == Some("true");
    }
    Some(out)
}

fn qualification(node: Node<'_, '_>) -> Qualification {
    Qualification {
        qualifiers: xml::child(node, QUALIFICATIONS, "Qualifiers")
            .into_iter()
            .flat_map(|q| xml::children(q, QUALIFICATIONS, "Qualifier"))
            .filter_map(|q| q.attribute("uri"))
            .map(|uri| uri.trim().trim_start_matches(EXTENSION).to_owned())
            .collect(),
        criteria: xml::child(node, QUALIFICATIONS, "CriteriaList")
            .map_or(Criteria::Unknown, criteria),
    }
}

/// TS 119 612 §5.5.9.2.2. Nesting is bounded by the XML's.
fn criteria(node: Node<'_, '_>) -> Criteria {
    let inner = node
        .children()
        .filter(Node::is_element)
        .filter(|n| n.tag_name().name() != "Description")
        .map(|n| {
            let identifiers = |space: &str, name: &str| {
                n.descendants()
                    .filter(|d| d.has_tag_name((space, name)))
                    .filter_map(xml::text)
                    .map(|t| t.trim().trim_start_matches("urn:oid:").to_owned())
                    .collect::<Vec<_>>()
            };
            match n.tag_name().name() {
                "CriteriaList" => criteria(n),
                "KeyUsage" => Criteria::KeyUsage(
                    xml::children(n, QUALIFICATIONS, "KeyUsageBit")
                        .filter_map(|bit| {
                            let set = matches!(xml::text(bit)?.trim(), "true" | "1");
                            Some((bit.attribute("name")?.to_owned(), set))
                        })
                        .collect(),
                ),
                "PolicySet" => Criteria::Policies(identifiers(XADES, "Identifier")),
                "otherCriteriaList" => Criteria::All(
                    n.children()
                        .filter(Node::is_element)
                        .map(|other| {
                            let ids = other
                                .descendants()
                                .filter(|d| {
                                    matches!(d.tag_name().name(), "KeyPurposeId" | "AttributeOID")
                                })
                                .filter_map(|d| {
                                    let id = d
                                        .descendants()
                                        .find(|i| i.has_tag_name((XADES, "Identifier")));
                                    xml::text(id.unwrap_or(d))
                                })
                                .map(|t| t.trim().trim_start_matches("urn:oid:").to_owned())
                                .collect();
                            match other.tag_name().name() {
                                "ExtendedKeyUsage" => Criteria::ExtendedKeyUsage(ids),
                                "CertSubjectDNAttribute" => Criteria::SubjectAttributes(ids),
                                _ => Criteria::Unknown,
                            }
                        })
                        .collect(),
                ),
                _ => Criteria::Unknown,
            }
        })
        .collect();
    match node.attribute("assert") {
        Some("all") => Criteria::All(inner),
        Some("atLeastOne") => Criteria::Any(inner),
        Some("none") => Criteria::None(inner),
        _ => Criteria::Unknown,
    }
}

/// What criteria ask about in a certificate.
struct Contents {
    key_usage: Option<Vec<&'static str>>,
    policies: Vec<String>,
    purposes: Vec<String>,
    attributes: Vec<String>,
}

const KEY_USAGES: [&str; 9] = [
    "digitalSignature",
    "nonRepudiation",
    "keyEncipherment",
    "dataEncipherment",
    "keyAgreement",
    "keyCertSign",
    "crlSign",
    "encipherOnly",
    "decipherOnly",
];

impl Contents {
    fn of(certificate: &X509Ref) -> Option<Self> {
        use x509_parser::extensions::ParsedExtension;
        let der = certificate.to_der().ok()?;
        let (_, parsed) = x509_parser::parse_x509_certificate(&der).ok()?;
        let mut out = Self {
            key_usage: parsed.key_usage().ok()?.map(|usage| {
                KEY_USAGES
                    .iter()
                    .enumerate()
                    .filter(|(bit, _)| usage.value.flags >> bit & 1 == 1)
                    .map(|(_, name)| *name)
                    .collect()
            }),
            policies: Vec::new(),
            purposes: Vec::new(),
            attributes: parsed
                .subject()
                .iter_attributes()
                .map(|a| a.attr_type().to_id_string())
                .collect(),
        };
        for extension in parsed.extensions() {
            match extension.parsed_extension() {
                ParsedExtension::CertificatePolicies(policies) => out
                    .policies
                    .extend(policies.iter().map(|p| p.policy_id.to_id_string())),
                ParsedExtension::ExtendedKeyUsage(usage) => {
                    let known = [
                        (usage.server_auth, "1.3.6.1.5.5.7.3.1"),
                        (usage.client_auth, "1.3.6.1.5.5.7.3.2"),
                        (usage.code_signing, "1.3.6.1.5.5.7.3.3"),
                        (usage.email_protection, "1.3.6.1.5.5.7.3.4"),
                        (usage.time_stamping, "1.3.6.1.5.5.7.3.8"),
                        (usage.ocsp_signing, "1.3.6.1.5.5.7.3.9"),
                        (usage.any, "2.5.29.37.0"),
                    ];
                    out.purposes.extend(
                        known
                            .iter()
                            .filter(|(set, _)| *set)
                            .map(|(_, oid)| (*oid).to_owned()),
                    );
                    out.purposes
                        .extend(usage.other.iter().map(|oid| oid.to_id_string()));
                }
                _ => {}
            }
        }
        Some(out)
    }
}

impl Criteria {
    /// Whether a certificate matches; `None` where that can't be told.
    fn matches(&self, contents: &Contents) -> Option<bool> {
        let each = |inner: &[Self]| -> Vec<Option<bool>> {
            inner.iter().map(|c| c.matches(contents)).collect()
        };
        match self {
            Self::All(inner) => {
                let each = each(inner);
                if each.contains(&Some(false)) {
                    Some(false)
                } else {
                    (!each.contains(&None)).then_some(true)
                }
            }
            Self::Any(inner) => {
                let each = each(inner);
                if each.contains(&Some(true)) {
                    Some(true)
                } else {
                    (!each.contains(&None)).then_some(false)
                }
            }
            Self::None(inner) => {
                let each = each(inner);
                if each.contains(&Some(true)) {
                    Some(false)
                } else {
                    (!each.contains(&None)).then_some(true)
                }
            }
            Self::KeyUsage(bits) => {
                if bits
                    .iter()
                    .any(|(name, _)| !KEY_USAGES.contains(&name.as_str()))
                {
                    return None;
                }
                Some(contents.key_usage.as_ref().is_some_and(|usage| {
                    bits.iter()
                        .all(|(name, set)| usage.contains(&name.as_str()) == *set)
                }))
            }
            Self::Policies(ids) => Some(ids.iter().all(|id| contents.policies.contains(id))),
            Self::ExtendedKeyUsage(ids) => {
                Some(ids.iter().all(|id| contents.purposes.contains(id)))
            }
            Self::SubjectAttributes(ids) => {
                Some(ids.iter().all(|id| contents.attributes.contains(id)))
            }
            Self::Unknown => None,
        }
    }
}

/// What a country's list says of a certificate at some time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Finding {
    /// A qualified certificate for signatures, and whether its key is in a
    /// qualified signature creation device.
    Signatures { device: bool },
    /// The same by the directive before eIDAS, at a time it applied, with
    /// its secure signature creation devices.
    Former { device: bool },
    /// The same for seals.
    Seals { device: bool },
    /// The list has no qualified service it was issued under, or says it
    /// isn't qualified for either.
    NotQualified,
    /// The list can't say, or contradicts itself or the certificate.
    Unknown,
}

/// The country (as the lists name it) whose list tells of a certificate, by
/// its issuer's name (TS 119 615 PRO-4.4.4-01).
pub(super) fn country_of_issuer(certificate: &X509Ref) -> Option<String> {
    country(certificate.issuer_name())
}
/// The same by its own name, for a timestamping authority (PRO-4.6.4-02).
pub(super) fn country_of_subject(certificate: &X509Ref) -> Option<String> {
    country(certificate.subject_name())
}
fn country(name: &openssl::x509::X509NameRef) -> Option<String> {
    let code = name
        .entries_by_nid(openssl::nid::Nid::COUNTRYNAME)
        .next()?
        .data()
        .to_string()
        .ok()?
        .to_ascii_uppercase();
    match code.as_str() {
        "GR" => Some("EL".into()),
        "GB" => Some("UK".into()),
        code if code.len() == 2 && code.bytes().all(|b| b.is_ascii_uppercase()) => {
            Some(code.into())
        }
        _ => None,
    }
}

impl List {
    /// The services of `kind` that `certificate` was issued under or is the
    /// certificate of, each with what it was at `at` (PRO-4.3.4-03).
    /// `None` where its history is out of order.
    fn matching(
        &self,
        kind: &str,
        certificate: &X509,
        carried: &[X509],
        at: i64,
    ) -> Option<Vec<Match<'_>>> {
        // Only services by a name above it in what the signature carries.
        let above: Vec<Vec<u8>> = std::iter::once(certificate)
            .chain(carried)
            .filter_map(|c| c.issuer_name().to_der().ok())
            .collect();
        let itself = sha256(certificate);
        let mut out = Vec::new();
        for service in self.services.iter().filter(|s| s.kind == kind) {
            let chain = service.certificates.iter().find_map(|c| {
                if sha256(c) == itself {
                    return Some(vec![certificate.clone()]);
                }
                let above = c.subject_name().to_der().is_ok_and(|n| above.contains(&n));
                above
                    .then(|| document::chain_under(c, certificate, carried, at))
                    .flatten()
            });
            let Some(chain) = chain else { continue };
            if !service.states.is_sorted_by(|a, b| a.since > b.since) {
                return None;
            }
            if let Some(state) = service.states.iter().find(|s| s.since <= at) {
                out.push(Match {
                    service,
                    state,
                    chain,
                });
            }
        }
        Some(out)
    }
    /// TS 119 615 §4.4 and §4.5: what this list, its issuer's country's,
    /// says of `certificate` at `at`, the provider's name, and the chain
    /// to its service.
    pub fn qualified(
        &self,
        certificate: &X509,
        carried: &[X509],
        at: i64,
    ) -> (Finding, Option<String>, Option<Vec<X509>>) {
        let issued = certificate.not_before();
        let Some(issued) = document::unix(issued) else {
            return (Finding::Unknown, None, None);
        };
        let (now, provider, chain) = self.qualified_at(certificate, carried, at);
        // PRO-4.4.4-34 to -36: it must have been the same when issued.
        let (then, ..) = self.qualified_at(certificate, carried, issued);
        let same = match (now, then) {
            // Whether its key is in a device is asked for `at` alone, and
            // both regimes' are for signatures.
            (
                Finding::Signatures { .. } | Finding::Former { .. },
                Finding::Signatures { .. } | Finding::Former { .. },
            )
            | (Finding::Seals { .. }, Finding::Seals { .. }) => true,
            _ => now == then,
        };
        let finding = if same { now } else { Finding::Unknown };
        (finding, provider, chain)
    }
    fn qualified_at(
        &self,
        certificate: &X509,
        carried: &[X509],
        at: i64,
    ) -> (Finding, Option<String>, Option<Vec<X509>>) {
        let Some(found) = self.matching("CA/QC", certificate, carried, at) else {
            return (Finding::Unknown, None, None);
        };
        let Some(first) = found.first() else {
            // Told only where what issued it is known, and the list is whole.
            let known = revocation::issuer_in(certificate, carried).is_some();
            let finding = if known && !self.incomplete {
                Finding::NotQualified
            } else {
                Finding::Unknown
            };
            return (finding, None, None);
        };
        let chain = Some(first.chain.clone());
        let names = first.service.provider.clone();
        let shown = names.first().cloned();
        // PRO-4.3.4-11, and PRO-4.4.4-06: the issuer is this provider.
        let unknown = found.iter().any(|m| m.service.provider != names)
            || !names_match(certificate.issuer_name(), &names)
            // What has been so since the last list isn't known.
            || self.closed.is_some_and(|closed| at > closed)
            || found.iter().any(|m| m.state.unknown);
        let claims = QcStatements::of(certificate).filter(|c| !c.elsewhere);
        let (Some(claims), Some(contents), false) = (claims, Contents::of(certificate), unknown)
        else {
            return (Finding::Unknown, shown, chain);
        };
        // PRO-4.4.4-07.
        let Some(issued) = document::unix(certificate.not_before()) else {
            return (Finding::Unknown, shown, chain);
        };
        if at < EIDAS || issued < EIDAS {
            return (former(&found, at, &claims, &contents), shown, chain);
        }
        let signatures = Check::of(&found, "ForeSignatures", &claims, &contents);
        let seals = Check::of(&found, "ForeSeals", &claims, &contents);
        let finding = match (signatures.verdict, seals.verdict) {
            (Verdict::Yes, Verdict::No | Verdict::Unknown) => signatures
                .device(&claims)
                .map(|device| Finding::Signatures { device }),
            (Verdict::No | Verdict::Unknown, Verdict::Yes) => seals
                .device(&claims)
                .map(|device| Finding::Seals { device }),
            (Verdict::No, Verdict::No) => Some(Finding::NotQualified),
            _ => None,
        };
        (finding.unwrap_or(Finding::Unknown), shown, chain)
    }
    /// TS 119 615 §4.6: whether `certificate` was, at `at`, a qualified
    /// timestamping service's: the provider's name, and the chain to the
    /// certificate the list has, which may be this very one.
    pub fn timestamps(
        &self,
        certificate: &X509,
        carried: &[X509],
        at: i64,
    ) -> Option<(String, Vec<X509>)> {
        // What has been so since the last list isn't known.
        if at < EIDAS || self.closed.is_some_and(|closed| at > closed) {
            return None;
        }
        let found = self.matching("TSA/QTST", certificate, carried, at)?;
        let names = found.first()?.service.provider.clone();
        let granted = found.iter().all(|m| {
            m.state.status == "granted" && !m.state.unknown && m.service.provider == names
        });
        // The list's word on this very certificate is all there is to ask.
        let chain = found.into_iter().map(|m| m.chain).min_by_key(Vec::len)?;
        (granted && names_match(certificate.subject_name(), &names))
            .then(|| Some((names.first()?.clone(), chain)))?
    }
}

/// A service a certificate was issued under or is the certificate of, what
/// it was then, and the chain to its certificate.
struct Match<'a> {
    service: &'a Service,
    state: &'a State,
    chain: Vec<X509>,
}

/// Whether a certificate name's organization is one of a provider's names
/// (RFC 5280 §7.1: case and runs of spaces aside).
fn names_match(name: &openssl::x509::X509NameRef, provider: &[String]) -> bool {
    let plain = |s: &str| {
        s.split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase()
    };
    let provider: Vec<String> = provider.iter().map(|n| plain(n)).collect();
    name.entries_by_nid(openssl::nid::Nid::ORGANIZATIONNAME)
        .filter_map(|e| e.data().to_string().ok())
        .any(|o| provider.contains(&plain(&o)))
}

/// Certificate policies of ETSI TS 101 456, by which certificates said they
/// were qualified under the directive: in general, and with their key in a
/// secure signature creation device.
const QCP: &str = "0.4.0.1456.1.2";
const QCP_DEVICE: &str = "0.4.0.1456.1.1";

/// PRO-4.4.4-33 and PRO-4.5.4-03, for a certificate issued, or judged at a
/// time, before eIDAS applied: there were qualified certificates for
/// signatures alone.
fn former(found: &[Match<'_>], at: i64, claims: &QcStatements, contents: &Contents) -> Finding {
    // (d)
    if found
        .iter()
        .any(|m| m.state.status != found[0].state.status)
    {
        return Finding::Unknown;
    }
    let status = found[0].state.status.as_str();
    if at < EIDAS {
        // (f) 1.
        match status {
            "supervisionceased"
            | "supervisionrevoked"
            | "accreditationceased"
            | "accreditationrevoked" => return Finding::NotQualified,
            "undersupervision" | "supervisionincessation" | "accredited" => {}
            _ => return Finding::Unknown,
        }
    } else {
        // (f) 2.
        let signs = |m: &Match<'_>| m.state.purposes.iter().any(|p| p == "ForeSignatures");
        match status {
            _ if !found.iter().any(signs) => return Finding::NotQualified,
            "withdrawn" => return Finding::NotQualified,
            "granted" => {}
            _ => return Finding::Unknown,
        }
    }
    // (g) and (h).
    let Some(check) = Check::qualifiers(found.iter().map(|m| m.state), contents) else {
        return Finding::Unknown;
    };
    let (not, stated) = (check.has("NotQualified"), check.has("QCStatement"));
    if check.has("QCForESeal")
        || check.has("QCForWSA")
        // Directive 1999/93/EC had them for people alone.
        || check.has("QCForLegalPerson")
        || (not && stated)
    {
        return Finding::Unknown;
    }
    // Table 5.
    let policy = |oid: &str| contents.policies.iter().any(|p| p == oid);
    let (qcp, with_device) = (policy(QCP), policy(QCP_DEVICE));
    if not || !(stated || claims.qualified || qcp || with_device) {
        return Finding::NotQualified;
    }
    if at >= EIDAS {
        return check
            .device(claims)
            .map_or(Finding::Unknown, |device| Finding::Signatures { device });
    }
    // Table 6.
    let (with, without) = (check.has("QCWithSSCD"), check.has("QCNoSSCD"));
    if (with && without) || (check.has("QCSSCDStatusAsInCert") && (with || without)) {
        return Finding::Unknown;
    }
    Finding::Former {
        device: with || (!without && (claims.device || with_device)),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Verdict {
    Yes,
    No,
    Unknown,
}

/// One of TS 119 615's two checks, for signatures or for seals.
struct Check {
    verdict: Verdict,
    qualifiers: Vec<String>,
}

impl Check {
    fn of(found: &[Match<'_>], purpose: &str, claims: &QcStatements, contents: &Contents) -> Self {
        let mut out = Self {
            verdict: Verdict::Unknown,
            qualifiers: Vec::new(),
        };
        let states: Vec<&State> = found
            .iter()
            .map(|m| m.state)
            .filter(|s| s.purposes.iter().any(|p| p == purpose))
            .collect();
        // PRO-4.4.4-09 to -10A.
        if states.iter().any(|s| s.status != states[0].status) {
            return out;
        }
        match states.first().map(|s| s.status.as_str()) {
            None | Some("withdrawn") => {
                out.verdict = Verdict::No;
                return out;
            }
            Some("granted") => {}
            Some(_) => return out,
        }
        if let Some(found) = Self::qualifiers(states.into_iter(), contents) {
            out = found;
        } else {
            return out;
        }
        let seals = purpose == "ForeSeals";
        out.verdict = out.table(seals, claims);
        out
    }
    /// PRO-4.4.4-11: the qualifiers of the criteria it matches; `None` where
    /// some aren't known, or can't be told to match.
    fn qualifiers<'a>(
        states: impl Iterator<Item = &'a State>,
        contents: &Contents,
    ) -> Option<Self> {
        let mut qualifiers: Vec<String> = Vec::new();
        for qualification in states.flat_map(|s| &s.qualifications) {
            if qualification.criteria.matches(contents)? {
                qualifiers.extend(qualification.qualifiers.iter().cloned());
            }
        }
        let known = |q: &String| QUALIFIERS.contains(&q.as_str());
        qualifiers.iter().all(known).then_some(Self {
            verdict: Verdict::Unknown,
            qualifiers,
        })
    }
    fn has(&self, qualifier: &str) -> bool {
        self.qualifiers.iter().any(|q| q == qualifier)
    }
    /// Tables 1 (signatures) and 2 (seals), after PRO-4.4.4-12 and -20.
    fn table(&self, seals: bool, claims: &QcStatements) -> Verdict {
        let (ours, other) = if seals {
            ("QCForESeal", "QCForESig")
        } else {
            ("QCForESig", "QCForESeal")
        };
        let (not, stated) = (self.has("NotQualified"), self.has("QCStatement"));
        if self.has(other)
            || self.has("QCForWSA")
            || (not && stated)
            || (!seals && self.has("QCForLegalPerson"))
        {
            return Verdict::Unknown;
        }
        if not {
            return Verdict::No;
        }
        let ours = self.has(ours);
        if ours {
            return if claims.qualified || stated {
                Verdict::Yes
            } else {
                Verdict::No
            };
        }
        if !claims.qualified && !stated {
            return Verdict::No;
        }
        // What kind the certificate says it is; one that says nothing is for
        // signatures, where it says itself that it is qualified (row 1).
        let kinds = (claims.signatures, claims.seals, claims.websites);
        match (seals, kinds) {
            (false, (false, false, false)) if claims.qualified => Verdict::Yes,
            (true, (false, false, false)) if claims.qualified => Verdict::No,
            (_, (false, false, false)) => Verdict::Unknown,
            (false, (true, false, false)) | (true, (false, true, false)) => Verdict::Yes,
            (false, (true, _, _)) | (true, (_, true, _)) => Verdict::Unknown,
            _ => Verdict::No,
        }
    }
    /// PRO-4.5.4-04 and Table 7: whether the key is in a qualified device;
    /// `None` where the qualifiers contradict each other.
    fn device(&self, claims: &QcStatements) -> Option<bool> {
        let (with, without) = (self.has("QCWithQSCD"), self.has("QCNoQSCD"));
        let (managed, stated) = (
            self.has("QCQSCDManagedOnBehalf"),
            self.has("QCQSCDStatusAsInCert"),
        );
        if (self.has("QCWithSSCD") && !with)
            || (self.has("QCNoSSCD") && !without)
            || (without && (with || managed))
            || (stated && (with || without || managed))
        {
            return None;
        }
        Some(if with || managed {
            true
        } else {
            !without && claims.device
        })
    }
}

#[cfg(test)]
#[path = "trusted_list_tests.rs"]
mod tests;
