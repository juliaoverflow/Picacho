//! Files packed inside a part (`inside`) taken out of it, for Delete and
//! Detach Attachment (`strip`): what the part becomes without them.
//!
//! - A uuencoded file's block is cut from its text, the rest left as it was.
//! - winmail.dat loses the attributes of the attachments removed, byte for
//!   byte (`tnef::without`): its text, formatting, meeting details and other
//!   files stay in it. It goes whole once nothing in it is of use.
//!
//! The notes saying what was removed go after what's left, in a
//! multipart/mixed in the part's place.
use super::{inside, tnef, uuencode};
use base64::Engine as _;
use mailparse::{ParsedMail, body::Body};

/// What a part becomes without some of its files.
#[derive(Debug, PartialEq)]
pub(super) enum Rest {
    Part(Vec<u8>),
    /// Nothing left in it is of use.
    Nothing,
}

/// `leaf` without its packed files `files`, given by their order in it.
/// `own_text` says whether the message says `text` elsewhere, `root` that
/// the leaf is the whole message, whose other header fields stay with it.
/// `None` where it can't be done.
pub(super) fn without(
    leaf: &ParsedMail<'_>,
    files: &[usize],
    root: bool,
    eol: &str,
    own_text: &dyn Fn(&str) -> bool,
) -> Option<Rest> {
    let before = packed_files(leaf)?;
    if files.iter().any(|&i| i >= before.len()) {
        return None;
    }
    let (body, all_gone) = if tnef::is_tnef(leaf) {
        let bytes = leaf.get_body_raw().ok()?;
        let rest = tnef::without(&bytes, files)?;
        let gone = files.len() == before.len() && !tnef::has_more(&rest, &leaf.ctype, own_text);
        (Encoded::Base64(rest), gone)
    } else {
        let bytes = leaf.get_body_raw().ok()?;
        let rest = uuencode::without(leaf, &bytes, files)?;
        // Written again only where it was encoded.
        let body = match leaf.get_body_encoded() {
            Body::Base64(_) | Body::QuotedPrintable(_) => Encoded::Base64(rest),
            _ => Encoded::AsIs(rest),
        };
        (body, false)
    };
    if all_gone {
        return Some(Rest::Nothing);
    }
    let part = with_body(leaf, &body, root, eol)?;
    // Read back before it replaces anything: the files left are the others,
    // byte for byte.
    let check = mailparse::parse_mail(&part).ok()?;
    let expected: Vec<_> = before
        .into_iter()
        .enumerate()
        .filter(|(i, _)| !files.contains(i))
        .map(|(_, file)| file)
        .collect();
    (packed_files(&check).unwrap_or_default() == expected).then_some(Rest::Part(part))
}

/// The files packed in `leaf`, each with its headers.
fn packed_files(leaf: &ParsedMail<'_>) -> Option<Vec<Vec<u8>>> {
    let opened = inside::open(leaf, false)?;
    let entity = mailparse::parse_mail(&opened.entity).ok()?;
    let files = entity
        .subparts
        .iter()
        .filter(|p| super::strip::is_attachment(p));
    Some(files.map(|p| p.raw_bytes.to_vec()).collect())
}

enum Encoded {
    AsIs(Vec<u8>),
    Base64(Vec<u8>),
}

/// `leaf` with its fields as they were, and another body.
fn with_body(leaf: &ParsedMail<'_>, body: &Encoded, root: bool, eol: &str) -> Option<Vec<u8>> {
    let encoded = matches!(body, Encoded::Base64(_));
    let mut out = fields(leaf, &|name| {
        (!root || name.starts_with("content-")) && !(encoded && name == "content-transfer-encoding")
    })?;
    if !out.is_empty() && !out.ends_with(b"\n") {
        out.extend_from_slice(eol.as_bytes());
    }
    match body {
        Encoded::AsIs(bytes) => {
            out.extend_from_slice(eol.as_bytes());
            out.extend_from_slice(bytes);
        }
        Encoded::Base64(bytes) => {
            out.extend_from_slice(
                format!("Content-Transfer-Encoding: base64{eol}{eol}").as_bytes(),
            );
            let text = base64::engine::general_purpose::STANDARD.encode(bytes);
            for (i, line) in text.as_bytes().chunks(76).enumerate() {
                if i > 0 {
                    out.extend_from_slice(eol.as_bytes());
                }
                out.extend_from_slice(line);
            }
        }
    }
    Some(out)
}

/// `leaf`'s body as it's written.
pub(super) fn written<'a>(leaf: &'a ParsedMail<'a>) -> &'a [u8] {
    match leaf.get_body_encoded() {
        Body::Base64(b) | Body::QuotedPrintable(b) => b.get_raw(),
        Body::SevenBit(b) | Body::EightBit(b) => b.get_raw(),
        Body::Binary(b) => b.get_raw(),
    }
}

/// The header fields of `leaf` whose names (lowercase) `keep` takes, as
/// they were written.
pub(super) fn fields(leaf: &ParsedMail<'_>, keep: &dyn Fn(&str) -> bool) -> Option<Vec<u8>> {
    let end = leaf.raw_bytes.len().checked_sub(written(leaf).len())?;
    let mut out = Vec::new();
    let mut keeping = false;
    for line in leaf.raw_bytes[..end].split_inclusive(|&b| b == b'\n') {
        if line.trim_ascii().is_empty() {
            continue;
        }
        if !line.starts_with(b" ") && !line.starts_with(b"\t") {
            let name = line.split(|&b| b == b':').next().unwrap_or_default();
            let name = String::from_utf8_lossy(name.trim_ascii()).to_ascii_lowercase();
            keeping = keep(&name);
        }
        if keeping {
            out.extend_from_slice(line);
        }
    }
    Some(out)
}

/// Boundaries for parts made for a message: none of its own starts one, as
/// that would end the part around it (RFC 2046 §5.1.1).
pub(super) struct Boundaries(Vec<String>);
impl Boundaries {
    pub(super) fn of(message: &ParsedMail<'_>) -> Self {
        fn collect(part: &ParsedMail<'_>, out: &mut Vec<String>) {
            out.extend(part.ctype.params.get("boundary").cloned());
            for inner in &part.subparts {
                collect(inner, out);
            }
        }
        let mut taken = Vec::new();
        collect(message, &mut taken);
        taken.retain(|b| b.len() <= 32);
        Self(taken)
    }
    fn next(&self) -> String {
        let new = || uuid::Uuid::new_v4().simple().to_string();
        std::iter::repeat_with(new)
            .take(1_000)
            .find(|b| !self.0.iter().any(|taken| b.starts_with(taken.as_str())))
            .unwrap_or_else(new)
    }
}

/// `parts` in a multipart/mixed, or the one there is.
pub(super) fn mixed(mut parts: Vec<Vec<u8>>, eol: &str, boundaries: &Boundaries) -> Vec<u8> {
    if parts.len() == 1 {
        return parts.remove(0);
    }
    let boundary = boundaries.next();
    let mut out =
        format!("Content-Type: multipart/mixed; boundary=\"{boundary}\"{eol}{eol}").into_bytes();
    for part in parts {
        out.extend_from_slice(format!("--{boundary}{eol}").as_bytes());
        out.extend_from_slice(&part);
        out.extend_from_slice(eol.as_bytes());
    }
    out.extend_from_slice(format!("--{boundary}--").as_bytes());
    out
}

/// The text only winmail.dat `leaf` has, as parts of the message's own, for
/// when the part itself is removed.
pub(super) fn own_texts(
    leaf: &ParsedMail<'_>,
    eol: &str,
    own_text: &dyn Fn(&str) -> bool,
    boundaries: &Boundaries,
) -> Vec<Vec<u8>> {
    let Some(bytes) = tnef::is_tnef(leaf)
        .then(|| leaf.get_body_raw().ok())
        .flatten()
    else {
        return Vec::new();
    };
    let texts: Vec<Vec<u8>> = tnef::texts(&bytes, &leaf.ctype)
        .into_iter()
        .filter(|(_, text)| !own_text(text))
        .map(|(kind, text)| {
            let mut out = format!(
                "Content-Type: text/{kind}; charset=utf-8{eol}Content-Transfer-Encoding: base64{eol}{eol}"
            );
            let text = base64::engine::general_purpose::STANDARD.encode(text);
            let lines: Vec<&str> = text
                .as_bytes()
                .chunks(76)
                .map(|l| std::str::from_utf8(l).unwrap_or_default())
                .collect();
            out.push_str(&lines.join(eol));
            out.into_bytes()
        })
        .collect();
    match texts.len() {
        0 | 1 => texts,
        _ => {
            let mixed = mixed(texts, eol, boundaries);
            let text = String::from_utf8_lossy(&mixed);
            vec![
                text.replacen("multipart/mixed", "multipart/alternative", 1)
                    .into_bytes(),
            ]
        }
    }
}

#[cfg(test)]
#[path = "repack_tests.rs"]
mod tests;
