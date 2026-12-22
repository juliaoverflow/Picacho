//! Reports of DKIM signatures that failed (RFC 6651): a signer asks for
//! them with `r=y` in its signatures, and says where they go in a TXT
//! record at `_report._domainkey.<domain>`. Receiving servers send them, as
//! feedback reports (`arf`); Picacho only reads both ends: whether the
//! signature a report is about asked for it, and what a domain's record
//! says, for its owner's health check.
use crate::sync::auth;

/// The most tags read of a signature or record.
const MAX_TAGS: usize = 32;
/// The most signatures of one message looked at.
const MAX_SIGNATURES: usize = 8;

/// What a domain's reporting record asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Reporting {
    /// Reports go to `address`, for `percent` of the failures.
    To { address: String, percent: u8 },
    /// No `ra=`: no reports are sent (§3.2).
    NoAddress,
    /// Unreadable, or one of several: no reports are sent (§3.3).
    Unusable,
}

/// The record itself and what it asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Record {
    pub(crate) text: String,
    pub(crate) reporting: Reporting,
}

/// A tag-value list (RFC 6376 §3.2), its names as written: case matters.
/// `None` where a tag is malformed or repeated.
fn tags(text: &str) -> Option<Vec<(&str, &str)>> {
    let mut out: Vec<(&str, &str)> = Vec::new();
    let mut specs: Vec<&str> = text.split(';').take(MAX_TAGS + 1).collect();
    if specs.last().is_some_and(|last| last.trim().is_empty()) {
        specs.pop();
    }
    for spec in specs {
        let (name, value) = spec.split_once('=')?;
        let name = name.trim();
        if name.is_empty() || out.iter().any(|(n, _)| *n == name) {
            return None;
        }
        out.push((name, value.trim()));
    }
    Some(out)
}

/// dkim-quoted-printable (RFC 6376 §2.11): `=XX`, white space ignored.
fn unquote(text: &str) -> Option<String> {
    let text: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    let mut parts = text.split('=');
    let mut out = parts.next()?.as_bytes().to_vec();
    for part in parts {
        let hex = part
            .get(..2)
            .filter(|h| h.bytes().all(|b| b.is_ascii_hexdigit()))?;
        out.push(u8::from_str_radix(hex, 16).ok()?);
        out.extend_from_slice(&part.as_bytes()[2..]);
    }
    String::from_utf8(out).ok()
}

/// What `domain`'s record `text` asks for (§3.2).
fn parse(text: &str, domain: &str) -> Reporting {
    let Some(tags) = tags(text) else {
        return Reporting::Unusable;
    };
    let tag = |name: &str| tags.iter().find(|(n, _)| *n == name).map(|(_, v)| *v);
    // Without an address the other tags don't count.
    let Some(local) = tag("ra") else {
        return Reporting::NoAddress;
    };
    let percent = match tag("rp") {
        None => Some(100),
        Some(p) => (p.len() <= 3 && p.bytes().all(|b| b.is_ascii_digit()))
            .then(|| p.parse::<u8>().ok())
            .flatten()
            .filter(|p| *p <= 100),
    };
    // The local part alone: reports can't be sent to another domain.
    let local = unquote(local)
        .filter(|l| !l.is_empty() && !l.contains('@') && !l.contains(char::is_control));
    match (local, percent) {
        (Some(local), Some(percent)) => Reporting::To {
            address: crate::sync::health::clip(&format!("{local}@{domain}"), 320),
            percent,
        },
        _ => Reporting::Unusable,
    }
}

/// `domain`'s record among the TXT records at its reporting name.
fn record(txt: &[String], domain: &str) -> Option<Record> {
    let text = crate::sync::health::clip(txt.first()?, 600);
    Some(Record {
        reporting: if txt.len() > 1 {
            Reporting::Unusable
        } else {
            parse(&txt[0], domain)
        },
        text,
    })
}

/// The reporting record `domain` publishes; `None` where it has none, as
/// most don't.
pub(crate) fn lookup(domain: &str) -> anyhow::Result<Option<Record>> {
    let txt = auth::txt_many(&[format!("_report._domainkey.{domain}")])
        .pop()
        .unwrap_or_else(|| Ok(Vec::new()))?;
    Ok(record(&txt, domain))
}

/// Whether one of `signatures` (`DKIM-Signature` values) asked for reports
/// (§3.1: `r=y`): the one by `domain` under `selector`, where given.
pub(crate) fn requested<'a>(
    signatures: impl Iterator<Item = &'a str>,
    domain: &str,
    selector: &str,
) -> bool {
    let same = |tag: Option<&str>, wanted: &str| {
        wanted.trim().is_empty()
            || tag.is_some_and(|t| auth::a_labels(t) == auth::a_labels(wanted.trim()))
    };
    signatures.take(MAX_SIGNATURES).any(|signature| {
        let Some(tags) = tags(signature) else {
            return false;
        };
        let tag = |name: &str| tags.iter().find(|(n, _)| *n == name).map(|(_, v)| *v);
        tag("r") == Some("y") && same(tag("d"), domain) && same(tag("s"), selector)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// RFC 6651 B.2's record, and the defaults.
    #[test]
    fn records_say_where_reports_go() {
        let to = |address: &str, percent| Reporting::To {
            address: address.into(),
            percent,
        };
        let read = |text: &str| parse(text, "example.com");
        assert_eq!(
            read("ra=dkim-errors; rp=100; rr=v:x"),
            to("dkim-errors@example.com", 100)
        );
        assert_eq!(
            read("ra=dkim=2Derrors ; rp=5; new=1;"),
            to("dkim-errors@example.com", 5)
        );
        // Without an address the rest doesn't count.
        assert_eq!(read("rp=50; rr=all"), Reporting::NoAddress);
        for bad in [
            "ra=a; rp=101",
            "ra=a; rp=x",
            "ra=a; ra=b",
            "ra=",
            "ra=a=4",
            "ra=a@evil.example",
            // `=40` is an @: another domain can't be named that way either.
            "ra=a=40evil.example",
            "nonsense",
        ] {
            assert_eq!(read(bad), Reporting::Unusable, "{bad}");
        }
    }

    #[test]
    fn several_records_are_as_none() {
        assert_eq!(record(&[], "example.com"), None);
        let two = ["ra=a".to_owned(), "ra=b".to_owned()];
        assert_eq!(
            record(&two, "example.com").unwrap().reporting,
            Reporting::Unusable
        );
        assert!(matches!(
            record(&two[..1], "example.com").unwrap().reporting,
            Reporting::To { .. }
        ));
    }

    /// RFC 6651 B.1's signature; only the failed one counts.
    #[test]
    fn signatures_ask_for_reports() {
        let asks = "v=1; a=rsa-sha256; c=simple/simple; d=example.com; s=jan2012; r=y; h=from:to; bh=YJ=; b=jH F3";
        let other = "v=1; d=other.example; s=s1; b=x";
        let any = |d: &str, s: &str| requested([other, asks].into_iter(), d, s);
        assert!(any("Example.com", "jan2012"));
        assert!(any("", ""));
        assert!(!any("other.example", "s1"));
        assert!(!any("example.com", "feb2012"));
        assert!(!requested(["d=example.com; r=Y"].into_iter(), "", ""));
        // RFC 8616: a name in either form.
        assert!(requested(
            ["d=bücher.example; s=s1; r=y"].into_iter(),
            "xn--bcher-kva.example",
            "s1"
        ));
    }
}
