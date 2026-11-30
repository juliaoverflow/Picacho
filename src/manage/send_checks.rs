//! Send-time guardrails beyond the empty subject and the forgotten
//! attachment: recipients outside the sender's organization, and replies
//! going to many people (an accidental Reply All).
//!
//! Everything here is pure: the composer gathers the draft's fields and
//! asks, and says what is found in the dialog it shows before sending.
use std::collections::HashSet;

/// The most organization domains kept: more is a paste gone wrong.
pub const MAX_DOMAINS: usize = 100;
/// How many external addresses the warning names before "and N more".
pub const NAMED: usize = 5;
/// The longest domain name (RFC 1035 §2.3.4).
const MAX_DOMAIN_LEN: usize = 253;
/// The longest label of one (RFC 1035 §2.3.4).
const MAX_LABEL_LEN: usize = 63;

/// `raw` as a domain to compare addresses' with: lowercase ASCII (IDNA,
/// so `bücher.example` and `xn--bcher-kva.example` are one), without a
/// leading `@`, `*.` or `.`, or a trailing dot. An address gives its
/// domain. `None` when it isn't a domain name with at least two labels.
pub fn normalize_domain(raw: &str) -> Option<String> {
    let raw = raw.trim();
    let raw = raw.rsplit_once('@').map_or(raw, |(_, d)| d);
    let raw = raw.trim_start_matches("*.").trim_matches('.');
    if raw.is_empty() || raw.len() > MAX_DOMAIN_LEN * 4 {
        return None;
    }
    let ascii = idna::domain_to_ascii(raw).ok()?.to_ascii_lowercase();
    // A dot at least: a lone word ("not", "a") is a typing slip here,
    // not an organization.
    let valid = ascii.contains('.')
        && ascii.len() <= MAX_DOMAIN_LEN
        && ascii.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= MAX_LABEL_LEN
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        });
    valid.then_some(ascii)
}

/// The domains in `text` (separated by commas, semicolons, spaces or
/// lines), normalized, each once, in order, at most `MAX_DOMAINS`. What
/// isn't a domain is left out.
pub fn parse_domains(text: &str) -> Vec<String> {
    let mut seen = HashSet::new();
    text.split(|c: char| c == ',' || c == ';' || c.is_whitespace())
        .filter_map(normalize_domain)
        .filter(|d| seen.insert(d.clone()))
        .take(MAX_DOMAINS)
        .collect()
}

/// The domains inside the organization, for mail from `from`: those set
/// in Settings, or else `from`'s own, unless that is a public mail
/// service (Gmail, iCloud…), where everyone else there is a stranger.
pub fn internal_domains(from: &str, configured: &[String]) -> Vec<String> {
    if !configured.is_empty() {
        let mut seen = HashSet::new();
        return configured
            .iter()
            .filter_map(|d| normalize_domain(d))
            .filter(|d| seen.insert(d.clone()))
            .take(MAX_DOMAINS)
            .collect();
    }
    match address_domain(from) {
        Some(d) if !crate::manage::receipts::FREE_MAIL.contains(&d.as_str()) => vec![d],
        _ => vec![],
    }
}

/// The normalized domain of an address.
fn address_domain(address: &str) -> Option<String> {
    let (_, domain) = address.trim().rsplit_once('@')?;
    normalize_domain(domain)
}

/// Whether `domain` is one of `internal`, or a subdomain of one
/// (`eu.example.com` is in `example.com`).
fn is_internal(domain: &str, internal: &[String]) -> bool {
    internal.iter().any(|d| {
        domain == d
            || domain
                .strip_suffix(d.as_str())
                .is_some_and(|rest| rest.ends_with('.'))
    })
}

/// The addresses `lists` (To, Cc, Bcc fields) send to, lowercase, each
/// once in the order written, leaving out `own` (the sender's addresses:
/// a copy to oneself isn't another person). A field that doesn't parse
/// adds nothing; sending checks those before this.
pub fn distinct_recipients(lists: &[&str], own: &[&str]) -> Vec<String> {
    let own: HashSet<String> = own
        .iter()
        .map(|a| a.trim().to_lowercase())
        .filter(|a| !a.is_empty())
        .collect();
    let mut seen = HashSet::new();
    lists
        .iter()
        .filter_map(|list| crate::sync::smtp::recipients(list).ok())
        .flatten()
        .map(|(_, address)| address.trim().to_lowercase())
        .filter(|a| !a.is_empty() && !own.contains(a))
        .filter(|a| seen.insert(a.clone()))
        .collect()
}

/// Those of `recipients` outside `internal`; none when there is no
/// organization to be outside of (`internal` empty).
pub fn external(recipients: &[String], internal: &[String]) -> Vec<String> {
    if internal.is_empty() {
        return vec![];
    }
    recipients
        .iter()
        .filter(|a| address_domain(a).is_none_or(|d| !is_internal(&d, internal)))
        .cloned()
        .collect()
}

/// Up to `NAMED` of `addresses`, and how many more there are.
pub fn named(addresses: &[String]) -> (String, usize) {
    let shown = addresses.len().min(NAMED);
    (addresses[..shown].join(", "), addresses.len() - shown)
}

/// Whether a reply going to `count` people (other than the sender) should
/// be confirmed, `threshold` being Settings' (0 never asks).
pub fn large_reply(count: usize, threshold: u32) -> bool {
    threshold > 0 && count >= threshold as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn domains_are_normalized_and_bounded() {
        assert_eq!(
            normalize_domain(" Example.COM. ").as_deref(),
            Some("example.com")
        );
        assert_eq!(
            normalize_domain("@example.com").as_deref(),
            Some("example.com")
        );
        assert_eq!(
            normalize_domain("*.example.com").as_deref(),
            Some("example.com")
        );
        assert_eq!(
            normalize_domain("ana@Example.com").as_deref(),
            Some("example.com")
        );
        assert_eq!(
            normalize_domain("bücher.example").as_deref(),
            Some("xn--bcher-kva.example")
        );
        assert_eq!(normalize_domain(""), None);
        assert_eq!(normalize_domain("exa mple.com"), None);
        assert_eq!(normalize_domain("a..b"), None);
        assert_eq!(normalize_domain("-bad.com"), None);
        assert_eq!(normalize_domain("under_score.com"), None);
        assert_eq!(normalize_domain("localhost"), None);
        assert_eq!(normalize_domain(&"a".repeat(64)), None);
        assert_eq!(normalize_domain(&"a.".repeat(200)), None);
        assert_eq!(normalize_domain(&"x".repeat(10_000)), None);

        assert_eq!(
            parse_domains("example.com, Example.com;eu.example.org\n\nnot a domain!, x.io"),
            strings(&["example.com", "eu.example.org", "x.io"])
        );
        let many: String = (0..500).map(|i| format!("d{i}.com ")).collect();
        assert_eq!(parse_domains(&many).len(), MAX_DOMAINS);
    }

    #[test]
    fn the_organization_is_the_settings_or_the_senders_domain() {
        assert_eq!(
            internal_domains("me@work.example", &[]),
            strings(&["work.example"])
        );
        // Everyone at Gmail isn't a colleague.
        assert!(internal_domains("me@gmail.com", &[]).is_empty());
        assert!(internal_domains("", &[]).is_empty());
        assert_eq!(
            internal_domains("me@gmail.com", &strings(&["Corp.example", "corp.example"])),
            strings(&["corp.example"])
        );
    }

    #[test]
    fn recipients_are_counted_once_without_the_sender() {
        let r = distinct_recipients(
            &[
                "Ana <ana@corp.example>, bo@corp.example",
                "ANA@corp.example, Me <me@corp.example>",
                "team: x@other.example, y@other.example;",
            ],
            &["Me@corp.example"],
        );
        assert_eq!(
            r,
            strings(&[
                "ana@corp.example",
                "bo@corp.example",
                "x@other.example",
                "y@other.example"
            ])
        );
        assert!(distinct_recipients(&["", "  "], &[]).is_empty());
    }

    #[test]
    fn external_recipients_are_outside_every_internal_domain() {
        let internal = strings(&["corp.example"]);
        let r = strings(&[
            "ana@corp.example",
            "bo@eu.corp.example",
            "eve@evilcorp.example",
            "x@corp.example.attacker.test",
            "y@partner.test",
        ]);
        assert_eq!(
            external(&r, &internal),
            strings(&[
                "eve@evilcorp.example",
                "x@corp.example.attacker.test",
                "y@partner.test"
            ])
        );
        // No organization: nobody is external.
        assert!(external(&r, &[]).is_empty());
        // Internationalized domains match either way they're written.
        let idn = strings(&["xn--bcher-kva.example"]);
        assert!(external(&strings(&["k@bücher.example"]), &idn).is_empty());
    }

    #[test]
    fn warnings_name_a_few_and_count_the_rest() {
        let few = strings(&["a@x.test", "b@x.test"]);
        assert_eq!(named(&few), ("a@x.test, b@x.test".into(), 0));
        let many: Vec<String> = (0..8).map(|i| format!("p{i}@x.test")).collect();
        let (shown, more) = named(&many);
        assert_eq!(shown.split(", ").count(), NAMED);
        assert_eq!(more, 3);
    }

    #[test]
    fn large_replies_ask_from_the_threshold_on() {
        assert!(!large_reply(9, 10));
        assert!(large_reply(10, 10));
        assert!(!large_reply(1000, 0));
    }
}
