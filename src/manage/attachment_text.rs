//! The text of a message's attachments, for the local full-text index
//! (`Store::index_attachments`): text files (plain text, CSV, Markdown,
//! calendars, contacts, JSON, XML…), HTML, Rich Text (`.rtf`), attached
//! emails, PDFs, office documents (Word, Excel and PowerPoint's
//! .docx/.xlsx/.pptx and their 97–2003 .doc/.xls/.ppt, and OpenDocument's
//! .odt/.ods/.odp), and archives (.zip, .tar, .tar.gz/.tgz, .gz and .rar:
//! the names of the files inside, and the text of those read as above; a
//! RAR's are only named).
//! Attachments' names are taken too. With OCR on (`manage::ocr`, which
//! needs Tesseract), pictures and PDFs that are scans are read as well.
//!
//! What can't be read adds nothing beyond its name: encrypted mail (its
//! text is only ever held in memory, never in the index), encrypted
//! documents and archive entries, archives inside archives (named, not
//! opened), 7-Zip archives (whose names are LZMA-compressed), and, without
//! OCR, pictures.
//! Damaged files give what can be read of them. Text is only for finding
//! the message: words in order, not laid out as shown.
mod archive;
mod legacy;
mod pictures;
mod rtf;

use crate::manage::ocr;
use crate::sync::mime::{collect_leaves, decode_entities, html_to_text};
use archive::{Archive, zip_entries, zip_read};
use legacy::Legacy;
use mailparse::MailHeaderMap;
use std::io::Read;
use std::time::Duration;
use web_time::Instant;

pub(crate) use rtf::{code_page, rtf_html, rtf_text};

/// The version of what is read: text read by an earlier one (which read
/// fewer kinds of file) is read again (`Store::index_attachments`).
pub const READER: i64 = 2;

/// The most text kept of one message's attachments, and of one attachment.
const MAX_TEXT: usize = 4 << 20;
const MAX_PART_TEXT: usize = 1 << 20;
/// Attachments larger than this (decoded) aren't read.
const MAX_PART: usize = 25 << 20;
/// The most a file inside an office document or archive, or a PDF stream,
/// may inflate to.
const MAX_INFLATED: u64 = 32 << 20;
/// The most one office document, archive or PDF may inflate to in all, its
/// files or streams together: a zip's entries can all name the same
/// deflated data, and a file that yields no text never reaches
/// `MAX_PART_TEXT`.
const MAX_DOCUMENT_INFLATED: u64 = 64 << 20;
/// The most entries of a zip's directory read, and streams of a PDF.
const MAX_ZIP_ENTRIES: usize = 4096;
const MAX_PDF_STREAMS: usize = 20_000;
/// The most codes all of a PDF's ToUnicode maps may name, and the longest
/// text (in hex digits) one code may stand for: a `bfrange` line of a few
/// bytes names up to 65,536 codes, each with its own copy of the text.
const MAX_CMAP_ENTRIES: usize = 65_536;
const MAX_CMAP_HEX: usize = 64;
/// How deep attached emails are read into (an email in an email…).
const MAX_DEPTH: usize = 3;
/// The most strings a PDF content stream may draw before its next
/// operator: a stream of nothing but `(a)(a)(a)…` would otherwise keep
/// millions of them.
const MAX_PENDING: usize = 4096;
/// What OCR may take of one message's (or one attachment's) reading: how
/// many pictures, how long in all, and how long one picture.
const MAX_OCR_PICTURES: usize = 16;
const OCR_TIME: Duration = Duration::from_secs(120);
const OCR_PICTURE_TIME: Duration = Duration::from_secs(40);
/// A PDF with less text than this (letters and digits) for each of its
/// images that is a page is a scan, read with OCR.
const SCAN_TEXT_PER_PAGE: usize = 200;
/// The most one message's attachments may inflate to in all (each office
/// document, archive and PDF within `MAX_DOCUMENT_INFLATED`): a message of
/// many small zip bombs would otherwise inflate each.
const MAX_MESSAGE_INFLATED: u64 = 512 << 20;

/// Whether a part is too large to read: its encoded size, before any of it
/// is decoded. Decoding never makes a part larger (base64 is a third
/// larger encoded, with line breaks a little more).
fn too_large(part: &mailparse::ParsedMail) -> bool {
    part.raw_bytes.len() > MAX_PART + MAX_PART / 2
}

/// Whether some attachments were pictures (or scanned PDFs), and whether
/// they were read with OCR.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Pictures {
    /// None.
    #[default]
    None,
    /// Some, not read: OCR was off.
    Unread,
    /// Some, read with OCR.
    Read,
}

/// What was read of a message's attachments.
#[derive(Debug, Default)]
pub struct Extracted {
    pub text: String,
    pub pictures: Pictures,
}

/// How reading goes: OCR (if on), what it may still take, and whether
/// there were pictures.
struct Reading<'a> {
    ocr: Option<&'a ocr::Engine>,
    pictures_left: usize,
    deadline: Instant,
    pictures: Pictures,
    /// What attachments may still inflate to (`MAX_MESSAGE_INFLATED`).
    inflate: u64,
    /// Inside an archive: its pictures aren't read, nor noted as unread
    /// (OCR is for what was sent to be read).
    in_archive: usize,
    /// The next message read is what a part held (`mime::inside`).
    packed: bool,
}

impl<'a> Reading<'a> {
    fn new(ocr: Option<&'a ocr::Engine>) -> Self {
        Self {
            ocr,
            pictures_left: MAX_OCR_PICTURES,
            deadline: Instant::now() + OCR_TIME,
            pictures: Pictures::None,
            inflate: MAX_MESSAGE_INFLATED,
            in_archive: 0,
            packed: false,
        }
    }
    /// Notes a picture to read; whether to read it (OCR on, and within
    /// what it may take).
    fn picture(&mut self) -> bool {
        if self.in_archive > 0 {
            return false;
        }
        match self.ocr {
            Some(_) => {
                self.pictures = Pictures::Read;
                self.pictures_left > 0 && Instant::now() < self.deadline
            }
            None => {
                self.pictures = self.pictures.max(Pictures::Unread);
                false
            }
        }
    }
    /// The text in `g`, read with OCR.
    fn read(&mut self, g: pictures::Gray) -> String {
        let Some(engine) = self.ocr else {
            return String::new();
        };
        if self.pictures_left == 0 {
            return String::new();
        }
        let left = self.deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return String::new();
        }
        let Some(g) = pictures::for_ocr(g) else {
            return String::new();
        };
        self.pictures_left -= 1;
        engine
            .read(&g.pixels, g.width, g.height, left.min(OCR_PICTURE_TIME))
            .unwrap_or_default()
    }
}

/// The text of the attachments in `raw` (a message's source), names
/// first, one attachment after another; pictures and scans read with
/// `ocr`, where given.
pub fn extract(raw: &[u8], ocr: Option<&ocr::Engine>) -> Extracted {
    let mut out = String::new();
    let mut reading = Reading::new(ocr);
    message(raw, 0, false, &mut out, &mut reading);
    truncate(&mut out, MAX_TEXT);
    Extracted {
        text: out,
        pictures: reading.pictures,
    }
}

/// Whether the text of an attachment of this type and name is read into
/// the index: what a search of attachments' words can find in it.
/// Pictures' only with OCR on.
pub fn readable(mime: &str, name: &str) -> bool {
    match kind(&mime.to_ascii_lowercase(), name) {
        Kind::None => false,
        Kind::Image => ocr::is_on(),
        _ => true,
    }
}

/// Whether an attachment is plain text as the index reads it (text files,
/// CSV, Markdown, calendars, contacts, JSON, XML…).
pub fn is_text(mime: &str, name: &str) -> bool {
    kind(&mime.to_ascii_lowercase(), name) == Kind::Text
}

/// Whether an attachment is a document whose text `part_text` reads out of
/// it: HTML, Rich Text, office documents (Word, Excel, PowerPoint, 97–2003
/// and OpenDocument), and archives (the names of their files, and those
/// files' text). Not plain text, PDFs, pictures or emails.
pub fn is_document(mime: &str, name: &str) -> bool {
    matches!(
        kind(&mime.to_ascii_lowercase(), name),
        Kind::Html | Kind::Rtf | Kind::Office(_) | Kind::Legacy(_) | Kind::Archive(_)
    )
}

/// Whether an attachment listed as `mime` and `name` may hold what a
/// reader before `READER` didn't read (a kind it didn't know, or an email
/// or archive that may hold one), and whether it may be a picture or a
/// scan: for text read before, which is read again only where it may
/// change.
pub fn read_differently(mime: &str, name: &str) -> (bool, bool) {
    let k = kind(&mime.to_ascii_lowercase(), name);
    (
        crate::sync::mime::tnef::is_tnef_named(mime, name)
            || matches!(
                k,
                Kind::Rtf | Kind::Legacy(_) | Kind::Archive(_) | Kind::Email
            ),
        matches!(k, Kind::Image | Kind::Pdf),
    )
}

/// The text of one attachment, from its decoded `bytes`, as the index
/// reads it (up to `MAX_PART_TEXT`): for previewing an attachment without
/// opening it. Empty for what can't be read.
pub fn part_text(bytes: &[u8], mime: &str, name: &str, ocr: Option<&ocr::Engine>) -> String {
    if bytes.len() > MAX_PART {
        return String::new();
    }
    let mut reading = Reading::new(ocr);
    let mut text = read_as(
        bytes,
        kind(&mime.to_ascii_lowercase(), name),
        name,
        0,
        &mut reading,
    );
    truncate(&mut text, MAX_PART_TEXT);
    text
}

/// The text of `bytes`, read as `kind` (named `name`, in an email `depth`
/// deep).
fn read_as(bytes: &[u8], as_kind: Kind, name: &str, depth: usize, reading: &mut Reading) -> String {
    let rtf = |b: &[u8]| rtf::rtf_text(b, MAX_PART_TEXT);
    match as_kind {
        Kind::Text => decode_text(bytes),
        Kind::Html => html_to_text(&decode_text(bytes)),
        Kind::Email => email_text(bytes, depth, reading),
        Kind::Pdf => pdf_read(bytes, reading),
        Kind::Rtf => rtf(bytes),
        // Named for one kind, written as another: by what it is.
        Kind::Office(entries) if crate::sync::msg::is_msg(bytes) => {
            let which = if entries == EXCEL {
                Legacy::Excel
            } else if entries == POWERPOINT {
                Legacy::PowerPoint
            } else {
                Legacy::Word
            };
            legacy::legacy_text(bytes, which, MAX_PART_TEXT)
        }
        Kind::Office(_) if bytes.starts_with(b"{\\rtf") => rtf(bytes),
        Kind::Office(entries) => office_text(bytes, entries, &mut reading.inflate),
        Kind::Legacy(_) if bytes.starts_with(b"{\\rtf") => rtf(bytes),
        Kind::Legacy(which) if bytes.starts_with(b"PK\x03\x04") => office_text(
            bytes,
            match which {
                Legacy::Word => WORD,
                Legacy::Excel => EXCEL,
                Legacy::PowerPoint => POWERPOINT,
            },
            &mut reading.inflate,
        ),
        Kind::Legacy(which) => legacy::legacy_text(bytes, which, MAX_PART_TEXT),
        Kind::Archive(which) => {
            if depth >= MAX_DEPTH || reading.inflate == 0 {
                return String::new();
            }
            let budget = MAX_DOCUMENT_INFLATED.min(reading.inflate);
            reading.in_archive += 1;
            // Files inside: read as attachments are, a level deeper (an
            // email in a zip in an email… ends), pictures not read, and
            // archives only named.
            let (text, inflated) = archive::archive_text(
                bytes,
                which,
                name,
                MAX_PART_TEXT,
                budget,
                &mut |inner, inner_name| {
                    read_as(inner, kind("", inner_name), inner_name, depth + 1, reading)
                },
            );
            reading.in_archive -= 1;
            reading.inflate = reading.inflate.saturating_sub(inflated);
            text
        }
        Kind::Image => {
            if !reading.picture() {
                return String::new();
            }
            match pictures::decode_picture(bytes) {
                Some(g) => reading.read(g),
                None => String::new(),
            }
        }
        Kind::None => String::new(),
    }
}

/// Text without its MIME part's charset: UTF-16 or UTF-8 by its byte
/// order mark, else UTF-8 (what isn't, replaced).
fn decode_text(bytes: &[u8]) -> String {
    match encoding_rs::Encoding::for_bom(bytes) {
        Some((encoding, _)) => encoding.decode_with_bom_removal(bytes).0.into_owned(),
        None => String::from_utf8_lossy(bytes).into_owned(),
    }
}

/// The headers and text of an attached email (`.eml`, or Outlook's
/// `.msg`) at `depth`, with its own attachments'.
fn email_text(bytes: &[u8], depth: usize, reading: &mut Reading) -> String {
    let mut inner = String::new();
    if depth >= MAX_DEPTH {
        return inner;
    }
    if crate::sync::msg::is_msg(bytes) {
        if let Ok(eml) = crate::sync::msg::to_eml(bytes) {
            message(&eml, depth + 1, true, &mut inner, reading);
        }
    } else {
        message(bytes, depth + 1, true, &mut inner, reading);
    }
    inner
}

/// Adds what `raw` holds to `out`: its attachments' text, and, for an
/// attached email (`whole`), its headers and text as well.
fn message(raw: &[u8], depth: usize, whole: bool, out: &mut String, reading: &mut Reading) {
    let Ok(p) = mailparse::parse_mail(raw) else {
        return;
    };
    let top = p.ctype.mimetype.to_ascii_lowercase();
    // Sealed: nothing readable without the keys.
    if top == "multipart/encrypted" || top.contains("pkcs7-mime") {
        return;
    }
    if whole {
        for name in ["From", "To", "Subject"] {
            if let Some(v) = p.headers.get_first_value(name) {
                push(out, &v);
            }
        }
    }
    let mut leaves = Vec::new();
    collect_leaves(&p, &mut leaves);
    let forks = if reading.packed {
        Default::default()
    } else {
        crate::sync::mime::mac::Forks::of(&p)
    };
    reading.packed = false;
    for part in leaves {
        if out.len() >= MAX_TEXT {
            return;
        }
        if forks.hides(part) {
            continue;
        }
        // A Mac file is read as the file it holds, if it isn't too large.
        let decodes = forks.decodes(part) as u64;
        let stand_in = (!too_large(part) && decodes <= reading.inflate)
            .then(|| forks.stand_in(part))
            .flatten();
        if stand_in.is_some() {
            reading.inflate -= decodes;
        }
        let stand_in = stand_in
            .as_deref()
            .and_then(|s| mailparse::parse_mail(s).ok());
        let part = stand_in.as_ref().unwrap_or(part);
        let disposition = part.get_content_disposition();
        let name = disposition
            .params
            .get("filename")
            .or_else(|| part.ctype.params.get("name"))
            .cloned();
        let attachment =
            name.is_some() || disposition.disposition == mailparse::DispositionType::Attachment;
        let mime = part.ctype.mimetype.to_ascii_lowercase();
        // Files packed inside it (winmail.dat): read as the message's own.
        if depth < MAX_DEPTH
            && let Some(opened) = crate::sync::mime::inside::open(part, whole)
        {
            reading.packed = true;
            message(&opened.entity, depth + 1, whole, out, reading);
            reading.packed = false;
            if !opened.keep_part {
                continue;
            }
        }
        if !attachment {
            // An attached email's own text.
            if whole && mime == "text/plain" {
                push(out, &part.get_body().unwrap_or_default());
            } else if whole && mime == "text/html" {
                push(out, &html_to_text(&part.get_body().unwrap_or_default()));
            } else if mime == "message/rfc822"
                && depth < MAX_DEPTH
                && !too_large(part)
                && let Ok(bytes) = part.get_body_raw()
            {
                message(&bytes, depth + 1, true, out, reading);
            }
            continue;
        }
        let name = name.unwrap_or_default();
        if !name.is_empty() {
            push(out, &name);
        }
        if too_large(part) {
            continue;
        }
        // What it is first, from its type and name: a video, or a picture
        // without OCR, has no text read here, and was decoded whole (up
        // to 25 MB) only to be dropped.
        let kind = kind(&mime, &name);
        if matches!(kind, Kind::None) || (matches!(kind, Kind::Email) && depth >= MAX_DEPTH) {
            continue;
        }
        if matches!(kind, Kind::Image) && reading.ocr.is_none() {
            reading.picture();
            continue;
        }
        // Text decoded once, in its charset; its bytes only where that fails.
        let decoded_text = match kind {
            Kind::Text if mime.starts_with("text/") => part.get_body().ok(),
            Kind::Html => part.get_body().ok(),
            _ => None,
        };
        if let Some(text) = &decoded_text
            && text.len() > MAX_PART
        {
            continue;
        }
        let mut text = match (kind, decoded_text) {
            (Kind::Text, Some(text)) => text,
            (Kind::Html, Some(text)) => html_to_text(&text),
            (kind, _) => {
                let Ok(bytes) = part.get_body_raw() else {
                    continue;
                };
                if bytes.len() > MAX_PART {
                    continue;
                }
                match kind {
                    // Text without a charset: its bytes as UTF-8.
                    Kind::Text => String::from_utf8_lossy(&bytes).into_owned(),
                    Kind::Html => html_to_text(&String::from_utf8_lossy(&bytes)),
                    kind => read_as(&bytes, kind, &name, depth, reading),
                }
            }
        };
        truncate(&mut text, MAX_PART_TEXT);
        push(out, &text);
    }
}

/// What an attachment is read as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Text,
    Html,
    Email,
    Pdf,
    Rtf,
    /// A zipped office document, and which of its files hold its text.
    Office(&'static [&'static str]),
    /// A 97–2003 office document.
    Legacy(Legacy),
    Archive(Archive),
    /// A picture: read with OCR, where it is on.
    Image,
    None,
}

const WORD: &[&str] = &[
    "word/document.xml",
    "word/footnotes.xml",
    "word/endnotes.xml",
];
const EXCEL: &[&str] = &["xl/sharedStrings.xml"];
const POWERPOINT: &[&str] = &["ppt/slides/slide"];
const OPEN_DOCUMENT: &[&str] = &["content.xml"];

fn kind(mime: &str, name: &str) -> Kind {
    let lower = name.to_ascii_lowercase();
    let ext = lower.rsplit_once('.').map(|(_, e)| e).unwrap_or_default();
    match (mime, ext) {
        (_, "html" | "htm" | "xhtml") | ("text/html" | "application/xhtml+xml", _) => Kind::Html,
        ("message/rfc822" | "application/vnd.ms-outlook", _) | (_, "eml" | "msg") => Kind::Email,
        ("application/pdf", _) | (_, "pdf") => Kind::Pdf,
        ("text/rtf" | "application/rtf" | "text/richtext" | "application/x-rtf", _)
        | (_, "rtf") => Kind::Rtf,
        (_, "docx" | "docm" | "dotx" | "dotm") => Kind::Office(WORD),
        (_, "xlsx" | "xlsm" | "xltx" | "xltm") => Kind::Office(EXCEL),
        (_, "pptx" | "pptm" | "ppsx" | "ppsm" | "potx" | "potm") => Kind::Office(POWERPOINT),
        (_, "odt" | "ods" | "odp" | "ott" | "ots" | "otp") => Kind::Office(OPEN_DOCUMENT),
        (_, "doc" | "dot") | ("application/msword", _) => Kind::Legacy(Legacy::Word),
        (_, "xls" | "xlt" | "xla") | ("application/vnd.ms-excel", _) => Kind::Legacy(Legacy::Excel),
        (_, "ppt" | "pps" | "pot") | ("application/vnd.ms-powerpoint", _) => {
            Kind::Legacy(Legacy::PowerPoint)
        }
        (m, _) if m.contains("wordprocessingml") => Kind::Office(WORD),
        (m, _) if m.contains("spreadsheetml") => Kind::Office(EXCEL),
        (m, _) if m.contains("presentationml") => Kind::Office(POWERPOINT),
        (m, _) if m.starts_with("application/vnd.oasis.opendocument") => {
            Kind::Office(OPEN_DOCUMENT)
        }
        // An e-book is a zip of XHTML, whose text is read as a zip's files'.
        (_, "zip" | "epub")
        | (
            "application/zip"
            | "application/x-zip-compressed"
            | "application/x-zip"
            | "application/epub+zip",
            _,
        ) => Kind::Archive(Archive::Zip),
        (_, "tar") | ("application/x-tar" | "application/x-gtar", _) => Kind::Archive(Archive::Tar),
        (_, "gz" | "tgz")
        | ("application/gzip" | "application/x-gzip" | "application/x-compressed-tar", _) => {
            Kind::Archive(Archive::Gzip)
        }
        (_, "rar")
        | ("application/vnd.rar" | "application/x-rar-compressed" | "application/x-rar", _) => {
            Kind::Archive(Archive::Rar)
        }
        (
            _,
            "txt" | "text" | "csv" | "tsv" | "md" | "markdown" | "log" | "json" | "xml" | "ics"
            | "vcs" | "vcf" | "yaml" | "yml" | "ini" | "conf" | "srt" | "vtt",
        ) => Kind::Text,
        (_, "png" | "jpg" | "jpeg" | "jpe" | "jfif" | "gif" | "webp" | "bmp" | "tif" | "tiff")
        | (
            "image/png" | "image/jpeg" | "image/pjpeg" | "image/gif" | "image/webp" | "image/bmp"
            | "image/x-ms-bmp" | "image/tiff",
            _,
        ) => Kind::Image,
        (m, _)
            if m.starts_with("text/")
                || matches!(
                    m,
                    "application/json" | "application/xml" | "application/ics"
                ) =>
        {
            Kind::Text
        }
        _ => Kind::None,
    }
}

/// Adds `text` to `out` on a line of its own.
fn push(out: &mut String, text: &str) {
    let text = text.trim();
    if text.is_empty() {
        return;
    }
    if !out.is_empty() {
        out.push('\n');
    }
    out.push_str(text);
}

/// Cuts `text` to at most `max` bytes, at a character's start.
fn truncate(text: &mut String, max: usize) {
    if text.len() > max {
        let mut at = max;
        while !text.is_char_boundary(at) {
            at -= 1;
        }
        text.truncate(at);
    }
}

// Office documents: ZIP archives of XML.

/// The text of the XML files named by `entries` (or starting so, ending
/// in `.xml`) in the ZIP archive `zip`. What it inflates is taken from
/// `inflate`, the message's allowance.
fn office_text(zip: &[u8], entries: &[&str], inflate: &mut u64) -> String {
    let mut out = String::new();
    let start = MAX_DOCUMENT_INFLATED.min(*inflate);
    let mut budget = start;
    // Entries that share their data (a zip bomb's trick) are read once.
    let mut read = std::collections::HashSet::new();
    let mut files = zip_entries(zip);
    // Slides in their order: slide2 before slide10.
    files.sort_by_key(|f| {
        let digits: String = f.name.chars().filter(char::is_ascii_digit).collect();
        (digits.len(), digits)
    });
    for file in files {
        let wanted = entries
            .iter()
            .any(|e| file.name == *e || (file.name.starts_with(e) && file.name.ends_with(".xml")));
        if !wanted || !read.insert(file.local) {
            continue;
        }
        if budget == 0 {
            break;
        }
        if let Some(xml) = zip_read(zip, &file, budget.min(MAX_INFLATED)) {
            budget = budget.saturating_sub(xml.len() as u64);
            push(&mut out, &xml_text(&String::from_utf8_lossy(&xml)));
        }
        if out.len() >= MAX_PART_TEXT {
            break;
        }
    }
    *inflate -= start - budget;
    out
}

/// The text of an office document's XML: what is between its tags, with
/// paragraphs, rows and cells apart.
fn xml_text(xml: &str) -> String {
    let mut out = String::new();
    let mut rest = xml;
    while let Some(lt) = rest.find('<') {
        out.push_str(&rest[..lt]);
        let Some(gt) = rest[lt..].find('>') else {
            break;
        };
        let tag = &rest[lt + 1..lt + gt];
        let name = tag
            .trim_start_matches('/')
            .split(|c: char| c.is_whitespace() || c == '/')
            .next()
            .unwrap_or_default();
        let local = name.rsplit(':').next().unwrap_or(name);
        let closing = tag.starts_with('/');
        match local {
            // Paragraphs, headings, shared strings, rows: a line each.
            "p" | "h" | "si" | "tr" | "row" | "br" | "line-break"
                if closing || tag.ends_with('/') =>
            {
                out.push('\n')
            }
            "tab" | "tc" | "table-cell" | "s" if closing || tag.ends_with('/') => out.push(' '),
            _ => {}
        }
        rest = &rest[lt + gt + 1..];
    }
    out.push_str(rest);
    decode_entities(&out)
}

// PDFs.

/// A PDF's text, and with OCR (`reading`), that of the pages of a scan: a
/// PDF with little text for its images that are pages.
fn pdf_read(pdf: &[u8], reading: &mut Reading) -> String {
    let before = reading.inflate;
    let mut text = pdf_text(pdf, &mut reading.inflate);
    let text_inflated = before - reading.inflate;
    let letters = text.chars().filter(|c| c.is_alphanumeric()).count();
    let pages = pictures::pdf_page_images(pdf);
    if pages == 0 || letters >= SCAN_TEXT_PER_PAGE.saturating_mul(pages) || !reading.picture() {
        return text;
    }
    // What the pictures inflate comes from the document's allowance and
    // the message's, as its text streams' does.
    let allowed = MAX_DOCUMENT_INFLATED
        .saturating_sub(text_inflated)
        .min(reading.inflate);
    let mut left = allowed;
    pictures::pdf_pictures(pdf, MAX_OCR_PICTURES, &mut left, |page| {
        let read = reading.read(page);
        push(&mut text, &read);
        text.len() < MAX_PART_TEXT && reading.picture()
    });
    reading.inflate -= allowed - left;
    text
}

/// The text a PDF shows, as far as can be read without laying it out:
/// the strings its pages' content streams draw, decoded by the fonts'
/// ToUnicode maps where there are any, as Latin-1 otherwise. What it
/// inflates is taken from `inflate`, the message's allowance.
fn pdf_text(pdf: &[u8], inflate: &mut u64) -> String {
    let streams = pdf_streams(pdf, inflate);
    let mut map = CMap::default();
    for s in &streams {
        if find(s, b"begincmap").is_some() {
            map.read(s);
        }
    }
    let mut out = String::new();
    for s in &streams {
        if find(s, b"begincmap").is_some() {
            continue;
        }
        content_text(s, &map, &mut out, MAX_PART_TEXT);
        if out.len() >= MAX_PART_TEXT {
            break;
        }
    }
    out
}

fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    memchr::memmem::find(hay, needle)
}

/// A PDF's streams as they are in the file: each one's dictionary (from
/// its object's start) and its data, not decoded.
struct RawStreams<'a> {
    pdf: &'a [u8],
    at: usize,
    count: usize,
}

impl<'a> RawStreams<'a> {
    fn new(pdf: &'a [u8]) -> Self {
        Self {
            pdf,
            at: 0,
            count: 0,
        }
    }
}

impl<'a> Iterator for RawStreams<'a> {
    type Item = (&'a [u8], &'a [u8]);
    fn next(&mut self) -> Option<Self::Item> {
        let pdf = self.pdf;
        while self.count < MAX_PDF_STREAMS {
            let start_kw = self.at + find(pdf.get(self.at..)?, b"stream")?;
            self.at = start_kw + 6;
            // "endstream" contains "stream".
            if start_kw >= 3 && &pdf[start_kw - 3..start_kw] == b"end" {
                continue;
            }
            let mut data_start = self.at;
            if pdf.get(data_start) == Some(&b'\r') {
                data_start += 1;
            }
            if pdf.get(data_start) == Some(&b'\n') {
                data_start += 1;
            } else if data_start == self.at {
                // Not the keyword (it's followed by an end of line).
                continue;
            }
            // The stream's dictionary: back to its object's start.
            let dict_from = start_kw.saturating_sub(2048);
            let head = &pdf[dict_from..start_kw];
            let head = match head.windows(3).rposition(|w| w == b"obj") {
                Some(o) => &head[o..],
                None => head,
            };
            // Its length where the dictionary says it directly and
            // `endstream` follows there (data may hold "endstream"
            // itself); else up to the next `endstream`.
            let stated = stated_length(head).and_then(|len| {
                let end = data_start.checked_add(len)?;
                let after = pdf.get(end..)?;
                let skip = after
                    .iter()
                    .take(4)
                    .take_while(|b| b.is_ascii_whitespace())
                    .count();
                after[skip..].starts_with(b"endstream").then_some(len)
            });
            let len = match stated {
                Some(len) => len,
                None => find(&pdf[data_start..], b"endstream")?,
            };
            let data = &pdf[data_start..data_start + len];
            self.at = data_start + len;
            self.count += 1;
            return Some((head, data));
        }
        None
    }
}

/// A stream dictionary's `/Length`, where it's a number (not a reference).
fn stated_length(head: &[u8]) -> Option<usize> {
    let at = find(head, b"/Length")? + 7;
    let rest = &head[at..];
    let text = std::str::from_utf8(&rest[..rest.len().min(32)]).ok()?;
    let mut words = text.split(|c: char| c.is_whitespace() || c == '/' || c == '>');
    let n = words.find(|w| !w.is_empty())?;
    // `12 0 R`: a reference.
    let rest: Vec<&str> = words.filter(|w| !w.is_empty()).take(2).collect();
    if rest.len() == 2 && rest[0].chars().all(|c| c.is_ascii_digit()) && rest[1] == "R" {
        return None;
    }
    n.parse().ok()
}

/// The PDF's streams, inflated where they're FlateDecode; images and
/// streams in other encodings are left out.
fn pdf_streams(pdf: &[u8], inflate: &mut u64) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    let mut total = 0u64;
    let allowed = MAX_DOCUMENT_INFLATED.min(*inflate);
    for (head, data) in RawStreams::new(pdf) {
        if total >= allowed {
            break;
        }
        if find(head, b"/Image").is_some() || find(head, b"/FontFile").is_some() {
            continue;
        }
        let flate = find(head, b"/FlateDecode").is_some() || find(head, b"/Fl ").is_some();
        let other = [
            &b"/DCTDecode"[..],
            b"/JPXDecode",
            b"/LZWDecode",
            b"/CCITTFax",
            b"/JBIG2",
        ]
        .iter()
        .any(|f| find(head, f).is_some());
        if other {
            continue;
        }
        let bytes = if flate {
            let mut inflated = Vec::new();
            let read = flate2::read::ZlibDecoder::new(data)
                .take(MAX_INFLATED.min(allowed - total))
                .read_to_end(&mut inflated);
            // A damaged stream often still gives most of its text.
            if read.is_err() && inflated.is_empty() {
                continue;
            }
            inflated
        } else {
            let left = (allowed - total).min(MAX_INFLATED) as usize;
            data[..data.len().min(left)].to_vec()
        };
        total += bytes.len() as u64;
        out.push(bytes);
    }
    *inflate = inflate.saturating_sub(total);
    out
}

/// What fonts' ToUnicode maps say codes stand for, all fonts' together:
/// one-byte and two-byte codes apart.
#[derive(Default)]
struct CMap {
    one: std::collections::HashMap<u32, String>,
    two: std::collections::HashMap<u32, String>,
}

impl CMap {
    fn read(&mut self, s: &[u8]) {
        let text = String::from_utf8_lossy(s);
        let hexes = |line: &str| -> Vec<(u32, usize, String)> {
            let mut v = Vec::new();
            let mut rest = line;
            while let Some(a) = rest.find('<') {
                let Some(b) = rest[a..].find('>') else { break };
                let hex: String = rest[a + 1..a + b]
                    .chars()
                    .filter(|c| !c.is_whitespace())
                    .collect();
                if let Ok(n) = u32::from_str_radix(hex.get(..hex.len().min(8)).unwrap_or(""), 16) {
                    v.push((n, hex.len() / 2, hex.clone()));
                }
                rest = &rest[a + b + 1..];
            }
            v
        };
        let utf16 = |hex: &str| -> String {
            let units: Vec<u16> = (0..hex.len() / 4)
                .filter_map(|i| u16::from_str_radix(&hex[i * 4..i * 4 + 4], 16).ok())
                .collect();
            String::from_utf16_lossy(&units)
        };
        let mut section = "";
        for line in text.lines() {
            let line = line.trim();
            if line.ends_with("beginbfchar") {
                section = "char";
                continue;
            }
            if line.ends_with("beginbfrange") {
                section = "range";
                continue;
            }
            if line.starts_with("endbf") {
                section = "";
                continue;
            }
            let h = hexes(line);
            if self.one.len() + self.two.len() >= MAX_CMAP_ENTRIES {
                break;
            }
            match (section, h.as_slice()) {
                (_, [.., (_, _, dst)]) if dst.len() > MAX_CMAP_HEX => {}
                ("char", [(code, len, _), (_, _, dst)]) => {
                    self.put(*code, *len, utf16(dst));
                }
                ("range", [(lo, len, _), (hi, _, _), (_, _, dst)]) if !line.contains('[') => {
                    let Ok(first) = u32::from_str_radix(&dst[dst.len().saturating_sub(4)..], 16)
                    else {
                        continue;
                    };
                    let prefix = utf16(&dst[..dst.len().saturating_sub(4)]);
                    let room = MAX_CMAP_ENTRIES.saturating_sub(self.one.len() + self.two.len());
                    for (i, code) in (*lo..=*hi).take(room).enumerate() {
                        let c = char::from_u32(first + i as u32)
                            .map(String::from)
                            .unwrap_or_default();
                        self.put(code, *len, format!("{prefix}{c}"));
                    }
                }
                ("range", [(lo, len, _), (_, _, _), rest @ ..]) => {
                    // An array of destinations, one per code.
                    let room = MAX_CMAP_ENTRIES.saturating_sub(self.one.len() + self.two.len());
                    for (i, (_, _, dst)) in rest.iter().take(room).enumerate() {
                        if dst.len() > MAX_CMAP_HEX {
                            continue;
                        }
                        self.put(lo.wrapping_add(i as u32), *len, utf16(dst));
                    }
                }
                _ => {}
            }
        }
    }
    fn put(&mut self, code: u32, len: usize, text: String) {
        if len >= 2 {
            self.two.insert(code, text);
        } else {
            self.one.insert(code, text);
        }
    }
    /// A drawn string's text, added to `out` until it holds `limit` bytes:
    /// a code may stand for dozens of bytes of text, so a stream of one
    /// code repeated stands for many times its size.
    fn decode(&self, bytes: &[u8], out: &mut String, limit: usize) {
        if out.len() >= limit {
            return;
        }
        if bytes.starts_with(&[0xFE, 0xFF]) {
            let room = limit - out.len();
            let units: Vec<u16> = bytes[2..]
                .as_chunks::<2>()
                .0
                .iter()
                .take(room)
                .map(|c| u16::from_be_bytes(*c))
                .collect();
            out.push_str(&String::from_utf16_lossy(&units));
            return;
        }
        if !self.two.is_empty() && bytes.len().is_multiple_of(2) && !bytes.is_empty() {
            let codes: Vec<u32> = bytes
                .as_chunks::<2>()
                .0
                .iter()
                .map(|c| u32::from(c[0]) << 8 | u32::from(c[1]))
                .collect();
            let known = codes.iter().filter(|c| self.two.contains_key(c)).count();
            if known * 2 >= codes.len() {
                for c in codes {
                    if out.len() >= limit {
                        return;
                    }
                    if let Some(t) = self.two.get(&c) {
                        out.push_str(t);
                    }
                }
                return;
            }
        }
        for &b in bytes {
            if out.len() >= limit {
                return;
            }
            match self.one.get(&u32::from(b)) {
                Some(t) => out.push_str(t),
                None if b >= 0x20 || b == b'\t' => out.push(char::from(b)),
                None => {}
            }
        }
    }
}

/// Adds the text a content stream draws (Tj, TJ, ' and ") to `out`,
/// stopping once `out` holds `limit` bytes.
fn content_text(s: &[u8], map: &CMap, out: &mut String, limit: usize) {
    let mut i = 0;
    let mut pending: Vec<Vec<u8>> = Vec::new();
    let mut numbers: Vec<f32> = Vec::new();
    let mut drew = false;
    let mut line = String::new();
    while i < s.len() {
        let c = s[i];
        match c {
            b'(' => {
                let (bytes, next) = literal(s, i + 1);
                if pending.len() < MAX_PENDING {
                    pending.push(bytes);
                }
                i = next;
                continue;
            }
            b'<' if s.get(i + 1) == Some(&b'<') => i += 2,
            b'<' => {
                let end = s[i..]
                    .iter()
                    .position(|&b| b == b'>')
                    .map_or(s.len(), |p| i + p);
                let hex: Vec<u8> = s[i + 1..end]
                    .iter()
                    .copied()
                    .filter(u8::is_ascii_hexdigit)
                    .collect();
                let bytes = hex
                    .chunks(2)
                    .filter_map(|h| {
                        let h = if h.len() == 1 {
                            [h[0], b'0']
                        } else {
                            [h[0], h[1]]
                        };
                        u8::from_str_radix(std::str::from_utf8(&h).ok()?, 16).ok()
                    })
                    .collect();
                if pending.len() < MAX_PENDING {
                    pending.push(bytes);
                }
                i = end + 1;
                continue;
            }
            b'[' => {
                // A TJ array: strings, and spacing between them.
                let mut j = i + 1;
                let mut parts: Vec<Vec<u8>> = Vec::new();
                while j < s.len() && s[j] != b']' {
                    if parts.len() >= MAX_PENDING {
                        parts.pop();
                    }
                    match s[j] {
                        b'(' => {
                            let (bytes, next) = literal(s, j + 1);
                            parts.push(bytes);
                            j = next;
                        }
                        b'<' => {
                            let end = s[j..]
                                .iter()
                                .position(|&b| b == b'>')
                                .map_or(s.len(), |p| j + p);
                            let hex: Vec<u8> = s[j + 1..end]
                                .iter()
                                .copied()
                                .filter(u8::is_ascii_hexdigit)
                                .collect();
                            parts.push(
                                hex.chunks(2)
                                    .filter_map(|h| {
                                        let h = if h.len() == 1 {
                                            [h[0], b'0']
                                        } else {
                                            [h[0], h[1]]
                                        };
                                        u8::from_str_radix(std::str::from_utf8(&h).ok()?, 16).ok()
                                    })
                                    .collect(),
                            );
                            j = end + 1;
                        }
                        b'-' | b'0'..=b'9' | b'.' => {
                            let end = s[j..]
                                .iter()
                                .position(|b| !matches!(b, b'-' | b'0'..=b'9' | b'.'))
                                .map_or(s.len(), |p| j + p);
                            let n: f32 = std::str::from_utf8(&s[j..end])
                                .ok()
                                .and_then(|t| t.parse().ok())
                                .unwrap_or(0.);
                            // A wide gap is a space between words.
                            if n < -200. {
                                parts.push(b" ".to_vec());
                            }
                            j = end.max(j + 1);
                        }
                        _ => j += 1,
                    }
                }
                pending = parts;
                i = j + 1;
                continue;
            }
            b'%' => {
                // A comment, to the end of the line.
                i = s[i..]
                    .iter()
                    .position(|&b| b == b'\n' || b == b'\r')
                    .map_or(s.len(), |p| i + p);
                continue;
            }
            b'-' | b'0'..=b'9' | b'.' => {
                let end = s[i..]
                    .iter()
                    .position(|b| !matches!(b, b'-' | b'0'..=b'9' | b'.'))
                    .map_or(s.len(), |p| i + p);
                if let Some(n) = std::str::from_utf8(&s[i..end])
                    .ok()
                    .and_then(|t| t.parse().ok())
                {
                    // Only the last few are read (Td's).
                    if numbers.len() >= MAX_PENDING {
                        numbers.clear();
                    }
                    numbers.push(n);
                }
                i = end.max(i + 1);
                continue;
            }
            b'A'..=b'Z' | b'a'..=b'z' | b'\'' | b'"' | b'*' => {
                let end = s[i..]
                    .iter()
                    .position(|b| !(b.is_ascii_alphanumeric() || matches!(b, b'*' | b'\'' | b'"')))
                    .map_or(s.len(), |p| i + p)
                    .max(i + 1);
                let op = &s[i..end];
                match op {
                    b"Tj" | b"TJ" | b"'" | b"\"" => {
                        if matches!(op, b"'" | b"\"") {
                            newline(&mut line, out);
                        }
                        // What the line may still hold: `limit` less the
                        // text already out.
                        let room = limit.saturating_sub(out.len());
                        for p in pending.drain(..) {
                            if p == b" " {
                                line.push(' ');
                            } else {
                                map.decode(&p, &mut line, room);
                            }
                            if line.len() >= room {
                                break;
                            }
                        }
                        drew = true;
                        if line.len() >= room {
                            newline(&mut line, out);
                            return;
                        }
                    }
                    b"T*" => newline(&mut line, out),
                    b"Td" | b"TD" => {
                        // Moving down starts a line; moving along, a word.
                        let ty = numbers.last().copied().unwrap_or(0.);
                        if ty.abs() > 0.1 {
                            newline(&mut line, out);
                        } else if drew && !line.ends_with(' ') {
                            line.push(' ');
                        }
                    }
                    b"Tm" | b"ET" => newline(&mut line, out),
                    _ => {}
                }
                pending.clear();
                numbers.clear();
                i = end;
                continue;
            }
            _ => i += 1,
        }
    }
    newline(&mut line, out);
}

fn newline(line: &mut String, out: &mut String) {
    let text = line.trim();
    if !text.is_empty() {
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str(text);
    }
    line.clear();
}

/// A literal string's bytes, from just past its `(`; and where it ends.
fn literal(s: &[u8], mut i: usize) -> (Vec<u8>, usize) {
    let mut out = Vec::new();
    let mut depth = 1;
    while i < s.len() {
        let c = s[i];
        i += 1;
        match c {
            b'\\' => {
                let Some(&e) = s.get(i) else { break };
                i += 1;
                match e {
                    b'n' => out.push(b'\n'),
                    b'r' => out.push(b'\r'),
                    b't' => out.push(b'\t'),
                    b'b' => out.push(8),
                    b'f' => out.push(12),
                    b'0'..=b'7' => {
                        let mut n = u32::from(e - b'0');
                        for _ in 0..2 {
                            match s.get(i) {
                                Some(&d @ b'0'..=b'7') => {
                                    n = n * 8 + u32::from(d - b'0');
                                    i += 1;
                                }
                                _ => break,
                            }
                        }
                        out.push(n as u8);
                    }
                    b'\r' | b'\n' => {
                        if e == b'\r' && s.get(i) == Some(&b'\n') {
                            i += 1;
                        }
                    }
                    other => out.push(other),
                }
            }
            b'(' => {
                depth += 1;
                out.push(c);
            }
            b')' => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
                out.push(c);
            }
            _ => out.push(c),
        }
    }
    (out, i)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::io::Write;

    fn deflate(data: &[u8]) -> Vec<u8> {
        let mut e = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::default());
        e.write_all(data).unwrap();
        e.finish().unwrap()
    }

    /// A ZIP archive of `files`, deflated.
    fn zip(files: &[(&str, &str)]) -> Vec<u8> {
        let mut out = Vec::new();
        let mut central = Vec::new();
        for (name, text) in files {
            let data = deflate(text.as_bytes());
            let local = out.len() as u32;
            out.extend(0x0403_4b50u32.to_le_bytes());
            out.extend([20, 0, 0, 0, 8, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
            out.extend((data.len() as u32).to_le_bytes());
            out.extend((text.len() as u32).to_le_bytes());
            out.extend((name.len() as u16).to_le_bytes());
            out.extend(0u16.to_le_bytes());
            out.extend(name.as_bytes());
            out.extend(&data);
            central.extend(0x0201_4b50u32.to_le_bytes());
            central.extend([20, 0, 20, 0, 0, 0, 8, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
            central.extend((data.len() as u32).to_le_bytes());
            central.extend((text.len() as u32).to_le_bytes());
            central.extend((name.len() as u16).to_le_bytes());
            central.extend([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
            central.extend(local.to_le_bytes());
            central.extend(name.as_bytes());
        }
        let offset = out.len() as u32;
        out.extend(&central);
        out.extend(0x0605_4b50u32.to_le_bytes());
        out.extend([0, 0, 0, 0]);
        out.extend((files.len() as u16).to_le_bytes());
        out.extend((files.len() as u16).to_le_bytes());
        out.extend((central.len() as u32).to_le_bytes());
        out.extend(offset.to_le_bytes());
        out.extend(0u16.to_le_bytes());
        out
    }

    fn base64(data: &[u8]) -> String {
        use base64::Engine;
        base64::engine::general_purpose::STANDARD.encode(data)
    }

    fn with_attachment(name: &str, mime: &str, data: &[u8]) -> Vec<u8> {
        format!(
            "From: a@example.com\r\nSubject: Files\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=b\r\n\r\n--b\r\nContent-Type: text/plain\r\n\r\nSee attached.\r\n--b\r\nContent-Type: {mime}; name=\"{name}\"\r\nContent-Disposition: attachment; filename=\"{name}\"\r\nContent-Transfer-Encoding: base64\r\n\r\n{}\r\n--b--\r\n",
            base64(data)
        )
        .into_bytes()
    }

    #[test]
    fn text_and_html_attachments() {
        let text = text_of(&with_attachment(
            "notes.txt",
            "text/plain",
            b"Quarterly figures attached",
        ));
        assert!(
            text.contains("notes.txt") && text.contains("Quarterly figures"),
            "{text}"
        );
        assert!(
            !text.contains("See attached"),
            "the message's own text is indexed apart"
        );
        let html = text_of(&with_attachment(
            "page.html",
            "text/html",
            b"<p>Hello <b>world</b></p>",
        ));
        assert!(html.contains("Hello world"), "{html}");
    }

    #[test]
    fn office_documents() {
        let docx = zip(&[
            ("[Content_Types].xml", "<Types/>"),
            (
                "word/document.xml",
                "<w:document><w:body><w:p><w:r><w:t>Tender &amp; bid</w:t></w:r></w:p><w:p><w:r><w:t>Deadline</w:t></w:r></w:p></w:body></w:document>",
            ),
        ]);
        let text = text_of(&with_attachment(
            "bid.docx",
            "application/octet-stream",
            &docx,
        ));
        assert!(text.contains("Tender & bid\nDeadline"), "{text}");
        let pptx = zip(&[
            (
                "ppt/slides/slide10.xml",
                "<p:sld><a:p><a:t>Ten</a:t></a:p></p:sld>",
            ),
            (
                "ppt/slides/slide2.xml",
                "<p:sld><a:p><a:t>Two</a:t></a:p></p:sld>",
            ),
        ]);
        let text = text_of(&with_attachment(
            "deck.pptx",
            "application/octet-stream",
            &pptx,
        ));
        assert!(text.find("Two") < text.find("Ten"), "{text}");
        let odt = zip(&[(
            "content.xml",
            "<office:text><text:p>Minutes of the meeting</text:p></office:text>",
        )]);
        assert!(
            text_of(&with_attachment(
                "m.odt",
                "application/vnd.oasis.opendocument.text",
                &odt
            ))
            .contains("Minutes of the meeting")
        );
    }

    #[test]
    fn pdf_text_is_read() {
        let content =
            b"BT /F1 12 Tf 72 712 Td (Invoice number) Tj 0 -14 Td [(Total) -300 (due)] TJ ET";
        let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
        z.write_all(content).unwrap();
        let stream = z.finish().unwrap();
        let mut pdf = b"%PDF-1.4\n4 0 obj\n<< /Length ".to_vec();
        pdf.extend(stream.len().to_string().as_bytes());
        pdf.extend(b" /Filter /FlateDecode >>\nstream\n");
        pdf.extend(&stream);
        pdf.extend(b"\nendstream\nendobj\n%%EOF\n");
        let text = text_of(&with_attachment("invoice.pdf", "application/pdf", &pdf));
        assert!(text.contains("Invoice number\nTotal due"), "{text}");
        // Codes mapped by a font's ToUnicode map.
        let mut map = CMap::default();
        map.read(b"begincmap\n2 beginbfchar\n<0003> <0048>\n<0004> <0069>\nendbfchar\n1 beginbfrange\n<0010> <0012> <0061>\nendbfrange\nendcmap");
        let mut out = String::new();
        content_text(
            b"BT <00030004> Tj 10 0 Td [<0010>-400<00110012>] TJ ET",
            &map,
            &mut out,
            MAX_PART_TEXT,
        );
        assert_eq!(out, "Hi a bc");
    }

    #[test]
    fn attached_emails_and_unreadable_files() {
        let inner = b"From: b@example.com\r\nSubject: Original plan\r\n\r\nMeet at noon.";
        let text = text_of(&with_attachment("fwd.eml", "message/rfc822", inner));
        assert!(
            text.contains("Original plan") && text.contains("Meet at noon"),
            "{text}"
        );
        let image = text_of(&with_attachment(
            "photo.jpg",
            "image/jpeg",
            &[0xFF, 0xD8, 0xFF, 0xE0],
        ));
        assert_eq!(image, "photo.jpg");
    }

    /// One attachment's text, read from its bytes alone, as the index
    /// reads it within a message: for previews.
    #[test]
    fn one_attachments_text_for_previews() {
        assert!(readable("application/pdf", "a.bin") && readable("", "notes.TXT"));
        assert!(readable("application/octet-stream", "bid.docx"));
        assert!(!readable("image/jpeg", "photo.jpg") && !readable("video/mp4", "a.mp4"));
        assert!(readable("application/zip", "a.zip") && readable("", "notes.RTF"));
        assert_eq!(
            part_text(b"Quarterly figures", "text/plain", "n.txt", None),
            "Quarterly figures"
        );
        // UTF-16 with its byte order mark.
        let utf16: Vec<u8> = [0xFF, 0xFE]
            .into_iter()
            .chain("Résumé".encode_utf16().flat_map(u16::to_le_bytes))
            .collect();
        assert_eq!(part_text(&utf16, "text/plain", "cv.txt", None), "Résumé");
        assert_eq!(
            part_text(b"<p>Hello <b>world</b></p>", "text/html", "p.html", None).trim(),
            "Hello world"
        );
        let docx = zip(&[("word/document.xml", "<w:p><w:t>Tender</w:t></w:p>")]);
        assert!(part_text(&docx, "", "bid.docx", None).contains("Tender"));
        let eml = b"From: b@example.com\r\nSubject: Original plan\r\n\r\nMeet at noon.";
        let text = part_text(eml, "message/rfc822", "fwd.eml", None);
        assert!(
            text.contains("Original plan") && text.contains("Meet at noon"),
            "{text}"
        );
        assert!(part_text(&[0xFF, 0xD8, 0xFF], "image/jpeg", "photo.jpg", None).is_empty());
    }

    /// A ToUnicode map's ranges name at most `MAX_CMAP_ENTRIES` codes in
    /// all, however many lines ask for more, and long texts are left out.
    #[test]
    fn font_maps_are_bounded() {
        let mut cmap = String::from("begincmap\nbeginbfrange\n");
        for k in 0..64u32 {
            cmap.push_str(&format!(
                "<{:08x}><{:08x}><0041>\n",
                k * 65_536,
                k * 65_536 + 65_535
            ));
        }
        cmap.push_str(&format!(
            "<0000><0010><{}>\nendbfrange\n",
            "0041".repeat(1000)
        ));
        let mut map = CMap::default();
        map.read(cmap.as_bytes());
        assert_eq!(map.one.len() + map.two.len(), MAX_CMAP_ENTRIES);
        let mut long = CMap::default();
        long.read(format!("beginbfchar\n<01> <{}>\nendbfchar\n", "0041".repeat(1000)).as_bytes());
        assert!(long.one.is_empty());
    }

    /// One code standing for a long text, drawn millions of times, adds at
    /// most `MAX_PART_TEXT` of it rather than dozens of times the stream.
    #[test]
    fn pdf_text_expansion_is_bounded() {
        let mut map = CMap::default();
        map.read(format!("beginbfchar\n<01> <{}>\nendbfchar\n", "4E2D".repeat(16)).as_bytes());
        assert!(!map.one.is_empty());
        let mut content = b"BT <".to_vec();
        content.extend(b"01".repeat(4 << 20));
        content.extend(b"> Tj ET");
        let mut out = String::new();
        content_text(&content, &map, &mut out, MAX_PART_TEXT);
        assert!(out.len() <= MAX_PART_TEXT + 64, "{}", out.len());
        // And strings piling up before any operator are kept to a few.
        let mut out = String::new();
        content_text(&b"(a)".repeat(1 << 20), &map, &mut out, MAX_PART_TEXT);
        assert!(out.is_empty());
    }

    /// Zip entries sharing one file's data are read once, and a document
    /// inflates to `MAX_DOCUMENT_INFLATED` at most.
    #[test]
    fn office_zip_bombs_are_bounded() {
        let filler = "<a/>".repeat(1 << 20);
        let mut z = zip(&[("ppt/slides/slide1.xml", &filler)]);
        // The directory again, with many entries all naming the first file.
        let end = z.len() - 22;
        let offset = u32::from_le_bytes(z[end + 16..end + 20].try_into().unwrap()) as usize;
        let entry = z[offset..end].to_vec();
        z.truncate(offset);
        let central_at = z.len() as u32;
        let count = 3000u16;
        for i in 0..count {
            let mut e = entry.clone();
            let name = format!("ppt/slides/slide{i:04}.xml");
            e.truncate(46);
            e[28..30].copy_from_slice(&(name.len() as u16).to_le_bytes());
            e.extend(name.as_bytes());
            z.extend(e);
        }
        let central_len = z.len() as u32 - central_at;
        z.extend(0x0605_4b50u32.to_le_bytes());
        z.extend([0, 0, 0, 0]);
        z.extend(count.to_le_bytes());
        z.extend(count.to_le_bytes());
        z.extend(central_len.to_le_bytes());
        z.extend(central_at.to_le_bytes());
        z.extend(0u16.to_le_bytes());
        let started = web_time::Instant::now();
        assert_eq!(zip_entries(&z).len(), count as usize);
        let _ = office_text(&z, POWERPOINT, &mut u64::MAX.clone());
        assert!(
            started.elapsed() < std::time::Duration::from_secs(5),
            "{:?}",
            started.elapsed()
        );
    }

    fn text_of(raw: &[u8]) -> String {
        extract(raw, None).text
    }

    /// `word` drawn black on white in the system's sans-serif, 1000×300 in
    /// grayscale: None where the system has no fonts.
    pub(crate) fn text_picture(word: &str) -> Option<(u32, u32, Vec<u8>)> {
        let (w, h) = (1000u32, 300u32);
        let mut db = resvg::usvg::fontdb::Database::new();
        db.load_system_fonts();
        if db.is_empty() {
            return None;
        }
        let svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}"><rect width="100%" height="100%" fill="white"/><text x="60" y="190" font-family="DejaVu Sans, Arial, Helvetica, sans-serif" font-size="120" fill="black">{word}</text></svg>"#
        );
        let fonts = resvg::usvg::FontdbResolver::new(move || db);
        let resolvers = resvg::usvg::Resolvers {
            font: &fonts,
            ..Default::default()
        };
        let tree =
            resvg::usvg::Tree::from_str(&svg, &resvg::usvg::Options::default(), &resolvers).ok()?;
        let mut pixmap = resvg::tiny_skia::Pixmap::new(w, h)?;
        resvg::render(
            &tree,
            resvg::tiny_skia::Transform::default(),
            &mut pixmap.as_mut(),
        );
        let pixels = pixmap
            .pixels()
            .iter()
            .map(|p| {
                let c = p.demultiply();
                ((u32::from(c.red()) * 299
                    + u32::from(c.green()) * 587
                    + u32::from(c.blue()) * 114)
                    / 1000) as u8
            })
            .collect();
        Some((w, h, pixels))
    }

    /// A PDF of one page that is an image (`pixels`, grayscale, deflated),
    /// with `text` drawn too where given.
    fn scanned_pdf(w: u32, h: u32, pixels: &[u8], text: Option<&str>) -> Vec<u8> {
        let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
        z.write_all(pixels).unwrap();
        let data = z.finish().unwrap();
        let mut pdf = b"%PDF-1.4\n5 0 obj\n".to_vec();
        pdf.extend(
            format!(
                "<< /Type /XObject /Subtype /Image /Width {w} /Height {h} /ColorSpace /DeviceGray /BitsPerComponent 8 /Filter /FlateDecode /Length {} >>\nstream\n",
                data.len()
            )
            .as_bytes(),
        );
        pdf.extend(&data);
        pdf.extend(b"\nendstream\nendobj\n");
        if let Some(text) = text {
            let content = format!("BT /F1 12 Tf 72 712 Td ({text}) Tj ET");
            pdf.extend(
                format!(
                    "6 0 obj\n<< /Length {} >>\nstream\n{content}\nendstream\nendobj\n",
                    content.len()
                )
                .as_bytes(),
            );
        }
        pdf.extend(b"%%EOF\n");
        pdf
    }

    #[test]
    fn rtf_and_legacy_office_attachments() {
        let rtf = br"{\rtf1\ansi{\fonttbl{\f0 Arial;}}\f0 Lease \b agreement\b0\par Signed}";
        let text = text_of(&with_attachment("lease.rtf", "application/rtf", rtf));
        assert!(
            text.contains("lease.rtf\nLease agreement\nSigned"),
            "{text}"
        );
        // As text/rtf, not read as plain text with its control words.
        let text = text_of(&with_attachment("x", "text/rtf", rtf));
        assert!(
            text.contains("Lease agreement") && !text.contains("fonttbl"),
            "{text}"
        );
        // A .doc that is RTF inside (Word saves those), and a .doc that is
        // a .docx.
        assert!(part_text(rtf, "application/msword", "old.doc", None).contains("Lease agreement"));
        let docx = zip(&[("word/document.xml", "<w:p><w:t>Tender</w:t></w:p>")]);
        assert_eq!(part_text(&docx, "", "renamed.doc", None), "Tender");
        // A real 97-2003 workbook.
        let mut book = Vec::new();
        for (kind, data) in [
            (0x0809u16, vec![0x00, 0x06, 0x05, 0x00]),
            (0x00FC, {
                let mut d = vec![1, 0, 0, 0, 1, 0, 0, 0, 6, 0, 0];
                d.extend(b"Ledger");
                d
            }),
        ] {
            book.extend(kind.to_le_bytes());
            book.extend((data.len() as u16).to_le_bytes());
            book.extend(data);
        }
        let mut b = crate::sync::msg::tests::CfbfBuilder::new();
        b.add_stream(0, "Workbook", book);
        let xls = b.build();
        let text = text_of(&with_attachment("q.xls", "application/vnd.ms-excel", &xls));
        assert!(text.contains("q.xls\nLedger"), "{text}");
        assert!(readable("application/vnd.ms-powerpoint", "a.bin") && readable("", "OLD.DOC"));
    }

    #[test]
    fn archives_name_their_files_and_read_them() {
        let inner = zip(&[("deep.txt", "never read")]);
        let z = zip(&[
            ("reports/", ""),
            ("reports/Q3 summary.txt", "Revenue grew"),
            ("__MACOSX/._x", "junk"),
            ("scan.jpg", "not read"),
            ("slides.docx", "not a zip"),
        ]);
        let text = text_of(&with_attachment("files.zip", "application/zip", &z));
        assert!(
            text.starts_with(
                "files.zip\nreports/Q3 summary.txt\nscan.jpg\nslides.docx\nRevenue grew"
            ),
            "{text}"
        );
        assert!(
            !text.contains("junk") && !text.contains("not read"),
            "{text}"
        );
        // A zip in the zip, stored as it is: named, not opened.
        let outer = {
            let mut out = Vec::new();
            let mut central = Vec::new();
            for (name, data, method) in [
                ("note.txt", b"outer note".to_vec(), 0u16),
                ("nested.zip", inner.clone(), 0u16),
            ] {
                let local = out.len() as u32;
                out.extend(0x0403_4b50u32.to_le_bytes());
                out.extend([20, 0, 0, 0]);
                out.extend(method.to_le_bytes());
                out.extend([0u8; 8]);
                out.extend((data.len() as u32).to_le_bytes());
                out.extend((data.len() as u32).to_le_bytes());
                out.extend((name.len() as u16).to_le_bytes());
                out.extend(0u16.to_le_bytes());
                out.extend(name.as_bytes());
                out.extend(&data);
                central.extend(0x0201_4b50u32.to_le_bytes());
                central.extend([20, 0, 20, 0, 0, 0]);
                central.extend(method.to_le_bytes());
                central.extend([0u8; 8]);
                central.extend((data.len() as u32).to_le_bytes());
                central.extend((data.len() as u32).to_le_bytes());
                central.extend((name.len() as u16).to_le_bytes());
                central.extend([0u8; 12]);
                central.extend(local.to_le_bytes());
                central.extend(name.as_bytes());
            }
            let offset = out.len() as u32;
            out.extend(&central);
            out.extend(0x0605_4b50u32.to_le_bytes());
            out.extend([0, 0, 0, 0, 2, 0, 2, 0]);
            out.extend((central.len() as u32).to_le_bytes());
            out.extend(offset.to_le_bytes());
            out.extend(0u16.to_le_bytes());
            out
        };
        let text = part_text(&outer, "", "outer.zip", None);
        assert_eq!(text, "note.txt\nnested.zip\nouter note");
        assert!(read_differently("application/zip", "a.zip").0);
        assert!(!read_differently("application/pdf", "a.pdf").0);
    }

    /// Pictures and scans are noted, unread, without OCR; text PDFs and
    /// small pictures aren't scans.
    #[test]
    fn pictures_are_noted_without_ocr() {
        let raw = with_attachment("photo.jpg", "image/jpeg", &[0xFF, 0xD8, 0xFF, 0xE0]);
        let e = extract(&raw, None);
        assert_eq!(
            (e.text.as_str(), e.pictures),
            ("photo.jpg", Pictures::Unread)
        );
        let pixels = vec![200u8; 1000 * 300];
        let scan = scanned_pdf(1000, 300, &pixels, None);
        let e = extract(&with_attachment("scan.pdf", "application/pdf", &scan), None);
        assert_eq!(e.pictures, Pictures::Unread);
        let words = "Invoice ".repeat(60);
        let text_pdf = scanned_pdf(1000, 300, &pixels, Some(&words));
        let e = extract(
            &with_attachment("doc.pdf", "application/pdf", &text_pdf),
            None,
        );
        assert_eq!(e.pictures, Pictures::None);
        assert!(e.text.contains("Invoice Invoice"), "{}", e.text);
        let e = extract(&with_attachment("notes.txt", "text/plain", b"x"), None);
        assert_eq!(e.pictures, Pictures::None);
        assert_eq!(read_differently("image/png", "a.png"), (false, true));
    }

    /// With Tesseract installed (skipped where it isn't), a picture and a
    /// scanned PDF are read.
    #[test]
    fn pictures_and_scans_are_read_with_ocr() {
        let (Some(engine), Some((w, h, pixels))) = (ocr::engine(), text_picture("INVOICE 4711"))
        else {
            return;
        };
        let mut png = Vec::new();
        image::GrayImage::from_raw(w, h, pixels.clone())
            .unwrap()
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        let e = extract(
            &with_attachment("receipt.png", "image/png", &png),
            Some(engine),
        );
        assert_eq!(e.pictures, Pictures::Read);
        assert!(e.text.contains("4711"), "{:?}", e.text);
        let scan = scanned_pdf(w, h, &pixels, None);
        let text = part_text(&scan, "application/pdf", "scan.pdf", Some(engine));
        assert!(text.contains("4711"), "{text:?}");
    }

    /// Many small zip bombs in one message inflate `MAX_MESSAGE_INFLATED`
    /// in all, not each its own allowance.
    #[test]
    fn a_message_of_many_bombs_is_bounded() {
        let filler = "<a/>".repeat(4 << 20);
        let bomb = zip(&[("word/document.xml", &filler)]);
        let mut raw = String::from(
            "From: a@example.com\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=b\r\n\r\n",
        );
        let encoded = base64(&bomb);
        for i in 0..64 {
            raw.push_str(&format!(
                "--b\r\nContent-Type: application/octet-stream; name=\"b{i}.docx\"\r\nContent-Transfer-Encoding: base64\r\n\r\n{encoded}\r\n"
            ));
        }
        raw.push_str("--b--\r\n");
        let mut reading = Reading::new(None);
        let mut out = String::new();
        message(raw.as_bytes(), 0, false, &mut out, &mut reading);
        assert!(reading.inflate < MAX_MESSAGE_INFLATED);
        // 64 × 16 MB asked for; 512 MB allowed.
        assert_eq!(reading.inflate, 0);
    }

    /// BinHex, however little it's written in, is decoded within what a
    /// message may inflate to.
    #[test]
    fn binhex_counts_towards_what_a_message_inflates_to() {
        let file = crate::sync::mime::mac::tests::hqx_file(b"notes.txt", b"TEXT", &[b'a'; 60_000]);
        let part = format!(
            "--b\r\nContent-Type: application/mac-binhex40; name=n.hqx\r\n\r\n{}\r\n",
            String::from_utf8(file).unwrap()
        );
        let raw = format!(
            "Content-Type: multipart/mixed; boundary=b\r\n\r\n{}--b--\r\n",
            part.repeat(3)
        );
        let mut reading = Reading::new(None);
        reading.inflate = 130_000;
        let mut out = String::new();
        message(raw.as_bytes(), 0, false, &mut out, &mut reading);
        assert_eq!(reading.inflate, 10_000);
        assert_eq!(out.matches("notes.txt").count(), 2);
        assert_eq!(out.matches("n.hqx").count(), 1);
    }
}
