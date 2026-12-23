//! The checks Settings → Developer → Sync Diagnostics runs when asked (never on its own):
//!
//! - each of an account's servers: a TLS handshake of its own (through
//!   STARTTLS where the account uses it), saying the version and cipher
//!   suite it settled on, the chain the server shows, what's wrong with it,
//!   and whether Picacho accepts it (verified, or by an exception); and the
//!   server's TLSA records (DANE, RFC 6698/7671), validated with DNSSEC and
//!   matched against that chain;
//! - the account's email domain, as other servers deliver to it: its MX
//!   records and whether DNSSEC signs them, its MTA-STS policy (RFC 8461)
//!   and whether it names every MX host, its TLS-RPT reporting addresses
//!   (RFC 8460), and DANE for its MX hosts (RFC 7672, `_25._tcp`);
//! - who may send as that domain: its SPF record and the lookups its tree
//!   takes (RFC 7208), its DKIM keys under the selectors its mail and its
//!   DMARC reports name (RFC 6376), its DMARC policy and whether its
//!   report addresses agreed to take reports (RFC 7489); its BIMI record
//!   and mark certificate; and the OpenPGP key its Web Key Directory
//!   serves for the account's address (WKD);
//! - whether DNS blocklists (RFC 5782) name its MX hosts', its outgoing
//!   servers' addresses or the domain itself (`dnsbl`).
//!
//! The same domain check, alone, is Settings → the account → Domain
//! health; `health` words each result as a row of its table.
//!
//! Where a lookup fails, or DNSSEC finds it bogus, the resolver's own
//! reasons are shown beside it (RFC 8914, `sync::dns::ede`): to read, never
//! to go by.
//!
//! Nothing is sent but what reaching TLS takes, DNS questions, and the
//! domain's policy fetch: no credentials, no mail. Everything goes the
//! account's way (its proxy, Settings → Network), several servers at once,
//! each with the time limits its lookups and connections already have.
use super::Endpoint;
use crate::manage::model::Account;
use crate::sync::auth::Validation;
use crate::sync::dane;
use crate::sync::dkim_reports;
use crate::sync::dns::ede::{self, Reason};
pub(crate) use crate::sync::domain_audit::Grade;
use crate::sync::domain_audit::{self, DkimKey, Dmarc, Spf, SpfProblem};
use crate::sync::health::Certificate;
use crate::sync::trust::{Acceptance, Upgrade};

/// The most of an account's servers checked at once, and at all.
const AT_ONCE: usize = 4;
const MOST_ENDPOINTS: usize = 8;
/// The most MX hosts whose DANE records are looked up.
const MOST_MX_DANE: usize = 4;
/// The most records shown of one TLSA answer.
const MOST_RECORDS: usize = 16;

/// What DNSSEC says of an answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dnssec {
    /// Signed, with a chain of trust to the root.
    Secure,
    /// Unsigned.
    Insecure,
    /// Signed, but the signatures fail.
    Bogus,
}

impl Dnssec {
    /// As Settings words it.
    pub fn label(self) -> &'static str {
        match self {
            Self::Secure => t!("diagnostics-dnssec-secure"),
            Self::Insecure => t!("diagnostics-dnssec-insecure"),
            Self::Bogus => t!("diagnostics-dnssec-bogus"),
        }
    }
}

impl From<Validation> for Dnssec {
    fn from(v: Validation) -> Self {
        match v {
            Validation::Secure => Self::Secure,
            Validation::Insecure => Self::Insecure,
            Validation::Bogus => Self::Bogus,
        }
    }
}

/// How Picacho takes a server's certificate now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Accepted {
    Verified,
    /// By a certificate exception (Settings → Network → Certificates).
    Exception,
    /// Refused, and why.
    Refused(String),
}

/// What a TLS handshake of the check's own saw.
#[derive(Clone, Debug, PartialEq)]
pub struct TlsCheck {
    pub version: Option<String>,
    pub cipher: Option<String>,
    /// The certificates it showed, its own first.
    pub chain: Vec<Certificate>,
    /// What's wrong with them, as Settings words it.
    pub problems: Vec<String>,
    pub accepted: Accepted,
}

/// What DANE says of a server.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DaneVerdict {
    NoRecords,
    /// Records in a zone DNSSEC doesn't sign: they don't count.
    Unsigned,
    Bogus,
    /// A record (as zone files write it) matches what the server showed.
    Matched(String),
    /// Secure records, none matching.
    Mismatch,
    /// Secure records, none RFC 6698 defines.
    Unusable,
    /// The server's chain couldn't be seen to compare with.
    NotCompared,
}

/// A server's TLSA records and what they say.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DaneCheck {
    /// The name looked up (`_993._tcp.imap.example.com.`).
    pub name: String,
    pub dnssec: Dnssec,
    /// The records, as zone files write them (at most `MOST_RECORDS`).
    pub records: Vec<String>,
    pub verdict: DaneVerdict,
}

/// One server's checks.
#[derive(Clone, Debug, PartialEq)]
pub struct EndpointCheck {
    pub endpoint: Endpoint,
    pub tls: Result<TlsCheck, String>,
    pub dane: Result<DaneCheck, String>,
    /// What the resolver says of the server's names, where one failed.
    pub dns: Vec<Reason>,
}

/// What an MTA-STS policy says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StsMode {
    Enforce,
    Testing,
    None,
}

/// A domain's MTA-STS record and policy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MtaSts {
    /// The `_mta-sts` record's id.
    pub id: String,
    /// The policy, or why it couldn't be had.
    pub policy: Result<StsPolicy, String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StsPolicy {
    pub mode: StsMode,
    /// Its `mx` patterns.
    pub mx: Vec<String>,
    pub max_age: u64,
    /// MX hosts it doesn't name (mail to them would fail under enforce).
    pub uncovered: Vec<String>,
}

/// DANE for one of a domain's MX hosts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MxDane {
    pub host: String,
    pub dnssec: Dnssec,
    pub records: usize,
    /// Secure records an SMTP server can use (RFC 7672 §3.1).
    pub usable: bool,
}

/// A domain's BIMI record and mark certificate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BimiCheck {
    /// Where the record was found: the domain or its organizational one.
    pub at: String,
    pub location: String,
    /// The logo's address is HTTPS and SVG.
    pub location_valid: bool,
    /// The mark certificate (`a=`), where the record names one: its kind,
    /// holder and expiry, or why it doesn't verify.
    pub mark: Option<Result<(crate::sync::bimi::MarkKind, String, i64), String>>,
}

/// What a domain's Web Key Directory serves for the account's address.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WkdCheck {
    pub method: Option<crate::sync::keys::WkdMethod>,
    /// A key was served: the fingerprint of the one usable for the
    /// address, or `None` where none of it is.
    pub key: Option<Option<String>>,
}

/// The account's email domain, as other servers deliver to it and check
/// mail from it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DomainCheck {
    pub domain: String,
    /// The account's address, whose key WKD is asked for.
    pub email: String,
    /// Its MX hosts (preference, host) and what DNSSEC says of them.
    pub mx: Mx,
    /// What the resolver says of them, and of their TLSA records, where
    /// they couldn't be had.
    pub dns: Vec<Reason>,
    /// `None`: it publishes no MTA-STS record.
    pub mta_sts: Result<Option<MtaSts>, String>,
    /// Where it asks for TLS reports; `None`: it doesn't.
    pub tls_rpt: Result<Option<Vec<String>>, String>,
    pub mx_dane: Vec<Result<MxDane, (String, String)>>,
    /// `None`: it publishes no SPF record.
    pub spf: Result<Option<Spf>, String>,
    /// The keys found, and how many selectors were tried.
    pub dkim: Result<Vec<DkimKey>, String>,
    pub selectors_tried: usize,
    /// Where it asks for reports of failed signatures (RFC 6651); `None`:
    /// it doesn't, as most don't.
    pub dkim_reports: Result<Option<dkim_reports::Record>, String>,
    /// `None`: neither it nor its organizational domain publishes one.
    pub dmarc: Result<Option<Dmarc>, String>,
    /// `None`: it publishes no BIMI record.
    pub bimi: Result<Option<BimiCheck>, String>,
    pub wkd: Result<WkdCheck, String>,
    /// Which authorities may issue S/MIME certificates for its addresses
    /// (RFC 9495); `None`: any.
    pub mail_issuers: Result<Option<crate::sync::caa::MailIssuers>, String>,
    /// What DNS blocklists say of its servers and itself.
    pub blocklists: Result<crate::sync::dnsbl::Report, String>,
}

/// Everything one run of the checks found for an account.
#[derive(Clone, Debug, PartialEq)]
pub struct Checks {
    pub account: String,
    /// When they ran (Unix seconds).
    pub at: i64,
    pub endpoints: Vec<EndpointCheck>,
    pub domain: Option<DomainCheck>,
}

/// Checks `a`'s servers (`endpoints`) and its email domain, its DKIM keys
/// looked up under `selectors`. Blocks: many network round trips, several
/// at once on threads of their own.
pub fn run(a: &Account, endpoints: &[Endpoint], selectors: &[String]) -> Checks {
    let (endpoints, domain) = crate::sys::thread::scope(|scope| {
        let domain = scope.spawn(|| {
            let _route = crate::sync::proxy::scope(&a.id);
            email_domain(&a.email)
                .map(|d| check_domain(&d, &a.email, selectors, &outgoing_hosts(endpoints)))
        });
        let endpoints = check_endpoints(Some(&a.id), endpoints);
        (endpoints, domain.join().ok().flatten())
    });
    Checks {
        account: a.id.clone(),
        at: chrono::Utc::now().timestamp(),
        endpoints,
        domain,
    }
}

/// Checks servers alone (`endpoints`), recorded as `id`'s: the calendar
/// and contacts sources that use no mail account (`diagnostics::PIM`), by
/// the network of no account in particular.
pub fn run_servers(id: &str, endpoints: &[Endpoint]) -> Checks {
    Checks {
        account: id.to_owned(),
        at: chrono::Utc::now().timestamp(),
        endpoints: check_endpoints(None, endpoints),
        domain: None,
    }
}

/// Each server's TLS and DANE, `AT_ONCE` at a time, by account `route`'s
/// network where one is given.
fn check_endpoints(route: Option<&str>, endpoints: &[Endpoint]) -> Vec<EndpointCheck> {
    let mut unique: Vec<&Endpoint> = Vec::new();
    for e in endpoints {
        if unique.len() < MOST_ENDPOINTS
            && !e.host.is_empty()
            && e.port != 0
            && !unique
                .iter()
                .any(|u| u.host == e.host && u.port == e.port && u.upgrade == e.upgrade)
        {
            unique.push(e);
        }
    }
    let next = std::sync::atomic::AtomicUsize::new(0);
    let found: Vec<std::sync::Mutex<Option<EndpointCheck>>> =
        unique.iter().map(|_| std::sync::Mutex::new(None)).collect();
    crate::sys::thread::scope(|scope| {
        for _ in 0..AT_ONCE.min(unique.len()) {
            scope.spawn(|| {
                // The account's network, on this thread too.
                let _route = route.map(crate::sync::proxy::scope);
                loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some(endpoint) = unique.get(i) else { break };
                    let checked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        check_endpoint(endpoint)
                    }))
                    .unwrap_or_else(|_| EndpointCheck {
                        endpoint: (*endpoint).clone(),
                        tls: Err(t!("ui-something-went-wrong-while-doing-this").to_owned()),
                        dane: Err(t!("ui-something-went-wrong-while-doing-this").to_owned()),
                        dns: Vec::new(),
                    });
                    *found[i].lock().unwrap_or_else(|e| e.into_inner()) = Some(checked);
                }
            });
        }
    });
    found
        .into_iter()
        .filter_map(|m| m.into_inner().unwrap_or_else(|e| e.into_inner()))
        .collect()
}

/// An address's domain, in its ASCII form, where it is a domain name that
/// can be looked up.
pub fn email_domain(email: &str) -> Option<String> {
    let (_, domain) = email.trim().rsplit_once('@')?;
    let domain = domain.trim().trim_end_matches('.').to_ascii_lowercase();
    let ascii = idna::domain_to_ascii(&domain).ok()?;
    crate::sync::mta_sts::is_domain(&ascii).then_some(ascii)
}

fn check_endpoint(endpoint: &Endpoint) -> EndpointCheck {
    let probe = crate::sync::trust::probe(&endpoint.host, endpoint.port, endpoint.upgrade);
    let chain: Option<(Vec<Vec<u8>>, bool)> = probe.as_ref().ok().map(|p| {
        (
            p.chain.iter().map(|(der, _)| der.clone()).collect(),
            p.problems.is_empty(),
        )
    });
    let tls = probe
        .map(|p| TlsCheck {
            version: p.version.clone(),
            cipher: p.cipher.clone(),
            chain: p
                .chain
                .iter()
                .map(|(_, info)| Certificate::of(info))
                .collect(),
            problems: p.problems.iter().map(|problem| problem.message()).collect(),
            accepted: match &p.acceptance {
                Ok(Acceptance::Verified) => Accepted::Verified,
                Ok(Acceptance::Exception) => Accepted::Exception,
                Err(why) => Accepted::Refused(crate::sync::health::clip(why, 600)),
            },
        })
        .map_err(|e| crate::sync::health::clip(&format!("{e:#}"), 600));
    let dane = dane::lookup(&endpoint.host, endpoint.port)
        .map(|answer| dane_check(&answer, chain.as_ref(), &endpoint.host))
        .map_err(|e| crate::sync::health::clip(&format!("{e:#}"), 600));
    let mut dns = Vec::new();
    if tls.is_err() {
        dns.extend(ede::of_host(&endpoint.host));
    }
    if unanswered(&dane, |d: &DaneCheck| d.dnssec) {
        dns.extend(ede::of_tlsa(&endpoint.host, endpoint.port));
    }
    EndpointCheck {
        endpoint: endpoint.clone(),
        tls,
        dane,
        dns: distinct(dns),
    }
}

/// Whether a lookup gave nothing to go by: it failed, or is bogus.
fn unanswered<T, E>(found: &Result<T, E>, dnssec: impl Fn(&T) -> Dnssec) -> bool {
    found.as_ref().map_or(true, |f| dnssec(f) == Dnssec::Bogus)
}

/// `reasons`, each once: a name's records often fail for the same one.
fn distinct(reasons: Vec<Reason>) -> Vec<Reason> {
    let mut out: Vec<Reason> = Vec::new();
    for reason in reasons {
        if !out.contains(&reason) {
            out.push(reason);
        }
    }
    out
}

/// What `answer` says of the chain `host` showed (and whether it verified
/// as usual).
fn dane_check(
    answer: &dane::Answer,
    chain: Option<&(Vec<Vec<u8>>, bool)>,
    host: &str,
) -> DaneCheck {
    let verdict = match chain {
        _ if answer.validation == Validation::Bogus => DaneVerdict::Bogus,
        None if answer.records.is_empty() => DaneVerdict::NoRecords,
        None if answer.validation == Validation::Insecure => DaneVerdict::Unsigned,
        None => DaneVerdict::NotCompared,
        Some((chain, pkix)) => match dane::verdict(answer, chain, *pkix, &[host]) {
            dane::Verdict::NoRecords => DaneVerdict::NoRecords,
            dane::Verdict::Unsigned => DaneVerdict::Unsigned,
            dane::Verdict::Bogus => DaneVerdict::Bogus,
            dane::Verdict::Matched { index } => DaneVerdict::Matched(
                answer
                    .records
                    .get(index)
                    .map(dane::Record::text)
                    .unwrap_or_default(),
            ),
            dane::Verdict::Mismatch => DaneVerdict::Mismatch,
            dane::Verdict::Unusable => DaneVerdict::Unusable,
        },
    };
    DaneCheck {
        name: answer.name.clone(),
        dnssec: answer.validation.into(),
        records: answer
            .records
            .iter()
            .take(MOST_RECORDS)
            .map(dane::Record::text)
            .collect(),
        verdict,
    }
}

fn error(e: anyhow::Error) -> String {
    crate::sync::health::clip(&format!("{e:#}"), 600)
}

/// The hosts of `endpoints` mail goes out through, for the blocklists.
pub fn outgoing_hosts(endpoints: &[Endpoint]) -> Vec<String> {
    let mut hosts: Vec<String> = Vec::new();
    for e in endpoints {
        if e.protocol == crate::sync::health::Protocol::Smtp && !hosts.contains(&e.host) {
            hosts.push(e.host.clone());
        }
    }
    hosts
}

/// Checks `domain` as other servers see it: its delivery (MX, MTA-STS,
/// TLS-RPT, DANE), who may send as it (SPF, DKIM under `selectors`,
/// DMARC), its BIMI logo, the key its WKD serves for `email`, and whether
/// blocklists name it, its MX hosts or the `outgoing` servers. Blocks;
/// the groups run at once, on threads of their own, each going the
/// current thread's network way (`proxy::scope` is per thread: the caller
/// passes it on).
pub fn check_domain(
    domain: &str,
    email: &str,
    selectors: &[String],
    outgoing: &[String],
) -> DomainCheck {
    let route = crate::sync::proxy::Route::ambient();
    let (delivery, senders, extras, blocklists) = crate::sys::thread::scope(|scope| {
        let delivery = scope.spawn(|| {
            let _route = route.enter();
            check_delivery(domain)
        });
        let senders = scope.spawn(|| {
            let _route = route.enter();
            check_senders(domain, selectors)
        });
        let bimi = scope.spawn(|| {
            let _route = route.enter();
            check_bimi(domain)
        });
        let blocklists = scope.spawn(|| {
            let _route = route.enter();
            check_blocklists(domain, outgoing)
        });
        // DMARC, WKD and CAA here, meanwhile.
        let dmarc = domain_audit::dmarc(domain).map_err(error);
        let wkd = check_wkd(email);
        let caa = crate::sync::caa::mail_issuers(domain).map_err(error);
        let extras = bimi.join().ok().map(|bimi| (dmarc, bimi, wkd, caa));
        (
            delivery.join().ok(),
            senders.join().ok(),
            extras,
            blocklists.join().ok(),
        )
    });
    let failed = || t!("ui-something-went-wrong-while-doing-this").to_owned();
    let (mx, mta_sts, tls_rpt, mx_dane) =
        delivery.unwrap_or_else(|| (Err(failed()), Err(failed()), Err(failed()), Vec::new()));
    let dns = delivery_reasons(domain, &mx, &mx_dane);
    let (spf, dkim, dkim_reports) =
        senders.unwrap_or_else(|| (Err(failed()), Err(failed()), Err(failed())));
    let (dmarc, bimi, wkd, mail_issuers) =
        extras.unwrap_or_else(|| (Err(failed()), Err(failed()), Err(failed()), Err(failed())));
    DomainCheck {
        domain: domain.to_owned(),
        email: email.trim().to_owned(),
        mx,
        dns,
        mta_sts,
        tls_rpt,
        mx_dane,
        spf,
        dkim,
        dkim_reports,
        selectors_tried: selectors
            .iter()
            .filter(|s| crate::sync::dmarc_report::is_selector(s))
            .take(domain_audit::MOST_SELECTORS)
            .count(),
        dmarc,
        bimi,
        wkd,
        mail_issuers,
        blocklists: blocklists.unwrap_or_else(|| Err(failed())),
    }
}

/// The blocklists, asked about the domain, its MX hosts and `outgoing`.
fn check_blocklists(
    domain: &str,
    outgoing: &[String],
) -> Result<crate::sync::dnsbl::Report, String> {
    let mut hosts: Vec<String> = crate::sync::auth::mx_hosts(domain)
        .unwrap_or_default()
        .into_iter()
        .filter(|h| !h.is_empty())
        .take(MOST_MX_DANE)
        .collect();
    hosts.extend(outgoing.iter().cloned());
    crate::sync::dnsbl::check(&hosts, &[domain.to_owned()]).map_err(error)
}

/// The resolver's reasons where `domain`'s MX records couldn't be had, or
/// aren't there (a blocked name may be said not to exist), or their hosts'
/// TLSA records couldn't.
fn delivery_reasons(
    domain: &str,
    mx: &Mx,
    mx_dane: &[Result<MxDane, (String, String)>],
) -> Vec<Reason> {
    let mut dns = Vec::new();
    let none = matches!(mx, Ok((hosts, _)) if hosts.is_empty());
    if none || unanswered(mx, |(_, dnssec)| *dnssec) {
        dns.extend(ede::of_mx(domain));
    }
    for found in mx_dane {
        if unanswered(found, |m| m.dnssec) {
            let host = found.as_ref().map_or_else(|(host, _)| host, |m| &m.host);
            dns.extend(ede::of_tlsa(host, 25));
        }
    }
    distinct(dns)
}

/// A domain's MX records and what DNSSEC says of them, or why they couldn't
/// be had.
pub type Mx = Result<(Vec<(u16, String)>, Dnssec), String>;

type Delivery = (
    Mx,
    Result<Option<MtaSts>, String>,
    Result<Option<Vec<String>>, String>,
    Vec<Result<MxDane, (String, String)>>,
);

type Senders = (
    Result<Option<Spf>, String>,
    Result<Vec<DkimKey>, String>,
    Result<Option<dkim_reports::Record>, String>,
);

/// SPF, and DKIM's keys and reporting record.
fn check_senders(domain: &str, selectors: &[String]) -> Senders {
    let spf = domain_audit::spf(domain).map_err(error);
    let dkim = domain_audit::dkim(domain, selectors).map_err(error);
    let reports = dkim_reports::lookup(domain).map_err(error);
    (spf, dkim, reports)
}

/// The domain's BIMI record, and its mark certificate checked where it
/// names one.
fn check_bimi(domain: &str) -> Result<Option<BimiCheck>, String> {
    let Some((record, at)) = crate::sync::bimi::record(domain).map_err(error)? else {
        return Ok(None);
    };
    let mark = (!record.authority.is_empty()).then(|| {
        crate::sync::bimi::fetch_certificate(&record.authority)
            .and_then(|pem| {
                crate::sync::bimi::verify(&pem, &[domain, &at], chrono::Utc::now().timestamp())
            })
            .map(|m| (m.kind, crate::sync::health::clip(&m.holder, 200), m.until))
            .map_err(error)
    });
    Ok(Some(BimiCheck {
        location_valid: domain_audit::bimi_location_valid(&record.location),
        location: crate::sync::health::clip(&record.location, 600),
        at,
        mark,
    }))
}

/// What the address's Web Key Directory serves for it.
fn check_wkd(email: &str) -> Result<WkdCheck, String> {
    let tls = crate::sync::trust::connector().map_err(error)?;
    let probe = crate::sync::keys::wkd_probe(email, tls).map_err(error)?;
    Ok(WkdCheck {
        method: probe.method,
        key: probe
            .key
            .map(|(_, data)| crate::manage::openpgp::usable_key_for(&data, email)),
    })
}

/// How mail reaches the domain: MX, MTA-STS, TLS-RPT and DANE.
fn check_delivery(domain: &str) -> Delivery {
    let mx = crate::sync::auth::validated_mx(domain).map_err(error);
    let hosts: Vec<String> = mx
        .as_ref()
        .map(|(mx, _)| mx.iter().map(|(_, h)| h.clone()).collect())
        .unwrap_or_default();
    let mta_sts = crate::sync::auth::mta_sts_id(domain)
        .map_err(error)
        .map(|id| {
            id.map(|id| MtaSts {
                id: crate::sync::health::clip(&id, 64),
                policy: crate::sync::mta_sts::policy(domain)
                    .map_err(error)
                    .and_then(|p| p.ok_or_else(|| t!("diagnostics-mta-sts-no-policy").to_owned()))
                    .map(|p| StsPolicy {
                        mode: match p.mode {
                            crate::sync::mta_sts::Mode::Enforce => StsMode::Enforce,
                            crate::sync::mta_sts::Mode::Testing => StsMode::Testing,
                            crate::sync::mta_sts::Mode::None => StsMode::None,
                        },
                        uncovered: hosts.iter().filter(|h| !p.covers(h)).cloned().collect(),
                        mx: p.mx.iter().take(32).cloned().collect(),
                        max_age: p.max_age,
                    }),
            })
        });
    let tls_rpt = crate::sync::tls_rpt::lookup(domain)
        .map_err(error)
        .map(|found| found.map(|list| list.into_iter().take(8).collect()));
    let mut mx_dane = Vec::new();
    if let Ok((records, _)) = &mx {
        let preferences: Vec<(u16, Vec<String>)> =
            records.iter().map(|(p, h)| (*p, vec![h.clone()])).collect();
        let lowest = crate::sync::auth::dane_hosts(domain, &preferences).unwrap_or_default();
        for host in lowest.into_iter().take(MOST_MX_DANE) {
            mx_dane.push(
                dane::lookup(&host, 25)
                    .map(|answer| {
                        let fields: Vec<_> = answer
                            .records
                            .iter()
                            .map(|r| (r.tlsa, r.data.len()))
                            .collect();
                        MxDane {
                            host: host.clone(),
                            dnssec: answer.validation.into(),
                            records: answer.records.len(),
                            usable: crate::sync::auth::dane_state(&fields, answer.validation)
                                == crate::sync::auth::DaneState::Usable,
                        }
                    })
                    .map_err(|e| (host.clone(), error(e))),
            );
        }
    }
    (
        mx.map(|(records, validation)| (records, validation.into())),
        mta_sts,
        tls_rpt,
        mx_dane,
    )
}

/// One row of a domain's health table: what was checked, how it came
/// out, and what was found, worded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HealthRow {
    /// The check's name (the same in every language: SPF, DKIM…).
    pub name: &'static str,
    pub grade: Grade,
    pub details: Vec<String>,
}

/// The most DKIM keys, report addresses and hosts a row names.
const MOST_NAMED: usize = 8;

/// `d` as rows of the domain health table: MX, SPF, DKIM, DMARC,
/// MTA-STS, TLS-RPT, DANE, DNSBL, BIMI, WKD and CAA, each graded and
/// worded.
pub fn health(d: &DomainCheck) -> Vec<HealthRow> {
    let row = |name, grade, details| HealthRow {
        name,
        grade,
        details,
    };
    let unknown = |name, e: &String| row(name, Grade::Unknown, vec![e.clone()]);
    let mut rows = Vec::new();
    // MX.
    let mx_hosts: Vec<String> =
        d.mx.as_ref()
            .map(|(hosts, _)| hosts.iter().map(|(_, h)| h.clone()).collect())
            .unwrap_or_default();
    rows.push(match &d.mx {
        Ok((hosts, sec)) if hosts.is_empty() => row(
            "MX",
            Grade::Bad,
            vec![t!("diagnostics-mx-none").to_owned(), sec.label().to_owned()],
        ),
        // RFC 7505: a single MX of "." says the domain takes no mail.
        Ok((hosts, sec)) if hosts.len() == 1 && hosts[0].1.is_empty() => row(
            "MX",
            Grade::Absent,
            vec![
                t!("diagnostics-health-mx-null").to_owned(),
                sec.label().to_owned(),
            ],
        ),
        Ok((hosts, sec)) => row(
            "MX",
            if *sec == Dnssec::Bogus {
                Grade::Bad
            } else {
                Grade::Good
            },
            vec![
                hosts
                    .iter()
                    .take(MOST_NAMED)
                    .map(|(p, h)| format!("{p} {h}"))
                    .collect::<Vec<_>>()
                    .join(", "),
                sec.label().to_owned(),
            ],
        ),
        Err(e) => unknown("MX", e),
    });
    if let Some(mx) = rows.last_mut() {
        mx.details.extend(d.dns.iter().map(Reason::label));
    }
    // SPF.
    rows.push(match &d.spf {
        Ok(None) => row(
            "SPF",
            Grade::Bad,
            vec![t!("diagnostics-health-spf-none").to_owned()],
        ),
        Ok(Some(spf)) => {
            let mut details = vec![spf.record.clone()];
            if !spf
                .problems
                .iter()
                .any(|p| matches!(p, SpfProblem::TooManyLookups(_)))
                && !spf.problems.contains(&SpfProblem::Several)
            {
                details.push(t!("diagnostics-health-spf-lookups-ok", n = spf.lookups));
            }
            if spf.all == Some('?') {
                details.push(t!("diagnostics-health-spf-neutral-all").to_owned());
            }
            for problem in &spf.problems {
                details.push(match problem {
                    SpfProblem::Several => t!("diagnostics-health-spf-several").to_owned(),
                    SpfProblem::TooManyLookups(n) => t!("diagnostics-health-spf-lookups", n = *n),
                    SpfProblem::Ptr => t!("diagnostics-health-spf-ptr").to_owned(),
                    SpfProblem::NoAll => t!("diagnostics-health-spf-no-all").to_owned(),
                    SpfProblem::PassAll => t!("diagnostics-health-spf-pass-all").to_owned(),
                    SpfProblem::MissingInclude(domain) => {
                        t!(
                            "diagnostics-health-spf-missing-include",
                            domain = domain.as_str()
                        )
                    }
                    SpfProblem::Unknown(term) => {
                        t!("diagnostics-health-spf-unknown", term = term.as_str())
                    }
                });
            }
            row("SPF", spf.grade(), details)
        }
        Err(e) => unknown("SPF", e),
    });
    // DKIM.
    rows.push(match &d.dkim {
        Ok(keys) if keys.is_empty() => row(
            "DKIM",
            Grade::Bad,
            vec![t!("diagnostics-health-dkim-none", n = d.selectors_tried)],
        ),
        Ok(keys) => {
            // The best key decides: one good key signs the mail; old ones
            // revoked beside it are as they should be.
            let grade = keys.iter().map(DkimKey::grade).min().unwrap_or(Grade::Bad);
            let details = keys
                .iter()
                .take(MOST_NAMED)
                .map(|k| {
                    let selector = k.selector.as_str();
                    if k.broken {
                        t!("diagnostics-health-dkim-broken", selector = selector)
                    } else if k.revoked {
                        t!("diagnostics-health-dkim-revoked", selector = selector)
                    } else if k.testing {
                        t!("diagnostics-health-dkim-testing", selector = selector)
                    } else if k.kind == "rsa" && k.bits.is_some_and(|b| b < 2048) {
                        t!(
                            "diagnostics-health-dkim-short",
                            selector = selector,
                            bits = k.bits.unwrap_or(0)
                        )
                    } else {
                        t!(
                            "diagnostics-health-dkim-key",
                            selector = selector,
                            kind = k.kind.to_ascii_uppercase(),
                            bits = k.bits.unwrap_or(0)
                        )
                    }
                })
                .collect();
            row("DKIM", grade, details)
        }
        Err(e) => unknown("DKIM", e),
    });
    if let Some(dkim) = rows.last_mut() {
        dkim.details.extend(dkim_reports_worded(&d.dkim_reports));
    }
    // DMARC.
    let enforced = matches!(&d.dmarc, Ok(Some(m)) if matches!(m.policy.as_str(), "quarantine" | "reject") && m.percent == 100 && !m.testing);
    rows.push(match &d.dmarc {
        Ok(None) => row(
            "DMARC",
            Grade::Bad,
            vec![t!("diagnostics-health-dmarc-none").to_owned()],
        ),
        Ok(Some(m)) => {
            let mut details = vec![m.record.clone()];
            if m.policy.is_empty() {
                details.push(t!("diagnostics-health-dmarc-invalid").to_owned());
            } else if m.percent < 100 {
                details.push(t!(
                    "diagnostics-health-dmarc-policy",
                    policy = m.policy.as_str(),
                    percent = m.percent,
                    at = m.at.as_str()
                ));
            } else {
                details.push(t!(
                    "diagnostics-health-dmarc-policy-at",
                    policy = m.policy.as_str(),
                    at = m.at.as_str()
                ));
            }
            if m.testing {
                details.push(t!("diagnostics-health-dmarc-testing").to_owned());
            }
            // RFC 9989 dropped pct for t=y; receivers following it ignore it.
            if m.has_percent {
                details.push(t!("diagnostics-health-dmarc-pct", percent = m.percent));
            }
            if m.policy == "none" {
                details.push(t!("diagnostics-health-dmarc-monitor").to_owned());
            }
            if m.rua.is_empty() {
                details.push(t!("diagnostics-health-dmarc-no-reports").to_owned());
            } else {
                details.push(t!(
                    "diagnostics-health-dmarc-reports",
                    to = m
                        .rua
                        .iter()
                        .take(MOST_NAMED)
                        .cloned()
                        .collect::<Vec<_>>()
                        .join(", ")
                ));
            }
            for uri in m.unauthorized.iter().take(MOST_NAMED) {
                details.push(t!(
                    "diagnostics-health-dmarc-unauthorized",
                    to = uri.as_str()
                ));
            }
            row("DMARC", m.grade(), details)
        }
        Err(e) => unknown("DMARC", e),
    });
    // MTA-STS.
    rows.push(match &d.mta_sts {
        Ok(None) => row(
            "MTA-STS",
            Grade::Absent,
            vec![t!("diagnostics-mta-sts-none").to_owned()],
        ),
        Ok(Some(sts)) => match &sts.policy {
            Ok(p) => {
                let (mode, grade) = match p.mode {
                    StsMode::Enforce => (t!("diagnostics-mta-sts-enforce"), Grade::Good),
                    StsMode::Testing => (t!("diagnostics-mta-sts-testing"), Grade::Weak),
                    StsMode::None => (t!("diagnostics-mta-sts-off"), Grade::Weak),
                };
                let covered = if p.uncovered.is_empty() {
                    t!("diagnostics-mta-sts-covers-all").to_owned()
                } else {
                    t!(
                        "diagnostics-mta-sts-uncovered",
                        hosts = p.uncovered.join(", ")
                    )
                };
                row(
                    "MTA-STS",
                    if p.uncovered.is_empty() {
                        grade
                    } else {
                        Grade::Bad
                    },
                    vec![format!("{mode} · id {}", sts.id), covered],
                )
            }
            Err(e) => row(
                "MTA-STS",
                Grade::Bad,
                vec![format!("id {}", sts.id), e.clone()],
            ),
        },
        Err(e) => unknown("MTA-STS", e),
    });
    // TLS-RPT: wanted beside MTA-STS or DANE, to hear when they fail.
    let protected = matches!(&d.mta_sts, Ok(Some(_)))
        || d.mx_dane.iter().any(|m| matches!(m, Ok(m) if m.usable));
    rows.push(match &d.tls_rpt {
        Ok(None) => row(
            "TLS-RPT",
            if protected {
                Grade::Weak
            } else {
                Grade::Absent
            },
            vec![t!("diagnostics-tls-rpt-none").to_owned()],
        ),
        Ok(Some(to)) => row(
            "TLS-RPT",
            Grade::Good,
            vec![t!("diagnostics-health-tls-rpt", to = to.join(", "))],
        ),
        Err(e) => unknown("TLS-RPT", e),
    });
    // DANE for the MX hosts.
    if !mx_hosts.iter().all(String::is_empty) {
        let mut details = Vec::new();
        let (mut usable, mut bogus, mut errors) = (0, 0, 0);
        for found in &d.mx_dane {
            match found {
                Ok(m) => {
                    usable += usize::from(m.usable);
                    bogus += usize::from(m.dnssec == Dnssec::Bogus);
                    details.push(format!(
                        "{}: {} · {}",
                        m.host,
                        if m.usable {
                            t!("diagnostics-mx-dane-usable")
                        } else {
                            t!("diagnostics-mx-dane-none")
                        },
                        m.dnssec.label()
                    ));
                }
                Err((host, e)) => {
                    errors += 1;
                    details.push(format!("{host}: {e}"));
                }
            }
        }
        let grade = if bogus > 0 {
            Grade::Bad
        } else if !d.mx_dane.is_empty() && usable == d.mx_dane.len() {
            Grade::Good
        } else if usable > 0 {
            // Some hosts protected, others not: senders that use DANE
            // fail over to the unprotected ones.
            Grade::Weak
        } else if errors > 0 && errors == d.mx_dane.len() {
            Grade::Unknown
        } else {
            Grade::Absent
        };
        rows.push(row("DANE", grade, details));
    }
    rows.push(match &d.blocklists {
        Ok(report) => {
            let (grade, details) = super::blocklists::row(report);
            row("DNSBL", grade, details)
        }
        Err(e) => unknown("DNSBL", e),
    });
    // BIMI.
    rows.push(match &d.bimi {
        Ok(None) => row(
            "BIMI",
            Grade::Absent,
            vec![t!("diagnostics-health-bimi-none").to_owned()],
        ),
        Ok(Some(b)) => {
            let mut details = vec![b.location.clone()];
            let mut grade = Grade::Good;
            if !enforced {
                details.push(t!("diagnostics-health-bimi-not-eligible").to_owned());
                grade = Grade::Bad;
            }
            if !b.location_valid {
                details.push(t!("diagnostics-health-bimi-location").to_owned());
                grade = Grade::Bad;
            }
            match &b.mark {
                None => {
                    details.push(t!("diagnostics-health-bimi-no-certificate").to_owned());
                    grade = grade.max(Grade::Weak);
                }
                Some(Ok((kind, holder, until))) => {
                    let until = chrono::DateTime::from_timestamp(*until, 0)
                        .map(|t| t.format("%Y-%m-%d").to_string())
                        .unwrap_or_default();
                    details.push(match kind {
                        crate::sync::bimi::MarkKind::Verified => t!(
                            "diagnostics-health-bimi-verified",
                            holder = holder.as_str(),
                            until = until
                        ),
                        crate::sync::bimi::MarkKind::Common => t!(
                            "diagnostics-health-bimi-common",
                            holder = holder.as_str(),
                            until = until
                        ),
                    });
                }
                Some(Err(e)) => {
                    details.push(t!(
                        "diagnostics-health-bimi-certificate-failed",
                        error = e.as_str()
                    ));
                    grade = Grade::Bad;
                }
            }
            row("BIMI", grade, details)
        }
        Err(e) => unknown("BIMI", e),
    });
    // WKD.
    rows.push(match &d.wkd {
        Ok(w) => {
            let method = |m: crate::sync::keys::WkdMethod| match m {
                crate::sync::keys::WkdMethod::Advanced => t!("diagnostics-health-wkd-advanced"),
                crate::sync::keys::WkdMethod::Direct => t!("diagnostics-health-wkd-direct"),
            };
            match (&w.key, w.method) {
                (Some(Some(fp)), m) => row(
                    "WKD",
                    Grade::Good,
                    vec![t!(
                        "diagnostics-health-wkd-key",
                        fingerprint = fp.as_str(),
                        email = d.email.as_str(),
                        method = m.map(method).unwrap_or_default()
                    )],
                ),
                (_, Some(m)) => row(
                    "WKD",
                    Grade::Weak,
                    vec![t!(
                        "diagnostics-health-wkd-no-key",
                        method = method(m),
                        email = d.email.as_str()
                    )],
                ),
                (_, None) => row(
                    "WKD",
                    Grade::Absent,
                    vec![t!("diagnostics-health-wkd-none").to_owned()],
                ),
            }
        }
        Err(e) => unknown("WKD", e),
    });
    // CAA, for S/MIME certificates (RFC 9495). Optional.
    rows.push(match &d.mail_issuers {
        Ok(None) => row(
            "CAA",
            Grade::Absent,
            vec![t!("diagnostics-health-caa-none").to_owned()],
        ),
        Ok(Some(found)) if found.issuers.is_empty() => row(
            "CAA",
            Grade::Good,
            vec![t!("diagnostics-health-caa-nobody", at = found.at.as_str())],
        ),
        Ok(Some(found)) => row(
            "CAA",
            Grade::Good,
            vec![t!(
                "diagnostics-health-caa-issuers",
                issuers = found
                    .issuers
                    .iter()
                    .take(MOST_NAMED)
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(", "),
                at = found.at.as_str()
            )],
        ),
        Err(e) => unknown("CAA", e),
    });
    rows
}

/// A domain's DKIM reporting record, where it has one. Optional, so it
/// doesn't count for the grade.
fn dkim_reports_worded(found: &Result<Option<dkim_reports::Record>, String>) -> Vec<String> {
    use dkim_reports::Reporting;
    match found {
        Ok(None) => Vec::new(),
        Ok(Some(record)) => vec![
            record.text.clone(),
            match &record.reporting {
                Reporting::To { address, percent } => t!(
                    "diagnostics-health-dkim-reports",
                    to = address.as_str(),
                    percent = *percent
                ),
                Reporting::NoAddress => t!("diagnostics-health-dkim-reports-no-address").to_owned(),
                Reporting::Unusable => t!("diagnostics-health-dkim-reports-unusable").to_owned(),
            },
        ],
        Err(e) => vec![format!("_report._domainkey: {e}")],
    }
}

/// How a connection gets to TLS, as shown.
pub fn upgrade_label(upgrade: Upgrade) -> &'static str {
    match upgrade {
        Upgrade::None => t!("diagnostics-security-tls"),
        _ => t!("diagnostics-security-starttls"),
    }
}

/// A domain check as one run on a domain set up partway might find, for
/// tests of what shows it.
#[cfg(test)]
pub fn sample_domain_check() -> DomainCheck {
    DomainCheck {
        domain: "example.com".into(),
        email: "ana@example.com".into(),
        mx: Ok((vec![(10, "mx1.example.com".into())], Dnssec::Insecure)),
        dns: Vec::new(),
        mta_sts: Ok(None),
        tls_rpt: Ok(None),
        mx_dane: vec![Ok(MxDane {
            host: "mx1.example.com".into(),
            dnssec: Dnssec::Insecure,
            records: 0,
            usable: false,
        })],
        spf: Ok(Some(Spf {
            record: "v=spf1 mx ~all".into(),
            all: Some('~'),
            lookups: 1,
            problems: Vec::new(),
        })),
        dkim: Ok(vec![DkimKey {
            selector: "s1".into(),
            kind: "rsa".into(),
            bits: Some(1024),
            revoked: false,
            testing: false,
            broken: false,
        }]),
        selectors_tried: 20,
        dkim_reports: Ok(None),
        dmarc: Ok(
            domain_audit::parse_dmarc("v=DMARC1; p=none; rua=mailto:d@reports.example").map(
                |mut d| {
                    d.at = "example.com".into();
                    d.unauthorized = vec!["mailto:d@reports.example".into()];
                    d
                },
            ),
        ),
        bimi: Ok(Some(BimiCheck {
            at: "example.com".into(),
            location: "https://example.com/logo.svg".into(),
            location_valid: true,
            mark: None,
        })),
        wkd: Ok(WkdCheck {
            method: None,
            key: None,
        }),
        mail_issuers: Ok(None),
        blocklists: Ok(crate::sync::dnsbl::Report {
            subjects: vec![
                crate::sync::dnsbl::Subject::Address(
                    "mx1.example.com".into(),
                    "203.0.114.25".parse().unwrap(),
                ),
                crate::sync::dnsbl::Subject::Domain("example.com".into()),
            ],
            usable: vec!["SpamCop", "PSBL"],
            unusable: vec!["Spamhaus ZEN", "Spamhaus DBL"],
            listings: Vec::new(),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn domain_health_rows_grade_each_check() {
        let rows = health(&sample_domain_check());
        let grade = |name: &str| rows.iter().find(|r| r.name == name).map(|r| r.grade);
        assert_eq!(
            rows.iter().map(|r| r.name).collect::<Vec<_>>(),
            [
                "MX", "SPF", "DKIM", "DMARC", "MTA-STS", "TLS-RPT", "DANE", "DNSBL", "BIMI", "WKD",
                "CAA"
            ]
        );
        assert_eq!(grade("MX"), Some(Grade::Good));
        assert_eq!(grade("SPF"), Some(Grade::Good));
        // 1024-bit RSA verifies, but is weak.
        assert_eq!(grade("DKIM"), Some(Grade::Weak));
        assert_eq!(grade("DMARC"), Some(Grade::Weak));
        assert_eq!(grade("MTA-STS"), Some(Grade::Absent));
        assert_eq!(grade("TLS-RPT"), Some(Grade::Absent));
        assert_eq!(grade("DANE"), Some(Grade::Absent));
        assert_eq!(grade("DNSBL"), Some(Grade::Good));
        // A logo needs DMARC enforced.
        assert_eq!(grade("BIMI"), Some(Grade::Bad));
        assert_eq!(grade("WKD"), Some(Grade::Absent));
        assert_eq!(grade("CAA"), Some(Grade::Absent));
        let dmarc = rows.iter().find(|r| r.name == "DMARC").unwrap();
        assert!(dmarc.details.iter().any(|d| d.contains("hasn't agreed")));
        // RFC 6651: where DKIM failures are reported, beside the keys.
        let mut d = sample_domain_check();
        d.dkim_reports = Ok(Some(dkim_reports::Record {
            text: "ra=dkim-errors; rp=50".into(),
            reporting: dkim_reports::Reporting::To {
                address: "dkim-errors@example.com".into(),
                percent: 50,
            },
        }));
        let dkim = health(&d).into_iter().find(|r| r.name == "DKIM").unwrap();
        assert_eq!(dkim.grade, Grade::Weak);
        assert!(dkim.details.last().unwrap().contains("50% of failed"));
        // Errors are told apart from failures.
        let mut d = sample_domain_check();
        d.spf = Err("timed out".into());
        d.mx = Ok((vec![(0, String::new())], Dnssec::Secure));
        let rows = health(&d);
        assert_eq!(rows[0].grade, Grade::Absent);
        assert_eq!(rows[1].grade, Grade::Unknown);
        assert!(!rows.iter().any(|r| r.name == "DANE"), "no mail, no DANE");
    }

    /// RFC 8914 §6: a resolver's reasons are shown beside the MX records and
    /// change no result.
    #[test]
    fn the_resolvers_reasons_are_shown_and_change_nothing() {
        let blocked = Reason {
            code: 15,
            text: "see https://dns.example/why".into(),
        };
        let plain = sample_domain_check();
        let mut said = plain.clone();
        said.dns = vec![blocked.clone()];
        let (plain, said) = (health(&plain), health(&said));
        assert_eq!(said[0].details.last(), Some(&blocked.label()));
        assert!(blocked.label().contains("https://dns.example/why"));
        let grades = |rows: &[HealthRow]| rows.iter().map(|r| r.grade).collect::<Vec<_>>();
        assert_eq!(grades(&plain), grades(&said));
        assert_eq!(distinct(vec![blocked.clone(), blocked.clone()]), [blocked]);
        // Only names whose lookup failed, or is bogus, are asked about.
        let found = |dnssec| Ok::<_, String>(dnssec);
        assert!(!unanswered(&found(Dnssec::Insecure), |d| *d));
        assert!(unanswered(&found(Dnssec::Bogus), |d| *d));
        assert!(unanswered(&Err::<Dnssec, _>("timed out"), |d| *d));
    }

    #[test]
    fn email_domains_are_lookup_names() {
        assert_eq!(
            email_domain("ana@Example.COM").as_deref(),
            Some("example.com")
        );
        assert_eq!(
            email_domain("ana@bücher.example").as_deref(),
            Some("xn--bcher-kva.example")
        );
        assert_eq!(email_domain("no-at-sign"), None);
        assert_eq!(email_domain("ana@localhost"), None);
        assert_eq!(email_domain("ana@exa mple.com"), None);
        assert_eq!(email_domain("ana@exa/mple.com"), None);
    }

    #[test]
    fn dane_without_a_chain_says_what_it_can() {
        let answer = |records: Vec<dane::Record>, validation| dane::Answer {
            name: "_993._tcp.mail.example.com.".into(),
            records,
            validation,
        };
        let record = dane::Record {
            tlsa: crate::sync::auth::Tlsa {
                usage: 3,
                selector: 1,
                matching: 1,
            },
            data: vec![7; 32],
        };
        assert_eq!(
            dane_check(
                &answer(vec![], Validation::Secure),
                None,
                "mail.example.com"
            )
            .verdict,
            DaneVerdict::NoRecords
        );
        assert_eq!(
            dane_check(
                &answer(vec![record.clone()], Validation::Secure),
                None,
                "mail.example.com"
            )
            .verdict,
            DaneVerdict::NotCompared
        );
        assert_eq!(
            dane_check(
                &answer(vec![record.clone()], Validation::Insecure),
                None,
                "mail.example.com"
            )
            .verdict,
            DaneVerdict::Unsigned
        );
        let checked = dane_check(
            &answer(vec![record], Validation::Bogus),
            None,
            "mail.example.com",
        );
        assert_eq!(checked.verdict, DaneVerdict::Bogus);
        assert_eq!(checked.dnssec, Dnssec::Bogus);
        assert_eq!(checked.records.len(), 1);
    }
}
