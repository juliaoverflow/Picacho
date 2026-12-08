//! Printing's choices and saving messages as files other than PDF.
//!
//! `PrintOptions` are what the print preview offers (paper, orientation,
//! margins, scale, the header's layout and fields, the footer, whether
//! each message starts a page, a contents page, archival PDF); they are
//! kept as the `print_options` preference and used by Print, Save as PDF
//! (`display::html::print`), Save as HTML and Save as Text alike.
//!
//! What is printed comes from a `PrintSource`: the messages as listed
//! (subject, sender, date), each read whole only when it is laid out or
//! written, so a whole conversation or a large selection is never held in
//! memory at once.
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

/// The most messages printed or saved together: a whole conversation or
/// selection, read one message at a time as it is laid out.
pub const MAX_BATCH: usize = 2000;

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
    /// The Message-ID, which names the message for records (off unless
    /// chosen).
    pub message_id: bool,
}
impl Default for HeaderFields {
    fn default() -> Self {
        Self {
            from: true,
            to: true,
            cc: true,
            date: true,
            attachments: true,
            message_id: false,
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
    /// Several messages begin with a contents page: what was printed, its
    /// dates and people, and each message with the page it starts on.
    pub contents: bool,
    /// A saved PDF is written as PDF/A-2b, for keeping (when what it
    /// shows allows: otherwise as an ordinary PDF, and said so).
    pub archival: bool,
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
            contents: true,
            archival: false,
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
    /// What isn't loaded as a tracker (the reader's), whether remote
    /// pictures are shown or not.
    pub trackers: std::sync::Arc<crate::manage::spy_pixels::TrackerPolicy>,
    /// It couldn't be read whole (offline, say): what the list has of it
    /// is printed, and its headers say so.
    pub incomplete: bool,
}

/// Where the messages printed or saved together come from, in order.
///
/// `listed` is what the list has of each (enough for titles, contents
/// and headers); `whole` reads one whole when it is laid out or written,
/// and is let go of after, so only one message's content is held at a
/// time however many are printed.
pub trait PrintSource: Send + Sync {
    /// How many messages.
    fn len(&self) -> usize;
    /// Message `i` as listed (perhaps without its body yet).
    fn listed(&self, i: usize) -> Option<&PrintItem>;
    /// Message `i` read whole, or as listed (`incomplete`) when it can't be.
    fn whole(&self, i: usize) -> Option<PrintItem> {
        self.listed(i).cloned()
    }
    /// How many messages couldn't be read whole so far.
    fn failed(&self) -> usize {
        0
    }
    /// What the document should say about what it holds, first (a
    /// conversation its server couldn't complete).
    fn note(&self) -> Option<&str> {
        None
    }
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
impl PrintSource for Vec<PrintItem> {
    fn len(&self) -> usize {
        self.as_slice().len()
    }
    fn listed(&self, i: usize) -> Option<&PrintItem> {
        self.get(i)
    }
}
impl PrintSource for &[PrintItem] {
    fn len(&self) -> usize {
        <[PrintItem]>::len(self)
    }
    fn listed(&self, i: usize) -> Option<&PrintItem> {
        self.get(i)
    }
}

/// The messages of `source` as listed, in order.
pub fn listed(source: &dyn PrintSource) -> impl Iterator<Item = &PrintItem> {
    (0..source.len()).filter_map(move |i| source.listed(i))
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
        add(
            fields.message_id,
            t!("print-message-id"),
            &self.mail.message_id,
        );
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
        let text = match (m.body.as_ref(), m.html.as_ref()) {
            (Some(body), _) if !body.trim().is_empty() => body.clone(),
            (_, Some(html)) if !html.trim().is_empty() => crate::sync::mime::html_to_text(html),
            _ => m.snippet.clone(),
        };
        text.replace("\r\n", "\n").replace('\r', "\n")
    }
}

/// What the messages of `source` printed or saved together are called:
/// the one message's subject; a conversation's subject (without its Re:
/// and Fwd:) when every message has it; or how many there are.
pub fn title_of(source: &dyn PrintSource) -> String {
    let count = source.len();
    let mut all = listed(source);
    let Some(first) = all.next() else {
        return t!("print-messages-title", count = 0);
    };
    if count == 1 {
        return first.subject().to_owned();
    }
    let key = crate::manage::conversation::conversation_subject(&first.mail.subject);
    let shared = !key.is_empty()
        && all.all(|i| crate::manage::conversation::conversation_subject(&i.mail.subject) == key);
    if shared {
        t!(
            "print-conversation-title",
            subject = bare_subject(first.subject()),
            count = count
        )
    } else {
        t!("print-messages-title", count = count)
    }
}

/// `subject` without the Re:, Fwd: (and their translations) replies and
/// forwards add before it, its own case kept.
pub fn bare_subject(subject: &str) -> &str {
    const PREFIXES: [&str; 10] = [
        "re:", "fwd:", "fw:", "aw:", "wg:", "sv:", "vs:", "tr:", "rv:", "réf:",
    ];
    let mut s = subject.trim();
    loop {
        let found = PREFIXES.iter().find(|p| {
            s.get(..p.len())
                .is_some_and(|head| head.to_lowercase() == **p)
        });
        if let Some(p) = found {
            s = s[p.len()..].trim_start();
            continue;
        }
        // "Re[2]:" and "Re (2):" as some clients write them.
        let lower = s.get(..4).map(str::to_ascii_lowercase).unwrap_or_default();
        if (lower.starts_with("re[") || lower.starts_with("re ("))
            && let Some(i) = s.find(':').filter(|i| *i < 8)
        {
            s = s[i + 1..].trim_start();
            continue;
        }
        break;
    }
    if s.is_empty() { subject.trim() } else { s }
}

/// A file name for the messages of `source` saved with `extension`
/// ("pdf", "html", "txt").
pub fn file_name_of(source: &dyn PrintSource, extension: &str) -> String {
    crate::manage::backend::opened::safe_file_name(&format!("{}.{extension}", title_of(source)))
}

/// The people the messages of `source` are from, each once (by address,
/// as the first of their messages names them), in order; at most `most`.
pub fn senders(source: &dyn PrintSource, most: usize) -> (Vec<String>, usize) {
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    let mut more = 0usize;
    for item in listed(source) {
        let from = item.from.trim();
        let key = if item.mail.from.trim().is_empty() {
            from.to_lowercase()
        } else {
            item.mail.from.trim().to_lowercase()
        };
        if from.is_empty() || !seen.insert(key) {
            continue;
        }
        if out.len() < most {
            out.push(from.to_owned());
        } else {
            more += 1;
        }
    }
    (out, more)
}

/// The span the messages of `source` were sent in: the earliest's and the
/// latest's dates as listed, when they have them.
pub fn date_span(source: &dyn PrintSource) -> Option<(&str, &str)> {
    let dated = || listed(source).filter(|i| i.mail.date > 0 && !i.date.trim().is_empty());
    let first = dated().min_by_key(|i| i.mail.date)?;
    let last = dated().max_by_key(|i| i.mail.date)?;
    Some((first.date.trim(), last.date.trim()))
}

/// One line saying what `source` holds: how many messages, and when they
/// were sent.
pub fn summary_line(source: &dyn PrintSource) -> String {
    let count = t!("print-message-count", count = source.len());
    match date_span(source) {
        Some((first, last)) if first != last => {
            format!(
                "{count} · {}",
                t!("print-date-span", first = first, last = last)
            )
        }
        Some((only, _)) => format!("{count} · {only}"),
        None => count,
    }
}

/// Where message `index` (from 0) of `count` stands, for its headers when
/// several are printed together; `None` for one.
pub fn sequence(index: usize, count: usize) -> Option<String> {
    (count > 1).then(|| t!("print-message-of", number = index + 1, count = count))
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
#[cfg(test)]
pub fn messages_text(items: &[PrintItem], options: &PrintOptions) -> String {
    let mut out = Vec::new();
    // Writing to memory can't fail.
    let _ = write_messages_text(&items, options, &mut out);
    String::from_utf8(out).unwrap_or_default()
}

/// `messages_text` for the messages of `source`, written to `out` one
/// message at a time (each read whole only while it is written). Several
/// messages begin with a contents list when `options.contents`.
pub fn write_messages_text(
    source: &dyn PrintSource,
    options: &PrintOptions,
    out: &mut dyn std::io::Write,
) -> std::io::Result<()> {
    let count = source.len();
    if let Some(note) = source.note() {
        writeln!(out, "({note})\n")?;
    }
    if options.contents && count > 1 {
        writeln!(out, "{}", title_of(source))?;
        writeln!(out, "{}", summary_line(source))?;
        let (people, more) = senders(source, CONTENTS_PEOPLE);
        if !people.is_empty() {
            writeln!(out, "{}", people_line(&people, more))?;
        }
        writeln!(out)?;
        for (i, item) in listed(source).enumerate() {
            writeln!(
                out,
                "{:>4}. {} · {} · {}",
                i + 1,
                one_line(&item.date),
                one_line(&item.from),
                one_line(item.subject())
            )?;
        }
        if options.new_page_each {
            out.write_all("\u{c}".as_bytes())?;
        } else {
            writeln!(out, "\n{}\n", "—".repeat(40))?;
        }
    }
    for i in 0..count {
        let Some(item) = source.whole(i) else {
            continue;
        };
        if i > 0 {
            if options.new_page_each {
                out.write_all("\u{c}".as_bytes())?;
            } else {
                writeln!(out, "\n\n{}\n", "—".repeat(40))?;
            }
        }
        let rows = item.header_rows(&options.fields);
        match options.header {
            HeaderStyle::Full | HeaderStyle::Compact => {
                if let Some(seq) = sequence(i, count) {
                    writeln!(out, "[{seq}]")?;
                }
                writeln!(out, "{}", item.subject())?;
                if options.header == HeaderStyle::Full {
                    for (label, value) in &rows {
                        writeln!(out, "{label}: {value}")?;
                    }
                } else if !rows.is_empty() {
                    let line: Vec<&str> = rows.iter().map(|(_, v)| v.as_str()).collect();
                    writeln!(out, "{}", line.join(" · "))?;
                }
                if item.incomplete {
                    writeln!(out, "({})", t!("print-only-the-preview"))?;
                }
                writeln!(out)?;
            }
            HeaderStyle::None => {
                if item.incomplete {
                    writeln!(out, "({})\n", t!("print-only-the-preview"))?;
                }
            }
        }
        let text = item.text();
        writeln!(out, "{}", text.trim_end())?;
    }
    Ok(())
}

/// The most people named on a contents page; the rest are counted.
pub const CONTENTS_PEOPLE: usize = 30;

/// "People: Ana, Bo and 3 others".
pub fn people_line(people: &[String], more: usize) -> String {
    let names = people.join(", ");
    if more > 0 {
        t!("print-people-and-more", people = names, count = more)
    } else {
        t!("print-people", people = names)
    }
}

/// `text` on one line: its line breaks and controls as spaces.
fn one_line(text: &str) -> String {
    text.split(|c: char| c.is_whitespace() || c.is_control())
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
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
.picacho-seq{font-size:12px !important;color:#5f6368 !important;margin:0 0 4px 0 !important}\
.picacho-note{font-size:12px !important;color:#a50e0e !important;margin:4px 0 0 0 !important}\
.picacho-contents{max-width:900px;margin:0 auto 40px auto;font-size:13px}\
.picacho-contents h1{font-size:22px;margin:0 0 8px 0}\
.picacho-contents .picacho-meta{color:#444;margin:0 0 4px 0}\
.picacho-contents ol{padding-left:2.5em;line-height:1.6}\
.picacho-contents a{color:#1a5fb4;text-decoration:none}\
@media print{body{padding:0}.picacho-message{max-width:none}}";

/// `items` as one self-contained HTML page (see the module's notes).
#[cfg(test)]
pub fn messages_html(items: &[PrintItem], options: &PrintOptions) -> String {
    let mut out = Vec::new();
    // Writing to memory can't fail.
    let _ = write_messages_html(&items, options, &mut out);
    String::from_utf8(out).unwrap_or_default()
}

/// `messages_html` for the messages of `source`, written to `out` one
/// message at a time (each read whole only while it is written).
pub fn write_messages_html(
    source: &dyn PrintSource,
    options: &PrintOptions,
    out: &mut dyn std::io::Write,
) -> std::io::Result<()> {
    let count = source.len();
    let remote = listed(source).any(|i| i.remote);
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
    let title = title_of(source);
    // The headers' words read the way the interface's language does; each
    // message's body the way its own text does (`dir="auto"`).
    let direction = match crate::i18n::language_direction(crate::i18n::language()) {
        crate::i18n::Direction::RightToLeft => "rtl",
        crate::i18n::Direction::LeftToRight => "ltr",
    };
    write!(
        out,
        "<!DOCTYPE html>\n<html dir=\"{direction}\"><head><meta charset=\"utf-8\">\n"
    )?;
    writeln!(
        out,
        "<meta http-equiv=\"Content-Security-Policy\" content=\"{csp}\">"
    )?;
    out.write_all(b"<meta name=\"referrer\" content=\"no-referrer\">\n")?;
    out.write_all(b"<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n")?;
    out.write_all(b"<meta name=\"generator\" content=\"Picacho\">\n")?;
    writeln!(out, "<title>{}</title>", escape_html(&title, false))?;
    write!(out, "<style>{PAGE_CSS}{page_rule}</style>\n</head><body>\n")?;
    if let Some(note) = source.note() {
        writeln!(
            out,
            "<div class=\"picacho-contents\"><div class=\"picacho-note\">{}</div></div>",
            escape_html(note, false)
        )?;
    }
    if options.contents && count > 1 {
        out.write_all(contents_html(source).as_bytes())?;
    }
    let mut budget = MAX_EMBEDDED;
    for i in 0..count {
        let Some(item) = source.whole(i) else {
            continue;
        };
        writeln!(
            out,
            "<article class=\"picacho-message\" id=\"picacho-m{}\">",
            i + 1
        )?;
        out.write_all(headers_html(&item, options, sequence(i, count)).as_bytes())?;
        out.write_all(b"<div class=\"picacho-body\" dir=\"auto\">\n")?;
        let m = &item.mail;
        match (m.html.as_ref(), m.body.as_ref()) {
            (Some(html), _) if !html.trim().is_empty() => {
                out.write_all(
                    sanitize_email(html, &m.inline, item.remote, &mut budget).as_bytes(),
                )?;
            }
            _ => {
                out.write_all(b"<div class=\"picacho-plain\">")?;
                out.write_all(escape_html(&item.text(), false).as_bytes())?;
                out.write_all(b"</div>")?;
            }
        }
        out.write_all(b"\n</div>\n</article>\n")?;
    }
    out.write_all(b"</body></html>\n")?;
    Ok(())
}

/// The saved page's contents: what it holds, and a link to each message.
fn contents_html(source: &dyn PrintSource) -> String {
    let mut out = String::from("<nav class=\"picacho-contents\">");
    out.push_str(&format!(
        "<h1>{}</h1><div class=\"picacho-meta\">{}</div>",
        escape_html(&title_of(source), false),
        escape_html(&summary_line(source), false)
    ));
    let (people, more) = senders(source, CONTENTS_PEOPLE);
    if !people.is_empty() {
        out.push_str(&format!(
            "<div class=\"picacho-meta\">{}</div>",
            escape_html(&people_line(&people, more), false)
        ));
    }
    out.push_str("<ol>");
    for (i, item) in listed(source).enumerate() {
        out.push_str(&format!(
            "<li><a href=\"#picacho-m{}\">{}</a> · {} · {}</li>",
            i + 1,
            escape_html(item.subject(), false),
            escape_html(item.from.trim(), false),
            escape_html(item.date.trim(), false)
        ));
    }
    out.push_str("</ol></nav>\n");
    out
}

/// A message's headers for the saved page, as `options` lay them out;
/// `sequence` says where it stands among several.
fn headers_html(item: &PrintItem, options: &PrintOptions, sequence: Option<String>) -> String {
    let rows = item.header_rows(&options.fields);
    let subject = escape_html(item.subject(), false);
    let seq = sequence
        .map(|s| {
            format!(
                "<div class=\"picacho-seq\">{}</div>",
                escape_html(&s, false)
            )
        })
        .unwrap_or_default();
    let note = if item.incomplete {
        format!(
            "<div class=\"picacho-note\">{}</div>",
            escape_html(t!("print-only-the-preview"), false)
        )
    } else {
        String::new()
    };
    match options.header {
        HeaderStyle::None if note.is_empty() => String::new(),
        HeaderStyle::None => format!("<header class=\"picacho-headers\">{note}</header>\n"),
        HeaderStyle::Full => {
            let mut out = format!("<header class=\"picacho-headers\">{seq}<h1>{subject}</h1>");
            for (label, value) in rows {
                out.push_str(&format!(
                    "<div class=\"picacho-row\"><span class=\"picacho-k\">{}:</span> {}</div>",
                    escape_html(label, false),
                    escape_html(&value, false)
                ));
            }
            out.push_str(&note);
            out.push_str("</header>\n");
            out
        }
        HeaderStyle::Compact => {
            let line: Vec<String> = rows.iter().map(|(_, v)| escape_html(v, false)).collect();
            format!(
                "<header class=\"picacho-headers\">{seq}<h1>{subject}</h1><div class=\"picacho-compact\">{}</div>{note}</header>\n",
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
                html: html.map(String::from).into(),
                body: body.map(String::from).into(),
                ..Mail::default()
            },
            from: "Ana <ana@example.org>".into(),
            date: "Nov 24, 2026".into(),
            remote,
            trackers: crate::manage::spy_pixels::built_in(),
            incomplete: false,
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
        let mut o = PrintOptions {
            contents: false,
            ..PrintOptions::default()
        };
        o.fields.to = false;
        let text = messages_text(&[a.clone(), b.clone()], &o);
        assert!(text.starts_with(&format!(
            "[{}]\nQuarterly <report>\nFrom: Ana <ana@example.org>\nDate: Nov 24, 2026\n\nHello\nthere\n",
            t!("print-message-of", number = 1, count = 2)
        )));
        // One message alone: no number.
        assert!(messages_text(std::slice::from_ref(&a), &o).starts_with("Quarterly <report>\n"));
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

    fn sent(subject: &str, from: &str, date: i64, body: &str) -> PrintItem {
        PrintItem {
            mail: Mail {
                subject: subject.into(),
                from: from.into(),
                to: "team@example.org".into(),
                message_id: format!("<{date}@example.org>"),
                body: body.into(),
                date,
                ..Mail::default()
            },
            from: from.into(),
            date: format!("Nov {date}, 2026"),
            remote: false,
            trackers: crate::manage::spy_pixels::built_in(),
            incomplete: false,
        }
    }

    fn thread() -> Vec<PrintItem> {
        vec![
            sent("Budget 2027", "ana@example.org", 2, "First."),
            sent("RE: Budget 2027", "bo@example.org", 3, "Second."),
            sent("Re: Re: Budget 2027", "ana@example.org", 4, "Third."),
        ]
    }

    #[test]
    fn a_conversation_is_titled_by_its_subject_and_mixed_mail_by_count() {
        let items = thread();
        assert_eq!(
            title_of(&items),
            t!(
                "print-conversation-title",
                subject = "Budget 2027",
                count = 3
            )
        );
        assert!(title_of(&items).contains("Budget 2027"));
        let mut mixed = thread();
        mixed.push(sent("Lunch?", "cy@example.org", 5, "Hungry."));
        assert_eq!(title_of(&mixed), t!("print-messages-title", count = 4));
        assert_eq!(title_of(&items[..1].to_vec()), "Budget 2027");
        assert!(file_name_of(&items, "pdf").ends_with(".pdf"));
        assert!(!file_name_of(&items, "pdf").contains('/'));
    }

    #[test]
    fn bare_subjects_keep_their_case_and_lose_reply_prefixes() {
        assert_eq!(bare_subject("Re: Fwd: RE: Plans"), "Plans");
        assert_eq!(bare_subject("AW: WG: Angebot"), "Angebot");
        assert_eq!(bare_subject("Re[2]: Plans"), "Plans");
        assert_eq!(bare_subject("Re (3): Plans"), "Plans");
        assert_eq!(bare_subject("Réf: Dossier"), "Dossier");
        assert_eq!(bare_subject("Regarding: plans"), "Regarding: plans");
        // Nothing but a prefix: the subject stays.
        assert_eq!(bare_subject("Re:"), "Re:");
        assert_eq!(bare_subject("  日本語 "), "日本語");
    }

    #[test]
    fn contents_name_the_span_people_and_each_message() {
        let items = thread();
        let (people, more) = senders(&items, 10);
        assert_eq!(people, ["ana@example.org", "bo@example.org"]);
        assert_eq!(more, 0);
        let (people, more) = senders(&items, 1);
        assert_eq!((people.len(), more), (1, 1));
        assert_eq!(date_span(&items), Some(("Nov 2, 2026", "Nov 4, 2026")));
        assert!(summary_line(&items).contains("Nov 2, 2026"));
        assert_eq!(sequence(0, 1), None);
        assert_eq!(
            sequence(1, 3),
            Some(t!("print-message-of", number = 2, count = 3))
        );

        let o = PrintOptions::default();
        assert!(o.contents);
        let text = messages_text(&items, &o);
        // The contents list each message once, then each message follows.
        assert!(text.starts_with(&title_of(&items)));
        assert!(text.contains("   1. Nov 2, 2026 · ana@example.org · Budget 2027"));
        assert!(text.contains("   3. Nov 4, 2026"));
        assert!(text.contains(&format!(
            "[{}]",
            t!("print-message-of", number = 3, count = 3)
        )));
        assert!(text.contains("Third."));
        let html = messages_html(&items, &o);
        assert!(html.contains("<nav class=\"picacho-contents\">"));
        for n in 1..=3 {
            assert!(html.contains(&format!("href=\"#picacho-m{n}\"")));
            assert!(html.contains(&format!("id=\"picacho-m{n}\"")));
        }
        // Without contents, or for one message, none.
        let off = PrintOptions {
            contents: false,
            ..o
        };
        assert!(!messages_html(&items, &off).contains("picacho-contents\">"));
        assert!(!messages_html(&items[..1], &o).contains("<nav"));
    }

    #[test]
    fn records_name_their_message_ids_and_say_what_is_incomplete() {
        let mut items = thread();
        items[1].incomplete = true;
        let mut o = PrintOptions::default();
        assert!(!o.fields.message_id);
        assert!(!messages_text(&items, &o).contains("<3@example.org>"));
        o.fields.message_id = true;
        let text = messages_text(&items, &o);
        assert!(text.contains(&format!("{}: <3@example.org>", t!("print-message-id"))));
        assert_eq!(text.matches(t!("print-only-the-preview")).count(), 1);
        let html = messages_html(&items, &o);
        assert!(html.contains("&lt;3@example.org&gt;"));
        assert!(html.contains("picacho-note"));
        // Even without headers, an incomplete message says so.
        o.header = HeaderStyle::None;
        assert!(messages_html(&items, &o).contains("picacho-note"));
        assert!(messages_text(&items, &o).contains(t!("print-only-the-preview")));
    }

    #[test]
    fn options_kept_before_these_choices_read_with_their_defaults() {
        let old = r#"{"paper":"a4","landscape":false,"margins":"normal","scale":100,
            "header":"full","fields":{"from":true,"to":true,"cc":true,"date":true,
            "attachments":true},"page_numbers":true,"footer_title":false,"new_page_each":false}"#;
        let o = PrintOptions::parse(Some(old));
        assert_eq!(o.paper, Paper::A4);
        assert!(o.contents && !o.archival && !o.fields.message_id);
        let chosen = PrintOptions {
            contents: false,
            archival: true,
            ..o
        };
        assert_eq!(PrintOptions::parse(Some(&chosen.to_json())), chosen);
    }

    /// Writers read each message whole once, in order, as they write it.
    #[test]
    fn writers_read_each_message_whole_once_in_order() {
        struct Watched {
            items: Vec<PrintItem>,
            read: std::sync::Mutex<Vec<usize>>,
        }
        impl PrintSource for Watched {
            fn len(&self) -> usize {
                self.items.len()
            }
            fn listed(&self, i: usize) -> Option<&PrintItem> {
                self.items.get(i)
            }
            fn whole(&self, i: usize) -> Option<PrintItem> {
                self.read.lock().unwrap().push(i);
                self.items.get(i).cloned()
            }
        }
        let watched = Watched {
            items: thread(),
            read: Default::default(),
        };
        let mut out = Vec::new();
        write_messages_html(&watched, &PrintOptions::default(), &mut out).unwrap();
        assert_eq!(*watched.read.lock().unwrap(), [0, 1, 2]);
        watched.read.lock().unwrap().clear();
        write_messages_text(&watched, &PrintOptions::default(), &mut out).unwrap();
        assert_eq!(*watched.read.lock().unwrap(), [0, 1, 2]);
    }
}
