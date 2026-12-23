//! Recipient rules (Settings → Composing → Recipient rules): the format,
//! signature and encryption Settings give every message, chosen otherwise
//! for particular people and domains, for the organization or everyone
//! outside it, and for particular mailboxes or sending addresses. "Always
//! plain text for lists.kernel.org", "the formal signature outside the
//! company and none inside", "always encrypted to legal@example.com".
//!
//! Encryption a rule requires fails closed: a message to anyone it covers
//! goes encrypted, with the method it names, or not at all. The composer
//! turns encryption on and says what stands in the way; sending checks
//! again (`Backend::enforce_rules`) whatever made the draft (an automatic
//! reply, a message scheduled before the rule was written), turning
//! encryption on and refusing when a recipient's key or certificate is
//! missing, expired or revoked. Mail Picacho sends as it is (invitations
//! and their answers, read receipts) is encrypted to them too
//! (`Backend::protect_raw_for_rules`), and redirects go as encrypted
//! attachments.
//!
//! Everything here is pure and bounded: rules, patterns and signatures
//! are kept to `MAX_*`, however the preference was written, and a
//! message's recipients are matched by lookups, not by scanning every
//! rule's patterns for each.
use crate::i18n::dates::Local as _;
use crate::manage::send_checks;
use serde::{Deserialize, Deserializer, Serialize};
use std::collections::{HashMap, HashSet};

/// The most rules kept.
pub const MAX_RULES: usize = 500;
/// The most addresses and domains one rule lists.
pub const MAX_PATTERNS: usize = 500;
/// The longest rule name, in characters.
pub const MAX_NAME_CHARS: usize = 120;
/// The longest signature a rule gives, in bytes.
pub const MAX_SIGNATURE_BYTES: usize = 32 * 1024;
/// The longest local part of an address (RFC 5321 §4.5.3.1.1).
const MAX_LOCAL_LEN: usize = 64;
/// How many recipients an explanation names before "and N more".
pub const NAMED: usize = 3;

/// Whom a rule is for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AppliesTo {
    /// The addresses and domains it lists (`ComposeRule::patterns`).
    #[default]
    Listed,
    /// Recipients at the organization's domains
    /// (`send_checks::internal_domains`).
    Internal,
    /// Recipients outside them.
    External,
    /// Every recipient: with a sender, that mailbox's own defaults.
    Everyone,
    /// Written by a later version: for encryption, every recipient (so
    /// what it required still is); otherwise nobody.
    #[serde(other)]
    Unknown,
}

/// The format a rule asks for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FormatChoice {
    /// As Settings → Composing says.
    #[default]
    Usual,
    Plain,
    Formatted,
    #[serde(other)]
    Unknown,
}

/// The signature a rule gives.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SignatureChoice {
    /// The sender's, as Settings → Composing → Signature says.
    #[default]
    Usual,
    /// None at all.
    None,
    /// The rule's own (`ComposeRule::signature_text`).
    Custom,
    #[serde(other)]
    Unknown,
}

/// What a rule says about encrypting.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EncryptionChoice {
    /// As chosen for each message.
    #[default]
    Usual,
    /// Encrypted whenever every recipient's key or certificate is here.
    Prefer,
    /// Always encrypted; never sent otherwise.
    Require,
    /// Written by a later version: taken as `Require`, so nothing goes
    /// unencrypted that a rule may have kept from it.
    #[serde(other)]
    Unknown,
}

/// The kind of encryption a rule asks for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Method {
    /// OpenPGP or S/MIME, whichever every recipient has.
    #[default]
    Any,
    #[serde(rename = "openpgp")]
    OpenPgp,
    Smime,
    #[serde(other)]
    Unknown,
}

impl Method {
    /// `Unknown` as `Any`.
    fn known(self) -> Self {
        if self == Method::Unknown {
            Method::Any
        } else {
            self
        }
    }
    /// The name people know it by.
    pub fn label(self) -> &'static str {
        match self.known() {
            Method::OpenPgp => "OpenPGP",
            Method::Smime => "S/MIME",
            _ => t!("compose-rules-method-any"),
        }
    }
    /// Both kinds asked for, by different rules: no one message can.
    fn meet(self, other: Method) -> Option<Method> {
        match (self.known(), other.known()) {
            (Method::Any, m) | (m, Method::Any) => Some(m),
            (a, b) if a == b => Some(a),
            _ => None,
        }
    }
}

/// One rule: whom it is for, from which sender, and what it changes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ComposeRule {
    pub id: String,
    /// Its name in Settings and in what the composer says; empty: what it
    /// applies to (`label`).
    pub name: String,
    pub enabled: bool,
    pub applies_to: AppliesTo,
    /// With `AppliesTo::Listed`: addresses (`ana@example.org`) and domains
    /// (`lists.kernel.org`, their subdomains too), as `parse_patterns`
    /// keeps them.
    pub patterns: Vec<String>,
    /// The mailbox (its id) or sending address (lowercase) whose messages
    /// it applies to; empty: every sender's.
    pub sender: String,
    pub format: FormatChoice,
    pub signature: SignatureChoice,
    /// With `SignatureChoice::Custom`: the signature, written as
    /// Settings' signatures are (Markdown or HTML).
    pub signature_text: String,
    pub encryption: EncryptionChoice,
    pub method: Method,
    /// With encryption required: S/MIME goes only once each recipient's
    /// certificate is known not to be revoked (its issuer's current list
    /// doesn't name it), rather than whenever it isn't known to be.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub check_revocation: bool,
}

impl Default for ComposeRule {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            enabled: true,
            applies_to: AppliesTo::Listed,
            patterns: Vec::new(),
            sender: String::new(),
            format: FormatChoice::Usual,
            signature: SignatureChoice::Usual,
            signature_text: String::new(),
            encryption: EncryptionChoice::Usual,
            method: Method::Any,
            check_revocation: false,
        }
    }
}

impl ComposeRule {
    /// A new rule, with an id of its own.
    pub fn new() -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            ..Self::default()
        }
    }
    /// Its encryption as it counts: a later version's choice as required.
    fn encryption(&self) -> EncryptionChoice {
        match self.encryption {
            EncryptionChoice::Unknown => EncryptionChoice::Require,
            e => e,
        }
    }
    /// Whether it changes anything at all.
    pub fn does_something(&self) -> bool {
        !matches!(self.format, FormatChoice::Usual | FormatChoice::Unknown)
            || !matches!(
                self.signature,
                SignatureChoice::Usual | SignatureChoice::Unknown
            )
            || self.encryption() != EncryptionChoice::Usual
    }
    /// Whether it applies to messages from `account` (an id) sent as
    /// `from`.
    fn covers_sender(&self, account: &str, from: &str) -> bool {
        let sender = self.sender.trim();
        sender.is_empty()
            || sender == account
            || (sender.contains('@') && sender.eq_ignore_ascii_case(from.trim()))
    }
    /// What it is called: its name, or what it applies to.
    pub fn label(&self) -> String {
        let name = self.name.trim();
        if !name.is_empty() {
            return name.to_owned();
        }
        match self.applies_to {
            AppliesTo::Internal => t!("compose-rules-applies-internal").to_owned(),
            AppliesTo::External => t!("compose-rules-applies-external").to_owned(),
            AppliesTo::Everyone | AppliesTo::Unknown => {
                t!("compose-rules-applies-everyone").to_owned()
            }
            AppliesTo::Listed => {
                let shown = self.patterns.len().min(NAMED);
                let names = self.patterns[..shown].join(", ");
                match self.patterns.len() - shown {
                    0 => names,
                    more => t!("compose-rules-and-more", names = names, more = more),
                }
            }
        }
    }
    /// The rule kept to the sizes allowed: its name to one line of
    /// `MAX_NAME_CHARS`, its patterns parsed again (at most
    /// `MAX_PATTERNS`), its signature to `MAX_SIGNATURE_BYTES`.
    pub fn bounded(mut self) -> Self {
        self.name = one_line(&self.name, MAX_NAME_CHARS);
        let typed = self.patterns.join("\n");
        self.patterns = parse_patterns(&typed).0;
        self.sender = one_line(&self.sender, 320);
        truncate_bytes(&mut self.signature_text, MAX_SIGNATURE_BYTES);
        self.id = one_line(&self.id, 64);
        if self.id.is_empty() {
            self.id = uuid::Uuid::new_v4().to_string();
        }
        self
    }
}

/// `text` as one line (line breaks and other controls as spaces, trimmed)
/// of at most `max` characters.
fn one_line(text: &str, max: usize) -> String {
    text.chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .take(max)
        .collect::<String>()
        .trim()
        .to_owned()
}

/// Cuts `text` to at most `max` bytes, at a character's start.
fn truncate_bytes(text: &mut String, max: usize) {
    if text.len() > max {
        let mut end = max;
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        text.truncate(end);
    }
}

/// Recipient rules as the preference holds them: each that can be read,
/// kept to the sizes allowed, at most `MAX_RULES`. One that can't be read
/// (written wrong by hand) is left out rather than losing them all.
pub fn deserialize_rules<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<ComposeRule>, D::Error> {
    let values = Option::<Vec<serde_json::Value>>::deserialize(d)?.unwrap_or_default();
    Ok(from_values(values))
}

fn from_values(values: Vec<serde_json::Value>) -> Vec<ComposeRule> {
    let mut seen = HashSet::new();
    values
        .into_iter()
        .filter_map(|v| serde_json::from_value::<ComposeRule>(v).ok())
        .map(ComposeRule::bounded)
        // Ids name rules in Settings: each once.
        .map(|mut r| {
            if !seen.insert(r.id.clone()) {
                r.id = uuid::Uuid::new_v4().to_string();
                seen.insert(r.id.clone());
            }
            r
        })
        .take(MAX_RULES)
        .collect()
}

/// The rules and organization domains in Settings → Composing's
/// preference (`composing::PREFERENCE`), read on their own: a setting
/// elsewhere in it that this version can't read (a later version's)
/// doesn't take the rules with it, as it would reading the whole.
pub fn from_preference(json: &str) -> (Vec<ComposeRule>, Vec<String>) {
    let Ok(serde_json::Value::Object(mut map)) = serde_json::from_str::<serde_json::Value>(json)
    else {
        return (Vec::new(), Vec::new());
    };
    let rules = match map.remove("recipient_rules") {
        Some(serde_json::Value::Array(values)) => from_values(values),
        _ => Vec::new(),
    };
    let domains = match map.remove("internal_domains") {
        Some(serde_json::Value::Array(values)) => values
            .into_iter()
            .filter_map(|v| v.as_str().map(str::to_owned))
            .take(send_checks::MAX_DOMAINS)
            .collect(),
        _ => Vec::new(),
    };
    (rules, domains)
}

// --- A draft's own choices ---------------------------------------------------

/// What a draft keeps of the rules applied to it, so it is reopened (here
/// or on another device) as it was left: whether its format and encryption
/// were chosen by hand (the rules then leave them), and what they were
/// before a rule changed them (to go back to once none asks). A draft
/// without it (from before rules, or another app) is taken as having its
/// format chosen by hand.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct DraftRules {
    pub format_by_hand: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format_before: Option<bool>,
    pub encryption_by_hand: bool,
    /// (encrypted, with S/MIME).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub encryption_before: Option<(bool, bool)>,
}

impl DraftRules {
    /// As a draft's options header says it (`rules=…`): words separated
    /// by spaces, those not known left out.
    pub fn to_option(self) -> String {
        let mut words = vec!["on"];
        if self.format_by_hand {
            words.push("format-by-hand");
        }
        match self.format_before {
            Some(true) => words.push("was-formatted"),
            Some(false) => words.push("was-plain"),
            None => {}
        }
        if self.encryption_by_hand {
            words.push("encryption-by-hand");
        }
        if let Some((encrypted, smime)) = self.encryption_before {
            words.push(if encrypted {
                "was-encrypted"
            } else {
                "was-unencrypted"
            });
            if smime {
                words.push("was-smime");
            }
        }
        words.join(" ")
    }
    /// `to_option`'s words read back; `None` without `on`.
    pub fn from_option(value: &str) -> Option<Self> {
        let words: Vec<&str> = value.split_whitespace().take(16).collect();
        if !words.contains(&"on") {
            return None;
        }
        let has = |w: &str| words.contains(&w);
        Some(Self {
            format_by_hand: has("format-by-hand"),
            format_before: if has("was-formatted") {
                Some(true)
            } else if has("was-plain") {
                Some(false)
            } else {
                None
            },
            encryption_by_hand: has("encryption-by-hand"),
            encryption_before: if has("was-encrypted") || has("was-unencrypted") {
                Some((has("was-encrypted"), has("was-smime")))
            } else {
                None
            },
        })
    }
}

// --- Addresses and domains ---------------------------------------------------

/// A rule's pattern: one address, or a domain and its subdomains.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Pattern {
    Address(String),
    Domain(String),
}

/// `raw` as a pattern: an address (`ana@example.org`, its local part
/// lowercase and unquoted, its domain as `normalize_domain` writes it),
/// or a domain (`example.org`, `@example.org`, `*.example.org`).
fn pattern(raw: &str) -> Option<Pattern> {
    let raw = raw.trim().trim_matches(|c| c == '<' || c == '>');
    if raw.is_empty() {
        return None;
    }
    match raw.rsplit_once('@') {
        Some((local, _)) if !local.is_empty() => normalize_address(raw).map(Pattern::Address),
        _ => send_checks::normalize_domain(raw).map(Pattern::Domain),
    }
}

/// `address` as rules compare it: its local part lowercase (unquoted
/// where quoting changes nothing, so `"ana"@x` is `ana@x`), its domain as
/// `normalize_domain` writes it (IDNA, lowercase, no trailing dot). `None`
/// when it isn't an address.
pub fn normalize_address(address: &str) -> Option<String> {
    let (local, domain) = address.trim().rsplit_once('@')?;
    let local = unquote(local.trim());
    if local.is_empty()
        || local.chars().count() > MAX_LOCAL_LEN
        || local.chars().any(|c| c.is_control() || c.is_whitespace())
    {
        return None;
    }
    let domain = send_checks::normalize_domain(domain).or_else(|| {
        // A single-label or literal domain (`localhost`, `[192.0.2.1]`)
        // still names an address, compared as written.
        let d = domain.trim().trim_end_matches('.').to_lowercase();
        (!d.is_empty() && d.len() <= 255 && !d.chars().any(|c| c.is_control() || c == '@'))
            .then_some(d)
    })?;
    Some(format!("{}@{domain}", local.to_lowercase()))
}

/// A quoted local part without its quotes and escapes, when that leaves
/// one that needs none (RFC 5322 §3.2.4: `"ana"` is `ana`); otherwise as
/// written.
fn unquote(local: &str) -> String {
    let Some(inner) = local
        .strip_prefix('"')
        .and_then(|l| l.strip_suffix('"'))
        .filter(|_| local.len() >= 2)
    else {
        return local.to_owned();
    };
    let mut out = String::with_capacity(inner.len());
    let mut escaped = false;
    for c in inner.chars() {
        if escaped {
            out.push(c);
            escaped = false;
        } else if c == '\\' {
            escaped = true;
        } else {
            out.push(c);
        }
    }
    let plain = !out.is_empty()
        && !out.starts_with('.')
        && !out.ends_with('.')
        && !out.contains("..")
        && out
            .chars()
            .all(|c| c.is_alphanumeric() || "!#$%&'*+-/=?^_`{|}~.".contains(c));
    if plain { out } else { local.to_owned() }
}

/// The patterns in `typed` (separated by commas, semicolons, spaces or
/// lines), each once, in order, at most `MAX_PATTERNS`: those kept, and
/// what was typed that isn't an address or a domain.
pub fn parse_patterns(typed: &str) -> (Vec<String>, Vec<String>) {
    let mut seen = HashSet::new();
    let mut kept = Vec::new();
    let mut rejected = Vec::new();
    for word in typed
        .split(|c: char| c == ',' || c == ';' || c.is_whitespace())
        .filter(|w| !w.trim().is_empty())
    {
        match pattern(word) {
            Some(Pattern::Address(a) | Pattern::Domain(a)) => {
                if seen.insert(a.clone()) && kept.len() < MAX_PATTERNS {
                    kept.push(a);
                }
            }
            None if rejected.len() < MAX_PATTERNS => rejected.push(one_line(word, 80)),
            None => {}
        }
    }
    (kept, rejected)
}

/// The addresses in a recipient field, even one still being written that
/// doesn't parse as a whole: each piece between commas or semicolons that
/// has an `@`, inside its angle brackets when it has them. For deciding
/// whether a rule covers a draft, never for sending.
pub fn lenient_addresses(list: &str) -> Vec<String> {
    if let Ok(parsed) = crate::sync::smtp::recipients(list) {
        return parsed.into_iter().map(|(_, email)| email).collect();
    }
    list.split([',', ';'])
        .filter_map(|piece| {
            let piece = piece.trim();
            let inner = match (piece.rfind('<'), piece.rfind('>')) {
                (Some(open), Some(close)) if open < close => &piece[open + 1..close],
                _ => piece,
            };
            let inner = inner.trim().trim_matches('"');
            inner.contains('@').then(|| inner.to_owned())
        })
        .collect()
}

/// Whether `domain` is one of `internal` or a subdomain of one.
fn is_internal(domain: Option<&str>, internal: &[String]) -> bool {
    let Some(domain) = domain else { return false };
    internal.iter().any(|d| {
        domain == d
            || domain
                .strip_suffix(d.as_str())
                .is_some_and(|rest| rest.ends_with('.'))
    })
}

/// The domain of a normalized address, when it is a domain name.
fn domain_of(address: &str) -> Option<&str> {
    address
        .rsplit_once('@')
        .map(|(_, d)| d)
        .filter(|d| d.contains('.') && !d.starts_with('['))
}

// --- Matching ----------------------------------------------------------------

/// Who sends: the mailbox (its id), the address it goes from, and the
/// organization's domains as Settings → Composing → Sending names them.
#[derive(Clone, Copy, Debug)]
pub struct Sender<'a> {
    pub account: &'a str,
    pub from: &'a str,
    pub internal_domains: &'a [String],
}

/// Rules made ready to match: each address and domain they list, with the
/// rules (by position) that list it.
#[derive(Clone, Debug, Default)]
pub struct Matcher {
    rules: Vec<ComposeRule>,
    addresses: HashMap<String, Vec<u32>>,
    domains: HashMap<String, Vec<u32>>,
    /// Rules for a whole group (inside, outside, everyone, unknown).
    groups: Vec<u32>,
}

impl Matcher {
    pub fn new(rules: &[ComposeRule]) -> Self {
        let rules: Vec<ComposeRule> = rules.iter().take(MAX_RULES).cloned().collect();
        let mut m = Matcher::default();
        for (i, rule) in rules.iter().enumerate() {
            let i = i as u32;
            if !rule.enabled || !rule.does_something() {
                continue;
            }
            if rule.applies_to != AppliesTo::Listed {
                m.groups.push(i);
                continue;
            }
            for p in rule
                .patterns
                .iter()
                .take(MAX_PATTERNS)
                .filter_map(|p| pattern(p))
            {
                let (map, key) = match p {
                    Pattern::Address(a) => (&mut m.addresses, a),
                    Pattern::Domain(d) => (&mut m.domains, d),
                };
                let at = map.entry(key).or_default();
                if at.last() != Some(&i) {
                    at.push(i);
                }
            }
        }
        m.rules = rules;
        m
    }

    /// The rules it was made from.
    pub fn rules(&self) -> &[ComposeRule] {
        &self.rules
    }

    /// The rules (by position, in order) that apply to `address` (as
    /// `normalize_address` writes it, or `None` for no recipient yet) from
    /// `sender`, and whether each counts only for encryption.
    fn applying(
        &self,
        address: Option<&str>,
        sender: &Sender,
        internal: &[String],
    ) -> Vec<(u32, bool)> {
        let mut found: Vec<(u32, bool)> = Vec::new();
        if let Some(address) = address {
            if let Some(list) = self.addresses.get(address) {
                found.extend(list.iter().map(|i| (*i, false)));
            }
            // The domain and each domain it is under: a.b.example.org,
            // b.example.org, example.org (never the bare top level).
            let mut domain = domain_of(address);
            while let Some(d) = domain {
                if let Some(list) = self.domains.get(d) {
                    found.extend(list.iter().map(|i| (*i, false)));
                }
                domain = d
                    .split_once('.')
                    .map(|(_, rest)| rest)
                    .filter(|r| r.contains('.'));
            }
        }
        let inside = address.is_some_and(|a| is_internal(domain_of(a), internal));
        for &i in &self.groups {
            let rule = &self.rules[i as usize];
            let applies = match rule.applies_to {
                AppliesTo::Everyone => Some(false),
                // With no organization known, nobody is inside or out.
                AppliesTo::Internal => {
                    (address.is_some() && !internal.is_empty() && inside).then_some(false)
                }
                AppliesTo::External => {
                    (address.is_some() && !internal.is_empty() && !inside).then_some(false)
                }
                AppliesTo::Unknown => address.is_some().then_some(true),
                AppliesTo::Listed => None,
            };
            if let Some(only_encryption) = applies {
                found.push((i, only_encryption));
            }
        }
        found.retain(|(i, _)| self.rules[*i as usize].covers_sender(sender.account, sender.from));
        found.sort_unstable();
        found.dedup_by_key(|(i, _)| *i);
        found
    }

    /// What the rules decide for a message from `sender` to `recipients`
    /// (addresses as written; those that aren't addresses are left out).
    /// With none yet, only rules for everyone apply, and not to encryption.
    pub fn resolve(&self, sender: &Sender, recipients: &[String]) -> Outcome {
        let internal = send_checks::internal_domains(sender.from, sender.internal_domains);
        let mut seen = HashSet::new();
        let people: Vec<String> = recipients
            .iter()
            .filter_map(|r| normalize_address(r))
            .filter(|r| seen.insert(r.clone()))
            .collect();
        let mut outcome = Outcome::default();
        if self.rules.is_empty() {
            return outcome;
        }
        let each: Applying = if people.is_empty() {
            vec![(None, self.applying(None, sender, &internal))]
        } else {
            people
                .iter()
                .map(|p| (Some(p.as_str()), self.applying(Some(p), sender, &internal)))
                .collect()
        };
        let rule = |i: u32| &self.rules[i as usize];
        // The first rule (in Settings' order) that says something about it.
        let first = |found: &[(u32, bool)], says: &dyn Fn(&ComposeRule) -> bool| {
            found
                .iter()
                .find(|(i, only_encryption)| !only_encryption && says(rule(*i)))
                .map(|(i, _)| *i)
        };

        // Plain text where any recipient's rule asks for it (a mailing
        // list that refuses HTML refuses the whole message); formatted
        // where one asks and none asks for plain.
        let decided = |wanted: FormatChoice| {
            each.iter()
                .filter_map(|(_, found)| {
                    first(found, &|r| {
                        !matches!(r.format, FormatChoice::Usual | FormatChoice::Unknown)
                    })
                })
                .filter(|i| rule(*i).format == wanted)
                .min()
        };
        outcome.format = decided(FormatChoice::Plain)
            .map(|i| (false, i))
            .or_else(|| decided(FormatChoice::Formatted).map(|i| (true, i)))
            .map(|(formatted, i)| Decision {
                value: formatted,
                rule: rule(i).label(),
            });

        // A rule's own signature (the first rule's, of those that give
        // one), else the usual one for anyone no rule leaves unsigned,
        // else none.
        let signatures: Vec<Option<u32>> = each
            .iter()
            .map(|(_, found)| {
                first(found, &|r| {
                    !matches!(
                        r.signature,
                        SignatureChoice::Usual | SignatureChoice::Unknown
                    )
                })
            })
            .collect();
        let custom = signatures
            .iter()
            .flatten()
            .filter(|i| rule(**i).signature == SignatureChoice::Custom)
            .min();
        outcome.signature = if let Some(&i) = custom {
            SignatureOutcome::Custom {
                text: rule(i).signature_text.trim().to_owned(),
                rule: rule(i).label(),
            }
        } else if signatures.iter().any(Option::is_none) {
            SignatureOutcome::Usual
        } else {
            let i = signatures.iter().flatten().min().copied().unwrap_or(0);
            SignatureOutcome::None {
                rule: rule(i).label(),
            }
        };

        // Encryption: required where any recipient's rule requires it,
        // with the kind every such rule allows.
        let mut e = EncryptionOutcome::default();
        let mut required_method = Some(Method::Any);
        let mut preferred_method = Some(Method::Any);
        let mut first_of: HashMap<Method, (String, String)> = HashMap::new();
        for (address, found) in &each {
            let Some(address) = address else { continue };
            let Some(&(i, _)) = found
                .iter()
                .find(|(i, _)| rule(*i).encryption() != EncryptionChoice::Usual)
            else {
                continue;
            };
            let r = rule(i);
            let method = r.method.known();
            match r.encryption() {
                EncryptionChoice::Require | EncryptionChoice::Unknown => {
                    e.required_count += 1;
                    if e.required.len() < NAMED {
                        e.required.push(((*address).to_owned(), r.label()));
                    }
                    first_of
                        .entry(method)
                        .or_insert_with(|| ((*address).to_owned(), r.label()));
                    required_method = required_method.and_then(|m| m.meet(method));
                    e.check_revocation |= r.check_revocation;
                }
                EncryptionChoice::Prefer => {
                    if e.preferred_by.is_none() {
                        e.preferred_by = Some(r.label());
                    }
                    preferred_method = preferred_method.and_then(|m| m.meet(method));
                }
                EncryptionChoice::Usual => {}
            }
        }
        if e.required_count > 0 {
            e.level = Level::Require;
            match required_method {
                Some(m) => e.method = m,
                None => {
                    let pgp = first_of.get(&Method::OpenPgp).cloned().unwrap_or_default();
                    let smime = first_of.get(&Method::Smime).cloned().unwrap_or_default();
                    e.conflict = Some(Conflict {
                        openpgp: pgp,
                        smime,
                    });
                }
            }
        } else if e.preferred_by.is_some() {
            e.level = Level::Prefer;
            e.method = preferred_method.unwrap_or(Method::Any);
        }
        outcome.encryption = e;
        outcome
    }
}

/// Each recipient (none: before any is written) with the rules that apply
/// to it, by position, and whether each counts for encryption only.
type Applying<'a> = Vec<(Option<&'a str>, Vec<(u32, bool)>)>;

/// A rule's choice, and the rule's name (`ComposeRule::label`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decision<T> {
    pub value: T,
    pub rule: String,
}

/// The signature the rules give a message.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum SignatureOutcome {
    /// The sender's usual one.
    #[default]
    Usual,
    /// None, as this rule says.
    None { rule: String },
    /// This one, as this rule says.
    Custom { text: String, rule: String },
}

/// How strongly the rules ask for encryption.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Level {
    #[default]
    Usual,
    Prefer,
    Require,
}

/// Two rules requiring different kinds of encryption of one message: a
/// recipient each, with the rule's name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Conflict {
    pub openpgp: (String, String),
    pub smime: (String, String),
}

/// What the rules say about encrypting a message.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EncryptionOutcome {
    pub level: Level,
    /// The kind allowed (with `Level::Require`, every requiring rule's).
    pub method: Method,
    /// Rules requiring OpenPGP and S/MIME of one message.
    pub conflict: Option<Conflict>,
    /// The first few recipients it is required for, with the rule's name.
    pub required: Vec<(String, String)>,
    /// How many recipients it is required for.
    pub required_count: usize,
    /// The first rule preferring it, with `Level::Prefer`.
    pub preferred_by: Option<String>,
    /// A requiring rule asks for S/MIME certificates' revocation to be
    /// checked (`ComposeRule::check_revocation`).
    pub check_revocation: bool,
}

impl EncryptionOutcome {
    pub fn required(&self) -> bool {
        self.level == Level::Require
    }
    /// The rule (by name) that requires it, for messages: the first
    /// recipient's.
    pub fn rule(&self) -> String {
        self.required
            .first()
            .map(|(_, r)| r.clone())
            .or_else(|| self.preferred_by.clone())
            .unwrap_or_default()
    }
    /// Those it is required for, as messages name them.
    pub fn named(&self) -> String {
        let names: Vec<&str> = self.required.iter().map(|(a, _)| a.as_str()).collect();
        let names = names.join(", ");
        match self.required_count.saturating_sub(self.required.len()) {
            0 => names,
            more => t!("compose-rules-and-more", names = names, more = more),
        }
    }
}

/// What the rules decide for a message.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    /// Formatted (true) or plain text (false), when a rule says.
    pub format: Option<Decision<bool>>,
    pub signature: SignatureOutcome,
    pub encryption: EncryptionOutcome,
}

// --- Keys --------------------------------------------------------------------

/// Whether a recipient's key (or certificate) can be encrypted to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyState {
    /// It can, until `expires` (when it does).
    Usable { expires: Option<i64> },
    /// None for the address.
    Missing,
    /// Only expired ones, the latest ending then.
    Expired { at: Option<i64> },
    /// Only ones their owner revoked.
    Revoked,
    /// Only ones for a kind of encryption Picacho doesn't support.
    Unsupported,
    /// Only ones that aren't for encryption: they sign, or certify.
    NotForEncryption,
}

impl KeyState {
    pub fn usable(self) -> bool {
        matches!(self, KeyState::Usable { .. })
    }
}

/// Whether every recipient of a message can be encrypted to, each way.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Readiness {
    /// You have an OpenPGP key of your own: without one, protected mail
    /// goes as S/MIME (`smtp::protected`).
    pub own_openpgp: bool,
    pub openpgp: Vec<(String, KeyState)>,
    pub smime: Vec<(String, KeyState)>,
    /// Recipients whose usable S/MIME certificate's revocation couldn't be
    /// checked, and why (`apply_revocation`).
    pub smime_unchecked: Vec<(String, String)>,
    /// Those count as problems for S/MIME (`require_revocation_checks`).
    pub strict_revocation: bool,
}

/// Each of `recipients`' keys and certificates, as encrypting would find
/// them.
pub fn readiness(
    ring: &crate::manage::openpgp::Keyring,
    certs: &crate::manage::smime::Certificates,
    recipients: &[String],
) -> Readiness {
    let mut seen = HashSet::new();
    let people: Vec<&String> = recipients
        .iter()
        .filter(|r| seen.insert(r.trim().to_lowercase()))
        .collect();
    Readiness {
        own_openpgp: ring.has_own(),
        openpgp: people
            .iter()
            .map(|p| ((*p).clone(), ring.encryption_state(p)))
            .collect(),
        smime: people
            .iter()
            .map(|p| ((*p).clone(), certs.encryption_state(p)))
            .collect(),
        smime_unchecked: Vec::new(),
        strict_revocation: false,
    }
}

/// What keeps a message from going encrypted one way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Problem {
    /// OpenPGP, without a key of your own.
    NoOwnKey,
    /// A recipient's key or certificate.
    Key { address: String, state: KeyState },
    /// A recipient's S/MIME certificate whose revocation couldn't be
    /// checked, where a rule asks for it to be.
    Unchecked { address: String, why: String },
}

impl Readiness {
    fn states(&self, method: Method) -> &[(String, KeyState)] {
        if method == Method::Smime {
            &self.smime
        } else {
            &self.openpgp
        }
    }
    /// What stands in the way of encrypting with `method` (OpenPGP or
    /// S/MIME).
    pub fn problems(&self, method: Method) -> Vec<Problem> {
        let mut out = Vec::new();
        if method != Method::Smime && !self.own_openpgp {
            out.push(Problem::NoOwnKey);
        }
        out.extend(self.states(method).iter().filter(|(_, s)| !s.usable()).map(
            |(address, state)| Problem::Key {
                address: address.clone(),
                state: *state,
            },
        ));
        if method == Method::Smime && self.strict_revocation {
            out.extend(
                self.smime_unchecked
                    .iter()
                    .map(|(address, why)| Problem::Unchecked {
                        address: address.clone(),
                        why: why.clone(),
                    }),
            );
        }
        out
    }
    pub fn ready(&self, method: Method) -> bool {
        self.problems(method).is_empty()
    }
    /// The kind of encryption a message goes with when `wanted` is
    /// allowed: as it is now (`smime_now`, or S/MIME without an OpenPGP
    /// key of yours, as sending would), unless only the other one works.
    pub fn choose(&self, wanted: Method, smime_now: bool) -> Method {
        match wanted.known() {
            Method::OpenPgp => Method::OpenPgp,
            Method::Smime => Method::Smime,
            _ => {
                let now = if smime_now || !self.own_openpgp {
                    Method::Smime
                } else {
                    Method::OpenPgp
                };
                let other = if now == Method::Smime {
                    Method::OpenPgp
                } else {
                    Method::Smime
                };
                if !self.ready(now) && self.ready(other) {
                    other
                } else {
                    now
                }
            }
        }
    }
    /// Recipients whose key (with `method`) lasts until now but ends
    /// before `at`, with when: a message scheduled then won't go.
    pub fn expiring_before(&self, method: Method, at: i64) -> Vec<(String, i64)> {
        self.states(method)
            .iter()
            .filter_map(|(address, state)| match state {
                KeyState::Usable { expires: Some(end) } if *end < at => {
                    Some((address.clone(), *end))
                }
                _ => None,
            })
            .collect()
    }
    /// Takes what checking the S/MIME certificates' revocation found (as
    /// `Backend::smime_revocation` answers): a revoked one is no longer
    /// usable, one that couldn't be checked is noted.
    pub fn apply_revocation(
        &mut self,
        found: &[(String, crate::manage::smime::revocation::Status)],
    ) {
        use crate::manage::smime::revocation::Status;
        for (address, status) in found {
            let Some((_, state)) = self
                .smime
                .iter_mut()
                .find(|(a, _)| a.eq_ignore_ascii_case(address))
            else {
                continue;
            };
            match status {
                Status::Revoked => *state = KeyState::Revoked,
                Status::Unknown(why) if state.usable() => {
                    self.smime_unchecked.push((address.clone(), why.clone()));
                }
                _ => {}
            }
        }
    }
    /// Whether certificates whose revocation couldn't be checked keep a
    /// message from going with S/MIME.
    pub fn require_revocation_checks(&mut self, strict: bool) {
        self.strict_revocation = strict;
    }
    /// The recipients whose S/MIME certificate is usable, for checking it
    /// against revocation lists.
    pub fn smime_usable(&self) -> Vec<String> {
        self.smime
            .iter()
            .filter(|(_, s)| s.usable())
            .map(|(a, _)| a.clone())
            .collect()
    }
    /// The recipients a lookup (WKD, keys.openpgp.org) might find an
    /// OpenPGP key for: those without a usable one.
    pub fn to_look_up(&self) -> Vec<String> {
        self.openpgp
            .iter()
            .filter(|(_, s)| !s.usable())
            .map(|(a, _)| a.clone())
            .collect()
    }
}

/// A date as messages write it.
fn date(at: i64) -> String {
    chrono::DateTime::from_timestamp(at, 0)
        .map(|d| {
            d.with_timezone(&chrono::Local)
                .local(t!("dates-month-day-year"))
        })
        .unwrap_or_default()
}

/// What one problem is, in a few words: "ana@x.org has no OpenPGP key",
/// "bo@y.org's S/MIME certificate expired on 3 Mar 2026".
pub fn describe(problem: &Problem, method: Method) -> String {
    let smime = method == Method::Smime;
    match problem {
        Problem::NoOwnKey => t!("compose-rules-no-own-openpgp-key").to_owned(),
        Problem::Key { address, state } => match (state, smime) {
            (KeyState::Missing, false) => t!("compose-rules-key-missing", address = address),
            (KeyState::Missing, true) => {
                t!("compose-rules-certificate-missing", address = address)
            }
            (KeyState::Expired { at: Some(at) }, false) => {
                t!(
                    "compose-rules-key-expired-on",
                    address = address,
                    date = date(*at)
                )
            }
            (KeyState::Expired { at: Some(at) }, true) => t!(
                "compose-rules-certificate-expired-on",
                address = address,
                date = date(*at)
            ),
            (KeyState::Expired { at: None }, false) => {
                t!("compose-rules-key-expired", address = address)
            }
            (KeyState::Expired { at: None }, true) => {
                t!("compose-rules-certificate-expired", address = address)
            }
            (KeyState::Revoked, false) => t!("compose-rules-key-revoked", address = address),
            (KeyState::Revoked, true) => {
                t!("compose-rules-certificate-revoked", address = address)
            }
            (KeyState::Unsupported, _) => {
                t!("compose-rules-key-unsupported", address = address)
            }
            (KeyState::NotForEncryption, _) => {
                t!("compose-rules-key-not-for-encryption", address = address)
            }
            (KeyState::Usable { .. }, _) => String::new(),
        },
        Problem::Unchecked { address, why } => {
            t!(
                "compose-rules-revocation-unchecked",
                address = address,
                why = why
            )
        }
    }
}

/// That `address`'s key (or certificate, with S/MIME) ends on `at`,
/// before a message scheduled then is sent.
pub fn expires_before_sending(address: &str, at: i64, method: Method) -> String {
    if method == Method::Smime {
        t!(
            "compose-rules-certificate-expires-before-sending",
            address = address,
            date = date(at)
        )
    } else {
        t!(
            "compose-rules-key-expires-before-sending",
            address = address,
            date = date(at)
        )
    }
}

/// Why a message that rules require encrypting can't go, if it can't:
/// two kinds required at once, or what is missing for the kind it would
/// go with (`method`). The message says nothing was sent unencrypted.
pub fn blocked(e: &EncryptionOutcome, readiness: &Readiness, method: Method) -> Option<String> {
    if !e.required() {
        return None;
    }
    let strict;
    let readiness = if e.check_revocation && !readiness.strict_revocation {
        strict = Readiness {
            strict_revocation: true,
            ..readiness.clone()
        };
        &strict
    } else {
        readiness
    };
    if let Some(c) = &e.conflict {
        return Some(t!(
            "compose-rules-blocked-conflict",
            openpgp_rule = c.openpgp.1,
            openpgp_address = c.openpgp.0,
            smime_rule = c.smime.1,
            smime_address = c.smime.0
        ));
    }
    let reasons = reasons(readiness, method)?;
    Some(t!(
        "compose-rules-blocked",
        rule = e.rule(),
        who = e.named(),
        reasons = reasons
    ))
}

/// What keeps a message from going encrypted with `method`, the first
/// few problems in a few words each; `None` when nothing does.
pub fn reasons(readiness: &Readiness, method: Method) -> Option<String> {
    let problems = readiness.problems(method);
    if problems.is_empty() {
        return None;
    }
    let shown: Vec<String> = problems
        .iter()
        .take(NAMED)
        .map(|p| describe(p, method))
        .collect();
    let reasons = shown.join("; ");
    Some(if problems.len() > NAMED {
        t!(
            "compose-rules-and-more",
            names = reasons,
            more = problems.len() - NAMED
        )
    } else {
        reasons
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(patterns: &[&str]) -> ComposeRule {
        ComposeRule {
            patterns: patterns.iter().map(|p| p.to_string()).collect(),
            ..ComposeRule::new()
        }
    }
    fn me<'a>(internal: &'a [String]) -> Sender<'a> {
        Sender {
            account: "acct",
            from: "me@corp.example",
            internal_domains: internal,
        }
    }
    fn to(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn patterns_are_addresses_or_domains_normalized() {
        let (kept, rejected) = parse_patterns(
            " Lists.Kernel.ORG, @Example.com; *.bücher.example\nAna@Example.org \"bob\"@x.test not_a_domain a@b@ ",
        );
        assert_eq!(
            kept,
            [
                "lists.kernel.org",
                "example.com",
                "xn--bcher-kva.example",
                "ana@example.org",
                "bob@x.test"
            ]
        );
        assert_eq!(rejected, ["not_a_domain", "a@b@"]);
        // Each once; bounded.
        let many: String = (0..MAX_PATTERNS + 50)
            .map(|i| format!("d{i}.example "))
            .collect();
        assert_eq!(parse_patterns(&many).0.len(), MAX_PATTERNS);
        assert_eq!(parse_patterns("a.example A.example.").0, ["a.example"]);
    }

    #[test]
    fn a_drafts_rule_choices_are_written_and_read_back() {
        for r in [
            DraftRules::default(),
            DraftRules {
                format_by_hand: true,
                format_before: Some(false),
                encryption_by_hand: true,
                encryption_before: Some((true, true)),
            },
            DraftRules {
                format_before: Some(true),
                encryption_before: Some((false, false)),
                ..Default::default()
            },
        ] {
            assert_eq!(DraftRules::from_option(&r.to_option()), Some(r));
        }
        assert_eq!(DraftRules::from_option("format-by-hand"), None);
        assert_eq!(
            DraftRules::from_option("on unknown-word"),
            Some(DraftRules::default())
        );
    }

    #[test]
    fn half_written_fields_still_name_their_addresses() {
        assert_eq!(
            lenient_addresses("Ana <ana@x.example>, \"Bo, Jr\" <bo@y.example>"),
            ["ana@x.example", "bo@y.example"]
        );
        // Doesn't parse as a whole (an unclosed quote): pieces with an @.
        assert_eq!(
            lenient_addresses("\"Ana <ana@x.example>; legal@partner.example, half"),
            ["ana@x.example", "legal@partner.example"]
        );
    }

    #[test]
    fn addresses_compare_however_they_are_written() {
        assert_eq!(
            normalize_address("\"Ana\"@Bücher.Example.").as_deref(),
            Some("ana@xn--bcher-kva.example")
        );
        // Quotes that matter stay.
        assert_eq!(
            normalize_address("\"a b\"@x.test").as_deref(),
            None,
            "a space isn't an address here"
        );
        assert_eq!(
            normalize_address("\"a,b\"@x.test").as_deref(),
            Some("\"a,b\"@x.test")
        );
        assert_eq!(
            normalize_address("root@localhost").as_deref(),
            Some("root@localhost")
        );
        assert_eq!(normalize_address("nobody"), None);
        assert_eq!(normalize_address("@x.test"), None);
        assert_eq!(
            normalize_address(&format!("{}@x.test", "a".repeat(65))),
            None
        );
    }

    #[test]
    fn plain_text_for_a_list_domain_and_its_subdomains() {
        let rules = vec![ComposeRule {
            format: FormatChoice::Plain,
            ..rule(&["lists.kernel.org"])
        }];
        let m = Matcher::new(&rules);
        let none: Vec<String> = vec![];
        let at = |list: &[&str]| m.resolve(&me(&none), &to(list)).format;
        assert_eq!(
            at(&["linux-kernel@Lists.Kernel.org"]).map(|d| d.value),
            Some(false)
        );
        assert_eq!(
            at(&["x@vger.lists.kernel.org"]).map(|d| d.value),
            Some(false)
        );
        assert_eq!(at(&["x@kernel.org"]), None, "not the parent domain");
        assert_eq!(at(&["x@notlists.kernel.org"]), None, "not a lookalike");
        assert_eq!(at(&["friend@example.com"]), None);
        // One list recipient among others: the whole message is plain.
        let mixed = at(&["friend@example.com", "dev@lists.kernel.org"]).unwrap();
        assert!(!mixed.value);
        assert_eq!(mixed.rule, "lists.kernel.org");
    }

    #[test]
    fn plain_wins_over_formatted() {
        let rules = vec![
            ComposeRule {
                format: FormatChoice::Formatted,
                ..rule(&["news.example"])
            },
            ComposeRule {
                name: "Lists".into(),
                format: FormatChoice::Plain,
                ..rule(&["lists.example"])
            },
        ];
        let m = Matcher::new(&rules);
        let none = vec![];
        let o = m.resolve(&me(&none), &to(&["a@news.example", "b@lists.example"]));
        assert_eq!(o.format.unwrap().rule, "Lists");
        let o = m.resolve(&me(&none), &to(&["a@news.example"]));
        assert!(o.format.unwrap().value);
    }

    #[test]
    fn formal_signature_outside_and_none_inside() {
        let rules = vec![
            ComposeRule {
                name: "Inside".into(),
                applies_to: AppliesTo::Internal,
                signature: SignatureChoice::None,
                ..ComposeRule::new()
            },
            ComposeRule {
                name: "Outside".into(),
                applies_to: AppliesTo::External,
                signature: SignatureChoice::Custom,
                signature_text: "  Sam Lee\nAcme Corp.  ".into(),
                ..ComposeRule::new()
            },
        ];
        let m = Matcher::new(&rules);
        let internal = vec!["corp.example".to_string()];
        let sig = |list: &[&str]| m.resolve(&me(&internal), &to(list)).signature;
        assert_eq!(
            sig(&["ana@corp.example", "bo@eu.corp.example"]),
            SignatureOutcome::None {
                rule: "Inside".into()
            }
        );
        let formal = SignatureOutcome::Custom {
            text: "Sam Lee\nAcme Corp.".into(),
            rule: "Outside".into(),
        };
        assert_eq!(sig(&["client@other.example"]), formal);
        // Someone outside among colleagues: formal.
        assert_eq!(sig(&["ana@corp.example", "client@other.example"]), formal);
        // Nobody yet: no rule for everyone, the usual one.
        assert_eq!(sig(&[]), SignatureOutcome::Usual);
        // The sender's own domain counts as inside when none are set.
        let none = vec![];
        assert!(matches!(
            m.resolve(&me(&none), &to(&["ana@corp.example"])).signature,
            SignatureOutcome::None { .. }
        ));
        // From a public service, with none set, nobody is inside or out.
        let gmail = Sender {
            account: "acct",
            from: "me@gmail.com",
            internal_domains: &none,
        };
        assert_eq!(
            m.resolve(&gmail, &to(&["x@other.example"])).signature,
            SignatureOutcome::Usual
        );
    }

    #[test]
    fn an_unsigned_rule_doesnt_take_the_signature_from_others() {
        let rules = vec![ComposeRule {
            signature: SignatureChoice::None,
            ..rule(&["corp.example"])
        }];
        let m = Matcher::new(&rules);
        let none = vec![];
        assert_eq!(
            m.resolve(&me(&none), &to(&["a@corp.example", "b@other.example"]))
                .signature,
            SignatureOutcome::Usual
        );
    }

    #[test]
    fn rules_for_one_sender_and_everyone_as_its_defaults() {
        let rules = vec![
            ComposeRule {
                applies_to: AppliesTo::Everyone,
                sender: "work".into(),
                format: FormatChoice::Plain,
                ..ComposeRule::new()
            },
            ComposeRule {
                applies_to: AppliesTo::Everyone,
                sender: "Alias@Home.example".into(),
                signature: SignatureChoice::None,
                ..ComposeRule::new()
            },
        ];
        let m = Matcher::new(&rules);
        let none = vec![];
        let work = Sender {
            account: "work",
            from: "me@work.example",
            internal_domains: &none,
        };
        // Before any recipient, a new message from it starts plain.
        assert!(!m.resolve(&work, &[]).format.unwrap().value);
        assert!(m.resolve(&me(&none), &[]).format.is_none());
        let alias = Sender {
            account: "home",
            from: "alias@home.example",
            internal_domains: &none,
        };
        assert!(matches!(
            m.resolve(&alias, &to(&["x@y.example"])).signature,
            SignatureOutcome::None { .. }
        ));
    }

    #[test]
    fn disabled_rules_and_rules_doing_nothing_are_skipped() {
        let rules = vec![
            ComposeRule {
                enabled: false,
                encryption: EncryptionChoice::Require,
                ..rule(&["x.example"])
            },
            rule(&["x.example"]),
        ];
        let m = Matcher::new(&rules);
        let none = vec![];
        assert_eq!(
            m.resolve(&me(&none), &to(&["a@x.example"])),
            Outcome::default()
        );
    }

    #[test]
    fn encryption_required_for_contacts_and_domains() {
        let rules = vec![
            ComposeRule {
                name: "Legal".into(),
                encryption: EncryptionChoice::Require,
                method: Method::OpenPgp,
                ..rule(&["legal@partner.example"])
            },
            ComposeRule {
                name: "Health".into(),
                encryption: EncryptionChoice::Require,
                ..rule(&["clinic.example"])
            },
            ComposeRule {
                encryption: EncryptionChoice::Prefer,
                method: Method::Smime,
                ..rule(&["bank.example"])
            },
        ];
        let m = Matcher::new(&rules);
        let none = vec![];
        let e = |list: &[&str]| m.resolve(&me(&none), &to(list)).encryption;
        let one = e(&["Legal@Partner.example"]);
        assert!(one.required());
        assert_eq!(one.method, Method::OpenPgp);
        assert_eq!(one.rule(), "Legal");
        assert_eq!(one.named(), "legal@partner.example");
        assert!(!e(&["other@partner.example"]).required());
        // Any kind meets OpenPGP.
        let both = e(&["legal@partner.example", "dr@clinic.example"]);
        assert_eq!(both.method, Method::OpenPgp);
        assert_eq!(both.required_count, 2);
        // Preferred only.
        let bank = e(&["me@bank.example"]);
        assert_eq!(bank.level, Level::Prefer);
        assert_eq!(bank.method, Method::Smime);
        // Required wins over preferred.
        assert!(e(&["me@bank.example", "dr@clinic.example"]).required());
        // Nobody yet: nothing to encrypt.
        assert!(!e(&[]).required());
    }

    #[test]
    fn openpgp_and_smime_required_at_once_conflict() {
        let rules = vec![
            ComposeRule {
                name: "A".into(),
                encryption: EncryptionChoice::Require,
                method: Method::OpenPgp,
                ..rule(&["a.example"])
            },
            ComposeRule {
                name: "B".into(),
                encryption: EncryptionChoice::Require,
                method: Method::Smime,
                ..rule(&["b.example"])
            },
        ];
        let m = Matcher::new(&rules);
        let none = vec![];
        let e = m
            .resolve(&me(&none), &to(&["x@a.example", "y@b.example"]))
            .encryption;
        let c = e.conflict.clone().unwrap();
        assert_eq!(c.openpgp, ("x@a.example".into(), "A".into()));
        assert_eq!(c.smime, ("y@b.example".into(), "B".into()));
        let message = blocked(&e, &Readiness::default(), Method::OpenPgp).unwrap();
        assert!(message.contains("x@a.example") && message.contains("y@b.example"));
    }

    #[test]
    fn the_first_rule_in_order_decides_for_a_recipient() {
        // A specific contact exempted ahead of its domain's rule.
        let rules = vec![
            ComposeRule {
                encryption: EncryptionChoice::Prefer,
                ..rule(&["press@partner.example"])
            },
            ComposeRule {
                encryption: EncryptionChoice::Require,
                ..rule(&["partner.example"])
            },
        ];
        let m = Matcher::new(&rules);
        let none = vec![];
        let e = |list: &[&str]| m.resolve(&me(&none), &to(list)).encryption.level;
        assert_eq!(e(&["press@partner.example"]), Level::Prefer);
        assert_eq!(e(&["ceo@partner.example"]), Level::Require);
    }

    #[test]
    fn a_later_versions_choices_fail_closed() {
        let json = r#"{
            "recipient_rules": [
                {"patterns": ["x.example"], "encryption": "quantum", "method": "pqc"},
                {"applies_to": "new_group", "encryption": "require", "format": "markdown"},
                {"patterns": 7},
                "garbage"
            ],
            "internal_domains": ["corp.example"],
            "code_theme": "a theme from the future"
        }"#;
        let (rules, domains) = from_preference(json);
        assert_eq!(rules.len(), 2, "unreadable entries are left out");
        assert_eq!(domains, ["corp.example"]);
        assert_eq!(rules[0].encryption, EncryptionChoice::Unknown);
        assert_eq!(rules[0].method, Method::Unknown);
        assert_eq!(rules[1].applies_to, AppliesTo::Unknown);
        assert_eq!(rules[1].format, FormatChoice::Unknown);
        let m = Matcher::new(&rules);
        let none = vec![];
        let o = m.resolve(&me(&none), &to(&["a@x.example"]));
        assert!(o.encryption.required());
        assert_eq!(o.encryption.method, Method::Any);
        // An unknown group requires it of everyone, and changes nothing else.
        let o = m.resolve(&me(&none), &to(&["anyone@else.example"]));
        assert!(o.encryption.required());
        assert!(o.format.is_none());
        assert!(from_preference("not json").0.is_empty());
    }

    #[test]
    fn rules_are_kept_to_their_bounds() {
        let r = ComposeRule {
            id: String::new(),
            name: format!("Line\nbreak {}", "x".repeat(500)),
            signature_text: "é".repeat(MAX_SIGNATURE_BYTES),
            patterns: vec!["Example.COM".into(), "bad pattern".into()],
            ..ComposeRule::default()
        }
        .bounded();
        assert!(!r.id.is_empty());
        assert!(r.name.starts_with("Line break"));
        assert_eq!(r.name.chars().count(), MAX_NAME_CHARS);
        assert!(r.signature_text.len() <= MAX_SIGNATURE_BYTES);
        assert_eq!(r.patterns, ["example.com"]);
        let values: Vec<serde_json::Value> = (0..MAX_RULES + 10)
            .map(|_| serde_json::json!({"id": "same", "patterns": ["a.example"]}))
            .collect();
        let rules = from_values(values);
        assert_eq!(rules.len(), MAX_RULES);
        let ids: HashSet<&String> = rules.iter().map(|r| &r.id).collect();
        assert_eq!(ids.len(), MAX_RULES, "ids are made unique");
    }

    #[test]
    fn many_recipients_are_matched_by_lookup() {
        let rules: Vec<ComposeRule> = (0..MAX_RULES)
            .map(|i| ComposeRule {
                format: FormatChoice::Plain,
                ..rule(&[&format!("d{i}.example")])
            })
            .collect();
        let m = Matcher::new(&rules);
        let none = vec![];
        let people: Vec<String> = (0..20_000)
            .map(|i| format!("p{i}@x{i}.other.example"))
            .collect();
        let started = std::time::Instant::now();
        assert!(m.resolve(&me(&none), &people).format.is_none());
        assert!(started.elapsed() < std::time::Duration::from_secs(5));
    }

    #[test]
    fn readiness_chooses_the_kind_that_works() {
        let usable = KeyState::Usable { expires: None };
        let r = Readiness {
            own_openpgp: true,
            openpgp: vec![
                ("a@x".into(), usable),
                (
                    "b@x".into(),
                    KeyState::Expired {
                        at: Some(1_700_000_000),
                    },
                ),
            ],
            smime: vec![("a@x".into(), usable), ("b@x".into(), usable)],
            ..Default::default()
        };
        assert!(!r.ready(Method::OpenPgp));
        assert!(r.ready(Method::Smime));
        assert_eq!(r.choose(Method::Any, false), Method::Smime);
        assert_eq!(r.choose(Method::OpenPgp, false), Method::OpenPgp);
        assert_eq!(r.to_look_up(), ["b@x"]);
        // A certificate a list here revokes: S/MIME no longer works either.
        use crate::manage::smime::revocation::Status;
        let mut revoked = r.clone();
        assert_eq!(revoked.smime_usable(), ["a@x", "b@x"]);
        revoked.apply_revocation(&[
            ("B@X".to_owned(), Status::Revoked),
            ("a@x".to_owned(), Status::Unknown("no list".into())),
        ]);
        assert_eq!(revoked.smime[1].1, KeyState::Revoked);
        assert!(!revoked.ready(Method::Smime));
        assert!(describe(&revoked.problems(Method::Smime)[0], Method::Smime).contains("revoked"));
        // Unknown counts only where a rule asks for revocation checks.
        let mut unknown = r.clone();
        unknown.apply_revocation(&[("a@x".to_owned(), Status::Unknown("no list".into()))]);
        unknown.smime[1].1 = KeyState::Usable { expires: None };
        assert!(unknown.ready(Method::Smime));
        let strict = EncryptionOutcome {
            level: Level::Require,
            method: Method::Smime,
            check_revocation: true,
            required: vec![("a@x".into(), "R".into())],
            required_count: 1,
            ..Default::default()
        };
        let why = blocked(&strict, &unknown, Method::Smime).unwrap();
        assert!(why.contains("no list"), "{why}");
        unknown.require_revocation_checks(true);
        assert!(!unknown.ready(Method::Smime));
        let none = Readiness {
            own_openpgp: false,
            openpgp: vec![("a@x".into(), usable)],
            smime: vec![("a@x".into(), KeyState::Missing)],
            ..Default::default()
        };
        // Without a key of your own, OpenPGP can't go.
        assert_eq!(none.problems(Method::OpenPgp), [Problem::NoOwnKey]);
        assert_eq!(none.choose(Method::Any, false), Method::Smime);
        let soon = Readiness {
            own_openpgp: true,
            openpgp: vec![("a@x".into(), KeyState::Usable { expires: Some(100) })],
            smime: vec![],
            ..Default::default()
        };
        assert_eq!(
            soon.expiring_before(Method::OpenPgp, 200),
            [("a@x".to_string(), 100)]
        );
        assert!(soon.expiring_before(Method::OpenPgp, 50).is_empty());
    }

    #[test]
    fn blocked_sends_say_why() {
        let rules = vec![ComposeRule {
            name: "Legal".into(),
            encryption: EncryptionChoice::Require,
            ..rule(&["legal.example"])
        }];
        let m = Matcher::new(&rules);
        let none = vec![];
        let e = m.resolve(&me(&none), &to(&["a@legal.example"])).encryption;
        let r = Readiness {
            own_openpgp: true,
            openpgp: vec![("a@legal.example".into(), KeyState::Expired { at: None })],
            smime: vec![],
            ..Default::default()
        };
        let why = blocked(&e, &r, Method::OpenPgp).unwrap();
        assert!(
            why.contains("Legal") && why.contains("a@legal.example"),
            "{why}"
        );
        let fine = Readiness {
            own_openpgp: true,
            openpgp: vec![("a@legal.example".into(), KeyState::Usable { expires: None })],
            smime: vec![],
            ..Default::default()
        };
        assert_eq!(blocked(&e, &fine, Method::OpenPgp), None);
        // Not required: never blocked.
        assert_eq!(
            blocked(&EncryptionOutcome::default(), &r, Method::OpenPgp),
            None
        );
    }

    #[test]
    fn rules_round_trip_through_the_preference() {
        let r = ComposeRule {
            name: "Kernel".into(),
            format: FormatChoice::Plain,
            encryption: EncryptionChoice::Require,
            method: Method::OpenPgp,
            ..rule(&["lists.kernel.org"])
        };
        let json =
            serde_json::to_string(&serde_json::json!({ "recipient_rules": [r.clone()] })).unwrap();
        assert!(json.contains("\"openpgp\""), "{json}");
        let (back, _) = from_preference(&json);
        assert_eq!(back, [r]);
    }
}
