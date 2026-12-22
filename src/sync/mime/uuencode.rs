//! Files uuencoded in a message's text, as mail apps sent them before MIME:
//! `begin 644 name`, lines of data, `end` (POSIX.1-2024, uuencode), and its
//! Base64 form, `begin-base64`.
//!
//! Only a whole, exact block counts: words that happen to start a line with
//! "begin", quoted blocks and one part of a file split over several
//! messages stay text.
use super::inside::{MAX_FILES, Packed, PackedFile};
use base64::Engine as _;
use mailparse::body::Body;
use mailparse::{DispositionType, MailHeaderMap as _, ParsedMail};
use std::borrow::Cow;

/// The most bytes a line of data holds.
const LINE: usize = 45;
/// The longest line of Base64 (RFC 2045 §6.8).
const BASE64_LINE: usize = 76;

/// Whether `part` is text of the message that may hold such a file.
fn may_hold(part: &ParsedMail<'_>) -> bool {
    let begins = |raw: &[u8]| {
        memchr::memmem::find_iter(raw, b"begin").any(|at| {
            (at == 0 || raw[at - 1] == b'\n') && matches!(raw.get(at + 5), Some(b' ' | b'-'))
        })
    };
    if !part.ctype.mimetype.eq_ignore_ascii_case("text/plain")
        || part.ctype.params.contains_key("name")
    {
        return false;
    }
    let disposition = part.get_content_disposition();
    disposition.disposition != DispositionType::Attachment
        && !disposition.params.contains_key("filename")
        && match part.get_body_encoded() {
            Body::Base64(_) => true,
            Body::QuotedPrintable(b) => begins(b.get_raw()),
            Body::SevenBit(b) | Body::EightBit(b) => begins(b.get_raw()),
            Body::Binary(b) => begins(b.get_raw()),
        }
}

/// The files in `part`'s text, and the text without them.
pub(super) fn unpack(part: &ParsedMail<'_>) -> Option<Packed<'static>> {
    if !may_hold(part) {
        return None;
    }
    let text = part.get_body_raw().ok()?;
    let (files, rest) = take_out(&text)?;
    let content_type = part
        .headers
        .get_first_header("Content-Type")
        .map_or(&b"text/plain"[..], |h| h.get_value_raw());
    Some(Packed {
        files,
        texts: vec![(content_type.to_vec(), rest)],
        incomplete: false,
    })
}

/// The files in `text`, and what is left of it; `None` where there are none.
fn take_out(text: &[u8]) -> Option<(Vec<PackedFile<'static>>, Vec<u8>)> {
    let mut files = Vec::new();
    let mut rest = Vec::new();
    let mut lines = Lines(text);
    loop {
        let here = lines.0;
        let Some(line) = lines.next() else { break };
        if files.len() < MAX_FILES
            && let Some((file, mut after)) = block(line, Lines(lines.0))
        {
            files.push(file);
            // One of the blank lines around it goes with it.
            let blank_before =
                rest.is_empty() || rest.ends_with(b"\n\n") || rest.ends_with(b"\n\r\n");
            let mut next = Lines(after.0);
            if blank_before && next.next().is_some_and(<[u8]>::is_empty) {
                after = next;
            }
            lines = after;
            continue;
        }
        rest.extend_from_slice(&here[..here.len() - lines.0.len()]);
    }
    (!files.is_empty()).then_some((files, rest))
}

/// The lines left, each given without its line break.
struct Lines<'a>(&'a [u8]);
impl<'a> Iterator for Lines<'a> {
    type Item = &'a [u8];
    fn next(&mut self) -> Option<&'a [u8]> {
        if self.0.is_empty() {
            return None;
        }
        let (line, rest) = match memchr::memchr(b'\n', self.0) {
            Some(end) => (&self.0[..end], &self.0[end + 1..]),
            None => (self.0, &[][..]),
        };
        self.0 = rest;
        Some(line.strip_suffix(b"\r").unwrap_or(line))
    }
}

/// The file whose block `first` begins, and the lines after it.
fn block<'a>(first: &[u8], mut lines: Lines<'a>) -> Option<(PackedFile<'static>, Lines<'a>)> {
    let (base64, header) = match first.strip_prefix(b"begin ") {
        Some(header) => (false, header),
        None => (true, first.strip_prefix(b"begin-base64 ")?),
    };
    let space = header.iter().position(|&b| b == b' ')?;
    let (mode, name) = (&header[..space], header[space + 1..].trim_ascii());
    if !matches!(mode.len(), 3 | 4) || !mode.iter().all(|b| matches!(b, b'0'..=b'7')) {
        return None;
    }
    // 8-bit names came in whatever the sender's computer used.
    let name = match std::str::from_utf8(name) {
        Ok(name) => name.to_owned(),
        Err(_) => encoding_rs::WINDOWS_1252.decode(name).0.into_owned(),
    };
    if name.is_empty() || name.contains(char::is_control) {
        return None;
    }
    let data = if base64 {
        base64_data(&mut lines)?
    } else {
        uu_data(&mut lines)?
    };
    let file = PackedFile {
        name,
        mime: String::new(),
        content_id: String::new(),
        data: Cow::Owned(data),
    };
    Some((file, lines))
}

/// The historical algorithm's lines, up to `end`: as many bytes in each,
/// save fewer in the last, then a line of none.
fn uu_data(lines: &mut Lines<'_>) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut full = None;
    let mut last = false;
    let mut count = 0;
    let mut lost = false;
    loop {
        let line = lines.next()?;
        if matches!(line, b"" | b" " | b"`") {
            break;
        }
        let (&length, data) = line.split_first()?;
        let length = usize::from(value(length)?);
        let full = *full.get_or_insert(length);
        if last || !(1..=LINE).contains(&length) || length > full {
            return None;
        }
        last = length < full;
        count += 1;
        // Some programs end each line with one character more, a checksum.
        let expected = length.div_ceil(3) * 4;
        if data.len() > expected + 1 {
            return None;
        }
        // Spaces (zeros) at a line's end were often lost on the way: any
        // number of a longer file's, but of one line no more than a group,
        // or a few words in capitals would do.
        lost |= data.len() + 4 < expected;
        if lost && full < LINE {
            return None;
        }
        let start = out.len();
        for group in 0..length.div_ceil(3) {
            let mut bits = 0;
            for i in 0..4 {
                let c = data.get(group * 4 + i).copied().unwrap_or(b' ');
                bits = bits << 6 | u32::from(value(c)?);
            }
            out.extend_from_slice(&bits.to_be_bytes()[1..]);
        }
        out.truncate(start + length);
    }
    (!out.is_empty() && !(lost && count == 1) && lines.next()?.trim_ascii_end() == b"end")
        .then_some(out)
}

/// The six bits a character stands for.
fn value(c: u8) -> Option<u8> {
    matches!(c, b' '..=b'`').then(|| (c - b' ') & 0x3F)
}

/// Lines of Base64, up to `====`.
fn base64_data(lines: &mut Lines<'_>) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut padded = false;
    loop {
        let line = lines.next()?.trim_ascii_end();
        if line == b"====" {
            break;
        }
        if padded || line.is_empty() || line.len() > BASE64_LINE {
            return None;
        }
        padded = line.ends_with(b"=");
        base64::engine::general_purpose::STANDARD
            .decode_vec(line, &mut out)
            .ok()?;
    }
    (!out.is_empty()).then_some(out)
}

#[cfg(test)]
#[path = "uuencode_tests.rs"]
mod tests;
