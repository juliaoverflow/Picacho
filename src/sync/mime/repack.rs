//! Files packed inside a part (`inside`) taken out of it, for Delete and
//! Detach Attachment (`strip`): what the part becomes without them.
//!
//! - A uuencoded file's block is cut from its text, the rest left as it was.
//!   A text signed in the clear loses its signature, as what that covers
//!   changed: it becomes what was signed.
//! - winmail.dat loses the attributes of the attachments removed, byte for
//!   byte (`tnef::without`): its text, formatting, meeting details and other
//!   files stay in it. It goes whole once nothing in it is of use.
//! - A part sent in uuencode itself is written in base64, which MIME has.
//!
//! The notes saying what was removed go after what's left, in a
//! multipart/mixed in the part's place. `removal` checks the whole.
use super::removal::{Hash, hash};
use super::{inside, strip, tnef, tnef_items, uuencode};
use anyhow::{Context as _, Result, ensure};
use base64::Engine as _;
use mailparse::{ParsedMail, body::Body};

/// What a part becomes without some of its files.
#[derive(Debug, PartialEq)]
pub(super) struct Rest {
    /// `None`: nothing left in it is of use.
    pub(super) part: Option<Vec<u8>>,
    /// A signature in its text went with them.
    pub(super) unsigned: bool,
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
    if let Some(source) = uuencode::decoded_part(leaf) {
        let part = mailparse::parse_mail(&source).ok()?;
        return cut(&part, files, root, eol, own_text, true);
    }
    cut(leaf, files, root, eol, own_text, false)
}

fn cut(
    leaf: &ParsedMail<'_>,
    files: &[usize],
    root: bool,
    eol: &str,
    own_text: &dyn Fn(&str) -> bool,
    decoded: bool,
) -> Option<Rest> {
    let before = names(leaf);
    if files.iter().any(|i| !before.iter().any(|(at, _)| at == i)) {
        return None;
    }
    let bytes = leaf.get_body_raw().ok()?;
    let mut unsigned = false;
    let body = if tnef::is_tnef(leaf) {
        let rest = tnef::without(&bytes, files)?;
        if files.len() == before.len() && !tnef::has_more(&rest, &leaf.ctype, own_text) {
            return Some(Rest {
                part: None,
                unsigned,
            });
        }
        Encoded::Base64(rest)
    } else {
        let mut rest = uuencode::without(leaf, &bytes, files)?;
        if let Some(signed) = signed_text(&bytes)
            && signed_text(&rest).is_none_or(|now| now.text != signed.text)
        {
            rest = uuencode::without(leaf, &without_signature(&bytes)?, files)?;
            unsigned = true;
        }
        // Written again only where it was encoded.
        match leaf.get_body_encoded() {
            Body::Base64(_) | Body::QuotedPrintable(_) => Encoded::Base64(rest),
            _ if decoded => Encoded::Base64(rest),
            _ => Encoded::AsIs(rest),
        }
    };
    Some(Rest {
        part: Some(with_body(leaf, &body, root, eol)?),
        unsigned,
    })
}

/// The names of the files packed in `leaf`, each with its place there.
pub(super) fn names(leaf: &ParsedMail<'_>) -> Vec<(usize, String)> {
    packed(leaf, &|p| {
        let disposition = p.get_content_disposition();
        disposition.params.get("filename").cloned()
    })
}

/// What `files` of `leaf` hold, each with its name.
pub(super) fn held(leaf: &ParsedMail<'_>, files: &[usize]) -> Vec<(Hash, String)> {
    let of = |p: &ParsedMail<'_>| {
        let name = p.get_content_disposition().params.get("filename").cloned();
        Some((hash(&p.get_body_raw().ok()?), name.unwrap_or_default()))
    };
    packed(leaf, &of)
        .into_iter()
        .filter(|(i, _)| files.contains(i))
        .map(|(_, held)| held)
        .collect()
}

fn packed<T>(leaf: &ParsedMail<'_>, of: &dyn Fn(&ParsedMail<'_>) -> Option<T>) -> Vec<(usize, T)> {
    let Some(opened) = inside::open(leaf, false) else {
        return Vec::new();
    };
    let Ok(entity) = mailparse::parse_mail(&opened.entity) else {
        return Vec::new();
    };
    entity
        .subparts
        .iter()
        .enumerate()
        .filter(|(_, p)| strip::is_attachment(p))
        .filter_map(|(i, p)| Some((i, of(p)?)))
        .collect()
}

/// The HTML beside plain text `leaf` in `message`: the other versions of
/// what it says (multipart/alternative).
pub(super) fn html_beside<'a>(
    message: &'a ParsedMail<'a>,
    leaf: &ParsedMail<'_>,
) -> Vec<&'a ParsedMail<'a>> {
    fn holds(part: &ParsedMail<'_>, leaf: *const u8) -> bool {
        part.raw_bytes.as_ptr_range().contains(&leaf)
    }
    let leaf = leaf.raw_bytes.as_ptr();
    let mut at = message;
    let mut versions = None;
    while let Some(within) = at.subparts.iter().find(|p| holds(p, leaf)) {
        if at.ctype.mimetype == "multipart/alternative" {
            versions = Some(at);
        }
        at = within;
    }
    let mut leaves = Vec::new();
    if let Some(versions) = versions {
        super::collect_leaves(versions, &mut leaves);
    }
    leaves.retain(|l| l.ctype.mimetype == "text/html" && !strip::is_attachment(l));
    leaves
}

/// Where in the HTML `leaf` the files `gone` from the text beside it are:
/// each as often as it went.
pub(super) fn twins(leaf: &ParsedMail<'_>, gone: &[Hash]) -> Vec<usize> {
    let mut gone = gone.to_vec();
    held_all(leaf)
        .into_iter()
        .filter(|(_, (holds, _))| {
            let at = gone.iter().position(|h| h == holds);
            at.map(|at| gone.swap_remove(at)).is_some()
        })
        .map(|(i, _)| i)
        .collect()
}

/// The HTML `leaf` without the files `gone` from the text beside it, where
/// `kept` are left; `None` where it has none of them. Refused where it
/// still has one by one of their names that isn't in that text, or can't
/// be read.
pub(super) fn twin(
    leaf: &ParsedMail<'_>,
    gone: &[(Hash, String)],
    kept: &[(Hash, String)],
    eol: &str,
) -> Result<Option<Vec<u8>>> {
    let hashes: Vec<Hash> = gone.iter().map(|(h, _)| *h).collect();
    let places = twins(leaf, &hashes);
    let part = if places.is_empty() {
        None
    } else {
        let rest = without(leaf, &places, false, eol, &|_| true).and_then(|rest| rest.part);
        Some(rest.with_context(|| t!("sync-mime-the-message-couldnt-be-rewritten"))?)
    };
    let left = match &part {
        Some(part) => mailparse::parse_mail(part)?.get_body()?,
        None => leaf.get_body()?,
    };
    let left = super::html_to_text(&left);
    let others = held_all(leaf);
    for (_, name) in gone {
        let known = others
            .iter()
            .filter(|(i, held)| !places.contains(i) && held.1 == *name && kept.contains(held))
            .count();
        ensure!(
            uuencode::begins(&left, name) <= known,
            t!("sync-mime-formatted-version-differs", name = name)
        );
    }
    Ok(part)
}

pub(super) fn held_all(leaf: &ParsedMail<'_>) -> Vec<(usize, (Hash, String))> {
    let all: Vec<usize> = names(leaf).into_iter().map(|(i, _)| i).collect();
    all.iter().copied().zip(held(leaf, &all)).collect()
}

const SIGNED: &[u8] = b"-----BEGIN PGP SIGNED MESSAGE-----";
const SIGNATURE: &[u8] = b"-----BEGIN PGP SIGNATURE-----";
const END: &[u8] = b"-----END PGP SIGNATURE-----";

/// A text signed in the clear (RFC 9580 §7), and where it is in the whole.
struct SignedText {
    whole: std::ops::Range<usize>,
    /// What was signed, dashes undone.
    text: Vec<u8>,
}

fn signed_text(all: &[u8]) -> Option<SignedText> {
    let at_line = |from: usize, wanted: &[u8]| {
        memchr::memmem::find_iter(&all[from..], wanted)
            .map(|at| from + at)
            .find(|&at| at == 0 || all[at - 1] == b'\n')
    };
    let line_after =
        |at: usize| memchr::memchr(b'\n', &all[at..]).map_or(all.len(), |n| at + n + 1);
    let start = at_line(0, SIGNED)?;
    // Its Hash fields, to a blank line.
    let mut at = line_after(start);
    loop {
        let next = line_after(at);
        let line = all.get(at..next)?;
        if line.is_empty() {
            return None;
        }
        at = next;
        if line.trim_ascii().is_empty() {
            break;
        }
    }
    let signature = at_line(at, SIGNATURE)?;
    let end = line_after(at_line(signature, END)?);
    let mut text = Vec::with_capacity(signature - at);
    for line in all[at..signature].split_inclusive(|&b| b == b'\n') {
        text.extend_from_slice(line.strip_prefix(b"- ").unwrap_or(line));
    }
    Some(SignedText {
        whole: start..end,
        text,
    })
}

/// `text` with what was signed in it in place of the signed message; `None`
/// where it isn't one.
pub(super) fn without_signature(text: &[u8]) -> Option<Vec<u8>> {
    let signed = signed_text(text)?;
    Some(
        [
            &text[..signed.whole.start],
            &signed.text,
            &text[signed.whole.end..],
        ]
        .concat(),
    )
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

/// What only winmail.dat `leaf` of `message` says, as parts of the
/// message's own, for when the part itself is removed: its text, the
/// addresses of files kept on the web, and a meeting.
pub(super) fn own_parts(
    leaf: &ParsedMail<'_>,
    message: &ParsedMail<'_>,
    eol: &str,
    own_text: &dyn Fn(&str) -> bool,
    boundaries: &Boundaries,
) -> Vec<Vec<u8>> {
    if let Some(source) = uuencode::decoded_part(leaf) {
        return match mailparse::parse_mail(&source) {
            Ok(part) => own_parts(&part, message, eol, own_text, boundaries),
            Err(_) => Vec::new(),
        };
    }
    let Some(bytes) = tnef::is_tnef(leaf)
        .then(|| leaf.get_body_raw().ok())
        .flatten()
    else {
        return Vec::new();
    };
    let part = |kind: &str, text: &str| {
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
    };
    let texts: Vec<Vec<u8>> = tnef::texts(&bytes, &leaf.ctype)
        .into_iter()
        .filter(|(_, text)| !own_text(text))
        .map(|(kind, text)| part(kind, &text))
        .collect();
    let mut out = match texts.len() {
        0 | 1 => texts,
        _ => {
            let mixed = mixed(texts, eol, boundaries);
            let text = String::from_utf8_lossy(&mixed);
            vec![
                text.replacen("multipart/mixed", "multipart/alternative", 1)
                    .into_bytes(),
            ]
        }
    };
    let links: Vec<String> = tnef::links(&bytes, &leaf.ctype)
        .into_iter()
        .map(|(name, address)| format!("{name}: {address}"))
        .collect();
    if !links.is_empty() {
        out.push(part("plain", &links.join("\r\n")));
    }
    if let Some(meeting) = tnef_items::calendar(leaf, message) {
        out.push(part("calendar", &meeting));
    }
    out
}

#[cfg(test)]
#[path = "repack_tests.rs"]
mod tests;
