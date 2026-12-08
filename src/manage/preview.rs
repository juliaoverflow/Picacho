//! The attachment preview's content: an attachment from mail made ready to
//! show inside Picacho, read only, without handing it to another app.
//!
//! - PDFs: their pages drawn by a renderer in Rust, kept apart from the
//!   window (`pdf`), and their text as the search index reads it.
//! - Plain text: decoded whatever its encoding (`text`), with characters
//!   that could mislead made visible.
//! - Source code and markup: coloured (`code`).
//! - CSV and TSV: as a table (`csv`), and as text.
//! - Documents (Word, Excel, PowerPoint, OpenDocument, Rich Text, HTML)
//!   and archives: their text, as the search index reads it
//!   (`attachment_text`, which never runs anything they hold); an HTML
//!   file's source too. Nothing in them is loaded or run: no scripts,
//!   no remote pictures, no macros, no links followed.
//!
//! Pictures keep their own preview in the reader (`display::tools`), and
//! attached emails theirs.

pub mod code;
pub mod csv;
pub mod office;
pub mod pdf;
pub mod text;

use std::sync::Arc;
use text::{Decoded, Lines};

/// The largest attachment previewed: it is downloaded and held whole.
pub const MAX_FILE: usize = 64 << 20;

/// How an attachment is previewed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Pdf,
    Text,
    Code(code::Language),
    /// Delimited values; `tabs` for a `.tsv` (else the delimiter is found).
    Table {
        tabs: bool,
    },
    /// A document or archive whose text is read out of it.
    Document,
    /// A word-processing document shown with its structure (headings,
    /// styled paragraphs, lists, tables): Word's `.docx`, OpenDocument's
    /// `.odt`. `open` for OpenDocument.
    Word {
        open: bool,
    },
    /// A spreadsheet shown as its sheets' tables: Excel's `.xlsx`,
    /// OpenDocument's `.ods`.
    Sheet {
        open: bool,
    },
}

/// How an attachment listed as `mime` and `name` is previewed, if it can
/// be. Pictures and attached emails have previews of their own: none here.
pub fn kind(mime: &str, name: &str) -> Option<Kind> {
    let mime = mime.trim().to_ascii_lowercase();
    let mime = mime.split(';').next().unwrap_or("").trim();
    let lower = name.to_ascii_lowercase();
    let ext = lower.rsplit_once('.').map(|(_, e)| e).unwrap_or("");
    if matches!(
        mime,
        "message/rfc822" | "message/global" | "application/vnd.ms-outlook"
    ) || matches!(ext, "eml" | "msg")
        || (mime.starts_with("image/") && mime != "image/svg+xml")
    {
        return None;
    }
    if mime == "application/pdf" || ext == "pdf" {
        return Some(Kind::Pdf);
    }
    if matches!(ext, "csv" | "tsv" | "tab")
        || matches!(
            mime,
            "text/csv" | "application/csv" | "text/tab-separated-values"
        )
    {
        return Some(Kind::Table {
            tabs: ext == "tsv" || ext == "tab" || mime == "text/tab-separated-values",
        });
    }
    // HTML is read for its text (nothing in it loaded); its source is
    // shown too.
    if matches!(ext, "html" | "htm" | "xhtml")
        || matches!(mime, "text/html" | "application/xhtml+xml")
    {
        return Some(Kind::Document);
    }
    if let Some(language) = code::Language::of(mime, name) {
        return Some(Kind::Code(language));
    }
    match ext {
        "docx" | "docm" | "dotx" | "dotm" => return Some(Kind::Word { open: false }),
        "odt" | "ott" => return Some(Kind::Word { open: true }),
        "xlsx" | "xlsm" | "xltx" | "xltm" => return Some(Kind::Sheet { open: false }),
        "ods" | "ots" => return Some(Kind::Sheet { open: true }),
        _ => {}
    }
    if mime.contains("wordprocessingml") {
        return Some(Kind::Word { open: false });
    }
    if mime == "application/vnd.oasis.opendocument.text" {
        return Some(Kind::Word { open: true });
    }
    if mime.contains("spreadsheetml") {
        return Some(Kind::Sheet { open: false });
    }
    if mime == "application/vnd.oasis.opendocument.spreadsheet" {
        return Some(Kind::Sheet { open: true });
    }
    if crate::manage::attachment_text::is_document(mime, name) {
        return Some(Kind::Document);
    }
    if crate::manage::attachment_text::is_text(mime, name) {
        return Some(Kind::Text);
    }
    None
}

/// Text as the preview shows it: its lines, and their colours for code.
#[derive(Clone, Debug, Default)]
pub struct Shown {
    pub lines: Arc<Lines>,
    /// Each line's coloured ranges (code), else `None`.
    pub spans: Option<Arc<Vec<code::Spans>>>,
    /// The encoding it was read as, where it was decoded here.
    pub encoding: Option<&'static str>,
}

impl Shown {
    fn plain(lines: Lines, encoding: Option<&'static str>) -> Self {
        Self {
            lines: Arc::new(lines),
            spans: None,
            encoding,
        }
    }
    fn code(lines: Lines, language: code::Language, encoding: &'static str) -> Self {
        let spans = code::highlight(language, &lines.lines);
        Self {
            lines: Arc::new(lines),
            spans: Some(Arc::new(spans)),
            encoding: Some(encoding),
        }
    }
}

/// What an attachment is shown as.
pub enum Content {
    /// A PDF: its pages, if a renderer could open it (else why not), and
    /// its bytes, for its text.
    Pdf {
        pages: Result<(pdf::Info, pdf::Service), pdf::Failure>,
        bytes: Arc<Vec<u8>>,
    },
    /// Plain text, or code.
    Text(Shown),
    /// A table, and the text it was read from.
    Table(Arc<csv::Table>, Shown),
    /// A document's text, and (HTML) its source.
    Document(Shown, Option<Shown>),
    /// A word-processing document's blocks, and its text.
    Formatted(Arc<office::Document>, Shown),
    /// A spreadsheet's sheets, and its text.
    Workbook(Arc<office::Sheets>, Shown),
}

/// An attachment ready to show.
pub struct Prepared {
    pub kind: Kind,
    pub content: Content,
}

/// Why an attachment can't be previewed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unpreviewable {
    TooLarge,
    /// Listed as text, but it isn't.
    Binary,
    /// A document with no text that could be read.
    NoText,
    /// The renderer's thread couldn't be started.
    NoRenderer,
}

impl std::fmt::Display for Unpreviewable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::TooLarge => t!("preview-file-too-large"),
            Self::Binary => t!("preview-not-text"),
            Self::NoText => t!("preview-no-text"),
            Self::NoRenderer => t!("preview-pdf-renderer-stopped"),
        })
    }
}
impl std::error::Error for Unpreviewable {}

/// Decodes `bytes` as text: the text, its lines as shown (noting whether
/// the bytes were cut at `text::MAX_TEXT`), and its encoding.
fn decoded(bytes: &[u8]) -> Result<(String, Lines, &'static str), Unpreviewable> {
    match text::decode(bytes, None) {
        Decoded::Text(t, encoding) => {
            let mut lines = Lines::new(&t);
            lines.truncated |= bytes.len() > text::MAX_TEXT;
            Ok((t, lines, encoding))
        }
        Decoded::Binary => Err(Unpreviewable::Binary),
    }
}

fn decoded_lines(bytes: &[u8]) -> Result<(Lines, &'static str), Unpreviewable> {
    decoded(bytes).map(|(_, lines, encoding)| (lines, encoding))
}

/// The text of a document (or PDF), as the search index reads it (no OCR:
/// that runs another program).
pub fn document_text(bytes: &[u8], mime: &str, name: &str) -> Result<Lines, Unpreviewable> {
    let text = std::panic::catch_unwind(|| {
        crate::manage::attachment_text::part_text(bytes, mime, name, None)
    })
    .unwrap_or_default();
    if text.trim().is_empty() {
        return Err(Unpreviewable::NoText);
    }
    Ok(Lines::new(&text))
}

/// Makes `bytes`, an attachment listed as `mime` and `name`, ready to show
/// as `kind`. Blocking: a PDF is opened in its renderer (up to
/// `pdf::OPEN_TIMEOUT`), a document's text read.
pub fn prepare(
    bytes: Vec<u8>,
    mime: &str,
    name: &str,
    kind: Kind,
) -> Result<Prepared, Unpreviewable> {
    if bytes.len() > MAX_FILE {
        return Err(Unpreviewable::TooLarge);
    }
    let content = match kind {
        Kind::Pdf => {
            let bytes = Arc::new(bytes);
            let pages = match pdf::Renderer::open(bytes.clone()) {
                Ok((renderer, info)) => {
                    let service =
                        pdf::Service::start(renderer).map_err(|_| Unpreviewable::NoRenderer)?;
                    Ok((info, service))
                }
                Err(e) => Err(e),
            };
            Content::Pdf { pages, bytes }
        }
        Kind::Text => {
            let (lines, encoding) = decoded_lines(&bytes)?;
            Content::Text(Shown::plain(lines, Some(encoding)))
        }
        Kind::Code(language) => {
            let (lines, encoding) = decoded_lines(&bytes)?;
            Content::Text(Shown::code(lines, language, encoding))
        }
        Kind::Table { tabs } => {
            // Read from the text as decoded (the lines shown are made
            // safe to show; the table's cells are, each, as it reads them).
            let (text, lines, encoding) = decoded(&bytes)?;
            let table = csv::parse(&text, csv::delimiter(&text, tabs));
            drop(text);
            Content::Table(Arc::new(table), Shown::plain(lines, Some(encoding)))
        }
        Kind::Word { open } => {
            let parsed = std::panic::catch_unwind(|| {
                if open {
                    office::odt(&bytes)
                } else {
                    office::docx(&bytes)
                }
            })
            .ok()
            .flatten()
            .filter(|d| !d.is_empty());
            match parsed {
                Some(doc) => {
                    let mut lines = Lines::new(&doc.plain_text());
                    lines.truncated |= doc.truncated;
                    Content::Formatted(Arc::new(doc), Shown::plain(lines, None))
                }
                // Not what it's named (an old .doc renamed, RTF…): its text.
                None => {
                    return prepare(bytes, mime, name, Kind::Document);
                }
            }
        }
        Kind::Sheet { open } => {
            let parsed = std::panic::catch_unwind(|| {
                if open {
                    office::ods(&bytes)
                } else {
                    office::xlsx(&bytes)
                }
            })
            .ok()
            .flatten();
            match parsed {
                Some(sheets) => {
                    let lines = Lines::new(&office::sheets_text(&sheets));
                    Content::Workbook(Arc::new(sheets), Shown::plain(lines, None))
                }
                None => {
                    return prepare(bytes, mime, name, Kind::Document);
                }
            }
        }
        Kind::Document => {
            let lower = name.to_ascii_lowercase();
            let html = lower.ends_with(".html")
                || lower.ends_with(".htm")
                || lower.ends_with(".xhtml")
                || mime.to_ascii_lowercase().contains("html");
            let source = if html {
                decoded_lines(&bytes)
                    .ok()
                    .map(|(lines, encoding)| Shown::code(lines, code::Language::Markup, encoding))
            } else {
                None
            };
            match document_text(&bytes, mime, name) {
                Ok(lines) => Content::Document(Shown::plain(lines, None), source),
                // An HTML file with no text (only pictures) still has its source.
                Err(_) if source.is_some() => {
                    Content::Document(Shown::plain(Lines::new(""), None), source)
                }
                Err(e) => return Err(e),
            }
        }
    };
    Ok(Prepared { kind, content })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds_by_type_and_name() {
        assert_eq!(kind("application/pdf", "x"), Some(Kind::Pdf));
        assert_eq!(
            kind("application/octet-stream", "Report.PDF"),
            Some(Kind::Pdf)
        );
        assert_eq!(kind("text/csv", "data"), Some(Kind::Table { tabs: false }));
        assert_eq!(kind("", "data.tsv"), Some(Kind::Table { tabs: true }));
        assert_eq!(
            kind("text/html; charset=utf-8", "page"),
            Some(Kind::Document)
        );
        assert_eq!(kind("", "main.rs"), Some(Kind::Code(code::Language::Rust)));
        assert_eq!(
            kind("application/json", "a"),
            Some(Kind::Code(code::Language::Json))
        );
        assert_eq!(kind("", "letter.docx"), Some(Kind::Word { open: false }));
        assert_eq!(kind("", "budget.XLSX"), Some(Kind::Sheet { open: false }));
        assert_eq!(kind("", "plan.ods"), Some(Kind::Sheet { open: true }));
        assert_eq!(kind("", "sheet.xls"), Some(Kind::Document));
        assert_eq!(kind("", "notes.odt"), Some(Kind::Word { open: true }));
        assert_eq!(kind("", "deck.pptx"), Some(Kind::Document));
        assert_eq!(kind("text/rtf", "x"), Some(Kind::Document));
        assert_eq!(kind("", "files.zip"), Some(Kind::Document));
        assert_eq!(kind("text/plain", "notes.txt"), Some(Kind::Text));
        assert_eq!(kind("", "README.md"), Some(Kind::Text));
        assert_eq!(kind("", "invite.ics"), Some(Kind::Text));
        // Their own previews, or nothing to show.
        assert_eq!(kind("image/png", "a.png"), None);
        assert_eq!(kind("message/rfc822", "fwd"), None);
        assert_eq!(kind("", "mail.eml"), None);
        assert_eq!(kind("application/octet-stream", "setup.exe"), None);
        assert_eq!(kind("application/octet-stream", "blob"), None);
    }

    #[test]
    fn prepares_text_code_tables_and_documents() {
        let p = prepare(b"a\tb\n".to_vec(), "text/plain", "a.txt", Kind::Text).unwrap();
        let Content::Text(shown) = p.content else {
            panic!()
        };
        assert_eq!(&*shown.lines.lines[0], "a   b");
        assert!(shown.spans.is_none());

        let p = prepare(b"fn x() {}".to_vec(), "", "a.rs", kind("", "a.rs").unwrap()).unwrap();
        let Content::Text(shown) = p.content else {
            panic!()
        };
        assert_eq!(shown.spans.unwrap()[0][0].1, code::Token::Keyword);

        let p = prepare(
            b"a;b\n1;2\n".to_vec(),
            "text/csv",
            "t.csv",
            kind("text/csv", "t.csv").unwrap(),
        )
        .unwrap();
        let Content::Table(table, text) = p.content else {
            panic!()
        };
        assert_eq!(table.delimiter, ';');
        assert_eq!(table.len(), 2);
        assert!(table.header);
        assert_eq!(text.lines.lines.len(), 2);

        let html = b"<html><body><p>Hello <b>there</b></p><script>evil()</script></body></html>";
        let p = prepare(html.to_vec(), "text/html", "page.html", Kind::Document).unwrap();
        let Content::Document(text, Some(source)) = p.content else {
            panic!()
        };
        let joined = text.lines.joined();
        assert!(joined.contains("Hello there"), "{joined}");
        assert!(source.spans.is_some());

        let rtf = br"{\rtf1\ansi Hello from RTF}";
        let p = prepare(rtf.to_vec(), "application/rtf", "a.rtf", Kind::Document).unwrap();
        let Content::Document(text, None) = p.content else {
            panic!()
        };
        assert!(text.lines.joined().contains("Hello from RTF"));
    }

    #[test]
    fn prepares_word_documents_and_workbooks_with_their_structure() {
        let p = prepare(
            office::tests::sample_docx(),
            "",
            "r.docx",
            Kind::Word { open: false },
        )
        .unwrap();
        let Content::Formatted(doc, text) = p.content else {
            panic!()
        };
        assert!(doc.blocks.len() > 5);
        assert_eq!(&*text.lines.lines[0], "Quarterly report");
        let p = prepare(
            office::tests::sample_xlsx(),
            "",
            "q.xlsx",
            Kind::Sheet { open: false },
        )
        .unwrap();
        let Content::Workbook(sheets, text) = p.content else {
            panic!()
        };
        assert_eq!(sheets.len(), 2);
        assert_eq!(&*text.lines.lines[0], "Q3");
        // An RTF named .docx: read as what it is.
        let p = prepare(
            br"{\rtf1\ansi Plain words}".to_vec(),
            "",
            "x.docx",
            Kind::Word { open: false },
        )
        .unwrap();
        assert_eq!(p.kind, Kind::Document);
        let Content::Document(text, None) = p.content else {
            panic!()
        };
        assert!(text.lines.joined().contains("Plain words"));
    }

    #[test]
    fn refuses_what_it_cant_show() {
        assert_eq!(
            prepare(vec![0, 1, 2, 3, 0, 5], "text/plain", "a.txt", Kind::Text).err(),
            Some(Unpreviewable::Binary)
        );
        assert_eq!(
            prepare(b"PK\x03\x04garbage".to_vec(), "", "x.docx", Kind::Document).err(),
            Some(Unpreviewable::NoText)
        );
        assert_eq!(
            prepare(vec![b'a'; MAX_FILE + 1], "", "a.txt", Kind::Text).err(),
            Some(Unpreviewable::TooLarge)
        );
    }

    #[test]
    fn prepares_pdfs() {
        let bytes = pdf::tests::sample_pdf(2, 100, 100);
        let p = prepare(bytes, "application/pdf", "a.pdf", Kind::Pdf).unwrap();
        let Content::Pdf { pages, .. } = p.content else {
            panic!()
        };
        let (info, _service) = pages.unwrap();
        assert_eq!(info.count, 2);
        // Not a PDF after all: why, and its bytes for the text view.
        let p = prepare(b"nope".to_vec(), "application/pdf", "a.pdf", Kind::Pdf).unwrap();
        let Content::Pdf { pages, .. } = p.content else {
            panic!()
        };
        assert_eq!(pages.err(), Some(pdf::Failure::Said(pdf::Problem::Invalid)));
    }
}
