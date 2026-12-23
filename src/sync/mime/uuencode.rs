//! Files uuencoded in a message's text, as mail apps sent them before MIME:
//! `begin 644 name`, lines of data, `end` (POSIX.1-2024, uuencode), and its
//! Base64 form, `begin-base64`.
//!
//! Only a whole, exact block counts: words that happen to start a line with
//! "begin", quoted blocks and one part of a file split over several
//! messages stay text. In HTML it must be in one `<pre>`, or in lines each
//! ended by `<br>` (`html_block`).
//!
//! Some old mail apps sent attachments with uuencode for their
//! Content-Transfer-Encoding, which MIME doesn't have: `decoded_part`.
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
    if !(part.ctype.mimetype.eq_ignore_ascii_case("text/plain") || is_html(part))
        || part.ctype.params.contains_key("name")
    {
        return false;
    }
    let begins = |raw: &[u8]| {
        if is_html(part) {
            memchr::memmem::find(raw, b"begin").is_some()
        } else {
            begins(raw)
        }
    };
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
    let (files, rest) = take_from(part, &text, &|_| true)?;
    let content_type = part
        .headers
        .get_first_header("Content-Type")
        .map_or(&b"text/plain"[..], |h| h.get_value_raw());
    Some(Packed {
        files,
        texts: vec![(content_type.to_vec(), rest)],
        ..Packed::default()
    })
}

/// `text`, `part`'s decoded, without the files `unpack` lists at the places
/// `files`.
pub(super) fn without(part: &ParsedMail<'_>, text: &[u8], files: &[usize]) -> Option<Vec<u8>> {
    take_from(part, text, &|i| files.contains(&i)).map(|(_, rest)| rest)
}

fn is_html(part: &ParsedMail<'_>) -> bool {
    part.ctype.mimetype.eq_ignore_ascii_case("text/html")
}

/// Files, and the text around them.
type Taken = (Vec<PackedFile<'static>>, Vec<u8>);

fn take_from(part: &ParsedMail<'_>, text: &[u8], gone: &dyn Fn(usize) -> bool) -> Option<Taken> {
    if is_html(part) {
        take_out_of_html(text, gone)
    } else {
        take_out(text, gone)
    }
}

/// The files in `text`, and what is left of it without those `gone` says,
/// by their place; `None` where there are none.
fn take_out(text: &[u8], gone: &dyn Fn(usize) -> bool) -> Option<Taken> {
    let mut files = Vec::new();
    let mut rest = Vec::new();
    let mut lines = Lines(text);
    loop {
        let here = lines.0;
        let Some(line) = lines.next() else { break };
        if files.len() < MAX_FILES
            && let Some((file, mut after)) = text_block(line, Lines(lines.0))
        {
            files.push(file);
            if !gone(files.len() - 1) {
                rest.extend_from_slice(&here[..here.len() - after.0.len()]);
                lines = after;
                continue;
            }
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

/// `take_out` for HTML.
fn take_out_of_html(html: &[u8], gone: &dyn Fn(usize) -> bool) -> Option<Taken> {
    let mut files = Vec::new();
    let mut rest = Vec::new();
    let mut from = 0;
    let mut at = 0;
    let mut pre = Pre::default();
    // Each beginning is read up to the end of its block at most, and one
    // that isn't a block's as far as its lines are data.
    while let Some(found) = memchr::memmem::find(&html[at..], b"begin") {
        let start = at + found;
        at = start + 5;
        if files.len() >= MAX_FILES {
            break;
        }
        let Some((file, end)) = html_block(html, start, pre.at(html, start)) else {
            continue;
        };
        files.push(file);
        if gone(files.len() - 1) {
            rest.extend_from_slice(&html[from..start]);
            from = end;
        }
        at = end;
    }
    rest.extend_from_slice(&html[from..]);
    (!files.is_empty()).then_some((files, rest))
}

/// The file whose block begins at `start` in `html`, and where it ends.
/// The block must begin a line and end one, with nothing in it but text,
/// `<br>` and character references: any other tag, and it stays as it is.
/// Its lines are those of the text itself in `<pre>`, else those `<br>`
/// ends.
fn html_block(html: &[u8], start: usize, pre: bool) -> Option<(PackedFile<'static>, usize)> {
    let begins_line = html[..start]
        .iter()
        .rev()
        .take(NEAR)
        .find(|b| !b.is_ascii_whitespace())
        .map_or(start <= NEAR, |&b| b == b'>');
    if !begins_line && !(pre && html[..start].ends_with(b"\n")) {
        return None;
    }
    let mut lines = HtmlLines {
        html,
        at: start,
        pre,
        ended: false,
    };
    let first = lines.next()?;
    let file = block(&first, &mut || lines.next().map(Cow::Owned))?;
    Some((file, lines.at))
}

/// How much white space may come between a tag and its block.
const NEAR: usize = 256;
/// Whether a place in HTML, asked of from its start on, is in a `<pre>`.
#[derive(Default)]
struct Pre {
    at: usize,
    inside: bool,
}
impl Pre {
    fn at(&mut self, html: &[u8], place: usize) -> bool {
        while let Some(tag) = memchr::memchr(b'<', &html[self.at..place]) {
            self.at += tag + 1;
            let rest = &html[self.at..];
            let named = |name: &[u8]| {
                rest.get(..name.len())
                    .is_some_and(|start| start.eq_ignore_ascii_case(name))
                    && !rest.get(name.len()).is_some_and(u8::is_ascii_alphanumeric)
            };
            if named(b"pre") {
                self.inside = true;
            } else if named(b"/pre") {
                self.inside = false;
            }
        }
        self.at = place;
        self.inside
    }
}
/// The longest line read in HTML: a block's first may have a long name.
const HTML_LINE: usize = 1024;

/// The lines of text from `at` on, up to a tag other than `<br>`.
struct HtmlLines<'a> {
    html: &'a [u8],
    at: usize,
    pre: bool,
    ended: bool,
}
impl Iterator for HtmlLines<'_> {
    type Item = Vec<u8>;
    fn next(&mut self) -> Option<Vec<u8>> {
        if self.ended {
            return None;
        }
        let html = self.html;
        let mut line = Vec::new();
        while line.len() <= HTML_LINE {
            let Some(&here) = html.get(self.at) else {
                self.ended = true;
                return Some(line);
            };
            let near = |most: usize, end: u8| {
                let window = &html[self.at..html.len().min(self.at + most)];
                memchr::memchr(end, window).map(|n| self.at + n)
            };
            match here {
                b'<' => {
                    let is_break = near(64, b'>').filter(|&close| {
                        let tag = html[self.at + 1..close].trim_ascii_end();
                        let tag = tag.strip_suffix(b"/").unwrap_or(tag);
                        tag.trim_ascii_end().eq_ignore_ascii_case(b"br")
                    });
                    let Some(close) = is_break else {
                        self.ended = true;
                        return Some(line);
                    };
                    self.at = close + 1;
                    // The break in the source after it is no other line.
                    if !self.pre {
                        let after = &html[self.at..];
                        let breaks = after.iter().take_while(|b| matches!(b, b'\r' | b'\n'));
                        self.at += breaks.count();
                    }
                    return Some(line);
                }
                b'\r' if html.get(self.at + 1) == Some(&b'\n') => self.at += 1,
                b'\n' if self.pre => {
                    self.at += 1;
                    return Some(line);
                }
                // Without a tag it's only a space: not a line of data.
                b'\r' | b'\n' => return None,
                b'&' => {
                    let close = near(12, b';')?;
                    let reference = std::str::from_utf8(&html[self.at..=close]).ok()?;
                    match super::decode_entities(reference).as_str() {
                        // The space not to break a line at stands for one.
                        "\u{a0}" => line.push(b' '),
                        c if c.len() == 1 => line.extend_from_slice(c.as_bytes()),
                        _ => return None,
                    }
                    self.at = close + 1;
                }
                // The same as the character itself, in UTF-8.
                0xC2 if html.get(self.at + 1) == Some(&0xA0) => {
                    line.push(b' ');
                    self.at += 2;
                }
                _ => {
                    line.push(here);
                    self.at += 1;
                }
            }
        }
        None
    }
}

/// The part `part` would be had it been sent in an encoding MIME has: one
/// in uuencode (`uuencode`, `x-uuencode`, `x-uue`), holding a block and
/// nothing else. `None` for any other, which is read as it came.
pub(super) fn decoded_part(part: &ParsedMail<'_>) -> Option<Vec<u8>> {
    let encoding = part.headers.get_first_value("Content-Transfer-Encoding")?;
    if !is_encoding(&encoding) {
        return None;
    }
    let file = whole(&part.get_body_raw().ok()?)?;
    let mut out = super::repack::fields(part, &|name| name != "content-transfer-encoding")?;
    if !out.is_empty() && !out.ends_with(b"\n") {
        out.extend_from_slice(b"\r\n");
    }
    // Text without a name is the message's own.
    let named = part.ctype.params.contains_key("name")
        || part
            .get_content_disposition()
            .params
            .contains_key("filename")
        || part.ctype.mimetype.starts_with("text/");
    let has_disposition = part
        .headers
        .get_first_header("Content-Disposition")
        .is_some();
    if !named && !has_disposition {
        out.extend_from_slice(&super::mac::disposition(Some(&file.name)));
    }
    out.extend_from_slice(b"Content-Transfer-Encoding: binary\r\n\r\n");
    out.extend_from_slice(&file.data);
    Some(out)
}

/// Where the blocks `unpack` finds in `text`, `part`'s decoded, are.
pub(super) fn blocks(part: &ParsedMail<'_>, text: &[u8]) -> Vec<std::ops::Range<usize>> {
    let mut out = Vec::new();
    if is_html(part) {
        let mut pre = Pre::default();
        let mut at = 0;
        while let Some(found) = memchr::memmem::find(&text[at..], b"begin") {
            let start = at + found;
            at = start + 5;
            if out.len() >= MAX_FILES {
                break;
            }
            if let Some((_, end)) = html_block(text, start, pre.at(text, start)) {
                out.push(start..end);
                at = end;
            }
        }
        return out;
    }
    let mut lines = Lines(text);
    loop {
        let start = text.len() - lines.0.len();
        let Some(line) = lines.next() else { break };
        if out.len() < MAX_FILES
            && let Some((_, after)) = text_block(line, Lines(lines.0))
        {
            out.push(start..text.len() - after.0.len());
            lines = after;
        }
    }
    out
}

/// How many blocks of a file `name`, whole or not, begin in `text`.
pub(super) fn begins(text: &str, name: &str) -> usize {
    let blocks = text.match_indices("begin").filter(|(at, word)| {
        let rest = &text[at + word.len()..];
        let rest = rest.strip_prefix("-base64").unwrap_or(rest);
        let mut words = rest.split_whitespace();
        rest.starts_with(char::is_whitespace)
            && words
                .next()
                .is_some_and(|mode| mode.bytes().all(|b| b.is_ascii_digit()))
            && rest
                .trim_start()
                .split_once(char::is_whitespace)
                .is_some_and(|(_, rest)| rest.trim_start().starts_with(name))
    });
    blocks.count()
}

/// Whether `name` is what mail apps called uuencode as a transfer encoding.
pub(crate) fn is_encoding(name: &str) -> bool {
    ["x-uuencode", "uuencode", "x-uue", "x-uuencoded"]
        .iter()
        .any(|n| name.trim().eq_ignore_ascii_case(n))
}

/// The bytes uuencoded in `body`, which holds nothing else.
pub(crate) fn whole_body(body: &[u8]) -> Option<Vec<u8>> {
    whole(body).map(|file| file.data.into_owned())
}

fn whole(body: &[u8]) -> Option<PackedFile<'static>> {
    let mut lines = Lines(body);
    let first = lines.by_ref().find(|l| !l.trim_ascii().is_empty())?;
    let (file, mut after) = text_block(first, Lines(lines.0))?;
    after.all(|l| l.trim_ascii().is_empty()).then_some(file)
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

/// `block` in text: with the lines after it.
fn text_block<'a>(first: &[u8], mut lines: Lines<'a>) -> Option<(PackedFile<'static>, Lines<'a>)> {
    let file = block(first, &mut || lines.next().map(Cow::Borrowed))?;
    Some((file, lines))
}

/// The next line, where there's one.
type Next<'n, 'a> = &'n mut dyn FnMut() -> Option<Cow<'a, [u8]>>;

/// The file whose block `first` begins, `next` giving the lines after it.
fn block(first: &[u8], next: Next<'_, '_>) -> Option<PackedFile<'static>> {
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
        base64_data(next)?
    } else {
        uu_data(next)?
    };
    Some(PackedFile {
        name,
        mime: String::new(),
        content_id: String::new(),
        data: Cow::Owned(data),
    })
}

/// The historical algorithm's lines, up to `end`: as many bytes in each,
/// save fewer in the last, then a line of none.
fn uu_data(next: Next<'_, '_>) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut full = None;
    let mut last = false;
    let mut count = 0;
    let mut lost = false;
    loop {
        let line = next()?;
        if matches!(&*line, b"" | b" " | b"`") {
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
    (!out.is_empty() && !(lost && count == 1) && next()?.trim_ascii_end() == b"end").then_some(out)
}

/// The six bits a character stands for.
fn value(c: u8) -> Option<u8> {
    matches!(c, b' '..=b'`').then(|| (c - b' ') & 0x3F)
}

/// Lines of Base64, up to `====`.
fn base64_data(next: Next<'_, '_>) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut padded = false;
    loop {
        let line = next()?;
        let line = line.trim_ascii_end();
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
