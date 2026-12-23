//! Which certificate authorities a domain lets issue S/MIME certificates
//! for its addresses: CAA records (RFC 8659) with the `issuemail` property
//! (RFC 9495). For the domain's own owner to check (Domain health):
//! authorities read them before issuing, and a certificate isn't judged by
//! them once it's made (RFC 8659 §1).
use super::auth;

/// The longest issuer shown.
const MOST_SHOWN: usize = 100;

/// Who may certify a domain's addresses.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct MailIssuers {
    /// The authorities named; none may where it's empty.
    pub(crate) issuers: Vec<String>,
    /// The name whose records say so: the domain's, or one above it.
    pub(crate) at: String,
}

/// Who `domain` lets certify its addresses; `None` where it doesn't say, so
/// any authority may.
pub(crate) fn mail_issuers(domain: &str) -> anyhow::Result<Option<MailIssuers>> {
    for name in climb(&auth::a_labels(domain)) {
        let records = auth::caa(name)?;
        // §3 of RFC 8659: the first name with any CAA records is the one
        // that counts, whatever they're about.
        if !records.is_empty() {
            return Ok(of(&records).map(|issuers| MailIssuers {
                issuers,
                at: name.to_owned(),
            }));
        }
    }
    Ok(None)
}

/// `domain` and each name above it, but the root.
fn climb(domain: &str) -> impl Iterator<Item = &str> {
    std::iter::successors(Some(domain.trim_matches('.')), |name| {
        name.split_once('.').map(|(_, above)| above)
    })
    .filter(|name| !name.is_empty())
}

/// The authorities `records` (tag and value) name for mail, each once;
/// `None` without an `issuemail`.
fn of(records: &[(String, String)]) -> Option<Vec<String>> {
    let mut said = false;
    let mut issuers = Vec::new();
    for (_, value) in records
        .iter()
        .filter(|(tag, _)| tag.eq_ignore_ascii_case("issuemail"))
    {
        said = true;
        // One that can't be read counts as naming nobody (§4).
        if let Some(name) = issuer(value)
            && !issuers.contains(&name)
        {
            issuers.push(name);
        }
    }
    said.then_some(issuers)
}

/// The issuer-domain-name of an `issuemail` value (§3), `None` where it has
/// none or doesn't follow the syntax.
fn issuer(value: &str) -> Option<String> {
    const SPACE: [char; 2] = [' ', '\t'];
    let label = |l: &str| {
        !l.is_empty()
            && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
            && !l.starts_with('-')
            && !l.ends_with('-')
    };
    let (name, parameters) = value.split_once(';').unwrap_or((value, ""));
    let name = name.trim_matches(SPACE);
    let parameters = parameters.trim_matches(SPACE);
    let sound = parameters.is_empty()
        || parameters.split(';').all(|p| {
            p.split_once('=').is_some_and(|(tag, value)| {
                label(tag.trim_matches(SPACE))
                    && value
                        .trim_matches(SPACE)
                        .bytes()
                        .all(|b| b.is_ascii_graphic())
            })
        });
    (sound && name.len() <= MOST_SHOWN && name.split('.').all(label))
        .then(|| name.to_ascii_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn records(all: &[(&str, &str)]) -> Vec<(String, String)> {
        all.iter()
            .map(|(t, v)| ((*t).to_owned(), (*v).to_owned()))
            .collect()
    }

    /// §5's examples.
    #[test]
    fn issuemail_says_who_may_certify_addresses() {
        let said = |all: &[(&str, &str)]| of(&records(all));
        assert_eq!(said(&[("issue", "authority.example")]), None);
        assert_eq!(said(&[("issuemail", ";")]), Some(vec![]));
        assert_eq!(
            said(&[("issuemail", "authority.example; account=123456")]),
            Some(vec!["authority.example".into()])
        );
        assert_eq!(
            said(&[("issuemail", ";"), ("ISSUEMAIL", " Authority.example ")]),
            Some(vec!["authority.example".into()])
        );
        for malformed in [
            "%%%%%",
            "a..example",
            "-a.example",
            "a.example; x",
            "a b.example",
        ] {
            assert_eq!(
                said(&[("issuemail", malformed)]),
                Some(vec![]),
                "{malformed}"
            );
        }
    }

    #[test]
    fn names_are_climbed_to_the_top() {
        assert_eq!(
            climb("mail.client.example.").collect::<Vec<_>>(),
            ["mail.client.example", "client.example", "example"]
        );
    }
}
