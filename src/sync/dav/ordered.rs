//! WebDAV Ordered Collections (RFC 3648): a home whose members the server
//! keeps in an order people chose. A PROPFIND lists them in it (§8), and
//! ORDERPATCH moves one (§7).
use super::{
    Answered, Changed, Client, DAV, Forbidden, Locked, Moved, NotFound, body_text_within, is,
    parse, property, responses, xml_escape,
};
use anyhow::Result;
use reqwest::StatusCode;

/// The longest `ordering-type` read, in octets: one URI.
const MAX_ORDERING_TYPE: usize = 1024;
/// The longest path segment sent, in octets.
const MAX_SEGMENT: usize = 1024;
/// The most members one ORDERPATCH moves: more calendars than an account
/// has.
const MAX_ORDER_MEMBERS: usize = 1000;
/// The most of an ORDERPATCH's answer read: a line or two a member moved.
const MAX_ORDER_ANSWER: u64 = 1024 * 1024;

/// Where a member goes in its home's order (§6.1), beside another one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place<'a> {
    Before(&'a url::Url),
    After(&'a url::Url),
}

/// What came of asking a server to reorder a home.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reordered {
    Kept,
    /// The home can't be ordered this way, or not by this account; nothing
    /// was changed (§7: all the moves are made, or none).
    Refused,
    /// As `Refused`, for as long as someone else holds a lock on it.
    Locked,
}

/// The ordered collections in a listing asked of `asked` (Depth 1): those
/// with an `ordering-type` other than `DAV:unordered` (§4.1.1), on its
/// origin.
pub(super) fn ordered_collections(doc: &roxmltree::Document, asked: &url::Url) -> Vec<url::Url> {
    responses(doc)
        .filter(|(_, response)| {
            property(*response, "ordering-type")
                .and_then(|p| p.children().find(|c| is(c, "href")))
                .and_then(|h| h.text())
                .map(str::trim)
                .is_some_and(|kind| {
                    !kind.is_empty()
                        && kind.len() <= MAX_ORDERING_TYPE
                        && !kind.eq_ignore_ascii_case("DAV:unordered")
                })
        })
        .filter_map(|(href, _)| asked.join(&href).ok())
        .filter(|url| url.origin() == asked.origin())
        .map(|mut url| {
            // RFC 4918 §5.2: without it, a server may redirect.
            if !url.path().ends_with('/') {
                url.set_path(&format!("{}/", url.path()));
            }
            url
        })
        .collect()
}

/// `member`'s segment in `home`, percent-encoded as its address has it
/// (§7: RFC 2396 §3.3's `segment`); `None` where it isn't directly in it.
pub fn segment_in<'a>(home: &url::Url, member: &'a url::Url) -> Option<&'a str> {
    if member.origin() != home.origin() || member.query().is_some() || member.fragment().is_some() {
        return None;
    }
    let segments = |url: &'a url::Url| -> Vec<&'a str> {
        let path = url.path();
        path.strip_suffix('/').unwrap_or(path).split('/').collect()
    };
    let decoded = |s: &str| percent_encoding::percent_decode_str(s).collect::<Vec<u8>>();
    let mut parents = segments(member);
    let name = parents.pop()?;
    let home_path = home.path().strip_suffix('/').unwrap_or(home.path());
    // Servers write the same path as `a@b` in one href and `a%40b` in another.
    let directly_in = parents
        .iter()
        .map(|s| decoded(s))
        .eq(home_path.split('/').map(decoded));
    // A slash in a name, encoded, is a path of its own to some servers.
    let plain = !decoded(name).iter().any(|b| *b == b'/' || *b < b' ');
    (directly_in && plain && !name.is_empty() && name.len() <= MAX_SEGMENT).then_some(name)
}

/// The ORDERPATCH body making `moves` in turn; `None` where one of them
/// names something that isn't directly in `home`, or there are none or
/// too many.
fn order_body(home: &url::Url, moves: &[(&url::Url, Place)]) -> Option<String> {
    if moves.is_empty() || moves.len() > MAX_ORDER_MEMBERS {
        return None;
    }
    let mut members = String::new();
    for (member, place) in moves {
        let (element, beside) = match place {
            Place::Before(url) => ("before", url),
            Place::After(url) => ("after", url),
        };
        let (segment, beside) = (segment_in(home, member)?, segment_in(home, beside)?);
        if segment == beside {
            return None;
        }
        members.push_str(&format!(
            "<d:order-member><d:segment>{}</d:segment><d:position><d:{element}><d:segment>{}</d:segment></d:{element}></d:position></d:order-member>",
            xml_escape(segment),
            xml_escape(beside)
        ));
    }
    Some(format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?><d:orderpatch xmlns:d=\"{DAV}\">{members}</d:orderpatch>"
    ))
}

/// What a 207 says of the moves: it lists only what failed (§7).
fn answered(text: &str) -> Reordered {
    let Ok(doc) = parse(text) else {
        return Reordered::Refused;
    };
    let mut result = Reordered::Kept;
    for status in doc.descendants().filter(|n| is(n, "status")) {
        let code = status.text().and_then(|s| s.split_whitespace().nth(1));
        match code {
            Some("423") => return Reordered::Locked,
            Some(code) if code.starts_with('2') => {}
            _ => result = Reordered::Refused,
        }
    }
    result
}

/// A failed request as the server's refusal, where it was one: a server
/// out of reach, busy, or wanting another sign-in refused nothing.
fn refusal(e: anyhow::Error) -> Result<Reordered> {
    if e.is::<Locked>() {
        return Ok(Reordered::Locked);
    }
    let refused = e.is::<Forbidden>()
        || e.is::<NotFound>()
        || e.is::<Changed>()
        || e.is::<Moved>()
        || e.downcast_ref::<Answered>().is_some_and(|a| {
            let status = a.status();
            status.is_client_error() && status != StatusCode::REQUEST_TIMEOUT
                || matches!(
                    status,
                    StatusCode::INTERNAL_SERVER_ERROR | StatusCode::NOT_IMPLEMENTED
                )
        });
    if refused {
        Ok(Reordered::Refused)
    } else {
        Err(e)
    }
}

impl Client {
    /// Makes `moves` in turn in the order of `home` (ORDERPATCH, §7),
    /// where its own DAV header says it can be ordered (§10). Its
    /// `ordering-type` is never sent, so stays what it was.
    pub fn reorder(&self, home: &url::Url, moves: &[(&url::Url, Place)]) -> Result<Reordered> {
        let Some(body) = order_body(home, moves) else {
            return Ok(Reordered::Refused);
        };
        match self.compliance(home) {
            Ok(classes) if classes.iter().any(|c| c == "ordered-collections") => {}
            Ok(_) => return Ok(Reordered::Refused),
            Err(e) => return refusal(e),
        }
        let headers = [("Content-Type", "application/xml; charset=utf-8")];
        let response = match self.send("ORDERPATCH", home, &headers, body) {
            Ok(response) => response,
            Err(e) => return refusal(e),
        };
        // Redirected on the same host (303 as a GET): not this home's answer.
        if response.url() != home {
            return Ok(Reordered::Refused);
        }
        if response.status() != StatusCode::MULTI_STATUS {
            return Ok(Reordered::Kept);
        }
        Ok(body_text_within(response, MAX_ORDER_ANSWER)
            .map_or(Reordered::Refused, |text| answered(&text)))
    }
}

#[cfg(test)]
#[path = "ordered_tests.rs"]
mod tests;
