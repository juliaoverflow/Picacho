//! Unobtrusive signatures (draft-ietf-mailmaint-unobtrusive-signatures):
//! signed mail that apps knowing nothing of it show as ordinary mail. The
//! message is a multipart/mixed of one part, and that part's first header
//! fields, `Sig`, hold OpenPGP or CMS signatures over the rest of it.
//!
//! A signature that doesn't check out is the same as none (§6.5, §8):
//! nothing is said of it, as whoever changed the message could have taken
//! it out. So what's found here is only used where one does.
//!
//! Picacho reads these; it doesn't write them.
use mailparse::MailHeaderMap as _;

/// The most `Sig` fields read; each may cost a check per key.
const MAX_FIELDS: usize = 16;

/// A message with unobtrusive signatures, none checked yet.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Unobtrusive {
    /// What they are over, as it's hashed (§5.5): the message's part
    /// without its `Sig` fields.
    pub(crate) signed: Vec<u8>,
    /// `t=p`: detached OpenPGP signatures, binary.
    pub(crate) openpgp: Vec<Vec<u8>>,
    /// `t=c`: detached CMS SignedData, DER.
    pub(crate) cms: Vec<Vec<u8>>,
}

/// The unobtrusive signatures of the message `raw` (§6.1). Only its own:
/// one inside another part, or after another field, is never looked at
/// (§6.7).
pub(crate) fn find(raw: &[u8]) -> Option<Unobtrusive> {
    if raw.len() > crate::manage::crypto::MAX_MESSAGE {
        return None;
    }
    let (headers, body) = mailparse::parse_headers(raw).ok()?;
    let kind = mailparse::parse_content_type(&headers.get_first_value("Content-Type")?);
    if !kind.mimetype.eq_ignore_ascii_case("multipart/mixed") {
        return None;
    }
    let boundary = kind.params.get("boundary").filter(|b| !b.is_empty())?;
    let (_, first, closes) = delimiter(raw, body, boundary)?;
    if closes {
        return None;
    }
    let mut out = Unobtrusive::default();
    let mut at = first;
    for _ in 0..MAX_FIELDS {
        let Some(end) = sig_field(raw, at) else {
            break;
        };
        match parameters(&raw[at + 4..end]) {
            Some((b'p', signature)) => out.openpgp.push(signature),
            Some((b'c', signature)) => out.cms.push(signature),
            _ => {}
        }
        at = end;
    }
    if out.openpgp.is_empty() && out.cms.is_empty() {
        return None;
    }
    // Its one part: the next delimiter is the closing one.
    let (end, _, true) = delimiter(raw, at, boundary)? else {
        return None;
    };
    out.signed = canonical(&raw[at..end]);
    let (inner, _) = mailparse::parse_headers(&out.signed).ok()?;
    let kind = mailparse::parse_content_type(&inner.get_first_value("Content-Type")?);
    let protected = kind
        .params
        .get("hp")
        .is_some_and(|hp| hp.eq_ignore_ascii_case("clear"));
    let same = crate::manage::openpgp::same_address(
        only_from(&headers).as_deref(),
        only_from(&inner).as_deref(),
    );
    (protected && same).then_some(out)
}

/// The address of the one From field in `headers`.
fn only_from(headers: &[mailparse::MailHeader<'_>]) -> Option<String> {
    let all = headers.get_all_values("From");
    let [from] = all.as_slice() else {
        return None;
    };
    Some(crate::sync::mime::receipt_address(from))
}

/// The next line that is `boundary`'s delimiter, from `from` (the start of
/// a line): where the part before it ends (without the line end that
/// belongs to the delimiter), where the next line starts, and whether it is
/// the closing one.
fn delimiter(raw: &[u8], from: usize, boundary: &str) -> Option<(usize, usize, bool)> {
    let wanted = format!("--{boundary}");
    let mut at = from;
    while at < raw.len() {
        let found = at + memchr::memmem::find(&raw[at..], wanted.as_bytes())?;
        let after = found + wanted.len();
        at = found + 1;
        if found != from && raw[found - 1] != b'\n' {
            continue;
        }
        let line_end = memchr::memchr(b'\n', &raw[after..]).map_or(raw.len(), |i| after + i + 1);
        let rest = raw[after..line_end].trim_ascii_end();
        let closes = rest == b"--";
        if !closes && !rest.is_empty() {
            continue;
        }
        let mut end = found;
        if end > from && raw[end - 1] == b'\n' {
            end -= 1;
            if end > from && raw[end - 1] == b'\r' {
                end -= 1;
            }
        }
        return Some((end, line_end, closes));
    }
    None
}

/// Where the `Sig` field starting at `at` ends, with its folded lines;
/// `None` where another field, or none, starts there.
fn sig_field(raw: &[u8], at: usize) -> Option<usize> {
    raw.get(at..at + 4)
        .filter(|name| name.eq_ignore_ascii_case(b"sig:"))?;
    let mut end = at;
    loop {
        end += memchr::memchr(b'\n', &raw[end..])? + 1;
        if !matches!(raw.get(end), Some(b' ' | b'\t')) {
            return Some(end);
        }
    }
}

/// A `Sig` field's `t` and its `b`, decoded (§4.2).
fn parameters(value: &[u8]) -> Option<(u8, Vec<u8>)> {
    use base64::Engine as _;
    let (mut kind, mut data) = (None, None);
    for parameter in value.split(|b| *b == b';') {
        let mut parts = parameter.splitn(2, |b| *b == b'=');
        let name = parts.next()?.trim_ascii();
        let Some(value) = parts.next() else {
            continue;
        };
        let value: Vec<u8> = value
            .iter()
            .copied()
            .filter(|b| !b.is_ascii_whitespace())
            .collect();
        if name.eq_ignore_ascii_case(b"t") {
            kind = Some(value);
        } else if name.eq_ignore_ascii_case(b"b") {
            data = Some(value);
        }
    }
    let [kind] = kind?[..] else {
        return None;
    };
    let data = base64::engine::general_purpose::STANDARD
        .decode(data?)
        .ok()?;
    Some((kind, data))
}

/// `part` as it is signed (§5.5): each line ended by CRLF, and one line end
/// after the last line that has anything on it.
fn canonical(part: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(part.len() + part.len() / 32 + 2);
    for &b in part {
        if b == b'\n' && out.last() != Some(&b'\r') {
            out.push(b'\r');
        }
        out.push(b);
    }
    while out.ends_with(b"\r\n") {
        out.truncate(out.len() - 2);
    }
    out.extend_from_slice(b"\r\n");
    out
}

#[cfg(test)]
#[path = "unobtrusive_tests.rs"]
mod tests;
