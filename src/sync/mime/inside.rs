//! Files packed inside a part by formats other than MIME: Outlook's
//! winmail.dat (`tnef`) and uuencoded files in a message's text or HTML
//! (`uuencode`). A format unpacks a part into `Packed`, which is written as
//! a small MIME entity (`Opened::entity`) read by the same code as the
//! message itself; its files are numbered past the message's leaves
//! (`nested_part`), so whatever finds an attachment by its number
//! (`with_part`, `part_bytes`) finds these too.
//!
//! To add a format: a module giving `Option<Packed>` for a part, and a line
//! in `unpack`. The same part must always give the same files in the same
//! order. A part inside an unpacked one isn't unpacked.
use super::{
    Attachment, Content, InlineParts, MAX_LANGUAGE_NESTING, NESTED, ReadAs, is_nested, mac,
    nested_part, read_content, tnef, uuencode, with_part,
};
use crate::sync::apart::{clean_mime, clean_name};
use mailparse::ParsedMail;
use std::borrow::Cow;

/// The most files listed from inside one part, and from inside all of a
/// message's: a part whose files come past that stays as it came.
pub(super) const MAX_FILES: usize = 256;
pub(crate) const MAX_UNPACKED: usize = 500;

pub(super) struct PackedFile<'a> {
    pub(super) name: String,
    pub(super) mime: String,
    pub(super) content_id: String,
    pub(super) data: Cow<'a, [u8]>,
}

/// What a format found in a part.
#[derive(Default)]
pub(super) struct Packed<'a> {
    pub(super) files: Vec<PackedFile<'a>>,
    /// Text, each with its Content-Type's value: what is left of a text
    /// part, or a message's text packed beside the files.
    pub(super) texts: Vec<(Vec<u8>, Vec<u8>)>,
    /// Files kept elsewhere on the web: each one's name and address.
    pub(super) links: Vec<(String, String)>,
    /// Something in the part couldn't be read or shown: the part is listed
    /// as well.
    pub(super) incomplete: bool,
}

/// A part opened: what it holds, as a MIME entity.
pub(crate) struct Opened {
    pub(crate) entity: Vec<u8>,
    /// The part itself is still to be listed.
    pub(crate) keep_part: bool,
    /// Files kept elsewhere on the web (`Packed::links`).
    pub(super) links: Vec<(String, String)>,
    /// How many files it holds.
    pub(super) files: usize,
    /// It came from winmail.dat, whatever type that was sent as.
    pub(super) is_tnef: bool,
}

/// What's packed inside `part`; `None` for an ordinary part, or one that
/// can't be read. `with_text` says whether a text is wanted where the
/// format carries one beside its files.
pub(crate) fn open(part: &ParsedMail<'_>, with_text: bool) -> Option<Opened> {
    let mime = part.ctype.mimetype.as_str();
    if mime.starts_with("multipart/") || mime.starts_with("message/") {
        return None;
    }
    // Sent in uuencode itself: opened as what that holds.
    if let Some(source) = uuencode::decoded_part(part) {
        return unpack(&mailparse::parse_mail(&source).ok()?, with_text);
    }
    unpack(part, with_text)
}

fn unpack(part: &ParsedMail<'_>, with_text: bool) -> Option<Opened> {
    if tnef::is_tnef(part) {
        let bytes = part.get_body_raw().ok()?;
        let opened = write(tnef::unpack(&bytes, &part.ctype, with_text)?);
        return Some(Opened {
            is_tnef: true,
            ..opened
        });
    }
    uuencode::unpack(part).map(write)
}

/// `packed` as a MIME entity: its files first, so their numbers don't
/// depend on whether there's a text.
fn write(packed: Packed<'_>) -> Opened {
    // Unguessable, so a file can't end its own part.
    let boundary = uuid::Uuid::new_v4().simple().to_string();
    let size: usize = packed.files.iter().map(|f| f.data.len() + 1024).sum();
    let mut out = Vec::with_capacity(size + 1024);
    out.extend_from_slice(
        format!("Content-Type: multipart/mixed; boundary=\"{boundary}\"\r\n\r\n").as_bytes(),
    );
    let binary = "\r\nContent-Transfer-Encoding: binary\r\n";
    for file in packed.files.iter().take(MAX_FILES) {
        let name = file_name(&file.name);
        let name = if name.is_empty() { "attachment" } else { &name };
        let (ctype_name, filename) = crate::sync::msg::name_params(name);
        out.extend_from_slice(
            format!(
                "--{boundary}\r\nContent-Type: {}; {ctype_name}{binary}Content-Disposition: attachment; {filename}\r\n",
                file_mime(&file.mime, name)
            )
            .as_bytes(),
        );
        let id = file.content_id.trim().trim_matches(['<', '>']);
        if !id.is_empty() && id.len() <= 512 && id.bytes().all(|b| b.is_ascii_graphic()) {
            out.extend_from_slice(format!("Content-ID: <{id}>\r\n").as_bytes());
        }
        out.extend_from_slice(b"\r\n");
        out.extend_from_slice(&file.data);
        out.extend_from_slice(b"\r\n");
    }
    for (content_type, text) in &packed.texts {
        out.extend_from_slice(format!("--{boundary}\r\nContent-Type: ").as_bytes());
        out.extend_from_slice(content_type);
        out.extend_from_slice(binary.as_bytes());
        out.extend_from_slice(b"\r\n");
        out.extend_from_slice(text);
        out.extend_from_slice(b"\r\n");
    }
    out.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());
    Opened {
        entity: out,
        keep_part: packed.incomplete || packed.files.len() > MAX_FILES,
        links: packed.links,
        files: packed.files.len().min(MAX_FILES),
        is_tnef: false,
    }
}

/// A packed file's name: the last part of a path, without what a listed
/// name can't have (`clean_name`).
fn file_name(name: &str) -> String {
    clean_name(name.rsplit(['/', '\\']).next().unwrap_or_default())
}

/// A packed file's type, by its name where it says none. Never one the
/// entity would be read differently for.
fn file_mime(mime: &str, name: &str) -> String {
    let mime = if mime.trim().is_empty() {
        new_mime_guess::from_path(name)
            .first_or_octet_stream()
            .essence_str()
            .to_owned()
    } else {
        clean_mime(mime)
    };
    if mime.starts_with("multipart/") || super::strip::is_removed(&mime) {
        "application/octet-stream".into()
    } else {
        mime
    }
}

/// Lists the files of an opened part, leaf `outer` of the message, in
/// `out`, and gives back its text and HTML.
pub(super) fn read(
    opened: &Opened,
    outer: usize,
    with_inline: bool,
    read: ReadAs,
    out: &mut Content,
) -> (String, Option<String>) {
    let Ok(entity) = mailparse::parse_mail(&opened.entity) else {
        return Default::default();
    };
    let mut found = Content {
        inline: std::mem::take::<InlineParts>(&mut out.inline),
        packed: true,
        ..Content::default()
    };
    out.unpacked += opened.files;
    read_content(
        &entity,
        with_inline,
        read,
        MAX_LANGUAGE_NESTING,
        &|_, i| nested_part(outer, i),
        &mut found,
    );
    out.inline = found.inline;
    out.attachments.extend(found.attachments);
    (found.body, found.html)
}

/// Adds `links` to the end of the message, in its text and its HTML: each
/// file's name, opening its address in the browser as any link does.
pub(super) fn add_links(links: &[(String, String)], out: &mut Content) {
    for (name, url) in links {
        let shown = if name.is_empty() { url } else { name };
        if let Some(html) = &mut out.html {
            // A name can be any address: where it really goes is said too.
            let host = url::Url::parse(url)
                .ok()
                .and_then(|u| u.host_str().map(str::to_owned))
                .unwrap_or_default();
            html.push_str(&format!(
                "<p><a href=\"{}\">{}</a> ({})</p>",
                crate::manage::printing::escape_html(url, true),
                crate::manage::printing::escape_html(shown, false),
                crate::manage::printing::escape_html(&host, false)
            ));
            if out.body.trim().is_empty() {
                continue;
            }
        }
        if !out.body.is_empty() {
            out.body.push_str("\n\n");
        }
        if shown == url {
            out.body.push_str(url);
        } else {
            out.body.push_str(&format!("{shown}: {url}"));
        }
    }
}

/// A part downloaded apart from its message, as a message of its own, read
/// as any is. What it holds is told by its bytes alone: it's downloaded
/// again to give one of its files, when only its number is known, and must
/// be opened the same way then. `None` for a part with nothing to open.
fn alone(bytes: &[u8]) -> Option<Vec<u8>> {
    let mime = if tnef::is_stream(bytes) {
        "application/ms-tnef"
    } else {
        mac::wrapping_of(bytes)?
    };
    let mut out =
        format!("Content-Type: {mime}\r\nContent-Transfer-Encoding: binary\r\n\r\n").into_bytes();
    out.extend_from_slice(bytes);
    Some(out)
}

/// What a message read in parts may still unpack to.
pub(crate) struct Unpacks {
    files: usize,
    /// BinHex files' bytes (`mac::MAX_DECODED`).
    bytes: usize,
}
impl Unpacks {
    /// For one that has `files` listed from inside its parts already.
    pub(crate) fn after(files: usize) -> Self {
        Self {
            files: MAX_UNPACKED.saturating_sub(files),
            bytes: mac::MAX_DECODED,
        }
    }
}

/// What `read_alone` found in a part.
#[derive(Default)]
pub(crate) struct OpenedAlone {
    pub(crate) body: String,
    pub(crate) html: Option<String>,
    pub(crate) files: Vec<Attachment>,
    pub(crate) inline: InlineParts,
    /// The part itself is still to be listed.
    pub(crate) keep_part: bool,
}

/// The names `leaf`'s files are listed under: the part's own, or those of
/// the files packed in it.
pub(crate) fn listed_names(leaf: &ParsedMail<'_>) -> Vec<String> {
    let Ok(alone) = mailparse::parse_mail(leaf.raw_bytes) else {
        return Vec::new();
    };
    let mut found = Content::default();
    read_content(
        &alone,
        false,
        ReadAs::default(),
        MAX_LANGUAGE_NESTING,
        &|_, i| Some(i),
        &mut found,
    );
    found.attachments.into_iter().map(|a| a.name).collect()
}

/// The files in a part downloaded apart from its message, each numbered as
/// a file inside `outer` (`nested_part`), and the text winmail.dat carries;
/// `None` where there's nothing to open, or it holds more than `most`, what
/// the message may still unpack to. `inline` holds what the message's HTML
/// shows, and is added to.
pub(crate) fn read_alone(
    bytes: &[u8],
    outer: usize,
    inline: InlineParts,
    most: &mut Unpacks,
) -> Option<OpenedAlone> {
    let source = alone(bytes)?;
    let part = mailparse::parse_mail(&source).ok()?;
    let is_tnef = tnef::is_stream(bytes);
    let forks = mac::Forks::of(&part);
    let decodes = forks.decodes(&part);
    if decodes > most.bytes || !is_tnef && forks.stand_in(&part).is_none() {
        return None;
    }
    let mut found = Content {
        inline,
        ..Content::default()
    };
    read_content(
        &part,
        true,
        ReadAs::default(),
        MAX_LANGUAGE_NESTING,
        &|_, i| Some(i),
        &mut found,
    );
    // Listed itself only where it has a name or says it's an attachment,
    // which `alone` doesn't: whether to keep it is asked again.
    // So are its links, shown only where the text is its own.
    let keep_part = is_tnef
        && open(&part, false).is_none_or(|opened| opened.keep_part || !opened.links.is_empty());
    let files: Vec<Attachment> = found
        .attachments
        .into_iter()
        .filter_map(|f| {
            // 0 is the part itself (a Mac file's).
            let inner = if is_nested(f.part) {
                f.part % NESTED + 1
            } else {
                0
            };
            let part = nested_part(outer, inner)?;
            Some(Attachment { part, ..f })
        })
        .collect();
    if files.len() > most.files {
        return None;
    }
    most.files -= files.len();
    most.bytes -= decodes;
    let has_text = !found.body.trim().is_empty() || found.html.is_some();
    (!files.is_empty() || has_text).then_some(OpenedAlone {
        body: found.body,
        html: found.html,
        files,
        inline: found.inline,
        keep_part,
    })
}

/// The file `read_alone` numbered `part` in `bytes`.
pub(crate) fn bytes_alone(bytes: &[u8], part: usize) -> Option<Vec<u8>> {
    let source = alone(bytes)?;
    let whole = mailparse::parse_mail(&source).ok()?;
    let part = match part % NESTED {
        0 => 0,
        inner => nested_part(0, inner - 1)?,
    };
    with_part(&whole, part, |leaf| leaf.get_body_raw().ok())?
}

#[cfg(test)]
#[path = "inside_limits_tests.rs"]
mod limits_tests;
#[cfg(test)]
#[path = "inside_tests.rs"]
mod tests;
