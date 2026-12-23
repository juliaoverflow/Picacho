//! What can be done with an open message beyond reading it: finding text
//! in it (⌘F / Ctrl+F), printing it (through the print preview, one
//! message, several, or its whole conversation) or saving it as a vector
//! PDF, an HTML page or plain text (the same: one document for all of
//! them, each message read whole only while it is laid out or written, on
//! a thread of its own that says how far it got), and opening
//! its attachments (from their saved file or one cached copy, with the system
//! app, Quick Look on macOS, Open With… on Windows/macOS/Linux, and image
//! previews in the reader).
use super::*;
use crate::display::open_with::OpenWithApp;
use crate::manage::printing::{self, PrintItem, PrintOptions, PrintSource};
use std::sync::atomic::{AtomicUsize, Ordering as AtomicOrdering};

#[derive(Clone, Debug, PartialEq)]
pub(super) enum ToolAction {
    /// Prints a message (its id): the print preview on the desktop, from
    /// which the system's native print dialog prints it as a vector PDF;
    /// straight to that dialog on a phone.
    Print(String),
    /// Shows the print preview for these messages (their ids), printed or
    /// saved together in the order given.
    PrintPreview(Vec<String>),
    /// Shows the print preview for the messages selected in the list.
    PrintSelection,
    /// Prints the whole conversation of a message (its id), oldest first,
    /// as one document: the print preview on the desktop, straight to the
    /// system's dialog on a phone.
    PrintConversation(String),
    /// Saves messages (their ids) as one vector PDF with their formatting,
    /// images and fonts.
    SavePdf(Vec<String>),
    /// Saves the whole conversation of a message (its id), oldest first,
    /// as one PDF.
    SaveConversationPdf(String),
    /// Saves messages (their ids) as one self-contained HTML page.
    SaveHtml(Vec<String>),
    /// Saves messages (their ids) as one plain-text file.
    SaveText(Vec<String>),
    /// The open message's attachment, by index: opened with the system's
    /// app for its type; shown with Quick Look (macOS); offered to the
    /// apps that open it (Open With…); shown in its folder.
    OpenAttachment(usize),
    QuickLook(usize),
    OpenWith(usize),
    /// Opens an attachment file in a specific app chosen from Open With….
    OpenAttachmentIn(std::path::PathBuf, OpenWithApp),
    RevealAttachment(usize),
    /// Shows an attached image in the reader, or hides it again.
    PreviewImage(usize),
    /// Opens the open message's attachment (by index) in Picacho's own
    /// read-only preview: a PDF, text, code, a table, a document's text.
    PreviewDocument(usize),
    FindOpen,
    FindNext,
    FindPrevious,
    FindClose,
    /// Publishes your OpenPGP public keys on keys.openpgp.org, which
    /// emails each address a link to confirm it.
    PublishKeys,
    /// Publishes your OpenPGP public keys on the HKP keyserver typed in
    /// Settings → Encryption (keyserver.ubuntu.com when none is), once the
    /// person confirms: such servers list every address at once, for good.
    PublishKeysCustomHkp,
    /// Exports your OpenPGP public keys into a Web Key Directory (WKD) folder
    /// tree ready to host on your own domain.
    ExportWkd,
    /// Makes Picacho the default email app (or opens Windows Default apps
    /// directly on Picacho's page).
    SetDefaultApp,
}

/// The HKP keyserver keys are published on when none is typed.
const DEFAULT_HKP_SERVER: &str = "keyserver.ubuntu.com";

/// What messages are saved as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SaveFormat {
    Pdf,
    Html,
    Text,
}
impl SaveFormat {
    fn extension(self) -> &'static str {
        match self {
            Self::Pdf => "pdf",
            Self::Html => "html",
            Self::Text => "txt",
        }
    }
}

/// What became of messages saved or printed together: a PDF asked to be
/// archival that couldn't be, messages left out or cut short past the
/// most pages, and how many couldn't be read whole.
#[derive(Clone, Copy, Debug, Default)]
struct Saved {
    not_archival: bool,
    /// Glyphs drawn as outlines to make the PDF archival: not searchable.
    outlined: usize,
    truncated: bool,
    failed: usize,
}

/// The most bytes of messages read whole that `MessagesSource` keeps for
/// laying out again (the print preview's changes of choice); past it,
/// messages are read again from the cache as they're needed.
const KEPT_WHOLE: usize = 64 * 1024 * 1024;

/// Messages to print or save, as the list has them, each read whole from
/// the backend (the cache, or the server for mail not downloaded) only
/// when it is laid out or written, and let go of after (but for a few,
/// kept within `KEPT_WHOLE` for the preview's next layout).
pub(super) struct MessagesSource {
    items: Vec<PrintItem>,
    /// The account each is read whole from; `None` for those whole already.
    accounts: Vec<Option<Account>>,
    backend: Arc<Backend>,
    /// Messages read whole kept, by index, and their bytes in all.
    kept: std::sync::Mutex<(usize, HashMap<usize, PrintItem>)>,
    /// Messages that couldn't be read whole.
    failed: std::sync::Mutex<HashSet<usize>>,
    /// What the document says first (`PrintSource::note`).
    note: Option<String>,
}
impl MessagesSource {
    fn new(
        items: Vec<PrintItem>,
        accounts: Vec<Option<Account>>,
        backend: Arc<Backend>,
        note: Option<String>,
    ) -> Self {
        Self {
            items,
            accounts,
            backend,
            kept: Default::default(),
            failed: Default::default(),
            note,
        }
    }
}
/// About how many bytes `item`'s content holds.
fn item_bytes(item: &PrintItem) -> usize {
    let m = &item.mail;
    m.html.as_ref().map_or(0, String::len)
        + m.body.as_ref().map_or(0, String::len)
        + m.snippet.len()
        + m.inline.bytes()
}
impl PrintSource for MessagesSource {
    fn len(&self) -> usize {
        self.items.len()
    }
    fn listed(&self, i: usize) -> Option<&PrintItem> {
        self.items.get(i)
    }
    fn whole(&self, i: usize) -> Option<PrintItem> {
        let listed = self.items.get(i)?;
        let Some(account) = self.accounts.get(i).and_then(Option::as_ref) else {
            return Some(listed.clone());
        };
        if let Some(kept) = self.kept.lock().ok().and_then(|k| k.1.get(&i).cloned()) {
            return Some(kept);
        }
        match self.backend.read(account, &listed.mail) {
            Ok(mail) => {
                let item = PrintItem {
                    mail,
                    ..listed.clone()
                };
                let bytes = item_bytes(&item);
                if let Ok(mut kept) = self.kept.lock()
                    && kept.0.saturating_add(bytes) <= KEPT_WHOLE
                {
                    kept.0 += bytes;
                    kept.1.insert(i, item.clone());
                }
                Some(item)
            }
            Err(_) => {
                // What went wrong isn't logged: it may name the account.
                eprintln!("[print] a message couldn't be read whole: its preview is printed");
                if let Ok(mut failed) = self.failed.lock() {
                    failed.insert(i);
                }
                Some(PrintItem {
                    incomplete: true,
                    ..listed.clone()
                })
            }
        }
    }
    fn failed(&self) -> usize {
        self.failed.lock().map_or(0, |f| f.len())
    }
    fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }
}

/// A source whose messages read whole are counted in `progress`, for a
/// job that says how far it got.
struct Counted<'a> {
    source: &'a dyn PrintSource,
    progress: &'a AtomicUsize,
}
impl PrintSource for Counted<'_> {
    fn len(&self) -> usize {
        self.source.len()
    }
    fn listed(&self, i: usize) -> Option<&PrintItem> {
        self.source.listed(i)
    }
    fn whole(&self, i: usize) -> Option<PrintItem> {
        self.progress.store(i, AtomicOrdering::Relaxed);
        self.source.whole(i)
    }
    fn failed(&self) -> usize {
        self.source.failed()
    }
    fn note(&self) -> Option<&str> {
        self.source.note()
    }
}

/// Writes a file at `path` with `write`, all or nothing: into a new file
/// beside it, put in its place only once whole, so a save that fails
/// midway (a full disk, an error) never leaves half a file where the
/// whole was asked for, nor touches a file already there.
fn write_atomically(
    path: &std::path::Path,
    write: impl FnOnce(&mut dyn std::io::Write) -> anyhow::Result<()>,
) -> anyhow::Result<()> {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let partial = path.with_file_name(format!(".{name}.{}.part", uuid::Uuid::new_v4().simple()));
    let result = (|| -> anyhow::Result<()> {
        let file = crate::sys::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&partial)?;
        let mut out = std::io::BufWriter::with_capacity(256 * 1024, file);
        write(&mut out)?;
        let file = out.into_inner().map_err(|e| e.into_error())?;
        file.sync_all()?;
        drop(file);
        crate::sys::fs::rename(&partial, path)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = crate::sys::fs::remove_file(&partial);
    }
    result
}

/// Who a message is from, as printed: the sender's name and address.
fn printed_from(m: &Mail) -> String {
    if m.sender.is_empty() || m.sender == m.from {
        m.from.to_string()
    } else {
        format!("{} <{}>", m.sender, m.from)
    }
}

/// Find in Message (and menu anchor for Open With…, plus Settings helpers).
pub(super) struct Find {
    pub(super) open: bool,
    pub(super) input: Entity<InputState>,
    /// The match shown as current, from 0.
    pub(super) current: usize,
    /// Matches in the open message, counted as it was last drawn.
    pub(super) count: Cell<usize>,
    /// The current match should be scrolled to.
    pub(super) reveal: Cell<bool>,
    /// Where the last attachment menu opened, so an Open With… picker can
    /// open at the same spot.
    pub(super) menu_pos: Option<Point<Pixels>>,
    /// Custom HKP keyserver host/URL in Settings → Encryption.
    pub(super) hkp_server: Entity<InputState>,
    /// Cached result of checking whether Picacho is the OS default email app.
    pub(super) default_mail_app: Option<bool>,
}
impl Find {
    pub(super) fn new(window: &mut Window, cx: &mut App) -> Self {
        Self {
            open: false,
            input: input(t!("tools-find-in-message"), false, window, cx),
            current: 0,
            count: Cell::new(0),
            reveal: Cell::new(false),
            menu_pos: None,
            hkp_server: input(DEFAULT_HKP_SERVER, false, window, cx),
            default_mail_app: None,
        }
    }
}

/// The id of the `n`th match's mark.
fn mark_id(n: usize) -> String {
    format!("picacho-find-{n}")
}

/// Whether `tag` (a lowercase name) holds text that isn't shown.
fn hidden_tag(tag: &str) -> bool {
    matches!(
        tag,
        "script" | "style" | "title" | "head" | "template" | "noscript"
    )
}

/// Positions of `query` (lowercase) in `text`, ignoring case where that
/// keeps byte offsets.
fn find_in(text: &str, query: &str) -> Vec<usize> {
    if query.is_empty() {
        return Vec::new();
    }
    let lower = text.to_lowercase();
    let hay = if lower.len() == text.len() {
        lower.as_str()
    } else {
        text
    };
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(i) = hay[from..].find(query) {
        let at = from + i;
        // On character boundaries of the original.
        if text.is_char_boundary(at) && text.is_char_boundary(at + query.len()) {
            found.push(at);
        }
        from = at + query.len().max(1);
        while from < hay.len() && !hay.is_char_boundary(from) {
            from += 1;
        }
    }
    found
}

/// `html` with each match of `query` (lowercase) in its text marked, the
/// `current`th apart, and how many there are.
pub(super) fn mark_html(html: &str, query: &str, current: usize) -> (String, usize) {
    let mut out = String::with_capacity(html.len() + 256);
    let mut n = 0;
    let mut rest = html;
    let mut hidden: Option<String> = None;
    while !rest.is_empty() {
        if let Some(stripped) = rest.strip_prefix('<') {
            // A comment, a tag: copied whole.
            let end = if stripped.starts_with("!--") {
                rest.find("-->").map(|e| e + 3)
            } else {
                rest.find('>').map(|e| e + 1)
            }
            .unwrap_or(rest.len());
            let tag = &rest[..end];
            let name: String = tag
                .trim_start_matches('<')
                .trim_start_matches('/')
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric())
                .collect::<String>()
                .to_ascii_lowercase();
            if tag.starts_with("</") {
                if hidden.as_deref() == Some(name.as_str()) {
                    hidden = None;
                }
            } else if hidden.is_none() && hidden_tag(&name) && !tag.ends_with("/>") {
                hidden = Some(name);
            }
            out.push_str(tag);
            rest = &rest[end..];
            continue;
        }
        let end = rest.find('<').unwrap_or(rest.len());
        let text = &rest[..end];
        if hidden.is_some() {
            out.push_str(text);
        } else {
            let mut last = 0;
            for at in find_in(text, query) {
                out.push_str(&text[last..at]);
                let color = if n == current { "#ff9632" } else { "#ffe066" };
                out.push_str(&format!(
                    "<mark id=\"{}\" style=\"background:{color}!important;color:#000!important;border-radius:2px\">",
                    mark_id(n)
                ));
                out.push_str(&text[at..at + query.len()]);
                out.push_str("</mark>");
                last = at + query.len();
                n += 1;
            }
            out.push_str(&text[last..]);
        }
        rest = &rest[end..];
    }
    (out, n)
}

pub(super) fn escape_html(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 16);
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(ch),
        }
    }
    out
}

/// Plain text as HTML that keeps its lines, for Find in Message.
pub(super) fn plain_as_html(text: &str) -> String {
    format!(
        "<div style=\"white-space:pre-wrap;font-family:system-ui,-apple-system,'Segoe UI',sans-serif;font-size:14px;line-height:1.7\">{}</div>",
        escape_html(text)
    )
}

/// Maximum width/height when rasterizing SVG or decoding non-native images
/// for inline attachment previews.
const MAX_PREVIEW_DIM: u32 = 8192;
/// Maximum byte allocation when decoding a non-native image preview.
const MAX_PREVIEW_ALLOC: u64 = 64 * 1024 * 1024;
/// The largest picture file previewed: it is downloaded and held whole to
/// decode, and one larger couldn't be decoded within the limits anyway.
/// Larger ones open in another app (from a file, written as it downloads).
pub(super) const MAX_PREVIEW_FILE: usize = 64 * 1024 * 1024;

/// What decoding a picture may take: `MAX_PREVIEW_DIM` a side and
/// `MAX_PREVIEW_ALLOC` of memory. For pictures from mail (attachments,
/// and those in quoted replies in the composer), whose stated size can be
/// anything.
pub(crate) fn preview_limits() -> image::Limits {
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MAX_PREVIEW_DIM);
    limits.max_image_height = Some(MAX_PREVIEW_DIM);
    limits.max_alloc = Some(MAX_PREVIEW_ALLOC);
    limits
}
/// The most memory GPUI may decode a PNG, GIF, WebP or JPEG preview into,
/// all its frames together (4 bytes a pixel each).
const MAX_NATIVE_DECODED: u64 = 256 * 1024 * 1024;

/// Whether GPUI may decode `bytes` (`fmt`) itself: sides within
/// `MAX_PREVIEW_DIM`, and every frame together within `MAX_NATIVE_DECODED`.
/// A small file can stand for thousands of large frames.
fn native_decode_fits(bytes: &[u8], fmt: image::ImageFormat) -> bool {
    let Some((w, h)) = image::ImageReader::with_format(std::io::Cursor::new(bytes), fmt)
        .into_dimensions()
        .ok()
    else {
        return false;
    };
    if w > MAX_PREVIEW_DIM || h > MAX_PREVIEW_DIM {
        return false;
    }
    let Some(frames) = animation_frames(bytes, fmt) else {
        return false;
    };
    u64::from(w)
        .saturating_mul(u64::from(h))
        .saturating_mul(4)
        .saturating_mul(frames.max(1))
        <= MAX_NATIVE_DECODED
}

/// How many frames an image has, read from its structure without decoding
/// any (APNG's `acTL`, WebP's `ANMF` chunks, GIF's image descriptors);
/// None when that can't be read.
fn animation_frames(bytes: &[u8], fmt: image::ImageFormat) -> Option<u64> {
    let u32_be = |at: usize| Some(u32::from_be_bytes(bytes.get(at..at + 4)?.try_into().ok()?));
    let u32_le = |at: usize| Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?));
    match fmt {
        image::ImageFormat::Png => {
            let mut at = 8;
            while at + 8 <= bytes.len() {
                let len = u32_be(at)? as usize;
                let kind = &bytes[at + 4..at + 8];
                if kind == b"acTL" {
                    return Some(u64::from(u32_be(at + 8)?));
                }
                if kind == b"IDAT" || kind == b"IEND" {
                    // acTL comes before the image data.
                    return Some(1);
                }
                at = at.checked_add(12)?.checked_add(len)?;
            }
            Some(1)
        }
        image::ImageFormat::WebP => {
            let mut at = 12;
            let mut frames = 0u64;
            while at + 8 <= bytes.len() {
                let len = u32_le(at + 4)? as usize;
                if &bytes[at..at + 4] == b"ANMF" {
                    frames += 1;
                }
                at = at.checked_add(8)?.checked_add(len)?.checked_add(len & 1)?;
            }
            Some(frames.max(1))
        }
        image::ImageFormat::Gif => {
            let byte = |at: usize| bytes.get(at).copied();
            let table = |flags: u8| {
                if flags & 0x80 != 0 {
                    3usize << ((flags & 7) + 1)
                } else {
                    0
                }
            };
            // Sub-blocks from `at`, to just past their terminator.
            let skip_blocks = |mut at: usize| -> Option<usize> {
                loop {
                    let n = byte(at)? as usize;
                    at += 1 + n;
                    if n == 0 {
                        return Some(at);
                    }
                }
            };
            let mut at = 13 + table(byte(10)?);
            let mut frames = 0u64;
            loop {
                match byte(at) {
                    Some(0x21) => at = skip_blocks(at + 2)?,
                    Some(0x2C) => {
                        frames += 1;
                        let flags = byte(at + 9)?;
                        at = skip_blocks(at + 10 + table(flags) + 1)?;
                    }
                    // The trailer, or data cut short (GPUI shows what's there).
                    Some(0x3B) | None => return Some(frames.max(1)),
                    Some(_) => return None,
                }
            }
        }
        _ => Some(1),
    }
}
/// Maximum pixel edge when rasterizing an SVG preview.
const MAX_SVG_DIM: f32 = 1600.;

fn is_svg(mime: &str, name: &str, bytes: Option<&[u8]>) -> bool {
    let mime = mime.to_ascii_lowercase();
    let name = name.to_ascii_lowercase();
    if mime == "image/svg+xml" || name.ends_with(".svg") {
        return true;
    }
    bytes.is_some_and(|b| {
        let head = std::str::from_utf8(&b[..b.len().min(512)]).unwrap_or("");
        let lower = head.trim_start().to_ascii_lowercase();
        lower.starts_with("<svg") || (lower.starts_with("<?xml") && lower.contains("<svg"))
    })
}

/// Whether an attachment is an image the reader can preview inline.
pub(super) fn is_image(a: &Attachment) -> bool {
    let mime = a.mime.to_ascii_lowercase();
    let name = a.name.to_ascii_lowercase();
    let base = matches!(
        mime.as_str(),
        "image/png"
            | "image/jpeg"
            | "image/jpg"
            | "image/gif"
            | "image/webp"
            | "image/svg+xml"
            | "image/bmp"
            | "image/x-ms-bmp"
            | "image/x-icon"
            | "image/vnd.microsoft.icon"
            | "image/tiff"
            | "image/x-tga"
            | "image/tga"
            | "image/x-portable-anymap"
            | "image/x-portable-bitmap"
            | "image/x-portable-graymap"
            | "image/x-portable-pixmap"
            | "image/qoi"
            | "image/vnd.radiance"
    ) || [
        ".png", ".jpg", ".jpeg", ".gif", ".webp", ".svg", ".bmp", ".ico", ".tif", ".tiff", ".tga",
        ".pbm", ".pgm", ".ppm", ".pnm", ".pam", ".qoi", ".hdr",
    ]
    .iter()
    .any(|e| name.ends_with(e));
    #[cfg(target_os = "macos")]
    {
        base || matches!(mime.as_str(), "image/heic" | "image/heif" | "image/avif")
            || [".heic", ".heif", ".avif"]
                .iter()
                .any(|e| name.ends_with(e))
    }
    #[cfg(not(target_os = "macos"))]
    {
        base
    }
}

/// Decodes any supported image attachment into a GPUI-renderable `(ImageFormat, Vec<u8>)`.
///
/// PNG, JPEG, GIF and WebP pass straight through (preserving animation);
/// SVG is rasterized offline with `resvg` (no external fetches); BMP, ICO,
/// TIFF, TGA, PNM, QOI and HDR are decoded with strict dimension/memory
/// limits and encoded as PNG.
pub(super) fn decode_image_preview(
    bytes: Vec<u8>,
    mime: &str,
    name: &str,
) -> anyhow::Result<(ImageFormat, Vec<u8>)> {
    if is_svg(mime, name, Some(&bytes)) {
        // An SVG from mail loads nothing it names: no file (usvg's default
        // reads any path an `<image>` names, even with no resources folder)
        // and nothing remote; only images inside it (data: URLs).
        //
        // Inflated here if SVGZ (usvg inflates to the end, however large),
        // and refused if it names a picture outside itself (`svg_guard`).
        let bytes = crate::display::html::svg_guard::attachment(&bytes).ok_or_else(|| {
            anyhow::anyhow!(t!(
                "tools-couldnt-read-svg-image",
                error = "it is too large, or holds pictures too large to show"
            ))
        })?;
        // Its text is set in the system's fonts, read only for an SVG with
        // text, and shared by the previews drawn at the same time but not
        // kept after them: the database of every font on the system (some
        // MB) stayed for the session once one SVG had been previewed.
        static FONTS: std::sync::Mutex<std::sync::Weak<resvg::usvg::fontdb::Database>> =
            std::sync::Mutex::new(std::sync::Weak::new());
        let has_text = bytes.windows(4).any(|w| w == b"text");
        let fontdb = if has_text {
            let mut fonts = FONTS.lock().unwrap_or_else(|e| e.into_inner());
            match fonts.upgrade() {
                Some(db) => db,
                None => {
                    let db = std::sync::Arc::new(crate::display::html::svg_fonts());
                    *fonts = std::sync::Arc::downgrade(&db);
                    db
                }
            }
        } else {
            std::sync::Arc::new(resvg::usvg::fontdb::Database::new())
        };
        let fonts = resvg::usvg::FontdbResolver::new(move || fontdb);
        let opt = resvg::usvg::Options {
            resources_dir: None,
            ..Default::default()
        };
        let resolvers = resvg::usvg::Resolvers {
            image_href: resvg::usvg::ImageHrefResolver {
                resolve_data: {
                    // Each picture inside checked as usvg reaches it, nested
                    // SVGs' too (`svg_guard::data_allowed`).
                    // Their pixels from one budget for the whole SVG.
                    let default = resvg::usvg::ImageHrefResolver::default_data_resolver();
                    let used = std::sync::atomic::AtomicU64::new(0);
                    Box::new(move |mime, data, opts, resolvers| {
                        if !crate::display::html::svg_guard::data_allowed(&data, &used) {
                            return None;
                        }
                        default(mime, data, opts, resolvers)
                    })
                },
                resolve_string: Box::new(|_, _, _| None),
            },
            font: &fonts,
        };
        let tree = resvg::usvg::Tree::from_data(&bytes, &opt, &resolvers).map_err(|e| {
            anyhow::anyhow!(t!("tools-couldnt-read-svg-image", error = e.to_string()))
        })?;
        let size = tree.size();
        let (w, h) = (size.width().max(1.), size.height().max(1.));
        let scale = (MAX_SVG_DIM / w.max(h)).clamp(0.01, 2.);
        let pw = (w * scale).ceil().clamp(1., MAX_SVG_DIM) as u32;
        let ph = (h * scale).ceil().clamp(1., MAX_SVG_DIM) as u32;
        let mut pixmap = resvg::tiny_skia::Pixmap::new(pw, ph)
            .ok_or_else(|| anyhow::anyhow!(t!("tools-svg-image-size-is-invalid")))?;
        let tx = resvg::tiny_skia::Transform::from_scale(pw as f32 / w, ph as f32 / h);
        resvg::render(&tree, tx, &mut pixmap.as_mut());
        let png = pixmap.encode_png().map_err(|e| {
            anyhow::anyhow!(t!(
                "tools-couldnt-encode-svg-preview",
                error = e.to_string()
            ))
        })?;
        return Ok((ImageFormat::Png, png));
    }

    // GPUI decodes these itself, every frame of an animation at once: as
    // they are only when that fits `MAX_NATIVE_DECODED`. Otherwise their
    // first frame is decoded below, within `preview_limits`.
    if let Ok(fmt) = image::guess_format(&bytes) {
        let native = match fmt {
            image::ImageFormat::Png => Some(ImageFormat::Png),
            image::ImageFormat::Gif => Some(ImageFormat::Gif),
            image::ImageFormat::WebP => Some(ImageFormat::Webp),
            image::ImageFormat::Jpeg => Some(ImageFormat::Jpeg),
            _ => None,
        };
        if let Some(native) = native
            && native_decode_fits(&bytes, fmt)
        {
            return Ok((native, bytes));
        }
    }

    // Try decoding via `image` (BMP, ICO, TIFF, TGA, PNM, QOI, HDR, …)
    // using format detection from content, falling back to extension/MIME.
    let limits = preview_limits();

    let reader = image::ImageReader::new(std::io::Cursor::new(&bytes)).with_guessed_format()?;
    let mut reader = if reader.format().is_some() {
        reader
    } else if let Some(fmt) = image::ImageFormat::from_path(name)
        .ok()
        .or_else(|| image::ImageFormat::from_mime_type(mime))
    {
        let mut r = image::ImageReader::new(std::io::Cursor::new(&bytes));
        r.set_format(fmt);
        r
    } else {
        reader
    };
    reader.limits(limits);

    match reader.decode() {
        Ok(decoded) => {
            use image::ImageEncoder as _;
            let rgba = decoded.to_rgba8();
            let mut png = Vec::new();
            image::codecs::png::PngEncoder::new(&mut png).write_image(
                rgba.as_raw(),
                rgba.width(),
                rgba.height(),
                image::ExtendedColorType::Rgba8,
            )?;
            Ok((ImageFormat::Png, png))
        }
        Err(err) => {
            #[cfg(target_os = "macos")]
            if let Ok(png) = convert_with_sips(&bytes, name) {
                return Ok((ImageFormat::Png, png));
            }
            Err(anyhow::anyhow!(t!(
                "tools-cant-preview-this-image",
                error = err.to_string()
            )))
        }
    }
}

/// macOS fallback for Apple-native formats (HEIC, HEIF, AVIF) via `sips`.
#[cfg(target_os = "macos")]
fn convert_with_sips(bytes: &[u8], name: &str) -> anyhow::Result<Vec<u8>> {
    // Readable by this user alone: it holds an attachment of their mail.
    let dir =
        crate::sys::temp_dir().join(format!("picacho-sips-{}", uuid::Uuid::new_v4().simple()));
    {
        use std::os::unix::fs::DirBuilderExt as _;
        crate::sys::fs::DirBuilder::new().mode(0o700).create(&dir)?;
    }
    let src = dir.join(safe_file_name(name));
    let dst = dir.join("preview.png");
    crate::sys::fs::write(&src, bytes)?;
    let status = std::process::Command::new("/usr/bin/sips")
        .args(["-s", "format", "png"])
        .arg(&src)
        .arg("--out")
        .arg(&dst)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
    let png = if status.is_ok_and(|s| s.success()) {
        crate::sys::fs::read(&dst).ok()
    } else {
        None
    };
    let _ = crate::sys::fs::remove_dir_all(&dir);
    png.ok_or_else(|| anyhow::anyhow!(t!("tools-sips-couldnt-convert-image")))
}

impl MailApp {
    /// What the find field holds, lowercase, while Find in Message is open.
    pub(super) fn find_query(&self, cx: &App) -> Option<String> {
        if !self.find.open {
            return None;
        }
        let q = Self::value(&self.find.input, cx).trim().to_lowercase();
        (!q.is_empty()).then_some(q)
    }

    /// The open message's HTML with the find matches marked, for the
    /// reader to show in place of `shown` (its HTML, or its text when it
    /// has none). Scrolls to the current match when asked.
    pub(super) fn find_marked(&self, shown: &str, plain: bool, cx: &App) -> Option<String> {
        let q = self.find_query(cx)?;
        let html = if plain {
            plain_as_html(shown)
        } else {
            shown.to_owned()
        };
        let (marked, n) = mark_html(&html, &escape_html(&q), self.find.current);
        self.find.count.set(n);
        Some(marked)
    }

    /// Scrolls to the current match if asked, once the email shows it.
    pub(super) fn reveal_find(&self, cx: &mut Context<Self>) {
        if self.find.reveal.get() && self.find.count.get() > 0 {
            self.find.reveal.set(false);
            let id = mark_id(self.find.current.min(self.find.count.get() - 1));
            self.html_view.update(cx, |v, _| v.reveal_element(id));
        }
    }

    /// The bar above the message while Find in Message is open.
    pub(super) fn find_bar(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let count = self.find.count.get();
        let has_query = !Self::value(&self.find.input, cx).trim().is_empty();
        let status = if !has_query {
            String::new()
        } else if count == 0 {
            t!("tools-no-matches").into()
        } else {
            t!(
                "tools-of",
                current = self.find.current.min(count - 1) + 1,
                count = count
            )
        };
        div()
            .id("find-bar")
            .debug_selector(|| "find-bar".into())
            .mb_3()
            .p_2()
            .flex()
            .items_center()
            .gap_2()
            .rounded(px(radius_sm()))
            .border_1()
            .border_color(rgb(c.border))
            .bg(rgb(c.raised))
            .child(icon_el("search", 14., c.muted))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(field(Input::new(&self.find.input), c, false)),
            )
            .child(
                div()
                    .min_w(px(72.))
                    .text_size(px(12.))
                    .text_color(rgb(if has_query && count == 0 {
                        c.danger
                    } else {
                        c.muted
                    }))
                    .child(status),
            )
            .child(self.button(
                "find-previous",
                t!("tools-previous-match-enter"),
                "chevron-up",
                Action::Tools(ToolAction::FindPrevious),
                false,
                cx,
            ))
            .child(self.button(
                "find-next",
                t!("tools-next-match-enter"),
                "chevron-down",
                Action::Tools(ToolAction::FindNext),
                false,
                cx,
            ))
            .child(self.button(
                "find-close",
                t!("tools-close-esc"),
                "close",
                Action::Tools(ToolAction::FindClose),
                false,
                cx,
            ))
            .into_any_element()
    }

    pub(super) fn tool_action(
        &mut self,
        action: ToolAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            ToolAction::Print(id) => self.print_ids(vec![id], PrintWindow::of(w), cx),
            ToolAction::PrintConversation(id) => {
                let window = PrintWindow::of(w);
                self.with_whole_conversation(id, cx, move |this, ids, cx| {
                    this.print_ids(ids, window, cx);
                });
            }
            ToolAction::SaveConversationPdf(id) => {
                self.with_whole_conversation(id, cx, |this, ids, cx| {
                    this.save_messages(ids, SaveFormat::Pdf, cx);
                });
            }
            ToolAction::PrintPreview(ids) => self.open_print_preview(ids, w, cx),
            ToolAction::PrintSelection => {
                let ids = self.selected_in_order();
                if ids.is_empty() {
                    self.notice(t!("print-select-messages-to-print"), true, cx);
                } else {
                    self.open_print_preview(ids, w, cx);
                }
            }
            ToolAction::SavePdf(ids) => self.save_messages(ids, SaveFormat::Pdf, cx),
            ToolAction::SaveHtml(ids) => self.save_messages(ids, SaveFormat::Html, cx),
            ToolAction::SaveText(ids) => self.save_messages(ids, SaveFormat::Text, cx),
            ToolAction::OpenAttachment(i)
            | ToolAction::QuickLook(i)
            | ToolAction::RevealAttachment(i) => {
                let how = action.clone();
                let Some(m) = self.selected_mail() else {
                    return;
                };
                let Some(a) = m.attachments().get(i).cloned() else {
                    return;
                };
                let Some(account) = self.account_of(&m) else {
                    return;
                };
                let open = matches!(how, ToolAction::OpenAttachment(_));
                self.task(
                    cx,
                    move |b| -> anyhow::Result<Result<std::path::PathBuf, Box<Mail>>> {
                        // A large winmail.dat, only opened when asked: what's
                        // in it is listed instead.
                        if open && let Some(listed) = b.open_packed(&account, &m, a.part)? {
                            return Ok(Err(Box::new(listed)));
                        }
                        Ok(Ok(b.attachment_file(&account, &m, a.part, &a.name)?))
                    },
                    move |this, result, cx| match result {
                        Ok(Err(mut listed)) => {
                            if let Some(at) = this.messages.position(&listed.id) {
                                listed.unread = this.messages.entries()[at].unread();
                                this.messages.set(at, (*listed).into());
                                cx.notify();
                            }
                        }
                        Ok(Ok(path)) => match how {
                            ToolAction::QuickLook(_) => quick_look(&path),
                            ToolAction::RevealAttachment(_) => cx.reveal_path(&path),
                            // A program or script from an email isn't run
                            // with one click: it's shown in its folder,
                            // where opening it is a choice of its own.
                            _ if path.file_name().is_some_and(|n| {
                                crate::manage::backend::opened::runs_code(&n.to_string_lossy())
                            }) =>
                            {
                                cx.reveal_path(&path);
                                this.notice(t!("tools-programs-arent-opened"), true, cx);
                            }
                            _ => cx.open_with_system(&path),
                        },
                        Err(e) => this.notice(format!("{e:#}"), true, cx),
                    },
                );
            }
            ToolAction::OpenWith(i) => {
                let Some(m) = self.selected_mail() else {
                    return;
                };
                let Some(a) = m.attachments().get(i).cloned() else {
                    return;
                };
                let Some(account) = self.account_of(&m) else {
                    return;
                };
                let mime = if !a.mime.is_empty() && a.mime != "application/octet-stream" {
                    a.mime.clone()
                } else {
                    new_mime_guess::from_path(&a.name)
                        .first_or_octet_stream()
                        .essence_str()
                        .to_owned()
                };
                // A program or script from an email isn't handed to an app
                // either (an interpreter, or Windows' Open With): it's shown
                // in its folder, as Open does (`opened::runs_code`).
                let runs_code = |name: &str| crate::manage::backend::opened::runs_code(name);
                if runs_code(&a.name) {
                    self.task(
                        cx,
                        move |b| b.attachment_file(&account, &m, a.part, &a.name),
                        move |this, result: anyhow::Result<std::path::PathBuf>, cx| match result {
                            Ok(path) => {
                                cx.reveal_path(&path);
                                this.notice(t!("tools-programs-arent-opened"), true, cx);
                            }
                            Err(e) => this.notice(format!("{e:#}"), true, cx),
                        },
                    );
                    return;
                }
                self.task(
                    cx,
                    move |b| -> anyhow::Result<(std::path::PathBuf, Option<Vec<OpenWithApp>>)> {
                        let path = b.attachment_file(&account, &m, a.part, &a.name)?;
                        // Saved under another name that runs code: shown
                        // in its folder (no apps), never opened.
                        if path
                            .file_name()
                            .is_some_and(|n| runs_code(&n.to_string_lossy()))
                        {
                            return Ok((path, Some(Vec::new())));
                        }
                        #[cfg(windows)]
                        {
                            // Windows' own Open With dialog lists the apps.
                            let _ = mime;
                            open_with_windows(&path);
                            Ok((path, None))
                        }
                        #[cfg(all(
                            unix,
                            not(any(
                                target_os = "macos",
                                target_os = "android",
                                target_os = "ios"
                            ))
                        ))]
                        {
                            if futures::executor::block_on(
                                crate::display::open_with::portal_open_with(path.clone()),
                            )
                            .is_ok()
                            {
                                return Ok((path, None));
                            }
                            let apps = crate::display::open_with::apps_for(&path, &mime);
                            Ok((path, Some(apps)))
                        }
                        #[cfg(target_os = "macos")]
                        {
                            let apps = crate::display::open_with::apps_for(&path, &mime);
                            Ok((path, Some(apps)))
                        }
                        #[cfg(any(
                            target_os = "android",
                            target_os = "ios",
                            target_family = "wasm"
                        ))]
                        {
                            let _ = mime;
                            Ok((path, None))
                        }
                    },
                    move |this, result, cx| match result {
                        Ok((path, Some(apps))) => {
                            if apps.is_empty() {
                                cx.reveal_path(&path);
                                if path.file_name().is_some_and(|n| {
                                    crate::manage::backend::opened::runs_code(&n.to_string_lossy())
                                }) {
                                    this.notice(t!("tools-programs-arent-opened"), true, cx);
                                }
                                return;
                            }
                            let mut entries: Vec<Entry> = apps
                                .into_iter()
                                .map(|app| {
                                    let label = app.name.clone();
                                    entry(
                                        label,
                                        "external",
                                        Action::Tools(ToolAction::OpenAttachmentIn(
                                            path.clone(),
                                            app,
                                        )),
                                    )
                                })
                                .collect();
                            entries.push(Entry::Separator);
                            entries.push(entry(
                                if cfg!(target_os = "macos") {
                                    t!("tools-show-in-finder")
                                } else {
                                    t!("tools-show-in-folder")
                                },
                                "download",
                                Action::Tools(ToolAction::RevealAttachment(i)),
                            ));
                            let pos = this
                                .find
                                .menu_pos
                                .unwrap_or_else(|| point(px(360.), px(260.)));
                            this.open_menu(pos, entries, cx);
                        }
                        Ok((_, None)) => {}
                        Err(e) => this.notice(format!("{e:#}"), true, cx),
                    },
                );
            }
            ToolAction::OpenAttachmentIn(path, app) => {
                if path.file_name().is_some_and(|n| {
                    crate::manage::backend::opened::runs_code(&n.to_string_lossy())
                }) {
                    cx.reveal_path(&path);
                    self.notice(t!("tools-programs-arent-opened"), true, cx);
                    return;
                }
                if let Err(e) = crate::display::open_with::open_in(&app, &path) {
                    self.notice(
                        t!(
                            "tools-couldnt-open-in",
                            name = app.name,
                            e = format!("{:#}", e)
                        ),
                        true,
                        cx,
                    );
                }
            }
            ToolAction::PreviewImage(i) => {
                let Some(m) = self.selected_mail() else {
                    return;
                };
                let key = (m.id.clone(), i);
                if let Some(image) = self.image_previews.remove(&key) {
                    crate::display::textures::retire_image(image);
                    cx.notify();
                    return;
                }
                let Some(a) = m.attachments().get(i).cloned() else {
                    return;
                };
                let Some(account) = self.account_of(&m) else {
                    return;
                };
                // Told before anything downloads.
                if a.size > MAX_PREVIEW_FILE {
                    self.notice(t!("tools-this-picture-is-too-large-to-preview"), true, cx);
                    return;
                }
                self.task(
                    cx,
                    move |b| {
                        let bytes = b.attachment(&account, &m, a.part)?;
                        // Its listed size may be an estimate.
                        anyhow::ensure!(
                            bytes.len() <= MAX_PREVIEW_FILE,
                            t!("tools-this-picture-is-too-large-to-preview")
                        );
                        decode_image_preview(bytes, &a.mime, &a.name)
                    },
                    move |this, result: anyhow::Result<(ImageFormat, Vec<u8>)>, cx| match result {
                        Ok((format, bytes)) => {
                            // Its message left meanwhile: not kept (nothing
                            // would take it out of the window's atlas).
                            if this.selected.as_deref() != Some(key.0.as_str()) {
                                return;
                            }
                            // One asked for twice: the first goes properly.
                            if let Some(old) = this.image_previews.insert(
                                key.clone(),
                                Arc::new(gpui::Image::from_bytes(format, bytes)),
                            ) {
                                crate::display::textures::retire_image(old);
                            }
                            cx.notify();
                        }
                        Err(e) => this.notice(format!("{e:#}"), true, cx),
                    },
                );
            }
            ToolAction::PreviewDocument(i) => {
                let Some(m) = self.selected_mail() else {
                    return;
                };
                if i >= m.attachments().len() {
                    return;
                }
                let item = crate::manage::attachments::Item {
                    mail: Arc::new(m),
                    index: i,
                };
                self.open_attachment_preview(item, cx);
            }
            ToolAction::FindOpen => {
                if self.selected.is_none() {
                    self.handle(Action::OpenSearch, w, cx);
                    return;
                }
                self.find.open = true;
                self.find.reveal.set(true);
                self.find.input.update(cx, |s, cx| s.focus(w, cx));
            }
            ToolAction::FindNext | ToolAction::FindPrevious => {
                let n = self.find.count.get();
                if n == 0 {
                    return;
                }
                let cur = self.find.current.min(n - 1);
                self.find.current = if action == ToolAction::FindNext {
                    (cur + 1) % n
                } else {
                    (cur + n - 1) % n
                };
                self.find.reveal.set(true);
            }
            ToolAction::FindClose => {
                self.find.open = false;
                self.find.current = 0;
                self.find.count.set(0);
                w.focus(&self.focus, cx);
            }
            ToolAction::PublishKeys => {
                let addresses: Vec<String> =
                    self.accounts.iter().map(|a| a.email.clone()).collect();
                self.notice(t!("tools-publishing-your-public-key-on-keys"), false, cx);
                self.task(
                    cx,
                    move |b| {
                        let ring = b.keyring();
                        let keys = ring.publishable_keys()?;
                        anyhow::ensure!(!keys.is_empty(), t!("tools-you-have-no-openpgp-key-of"));
                        let mut done = crate::sync::keys::Published::default();
                        for key in keys {
                            let armored = key.to_armored_string(Default::default())?;
                            let one = crate::sync::keys::publish(
                                &armored,
                                &addresses,
                                b.tls_connector_pub()?,
                            )?;
                            done.listed.extend(one.listed);
                            done.confirming.extend(one.confirming);
                        }
                        Ok(done)
                    },
                    |this, result: anyhow::Result<crate::sync::keys::Published>, cx| match result {
                        Ok(p) if !p.confirming.is_empty() => this.notice(
                            t!(
                                "tools-keys-openpgp-org-emailed-a-link",
                                addresses = p.confirming.join(", ")
                            ),
                            false,
                            cx,
                        ),
                        Ok(p) if !p.listed.is_empty() => this.notice(
                            t!(
                                "tools-your-key-is-listed-on-keys",
                                addresses = p.listed.join(", ")
                            ),
                            false,
                            cx,
                        ),
                        Ok(_) => this.notice(t!("tools-uploaded-to-keys-openpgp-org"), false, cx),
                        Err(e) => this.notice(format!("{e:#}"), true, cx),
                    },
                );
            }
            ToolAction::PublishKeysCustomHkp => {
                let typed = Self::value(&self.find.hkp_server, cx);
                let server = match typed.trim() {
                    "" => DEFAULT_HKP_SERVER.to_owned(),
                    s => s.to_owned(),
                };
                // Checked before asking, so a mistyped address is said at once.
                if let Err(e) = crate::sync::keys::hkp_add_url(&server) {
                    self.notice(format!("{e:#}"), true, cx);
                    return;
                }
                // HKP keyservers list every address on the key at once and
                // never take a key down again: asked first.
                let detail = t!("tools-will-list-your-public-key-and", server = server);
                let answer = w.prompt(
                    PromptLevel::Warning,
                    t!("tools-publish-your-public-key-for-good"),
                    Some(&detail),
                    &[t!("tools-publish"), t!("tools-cancel")],
                    cx,
                );
                cx.spawn(async move |this, cx| {
                    if matches!(answer.await, Ok(0)) {
                        let _ = this.update(cx, |this, cx| this.publish_keys_hkp(server, cx));
                    }
                })
                .detach();
            }
            ToolAction::ExportWkd => {
                let prompt = t!("tools-choose-folder-for-wkd-export").into();
                self.ask_save_folder(prompt, cx, move |this, mut folder, cx| {
                    this.task(
                        cx,
                        move |b| {
                            use pgp::ser::Serialize as _;
                            let ring = b.keyring();
                            let keys = ring.publishable_keys()?;
                            anyhow::ensure!(
                                !keys.is_empty(),
                                t!("tools-you-have-no-openpgp-key-of-2")
                            );
                            // Each address's file holds the key with that
                            // address's user ID alone, so a domain's
                            // directory doesn't list the person's others.
                            let mut pairs = Vec::new();
                            for public in keys {
                                let emails: Vec<String> = public
                                    .details
                                    .users
                                    .iter()
                                    .filter_map(|u| {
                                        extract_uid_email(&String::from_utf8_lossy(u.id.id()))
                                    })
                                    .collect();
                                for email in emails {
                                    let mut only = public.clone();
                                    only.details.users.retain(|u| {
                                        extract_uid_email(&String::from_utf8_lossy(u.id.id()))
                                            .is_some_and(|e| e.eq_ignore_ascii_case(&email))
                                    });
                                    pairs.push((email, only.to_bytes()?));
                                }
                            }
                            let domains = crate::sync::keys::export_wkd(&pairs, folder.dir())?;
                            // Written over what an earlier export
                            // left, as on desktops.
                            folder.publish_all(true)?;
                            // Shown in the file manager only where
                            // they stay (on Android they were staged).
                            Ok((pairs.len(), domains, folder.lasting().is_some()))
                        },
                        move |this,
                              result: anyhow::Result<(usize, Vec<std::path::PathBuf>, bool)>,
                              cx| match result {
                            Ok((n, domains, lasting)) => {
                                let names: Vec<String> = domains
                                    .iter()
                                    .filter_map(|d| {
                                        d.file_name().map(|n| n.to_string_lossy().into_owned())
                                    })
                                    .collect();
                                this.notice(
                                    t!(
                                        "tools-exported-wkd-files-for-address-put",
                                        n = n,
                                        domains = names.join(", ")
                                    ),
                                    false,
                                    cx,
                                );
                                if lasting && let Some(first) = domains.first() {
                                    cx.reveal_path(first);
                                }
                            }
                            Err(e) => this.notice(format!("{e:#}"), true, cx),
                        },
                    );
                });
            }
            ToolAction::SetDefaultApp => {
                self.task(
                    cx,
                    |_| set_default_mail_app(),
                    |this, result: anyhow::Result<(String, Option<bool>)>, cx| match result {
                        Ok((msg, status)) => {
                            if let Some(is_default) = status {
                                this.find.default_mail_app = Some(is_default);
                            }
                            this.notice(msg, false, cx);
                        }
                        Err(e) => this.notice(format!("{e:#}"), true, cx),
                    },
                );
            }
        }
        cx.notify();
    }

    /// Refreshes the cached OS default-email-app status on a background thread.
    pub(super) fn refresh_default_app(&mut self, cx: &mut Context<Self>) {
        if self.mobile.on {
            return;
        }
        self.task(
            cx,
            |_| Ok(is_default_mail_app()),
            |this, result: anyhow::Result<Option<bool>>, cx| {
                if let Ok(status) = result {
                    this.find.default_mail_app = status;
                    cx.notify();
                }
            },
        );
    }

    fn publish_keys_hkp(&mut self, server: String, cx: &mut Context<Self>) {
        self.notice(
            t!("tools-publishing-your-public-key-on", server = server),
            false,
            cx,
        );
        self.task(
            cx,
            move |b| {
                let ring = b.keyring();
                let keys = ring.publishable_keys()?;
                anyhow::ensure!(!keys.is_empty(), t!("tools-you-have-no-openpgp-key-of"));
                let mut host = server.clone();
                for key in keys {
                    let armored = key.to_armored_string(Default::default())?;
                    host =
                        crate::sync::keys::publish_hkp(&server, &armored, b.tls_connector_pub()?)?;
                }
                Ok(host)
            },
            |this, result: anyhow::Result<String>, cx| match result {
                Ok(host) => this.notice(
                    t!("tools-published-your-public-key-on-it", host = host),
                    false,
                    cx,
                ),
                Err(e) => this.notice(format!("{e:#}"), true, cx),
            },
        );
    }

    /// Prints the messages `ids` together: through the print preview on
    /// the desktop; on a phone, whose sheet has no room for it, straight
    /// to the system's print dialog.
    fn print_ids(&mut self, ids: Vec<String>, window: PrintWindow, cx: &mut Context<Self>) {
        if !self.mobile.on {
            self.open_print_preview_in(ids, window, cx);
            return;
        }
        let Some(source) = self.print_source(ids, cx) else {
            return;
        };
        self.print_items_in(source, self.print_options, window, cx);
    }

    /// Completes message `id`'s conversation from its server first, where
    /// the server keeps conversations (`Backend::server_conversation`:
    /// JMAP threads, IMAP's THREADID or Gmail's thread ids, Gmail's,
    /// Microsoft's and Exchange's own), as the reader does on opening it,
    /// so what's printed has the messages filed elsewhere or not listed
    /// yet; then calls `then` with the whole conversation
    /// (`conversation_ids`). Asked once per conversation, as the reader's
    /// own (`threads_completed`); a server that can't be reached leaves
    /// the messages here, and says so.
    fn with_whole_conversation(
        &mut self,
        id: String,
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, Vec<String>, &mut Context<Self>) + 'static,
    ) {
        let found = self
            .messages
            .find(&id)
            .map(|m| m.to_mail())
            .or_else(|| self.selected_mail().filter(|m| m.id == id));
        let asked = found.and_then(|m| {
            let thread = m.thread_id().to_owned();
            let a = self.accounts.iter().find(|a| a.id == m.account)?.clone();
            (crate::manage::backend::server_thread::asks_server(&a, &thread)
                && !self.threads_completed.contains(&thread))
            .then_some((a, m, thread))
        });
        let Some((a, m, thread)) = asked else {
            let ids = self.conversation_ids(&id);
            then(self, ids, cx);
            return;
        };
        self.notice(t!("print-finding-conversation"), false, cx);
        self.task(
            cx,
            move |b| {
                let found = b.server_conversation(&a, &m)?;
                Ok(b.with_readable_previews(found))
            },
            move |this, result: anyhow::Result<Vec<Mail>>, cx| {
                let completed = result.is_ok();
                if let Ok(found) = result {
                    this.threads_completed.insert(thread);
                    let mut added = false;
                    for m in found {
                        if !this.messages.contains(&m.id) {
                            this.thread_extras.insert(m.id.clone());
                            this.messages.push(m.into());
                            added = true;
                        }
                    }
                    if added {
                        this.list_revision += 1;
                    }
                    this.status.clear();
                }
                let ids = this.conversation_ids(&id);
                // The document says so too (`print_source` takes it).
                if !completed {
                    this.print_note = Some(t!("print-conversation-not-completed").to_owned());
                }
                then(this, ids, cx);
                this.print_note = None;
                if !completed {
                    // Said in the print preview where it opened (over the
                    // window's notices), else as a notice.
                    let note = t!("print-conversation-not-completed");
                    match this.print_preview.clone() {
                        Some(preview) if this.modal == Some(Modal::PrintPreview) => {
                            preview.update(cx, |p, cx| p.set_note(note.to_owned(), cx));
                        }
                        _ => this.notice(note, true, cx),
                    }
                }
            },
        );
    }

    /// The whole conversation of message `id`, as the reader shows it
    /// (every message of it loaded, other mailboxes' too), oldest first;
    /// copies of one message (by Message-ID) once. Just `id` when it has
    /// none.
    pub(super) fn conversation_ids(&self, id: &str) -> Vec<String> {
        let Some(m) = self
            .messages
            .find(id)
            .map(|m| m.to_mail())
            .or_else(|| self.selected_mail().filter(|m| m.id == id))
        else {
            return vec![id.to_owned()];
        };
        let rows = self.thread(&m);
        let mut dated: Vec<(i64, &Mail)> = self
            .messages
            .rows_at(&rows)
            .into_iter()
            .flatten()
            .filter(|x| !x.pending)
            .map(|x| (x.date, &**x))
            .collect();
        if !dated.iter().any(|(_, x)| x.id == m.id) {
            dated.push((m.date, &m));
        }
        // Oldest first; the conversation's own order where dates tie.
        dated.sort_by_key(|(date, _)| *date);
        let mut message_ids = HashSet::new();
        dated
            .into_iter()
            .filter(|(_, x)| {
                let key = x.message_id.trim();
                key.is_empty() || message_ids.insert(key.to_ascii_lowercase())
            })
            .map(|(_, x)| x.id.clone())
            .collect()
    }

    /// Whether message `m` has a conversation of more than itself to print.
    /// The open message's comes from the reader's own; another's (a menu's)
    /// is worked out once per list revision.
    pub(super) fn has_conversation(&self, m: &Mail) -> bool {
        if m.pending {
            return false;
        }
        let open = self
            .thread_cache
            .borrow()
            .as_ref()
            .is_some_and(|(id, revision, _)| id == &m.id && *revision == self.list_revision);
        if open || self.selected.as_deref() == Some(m.id.as_str()) {
            return self.thread(m).len() > 1;
        }
        if let Some((id, revision, size)) = &*self.conversation_size_cache.borrow()
            && id == &m.id
            && *revision == self.list_revision
        {
            return *size > 1;
        }
        let size = self.listed_conversation(m).len();
        *self.conversation_size_cache.borrow_mut() = Some((m.id.clone(), self.list_revision, size));
        size > 1
    }

    /// The messages `ids` that can be found, in the order given (each once,
    /// at most `printing::MAX_BATCH`), to print or save: who each is from
    /// and when, as the reader says it, and whether its remote pictures
    /// are shown, as the reader shows them. Each is read whole only when
    /// it is laid out or written (`MessagesSource`); one that can't be
    /// (offline, say) is printed from what the list has of it, and says so.
    pub(super) fn print_source(
        &mut self,
        ids: Vec<String>,
        cx: &mut Context<Self>,
    ) -> Option<Arc<dyn PrintSource>> {
        let open = self.selected_mail();
        let mut seen = HashSet::new();
        let mut items = Vec::new();
        let mut accounts = Vec::new();
        let mut more = false;
        for id in ids {
            if !seen.insert(id.clone()) {
                continue;
            }
            if items.len() >= printing::MAX_BATCH {
                more = true;
                break;
            }
            let listed = self.messages.find(&id).map(|m| &**m);
            let m = open
                .as_ref()
                .filter(|m| m.id == id && (m.body.is_some() || m.html.is_some()))
                .or(listed)
                .filter(|m| !m.pending)
                .cloned();
            let Some(m) = m else {
                continue;
            };
            let whole = m.body.is_some() || m.html.is_some();
            accounts.push(if whole { None } else { self.account_of(&m) });
            items.push(PrintItem {
                remote: !self.reading_options(&m).block_remote,
                trackers: self.tracker_policy(),
                from: printed_from(&m),
                date: date_full(m.date),
                incomplete: false,
                mail: m,
            });
        }
        if more {
            self.notice(
                t!("print-only-the-first", count = printing::MAX_BATCH),
                false,
                cx,
            );
        }
        if items.is_empty() {
            return None;
        }
        Some(Arc::new(MessagesSource::new(
            items,
            accounts,
            self.backend.clone(),
            self.print_note.take(),
        )))
    }

    /// The messages selected in the list, in the list's order.
    pub(super) fn selected_in_order(&self) -> Vec<String> {
        self.messages
            .entries()
            .iter()
            .filter(|m| self.selection.contains(&*m.id))
            .map(|m| m.id.to_string())
            .collect()
    }

    /// Opens the print preview for the messages `ids`; each is read whole
    /// as the preview lays it out.
    pub(super) fn open_print_preview(
        &mut self,
        ids: Vec<String>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_print_preview_in(ids, PrintWindow::of(w), cx);
    }

    /// `open_print_preview` for the window `window` describes.
    fn open_print_preview_in(
        &mut self,
        ids: Vec<String>,
        window: PrintWindow,
        cx: &mut Context<Self>,
    ) {
        // Windows' print dialog belongs to the window Print came from.
        #[cfg(windows)]
        let owner = window.owner;
        let scale = window.scale;
        let Some(source) = self.print_source(ids, cx) else {
            return;
        };
        let options = self.print_options;
        let colors = self.colors();
        let preview =
            cx.new(|cx| print_preview::PrintPreview::new(source, options, colors, scale, cx));
        let subscription = cx.subscribe(
            &preview,
            move |this, preview, e: &print_preview::PreviewEvent, cx| {
                use print_preview::PreviewEvent;
                match e {
                    PreviewEvent::Changed(o) => {
                        this.print_options = *o;
                        this.save_preference(printing::PREFERENCE, &o.to_json(), cx, |_, _| {});
                    }
                    PreviewEvent::Print(o) => {
                        let source = preview.read(cx).source();
                        this.close_print_preview(cx);
                        #[cfg(windows)]
                        this.print_on_windows(owner, source, *o, cx);
                        #[cfg(not(windows))]
                        this.print_as_pdf(source, *o, cx);
                    }
                    PreviewEvent::Save(format, o) => {
                        let source = preview.read(cx).source();
                        this.save_items(source, *o, *format, cx);
                    }
                    PreviewEvent::Cancel => this.close_print_preview(cx),
                }
            },
        );
        self.print_preview = Some(preview);
        self.print_preview_subscription = Some(subscription);
        self.status.clear();
        self.error = false;
        self.modal = Some(Modal::PrintPreview);
        self.anim += 1;
        cx.notify();
    }

    /// Closes the print preview, letting go of its pages.
    pub(super) fn close_print_preview(&mut self, cx: &mut Context<Self>) {
        if self.modal == Some(Modal::PrintPreview) {
            self.modal = None;
        }
        self.print_preview = None;
        cx.notify();
    }

    /// Prints a document of Picacho's own (the calendar), `html` under the
    /// heading `title`, as a message is printed: Windows' print dialog
    /// owned by `w`, AppKit's on macOS, the desktop portal's on Linux.
    pub(super) fn print_document(
        &mut self,
        title: String,
        html: String,
        w: &Window,
        cx: &mut Context<Self>,
    ) {
        let item = PrintItem {
            mail: Mail {
                subject: title,
                html: Some(html).into(),
                ..Default::default()
            },
            from: String::new(),
            date: String::new(),
            remote: false,
            trackers: self.tracker_policy(),
            incomplete: false,
        };
        self.print_items(Arc::new(vec![item]), PrintOptions::default(), w, cx);
    }

    /// Prints the messages of `source` laid out as `options` say, through
    /// the system's print dialog (owned by `w` on Windows).
    pub(super) fn print_items(
        &mut self,
        source: Arc<dyn PrintSource>,
        options: PrintOptions,
        w: &Window,
        cx: &mut Context<Self>,
    ) {
        self.print_items_in(source, options, PrintWindow::of(w), cx);
    }

    /// `print_items` for the window `window` describes.
    fn print_items_in(
        &mut self,
        source: Arc<dyn PrintSource>,
        options: PrintOptions,
        window: PrintWindow,
        cx: &mut Context<Self>,
    ) {
        #[cfg(windows)]
        self.print_on_windows(window.owner, source, options, cx);
        #[cfg(not(windows))]
        {
            let _ = window;
            self.print_as_pdf(source, options, cx);
        }
    }

    /// Asks where to save the messages `ids` as `format`, then saves them,
    /// laid out with the print options.
    fn save_messages(&mut self, ids: Vec<String>, format: SaveFormat, cx: &mut Context<Self>) {
        let options = self.print_options;
        if let Some(source) = self.print_source(ids, cx) {
            self.save_items(source, options, format, cx);
        }
    }

    /// Asks where to save the messages of `source` as `format`, then
    /// writes them there as one file, laid out (for a PDF) or headed (for
    /// HTML and text) as `options` say, on a thread of its own.
    pub(super) fn save_items(
        &mut self,
        source: Arc<dyn PrintSource>,
        options: PrintOptions,
        format: SaveFormat,
        cx: &mut Context<Self>,
    ) {
        if source.is_empty() {
            return;
        }
        let name = printing::file_name_of(source.as_ref(), format.extension());
        let start = self.save_start();
        self.ask_save_file(start, &name, cx, move |this, mut target, cx| {
            this.notice(
                match format {
                    SaveFormat::Pdf => t!("tools-saving-pdf"),
                    SaveFormat::Html | SaveFormat::Text => t!("print-saving"),
                },
                false,
                cx,
            );
            let total = source.len();
            this.export_job(
                total,
                cx,
                move |progress| {
                    let counted = Counted {
                        source: source.as_ref(),
                        progress,
                    };
                    let mut archival = false;
                    let mut outlined = 0;
                    let mut truncated = false;
                    write_atomically(target.path(), |out| match format {
                        SaveFormat::Pdf => {
                            let exported = crate::display::html::print::source_pdf(
                                source.as_ref(),
                                &options,
                                None,
                                crate::display::html::print::Control {
                                    progress: Some(progress),
                                    ..Default::default()
                                },
                            )?;
                            archival = exported.archival;
                            outlined = exported.outlined;
                            truncated = exported.truncated;
                            out.write_all(&exported.bytes)?;
                            Ok(())
                        }
                        SaveFormat::Html => {
                            Ok(printing::write_messages_html(&counted, &options, out)?)
                        }
                        SaveFormat::Text => {
                            Ok(printing::write_messages_text(&counted, &options, out)?)
                        }
                    })?;
                    target.commit()?;
                    Ok(Saved {
                        not_archival: options.archival && !archival,
                        outlined,
                        truncated,
                        failed: source.failed(),
                    })
                },
                move |this, result: anyhow::Result<Saved>, cx| {
                    match (&result, format) {
                        (Ok(saved), SaveFormat::Pdf) if saved.outlined > 0 => {
                            this.notice(t!("print-saved-archival-outlined"), false, cx)
                        }
                        (Ok(saved), SaveFormat::Pdf) if saved.not_archival => {
                            this.notice(t!("print-saved-not-archival"), false, cx)
                        }
                        (Ok(_), SaveFormat::Pdf) => {
                            this.notice(t!("tools-saved-as-pdf"), false, cx)
                        }
                        (Ok(_), SaveFormat::Html) => {
                            this.notice(t!("print-saved-as-html"), false, cx)
                        }
                        (Ok(_), SaveFormat::Text) => {
                            this.notice(t!("print-saved-as-text"), false, cx)
                        }
                        (Err(e), SaveFormat::Pdf) => this.notice(
                            t!("tools-couldnt-save-the-pdf", e = format!("{:#}", e)),
                            true,
                            cx,
                        ),
                        (Err(e), _) => {
                            this.notice(t!("print-couldnt-save", e = format!("{:#}", e)), true, cx)
                        }
                    }
                    if let Ok(saved) = result {
                        this.report_saved(&saved, cx);
                    }
                },
            );
        });
    }

    /// Says what of a save or print wasn't as asked: messages printed from
    /// their previews, or left out or cut short past the most pages.
    fn report_saved(&mut self, saved: &Saved, cx: &mut Context<Self>) {
        if saved.failed > 0 {
            self.notice(
                t!("print-some-couldnt-be-read", count = saved.failed),
                true,
                cx,
            );
        } else if saved.truncated {
            self.notice(t!("print-too-many-pages"), true, cx);
        }
    }

    /// Runs `job` (laying out and writing many messages, which may take
    /// minutes) on a thread of its own rather than the background pool,
    /// showing how many of `total` messages it got through as it goes
    /// (the count it sets), then calls `done` with what it returned.
    fn export_job<T: Send + 'static>(
        &mut self,
        total: usize,
        cx: &mut Context<Self>,
        job: impl FnOnce(&AtomicUsize) -> anyhow::Result<T> + Send + 'static,
        done: impl FnOnce(&mut Self, anyhow::Result<T>, &mut Context<Self>) + 'static,
    ) {
        let progress = Arc::new(AtomicUsize::new(0));
        let (finished, mut result) = futures::channel::oneshot::channel();
        let counter = progress.clone();
        let started = crate::sys::thread::Builder::new()
            .name("export".into())
            .spawn(move || {
                let outcome =
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| job(&counter)))
                        .unwrap_or_else(|_| {
                            Err(anyhow::anyhow!(t!(
                                "ui-something-went-wrong-while-doing-this"
                            )))
                        });
                let _ = finished.send(outcome);
            });
        if let Err(e) = started {
            done(self, Err(e.into()), cx);
            return;
        }
        self.busy += 1;
        let mut done = Some(done);
        cx.spawn(async move |this, cx| {
            let mut shown = 0usize;
            loop {
                let tick = Box::pin(cx.background_executor().timer(Duration::from_millis(500)));
                match futures::future::select(&mut result, tick).await {
                    futures::future::Either::Left((outcome, _)) => {
                        let outcome = outcome.unwrap_or_else(|_| {
                            Err(anyhow::anyhow!(t!(
                                "ui-something-went-wrong-while-doing-this"
                            )))
                        });
                        let _ = this.update(cx, |this, cx| {
                            this.busy = this.busy.saturating_sub(1);
                            if let Some(done) = done.take() {
                                done(this, outcome, cx);
                            }
                            cx.notify();
                        });
                        break;
                    }
                    futures::future::Either::Right(_) => {
                        let now = progress.load(AtomicOrdering::Relaxed).min(total);
                        if total > 1 && now != shown {
                            shown = now;
                            let alive = this.update(cx, |this, cx| {
                                this.progress_notice(
                                    t!("print-progress", done = now, count = total),
                                    cx,
                                );
                            });
                            if alive.is_err() {
                                break;
                            }
                        }
                    }
                }
            }
        })
        .detach();
    }

    /// Shows how far a long job got, without announcing each step (the
    /// job's start and end are), and kept until the next notice.
    fn progress_notice(&mut self, text: String, cx: &mut Context<Self>) {
        self.status = text;
        self.error = false;
        self.undo = None;
        self.notice_generation += 1;
        cx.notify();
    }

    /// Prints the messages of `source` as a PDF through the system's
    /// print dialog: AppKit's on macOS (on this thread), the desktop
    /// portal's on Linux (or the PDF viewer, without one), the print
    /// framework's on Android and `UIPrintInteractionController`'s on iOS.
    /// Laid out on a thread of its own.
    #[cfg(not(windows))]
    fn print_as_pdf(
        &mut self,
        source: Arc<dyn PrintSource>,
        options: PrintOptions,
        cx: &mut Context<Self>,
    ) {
        if source.is_empty() {
            return;
        }
        // Print isn't offered then, but a keyboard's shortcut still asks.
        if !crate::display::html::print::printing_available() {
            self.notice(
                t!(
                    "tools-couldnt-print-the-message",
                    e = t!("html-print-printing-isnt-available-on-this-device")
                ),
                true,
                cx,
            );
            return;
        }
        let title = printing::title_of(source.as_ref());
        #[cfg(target_os = "macos")]
        let title_mac = title.clone();
        self.notice(t!("tools-preparing-to-print"), false, cx);
        // A printout isn't kept: no archival PDF.
        let options = PrintOptions {
            archival: false,
            ..options
        };
        let total = source.len();
        self.export_job(
            total,
            cx,
            move |progress| {
                let exported = crate::display::html::print::source_pdf(
                    source.as_ref(),
                    &options,
                    None,
                    crate::display::html::print::Control {
                        progress: Some(progress),
                        ..Default::default()
                    },
                )?;
                let saved = Saved {
                    not_archival: false,
                    outlined: 0,
                    truncated: exported.truncated,
                    failed: source.failed(),
                };
                // macOS shows its print dialog on the main thread, below.
                #[cfg(target_os = "macos")]
                return Ok((exported.bytes, None, saved));
                #[cfg(not(target_os = "macos"))]
                {
                    let page = crate::display::html::print::page_for(&options);
                    let how =
                        crate::display::html::print::print_pdf(&exported.bytes, &title, page)?;
                    Ok((Vec::new(), Some(how), saved))
                }
            },
            move |this,
                  result: anyhow::Result<(
                Vec<u8>,
                Option<crate::display::html::print::Printed>,
                Saved,
            )>,
                  cx| {
                use crate::display::html::print::Printed;
                match result {
                    #[cfg(target_os = "macos")]
                    Ok((pdf, None, saved)) => {
                        this.report_saved(&saved, cx);
                        if let Err(e) =
                            crate::display::html::print::print_pdf_macos(&pdf, &title_mac)
                        {
                            this.notice(
                                t!("tools-couldnt-print-the-message", e = format!("{:#}", e)),
                                true,
                                cx,
                            );
                        }
                    }
                    Ok((_, how, saved)) => {
                        if how == Some(Printed::Viewer) {
                            this.notice(t!("tools-opened-the-message-as-a-pdf"), false, cx);
                        } else {
                            this.status.clear();
                        }
                        this.report_saved(&saved, cx);
                    }
                    Err(e) => this.notice(
                        t!("tools-couldnt-print-the-message", e = format!("{:#}", e)),
                        true,
                        cx,
                    ),
                }
            },
        );
    }

    /// Prints the messages of `source` with Windows' print dialog, owned
    /// by window `owner`, and Windows' print system
    /// (`html::print_windows`), on a thread of its own: the dialog waits
    /// for the person printing, and laying the messages out on the
    /// printer's paper and sending them take a moment.
    #[cfg(windows)]
    fn print_on_windows(
        &mut self,
        owner: Option<isize>,
        source: Arc<dyn PrintSource>,
        options: PrintOptions,
        cx: &mut Context<Self>,
    ) {
        use futures::StreamExt as _;
        enum Event {
            /// The dialog closed with Print: the messages are being laid out.
            Preparing,
            /// This many messages of how many are laid out.
            Progress(usize, usize),
            /// Sent to this printer, or `None`: the dialog was closed.
            Done(anyhow::Result<Option<String>>, Saved),
        }
        /// `source`, saying how far laying it out got as each message is
        /// read whole.
        struct Reporting<'a> {
            source: &'a dyn PrintSource,
            events: futures::channel::mpsc::UnboundedSender<Event>,
        }
        impl PrintSource for Reporting<'_> {
            fn len(&self) -> usize {
                self.source.len()
            }
            fn listed(&self, i: usize) -> Option<&PrintItem> {
                self.source.listed(i)
            }
            fn whole(&self, i: usize) -> Option<PrintItem> {
                let _ = self
                    .events
                    .unbounded_send(Event::Progress(i, self.source.len()));
                self.source.whole(i)
            }
            fn failed(&self) -> usize {
                self.source.failed()
            }
            fn note(&self) -> Option<&str> {
                self.source.note()
            }
        }
        if source.is_empty() {
            return;
        }
        let Some(owner) = owner else {
            self.notice(
                t!(
                    "tools-couldnt-print-the-message",
                    e = t!("tools-no-window-to-print-from")
                ),
                true,
                cx,
            );
            return;
        };
        // A printout isn't kept: no archival PDF.
        let options = PrintOptions {
            archival: false,
            ..options
        };
        let (events, mut received) = futures::channel::mpsc::unbounded::<Event>();
        let title = printing::title_of(source.as_ref());
        let started = crate::sys::thread::Builder::new()
            .name("print".into())
            .spawn(move || {
                let progress = events.clone();
                let reporting = Reporting {
                    source: source.as_ref(),
                    events: events.clone(),
                };
                let truncated = std::cell::Cell::new(false);
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    crate::display::html::print_windows::print_message(
                        owner,
                        &title,
                        |paper| {
                            let exported = crate::display::html::print::source_pdf(
                                &reporting,
                                &options,
                                paper,
                                Default::default(),
                            )?;
                            truncated.set(exported.truncated);
                            Ok(exported.bytes)
                        },
                        move || {
                            let _ = progress.unbounded_send(Event::Preparing);
                        },
                    )
                }))
                .unwrap_or_else(|_| {
                    Err(anyhow::anyhow!(t!(
                        "ui-something-went-wrong-while-doing-this"
                    )))
                });
                let saved = Saved {
                    not_archival: false,
                    outlined: 0,
                    truncated: truncated.get(),
                    failed: source.failed(),
                };
                let _ = events.unbounded_send(Event::Done(result, saved));
            });
        if let Err(e) = started {
            self.notice(
                t!("tools-couldnt-print-the-message", e = e.to_string()),
                true,
                cx,
            );
            return;
        }
        cx.spawn(async move |this, cx| {
            while let Some(event) = received.next().await {
                let done = matches!(event, Event::Done(..));
                let _ = this.update(cx, |this, cx| match event {
                    Event::Preparing => this.notice(t!("tools-preparing-to-print"), false, cx),
                    Event::Progress(done, count) => {
                        if count > 1 {
                            this.progress_notice(
                                t!("print-progress", done = done, count = count),
                                cx,
                            );
                        }
                    }
                    Event::Done(Ok(Some(printer)), saved) => {
                        this.notice(
                            t!("tools-sent-to-the-printer", printer = printer),
                            false,
                            cx,
                        );
                        this.report_saved(&saved, cx);
                    }
                    Event::Done(Ok(None), _) => {}
                    Event::Done(Err(e), _) => this.notice(
                        t!("tools-couldnt-print-the-message", e = format!("{:#}", e)),
                        true,
                        cx,
                    ),
                });
                if done {
                    break;
                }
            }
        })
        .detach();
    }

    /// Acts on what Picacho was opened with (`launch`): writes to `mailto:`
    /// addresses, shows email files, and attaches shared files to a new
    /// message (the one a `mailto:` just started, if any).
    pub(super) fn take_launch_requests(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        // Locked: they wait, queued, until unlocked (drawn again then).
        if self.lock.locked {
            return;
        }
        let requests = crate::display::launch::take();
        if requests.is_empty() {
            return;
        }
        let mut started: Option<Entity<Composer>> = None;
        let mut files = Vec::new();
        let mut shares = false;
        for request in requests {
            if crate::display::launch::is_shares(&request) {
                // macOS's Share menu: collected off this thread, each share
                // a message of its own.
                shares = true;
            } else if let Some(action) = crate::manage::widgets::WidgetAction::parse(&request) {
                self.open_widget_action(action, w, cx);
            } else if let Some(target) = request.strip_prefix(crate::display::launch::NOTIFICATION)
            {
                // A notification tapped (or Reply pressed) while Picacho ran
                // in the background, which started this window for it.
                if let Ok(target) = serde_json::from_str(target) {
                    self.open_notified(target, w, cx);
                }
            } else if request.starts_with(crate::manage::automation::COMPOSE_REQUEST) {
                // The command line's `picacho compose`, checked again: its
                // files may have gone since.
                if let Some(compose) = crate::manage::automation::Compose::from_request(&request) {
                    self.compose_from_cli(compose, w, cx);
                }
            } else if let Some(path) = request.strip_prefix("attach:") {
                // Shared to Picacho from a phone's Share sheet; elsewhere
                // `launch::request` refuses them.
                files.push(std::path::PathBuf::from(path));
            } else if let Some(path) = request.strip_prefix("file:") {
                // A Windows Search result: the file Picacho wrote for a
                // message opens that message, where it is now.
                let action =
                    crate::manage::system_search::link_for_file(std::path::Path::new(path))
                        .and_then(|link| crate::manage::widgets::WidgetAction::parse(&link));
                match action {
                    Some(action) => self.open_widget_action(action, w, cx),
                    None => self.open_eml_file(std::path::Path::new(path), w, cx),
                }
            } else {
                self.compose_mailto(&request, w, cx);
                started = self.composers.last().cloned();
            }
        }
        if !files.is_empty() {
            let composer = match started {
                Some(c) => Some(c),
                None => {
                    self.compose_with(0, None, None, None, None, w, cx);
                    self.composers.last().cloned()
                }
            };
            if let Some(composer) = composer {
                composer.update(cx, |c, cx| c.add_files(files, cx));
            }
        }
        if shares {
            self.take_shares(w, cx);
        }
        w.activate_window();
    }

    /// Takes what macOS's Share extension left in the App Group container
    /// (`manage::shares`): read and moved off this thread, then each share
    /// starts a message with its subject, text and files.
    #[cfg(target_os = "macos")]
    fn take_shares(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let data = self.backend.store.path.clone();
        let collecting = cx.background_spawn(async move {
            use crate::manage::shares;
            let taken = shares::collect(&data);
            // Taken a few at a time: whether more wait.
            let more = taken.len() >= shares::MAX_SHARES && shares::waiting();
            (taken, more)
        });
        cx.spawn_in(w, async move |this, cx| {
            let (shares, more) = collecting.await;
            if shares.is_empty() {
                return;
            }
            let _ = this.update_in(cx, |this, w, cx| {
                for share in shares {
                    this.open_share(share, w, cx);
                }
                w.activate_window();
            });
            if more {
                crate::display::launch::push(crate::manage::shares::LINK.to_owned());
            }
        })
        .detach();
    }

    #[cfg(not(target_os = "macos"))]
    fn take_shares(&mut self, _: &mut Window, _: &mut Context<Self>) {}

    /// A new message from one share: its subject and text, as a `mailto:`
    /// link's would be (without a link's length limit), and its files.
    #[cfg(target_os = "macos")]
    fn open_share(
        &mut self,
        share: crate::manage::shares::Share,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let before = self.composers.len();
        self.compose_link(
            super::links::Mailto {
                subject: share.subject,
                body: share.text,
                ..Default::default()
            },
            w,
            cx,
        );
        // None when no composer could open (still setting up an account).
        if self.composers.len() > before
            && let Some(composer) = self.composers.last().cloned()
            && !share.files.is_empty()
        {
            composer.update(cx, |c, cx| c.add_files(share.files, cx));
        }
    }

    /// Opens what a home-screen widget asked for: an inbox (one account or
    /// All Accounts), a specific inbox message, a new composer, or Calendar.
    pub(super) fn open_widget_action(
        &mut self,
        action: crate::manage::widgets::WidgetAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use crate::manage::widgets::WidgetAction;
        if self.onboarding || self.retired {
            return;
        }
        self.menu = None;
        self.presets_for = None;
        if self.modal == Some(Modal::Settings) {
            self.modal = None;
        }
        match action {
            WidgetAction::Inbox { account } => {
                let target_account = match account {
                    Some(id) if self.accounts.iter().any(|a| a.id == id) => Some(id),
                    _ if self.shows_all_mail() => Some(ALL_MAIL.to_owned()),
                    _ => self.accounts.first().map(|a| a.id.clone()),
                };
                if target_account.is_some() {
                    self.open_mailbox(target_account, Folder::Inbox.into(), w, cx);
                    if self.mobile.on {
                        self.mobile.mailboxes = false;
                        self.mobile_pushed(cx);
                    }
                }
            }
            WidgetAction::Message { account, id } => {
                // Messages linked from Packages/Receipts widgets may live in
                // Archive or another folder rather than Inbox. A link names
                // a message kept here, of that account, or opens its inbox:
                // `picacho:` links can come from anywhere (a web page), and
                // they only ever show what is here.
                // Looked up off the window's thread (the cache's reader may
                // wait on a sync), then opened in the window.
                let backend = self.backend.clone();
                let found = {
                    let (id, account) = (id.clone(), account.clone());
                    cx.background_spawn(async move {
                        backend
                            .store
                            .message(&id)
                            .ok()
                            .flatten()
                            .filter(|m| m.account == account)
                            .map(|m| m.mailbox())
                    })
                };
                cx.spawn_in(w, async move |this, cx| {
                    let mailbox = found.await;
                    let _ = this.update_in(cx, |this, w, cx| {
                        let Some(mailbox) = mailbox else {
                            let account =
                                Some(account).filter(|a| this.accounts.iter().any(|x| &x.id == a));
                            this.open_widget_action(WidgetAction::Inbox { account }, w, cx);
                            return;
                        };
                        this.open_notified(
                            crate::display::notify::Target {
                                account,
                                mailbox,
                                message: Some(id),
                                messages: Vec::new(),
                                action: None,
                                join: None,
                                link: None,
                                reminder: None,
                            },
                            w,
                            cx,
                        );
                    });
                })
                .detach();
            }
            WidgetAction::Draft { account, id } => {
                // A draft of that account kept here opens in a composer
                // (`picacho open`, after a program wrote it); anything else
                // opens the account's Drafts. Like a message's, the link
                // may come from anywhere: it only ever shows what is here,
                // and opening a draft sends nothing.
                let backend = self.backend.clone();
                let found = {
                    let (id, account) = (id.clone(), account.clone());
                    cx.background_spawn(async move {
                        backend
                            .store
                            .draft(&id)
                            .ok()
                            .flatten()
                            .filter(|d| d.account == account)
                    })
                };
                cx.spawn_in(w, async move |this, cx| {
                    let draft = found.await;
                    let _ = this.update_in(cx, |this, w, cx| match draft {
                        Some(d) => {
                            if this.account.as_deref() != Some(d.account.as_str()) {
                                this.open_mailbox(
                                    Some(d.account.clone()),
                                    Folder::Drafts.into(),
                                    w,
                                    cx,
                                );
                            }
                            this.open_draft(d, w, cx);
                        }
                        None if this.accounts.iter().any(|a| a.id == account) => {
                            this.open_mailbox(Some(account), Folder::Drafts.into(), w, cx);
                        }
                        None => {
                            this.open_widget_action(WidgetAction::Inbox { account: None }, w, cx)
                        }
                    });
                })
                .detach();
            }
            WidgetAction::Compose { account } => {
                if let Some(id) = account
                    && self.accounts.iter().any(|a| a.id == id)
                    && self.account.as_deref() != Some(id.as_str())
                {
                    self.open_mailbox(Some(id), Folder::Inbox.into(), w, cx);
                }
                self.compose_with(0, None, None, None, None, w, cx);
            }
            WidgetAction::Calendar => {
                self.cal_action(
                    calendar_views::CalAction::Open(calendar_views::AppView::Calendar),
                    w,
                    cx,
                );
                if self.mobile.on {
                    self.mobile.mailboxes = false;
                    self.mobile_pushed(cx);
                }
            }
            WidgetAction::Packages { account } => {
                let target_account = match account {
                    Some(id) if self.accounts.iter().any(|a| a.id == id) => Some(id),
                    _ if self.shows_all_mail() => Some(ALL_MAIL.to_owned()),
                    _ => self.accounts.first().map(|a| a.id.clone()),
                };
                if let Some(id) = target_account {
                    self.open_summary(id, w, cx);
                    self.summary_packages = true;
                    self.summary_receipts = false;
                    self.summary_digest = false;
                    if self.mobile.on {
                        self.mobile.mailboxes = false;
                        self.mobile_pushed(cx);
                    }
                }
            }
            WidgetAction::Receipts { account } => {
                let target_account = match account {
                    Some(id) if self.accounts.iter().any(|a| a.id == id) => Some(id),
                    _ if self.shows_all_mail() => Some(ALL_MAIL.to_owned()),
                    _ => self.accounts.first().map(|a| a.id.clone()),
                };
                if let Some(id) = target_account {
                    self.open_summary(id, w, cx);
                    self.summary_receipts = true;
                    self.summary_packages = false;
                    self.summary_digest = false;
                    if self.mobile.on {
                        self.mobile.mailboxes = false;
                        self.mobile_pushed(cx);
                    }
                }
            }
            WidgetAction::Trips { account } => {
                let target_account = match account {
                    Some(id) if self.accounts.iter().any(|a| a.id == id) => Some(id),
                    _ if self.shows_all_mail() => Some(ALL_MAIL.to_owned()),
                    _ => self.accounts.first().map(|a| a.id.clone()),
                };
                if let Some(id) = target_account {
                    self.open_summary(id, w, cx);
                    self.summary_trips = true;
                    self.summary_packages = false;
                    self.summary_receipts = false;
                    self.summary_digest = false;
                    if self.mobile.on {
                        self.mobile.mailboxes = false;
                        self.mobile_pushed(cx);
                    }
                }
            }
            WidgetAction::Panel => {
                #[cfg(not(any(
                    target_os = "android",
                    target_os = "ios",
                    target_family = "wasm"
                )))]
                self.open_widget_window(w, cx);
            }
            // Its meeting, as the calendar has it now; gone (or without
            // one since), the Calendar.
            WidgetAction::Join { uid, start } => match self.backend.event_meeting(&uid, start) {
                Some(m) => self.join_meeting(&m.url, cx),
                None => self.open_widget_action(WidgetAction::Calendar, w, cx),
            },
        }
        cx.notify();
    }

    /// A button on a new-mail notification: Mark as Read, Archive, Delete
    /// (each for every message it announced), or Reply (which brings the
    /// window forward with a reply to the latest).
    pub(super) fn quick_action(
        &mut self,
        target: crate::display::notify::Target,
        action: &str,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // A calendar reminder's Dismiss or Snooze: no account of its own.
        if crate::display::notify::is_reminder_action(action) {
            if target.reminder_ref().is_none() {
                return;
            }
            if self.lock.locked {
                if self.lock.deferred.len() < 256 {
                    self.lock
                        .deferred
                        .push(super::applock::Deferred::Quick(target, action.to_owned()));
                }
                return;
            }
            let action = action.to_owned();
            self.task(
                cx,
                move |b| crate::display::notify::act_on_reminder(&b, &target, &action),
                |this, result: anyhow::Result<()>, cx| {
                    if let Err(e) = result {
                        this.notice(format!("{e:#}"), true, cx);
                    }
                    cx.notify();
                },
            );
            return;
        }
        if !self.accounts.iter().any(|a| a.id == target.account) {
            return;
        }
        if self.lock.locked {
            // Bounded: a flood of presses while locked keeps the latest.
            if self.lock.deferred.len() < 256 {
                self.lock
                    .deferred
                    .push(super::applock::Deferred::Quick(target, action.to_owned()));
            }
            return;
        }
        if action == "reply" {
            let Some(id) = target.message.clone() else {
                return;
            };
            // Found and decrypted off the window's thread (the cache's
            // reader may wait on a sync; a security key may be asked), the
            // reply then written in the window.
            let backend = self.backend.clone();
            let found = cx.background_spawn(async move {
                let store = &backend.store;
                let m = store
                    .message(&id)
                    .ok()
                    .flatten()
                    .or_else(|| store.by_message_id(&id).ok().flatten())?;
                backend.with_readable(vec![m]).pop()
            });
            cx.spawn_in(w, async move |this, cx| {
                let Some(m) = found.await else { return };
                let _ = this.update_in(cx, |this, w, cx| {
                    w.activate_window();
                    cx.activate(true);
                    this.compose_reply(1, Some(m), None, w, cx);
                });
            })
            .detach();
            return;
        }
        let Some(change) = crate::display::notify::quick_change(action) else {
            return;
        };
        // Listed here: changed at once, as from the list.
        let ids = target.message_ids();
        let keys: HashSet<u64> = ids
            .iter()
            .map(|id| crate::manage::conversation::message_key(id))
            .filter(|&k| k != 0)
            .collect();
        let listed: Vec<String> = self
            .messages
            .entries()
            .iter()
            .filter(|x| {
                ids.iter().any(|id| *id == *x.id)
                    || (x.facts.message != 0 && keys.contains(&x.facts.message))
            })
            .map(|x| x.id.to_string())
            .collect();
        if !listed.is_empty() && listed.len() == ids.len() {
            self.apply(listed, change, cx);
            return;
        }
        self.task(
            cx,
            move |b| crate::display::notify::act(&b, &target, change),
            |this, result: anyhow::Result<()>, cx| {
                if let Err(e) = result {
                    this.notice(format!("{e:#}"), true, cx);
                }
                this.reload_cached(cx);
                this.refresh_counts(cx);
            },
        );
    }

    /// The buttons beside an attachment in the reader.
    pub(super) fn attachment_buttons(
        &self,
        i: usize,
        a: &Attachment,
        cx: &Context<Self>,
    ) -> Vec<AnyElement> {
        let mut buttons = Vec::new();
        let m_id = self.selected.clone().unwrap_or_default();
        if is_image(a) {
            let shown = self.image_previews.contains_key(&(m_id.clone(), i));
            buttons.push(
                self.button(
                    format!("attachment-image-{i}"),
                    if shown {
                        t!("tools-hide")
                    } else {
                        t!("tools-preview")
                    },
                    "image",
                    Action::Tools(ToolAction::PreviewImage(i)),
                    false,
                    cx,
                )
                .into_any_element(),
            );
        } else if super::attachment_preview::previewable(a).is_some()
            || self
                .selected_ref()
                .is_some_and(|m| self.server_previewable(m, a))
        {
            // PDFs, text, code, tables and documents: shown inside
            // Picacho, read only, rather than opened in another app.
            buttons.push(
                self.button(
                    format!("attachment-view-{i}"),
                    t!("tools-preview"),
                    "eye",
                    Action::Tools(ToolAction::PreviewDocument(i)),
                    false,
                    cx,
                )
                .into_any_element(),
            );
        }
        buttons.push(
            self.button(
                format!("attachment-open-{i}"),
                t!("tools-open"),
                "external",
                Action::Tools(ToolAction::OpenAttachment(i)),
                false,
                cx,
            )
            .into_any_element(),
        );
        let more: Vec<Entry> = [
            cfg!(target_os = "macos").then(|| {
                entry(
                    t!("tools-quick-look"),
                    "preview",
                    Action::Tools(ToolAction::QuickLook(i)),
                )
            }),
            cfg!(not(any(target_os = "android", target_os = "ios"))).then(|| {
                entry(
                    t!("tools-open-with"),
                    "external",
                    Action::Tools(ToolAction::OpenWith(i)),
                )
            }),
            Some(entry(
                if cfg!(target_os = "macos") {
                    t!("tools-show-in-finder")
                } else {
                    t!("tools-show-in-folder")
                },
                "download",
                Action::Tools(ToolAction::RevealAttachment(i)),
            )),
            Some(entry(
                t!("tools-save"),
                "download",
                Action::SaveAttachment(i),
            )),
            // Taken out of the message, to free room: saved first, or not.
            Some(Entry::Separator),
            Some(entry(
                t!("tools-detach"),
                "download",
                Action::DetachAttachments(m_id.clone(), Some(i)),
            )),
            Some(danger(
                t!("tools-delete-attachment"),
                "trash",
                Action::DeleteAttachments(m_id.clone(), Some(i)),
            )),
        ]
        .into_iter()
        .flatten()
        .collect();
        let c = self.colors();
        buttons.push(
            div()
                .id(SharedString::from(format!("attachment-more-{i}")))
                .size(px(34.))
                .rounded(px(radius_md()))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(rgb(c.raised)))
                .child(icon_el("ellipsis", 16., c.muted))
                .tooltip(|w, cx| Tooltip::new(t!("tools-more")).build(w, cx))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                        cx.stop_propagation();
                        this.find.menu_pos = Some(e.position);
                        this.open_menu(e.position, more.clone(), cx)
                    }),
                )
                .into_any_element(),
        );
        buttons
    }

    /// An attached image shown under its row, once loaded.
    pub(super) fn image_preview(&self, i: usize) -> Option<AnyElement> {
        let m_id = self.selected.clone()?;
        let image = self.image_previews.get(&(m_id, i))?.clone();
        Some(
            div()
                .mt_1()
                .max_h(px(480.))
                .flex()
                .justify_center()
                .child(
                    img(image)
                        .max_w_full()
                        .max_h(px(480.))
                        .object_fit(ObjectFit::Contain),
                )
                .into_any_element(),
        )
    }
}

/// Extracts an email address from an OpenPGP User ID (`Name <addr@domain>` or `addr@domain`).
fn extract_uid_email(uid: &str) -> Option<String> {
    let addr = match (uid.rfind('<'), uid.rfind('>')) {
        (Some(a), Some(b)) if a < b => &uid[a + 1..b],
        _ => uid,
    }
    .trim();
    addr.contains('@').then(|| addr.to_owned())
}

/// Whether Picacho is currently the OS default handler for `mailto:` links.
pub(super) fn is_default_mail_app() -> Option<bool> {
    #[cfg(windows)]
    {
        Some(crate::display::windows::is_default_mail_app())
    }
    #[cfg(all(
        unix,
        not(any(target_os = "macos", target_os = "android", target_os = "ios"))
    ))]
    {
        let out = std::process::Command::new("xdg-settings")
            .args(["get", "default-url-scheme-handler", "mailto"])
            .output()
            .ok()
            .filter(|o| o.status.success())
            .or_else(|| {
                std::process::Command::new("xdg-mime")
                    .args(["query", "default", "x-scheme-handler/mailto"])
                    .output()
                    .ok()
                    .filter(|o| o.status.success())
            })?;
        let text = String::from_utf8_lossy(&out.stdout);
        Some(
            text.trim()
                .eq_ignore_ascii_case("tech.pinal.picacho.desktop"),
        )
    }
    #[cfg(target_os = "macos")]
    {
        use objc2::rc::autoreleasepool;
        use objc2_app_kit::NSWorkspace;
        use objc2_foundation::{NSString, NSURL};
        autoreleasepool(|_| {
            let url = NSURL::URLWithString(&NSString::from_str("mailto:test@example.com"))?;
            let app = NSWorkspace::sharedWorkspace().URLForApplicationToOpenURL(&url)?;
            let path = app.path()?.to_string();
            Some(path.to_ascii_lowercase().contains("picacho"))
        })
    }
    #[cfg(any(target_os = "android", target_os = "ios", target_family = "wasm"))]
    {
        None
    }
}

/// Sets Picacho as the default email app where the OS allows it, or opens the
/// OS Default apps page directly on Picacho's entry.
fn set_default_mail_app() -> anyhow::Result<(String, Option<bool>)> {
    #[cfg(windows)]
    {
        crate::display::windows::open_default_apps()?;
        Ok((
            t!("tools-opened-windows-default-apps-to-picacho").into(),
            Some(crate::display::windows::is_default_mail_app()),
        ))
    }
    #[cfg(all(
        unix,
        not(any(target_os = "macos", target_os = "android", target_os = "ios"))
    ))]
    {
        crate::display::desktop::register_sync();
        let desktop = format!("{}.desktop", crate::display::desktop::APP_ID);
        let mime = std::process::Command::new("xdg-mime")
            .args([
                "default",
                &desktop,
                "x-scheme-handler/mailto",
                "message/rfc822",
                "application/vnd.ms-outlook",
            ])
            .status();
        let settings = std::process::Command::new("xdg-settings")
            .args(["set", "default-url-scheme-handler", "mailto", &desktop])
            .status();
        let ok = mime.as_ref().is_ok_and(|s| s.success())
            || settings.as_ref().is_ok_and(|s| s.success());
        anyhow::ensure!(ok, t!("tools-could-not-set-default-email-app"));
        Ok((
            t!("tools-picacho-is-now-your-default-email").into(),
            Some(true),
        ))
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("/usr/bin/open")
            .args(["-b", "com.apple.mail"])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn();
        Ok((
            t!("tools-in-apple-mail-choose-settings-general").into(),
            is_default_mail_app(),
        ))
    }
    // Apps can't make themselves the default: Picacho's page in the
    // Settings app offers it (Default Mail App), with the mail client
    // entitlement (packaging/ios/DefaultMailApp.swift).
    #[cfg(target_os = "ios")]
    {
        crate::ios::open_app_settings();
        Ok((t!("tools-in-settings-choose-default-mail-app").into(), None))
    }
    #[cfg(any(target_os = "android", target_family = "wasm"))]
    {
        anyhow::bail!(t!("tools-choose-your-default-email-app-in"))
    }
}

/// Quick Look (macOS): a preview window of the file, as Finder's space bar.
fn quick_look(path: &std::path::Path) {
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("qlmanage")
            .arg("-p")
            .arg(path)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn();
    }
    #[cfg(not(target_os = "macos"))]
    let _ = path;
}

/// Windows' Open With dialog for the file.
#[cfg(windows)]
fn open_with_windows(path: &std::path::Path) {
    let _ = std::process::Command::new("rundll32.exe")
        .arg("shell32.dll,OpenAs_RunDLL")
        .arg(path)
        .spawn();
}

/// What printing needs of the window it was asked from, kept for when the
/// messages are ready (a conversation completed from its server first).
#[derive(Clone, Copy)]
struct PrintWindow {
    /// Its pixels per logical pixel, for the preview's pictures.
    scale: f32,
    /// Its HWND, to own Windows' print dialog.
    #[cfg(windows)]
    owner: Option<isize>,
}
impl PrintWindow {
    fn of(w: &Window) -> Self {
        Self {
            scale: w.scale_factor(),
            #[cfg(windows)]
            owner: print_owner(w),
        }
    }
}

/// The window `w` as Windows knows it (its HWND), to own a print dialog.
#[cfg(windows)]
fn print_owner(w: &Window) -> Option<isize> {
    use raw_window_handle::RawWindowHandle;
    match raw_window_handle::HasWindowHandle::window_handle(w)
        .ok()?
        .as_raw()
    {
        RawWindowHandle::Win32(handle) => Some(handle.hwnd.get()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;

    #[test]
    fn marks_text_only_outside_tags_and_styles() {
        let html = "<html><head><style>.cat{}</style></head><body><p class=\"cat\">A Cat and a cat.</p></body></html>";
        let (marked, n) = mark_html(html, "cat", 1);
        assert_eq!(n, 2);
        assert!(marked.contains("<style>.cat{}</style>"));
        assert!(marked.contains("class=\"cat\""));
        assert!(marked.contains("id=\"picacho-find-0\""));
        assert!(marked.contains(">Cat</mark>"));
        assert!(
            marked
                .contains("#ff9632!important;color:#000!important;border-radius:2px\">cat</mark>")
        );
    }

    #[test]
    fn plain_text_is_escaped_for_finding() {
        let (marked, n) = mark_html(&plain_as_html("a < b & c"), &escape_html("< b"), 0);
        assert_eq!(n, 1);
        assert!(marked.contains("a <mark"));
    }

    /// An SVG from mail can't show files from this computer.
    #[test]
    fn svg_previews_load_no_files() {
        let dir = crate::sys::temp_dir().join(format!("picacho-svg-{}", uuid::Uuid::new_v4()));
        crate::sys::fs::create_dir_all(&dir).unwrap();
        let png = dir.join("secret.png");
        image::RgbaImage::from_pixel(8, 8, image::Rgba([255, 0, 0, 255]))
            .save(&png)
            .unwrap();
        let svg = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" width=\"8\" height=\"8\">\
             <image width=\"8\" height=\"8\" xlink:href=\"{}\"/></svg>",
            png.display()
        );
        let (_, out) = decode_image_preview(svg.into_bytes(), "image/svg+xml", "x.svg").unwrap();
        let shown = image::load_from_memory(&out).unwrap().to_rgba8();
        assert!(
            shown.pixels().all(|p| p[3] == 0),
            "the file's pixels must not be drawn"
        );
        let _ = crate::sys::fs::remove_dir_all(&dir);
    }

    #[test]
    fn previews_decode_svg_bmp_tiff_qoi_and_pnm() {
        // SVG
        let svg = b"<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\"><circle cx=\"12\" cy=\"12\" r=\"10\" fill=\"#2a7\"/></svg>";
        let (fmt, png) = decode_image_preview(svg.to_vec(), "image/svg+xml", "logo.svg").unwrap();
        assert_eq!(fmt, ImageFormat::Png);
        assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));

        // BMP, TIFF, QOI, PNM via image crate
        let img = image::RgbaImage::from_pixel(4, 4, image::Rgba([20, 120, 220, 255]));
        for (image_fmt, mime, name) in [
            (image::ImageFormat::Bmp, "image/bmp", "pic.bmp"),
            (image::ImageFormat::Tiff, "image/tiff", "scan.tiff"),
            (image::ImageFormat::Qoi, "image/qoi", "shot.qoi"),
            (
                image::ImageFormat::Pnm,
                "image/x-portable-pixmap",
                "img.ppm",
            ),
            (image::ImageFormat::Ico, "image/x-icon", "fav.ico"),
            (image::ImageFormat::Tga, "image/x-tga", "tex.tga"),
        ] {
            let mut buf = std::io::Cursor::new(Vec::new());
            if image_fmt == image::ImageFormat::Pnm {
                image::DynamicImage::ImageRgba8(img.clone())
                    .to_rgb8()
                    .write_to(&mut buf, image_fmt)
                    .unwrap();
            } else {
                img.write_to(&mut buf, image_fmt).unwrap();
            }
            let att = Attachment {
                name: name.into(),
                mime: mime.into(),
                size: buf.get_ref().len(),
                part: 0,
                section: String::new(),
                encoding: String::new(),
            };
            assert!(is_image(&att), "{name} should be previewable");
            let (fmt, out) = decode_image_preview(buf.into_inner(), mime, name).unwrap();
            assert_eq!(fmt, ImageFormat::Png, "{name} should transcode to PNG");
            assert!(out.starts_with(b"\x89PNG\r\n\x1a\n"));
        }
    }
}
