//! Archives: ZIP (and what is built on it), tar, gzip (a `.tar.gz`, or one
//! file compressed) and RAR. The names of the files inside are taken, and
//! the text of those that can be read, as attachments' are; archives inside
//! archives are named, not opened. Encrypted entries are named only, and a
//! RAR's files are only named (its compression isn't public), as are none
//! of one whose headers are encrypted.
use super::{MAX_DOCUMENT_INFLATED, MAX_INFLATED, MAX_PART, MAX_ZIP_ENTRIES, push};
use std::io::Read;

/// Which archive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Archive {
    Zip,
    Tar,
    Gzip,
    Rar,
}

/// The most of a compressed tar read through, its files' contents skipped
/// over included: names are all there is to find past what is read.
const MAX_SCANNED: u64 = 256 << 20;
/// The most entries of a tar read.
const MAX_TAR_ENTRIES: usize = 16_384;
/// The longest name kept (GNU long names and pax paths say their length).
const MAX_NAME: usize = 4096;

/// What an archive holds: its files' names, then the text of those read
/// by `read` (given each file's contents and name), up to `limit`; and
/// how much was inflated (or read through) for it. Its files may inflate
/// to `budget` together.
pub(super) fn archive_text(
    bytes: &[u8],
    which: Archive,
    name: &str,
    limit: usize,
    budget: u64,
    read: &mut dyn FnMut(&[u8], &str) -> String,
) -> (String, u64) {
    let mut names = String::new();
    let mut texts = String::new();
    let mut sink = Sink {
        names: &mut names,
        texts: &mut texts,
        limit,
        read,
        budget: budget.min(MAX_DOCUMENT_INFLATED),
        inflated: 0,
    };
    match which {
        Archive::Zip => zip(bytes, &mut sink),
        Archive::Tar => tar(bytes, &mut sink),
        Archive::Gzip => gzip(bytes, name, &mut sink),
        Archive::Rar => rar(bytes, &mut sink),
    }
    let inflated = sink.inflated;
    push(&mut names, &texts);
    super::truncate(&mut names, limit);
    (names, inflated)
}

/// Where an archive's names and texts go.
struct Sink<'a> {
    names: &'a mut String,
    texts: &'a mut String,
    limit: usize,
    read: &'a mut dyn FnMut(&[u8], &str) -> String,
    /// What the archive's files may still inflate to, together.
    budget: u64,
    /// What was inflated (a zip's files), or read through (a tar's).
    inflated: u64,
}

impl Sink<'_> {
    fn full(&self) -> bool {
        self.names.len() + self.texts.len() >= self.limit
    }
    /// Notes a file's name; whether its contents are wanted (it is one
    /// whose text is read, not an archive).
    fn name(&mut self, name: &str) -> bool {
        let name = name.trim_end_matches('\0').trim();
        if name.is_empty()
            || name.ends_with('/')
            || name.starts_with("__MACOSX/")
            || name.rsplit('/').next() == Some(".DS_Store")
            || self.full()
        {
            return false;
        }
        push(self.names, name);
        match super::kind("", name) {
            super::Kind::None | super::Kind::Archive(_) | super::Kind::Image => false,
            _ => self.budget > 0,
        }
    }
    fn contents(&mut self, bytes: &[u8], name: &str) {
        self.budget = self.budget.saturating_sub(bytes.len() as u64);
        if self.full() {
            return;
        }
        let text = (self.read)(bytes, name);
        push(self.texts, &text);
    }
}

// ZIP.

pub(super) struct ZipEntry {
    pub name: String,
    pub method: u16,
    pub flags: u16,
    pub compressed: usize,
    pub local: usize,
}

fn u16_at(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(
        b.get(at..at.checked_add(2)?)?.try_into().ok()?,
    ))
}
fn u32_at(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(
        b.get(at..at.checked_add(4)?)?.try_into().ok()?,
    ))
}
fn u64_at(b: &[u8], at: usize) -> Option<u64> {
    Some(u64::from_le_bytes(
        b.get(at..at.checked_add(8)?)?.try_into().ok()?,
    ))
}

/// The files a ZIP archive lists in its central directory (ZIP64's too).
pub(super) fn zip_entries(zip: &[u8]) -> Vec<ZipEntry> {
    let mut out = Vec::new();
    // The end of central directory record, within the last 64 KiB (its
    // comment) and 22 bytes.
    let from = zip.len().saturating_sub(65_557);
    let Some(end) = (from..zip.len().saturating_sub(21))
        .rev()
        .find(|&i| u32_at(zip, i) == Some(0x0605_4b50))
    else {
        return out;
    };
    let (Some(count), Some(offset)) = (u16_at(zip, end + 10), u32_at(zip, end + 16)) else {
        return out;
    };
    let (mut count, mut offset) = (usize::from(count), offset as usize);
    // ZIP64: the real count and offset are in its own end record, which
    // its locator (just before) points to.
    if (count == 0xFFFF || offset == 0xFFFF_FFFF)
        && end >= 20
        && u32_at(zip, end - 20) == Some(0x0706_4b50)
        && let Some(at) = u64_at(zip, end - 12).and_then(|a| usize::try_from(a).ok())
        && u32_at(zip, at) == Some(0x0606_4b50)
        && let (Some(c), Some(o)) = (u64_at(zip, at + 32), u64_at(zip, at + 48))
    {
        count = usize::try_from(c).unwrap_or(usize::MAX);
        offset = usize::try_from(o).unwrap_or(usize::MAX);
    }
    let mut at = offset;
    for _ in 0..count.min(MAX_ZIP_ENTRIES) {
        if u32_at(zip, at) != Some(0x0201_4b50) {
            break;
        }
        let (
            Some(flags),
            Some(method),
            Some(compressed),
            Some(n),
            Some(extra),
            Some(comment),
            Some(local),
        ) = (
            u16_at(zip, at + 8),
            u16_at(zip, at + 10),
            u32_at(zip, at + 20),
            u16_at(zip, at + 28),
            u16_at(zip, at + 30),
            u16_at(zip, at + 32),
            u32_at(zip, at + 42),
        )
        else {
            break;
        };
        let name_at = at + 46;
        let Some(raw_name) = zip.get(name_at..name_at + n as usize) else {
            break;
        };
        let extras = zip
            .get(name_at + n as usize..name_at + n as usize + extra as usize)
            .unwrap_or_default();
        let mut entry = ZipEntry {
            name: zip_name(raw_name, flags, extras),
            method,
            flags,
            compressed: compressed as usize,
            local: local as usize,
        };
        zip64_sizes(&mut entry, compressed, local, u32_at(zip, at + 24), extras);
        out.push(entry);
        at += 46 + n as usize + extra as usize + comment as usize;
    }
    out
}

/// A ZIP64 entry's sizes and offset, from its extra field (0x0001), where
/// the directory's say 0xFFFFFFFF.
fn zip64_sizes(
    entry: &mut ZipEntry,
    compressed: u32,
    local: u32,
    uncompressed: Option<u32>,
    extras: &[u8],
) {
    let Some(data) = extra_field(extras, 0x0001) else {
        return;
    };
    let mut at = 0;
    if uncompressed == Some(0xFFFF_FFFF) {
        at += 8;
    }
    if compressed == 0xFFFF_FFFF {
        if let Some(v) = u64_at(data, at).and_then(|v| usize::try_from(v).ok()) {
            entry.compressed = v;
        }
        at += 8;
    }
    if local == 0xFFFF_FFFF
        && let Some(v) = u64_at(data, at).and_then(|v| usize::try_from(v).ok())
    {
        entry.local = v;
    }
}

/// The data of extra field `id` among `extras`.
fn extra_field(extras: &[u8], id: u16) -> Option<&[u8]> {
    let mut at = 0;
    while at + 4 <= extras.len() {
        let (kind, len) = (u16_at(extras, at)?, u16_at(extras, at + 2)? as usize);
        let data = extras.get(at + 4..at + 4 + len)?;
        if kind == id {
            return Some(data);
        }
        at += 4 + len;
    }
    None
}

/// A file's name: UTF-8 where flagged (bit 11) or valid, Info-ZIP's
/// Unicode path (0x7075) where it matches the name, else code page 437,
/// ZIP's own.
fn zip_name(raw: &[u8], flags: u16, extras: &[u8]) -> String {
    if flags & 0x0800 != 0 {
        return String::from_utf8_lossy(raw).into_owned();
    }
    if let Some(data) = extra_field(extras, 0x7075)
        && data.first() == Some(&1)
        && let Some(crc) = u32_at(data, 1)
    {
        let mut c = flate2::Crc::new();
        c.update(raw);
        if c.sum() == crc
            && let Ok(name) = std::str::from_utf8(&data[5..])
        {
            return name.to_owned();
        }
    }
    match std::str::from_utf8(raw) {
        Ok(name) => name.to_owned(),
        Err(_) => raw.iter().map(|&b| cp437(b)).collect(),
    }
}

/// Code page 437's character for byte `b`.
fn cp437(b: u8) -> char {
    const HIGH: [char; 128] = [
        'Ç', 'ü', 'é', 'â', 'ä', 'à', 'å', 'ç', 'ê', 'ë', 'è', 'ï', 'î', 'ì', 'Ä', 'Å', 'É', 'æ',
        'Æ', 'ô', 'ö', 'ò', 'û', 'ù', 'ÿ', 'Ö', 'Ü', '¢', '£', '¥', '₧', 'ƒ', 'á', 'í', 'ó', 'ú',
        'ñ', 'Ñ', 'ª', 'º', '¿', '⌐', '¬', '½', '¼', '¡', '«', '»', '░', '▒', '▓', '│', '┤', '╡',
        '╢', '╖', '╕', '╣', '║', '╗', '╝', '╜', '╛', '┐', '└', '┴', '┬', '├', '─', '┼', '╞', '╟',
        '╚', '╔', '╩', '╦', '╠', '═', '╬', '╧', '╨', '╤', '╥', '╙', '╘', '╒', '╓', '╫', '╪', '┘',
        '┌', '█', '▄', '▌', '▐', '▀', 'α', 'ß', 'Γ', 'π', 'Σ', 'σ', 'µ', 'τ', 'Φ', 'Θ', 'Ω', 'δ',
        '∞', 'φ', 'ε', '∩', '≡', '±', '≥', '≤', '⌠', '⌡', '÷', '≈', '°', '∙', '·', '√', 'ⁿ', '²',
        '■', '\u{A0}',
    ];
    if b < 0x80 {
        char::from(b)
    } else {
        HIGH[usize::from(b - 0x80)]
    }
}

/// A file's contents, stored or deflated (up to `limit` bytes inflated);
/// None for other methods, and for encrypted files.
pub(super) fn zip_read(zip: &[u8], file: &ZipEntry, limit: u64) -> Option<Vec<u8>> {
    if file.flags & 0x0001 != 0 || u32_at(zip, file.local)? != 0x0403_4b50 {
        return None;
    }
    let n = u16_at(zip, file.local + 26)? as usize;
    let extra = u16_at(zip, file.local + 28)? as usize;
    let start = file.local.checked_add(30 + n + extra)?;
    let data = zip.get(start..start.checked_add(file.compressed)?)?;
    match file.method {
        0 => Some(data[..data.len().min(limit as usize)].to_vec()),
        8 => {
            let mut out = Vec::new();
            flate2::read::DeflateDecoder::new(data)
                .take(limit)
                .read_to_end(&mut out)
                .ok()?;
            Some(out)
        }
        _ => None,
    }
}

fn zip(bytes: &[u8], sink: &mut Sink) {
    let mut read = std::collections::HashSet::new();
    for file in zip_entries(bytes) {
        if !sink.name(&file.name) || !read.insert(file.local) {
            continue;
        }
        let limit = sink.budget.min(MAX_INFLATED).min(MAX_PART as u64 + 1);
        if let Some(data) = zip_read(bytes, &file, limit) {
            sink.inflated += data.len() as u64;
            // Larger than an attachment that is read: past it.
            if data.len() > MAX_PART {
                sink.budget = sink.budget.saturating_sub(data.len() as u64);
                continue;
            }
            sink.contents(&data, &file.name);
        }
    }
}

// Tar.

/// A tar header's number: octal digits, or (GNU, for large ones) base-256
/// with the high bit of its first byte set.
fn tar_number(field: &[u8]) -> Option<u64> {
    if field.first().is_some_and(|b| b & 0x80 != 0) {
        let mut n: u64 = u64::from(field[0] & 0x7F);
        for &b in &field[1..] {
            n = n.checked_mul(256)?.checked_add(u64::from(b))?;
        }
        return Some(n);
    }
    let digits = std::str::from_utf8(field)
        .ok()?
        .trim_matches(|c: char| c == '\0' || c == ' ');
    if digits.is_empty() {
        return Some(0);
    }
    u64::from_str_radix(digits, 8).ok()
}

fn tar_text(field: &[u8]) -> String {
    let end = field.iter().position(|&b| b == 0).unwrap_or(field.len());
    match std::str::from_utf8(&field[..end]) {
        Ok(s) => s.to_owned(),
        Err(_) => encoding_rs::WINDOWS_1252
            .decode_without_bom_handling(&field[..end])
            .0
            .into_owned(),
    }
}

/// Reads exactly `n` bytes into `buf` (up to `MAX_NAME` kept), or skips
/// them; false at the archive's end, or past `scanned`'s allowance.
fn tar_take(r: &mut dyn Read, n: u64, keep: Option<&mut Vec<u8>>, scanned: &mut u64) -> bool {
    *scanned = scanned.saturating_add(n);
    if *scanned > MAX_SCANNED {
        return false;
    }
    match keep {
        Some(buf) => {
            buf.clear();
            r.take(n).read_to_end(buf).is_ok() && buf.len() as u64 == n
        }
        None => std::io::copy(&mut r.take(n), &mut std::io::sink()).is_ok_and(|c| c == n),
    }
}

/// Walks a tar archive's headers; false where it ended early (damaged, or
/// not a tar).
fn tar_stream(r: &mut dyn Read, sink: &mut Sink) -> bool {
    let mut header = [0u8; 512];
    let mut long_name: Option<String> = None;
    let mut data = Vec::new();
    for _ in 0..MAX_TAR_ENTRIES {
        if r.read_exact(&mut header).is_err() {
            return false;
        }
        sink.inflated += 512;
        if header.iter().all(|&b| b == 0) {
            // The end (two blocks of zeros; one is enough to stop).
            return true;
        }
        // Its checksum: the header's bytes summed, the field as spaces.
        let sum: u64 = header
            .iter()
            .enumerate()
            .map(|(i, &b)| {
                if (148..156).contains(&i) {
                    32
                } else {
                    u64::from(b)
                }
            })
            .sum();
        if tar_number(&header[148..156]) != Some(sum) {
            return false;
        }
        let Some(size) = tar_number(&header[124..136]) else {
            return false;
        };
        // A size the 12-byte field can't hold in octal, written in base
        // 256, may be any u64: one that can't be padded is damage.
        let Some(padded) = size.checked_next_multiple_of(512) else {
            return false;
        };
        let kind = header[156];
        match kind {
            // GNU long name, and pax extended headers (their path=).
            b'L' | b'x' => {
                if size > MAX_NAME as u64 * 4 {
                    if !tar_take(r, padded, None, &mut sink.inflated) {
                        return false;
                    }
                    continue;
                }
                if !tar_take(r, padded, Some(&mut data), &mut sink.inflated) {
                    return false;
                }
                let body = &data[..size as usize];
                long_name = if kind == b'L' {
                    Some(tar_text(body))
                } else {
                    pax_path(body).or(long_name)
                };
                continue;
            }
            _ => {}
        }
        let name = long_name.take().unwrap_or_else(|| {
            let name = tar_text(&header[0..100]);
            let prefix = if &header[257..262] == b"ustar" {
                tar_text(&header[345..500])
            } else {
                String::new()
            };
            if prefix.is_empty() {
                name
            } else {
                format!("{prefix}/{name}")
            }
        });
        let regular = matches!(kind, b'0' | b'\0' | b'7');
        let wanted = regular && sink.name(&name) && size <= MAX_PART as u64 && size <= sink.budget;
        if wanted {
            if !tar_take(r, size, Some(&mut data), &mut sink.inflated) {
                return false;
            }
            let content = std::mem::take(&mut data);
            sink.contents(&content, &name);
            data = content;
            if !tar_take(r, padded - size, None, &mut sink.inflated) {
                return false;
            }
        } else if !tar_take(r, padded, None, &mut sink.inflated) {
            return false;
        }
        if sink.full() {
            return true;
        }
    }
    true
}

/// The `path` record of a pax extended header ("<len> path=<name>\n").
fn pax_path(body: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(body);
    text.lines().find_map(|line| {
        let (_, record) = line.split_once(' ')?;
        let path = record.strip_prefix("path=")?;
        (path.len() <= MAX_NAME).then(|| path.to_owned())
    })
}

fn tar(bytes: &[u8], sink: &mut Sink) {
    tar_stream(&mut &bytes[..], sink);
}

// Gzip.

/// The name a gzip member keeps of its file (FNAME), if any.
fn gzip_name(bytes: &[u8]) -> Option<String> {
    if bytes.get(..3)? != [0x1F, 0x8B, 8] {
        return None;
    }
    let flags = *bytes.get(3)?;
    let mut at = 10;
    if flags & 0x04 != 0 {
        at += 2 + u16_at(bytes, at)? as usize;
    }
    if flags & 0x08 == 0 {
        return None;
    }
    let rest = bytes.get(at..)?;
    let end = rest.iter().take(MAX_NAME).position(|&b| b == 0)?;
    Some(
        encoding_rs::WINDOWS_1252
            .decode_without_bom_handling(&rest[..end])
            .0
            .into_owned(),
    )
}

fn gzip(bytes: &[u8], name: &str, sink: &mut Sink) {
    if bytes.get(..2) != Some(&[0x1F, 0x8B]) {
        return;
    }
    // What it holds: as it was named inside, else the attachment's name
    // without `.gz` (a `.tgz` is a `.tar`).
    let lower = name.to_ascii_lowercase();
    let inner = gzip_name(bytes).unwrap_or_else(|| {
        if lower.ends_with(".tgz") {
            format!("{}.tar", &name[..name.len() - 4])
        } else if lower.ends_with(".gz") {
            name[..name.len() - 3].to_owned()
        } else {
            String::new()
        }
    });
    let mut decoder = flate2::read::MultiGzDecoder::new(bytes).take(MAX_SCANNED);
    // A tar inside, by its name or its first header's "ustar".
    let mut head = Vec::new();
    if (&mut decoder).take(512).read_to_end(&mut head).is_err() {
        return;
    }
    let is_tar = inner.to_ascii_lowercase().ends_with(".tar")
        || (head.len() == 512 && &head[257..262] == b"ustar");
    if is_tar {
        let mut whole = std::io::Cursor::new(head).chain(decoder);
        // What it named before any damage is kept.
        tar_stream(&mut whole, sink);
        return;
    }
    if !sink.name(&inner) {
        return;
    }
    let mut data = head;
    // Within what the archive's files may still inflate to, as a zip's.
    let most = sink.budget.min(MAX_PART as u64 + 1);
    let left = most.saturating_sub(data.len() as u64);
    let read = decoder.take(left).read_to_end(&mut data);
    sink.inflated += data.len() as u64;
    if read.is_err() || data.len() > MAX_PART || data.len() as u64 > sink.budget {
        sink.budget = sink.budget.saturating_sub(data.len() as u64);
        return;
    }
    sink.contents(&data, &inner);
}

// RAR.

/// The most headers of a RAR read.
const MAX_RAR_HEADERS: usize = 16_384;

/// A RAR 5 variable-length integer at `*at`, moving past it.
fn vint(b: &[u8], at: &mut usize) -> Option<u64> {
    let mut n = 0u64;
    for shift in (0..64).step_by(7) {
        let byte = *b.get(*at)?;
        *at += 1;
        n |= u64::from(byte & 0x7F) << shift;
        if byte & 0x80 == 0 {
            return Some(n);
        }
    }
    None
}

/// The names of a RAR's files (RAR 1.5–4 and RAR 5), from their headers;
/// none where its headers are encrypted.
fn rar(bytes: &[u8], sink: &mut Sink) {
    if bytes.starts_with(b"Rar!\x1A\x07\x01\x00") {
        rar5(bytes, sink);
    } else if bytes.starts_with(b"Rar!\x1A\x07\x00") {
        rar4(bytes, sink);
    }
}

fn rar5(b: &[u8], sink: &mut Sink) {
    let mut block = 8;
    for _ in 0..MAX_RAR_HEADERS {
        if sink.full() {
            return;
        }
        // CRC32, then the header's size (from its type on).
        let mut at = block + 4;
        let Some(size) = vint(b, &mut at).and_then(|s| usize::try_from(s).ok()) else {
            return;
        };
        let Some(end) = at.checked_add(size).filter(|&e| e <= b.len() && size > 0) else {
            return;
        };
        let (Some(kind), Some(flags)) = (vint(b, &mut at), vint(b, &mut at)) else {
            return;
        };
        if flags & 0x01 != 0 && vint(b, &mut at).is_none() {
            return;
        }
        let data = if flags & 0x02 != 0 {
            match vint(b, &mut at) {
                Some(d) => d,
                None => return,
            }
        } else {
            0
        };
        match kind {
            // File header: its flags, size, attributes, time and CRC
            // where flagged, compression, host, then its name.
            2 => {
                let parsed = (|| {
                    let file_flags = vint(b, &mut at)?;
                    vint(b, &mut at)?;
                    vint(b, &mut at)?;
                    if file_flags & 0x02 != 0 {
                        at += 4;
                    }
                    if file_flags & 0x04 != 0 {
                        at += 4;
                    }
                    vint(b, &mut at)?;
                    vint(b, &mut at)?;
                    let len = usize::try_from(vint(b, &mut at)?).ok()?;
                    let name = b.get(at..at.checked_add(len)?.min(end))?;
                    Some((
                        file_flags & 0x01 != 0,
                        String::from_utf8_lossy(name).into_owned(),
                    ))
                })();
                if let Some((dir, name)) = parsed
                    && !dir
                {
                    sink.name(&name.replace('\\', "/"));
                }
            }
            // Archive encryption header (the rest is encrypted), and the
            // end of the archive.
            4 | 5 => return,
            _ => {}
        }
        let Some(next) = usize::try_from(data).ok().and_then(|d| end.checked_add(d)) else {
            return;
        };
        if next <= block {
            return;
        }
        block = next;
    }
}

fn rar4(b: &[u8], sink: &mut Sink) {
    let mut block = 7;
    for _ in 0..MAX_RAR_HEADERS {
        if sink.full() {
            return;
        }
        let (Some(&kind), Some(flags), Some(size)) =
            (b.get(block + 2), u16_at(b, block + 3), u16_at(b, block + 5))
        else {
            return;
        };
        let size = usize::from(size);
        if size < 7 {
            return;
        }
        let mut added = if flags & 0x8000 != 0 {
            u64::from(u32_at(b, block + 7).unwrap_or(0))
        } else {
            0
        };
        match kind {
            // Main header: encrypted headers (-hp) hide everything after.
            0x73 if flags & 0x0080 != 0 => return,
            // File header.
            0x74 => {
                let Some(pack) = u32_at(b, block + 7) else {
                    return;
                };
                let Some(name_len) = u16_at(b, block + 26) else {
                    return;
                };
                let mut name_at = block + 32;
                added = u64::from(pack);
                if flags & 0x0100 != 0 {
                    let high = u32_at(b, block + 32).unwrap_or(0);
                    added |= u64::from(high) << 32;
                    name_at += 8;
                }
                let Some(raw) = b.get(name_at..name_at + usize::from(name_len)) else {
                    return;
                };
                // Unicode names keep an ASCII form first, ended by a NUL.
                let raw = match raw.iter().position(|&c| c == 0) {
                    Some(n) if flags & 0x0200 != 0 => &raw[..n],
                    _ => raw,
                };
                let name = match std::str::from_utf8(raw) {
                    Ok(n) => n.to_owned(),
                    Err(_) => raw.iter().map(|&c| cp437(c)).collect(),
                };
                if flags & 0x00E0 != 0x00E0 {
                    sink.name(&name.replace('\\', "/"));
                }
            }
            0x7B => return,
            _ => {}
        }
        let Some(next) = usize::try_from(added)
            .ok()
            .and_then(|a| block.checked_add(size)?.checked_add(a))
        else {
            return;
        };
        block = next;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read_text(bytes: &[u8], name: &str) -> String {
        format!("[{name}: {}]", String::from_utf8_lossy(bytes))
    }

    fn tar_entry(name: &str, data: &[u8], kind: u8) -> Vec<u8> {
        let mut h = [0u8; 512];
        h[..name.len().min(100)].copy_from_slice(&name.as_bytes()[..name.len().min(100)]);
        h[100..107].copy_from_slice(b"0000644");
        h[124..135].copy_from_slice(format!("{:011o}", data.len()).as_bytes());
        h[156] = kind;
        h[257..263].copy_from_slice(b"ustar\0");
        h[148..156].copy_from_slice(b"        ");
        let sum: u32 = h.iter().map(|&b| u32::from(b)).sum();
        h[148..155].copy_from_slice(format!("{sum:06o}\0").as_bytes());
        let mut out = h.to_vec();
        out.extend(data);
        out.resize(out.len().div_ceil(512) * 512, 0);
        out
    }

    /// A size in base 256 that can't be padded to a block is damage, not
    /// a panic (or a wrap to nothing, misreading what follows).
    #[test]
    fn tar_sizes_past_any_block_are_damage() {
        let mut t = tar_entry("huge.bin", b"", b'0');
        let mut size = [0u8; 12];
        size[0] = 0x80;
        size[4..].fill(0xFF);
        t[124..136].copy_from_slice(&size);
        t[148..156].copy_from_slice(b"        ");
        let sum: u32 = t[..512].iter().map(|&b| u32::from(b)).sum();
        t[148..155].copy_from_slice(format!("{sum:06o}\0").as_bytes());
        t.extend(tar_entry("after.txt", b"never read", b'0'));
        let text = archive_text(&t, Archive::Tar, "a.tar", 1 << 20, u64::MAX, &mut read_text).0;
        assert!(!text.contains("never read"), "{text}");
    }

    /// A gzipped file's inflating counts against the archive's allowance.
    #[test]
    fn gzipped_files_take_from_the_allowance() {
        use std::io::Write as _;
        let mut z = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        z.write_all(&vec![b'a'; 4 << 20]).unwrap();
        let gz = z.finish().unwrap();
        let (_, inflated) = archive_text(
            &gz,
            Archive::Gzip,
            "notes.txt.gz",
            1 << 20,
            1 << 20,
            &mut read_text,
        );
        assert!(inflated <= (1 << 20) + 1, "{inflated}");
    }

    #[test]
    fn tar_names_and_texts() {
        let long = format!("{}/minutes.txt", "deep".repeat(40));
        let mut t = tar_entry("docs/", b"", b'5');
        t.extend(tar_entry("docs/notes.txt", b"Board meeting", b'0'));
        t.extend(tar_entry(
            "././@LongLink",
            format!("{long}\0").as_bytes(),
            b'L',
        ));
        t.extend(tar_entry("ignored", b"Agenda", b'0'));
        t.extend(tar_entry("docs/photo.jpg", &[0xFF, 0xD8], b'0'));
        t.extend([0u8; 1024]);
        let text = archive_text(&t, Archive::Tar, "a.tar", 1 << 20, u64::MAX, &mut read_text).0;
        assert_eq!(
            text,
            format!(
                "docs/notes.txt\n{long}\ndocs/photo.jpg\n[docs/notes.txt: Board meeting]\n[{long}: Agenda]"
            )
        );
        // Compressed, with its name in the gzip header or not.
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        std::io::Write::write_all(&mut gz, &t).unwrap();
        let tgz = gz.finish().unwrap();
        let text = archive_text(
            &tgz,
            Archive::Gzip,
            "backup.tgz",
            1 << 20,
            u64::MAX,
            &mut read_text,
        )
        .0;
        assert!(text.starts_with("docs/notes.txt\n"), "{text}");
        // A damaged header stops the walk.
        let mut bad = tar_entry("a.txt", b"x", b'0');
        bad[148] = b'7';
        assert_eq!(
            archive_text(
                &bad,
                Archive::Tar,
                "a.tar",
                1 << 20,
                u64::MAX,
                &mut read_text
            )
            .0,
            ""
        );
    }

    #[test]
    fn one_file_gzipped() {
        let mut gz = flate2::GzBuilder::new()
            .filename("report.csv")
            .write(Vec::new(), flate2::Compression::default());
        std::io::Write::write_all(&mut gz, b"region,total").unwrap();
        let data = gz.finish().unwrap();
        assert_eq!(
            archive_text(
                &data,
                Archive::Gzip,
                "x.gz",
                1 << 20,
                u64::MAX,
                &mut read_text
            )
            .0,
            "report.csv\n[report.csv: region,total]"
        );
    }

    #[test]
    fn rar_names() {
        // RAR 5: a main header, two files (one a folder), the end.
        let mut r = b"Rar!\x1A\x07\x01\x00".to_vec();
        let header = |body: &[u8], data: &[u8]| {
            let mut h = vec![0, 0, 0, 0, body.len() as u8];
            h.extend(body);
            h.extend(data);
            h
        };
        r.extend(header(&[1, 0, 0], &[]));
        // Type, flags (data follows), the data's size, then the file's
        // fields.
        let file = |name: &str, dir: bool, data: u8| {
            let mut body = vec![
                2,
                0x02,
                data,
                if dir { 1 } else { 0 },
                3,
                0,
                0,
                0,
                name.len() as u8,
            ];
            body.extend(name.as_bytes());
            body
        };
        r.extend(header(&file("docs\\contract.pdf", false, 3), b"xyz"));
        r.extend(header(&file("docs", true, 0), &[]));
        r.extend(header(&file("Año.txt", false, 0), &[]));
        r.extend(header(&[5, 0, 0], &[]));
        r.extend(header(&file("after-end.txt", false, 0), &[]));
        let text = archive_text(&r, Archive::Rar, "a.rar", 1 << 20, u64::MAX, &mut read_text).0;
        assert_eq!(text, "docs/contract.pdf\nAño.txt");
        // RAR 4: a file header, its data, then one with encrypted headers
        // naming nothing.
        let mut r4 = b"Rar!\x1A\x07\x00".to_vec();
        r4.extend([0, 0, 0x73, 0, 0, 13, 0, 0, 0, 0, 0, 0, 0]);
        let name = b"plan.docx";
        let mut fh = vec![0, 0, 0x74, 0x00, 0x80];
        fh.extend(((32 + name.len()) as u16).to_le_bytes());
        fh.extend(4u32.to_le_bytes());
        fh.extend([0u8; 15]);
        fh.extend((name.len() as u16).to_le_bytes());
        fh.extend([0u8; 4]);
        fh.extend(name);
        fh.extend(b"DATA");
        r4.extend(fh);
        r4.extend([0, 0, 0x7B, 0, 0, 7, 0]);
        let text = archive_text(
            &r4,
            Archive::Rar,
            "a.rar",
            1 << 20,
            u64::MAX,
            &mut read_text,
        )
        .0;
        assert_eq!(text, "plan.docx");
        let mut locked = b"Rar!\x1A\x07\x00".to_vec();
        locked.extend([0, 0, 0x73, 0x80, 0, 13, 0, 0, 0, 0, 0, 0, 0]);
        locked.extend(&r4[20..]);
        assert_eq!(
            archive_text(
                &locked,
                Archive::Rar,
                "a.rar",
                1 << 20,
                u64::MAX,
                &mut read_text
            )
            .0,
            ""
        );
        // Truncated and looping input ends.
        for cut in 0..r.len() {
            let _ = archive_text(
                &r[..cut],
                Archive::Rar,
                "a.rar",
                1 << 20,
                u64::MAX,
                &mut read_text,
            );
        }
    }

    #[test]
    fn zip_names_in_their_encodings() {
        // Code page 437 (no UTF-8 flag, not valid UTF-8).
        assert_eq!(zip_name(b"Caf\x82.txt", 0, &[]), "Café.txt");
        assert_eq!(zip_name("Café.txt".as_bytes(), 0x0800, &[]), "Café.txt");
        // Info-ZIP's Unicode path, for the name it was written for.
        let raw = b"Caf\x82.txt";
        let mut crc = flate2::Crc::new();
        crc.update(raw);
        let mut extra = 0x7075u16.to_le_bytes().to_vec();
        let utf8 = "Café ünï.txt".as_bytes();
        extra.extend(((5 + utf8.len()) as u16).to_le_bytes());
        extra.push(1);
        extra.extend(crc.sum().to_le_bytes());
        extra.extend(utf8);
        assert_eq!(zip_name(raw, 0, &extra), "Café ünï.txt");
        assert_eq!(zip_name(b"other\x82", 0, &extra), "other\u{e9}");
    }
}
