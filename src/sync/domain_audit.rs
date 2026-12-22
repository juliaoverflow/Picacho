//! The DNS records that say who may send mail as a domain, read for the
//! domain's own owner to check (Settings → the account → Domain health,
//! and Diagnostics): SPF (RFC 7208), DKIM keys (RFC 6376, RFC 8463) and
//! DMARC (RFC 9989, DMARCbis, found by its DNS tree walk, with report
//! addresses checked as RFC 9990 §4 has it), each parsed and judged as
//! receivers would. The domain's MX, MTA-STS, DANE, TLS-RPT, BIMI and WKD
//! are checked beside these, in `manage::diagnostics::checks`.
//!
//! Only DNS questions are asked here, several at once on the DNS runtime
//! (`auth::txt_many`), every answer bounded: a record is kept to
//! `MOST_RECORD` characters, an SPF tree to `MOST_SPF_NAMES` names.
use crate::sync::auth;

/// The longest record text kept (SPF, DKIM and DMARC records are short;
/// a DKIM key of 4096 bits is some 740 characters).
const MOST_RECORD: usize = 2048;
/// SPF's limit on DNS-querying terms (RFC 7208 §4.6.4).
pub(crate) const SPF_LOOKUP_LIMIT: usize = 10;
/// The most names of an SPF tree looked up (past the limit, receivers
/// stop anyway; this just finds out by how much it is over).
const MOST_SPF_NAMES: usize = 24;
/// How deep includes are followed.
const MOST_SPF_DEPTH: usize = 6;
/// The longest following an SPF tree may take, all levels together (each
/// level's lookups have DNS's own time limit as well).
const SPF_TREE_TIME: std::time::Duration = std::time::Duration::from_secs(30);
/// The most DKIM selectors tried.
pub(crate) const MOST_SELECTORS: usize = 24;
/// Selectors common providers and software publish keys under, tried
/// where no mail seen names the domain's own.
pub(crate) const COMMON_SELECTORS: &[&str] = &[
    "default",
    "dkim",
    "mail",
    "selector1",
    "selector2",
    "google",
    "k1",
    "k2",
    "s1",
    "s2",
    "fm1",
    "fm2",
    "fm3",
    "protonmail",
    "protonmail2",
    "protonmail3",
    "zoho",
    "mxvault",
];

/// How a check came out, as the tables color it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Grade {
    /// As it should be.
    Good,
    /// Works, but weaker than it could be.
    Weak,
    /// Missing or broken: mail suffers for it, or anyone can pose as the
    /// domain.
    Bad,
    /// Nothing published, and nothing amiss for it (optional records).
    Absent,
    /// It couldn't be checked (DNS or the web didn't answer).
    Unknown,
}

/// What is amiss with an SPF record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum SpfProblem {
    /// More than one `v=spf1` record: receivers fail them all (§4.5).
    Several,
    /// More DNS-querying terms than receivers follow (§4.6.4).
    TooManyLookups(usize),
    /// `ptr`, which receivers are asked not to use (§5.5).
    Ptr,
    /// No `all` and no `redirect`: anyone else's mail is neutral.
    NoAll,
    /// `+all` (or a bare `all`): anyone passes.
    PassAll,
    /// An included domain publishes no SPF record (§5.2: permerror).
    MissingInclude(String),
    /// A term receivers can't parse.
    Unknown(String),
}

/// A domain's SPF record and what it allows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Spf {
    pub(crate) record: String,
    /// The `all` term's qualifier (`-`, `~`, `?`, `+`), where it has one.
    pub(crate) all: Option<char>,
    /// DNS-querying terms in the whole tree.
    pub(crate) lookups: usize,
    pub(crate) problems: Vec<SpfProblem>,
}

impl Spf {
    pub(crate) fn grade(&self) -> Grade {
        if self.problems.iter().any(|p| {
            matches!(
                p,
                SpfProblem::Several
                    | SpfProblem::TooManyLookups(_)
                    | SpfProblem::PassAll
                    | SpfProblem::MissingInclude(_)
                    | SpfProblem::Unknown(_)
            )
        }) {
            Grade::Bad
        } else if matches!(self.all, Some('-' | '~')) && self.problems.is_empty() {
            // `~all` is what most domains (and DMARC's advice) settle on.
            Grade::Good
        } else {
            Grade::Weak
        }
    }
}

/// One term of an SPF record, as far as checking it needs.
#[derive(Clone, Debug, PartialEq, Eq)]
enum SpfTerm {
    /// A mechanism or modifier that asks DNS: `include` and `redirect`
    /// name a domain whose record counts too (`None` with macros).
    Lookup {
        follows: Option<String>,
        ptr: bool,
    },
    All(char),
    /// `ip4`, `ip6`, `exp` and modifiers receivers ignore.
    Other,
    Unknown(String),
}

/// Whether `name` can be looked up as a DNS name: dot-separated labels of
/// letters, digits, hyphens and underscores (`_spf.example.com`), with no
/// other characters that could lead the lookup elsewhere.
fn is_dns_name(name: &str) -> bool {
    name.len() <= 253
        && name.contains('.')
        && name.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && label
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        })
}

/// The terms of an SPF record (`v=spf1 …`), or `None` unless it is one.
fn spf_terms(record: &str) -> Option<Vec<SpfTerm>> {
    let mut words = record.split_ascii_whitespace();
    if !words.next()?.eq_ignore_ascii_case("v=spf1") {
        return None;
    }
    Some(
        words
            .take(256)
            .map(|word| {
                let (qualifier, rest) = match word.as_bytes().first() {
                    Some(q @ (b'+' | b'-' | b'~' | b'?')) => (*q as char, &word[1..]),
                    _ => ('+', word),
                };
                let lower = rest.to_ascii_lowercase();
                let (name, value) = match lower.find([':', '=', '/']) {
                    Some(i) => (&lower[..i], Some(&lower[i + 1..])),
                    None => (lower.as_str(), None),
                };
                let target = |v: Option<&str>| {
                    v.map(|v| v.trim_end_matches('.').to_owned())
                        .filter(|v| !v.contains('%') && is_dns_name(v))
                };
                match name {
                    "all" if value.is_none() => SpfTerm::All(qualifier),
                    "include" if lower.starts_with("include:") => SpfTerm::Lookup {
                        follows: target(value),
                        ptr: false,
                    },
                    "redirect" if lower.starts_with("redirect=") => SpfTerm::Lookup {
                        follows: target(value),
                        ptr: false,
                    },
                    "a" | "mx" | "exists" => SpfTerm::Lookup {
                        follows: None,
                        ptr: false,
                    },
                    "ptr" => SpfTerm::Lookup {
                        follows: None,
                        ptr: true,
                    },
                    "ip4" | "ip6" | "exp" => SpfTerm::Other,
                    // Unknown modifiers are ignored (§6); unknown
                    // mechanisms are errors.
                    _ if lower.contains('=') && !lower.contains(':') => SpfTerm::Other,
                    _ => SpfTerm::Unknown(crate::sync::health::clip(word, 64)),
                }
            })
            .collect(),
    )
}

/// The one `v=spf1` record among a name's TXT records: `Err(())` where
/// there are several, `Ok(None)` where none.
fn spf_record(txt: &[String]) -> Result<Option<&String>, ()> {
    let mut found = txt.iter().filter(|t| {
        t.split_ascii_whitespace()
            .next()
            .is_some_and(|v| v.eq_ignore_ascii_case("v=spf1"))
    });
    let first = found.next();
    match found.next() {
        Some(_) => Err(()),
        None => Ok(first),
    }
}

/// `domain`'s SPF record and what its whole tree adds up to: `None` where
/// it publishes none. Includes are looked up a level at a time, each
/// level's names at once.
pub(crate) fn spf(domain: &str) -> anyhow::Result<Option<Spf>> {
    let txt = auth::txt_many(&[domain.to_owned()])
        .pop()
        .unwrap_or_else(|| Ok(Vec::new()))?;
    let record = match spf_record(&txt) {
        Ok(Some(r)) => clip(r),
        Ok(None) => return Ok(None),
        Err(()) => {
            return Ok(Some(Spf {
                record: txt
                    .iter()
                    .find(|t| t.to_ascii_lowercase().starts_with("v=spf1"))
                    .map(|t| clip(t))
                    .unwrap_or_default(),
                all: None,
                lookups: 0,
                problems: vec![SpfProblem::Several],
            }));
        }
    };
    let terms = spf_terms(&record).unwrap_or_default();
    let mut out = Spf {
        record,
        all: None,
        lookups: 0,
        problems: Vec::new(),
    };
    let mut next: Vec<String> = Vec::new();
    for term in &terms {
        match term {
            SpfTerm::All(q) => out.all = Some(*q),
            SpfTerm::Lookup { follows, ptr } => {
                out.lookups += 1;
                if *ptr && !out.problems.contains(&SpfProblem::Ptr) {
                    out.problems.push(SpfProblem::Ptr);
                }
                next.extend(follows.iter().cloned());
            }
            SpfTerm::Unknown(t) => out.problems.push(SpfProblem::Unknown(t.clone())),
            SpfTerm::Other => {}
        }
    }
    let redirect = out
        .record
        .split_ascii_whitespace()
        .any(|w| w.len() > 9 && w[..9].eq_ignore_ascii_case("redirect="));
    // The tree: each included domain's own terms count toward the limit.
    let mut seen: Vec<String> = vec![domain.to_owned()];
    let mut depth = 0;
    let started = std::time::Instant::now();
    while !next.is_empty()
        && depth < MOST_SPF_DEPTH
        && seen.len() < MOST_SPF_NAMES
        && started.elapsed() < SPF_TREE_TIME
    {
        depth += 1;
        let names: Vec<String> = next
            .drain(..)
            .filter(|n| !seen.contains(n))
            .take(MOST_SPF_NAMES - seen.len())
            .collect();
        seen.extend(names.iter().cloned());
        for (name, answer) in names.iter().zip(auth::txt_many(&names)) {
            // An include that can't be read now isn't counted against the
            // domain: DNS may simply not have answered here.
            let Ok(txt) = answer else { continue };
            match spf_record(&txt) {
                Ok(Some(r)) => {
                    for term in spf_terms(r).unwrap_or_default() {
                        if let SpfTerm::Lookup { follows, .. } = term {
                            out.lookups += 1;
                            next.extend(follows);
                        }
                    }
                }
                _ => out.problems.push(SpfProblem::MissingInclude(name.clone())),
            }
        }
    }
    if out.lookups > SPF_LOOKUP_LIMIT {
        out.problems
            .insert(0, SpfProblem::TooManyLookups(out.lookups));
    }
    match out.all {
        Some('+') => out.problems.push(SpfProblem::PassAll),
        None if !redirect => out.problems.push(SpfProblem::NoAll),
        _ => {}
    }
    Ok(Some(out))
}

/// A DKIM key published under one selector.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DkimKey {
    pub(crate) selector: String,
    /// `rsa` or `ed25519` (`k=`).
    pub(crate) kind: String,
    /// The key's size, where it could be read.
    pub(crate) bits: Option<u32>,
    /// `p=` empty: the key is revoked (§3.6.1).
    pub(crate) revoked: bool,
    /// `t=y`: the domain is testing DKIM; receivers treat its signatures
    /// as unsigned.
    pub(crate) testing: bool,
    /// The record couldn't be read as a key.
    pub(crate) broken: bool,
}

impl DkimKey {
    pub(crate) fn grade(&self) -> Grade {
        if self.broken || self.revoked {
            Grade::Bad
        } else if self.testing || (self.kind == "rsa" && self.bits.is_some_and(|b| b < 2048)) {
            // RSA keys under 1024 bits fail verification (RFC 8301);
            // 1024 still verifies, but is weak.
            if self.kind == "rsa" && self.bits.is_some_and(|b| b < 1024) {
                Grade::Bad
            } else {
                Grade::Weak
            }
        } else {
            Grade::Good
        }
    }
}

/// A DKIM key record's tags (`v=DKIM1; k=rsa; p=…`), as `selector`'s key;
/// `None` unless it is one.
pub(crate) fn dkim_key(selector: &str, record: &str) -> Option<DkimKey> {
    use base64::Engine as _;
    let mut tags = std::collections::HashMap::new();
    for tag in record.split(';').take(32) {
        if let Some((k, v)) = tag.split_once('=') {
            tags.entry(k.trim().to_ascii_lowercase())
                .or_insert_with(|| v.trim().to_owned());
        }
    }
    // §3.6.1: `v=`, where present, must be first and DKIM1; `p=` is
    // required.
    if let Some(v) = tags.get("v")
        && !v.eq_ignore_ascii_case("DKIM1")
    {
        return None;
    }
    let p = tags.get("p")?;
    let kind = tags
        .get("k")
        .map(|k| k.to_ascii_lowercase())
        .unwrap_or_else(|| "rsa".into());
    let testing = tags
        .get("t")
        .is_some_and(|t| t.split(':').any(|f| f.trim().eq_ignore_ascii_case("y")));
    let data: String = p.chars().filter(|c| !c.is_whitespace()).collect();
    let mut key = DkimKey {
        selector: selector.to_owned(),
        kind: crate::sync::health::clip(&kind, 16),
        bits: None,
        revoked: data.is_empty(),
        testing,
        broken: false,
    };
    if data.is_empty() {
        return Some(key);
    }
    let Ok(der) = base64::engine::general_purpose::STANDARD.decode(&data) else {
        key.broken = true;
        return Some(key);
    };
    match key.kind.as_str() {
        "ed25519" => {
            if der.len() == 32 {
                key.bits = Some(256);
            } else {
                key.broken = true;
            }
        }
        "rsa" => {
            // SubjectPublicKeyInfo, as RFC 6376 has it; some publish the
            // bare RSAPublicKey.
            let bits = openssl::pkey::PKey::public_key_from_der(&der)
                .map(|k| k.bits())
                .or_else(|_| {
                    openssl::rsa::Rsa::public_key_from_der_pkcs1(&der).map(|k| k.size() * 8)
                });
            match bits {
                Ok(bits) => key.bits = Some(bits),
                Err(_) => key.broken = true,
            }
        }
        _ => key.broken = true,
    }
    Some(key)
}

/// The DKIM keys `domain` publishes under `selectors`, looked up at once.
/// Selectors that name no key are left out; so are those DNS couldn't
/// answer for (the error is the first such, where none was found).
pub(crate) fn dkim(domain: &str, selectors: &[String]) -> anyhow::Result<Vec<DkimKey>> {
    let selectors: Vec<&String> = selectors
        .iter()
        .filter(|s| crate::sync::dmarc_report::is_selector(s))
        .take(MOST_SELECTORS)
        .collect();
    let names: Vec<String> = selectors
        .iter()
        .map(|s| format!("{s}._domainkey.{domain}"))
        .collect();
    let mut keys = Vec::new();
    let mut first_error = None;
    for (selector, answer) in selectors.iter().zip(auth::txt_many(&names)) {
        match answer {
            Ok(txt) => keys.extend(txt.iter().find_map(|t| dkim_key(selector, &clip(t)))),
            Err(e) => {
                first_error.get_or_insert(e);
            }
        }
    }
    match first_error {
        Some(e) if keys.is_empty() => Err(e),
        _ => Ok(keys),
    }
}

/// The most labels a DMARC tree walk starts below (RFC 9989 §4.10): a
/// longer name is cut to this many after its own lookup.
const TREE_WALK_LABELS: usize = 7;

/// A domain's DMARC policy.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Dmarc {
    pub(crate) record: String,
    /// Where it was found: the domain, its organizational domain, or the
    /// public suffix domain above it (`psd=y`).
    pub(crate) at: String,
    /// The domain's organizational domain, as the tree walk found it
    /// (RFC 9989 §4.10.2).
    pub(crate) organization: String,
    /// `none`, `quarantine` or `reject`; empty where it names none
    /// (invalid).
    pub(crate) policy: String,
    pub(crate) subdomain_policy: String,
    /// `np`: the policy for subdomains that don't exist (RFC 9989 §4.7).
    pub(crate) nonexistent_policy: String,
    /// `t=y`: the policy is being tested, and receivers apply one a step
    /// milder (RFC 9989 §4.7).
    pub(crate) testing: bool,
    /// `psd=y` or `psd=n` (RFC 9989 §4.7); `None` for `u`, the default.
    pub(crate) psd: Option<bool>,
    /// RFC 7489's `pct`, which RFC 9989 dropped for `t`: receivers still
    /// following RFC 7489 apply the policy to this share of failing mail.
    pub(crate) percent: u8,
    /// Whether the record has `pct` at all.
    pub(crate) has_percent: bool,
    pub(crate) rua: Vec<String>,
    pub(crate) ruf: Vec<String>,
    /// Strict alignment (`s`), else relaxed.
    pub(crate) strict_dkim: bool,
    pub(crate) strict_spf: bool,
    /// `rua` addresses at other domains that haven't agreed to take the
    /// domain's reports (§7.1): receivers send them none.
    pub(crate) unauthorized: Vec<String>,
}

impl Dmarc {
    pub(crate) fn grade(&self) -> Grade {
        match self.policy.as_str() {
            "reject" | "quarantine"
                if self.percent == 100 && !self.testing && self.unauthorized.is_empty() =>
            {
                Grade::Good
            }
            "reject" | "quarantine" | "none" => Grade::Weak,
            _ => Grade::Bad,
        }
    }
}

/// A DMARC record's tags, or `None` unless it is one (`v=DMARC1` first).
pub(crate) fn parse_dmarc(record: &str) -> Option<Dmarc> {
    let mut tags = record.split(';').map(str::trim).filter(|t| !t.is_empty());
    let (k, v) = tags.next()?.split_once('=')?;
    if !k.trim().eq_ignore_ascii_case("v") || !v.trim().eq_ignore_ascii_case("DMARC1") {
        return None;
    }
    let mut out = Dmarc {
        record: clip(record),
        percent: 100,
        ..Default::default()
    };
    let uris = |v: &str| -> Vec<String> {
        v.split(',')
            .map(str::trim)
            .filter(|u| !u.is_empty())
            .take(8)
            .map(|u| crate::sync::health::clip(u, 255))
            .collect()
    };
    for tag in tags.take(32) {
        let Some((k, v)) = tag.split_once('=') else {
            continue;
        };
        let v = v.trim();
        match k.trim().to_ascii_lowercase().as_str() {
            "p" => out.policy = v.to_ascii_lowercase(),
            "sp" => out.subdomain_policy = v.to_ascii_lowercase(),
            "np" => out.nonexistent_policy = v.to_ascii_lowercase(),
            "t" => out.testing = v.eq_ignore_ascii_case("y"),
            "psd" => {
                out.psd = match v.to_ascii_lowercase().as_str() {
                    "y" => Some(true),
                    "n" => Some(false),
                    _ => None,
                }
            }
            "pct" => {
                out.has_percent = true;
                out.percent = v.parse::<u8>().ok().filter(|p| *p <= 100).unwrap_or(100)
            }
            "rua" => out.rua = uris(v),
            "ruf" => out.ruf = uris(v),
            "adkim" => out.strict_dkim = v.eq_ignore_ascii_case("s"),
            "aspf" => out.strict_spf = v.eq_ignore_ascii_case("s"),
            _ => {}
        }
    }
    if !matches!(out.policy.as_str(), "none" | "quarantine" | "reject") {
        out.policy.clear();
    }
    Some(out)
}

/// The one DMARC record among TXT records: `Err(())` where several.
fn dmarc_record(txt: &[String]) -> Result<Option<Dmarc>, ()> {
    let found: Vec<Dmarc> = txt.iter().filter_map(|t| parse_dmarc(t)).collect();
    match found.len() {
        0 => Ok(None),
        1 => Ok(found.into_iter().next()),
        _ => Err(()),
    }
}

/// The domain a `mailto:` report address goes to, where it is one.
fn mailto_domain(uri: &str) -> Option<String> {
    let rest = uri
        .get(..7)?
        .eq_ignore_ascii_case("mailto:")
        .then(|| &uri[7..])?;
    // A size limit may follow (`!10m`).
    let address = rest.split('!').next()?;
    let (_, domain) = address.rsplit_once('@')?;
    let domain = domain.trim().trim_end_matches('.').to_ascii_lowercase();
    crate::sync::mta_sts::is_domain(&domain).then_some(domain)
}

/// The names a DMARC tree walk from `domain` looks up (RFC 9989 §4.10):
/// the domain, then (cut to `TREE_WALK_LABELS` labels where longer) each
/// parent up to the top-level domain, at most eight in all.
fn tree_walk(domain: &str) -> Vec<String> {
    let domain = domain.trim_end_matches('.').to_ascii_lowercase();
    let labels: Vec<&str> = domain.split('.').filter(|l| !l.is_empty()).collect();
    let mut out = vec![labels.join(".")];
    let mut from = if labels.len() > TREE_WALK_LABELS + 1 {
        labels.len() - TREE_WALK_LABELS
    } else {
        1
    };
    while from < labels.len() {
        out.push(labels[from..].join("."));
        from += 1;
    }
    out
}

/// What a tree walk's records (one per name looked up, `walk[0]` the
/// domain's own; `None` where a name has none, or several) say: the record
/// that applies and where it is (RFC 9989 §4.10.1), and the organizational
/// domain (§4.10.2). `None` where no name has a record.
fn walk_result(walk: &[(String, Option<Dmarc>)]) -> Option<(String, Dmarc, String)> {
    // The walk stops at a record saying whether it is a public suffix's.
    let end = walk
        .iter()
        .position(|(_, d)| d.as_ref().is_some_and(|d| d.psd.is_some()))
        .map_or(walk.len(), |i| i + 1);
    let walk = &walk[..end];
    let found: Vec<(usize, &Dmarc)> = walk
        .iter()
        .enumerate()
        .filter_map(|(i, (_, d))| d.as_ref().map(|d| (i, d)))
        .collect();
    let (last, _) = *found.last()?;
    let organization = match found.iter().find(|(_, d)| d.psd.is_some()) {
        Some((i, d)) if d.psd == Some(false) => walk[*i].0.clone(),
        // A public suffix's record: the name one label below it.
        Some((i, _)) if *i > 0 => {
            let start: Vec<&str> = walk[0].0.split('.').collect();
            let below = walk[*i].0.split('.').count() + 1;
            start[start.len().saturating_sub(below)..].join(".")
        }
        Some(_) => walk[0].0.clone(),
        None => walk[last].0.clone(),
    };
    let (at, record) = match &walk[0].1 {
        Some(own) => (walk[0].0.clone(), own.clone()),
        None => match walk.iter().find(|(name, _)| *name == organization) {
            Some((name, Some(d))) => (name.clone(), d.clone()),
            _ => (walk[last].0.clone(), found.last()?.1.clone()),
        },
    };
    Some((at, record, organization))
}

/// The tree walk from `domain`, looked up: each name with its record.
/// A name DNS didn't answer for counts as having none, unless none did.
fn walked(domain: &str) -> anyhow::Result<Vec<(String, Option<Dmarc>)>> {
    let names = tree_walk(domain);
    let queries: Vec<String> = names.iter().map(|d| format!("_dmarc.{d}")).collect();
    let mut first_error = None;
    let mut walk = Vec::new();
    for (name, answer) in names.into_iter().zip(auth::txt_many(&queries)) {
        let record = match answer {
            // §4.10 step 2: several records at one name are as none.
            Ok(txt) => dmarc_record(&txt).ok().flatten(),
            Err(e) => {
                first_error.get_or_insert(e);
                None
            }
        };
        walk.push((name, record));
    }
    match first_error {
        Some(e) if walk.iter().all(|(_, d)| d.is_none()) => Err(e),
        _ => Ok(walk),
    }
}

/// `domain`'s organizational domain (RFC 9989 §4.10.2): itself where no
/// name up its tree has a record.
fn organizational_domain(domain: &str) -> anyhow::Result<String> {
    let walk = walked(domain)?;
    Ok(walk_result(&walk).map_or_else(|| domain.to_ascii_lowercase(), |(.., org)| org))
}

/// `domain`'s DMARC policy (RFC 9989 §4.10.1): at `_dmarc.<domain>`, else
/// at its organizational domain or the public suffix domain above it, as
/// the DNS tree walk finds them. `None` where none publishes one. Report
/// addresses at other organizations are checked for their consent.
pub(crate) fn dmarc(domain: &str) -> anyhow::Result<Option<Dmarc>> {
    let walk = walked(domain)?;
    let Some((at, mut found, organization)) = walk_result(&walk) else {
        return Ok(None);
    };
    found.at = at;
    found.organization = organization;
    // RFC 9990 §4: a report address whose organizational domain isn't the
    // policy's must publish `<domain>._report._dmarc.<its host>` agreeing
    // to take them.
    let mut outside: Vec<(String, String)> = Vec::new();
    for (uri, host) in found
        .rua
        .iter()
        .filter_map(|u| mailto_domain(u).map(|d| (u.clone(), d)))
    {
        let same = host == found.organization
            || host.ends_with(&format!(".{}", found.organization))
                && organizational_domain(&host).is_ok_and(|org| org == found.organization);
        if !same {
            outside.push((uri, host));
        }
    }
    if !outside.is_empty() {
        let names: Vec<String> = outside
            .iter()
            .map(|(_, d)| format!("{}._report._dmarc.{d}", found.at))
            .collect();
        for ((uri, _), answer) in outside.into_iter().zip(auth::txt_many(&names)) {
            // Unanswered isn't refused: DNS may not have answered here.
            let Ok(txt) = answer else { continue };
            let agreed = txt.iter().any(|t| {
                t.split(';')
                    .next()
                    .is_some_and(|v| v.trim().eq_ignore_ascii_case("v=DMARC1"))
            });
            if !agreed {
                found.unauthorized.push(uri);
            }
        }
    }
    Ok(Some(found))
}

/// The selectors of `head`'s DKIM signatures made for `domain` (`d=`
/// the domain itself), as a message's header section has them. Both may be
/// in Unicode there (RFC 8616 §5).
pub(crate) fn signature_selectors(head: &[u8], domain: &str) -> Vec<String> {
    use mailparse::MailHeaderMap as _;
    let Ok((headers, _)) = mailparse::parse_headers(head) else {
        return Vec::new();
    };
    let mut out: Vec<String> = Vec::new();
    for value in headers.get_all_values("DKIM-Signature").into_iter().take(8) {
        let mut d = None;
        let mut s = None;
        for tag in value.split(';').take(32) {
            let Some((k, v)) = tag.split_once('=') else {
                continue;
            };
            let v: String = v.chars().filter(|c| !c.is_whitespace()).collect();
            match k.trim() {
                "d" => d = Some(v),
                "s" => s = Some(v),
                _ => {}
            }
        }
        if let (Some(d), Some(s)) = (d, s)
            && auth::a_labels(d.trim_end_matches('.')) == auth::a_labels(domain)
            && let s = auth::a_labels(&s)
            && crate::sync::dmarc_report::is_selector(&s)
            && !out.contains(&s)
        {
            out.push(s);
        }
    }
    out
}

fn clip(text: &str) -> String {
    crate::sync::health::clip(text, MOST_RECORD)
}

/// Whether a BIMI logo address is one receivers fetch: HTTPS, ending in
/// `.svg` (BIMI's SVG Tiny PS), on a host name.
pub(crate) fn bimi_location_valid(location: &str) -> bool {
    url::Url::parse(location).is_ok_and(|u| {
        u.scheme() == "https"
            && u.host_str().is_some()
            && u.path().to_ascii_lowercase().ends_with(".svg")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spf_terms_say_what_asks_dns() {
        let terms =
            spf_terms("v=spf1 ip4:192.0.2.0/24 mx include:_spf.example.net ptr ~all").unwrap();
        assert_eq!(
            terms,
            vec![
                SpfTerm::Other,
                SpfTerm::Lookup {
                    follows: None,
                    ptr: false
                },
                SpfTerm::Lookup {
                    follows: Some("_spf.example.net".into()),
                    ptr: false
                },
                SpfTerm::Lookup {
                    follows: None,
                    ptr: true
                },
                SpfTerm::All('~'),
            ]
        );
        assert_eq!(
            spf_terms("v=spf1 redirect=_spf.example.com").unwrap(),
            vec![SpfTerm::Lookup {
                follows: Some("_spf.example.com".into()),
                ptr: false
            }]
        );
        // Macros aren't followed; unknown modifiers are ignored, unknown
        // mechanisms aren't.
        assert_eq!(
            spf_terms("v=spf1 include:%{d}.example.com foo=bar bogus:x -all").unwrap(),
            vec![
                SpfTerm::Lookup {
                    follows: None,
                    ptr: false
                },
                SpfTerm::Other,
                SpfTerm::Unknown("bogus:x".into()),
                SpfTerm::All('-'),
            ]
        );
        assert!(spf_terms("v=DKIM1; p=").is_none());
    }

    #[test]
    fn only_one_spf_record_counts() {
        let one = vec![
            "v=spf1 -all".to_owned(),
            "google-site-verification=x".to_owned(),
        ];
        assert_eq!(spf_record(&one), Ok(Some(&one[0])));
        assert_eq!(spf_record(&["other".to_owned()]), Ok(None));
        assert_eq!(
            spf_record(&["v=spf1 -all".to_owned(), "v=spf1 ~all".to_owned()]),
            Err(())
        );
    }

    #[test]
    fn spf_grades() {
        let spf = |all, problems| Spf {
            record: String::new(),
            all,
            lookups: 1,
            problems,
        };
        assert_eq!(spf(Some('-'), vec![]).grade(), Grade::Good);
        assert_eq!(spf(Some('~'), vec![]).grade(), Grade::Good);
        assert_eq!(spf(Some('?'), vec![]).grade(), Grade::Weak);
        assert_eq!(spf(Some('-'), vec![SpfProblem::Ptr]).grade(), Grade::Weak);
        assert_eq!(
            spf(Some('+'), vec![SpfProblem::PassAll]).grade(),
            Grade::Bad
        );
        assert_eq!(
            spf(Some('-'), vec![SpfProblem::TooManyLookups(12)]).grade(),
            Grade::Bad
        );
    }

    #[test]
    fn dkim_keys_say_their_kind_and_size() {
        use base64::Engine as _;
        let rsa = openssl::rsa::Rsa::generate(2048).unwrap();
        let der = openssl::pkey::PKey::from_rsa(rsa)
            .unwrap()
            .public_key_to_der()
            .unwrap();
        let p = base64::engine::general_purpose::STANDARD.encode(der);
        // Split as long TXT records are, with spaces between the parts.
        let record = format!("v=DKIM1; k=rsa; p={} {}", &p[..100], &p[100..]);
        let key = dkim_key("s1", &record).unwrap();
        assert_eq!((key.kind.as_str(), key.bits), ("rsa", Some(2048)));
        assert_eq!(key.grade(), Grade::Good);
        let ed = base64::engine::general_purpose::STANDARD.encode([7u8; 32]);
        let key = dkim_key("ed", &format!("v=DKIM1; k=ed25519; t=y; p={ed}")).unwrap();
        assert_eq!(key.bits, Some(256));
        assert!(key.testing);
        assert_eq!(key.grade(), Grade::Weak);
        let revoked = dkim_key("old", "v=DKIM1; p=").unwrap();
        assert!(revoked.revoked);
        assert_eq!(revoked.grade(), Grade::Bad);
        assert!(dkim_key("x", "v=DKIM1; p=!!!").unwrap().broken);
        assert!(dkim_key("x", "v=spf1 -all").is_none());
        assert!(dkim_key("x", "v=DKIM2; p=abc").is_none());
    }

    #[test]
    fn dmarc_records_read_with_defaults() {
        let d = parse_dmarc(
            "v=DMARC1; p=Reject; rua=mailto:d@example.com,mailto:x@rua.example!10m; adkim=s",
        )
        .unwrap();
        assert_eq!(d.policy, "reject");
        assert_eq!(d.percent, 100);
        assert_eq!(d.rua.len(), 2);
        assert!(d.strict_dkim && !d.strict_spf);
        assert_eq!(d.grade(), Grade::Good);
        let d = parse_dmarc("v=DMARC1; p=quarantine; pct=25").unwrap();
        assert_eq!(d.grade(), Grade::Weak);
        assert_eq!(
            parse_dmarc("v=DMARC1; p=none").unwrap().grade(),
            Grade::Weak
        );
        assert_eq!(
            parse_dmarc("v=DMARC1; p=bogus").unwrap().grade(),
            Grade::Bad
        );
        assert!(parse_dmarc("p=reject; v=DMARC1").is_none());
        assert_eq!(
            dmarc_record(&["v=DMARC1; p=none".into(), "v=DMARC1; p=reject".into()]),
            Err(())
        );
    }

    #[test]
    fn dmarcbis_tags_read_and_testing_isnt_enforcing() {
        let d = parse_dmarc("v=DMARC1; p=reject; np=Reject; t=y; psd=n").unwrap();
        assert!(d.testing && !d.has_percent);
        assert_eq!(
            (d.nonexistent_policy.as_str(), d.psd),
            ("reject", Some(false))
        );
        assert_eq!(d.grade(), Grade::Weak);
        assert!(
            parse_dmarc("v=DMARC1; p=reject; pct=100")
                .unwrap()
                .has_percent
        );
    }

    #[test]
    fn tree_walks_go_up_at_most_eight_names() {
        assert_eq!(
            tree_walk("Mail.Example.com."),
            ["mail.example.com", "example.com", "com"]
        );
        // RFC 9989 §4.10's example: past seven labels, straight to seven.
        assert_eq!(
            tree_walk("a.b.c.d.e.f.g.h.i.j.mail.example.com"),
            [
                "a.b.c.d.e.f.g.h.i.j.mail.example.com",
                "g.h.i.j.mail.example.com",
                "h.i.j.mail.example.com",
                "i.j.mail.example.com",
                "j.mail.example.com",
                "mail.example.com",
                "example.com",
                "com",
            ]
        );
        assert_eq!(tree_walk("a.b.c.d.e.f.g.h").len(), 8);
    }

    #[test]
    fn tree_walks_settle_the_policy_and_organization() {
        let rec = |r: &str| parse_dmarc(r);
        let walk = |names: &[(&str, Option<&str>)]| -> Vec<(String, Option<Dmarc>)> {
            names
                .iter()
                .map(|(n, r)| (n.to_string(), r.and_then(rec)))
                .collect()
        };
        // RFC 9989 B.4.2: the highest record is the organization's, and
        // its policy applies to a name without its own.
        let deep = walk(&[
            ("k.example.com", None),
            ("example.com", Some("v=DMARC1; p=reject")),
            ("com", None),
        ]);
        let (at, d, org) = walk_result(&deep).unwrap();
        assert_eq!(
            (at.as_str(), d.policy.as_str(), org.as_str()),
            ("example.com", "reject", "example.com")
        );
        // A name's own record applies, the organization still the highest.
        let own = walk(&[
            ("signing.example.com", Some("v=DMARC1; p=none")),
            ("example.com", Some("v=DMARC1; p=reject")),
            ("com", None),
        ]);
        let (at, d, org) = walk_result(&own).unwrap();
        assert_eq!(
            (at.as_str(), d.policy.as_str(), org.as_str()),
            ("signing.example.com", "none", "example.com")
        );
        // B.4.3: below a public suffix's record (psd=y), the name under it.
        let psd = walk(&[
            ("mail.mega.bank.example", None),
            ("mega.bank.example", None),
            ("bank.example", Some("v=DMARC1; p=reject; psd=y")),
            ("example", None),
        ]);
        let (at, _, org) = walk_result(&psd).unwrap();
        assert_eq!(
            (at.as_str(), org.as_str()),
            ("bank.example", "mega.bank.example")
        );
        // psd=n: that name is the organization, and the walk stops there.
        let stop = walk(&[
            ("a.mail.example.com", None),
            ("mail.example.com", Some("v=DMARC1; p=quarantine; psd=n")),
            ("example.com", Some("v=DMARC1; p=none")),
        ]);
        let (at, d, org) = walk_result(&stop).unwrap();
        assert_eq!(
            (at.as_str(), d.policy.as_str(), org.as_str()),
            ("mail.example.com", "quarantine", "mail.example.com")
        );
        assert!(walk_result(&walk(&[("example.org", None), ("org", None)])).is_none());
    }

    #[test]
    fn report_addresses_name_their_domain() {
        assert_eq!(
            mailto_domain("mailto:d@Rua.Example!10m").as_deref(),
            Some("rua.example")
        );
        assert_eq!(mailto_domain("https://r.example/"), None);
    }

    #[test]
    fn signatures_name_their_selectors() {
        let head = b"DKIM-Signature: v=1; a=rsa-sha256; d=Example.com;\r\n s=fm2; h=from:to; bh=x; b=y\r\nDKIM-Signature: v=1; d=other.example; s=x1; b=z\r\nFrom: a@example.com\r\n\r\n";
        assert_eq!(signature_selectors(head, "example.com"), ["fm2"]);
        assert!(signature_selectors(head, "example.net").is_empty());
        let head = "DKIM-Signature: v=1; d=bücher.example; s=grün; b=y\r\n\r\n";
        assert_eq!(
            signature_selectors(head.as_bytes(), "xn--bcher-kva.example"),
            ["xn--grn-ioa"]
        );
    }

    #[test]
    fn bimi_logos_are_https_svg() {
        assert!(bimi_location_valid("https://example.com/logo.svg"));
        assert!(!bimi_location_valid("http://example.com/logo.svg"));
        assert!(!bimi_location_valid("https://example.com/logo.png"));
        assert!(!bimi_location_valid("logo.svg"));
    }
}
