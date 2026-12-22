//! Where a sender asks for complaints about its mail (CFBL-Address, RFC
//! 9477): read from a message, and believed only where DKIM signatures that
//! verified vouch for it as §3.1 asks. Anyone can write the field, and a
//! forged one would send complaints, and who made them, to a stranger.
//!
//! Sending them is `manage::abuse_reports`', written by `arf::compose`.
use super::auth::a_labels;
use mailparse::MailHeader;

const ADDRESS: &str = "CFBL-Address";
const FEEDBACK_ID: &str = "CFBL-Feedback-ID";
const MESSAGE_ID: &str = "Message-ID";

/// The most addresses one message gets reports sent to. §3.2 sets no limit;
/// this keeps a message from having mail sent to a list of its choosing.
pub(crate) const MAX_ADDRESSES: usize = 4;
/// The longest address (RFC 5321 §4.5.3.1.3's path, without its brackets).
const MAX_ADDRESS: usize = 254;
/// The most of the identifying fields sent back (`identifiers`).
const MAX_IDENTIFIERS: usize = 8 * 1024;

/// A DKIM signature that verified: who signed, and what.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DkimSignature {
    /// `d=`, in A-labels.
    pub domain: String,
    /// `h=`: the names of the fields signed, each as often as listed.
    pub headers: Vec<String>,
    /// Signed with a body length (`l=`): what follows is anyone's.
    pub partial: bool,
}

/// An address complaints go to, vouched for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FeedbackAddress {
    pub address: String,
    /// Its domain, in A-labels.
    pub domain: String,
    /// It asks for XARF (`report=xarf`, §3.5.1) rather than ARF.
    pub xarf: bool,
}

/// What a message says of complaints about it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Feedback {
    pub addresses: Vec<FeedbackAddress>,
    /// The From domain, in A-labels; a signature vouches for it too.
    pub from_domain: String,
    /// The message's Message-ID and CFBL-Feedback-ID fields as they came:
    /// what a report must hold (§3.5), and all it needs to.
    pub identifiers: Vec<u8>,
}

impl DkimSignature {
    /// How many of a message's `name` fields it covers: from the last one
    /// up, one for each time `h=` lists the name (RFC 6376 §5.4.2).
    fn covers(&self, name: &str) -> usize {
        self.headers
            .iter()
            .filter(|h| h.trim().eq_ignore_ascii_case(name))
            .count()
    }
    /// §3.1.2: whether it is `domain`'s own or a parent's, of the same
    /// organization (not a public suffix's).
    fn matches(&self, domain: &str) -> bool {
        (self.domain == domain || is_child(domain, &self.domain))
            && psl::domain_str(&self.domain).is_some()
    }
}

fn is_child(domain: &str, parent: &str) -> bool {
    domain
        .strip_suffix(parent)
        .is_some_and(|rest| rest.len() > 1 && rest.ends_with('.'))
}

/// `value` without its comments (RFC 5322 §3.2.2).
fn without_comments(value: &str) -> String {
    let mut out = String::new();
    let (mut depth, mut escaped) = (0usize, false);
    for c in value.chars() {
        match c {
            _ if escaped => escaped = false,
            '\\' if depth > 0 => escaped = true,
            '(' => depth += 1,
            ')' if depth > 0 => depth -= 1,
            _ if depth > 0 => {}
            _ => out.push(c),
        }
    }
    out
}

/// One CFBL-Address field's value (§5.1). Quoted local parts, which no
/// report address needs, aren't taken.
fn address(value: &str) -> Option<FeedbackAddress> {
    let value = without_comments(value);
    let (address, format) = match value.split_once(';') {
        Some((address, format)) => (address, format.trim()),
        None => (value.as_str(), ""),
    };
    let address = address.trim();
    let sound = address.len() <= MAX_ADDRESS
        && !address
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || "<>\",:;\\[]".contains(c));
    let (local, domain) = address.rsplit_once('@').filter(|_| sound)?;
    let domain = a_labels(domain);
    if local.is_empty()
        || local.contains('@')
        || !super::mta_sts::is_domain(&domain)
        || psl::domain_str(&domain).is_none()
    {
        return None;
    }
    Some(FeedbackAddress {
        address: address.to_owned(),
        domain,
        // §3.4: ARF is always taken, whatever else is asked for.
        xarf: format == "report=xarf",
    })
}

/// §3.1: whether `signatures` let a report on a message from `from` go to
/// `to`; `covers` says whether one covers the CFBL fields (§3.1.4).
fn vouched(
    from: &str,
    to: &str,
    signatures: &[&DkimSignature],
    covers: impl Fn(&DkimSignature) -> bool,
) -> bool {
    // §3.1.1, §3.1.2: the From domain's own address, or one under it.
    if to == from || is_child(to, from) {
        return signatures.iter().any(|s| s.matches(from) && covers(s));
    }
    // §3.1.3: someone else's. They signed the fields, and so did the From
    // domain in a signature of its own; or that one was there before the
    // fields were, and lists neither.
    signatures.iter().enumerate().any(|(i, third)| {
        third.matches(to)
            && covers(third)
            && signatures.iter().enumerate().any(|(j, own)| {
                i != j
                    && own.matches(from)
                    && (covers(own) || own.covers(ADDRESS) + own.covers(FEEDBACK_ID) == 0)
            })
    })
}

fn named<'a>(headers: &'a [MailHeader<'a>], name: &str) -> Vec<&'a MailHeader<'a>> {
    headers
        .iter()
        .filter(|h| h.get_key_ref().eq_ignore_ascii_case(name))
        .collect()
}

/// The fields a report must name the message by, one after another with
/// CRLF line ends.
fn identifiers(headers: &[MailHeader]) -> Vec<u8> {
    let mut out = Vec::new();
    for name in [MESSAGE_ID, FEEDBACK_ID] {
        for header in named(headers, name) {
            out.extend_from_slice(name.as_bytes());
            out.extend_from_slice(b": ");
            let value = String::from_utf8_lossy(header.get_value_raw()).replace('\r', "");
            let lines: Vec<&str> = value.split('\n').filter(|l| !l.trim().is_empty()).collect();
            out.extend_from_slice(lines.join("\r\n").trim_start().as_bytes());
            out.extend_from_slice(b"\r\n");
        }
    }
    out
}

/// Where complaints about `raw` go, by the `signatures` on it that
/// verified. `None` where it asks for none, or nobody vouches for where.
pub(crate) fn read(raw: &[u8], signatures: &[DkimSignature]) -> Option<Feedback> {
    let (headers, _) = mailparse::parse_headers(super::arf::compose::header_block(raw)).ok()?;
    let fields = named(&headers, ADDRESS);
    if fields.is_empty() {
        return None;
    }
    // One From with one address: with two, the one signed and the one shown
    // could differ.
    let [from] = named(&headers, "From")[..] else {
        return None;
    };
    let from = mailparse::addrparse_header(from)
        .ok()?
        .extract_single_info()?;
    let from_domain = a_labels(from.addr.rsplit_once('@')?.1);
    // A signature over the start of the text alone vouches for less than
    // what is complained about.
    let signatures: Vec<&DkimSignature> = signatures.iter().filter(|s| !s.partial).collect();
    let ids = named(&headers, FEEDBACK_ID).len();
    let mut addresses: Vec<FeedbackAddress> = Vec::new();
    for (i, field) in fields.iter().enumerate() {
        // Signatures count fields from the last one up.
        let from_last = fields.len() - i;
        let Some(found) = address(&field.get_value()) else {
            continue;
        };
        let covers =
            |s: &DkimSignature| s.covers(ADDRESS) >= from_last && s.covers(FEEDBACK_ID) >= ids;
        if vouched(&from_domain, &found.domain, &signatures, covers)
            && !addresses
                .iter()
                .any(|a| a.address.eq_ignore_ascii_case(&found.address))
        {
            addresses.push(found);
        }
    }
    addresses.truncate(MAX_ADDRESSES);
    let identifiers = identifiers(&headers);
    let sound = !identifiers.is_empty()
        && identifiers.len() <= MAX_IDENTIFIERS
        && super::arf::compose::fits(&identifiers);
    (sound && !addresses.is_empty()).then_some(Feedback {
        addresses,
        from_domain,
        identifiers,
    })
}

#[cfg(test)]
#[path = "cfbl_tests.rs"]
mod tests;
