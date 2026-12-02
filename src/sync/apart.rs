//! A message's text read apart from its attachments, as the Gmail API
//! (`gmail.rs`), Microsoft Graph (`graph.rs`) and Exchange Web Services
//! (`ews.rs`) give it: its text and HTML, and the files it carries, each
//! by the id the service downloads it by. Background downloads keep mail
//! with attachments this way unless "Download attachments too" is on
//! (`Prefetch::Text`), as IMAP's do from BODYSTRUCTURE; a message too
//! large to download whole is read this way when opened.
//!
//! What the services send is bounded and checked here: text past
//! `TEXT_MOST`, a part without an id to download it by, or a part tree
//! deeper or wider than a message's should be, leave the message
//! `complete: false`, and it downloads whole instead.

/// The most of a message's text, and of its HTML, kept when read apart
/// from its attachments: as much as IMAP reads of one part at once.
pub const TEXT_MOST: usize = 16 * 1024 * 1024;
/// The most files listed for one message.
pub const FILES_MOST: usize = 500;
/// The longest file name kept, in characters.
const NAME_MOST: usize = 255;

/// A file a message carries, as the service lists it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct File {
    /// What the service downloads it by (Gmail's attachment id, Graph's
    /// and EWS's attachment id). Empty where it gave none.
    pub id: String,
    pub name: String,
    pub mime: String,
    /// Its size, as the service says (decoded bytes, near enough).
    pub size: usize,
}

/// A message's text and HTML, and the files it carries.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Parts {
    pub text: Option<String>,
    pub html: Option<String>,
    pub files: Vec<File>,
    /// Everything was read: each file can be downloaded by its id and the
    /// text was within bounds. Otherwise the message is read whole.
    pub complete: bool,
}
impl Parts {
    /// About how many bytes the service sent, for the account's traffic.
    pub fn len(&self) -> usize {
        self.text.as_ref().map_or(0, String::len) + self.html.as_ref().map_or(0, String::len)
    }
    /// Keeps `text` as the text, or (`html`) the HTML, unless it is past
    /// `TEXT_MOST`, when the message is left incomplete.
    pub fn set_text(&mut self, html: bool, text: String) {
        if text.len() > TEXT_MOST {
            self.complete = false;
            return;
        }
        if html {
            self.html = Some(text);
        } else {
            self.text = Some(text);
        }
    }
    /// Adds a file, unless there are already `FILES_MOST` (the message is
    /// then left incomplete). Its name is made safe to show; one without
    /// is called `attachment-N`.
    pub fn add_file(&mut self, id: &str, name: &str, mime: &str, size: usize) {
        if self.files.len() >= FILES_MOST {
            self.complete = false;
            return;
        }
        if id.is_empty() {
            self.complete = false;
        }
        let name = clean_name(name);
        let name = if name.is_empty() {
            format!("attachment-{}", self.files.len() + 1)
        } else {
            name
        };
        let mime = clean_mime(mime);
        self.files.push(File {
            id: id.to_owned(),
            name,
            mime,
            size,
        });
    }
}

/// A file name as listed, without control characters (line breaks, NULs)
/// or direction overrides (which can make `invoice\u{202e}fdp.exe` read as
/// a PDF's name), trimmed and at most `NAME_MOST` characters long.
pub fn clean_name(name: &str) -> String {
    name.chars()
        .filter(|c| {
            !c.is_control()
                && !matches!(c, '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
        })
        .take(NAME_MOST)
        .collect::<String>()
        .trim()
        .to_owned()
}

/// A media type as listed: lowercase, without parameters, and
/// `application/octet-stream` where it isn't `type/subtype`.
pub fn clean_mime(mime: &str) -> String {
    let bare = mime
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    let valid = bare.len() <= 127
        && bare.split_once('/').is_some_and(|(t, s)| {
            !t.is_empty()
                && !s.is_empty()
                && bare
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"/!#$&^_.+-".contains(&b))
        });
    if valid {
        bare
    } else {
        "application/octet-stream".into()
    }
}

/// A text part's bytes as text, in the character set its `content_type`
/// (a Content-Type header's value) names; UTF-8 without one.
pub fn decode_text(bytes: &[u8], content_type: &str) -> String {
    // A stray line break can't add headers of its own.
    let content_type = content_type.replace(['\r', '\n'], " ");
    let content_type = if content_type.trim().is_empty() {
        "text/plain; charset=utf-8".to_owned()
    } else {
        content_type
    };
    let mut wrapped = format!("Content-Type: {content_type}\r\n\r\n").into_bytes();
    wrapped.extend_from_slice(bytes);
    mailparse::parse_mail(&wrapped)
        .and_then(|p| p.get_body())
        .unwrap_or_else(|_| String::from_utf8_lossy(bytes).into_owned())
}

/// What the fakes of the services (`gmail/tests.rs`, `graph/tests.rs`,
/// `ews/tests.rs`) list of a message: its leaves, as the services split
/// it, and a message with a file to list.
#[cfg(test)]
pub(crate) mod fake {
    /// One leaf of a message's MIME tree.
    pub struct Leaf {
        /// Its place among the leaves (`collect_leaves`).
        pub index: usize,
        pub name: String,
        pub mime: String,
        /// Its Content-Type header, as written.
        pub content_type: String,
        /// Its body, transfer encoding undone.
        pub bytes: Vec<u8>,
        /// A file rather than the text: named, an attachment, or not text.
        pub file: bool,
        /// Shown in the HTML by its Content-ID rather than attached.
        pub inline: bool,
    }
    pub fn leaves(raw: &[u8]) -> Vec<Leaf> {
        let Ok(parsed) = mailparse::parse_mail(raw) else {
            return Vec::new();
        };
        let mut list = Vec::new();
        crate::sync::mime::collect_leaves(&parsed, &mut list);
        list.iter()
            .enumerate()
            .map(|(index, leaf)| {
                let disposition = leaf.get_content_disposition();
                let name = disposition
                    .params
                    .get("filename")
                    .or_else(|| leaf.ctype.params.get("name"))
                    .cloned()
                    .unwrap_or_default();
                let attachment = disposition.disposition == mailparse::DispositionType::Attachment;
                let mime = leaf.ctype.mimetype.to_ascii_lowercase();
                let cid = leaf
                    .headers
                    .iter()
                    .any(|h| h.get_key().eq_ignore_ascii_case("Content-ID"));
                Leaf {
                    index,
                    content_type: leaf
                        .headers
                        .iter()
                        .find(|h| h.get_key().eq_ignore_ascii_case("Content-Type"))
                        .map(|h| h.get_value())
                        .unwrap_or_default(),
                    file: !name.is_empty() || attachment || !mime.starts_with("text/"),
                    inline: cid && !attachment,
                    name,
                    mime,
                    bytes: leaf.get_body_raw().unwrap_or_default(),
                }
            })
            .collect()
    }
    /// Whether the services would say it has attachments: files that
    /// aren't only pictures in its HTML.
    pub fn has_files(raw: &[u8]) -> bool {
        leaves(raw).iter().any(|l| l.file && !l.inline)
    }
    /// A message with its text, HTML, and a PDF of `size` bytes.
    pub fn with_pdf(headers: &str, size: usize) -> Vec<u8> {
        use base64::Engine as _;
        let encoded = base64::engine::general_purpose::STANDARD.encode(pdf(size));
        let lines: Vec<&str> = encoded
            .as_bytes()
            .chunks(76)
            .map(|c| std::str::from_utf8(c).unwrap())
            .collect();
        format!(
            "{headers}MIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=\"mix\"\r\n\r\n\
             --mix\r\nContent-Type: multipart/alternative; boundary=\"alt\"\r\n\r\n\
             --alt\r\nContent-Type: text/plain; charset=iso-8859-1\r\nContent-Transfer-Encoding: quoted-printable\r\n\r\nThe report, caf=E9.\r\n\
             --alt\r\nContent-Type: text/html; charset=utf-8\r\n\r\n<p>The <b>report</b>, caf\u{e9}.</p>\r\n\
             --alt--\r\n\
             --mix\r\nContent-Type: application/pdf; name=\"report.pdf\"\r\nContent-Disposition: attachment; filename=\"report.pdf\"\r\nContent-Transfer-Encoding: base64\r\n\r\n{}\r\n\
             --mix--\r\n",
            lines.join("\r\n")
        )
        .into_bytes()
    }
    /// The PDF `with_pdf` attaches.
    pub fn pdf(size: usize) -> Vec<u8> {
        (0..size).map(|i| (i % 251) as u8).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_types_and_text_are_made_safe() {
        assert_eq!(clean_name(" a\r\nb\u{0}.pdf "), "ab.pdf");
        assert_eq!(clean_name("invoice\u{202e}fdp.exe"), "invoicefdp.exe");
        assert_eq!(clean_name(&"x".repeat(1000)).len(), NAME_MOST);
        assert_eq!(clean_mime("Image/PNG; name=a.png"), "image/png");
        assert_eq!(clean_mime("nonsense"), "application/octet-stream");
        assert_eq!(clean_mime("text/<script>"), "application/octet-stream");
        assert_eq!(
            decode_text(b"caf\xe9", "text/plain; charset=iso-8859-1"),
            "café"
        );
        assert_eq!(decode_text("ok".as_bytes(), ""), "ok");
        // A header smuggled in the type stays in it.
        assert_eq!(
            decode_text(b"hi", "text/plain\r\nContent-Transfer-Encoding: base64"),
            "hi"
        );

        let mut parts = Parts {
            complete: true,
            ..Default::default()
        };
        parts.add_file("a1", "", "application/pdf", 10);
        assert_eq!(parts.files[0].name, "attachment-1");
        assert!(parts.complete);
        parts.add_file("", "b.txt", "text/plain", 1);
        assert!(!parts.complete, "a file without an id can't be downloaded");
        let mut big = Parts {
            complete: true,
            ..Default::default()
        };
        big.set_text(false, "x".repeat(TEXT_MOST + 1));
        assert!(!big.complete && big.text.is_none());
        big.set_text(true, "<p>hi</p>".into());
        assert_eq!(big.len(), 9);
    }
}
