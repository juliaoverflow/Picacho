//! Files sent from a Mac in a wrapping of their own: AppleDouble and
//! AppleSingle (RFC 1740), BinHex (RFC 1741) and MacBinary. A message's reader sees
//! each as one file, its data fork, under its own name; the resource fork,
//! of use to classic Mac apps alone, isn't listed.
//!
//! `Forks` says which of a message's leaves are such, and gives the leaf
//! that stands in for one: a MIME part made here, so what reads a part
//! (`mime::with_part`, the listing, the search index) needn't know. Leaves
//! keep their numbers. What can't be decoded is listed as it came.
//!
//! A part sent in uuencode (`uuencode::decoded_part`) has one in its place
//! the same way.
use super::{applefile::AppleFile, binhex, decoded_size, macbinary, strip, uuencode};
use mailparse::{MailHeaderMap as _, ParsedMail};
use std::collections::HashMap;

/// The largest file unwrapped; a larger one stays as it came. BinHex writes
/// up to 255 bytes for three, so its text's size says little.
pub(super) const MAX_DATA: usize = 100 * 1024 * 1024;
/// The most a message's BinHex files are decoded to in all, by the sizes
/// they give: those past it stay as they came.
pub(super) const MAX_DECODED: usize = if cfg!(test) { 1024 * 1024 } else { MAX_DATA };

/// The data fork of a Mac file, and what its wrapping says of it.
pub(super) struct File {
    pub name: String,
    /// The Finder's type code (`PDF `, `TEXT`).
    pub kind: Option<[u8; 4]>,
    pub data: Vec<u8>,
}

/// A name a Mac wrote: UTF-8 where it is, else Mac OS Roman. Macs allowed
/// `/` in names, where it would be read as a folder here.
pub(super) fn mac_name(bytes: &[u8]) -> String {
    let bytes = &bytes[..bytes.len().min(1024)];
    match std::str::from_utf8(bytes) {
        Ok(name) => name.to_owned(),
        Err(_) => encoding_rs::MACINTOSH.decode(bytes).0.into_owned(),
    }
    .chars()
    .filter(|c| !c.is_control())
    .map(|c| if c == '/' { '_' } else { c })
    .collect()
}

fn is_binhex(mime: &str, name: &str) -> bool {
    // By its name whatever its type: `.sit.hqx` was often sent as StuffIt.
    name.rsplit_once('.')
        .is_some_and(|(_, ext)| ext.eq_ignore_ascii_case("hqx"))
        || [
            "application/mac-binhex40",
            "application/mac-binhex",
            "application/binhex",
            "application/binhex4",
            "application/x-binhex40",
            "application/x-mac-binhex40",
        ]
        .iter()
        .any(|m| mime.trim().eq_ignore_ascii_case(m))
}

fn is_applefile(mime: &str) -> bool {
    ["application/applefile", "application/x-applefile"]
        .iter()
        .any(|m| mime.trim().eq_ignore_ascii_case(m))
}

fn is_macbinary(mime: &str) -> bool {
    ["application/macbinary", "application/x-macbinary"]
        .iter()
        .any(|m| mime.trim().eq_ignore_ascii_case(m))
}

/// Whether a part listed as `mime` and `name` may be a Mac's wrapping, so
/// that what it holds is only known once it's read.
pub(crate) fn wrapped(mime: &str, name: &str) -> bool {
    is_applefile(mime) || is_macbinary(mime) || is_binhex(mime, name)
}

/// The type of the wrapping `bytes` are in, told by what they start with.
pub(super) fn wrapping_of(bytes: &[u8]) -> Option<&'static str> {
    if AppleFile::read(bytes).is_some() {
        Some("application/applefile")
    } else if macbinary::read(bytes).is_some() {
        Some("application/x-macbinary")
    } else if binhex::starts(bytes) {
        Some("application/mac-binhex40")
    } else {
        None
    }
}

/// The name in an AppleDouble header (`Some(None)`: it gives none); `None`
/// where `bytes` aren't one.
pub(crate) fn header_name(bytes: &[u8]) -> Option<Option<String>> {
    AppleFile::read(bytes)
        .filter(AppleFile::is_header)
        .map(|header| header.name())
}

fn name_of(part: &ParsedMail<'_>) -> Option<String> {
    part.get_content_disposition()
        .params
        .get("filename")
        .or_else(|| part.ctype.params.get("name"))
        .filter(|name| !name.trim().is_empty())
        .cloned()
}

/// What a leaf is to its multipart/appledouble.
enum Fork {
    /// The header, holding the resource fork.
    Header,
    /// The data fork, where its own part doesn't name it: its name.
    Data(Option<String>),
}

/// The Mac files among a message's leaves (see the module's note).
#[derive(Default)]
pub(crate) struct Forks {
    /// By the leaf's address, only ever compared.
    doubles: HashMap<*const (), Fork>,
    /// Each AppleDouble's data fork and header, by address.
    headers: HashMap<*const (), *const ()>,
    /// What each BinHex file that is decoded says it holds, by address.
    decoded: HashMap<*const (), usize>,
}

fn address(part: &ParsedMail<'_>) -> *const () {
    std::ptr::from_ref(part).cast()
}

impl Forks {
    pub(crate) fn of(root: &ParsedMail<'_>) -> Self {
        Self::within(root, MAX_DECODED)
    }
    /// `of`, for a message whose BinHex files may take `left` bytes more.
    pub(super) fn within(root: &ParsedMail<'_>, mut left: usize) -> Self {
        let mut out = Self::default();
        out.find(root);
        let mut leaves = Vec::new();
        super::collect_leaves(root, &mut leaves);
        for leaf in leaves {
            if is_binhex(&leaf.ctype.mimetype, &name_of(leaf).unwrap_or_default())
                && let Ok(text) = leaf.get_body_raw()
                && let Some(size) = binhex::size(&text)
                && size <= left
            {
                left -= size;
                out.decoded.insert(address(leaf), size);
            }
        }
        out
    }
    /// `decodes`, of all of them.
    pub(super) fn total(&self) -> usize {
        self.decoded.values().sum()
    }
    /// How many bytes giving the file `leaf` stands for decodes to beyond
    /// its own: BinHex's, which writes repeated bytes in next to nothing.
    pub(crate) fn decodes(&self, leaf: &ParsedMail<'_>) -> usize {
        self.decoded.get(&address(leaf)).copied().unwrap_or(0)
    }
    fn find(&mut self, part: &ParsedMail<'_>) {
        if part
            .ctype
            .mimetype
            .eq_ignore_ascii_case("multipart/appledouble")
        {
            self.double(part);
        }
        for inner in &part.subparts {
            self.find(inner);
        }
    }
    fn double(&mut self, part: &ParsedMail<'_>) {
        let [a, b] = part.subparts.as_slice() else {
            return;
        };
        // RFC 1740 §4 has the header first.
        let (header, data) = match (
            is_applefile(&a.ctype.mimetype),
            is_applefile(&b.ctype.mimetype),
        ) {
            (true, false) => (a, b),
            (false, true) => (b, a),
            _ => return,
        };
        if !header.subparts.is_empty() || !data.subparts.is_empty() {
            return;
        }
        let removed = strip::is_removed(&data.ctype.mimetype);
        if !removed && decoded_size(data) == 0 {
            return;
        }
        let Ok(bytes) = header.get_body_raw() else {
            return;
        };
        let Some(read) = AppleFile::read(&bytes).filter(AppleFile::is_header) else {
            return;
        };
        self.doubles.insert(address(header), Fork::Header);
        self.headers.insert(address(data), address(header));
        if !removed && name_of(data).is_none() {
            let name = name_of(part)
                .or_else(|| read.name())
                .or_else(|| name_of(header));
            // Text nobody named is the message's own.
            if name.is_some() || !data.ctype.mimetype.starts_with("text/") {
                self.doubles.insert(address(data), Fork::Data(name));
            }
        }
    }
    /// Whether `leaf` is an AppleDouble's header, which isn't listed.
    pub(crate) fn hides(&self, leaf: &ParsedMail<'_>) -> bool {
        matches!(self.doubles.get(&address(leaf)), Some(Fork::Header))
    }
    /// The AppleDouble header that comes with `data`, of `leaves`.
    pub(crate) fn header_of<'l, 'a>(
        &self,
        data: &ParsedMail<'_>,
        leaves: &[&'l ParsedMail<'a>],
    ) -> Option<&'l ParsedMail<'a>> {
        let header = *self.headers.get(&address(data))?;
        leaves.iter().copied().find(|l| address(l) == header)
    }
    /// Whether the file `leaf` stands for, of `leaves`, has a resource fork
    /// with something in it, which isn't in what's given for it.
    pub(super) fn has_resources(&self, leaf: &ParsedMail<'_>, leaves: &[&ParsedMail<'_>]) -> bool {
        if let Some(decoded) = uuencode::decoded_part(leaf) {
            return mailparse::parse_mail(&decoded).is_ok_and(|part| resources_in(&part));
        }
        self.header_of(leaf, leaves).is_some_and(resources_in) || resources_in(leaf)
    }
    /// The source of the part that stands in for `leaf`, where one does.
    pub(crate) fn stand_in(&self, leaf: &ParsedMail<'_>) -> Option<Vec<u8>> {
        if let Some(decoded) = uuencode::decoded_part(leaf) {
            let part = mailparse::parse_mail(&decoded).ok()?;
            let unwrapped = unwrapped_part(&part, false);
            return unwrapped.or(Some(decoded));
        }
        if let Some(Fork::Data(name)) = self.doubles.get(&address(leaf)) {
            let mut out = disposition(name.as_deref());
            out.extend_from_slice(leaf.raw_bytes);
            return Some(out);
        }
        if self.hides(leaf) {
            return None;
        }
        unwrapped_part(leaf, self.decoded.contains_key(&address(leaf)))
    }
    /// Calls `f` with `leaf`, or the part that stands in for it.
    pub(crate) fn with<R>(&self, leaf: &ParsedMail<'_>, f: impl FnOnce(&ParsedMail<'_>) -> R) -> R {
        if let Some(source) = self.stand_in(leaf)
            && let Ok(part) = mailparse::parse_mail(&source)
        {
            return f(&part);
        }
        f(leaf)
    }
}

/// The part for the file `leaf` holds in a Mac's wrapping, in BinHex only
/// if `binhex` says so (`Forks::decoded`).
fn unwrapped_part(leaf: &ParsedMail<'_>, binhex: bool) -> Option<Vec<u8>> {
    let mut file = unwrapped(leaf, binhex)?;
    let name = Some(file.name.trim())
        .filter(|n| !n.is_empty())
        .map(str::to_owned)
        .or_else(|| name_of(leaf).map(|n| without_hqx(&n)));
    let mime = mime_of(name.as_deref().unwrap_or_default(), file.kind);
    let mut out = disposition(name.as_deref());
    out.extend_from_slice(format!("Content-Type: {mime}\r\n").as_bytes());
    // What the HTML shows it by.
    for header in ["Content-ID", "Content-Location"] {
        if let Some(value) = leaf.headers.get_first_value(header) {
            let value: String = value.chars().filter(|c| !c.is_control()).collect();
            out.extend_from_slice(format!("{header}: {value}\r\n").as_bytes());
        }
    }
    out.extend_from_slice(b"Content-Transfer-Encoding: binary\r\n\r\n");
    // Put before the data where it is, not copied beside it.
    file.data.splice(0..0, out);
    Some(file.data)
}

fn resources_in(leaf: &ParsedMail<'_>) -> bool {
    let mime = &leaf.ctype.mimetype;
    let has: fn(&[u8]) -> bool = if is_applefile(mime) {
        |bytes| AppleFile::read(bytes).is_some_and(|f| f.resources)
    } else if is_macbinary(mime) {
        |bytes| macbinary::read(bytes).is_some_and(|f| f.resources > 0)
    } else if is_binhex(mime, &name_of(leaf).unwrap_or_default()) {
        binhex::has_resources
    } else {
        return false;
    };
    leaf.get_body_raw().is_ok_and(|bytes| has(&bytes))
}

/// The file a leaf holds in BinHex, AppleSingle or MacBinary.
fn unwrapped(leaf: &ParsedMail<'_>, binhex: bool) -> Option<File> {
    let mime = &leaf.ctype.mimetype;
    if is_applefile(mime) {
        return AppleFile::read(&leaf.get_body_raw().ok()?)?.file();
    }
    if is_macbinary(mime) {
        let bytes = leaf.get_body_raw().ok()?;
        let file = macbinary::read(&bytes).filter(|f| f.data.len() <= MAX_DATA)?;
        return Some(File {
            name: file.name,
            kind: Some(file.kind),
            data: file.data.to_vec(),
        });
    }
    if binhex && is_binhex(mime, &name_of(leaf).unwrap_or_default()) {
        return binhex::decode(&leaf.get_body_raw().ok()?);
    }
    None
}

pub(crate) fn without_hqx(name: &str) -> String {
    match name.rsplit_once('.') {
        Some((stem, ext)) if ext.eq_ignore_ascii_case("hqx") && !stem.is_empty() => stem,
        _ => name,
    }
    .to_owned()
}

/// A Content-Disposition naming a file, percent-encoded (RFC 2231) so that
/// nothing in the name can end the line, and it's read back as it was.
pub(super) fn disposition(name: Option<&str>) -> Vec<u8> {
    let mut out = b"Content-Disposition: attachment".to_vec();
    if let Some(name) = name {
        out.extend_from_slice(b"; filename*=UTF-8''");
        out.extend_from_slice(
            percent_encoding::utf8_percent_encode(name, percent_encoding::NON_ALPHANUMERIC)
                .to_string()
                .as_bytes(),
        );
    }
    out.extend_from_slice(b"\r\n");
    out
}

/// A file's type by its name, else by the Finder's code for it: Mac files
/// often had no extension.
pub(super) fn mime_of(name: &str, kind: Option<[u8; 4]>) -> String {
    if let Some(guess) = new_mime_guess::from_path(name).first() {
        return guess.essence_str().to_owned();
    }
    match &kind.unwrap_or_default() {
        b"PDF " => "application/pdf",
        b"TEXT" | b"ttro" => "text/plain",
        b"JPEG" => "image/jpeg",
        b"GIFf" => "image/gif",
        b"PNGf" => "image/png",
        b"TIFF" => "image/tiff",
        b"BMPf" => "image/bmp",
        b"W6BN" | b"W8BN" | b"WDBN" => "application/msword",
        b"XLS5" | b"XLS8" | b"XLS " => "application/vnd.ms-excel",
        b"PPT3" | b"SLD3" | b"SLD8" => "application/vnd.ms-powerpoint",
        b"RTF " => "application/rtf",
        b"ZIP " => "application/zip",
        b"SITD" | b"SIT!" | b"SIT5" => "application/x-stuffit",
        _ => "application/octet-stream",
    }
    .to_owned()
}

#[cfg(test)]
#[path = "mac_tests.rs"]
pub(crate) mod tests;
