//! Printing's choices and saving messages as files other than PDF.
//!
//! `PrintOptions` are what the print preview offers (paper, orientation,
//! margins, scale, the header's layout and fields, the footer, whether
//! each message starts a page); they are kept as the `print_options`
//! preference and used by Print, Save as PDF (`display::html::print`),
//! Save as HTML and Save as Text alike.
//!
//! Save as HTML writes one self-contained page: each message's headers as
//! chosen, then its body as the reader shows it, with its inline (`cid:`)
//! pictures embedded as `data:` addresses. What could run or reach out is
//! removed as the email is written back (scripts, frames, forms, event
//! handlers, script addresses, and remote pictures and style sheets when
//! the reader blocks them), and a Content Security Policy in the page
//! forbids the rest in any browser that opens it.
use crate::manage::model::{InlineParts, Mail};
use crate::manage::richtext::css;
use base64::Engine as _;
use markup5ever_rcdom::{Handle, NodeData, RcDom};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// The preference the last choices are kept in.
pub const PREFERENCE: &str = "print_options";

/// The most messages printed or saved together.
pub const MAX_BATCH: usize = 50;

/// The most bytes of pictures embedded in one saved HTML page; pictures
/// past it are left out rather than growing the page without bound.
const MAX_EMBEDDED: usize = 128 * 1024 * 1024;

/// The paper laid out on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Paper {
    /// The printer's paper when it says (Windows' dialog), else this
    /// locale's: US Letter in North America, A4 elsewhere.
    #[default]
    Auto,
    A4,
    A5,
    Letter,
    Legal,
}
impl Paper {
    pub const ALL: [Self; 5] = [Self::Auto, Self::A4, Self::A5, Self::Letter, Self::Legal];
    /// Its size upright, in PDF points; `None` for `Auto`.
    pub fn size(self) -> Option<(f32, f32)> {
        match self {
            Self::Auto => None,
            Self::A4 => Some((595.28, 841.89)),
            Self::A5 => Some((419.53, 595.28)),
            Self::Letter => Some((612., 792.)),
            Self::Legal => Some((612., 1008.)),
        }
    }
    /// Its name, as the paper's own (A4) or in the interface's language.
    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => t!("print-paper-automatic"),
            Self::A4 => "A4",
            Self::A5 => "A5",
            Self::Letter => t!("print-paper-letter"),
            Self::Legal => t!("print-paper-legal"),
        }
    }
    /// For the CSS `@page` of a saved page.
    fn css(self) -> Option<&'static str> {
        match self {
            Self::Auto => None,
            Self::A4 => Some("A4"),
            Self::A5 => Some("A5"),
            Self::Letter => Some("letter"),
            Self::Legal => Some("legal"),
        }
    }
}

/// The space around each page's content.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Margins {
    /// A quarter inch.
    Narrow,
    /// Half an inch.
    #[default]
    Normal,
    /// An inch.
    Wide,
}
impl Margins {
    pub const ALL: [Self; 3] = [Self::Narrow, Self::Normal, Self::Wide];
    /// In PDF points.
    pub fn points(self) -> f32 {
        match self {
            Self::Narrow => 18.,
            Self::Normal => 36.,
            Self::Wide => 72.,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Narrow => t!("print-margins-narrow"),
            Self::Normal => t!("print-margins-normal"),
            Self::Wide => t!("print-margins-wide"),
        }
    }
}

/// How each message's headers are laid out above it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HeaderStyle {
    /// The subject as a heading, then a line for each field.
    #[default]
    Full,
    /// The subject, then the fields run together on as few lines as fit.
    Compact,
    /// No headers: the body alone.
    None,
}
impl HeaderStyle {
    pub const ALL: [Self; 3] = [Self::Full, Self::Compact, Self::None];
    pub fn label(self) -> &'static str {
        match self {
            Self::Full => t!("print-header-full"),
            Self::Compact => t!("print-header-compact"),
            Self::None => t!("print-header-none"),
        }
    }
}

/// Which fields the headers show (the subject always heads them).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct HeaderFields {
    pub from: bool,
    pub to: bool,
    pub cc: bool,
    pub date: bool,
    pub attachments: bool,
}
impl Default for HeaderFields {
    fn default() -> Self {
        Self {
            from: true,
            to: true,
            cc: true,
            date: true,
            attachments: true,
        }
    }
}

/// Everything the print preview offers.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PrintOptions {
    pub paper: Paper,
    pub landscape: bool,
    pub margins: Margins,
    /// How large the content is printed, in percent (`SCALES`).
    pub scale: u16,
    pub header: HeaderStyle,
    pub fields: HeaderFields,
    /// "Page 2 of 5" at the foot of each page.
    pub page_numbers: bool,
    /// The title (the subject, or how many messages) and the day it was
    /// printed at the foot of each page.
    pub footer_title: bool,
    /// Each message after the first starts a page of its own.
    pub new_page_each: bool,
}
impl Default for PrintOptions {
    fn default() -> Self {
        Self {
            paper: Paper::Auto,
            landscape: false,
            margins: Margins::Normal,
            scale: 100,
            header: HeaderStyle::Full,
            fields: HeaderFields::default(),
            page_numbers: true,
            footer_title: false,
            new_page_each: false,
        }
    }
}
impl PrintOptions {
    /// The scales offered, in percent.
    pub const SCALES: [u16; 9] = [50, 67, 75, 90, 100, 110, 125, 150, 200];

    /// The choices kept as `text` (JSON), or the defaults; values out of
    /// range are brought within it.
    pub fn parse(text: Option<&str>) -> Self {
        // A preference larger than any choice could be is not read.
        let options = text
            .filter(|t| t.len() <= 4096)
            .and_then(|t| serde_json::from_str::<Self>(t).ok())
            .unwrap_or_default();
        options.normalized()
    }
    /// As kept, in JSON.
    pub fn to_json(self) -> String {
        serde_json::to_string(&self).unwrap_or_default()
    }
    /// With its scale one of `SCALES` (the nearest).
    pub fn normalized(mut self) -> Self {
        self.scale = Self::nearest_scale(self.scale);
        self
    }
    fn nearest_scale(scale: u16) -> u16 {
        Self::SCALES
            .iter()
            .copied()
            .min_by_key(|s| s.abs_diff(scale))
            .unwrap_or(100)
    }
    /// The next scale up (`step` 1) or down (-1) from this one, within `SCALES`.
    pub fn step_scale(&mut self, step: i32) {
        let at = Self::SCALES
            .iter()
            .position(|s| *s == Self::nearest_scale(self.scale))
            .unwrap_or(4) as i32;
        let next = (at + step).clamp(0, Self::SCALES.len() as i32 - 1) as usize;
        self.scale = Self::SCALES[next];
    }
    /// Whether anything is printed at the foot of the pages.
    pub fn has_footer(&self) -> bool {
        self.page_numbers || self.footer_title
    }
}

/// A message to print or save: the message read whole (its HTML, text and
/// inline pictures), who it's from and when, as the reader says them, and
/// whether its remote pictures are shown (the reader's choice for it).
#[derive(Clone, Debug)]
pub struct PrintItem {
    pub mail: Mail,
    pub from: String,
    pub date: String,
    pub remote: bool,
}
impl PrintItem {
    /// Its subject, or the words for none.
    pub fn subject(&self) -> &str {
        let s = self.mail.subject.trim();
        if s.is_empty() {
            t!("html-print-no-subject")
        } else {
            s
        }
    }
    /// Its header fields chosen in `fields` that have a value: (label, value).
    pub fn header_rows(&self, fields: &HeaderFields) -> Vec<(&'static str, String)> {
        let mut rows = Vec::new();
        let mut add = |on: bool, label: &'static str, value: &str| {
            let value = value.trim();
            if on && !value.is_empty() {
                rows.push((label, value.to_owned()));
            }
        };
        add(fields.from, t!("html-print-from"), &self.from);
        add(fields.to, t!("html-print-to"), &self.mail.to);
        add(fields.cc, t!("html-print-cc"), self.mail.cc());
        add(fields.date, t!("html-print-date"), &self.date);
        let names: Vec<&str> = self
            .mail
            .attachments()
            .iter()
            .map(|a| a.name.trim())
            .filter(|n| !n.is_empty())
            .collect();
        add(
            fields.attachments,
            t!("html-print-attachments"),
            &names.join(", "),
        );
        rows
    }
    /// Its text: the plain-text body, or else the HTML's text, or else its
    /// preview, with Unix line endings.
    pub fn text(&self) -> String {
        let m = &self.mail;
        let text = match (&m.body, &m.html) {
            (Some(body), _) if !body.trim().is_empty() => body.clone(),
            (_, Some(html)) if !html.trim().is_empty() => crate::sync::mime::html_to_text(html),
            _ => m.snippet.clone(),
        };
        text.replace("\r\n", "\n").replace('\r', "\n")
    }
}

/// What printed or saved messages are called: the one message's subject,
/// or how many there are.
pub fn title(items: &[PrintItem]) -> String {
    match items {
        [one] => one.subject().to_owned(),
        _ => t!("print-messages-title", count = items.len()),
    }
}

/// A file name for `items` saved with `extension` ("pdf", "html", "txt").
pub fn file_name(items: &[PrintItem], extension: &str) -> String {
    crate::manage::backend::opened::safe_file_name(&format!("{}.{extension}", title(items)))
}

/// Text for HTML: in an element (`attribute` false) or a quoted attribute.
pub fn escape_html(text: &str, attribute: bool) -> String {
    let mut out = String::with_capacity(text.len() + 16);
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' if attribute => out.push_str("&quot;"),
            '\'' if attribute => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

// Save as Text.

/// `items` as plain text: each message's headers (as `options` lay them
/// out) above its text, messages apart by a rule, or by a form feed where
/// each starts a page.
pub fn messages_text(items: &[PrintItem], options: &PrintOptions) -> String {
    let mut out = String::new();
    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            if options.new_page_each {
                out.push('\u{c}');
            } else {
                out.push_str("\n\n");
                out.push_str(&"—".repeat(40));
                out.push_str("\n\n");
            }
        }
        let rows = item.header_rows(&options.fields);
        match options.header {
            HeaderStyle::Full => {
                out.push_str(item.subject());
                out.push('\n');
                for (label, value) in &rows {
                    out.push_str(&format!("{label}: {value}\n"));
                }
                out.push('\n');
            }
            HeaderStyle::Compact => {
                out.push_str(item.subject());
                out.push('\n');
                if !rows.is_empty() {
                    let line: Vec<String> = rows.iter().map(|(_, v)| v.clone()).collect();
                    out.push_str(&line.join(" · "));
                    out.push('\n');
                }
                out.push('\n');
            }
            HeaderStyle::None => {}
        }
        let text = item.text();
        out.push_str(text.trim_end());
        out.push('\n');
    }
    out
}

// Save as HTML.

/// The page's own styles. Class names are Picacho's own and marked
/// important, so an email's styles don't restyle its headers.
const PAGE_CSS: &str = "body{margin:0;padding:24px;background:#fff;color:#111;\
font-family:system-ui,-apple-system,'Segoe UI',sans-serif}\
.picacho-message{max-width:900px;margin:0 auto 40px auto}\
.picacho-headers{padding:0 0 12px 0 !important;margin:0 0 16px 0 !important;\
border-bottom:1px solid #d0d4da !important;font-family:system-ui,-apple-system,'Segoe UI',sans-serif !important;\
color:#222 !important;background:#fff !important}\
.picacho-headers h1{margin:0 0 8px 0 !important;font-size:20px !important;line-height:1.3 !important;\
font-weight:600 !important;color:#111 !important}\
.picacho-headers .picacho-row{font-size:13px !important;line-height:1.5 !important}\
.picacho-headers .picacho-k{font-weight:600 !important;color:#555 !important}\
.picacho-compact{font-size:13px !important;color:#444 !important}\
.picacho-plain{white-space:pre-wrap;overflow-wrap:break-word;font-size:14px;line-height:1.55}\
.picacho-message+.picacho-message{border-top:1px solid #d0d4da;padding-top:24px}\
@media print{body{padding:0}.picacho-message{max-width:none}}";

/// `items` as one self-contained HTML page (see the module's notes).
pub fn messages_html(items: &[PrintItem], options: &PrintOptions) -> String {
    let remote = items.iter().any(|i| i.remote);
    let csp = if remote {
        "default-src 'none'; img-src data: https: http:; style-src 'unsafe-inline' https:; \
         font-src data: https:; form-action 'none'; base-uri 'none'"
    } else {
        "default-src 'none'; img-src data:; style-src 'unsafe-inline'; font-src data:; \
         form-action 'none'; base-uri 'none'"
    };
    let mut page_rule = String::new();
    let size = match (options.paper.css(), options.landscape) {
        (Some(p), true) => Some(format!("{p} landscape")),
        (Some(p), false) => Some(p.to_owned()),
        (None, true) => Some("landscape".to_owned()),
        (None, false) => None,
    };
    page_rule.push_str("@page{");
    if let Some(size) = size {
        page_rule.push_str(&format!("size:{size};"));
    }
    page_rule.push_str(&format!("margin:{}pt}}", options.margins.points()));
    if options.new_page_each {
        page_rule.push_str(
            "@media print{.picacho-message+.picacho-message{break-before:page;border-top:0;padding-top:0}}",
        );
    }
    if options.scale != 100 {
        page_rule.push_str(&format!(
            "@media print{{body{{zoom:{:.2}}}}}",
            options.scale as f32 / 100.
        ));
    }
    let title = title(items);
    let mut out = String::with_capacity(
        items
            .iter()
            .map(|i| {
                i.mail.html.as_ref().map_or(0, String::len)
                    + i.mail.body.as_ref().map_or(0, String::len)
            })
            .sum::<usize>()
            + 4096,
    );
    // The headers' words read the way the interface's language does; each
    // message's body the way its own text does (`dir="auto"`).
    let direction = match crate::i18n::language_direction(crate::i18n::language()) {
        crate::i18n::Direction::RightToLeft => "rtl",
        crate::i18n::Direction::LeftToRight => "ltr",
    };
    out.push_str(&format!(
        "<!DOCTYPE html>\n<html dir=\"{direction}\"><head><meta charset=\"utf-8\">\n"
    ));
    out.push_str(&format!(
        "<meta http-equiv=\"Content-Security-Policy\" content=\"{csp}\">\n"
    ));
    out.push_str("<meta name=\"referrer\" content=\"no-referrer\">\n");
    out.push_str("<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n");
    out.push_str("<meta name=\"generator\" content=\"Picacho\">\n");
    out.push_str(&format!("<title>{}</title>\n", escape_html(&title, false)));
    out.push_str(&format!(
        "<style>{PAGE_CSS}{page_rule}</style>\n</head><body>\n"
    ));
    let mut budget = MAX_EMBEDDED;
    for item in items {
        out.push_str("<article class=\"picacho-message\">\n");
        out.push_str(&headers_html(item, options));
        out.push_str("<div class=\"picacho-body\" dir=\"auto\">\n");
        let m = &item.mail;
        match (&m.html, &m.body) {
            (Some(html), _) if !html.trim().is_empty() => {
                out.push_str(&sanitize_email(html, &m.inline, item.remote, &mut budget));
            }
            _ => {
                out.push_str("<div class=\"picacho-plain\">");
                out.push_str(&escape_html(&item.text(), false));
                out.push_str("</div>");
            }
        }
        out.push_str("\n</div>\n</article>\n");
    }
    out.push_str("</body></html>\n");
    out
}

/// A message's headers for the saved page, as `options` lay them out.
fn headers_html(item: &PrintItem, options: &PrintOptions) -> String {
    let rows = item.header_rows(&options.fields);
    let subject = escape_html(item.subject(), false);
    match options.header {
        HeaderStyle::None => String::new(),
        HeaderStyle::Full => {
            let mut out = format!("<header class=\"picacho-headers\"><h1>{subject}</h1>");
            for (label, value) in rows {
                out.push_str(&format!(
                    "<div class=\"picacho-row\"><span class=\"picacho-k\">{}:</span> {}</div>",
                    escape_html(label, false),
                    escape_html(&value, false)
                ));
            }
            out.push_str("</header>\n");
            out
        }
        HeaderStyle::Compact => {
            let line: Vec<String> = rows.iter().map(|(_, v)| escape_html(v, false)).collect();
            format!(
                "<header class=\"picacho-headers\"><h1>{subject}</h1><div class=\"picacho-compact\">{}</div></header>\n",
                line.join(" · ")
            )
        }
    }
}

/// Elements left out of a saved email with what's in them.
fn dropped_element(tag: &str) -> bool {
    matches!(
        tag,
        "script"
            | "noscript"
            | "template"
            | "iframe"
            | "frame"
            | "frameset"
            | "object"
            | "embed"
            | "applet"
            | "param"
            | "form"
            | "input"
            | "button"
            | "select"
            | "option"
            | "optgroup"
            | "textarea"
            | "datalist"
            | "output"
            | "meta"
            | "link"
            | "base"
            | "title"
            | "canvas"
            | "video"
            | "audio"
            | "source"
            | "track"
            | "portal"
            | "dialog"
            | "slot"
            // SVG's ways to run script, show a page, or change an
            // attribute (an address) after the page has been checked.
            | "foreignobject"
            | "animate"
            | "set"
            | "animatemotion"
            | "animatetransform"
            | "discard"
            | "handler"
            | "listener"
    )
}

fn void_element(tag: &str) -> bool {
    matches!(
        tag,
        "area"
            | "base"
            | "br"
            | "col"
            | "embed"
            | "hr"
            | "img"
            | "input"
            | "link"
            | "meta"
            | "source"
            | "track"
            | "wbr"
    )
}

/// A tag or attribute name HTML reads back as written.
fn plain_name(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_alphabetic())
        && name.len() <= 64
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | ':'))
}

/// The scheme of `url` (lowercase, without controls or spaces), if it has one.
fn scheme(url: &str) -> Option<String> {
    let clean: String = url
        .chars()
        .filter(|c| !c.is_whitespace() && !c.is_control())
        .take(64)
        .collect::<String>()
        .to_ascii_lowercase();
    let (scheme, _) = clean.split_once(':')?;
    (!scheme.is_empty() && !scheme.contains(['/', '?', '#'])).then(|| scheme.to_owned())
}

/// Whether `url` may be a link in a saved page.
fn safe_link(url: &str) -> bool {
    match scheme(url) {
        Some(s) => matches!(
            s.as_str(),
            "http" | "https" | "mailto" | "tel" | "sms" | "ftp"
        ),
        // Only a place in the page: relative addresses have nowhere to go.
        None => url.trim_start().starts_with('#'),
    }
}

/// Embeds the message's pictures, and keeps or leaves out remote ones.
struct Embedder<'a> {
    inline: &'a InlineParts,
    remote: bool,
    budget: &'a mut usize,
    /// Parts already written as `data:` addresses, by address.
    done: HashMap<String, Option<std::rc::Rc<String>>>,
}
impl Embedder<'_> {
    /// The address a picture at `url` is saved with, or `None` to leave it out.
    fn picture(&mut self, url: &str) -> Option<String> {
        let url = url.trim();
        let scheme = scheme(url);
        match scheme.as_deref() {
            Some("cid") => self.embedded(url, |parts, u| parts.get(u)),
            Some("data") => {
                let lower = url.get(..32).unwrap_or(url).to_ascii_lowercase();
                lower.starts_with("data:image/").then(|| url.to_owned())
            }
            Some("http" | "https") => {
                // The message's own copy (Content-Location), else the
                // remote picture where the reader shows those.
                if self.inline.at_location(url).is_some() {
                    return self.embedded(url, |parts, u| parts.at_location(u));
                }
                self.remote.then(|| url.to_owned())
            }
            None if url.starts_with("//") && self.remote => Some(format!("https:{url}")),
            _ => None,
        }
    }
    fn embedded(
        &mut self,
        url: &str,
        find: impl Fn(&InlineParts, &str) -> Option<std::sync::Arc<Vec<u8>>>,
    ) -> Option<String> {
        if let Some(done) = self.done.get(url) {
            return done.as_ref().map(|s| s.as_str().to_owned());
        }
        let data = find(self.inline, url).and_then(|bytes| {
            let encoded_len = bytes.len().div_ceil(3) * 4 + 64;
            if encoded_len > *self.budget {
                return None;
            }
            *self.budget -= encoded_len;
            let mime = image::guess_format(&bytes)
                .ok()
                .map(|f| f.to_mime_type())
                .unwrap_or("application/octet-stream");
            Some(std::rc::Rc::new(format!(
                "data:{mime};base64,{}",
                base64::engine::general_purpose::STANDARD.encode(bytes.as_slice())
            )))
        });
        let out = data.as_ref().map(|s| s.as_str().to_owned());
        self.done.insert(url.to_owned(), data);
        out
    }
    /// CSS with its `url(…)`s embedded, kept or emptied as pictures are,
    /// and `@import`s left out unless remote content is shown. `None`
    /// when what's left could still run script or (remote content
    /// blocked) load anything.
    fn css(&mut self, text: &str) -> Option<String> {
        if css::unsafe_value(text) {
            return None;
        }
        let mut out = String::with_capacity(text.len());
        let mut rest = text;
        while let Some(at) = find_ascii_ci(rest, "url(") {
            out.push_str(&rest[..at]);
            let after = &rest[at + 4..];
            let inner = after.trim_start();
            let (url, consumed) = match inner.chars().next() {
                Some(q @ ('"' | '\'')) => {
                    let end = inner[1..].find(q)?;
                    let tail = &inner[1 + end + 1..];
                    let close = tail.find(')')?;
                    (&inner[1..1 + end], inner.len() - tail.len() + close + 1)
                }
                _ => {
                    let close = inner.find(')')?;
                    (inner[..close].trim(), close + 1)
                }
            };
            let skipped = after.len() - inner.len();
            match self.picture(url) {
                Some(kept) => {
                    out.push_str(&format!("url(\"{}\")", kept.replace(['"', '\\', '\n'], "")))
                }
                None => out.push_str("url(\"data:,\")"),
            }
            rest = &after[skipped + consumed..];
        }
        out.push_str(rest);
        if !self.remote {
            out = replace_ascii_ci(&out, "@import", "@-picacho-blocked");
            out = replace_ascii_ci(&out, "image-set(", "-picacho-blocked(");
            // Escapes can still spell what was taken out (`u\72l(`): the
            // text as CSS reads it must not load anything.
            let read = css::normalized(&out);
            if read.contains("@import") || read.contains("image-set(") {
                return None;
            }
            let loads = read.match_indices("url(").any(|(at, _)| {
                let u = read[at + 4..].trim_start_matches(['"', '\'']);
                !u.starts_with("data:")
            });
            if loads {
                return None;
            }
        }
        Some(out.replace("</", "<\\/"))
    }
}

/// Where `needle` (ASCII) first is in `haystack`, ignoring ASCII case.
fn find_ascii_ci(haystack: &str, needle: &str) -> Option<usize> {
    let h = haystack.as_bytes();
    let n = needle.as_bytes();
    if n.is_empty() || h.len() < n.len() {
        return None;
    }
    (0..=h.len() - n.len()).find(|&i| h[i..i + n.len()].eq_ignore_ascii_case(n))
}

/// `haystack` with each `needle` (ASCII, any case) replaced by `with`.
fn replace_ascii_ci(haystack: &str, needle: &str, with: &str) -> String {
    let mut out = String::with_capacity(haystack.len());
    let mut rest = haystack;
    while let Some(at) = find_ascii_ci(rest, needle) {
        out.push_str(&rest[..at]);
        out.push_str(with);
        rest = &rest[at + needle.len()..];
    }
    out.push_str(rest);
    out
}

/// An email's HTML written back for a saved page: its style sheets and
/// the content of its body (in a `div` with the body's own colors), with
/// what could run, reach out or change the page taken out (see the
/// module's notes).
fn sanitize_email(html: &str, inline: &InlineParts, remote: bool, budget: &mut usize) -> String {
    use html5ever::tendril::TendrilSink as _;
    let dom = html5ever::parse_document(RcDom::default(), Default::default()).one(html);
    let mut embed = Embedder {
        inline,
        remote,
        budget,
        done: HashMap::new(),
    };
    let mut out = String::with_capacity(html.len() + 256);
    // The document's style sheets and body, wherever the parser put them.
    let mut styles = Vec::new();
    let mut body: Option<Handle> = None;
    let mut stack = vec![dom.document.clone()];
    while let Some(node) = stack.pop() {
        if let NodeData::Element { name, .. } = &node.data {
            let tag = name.local.to_string().to_ascii_lowercase();
            if tag == "body" && body.is_none() {
                body = Some(node.clone());
                continue;
            }
            if tag == "style" {
                styles.push(node.clone());
                continue;
            }
            if tag != "html" && tag != "head" {
                continue;
            }
        }
        for child in node.children.borrow().iter().rev() {
            stack.push(child.clone());
        }
    }
    for style in styles {
        if let Some(css) = embed.css(&text_of(&style)) {
            out.push_str("<style>");
            out.push_str(&css);
            out.push_str("</style>\n");
        }
    }
    let Some(body) = body else {
        return out;
    };
    // The body's colors and style, on the div that stands for it.
    let mut style = String::new();
    if let NodeData::Element { attrs, .. } = &body.data {
        for a in attrs.borrow().iter() {
            let value = a.value.to_string();
            match &*a.name.local.to_string().to_ascii_lowercase() {
                "bgcolor" if css::color(&value).is_some() => {
                    style.push_str(&format!(
                        "background-color:{};",
                        css::color(&value).map(|c| c.to_css()).unwrap_or_default()
                    ));
                }
                "text" if css::color(&value).is_some() => {
                    style.push_str(&format!(
                        "color:{};",
                        css::color(&value).map(|c| c.to_css()).unwrap_or_default()
                    ));
                }
                "style" => {
                    if let Some(css) = embed.css(&value) {
                        style.push_str(&css);
                    }
                }
                _ => {}
            }
        }
    }
    out.push_str("<div class=\"picacho-email\"");
    if !style.is_empty() {
        out.push_str(" style=\"");
        out.push_str(&escape_html(&style, true));
        out.push('"');
    }
    out.push('>');
    write_children(&body, &mut embed, &mut out);
    out.push_str("</div>");
    out
}

/// The text inside `node` (a style sheet's).
fn text_of(node: &Handle) -> String {
    let mut text = String::new();
    for child in node.children.borrow().iter() {
        if let NodeData::Text { contents } = &child.data {
            text.push_str(&contents.borrow());
        }
    }
    text
}

/// How deep elements are written; deeper, only their text is.
const MAX_DEPTH: usize = 512;

/// Writes what's in `root`, without recursing (an email can nest
/// thousands of elements deep).
fn write_children(root: &Handle, embed: &mut Embedder, out: &mut String) {
    enum Step {
        Enter(Handle, usize),
        Close(String),
    }
    let mut steps: Vec<Step> = root
        .children
        .borrow()
        .iter()
        .rev()
        .map(|c| Step::Enter(c.clone(), 1))
        .collect();
    while let Some(step) = steps.pop() {
        let (node, depth) = match step {
            Step::Close(tag) => {
                out.push_str("</");
                out.push_str(&tag);
                out.push('>');
                continue;
            }
            Step::Enter(node, depth) => (node, depth),
        };
        match &node.data {
            NodeData::Text { contents } => out.push_str(&escape_html(&contents.borrow(), false)),
            NodeData::Element { name, attrs, .. } => {
                let tag = name.local.to_string().to_ascii_lowercase();
                if dropped_element(&tag) {
                    continue;
                }
                if tag == "style" {
                    if let Some(css) = embed.css(&text_of(&node)) {
                        out.push_str("<style>");
                        out.push_str(&css);
                        out.push_str("</style>");
                    }
                    continue;
                }
                // Wrappers the page has already, names HTML wouldn't read
                // back as one tag, and elements nested too deep: only
                // what's in them.
                let unwrap = matches!(tag.as_str(), "html" | "head" | "body")
                    || !plain_name(&tag)
                    || depth > MAX_DEPTH;
                if !unwrap {
                    out.push('<');
                    out.push_str(&tag);
                    write_attributes(&tag, &attrs.borrow(), embed, out);
                    out.push('>');
                    if void_element(&tag) {
                        continue;
                    }
                    steps.push(Step::Close(tag));
                }
                for child in node.children.borrow().iter().rev() {
                    steps.push(Step::Enter(child.clone(), depth + 1));
                }
            }
            _ => {}
        }
    }
}

/// An element's attributes as saved: no handlers, script addresses or
/// ways to load what isn't allowed; pictures embedded; links opened apart
/// from the page.
fn write_attributes(
    tag: &str,
    attrs: &[html5ever::Attribute],
    embed: &mut Embedder,
    out: &mut String,
) {
    let mut link = false;
    for a in attrs {
        let mut name = a.name.local.to_string().to_ascii_lowercase();
        if let Some(prefix) = &a.name.prefix {
            name = format!("{}:{name}", prefix.to_string().to_ascii_lowercase());
        }
        let value = a.value.to_string();
        if !plain_name(&name)
            || name.starts_with("on")
            || name.starts_with("xmlns")
            || matches!(
                name.as_str(),
                "srcdoc"
                    | "srcset"
                    | "formaction"
                    | "action"
                    | "ping"
                    | "autofocus"
                    | "contenteditable"
                    | "http-equiv"
                    | "lowsrc"
                    | "dynsrc"
                    | "poster"
                    | "data"
                    | "codebase"
                    | "rel"
                    | "nonce"
                    | "integrity"
                    | "xml:base"
            )
        {
            continue;
        }
        let value = match name.as_str() {
            "href" | "xlink:href" => {
                // SVG's `<image>` and `<use>` load what they name.
                if matches!(tag, "image" | "use" | "feimage") {
                    match embed.picture(&value) {
                        Some(v) => v,
                        None => continue,
                    }
                } else if safe_link(&value) {
                    link = tag == "a" || tag == "area";
                    value
                } else {
                    continue;
                }
            }
            "src" => match embed.picture(&value) {
                Some(v) if tag == "img" || tag == "image" => v,
                _ => continue,
            },
            "background" => match embed.picture(&value) {
                Some(v) => v,
                None => continue,
            },
            "cite" | "longdesc" | "usemap" | "itemtype" | "itemid" | "manifest" | "profile" => {
                if !value.trim_start().starts_with('#') && !safe_link(&value) {
                    continue;
                }
                value
            }
            "style" => match embed.css(&value) {
                Some(v) => v,
                None => continue,
            },
            _ if css::unsafe_value(&value) => continue,
            _ => value,
        };
        out.push(' ');
        out.push_str(&name);
        out.push_str("=\"");
        out.push_str(&escape_html(&value, true));
        out.push('"');
    }
    if link {
        out.push_str(" rel=\"noopener noreferrer\"");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    fn item(html: Option<&str>, body: Option<&str>, remote: bool) -> PrintItem {
        PrintItem {
            mail: Mail {
                subject: "Quarterly <report>".into(),
                to: "bo@example.org".into(),
                html: html.map(Into::into),
                body: body.map(Into::into),
                ..Mail::default()
            },
            from: "Ana <ana@example.org>".into(),
            date: "Nov 24, 2026".into(),
            remote,
        }
    }

    #[test]
    fn options_round_trip_and_are_brought_into_range() {
        let mut o = PrintOptions {
            paper: Paper::Legal,
            landscape: true,
            scale: 125,
            header: HeaderStyle::Compact,
            ..PrintOptions::default()
        };
        o.fields.cc = false;
        assert_eq!(PrintOptions::parse(Some(&o.to_json())), o);
        assert_eq!(
            PrintOptions::parse(Some("not json")),
            PrintOptions::default()
        );
        assert_eq!(PrintOptions::parse(None), PrintOptions::default());
        // Unknown and missing fields: the rest kept, defaults for those.
        let partial = PrintOptions::parse(Some(r#"{"scale":9999,"paper":"a4","nonsense":1}"#));
        assert_eq!(partial.paper, Paper::A4);
        assert_eq!(partial.scale, 200);
        assert!(partial.fields.from);
        let huge = format!("{{\"scale\":{}}}", "1".repeat(5000));
        assert_eq!(PrintOptions::parse(Some(&huge)), PrintOptions::default());
        let mut s = PrintOptions::default();
        s.step_scale(1);
        assert_eq!(s.scale, 110);
        for _ in 0..20 {
            s.step_scale(-1);
        }
        assert_eq!(s.scale, 50);
    }

    #[test]
    fn text_has_the_chosen_headers_and_each_message() {
        let a = item(None, Some("Hello\r\nthere"), false);
        let b = item(Some("<p>From <b>HTML</b></p>"), None, false);
        let mut o = PrintOptions::default();
        o.fields.to = false;
        let text = messages_text(&[a.clone(), b.clone()], &o);
        assert!(text.starts_with(
            "Quarterly <report>\nFrom: Ana <ana@example.org>\nDate: Nov 24, 2026\n\nHello\nthere\n"
        ));
        assert!(!text.contains("To:"));
        assert!(text.contains("From HTML"));
        assert!(!text.contains('\r'));
        o.new_page_each = true;
        o.header = HeaderStyle::None;
        let text = messages_text(&[a, b], &o);
        assert_eq!(text.matches('\u{c}').count(), 1);
        assert!(!text.contains("Quarterly"));
    }

    #[test]
    fn html_is_self_contained_and_runs_nothing() {
        use image::ImageEncoder as _;
        let mut png = Vec::new();
        image::codecs::png::PngEncoder::new(&mut png)
            .write_image(&[1, 2, 3, 255], 1, 1, image::ExtendedColorType::Rgba8)
            .unwrap();
        let mut parts = InlineParts::default();
        parts.insert("logo@x", png);
        let mut it = item(
            Some(
                "<html><head><style>p{color:red;background:url(https://track.example/a.gif)}</style>\
                 <script>alert(1)</script><base href=\"https://evil.example/\"></head>\
                 <body bgcolor=\"#ffeedd\" onload=\"x()\"><p onclick=\"x()\">Hi <a href=\"javascript:alert(1)\">bad</a>\
                 <a href=\"https://ok.example/\">ok</a></p>\
                 <img src=\"cid:logo@x\"><img src=\"https://track.example/pixel.gif\">\
                 <iframe src=\"https://x\"></iframe><svg><script>1</script><a xlink:href=\"javascript:1\">s</a>\
                 <animate attributeName=\"href\" to=\"javascript:1\"/></svg>\
                 <div style=\"background:u\\72l(https://t.example/x)\">esc</div></body></html>",
            ),
            None,
            false,
        );
        it.mail.inline = Arc::new(parts);
        let html = messages_html(&[it.clone()], &PrintOptions::default());
        let lower = html.to_ascii_lowercase();
        assert!(lower.starts_with("<!doctype html>"));
        assert!(lower.contains("content-security-policy"));
        assert!(!lower.contains("<script"));
        assert!(!lower.contains("javascript:"));
        assert!(!lower.contains("onload") && !lower.contains("onclick"));
        assert!(
            !lower.contains("<iframe") && !lower.contains("<base") && !lower.contains("<animate")
        );
        assert!(!lower.contains("track.example"));
        assert!(!lower.contains("t.example"));
        assert!(lower.contains("data:image/png;base64,"));
        assert!(html.contains("href=\"https://ok.example/\" rel=\"noopener noreferrer\""));
        assert!(html.contains("background-color:#ffeedd"));
        assert!(html.contains("Quarterly &lt;report&gt;"));
        // With remote pictures shown, they stay.
        it.remote = true;
        let html = messages_html(&[it], &PrintOptions::default());
        assert!(html.contains("https://track.example/pixel.gif"));
        assert!(html.contains("img-src data: https: http:"));
    }

    #[test]
    fn plain_text_and_deep_nesting_are_written_safely() {
        let it = item(None, Some("<b>not bold</b> & more"), false);
        let html = messages_html(&[it], &PrintOptions::default());
        assert!(html.contains("&lt;b&gt;not bold&lt;/b&gt; &amp; more"));
        let deep = format!("{}text{}", "<div>".repeat(5000), "</div>".repeat(5000));
        let it = item(Some(&deep), None, false);
        let html = messages_html(&[it], &PrintOptions::default());
        assert!(html.contains("text"));
    }

    #[test]
    fn page_rules_follow_the_options() {
        let it = item(None, Some("x"), false);
        let o = PrintOptions {
            paper: Paper::A5,
            landscape: true,
            margins: Margins::Wide,
            new_page_each: true,
            ..PrintOptions::default()
        };
        let html = messages_html(&[it.clone(), it], &o);
        assert!(html.contains("@page{size:A5 landscape;margin:72pt}"));
        assert!(html.contains("break-before:page"));
        assert_eq!(html.matches("<article").count(), 2);
    }
}
