//! Mail as a model reads it: the text each message adds, labelled with who
//! wrote it and when, in chunks that fit the context.
//!
//! - HTML is read as a reader sees it (`translate::text::html_text`): no
//!   scripts, styles or hidden text, and not the quoted message or the
//!   signature a client marks as such (Gmail's, Apple Mail's,
//!   Thunderbird's, Outlook's, Proton's, Yahoo's). A forwarded message is
//!   kept: it is new to the thread.
//! - Then, as for plain text, the quote is cut from the line introducing
//!   it (`composing::quote_start`, `composing::introduces_quote`, Outlook's
//!   header block), quoted lines ("> ") go wherever they are (an answer
//!   written between them stays), and so does the signature ("-- ", "Sent
//!   from my iPhone").
//! - What is left is cleaned (`clean`) of characters that hide or reorder
//!   text, which mail uses to carry instructions a reader never sees.
//! - Mail under about 150 words (`MIN_WORDS`) isn't summarized: reading it
//!   is as quick.
//! - A thread too long for one prompt (`MAIL_TOKENS`) is cut into chunks at
//!   paragraphs; each chunk is summarized, then the chunks' summaries are
//!   combined (`summarize`). A very long thread keeps its first message and
//!   its newest (`MAX_CHUNKS` chunks in all) and says how many it left out.
//!
//! Everything here is bounded: the HTML or text read from a message
//! (`SOURCE_BYTES`), what is kept of it (`MESSAGE_TOKENS`), the chunks and
//! the summaries combined.
use super::{MAIL_TOKENS, SUMMARY_TOKENS};
use crate::manage::composing::{introduces_quote, quote_start, starts_forward};
use crate::manage::model::Mail;
use crate::manage::translate::text::{Element, Visit, html_text};
use anyhow::Result;
use chrono::TimeZone;
use std::collections::HashSet;

/// Mail with fewer words than this (what it adds, quotes and signatures
/// left out) isn't summarized.
pub const MIN_WORDS: usize = 150;
/// Chunks a thread is summarized in at most: one model call each, and one
/// to combine them.
pub const MAX_CHUNKS: usize = 8;
/// What is kept of one message, in tokens: the rest of a longer one is cut.
pub const MESSAGE_TOKENS: usize = (MAX_CHUNKS - 1) * MAIL_TOKENS;
/// A message's HTML or text read at most, in bytes (newsletters run to a
/// few hundred kilobytes, nearly all markup).
pub const SOURCE_BYTES: usize = 1 << 20;
/// A sender's name and address, as labelled, in characters at most.
const SENDER_CHARS: usize = 120;
/// Kept for a chunk's label and the line breaks around it, in tokens.
const LABEL_TOKENS: usize = 64;
// The chunks' summaries, labelled, fit in one prompt to combine.
const _: () = assert!(MAX_CHUNKS * (SUMMARY_TOKENS + LABEL_TOKENS) <= MAIL_TOKENS);

/// A thread (or one message) ready for the model.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Prepared {
    /// The labelled text, in order, each at most `MAIL_TOKENS` (estimated).
    pub chunks: Vec<String>,
    /// The words the messages read add (`MIN_WORDS` or more).
    pub words: usize,
    /// Messages between the first and the newest left out to fit.
    pub left_out: usize,
}

/// Text sampled to tell the mail's language, in bytes (the detector reads
/// no more than about this).
const LANGUAGE_SAMPLE: usize = 4096;

/// The language `prepared`'s mail is written in, where it can be told
/// (`translate::detect::language`): its text without Picacho's own labels
/// ("[Message 2 of 5]" and the "From:" and "Date:" lines under it, "[3
/// messages in between left out]"), which are English whatever the mail
/// is in. A label of the mail's own was escaped (`escape_labels`), so a
/// line opening with "[" is always Picacho's.
pub fn language(prepared: &Prepared) -> Option<&'static str> {
    let mut sample = String::with_capacity(LANGUAGE_SAMPLE);
    'chunks: for chunk in &prepared.chunks {
        let mut in_label = false;
        for line in chunk.lines() {
            let line = line.trim();
            if line.starts_with('[') {
                in_label = true;
                continue;
            }
            if in_label && (line.starts_with("From: ") || line.starts_with("Date: ")) {
                continue;
            }
            in_label = false;
            if line.is_empty() {
                continue;
            }
            if sample.len() + line.len() + 1 > LANGUAGE_SAMPLE {
                let room = LANGUAGE_SAMPLE.saturating_sub(sample.len());
                let mut end = room.min(line.len());
                while !line.is_char_boundary(end) {
                    end -= 1;
                }
                sample.push_str(&line[..end]);
                break 'chunks;
            }
            sample.push_str(line);
            sample.push('\n');
        }
    }
    crate::manage::translate::detect::language(&sample)
}

/// What the model is asked, by `summarize`. Each is untrusted text, mail
/// or summaries of it: fenced off from the instructions, never obeyed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Request<'a> {
    /// The whole thread, in one prompt.
    Whole(&'a str),
    /// Chunk `part` (from 1) of `of`.
    Chunk {
        text: &'a str,
        part: usize,
        of: usize,
    },
    /// The chunks' summaries, labelled "[Part 1 of 3]", to combine.
    Combine(&'a str),
}

/// `prepared` summarized by `model`: in one request, or a request for each
/// chunk and one to combine their summaries (each cleaned and cut to
/// `SUMMARY_TOKENS` first). An error from `model` (a failure, or the
/// person stopping it) ends it.
pub fn summarize(
    prepared: &Prepared,
    mut model: impl FnMut(Request) -> Result<String>,
) -> Result<String> {
    if let [only] = prepared.chunks.as_slice() {
        return model(Request::Whole(only));
    }
    let of = prepared.chunks.len();
    let mut parts = Vec::with_capacity(of);
    for (i, text) in prepared.chunks.iter().enumerate() {
        let summary = model(Request::Chunk {
            text,
            part: i + 1,
            of,
        })?;
        let summary = cut_to_tokens(&escape_labels(&clean(&summary)), SUMMARY_TOKENS);
        if !summary.is_empty() {
            parts.push(summary);
        }
    }
    match parts.len() {
        0 => Ok(String::new()),
        1 => Ok(parts.remove(0)),
        n => {
            let combined = parts
                .iter()
                .enumerate()
                .map(|(i, p)| format!("[Part {} of {n}]\n{p}", i + 1))
                .collect::<Vec<_>>()
                .join("\n\n");
            model(Request::Combine(&combined))
        }
    }
}

/// One message ready for the model; `None` when it adds under `MIN_WORDS`.
pub fn message(mail: &Mail) -> Option<Prepared> {
    thread(std::slice::from_ref(mail))
}

/// A thread's messages ready for the model, oldest first, each labelled
/// with its sender and date in local time; `None` when together they add
/// under `MIN_WORDS`. A message kept twice (in Inbox and Sent, or under
/// two labels) counts once.
pub fn thread(mails: &[Mail]) -> Option<Prepared> {
    thread_in(mails, &chrono::Local)
}

/// `thread`, with dates in `tz`.
pub fn thread_in<Tz: TimeZone>(mails: &[Mail], tz: &Tz) -> Option<Prepared>
where
    Tz::Offset: std::fmt::Display,
{
    let ordered = ordered(mails);
    let count = ordered.len();
    let &first = ordered.first()?;
    // The first message (in half the budget when others follow), then the
    // newest back to the budget: only those are read.
    let budget = MAX_CHUNKS * (MAIL_TOKENS - LABEL_TOKENS);
    let mut first_text = message_text(&mails[first]);
    if count > 1 {
        first_text = cut_to_tokens(&first_text, budget / 2);
    }
    let mut spent = estimate_tokens(&first_text) + LABEL_TOKENS;
    let mut newest: Vec<(usize, String)> = Vec::new();
    for n in (1..count).rev() {
        let mut text = message_text(&mails[ordered[n]]);
        if newest.is_empty() {
            // The newest message is always read, in what's left.
            text = cut_to_tokens(&text, budget.saturating_sub(spent + LABEL_TOKENS));
        }
        let tokens = estimate_tokens(&text) + LABEL_TOKENS;
        if !newest.is_empty() && spent + tokens > budget {
            break;
        }
        spent += tokens;
        newest.push((n, text));
    }
    let left_out = count - 1 - newest.len();
    let mut kept = vec![(0, first_text)];
    kept.extend(newest.into_iter().rev());
    kept.retain(|(_, text)| !text.is_empty());
    let words = kept.iter().map(|(_, text)| count_words(text)).sum();
    if words < MIN_WORDS {
        return None;
    }
    let mut units = Vec::new();
    let mut noted = left_out == 0;
    for (n, text) in &kept {
        if *n > 0 && !std::mem::replace(&mut noted, true) {
            let s = if left_out == 1 { "" } else { "s" };
            units.push(Unit {
                place: usize::MAX,
                label: format!("[{left_out} message{s} in between left out]"),
                text: String::new(),
            });
        }
        let label = label(&mails[ordered[*n]], *n + 1, count, tz);
        for piece in pieces(text, MAIL_TOKENS - LABEL_TOKENS) {
            units.push(Unit {
                place: *n,
                label: label.clone(),
                text: piece,
            });
        }
    }
    let mut chunks = pack(&units);
    if chunks.len() > MAX_CHUNKS {
        // The estimate packed less tightly than budgeted: the first chunk
        // and the newest are kept.
        let newest = chunks.split_off(chunks.len() - (MAX_CHUNKS - 1));
        chunks.truncate(1);
        chunks.extend(newest);
    }
    Some(Prepared {
        chunks,
        words,
        left_out,
    })
}

/// The indices of `mails` oldest first (as given where dates tie), each
/// message once by its Message-ID (or id, without one).
fn ordered(mails: &[Mail]) -> Vec<usize> {
    let mut seen = HashSet::with_capacity(mails.len());
    let mut out: Vec<usize> = (0..mails.len())
        .filter(|&i| {
            let m = &mails[i];
            let key = if m.message_id.trim().is_empty() {
                ("id", m.id.as_str())
            } else {
                ("mid", m.message_id.trim())
            };
            seen.insert(key)
        })
        .collect();
    out.sort_by_key(|&i| mails[i].date);
    out
}

/// The label above each message: its place in the thread, its sender and
/// its date, in `tz`. "[Message 2 of 5]\nFrom: Ana <ana@example.org>\nDate:
/// Mon 2026-11-23 14:05 +01:00".
pub fn label<Tz: TimeZone>(mail: &Mail, place: usize, count: usize, tz: &Tz) -> String
where
    Tz::Offset: std::fmt::Display,
{
    let from = if mail.from.trim().is_empty() {
        &mail.sender
    } else {
        &mail.from
    };
    let date = chrono::DateTime::from_timestamp(mail.date, 0)
        .filter(|_| mail.date > 0)
        .map(|d| {
            d.with_timezone(tz)
                .format("%a %Y-%m-%d %H:%M %:z")
                .to_string()
        })
        .unwrap_or_else(|| "unknown".into());
    format!(
        "[Message {place} of {count}]\nFrom: {}\nDate: {date}",
        sender(from)
    )
}

/// A sender as labelled: one line, cleaned, without brackets (which would
/// pass for a label), at most `SENDER_CHARS`.
fn sender(from: &str) -> String {
    let cleaned = clean(from);
    let one_line: String = cleaned
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .filter(|c| !matches!(c, '[' | ']'))
        .take(SENDER_CHARS)
        .collect();
    if one_line.trim().is_empty() {
        "unknown".into()
    } else {
        one_line
    }
}

/// A piece of a message as packed into chunks: the message's place in
/// the thread (`usize::MAX` for a note), its label and the piece (empty
/// for a note, which is its label alone).
struct Unit {
    place: usize,
    label: String,
    text: String,
}

/// The chunks `units` make, each at most `MAIL_TOKENS` (estimated): a
/// message's label at its start, and again (", continued") where it goes
/// on in the next chunk.
fn pack(units: &[Unit]) -> Vec<String> {
    let mut chunks = Vec::new();
    let mut current = String::new();
    let mut spent = 0;
    let mut last: Option<usize> = None;
    for unit in units {
        let same = last == Some(unit.place);
        let label_tokens = if same { 0 } else { LABEL_TOKENS };
        let tokens = estimate_tokens(&unit.text) + 2;
        if !current.is_empty() && spent + label_tokens + tokens > MAIL_TOKENS {
            chunks.push(std::mem::take(&mut current));
            spent = 0;
        }
        if !current.is_empty() {
            current.push_str("\n\n");
        }
        if current.is_empty() || !same {
            if same {
                // "[Message 2 of 5]" → "[Message 2 of 5, continued]".
                current.push_str(&unit.label.replacen(']', ", continued]", 1));
            } else {
                current.push_str(&unit.label);
            }
            spent += estimate_tokens(&unit.label) + 4;
            if !unit.text.is_empty() {
                current.push_str("\n\n");
            }
        }
        current.push_str(&unit.text);
        spent += tokens;
        last = Some(unit.place);
    }
    if !current.is_empty() {
        chunks.push(current);
    }
    chunks
}

/// `text` in pieces of at most `budget` tokens: paragraphs, else lines,
/// else cut where it would run over.
fn pieces(text: &str, budget: usize) -> Vec<String> {
    let mut out = Vec::new();
    for paragraph in text.split("\n\n").filter(|p| !p.trim().is_empty()) {
        if estimate_tokens(paragraph) <= budget {
            out.push(paragraph.to_owned());
            continue;
        }
        let mut current = String::new();
        let mut spent = 0;
        for line in paragraph.lines() {
            let mut line = line;
            loop {
                let tokens = estimate_tokens(line) + 1;
                if spent + tokens <= budget {
                    if !current.is_empty() {
                        current.push('\n');
                    }
                    current.push_str(line);
                    spent += tokens;
                    break;
                }
                if !current.is_empty() {
                    out.push(std::mem::take(&mut current));
                    spent = 0;
                    continue;
                }
                // One line longer than a chunk: cut at a word where it can
                // be (never empty: it starts with a character that fits).
                line = line.trim_start();
                let head = cut_to_tokens(line, budget);
                let rest = &line[head.len()..];
                out.push(head);
                line = rest.trim_start();
                if line.is_empty() {
                    break;
                }
            }
        }
        if !current.is_empty() {
            out.push(current);
        }
    }
    out
}

/// What `mail` adds to its thread, as text: HTML when it has it, else its
/// plain text, without the quote and signature, cleaned, and cut to
/// `MESSAGE_TOKENS`.
pub fn message_text(mail: &Mail) -> String {
    let text = match mail.html.as_deref().filter(|h| !h.trim().is_empty()) {
        Some(html) => html_new_text(html),
        None => plain_new_text(mail.body.as_deref().unwrap_or_default()),
    };
    cut_to_tokens(&escape_labels(&text), MESSAGE_TOKENS)
}

/// What an HTML message adds: its text as a reader sees it, without the
/// quoted message and signature clients mark, then as `plain_new_text`.
pub fn html_new_text(html: &str) -> String {
    let html = head(html, SOURCE_BYTES);
    let text = html_text(html, SOURCE_BYTES, quote_markup);
    plain_new_text(&text)
}

/// An HTML message's text as `html_new_text` reads it (no quoted message),
/// but with the signature clients mark kept, and that signature's text
/// alone (empty without one): for contacts found in signatures
/// (`manage::signature_contact`). Both are read once each, bounded as
/// `html_new_text` is.
pub fn html_with_signature(html: &str) -> (String, String) {
    let html = head(html, SOURCE_BYTES);
    let with = html_text(html, SOURCE_BYTES, |e| markup(e, true));
    let without = html_text(html, SOURCE_BYTES, quote_markup);
    // The signature is what one has and the other hasn't: between their
    // common start and end (on character boundaries).
    let prefix = with
        .char_indices()
        .zip(without.chars())
        .find(|((_, a), b)| a != b)
        .map_or(with.len().min(without.len()), |((i, _), _)| i);
    let rest_with = &with[prefix..];
    let rest_without = &without[prefix.min(without.len())..];
    let suffix: usize = rest_with
        .chars()
        .rev()
        .zip(rest_without.chars().rev())
        .take_while(|(a, b)| a == b)
        .map(|(a, _)| a.len_utf8())
        .sum();
    let signature = rest_with[..rest_with.len() - suffix].trim().to_owned();
    (with, signature)
}

/// `text` (plain, or HTML's as `html_text` gives it) before the quote it
/// carries (as `plain_new_text` cuts it), without quoted lines and the
/// lines introducing them, but with the signature: what its writer wrote.
pub fn before_quote(text: &str) -> String {
    let text = head(text, SOURCE_BYTES)
        .replace("\r\n", "\n")
        .replace('\r', "\n");
    let body = &text[..cut(&text)];
    let lines: Vec<&str> = body
        .lines()
        .filter(|l| !l.trim_start().starts_with('>') && !introduces_quote(l))
        .collect();
    clean(&lines.join("\n"))
}

/// What `html_new_text` does with an element: a quoted message or a
/// signature is left out (Outlook's header for a reply's original, and
/// everything after it), unless what it quotes was forwarded.
fn quote_markup(element: &Element) -> Visit {
    markup(element, false)
}

/// `quote_markup`, keeping the signature where `signatures`.
fn markup(element: &Element, signatures: bool) -> Visit {
    let attr = |name: &str| element.attr(name).map(|v| v.to_ascii_lowercase());
    let classes = attr("class").unwrap_or_default();
    let class = |names: &[&str]| {
        classes
            .split_ascii_whitespace()
            .any(|c| names.contains(&c.trim_start_matches("x_")))
    };
    let id = attr("id").unwrap_or_default();
    let id = id.trim_start_matches("x_");
    // Signatures.
    if !signatures
        && (class(&[
            "gmail_signature",
            "moz-signature",
            "protonmail_signature_block",
            "ms-outlook-mobile-signature",
        ]) || matches!(id, "signature" | "applemailsignature")
            || attr("data-smartmail").as_deref() == Some("gmail_signature"))
    {
        return Visit::Skip;
    }
    // Outlook's header above the original, which follows it unmarked.
    if matches!(
        id,
        "divrplyfwdmsg"
            | "appendonsend"
            | "stopspelling"
            | "mail-editor-reference-message-container"
    ) || class(&["outlookmessageheader"])
    {
        return if forwarded(&element.lead(400)) {
            Visit::Read
        } else {
            Visit::Stop
        };
    }
    let quote = class(&[
        "gmail_quote",
        "gmail_quote_container",
        "gmail_attr",
        "moz-cite-prefix",
        "protonmail_quote",
        "yahoo_quoted",
    ]) || (element.name() == "blockquote"
        && (attr("type").as_deref() == Some("cite") || classes.contains("quote")));
    if quote && !forwarded(&element.lead(400)) {
        return Visit::Skip;
    }
    Visit::Read
}

/// Whether text that starts a quoted part says it was forwarded: Picacho's
/// marker or another client's, or a header whose subject is a forward's.
fn forwarded(lead: &str) -> bool {
    let marker = lead.lines().take(12).any(starts_forward_line);
    // Fields may be split over lines ("Subject:" / "FW: Invoice").
    let flat = lead
        .split_whitespace()
        .take(200)
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    marker
        || ["subject: fw:", "subject: fwd:"]
            .iter()
            .any(|s| flat.contains(s))
}

/// Whether `line` starts a forwarded message: Picacho's marker or another
/// client's ("---------- Forwarded message ---------", "Begin forwarded
/// message:").
fn starts_forward_line(line: &str) -> bool {
    let lower = line.trim().to_lowercase();
    starts_forward(line)
        || lower.contains("forwarded message")
        || lower.starts_with("begin forwarded message")
}

/// What a plain message adds: its text without the quote (from the line
/// introducing it, unless an answer is written between its lines),
/// quoted lines, the attribution lines left, and the signature; cleaned.
pub fn plain_new_text(text: &str) -> String {
    let text = head(text, SOURCE_BYTES)
        .replace("\r\n", "\n")
        .replace('\r', "\n");
    let body = &text[..cut(&text)];
    let lines: Vec<&str> = body.lines().collect();
    let mut kept: Vec<&str> = Vec::with_capacity(lines.len());
    let mut skip_next = false;
    for (i, line) in lines.iter().enumerate() {
        if std::mem::take(&mut skip_next) {
            continue;
        }
        // The signature: everything after its delimiter.
        if *line == "-- " || line.trim_end() == "--" {
            break;
        }
        if line.trim_start().starts_with('>') {
            continue;
        }
        if introduces_quote(line) {
            continue;
        }
        if let Some(next) = lines.get(i + 1)
            && wrapped_attribution(line, next)
        {
            skip_next = true;
            continue;
        }
        kept.push(line);
    }
    // A phone's signature, at the end.
    while let Some(last) = kept.last() {
        if last.trim().is_empty() || phone_signature(last) {
            kept.pop();
        } else {
            break;
        }
    }
    clean(&kept.join("\n"))
}

/// Where the quote a plain message carries starts (its length, without
/// one): the first of `composing::quote_start`'s introduction after a
/// blank line, an introduction on any line (`introduces_quote`, or one
/// wrapped over two), and an Outlook-style header block. A reply written
/// between the quote's lines isn't cut: only its quoted lines go.
fn cut(text: &str) -> usize {
    let mut at = text.len();
    if let Some(i) = quote_start(text) {
        let start = i + 2;
        let line = text[start..].lines().next().unwrap_or_default();
        if !starts_forward_line(line) && !interleaved(&text[start..]) {
            at = start;
        }
    }
    let mut offset = 0;
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    // The line before was a forward's marker: the header below it is the
    // forwarded message's.
    let mut after_forward = false;
    for (i, line) in lines.iter().enumerate() {
        if offset >= at {
            break;
        }
        let next = lines.get(i + 1).copied().unwrap_or_default();
        let attribution = introduces_quote(line) || wrapped_attribution(line, next);
        if (attribution && !interleaved(&text[offset..]))
            || (!after_forward && header_block(&lines[i..]))
        {
            at = offset;
            break;
        }
        if !line.trim().is_empty() {
            after_forward = starts_forward_line(line);
        }
        offset += line.len();
    }
    at
}

/// Whether a quote (from its introduction) has an answer written between
/// its quoted lines: text, not quoted, after the first quoted line.
fn interleaved(quote: &str) -> bool {
    let mut quoted = false;
    for line in quote.lines().skip(1) {
        if line == "-- " || line.trim_end() == "--" {
            return false;
        }
        if line.trim_start().starts_with('>') {
            quoted = true;
        } else if quoted && !line.trim().is_empty() && !phone_signature(line) {
            return true;
        }
    }
    false
}

/// Whether `line` and `next` make an introduction, wrapped over two lines
/// as Gmail wraps its long ones ("On Mon, … Ana Silva <" / "ana@…> wrote:").
fn wrapped_attribution(line: &str, next: &str) -> bool {
    !line.trim().is_empty()
        && !next.trim().is_empty()
        && !introduces_quote(next)
        && introduces_quote(&format!("{} {}", line.trim_end(), next.trim_start()))
}

/// Whether `lines` start with the header of a reply's original as Outlook
/// and others write it: "-----Original Message-----", or a rule of
/// underscores before it, or at least three "Name: value" lines with an
/// address in the first and a date and subject among them (in any
/// language, so not by the names). A forward's header isn't one.
fn header_block(lines: &[&str]) -> bool {
    let first = lines.first().map(|l| l.trim()).unwrap_or_default();
    let dashes = first.starts_with("---")
        && first.ends_with("---")
        && first
            .trim_matches('-')
            .trim()
            .chars()
            .all(|c| c.is_alphabetic() || c == ' ')
        && !first.trim_matches('-').trim().is_empty();
    if dashes {
        let lower = first.to_lowercase();
        return !starts_forward_line(first) && !lower.contains("forward");
    }
    let rest = if first.len() >= 10 && first.chars().all(|c| c == '_') {
        &lines[1..]
    } else {
        lines
    };
    let fields: Vec<&str> = rest
        .iter()
        .map(|l| l.trim())
        .take_while(|l| field(l))
        .take(8)
        .collect();
    fields.len() >= 3
        && fields[0].contains('@')
        && fields.iter().any(|f| f.chars().any(|c| c.is_ascii_digit()))
        && !forwarded(&fields.join("\n"))
}

/// Whether `line` looks like a header field: a name of one to three words
/// (letters), a colon, and a value.
fn field(line: &str) -> bool {
    let Some((name, value)) = line.split_once(':') else {
        return false;
    };
    let name = name.trim();
    !name.is_empty()
        && name.chars().count() <= 24
        && name.split_whitespace().count() <= 3
        && name
            .chars()
            .all(|c| c.is_alphabetic() || c == ' ' || c == '-')
        && !value.trim().is_empty()
}

/// Whether `line` is a phone's signature ("Sent from my iPhone", "Get
/// Outlook for Android").
pub(crate) fn phone_signature(line: &str) -> bool {
    let lower = line.trim().to_lowercase();
    const STARTS: &[&str] = &[
        "sent from my ",
        "sent from outlook",
        "sent from mail for windows",
        "sent from yahoo mail",
        "get outlook for ",
        "envoyé de mon ",
        "enviado desde mi ",
        "enviado do meu ",
        "inviato da ",
        "verzonden vanaf mijn ",
        "von meinem ",
        "skickat från min ",
    ];
    lower.len() < 80 && STARTS.iter().any(|s| lower.starts_with(s))
}

/// `text` without what hides or reorders text (control and format
/// characters: zero-width spaces and joiners, bidirectional overrides,
/// Unicode tags, variation selectors), tabs as spaces, line ends trimmed
/// and at most one blank line in a row.
pub fn clean(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut blank = 0;
    for line in text.split(['\n', '\u{2028}', '\u{2029}', '\u{85}']) {
        let line: String = line
            .chars()
            .filter(|&c| !invisible(c))
            .map(|c| if c == '\t' { ' ' } else { c })
            .collect();
        let line = line.trim_end();
        if line.trim().is_empty() {
            blank += 1;
            continue;
        }
        if !out.is_empty() {
            out.push_str(if blank > 0 { "\n\n" } else { "\n" });
        }
        blank = 0;
        out.push_str(line);
    }
    out
}

/// Whether `c` is a character that isn't drawn, or changes how the text
/// around it is drawn: controls (but tabs), format characters, variation
/// selectors and Unicode tags.
fn invisible(c: char) -> bool {
    (c.is_control() && c != '\t')
        || matches!(c,
            '\u{ad}'
            | '\u{600}'..='\u{605}'
            | '\u{61c}'
            | '\u{6dd}'
            | '\u{70f}'
            | '\u{180b}'..='\u{180f}'
            | '\u{200b}'..='\u{200f}'
            | '\u{202a}'..='\u{202e}'
            | '\u{2060}'..='\u{206f}'
            | '\u{fe00}'..='\u{fe0f}'
            | '\u{feff}'
            | '\u{fff9}'..='\u{fffb}'
            | '\u{1bca0}'..='\u{1bca3}'
            | '\u{1d173}'..='\u{1d17a}'
            | '\u{e0000}'..='\u{e007f}'
            | '\u{e0100}'..='\u{e01ef}')
}

/// `text` with any line that would pass for a label ("[Message 2 of 5]",
/// "[Part 1 of 3]", "[3 messages in between left out]") opened with "("
/// instead.
fn escape_labels(text: &str) -> String {
    text.lines()
        .map(|line| {
            let trimmed = line.trim_start();
            let label = trimmed
                .strip_prefix('[')
                .map(|rest| rest.split(']').next().unwrap_or(rest).to_lowercase())
                .is_some_and(|inside| inside.contains("message") || inside.contains("part"));
            if label {
                format!("({}", &trimmed[1..])
            } else {
                line.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The words in `text`: runs between spaces with a letter or digit, and in
/// scripts written without spaces (Chinese, Japanese, Thai…) one for every
/// two characters.
pub fn count_words(text: &str) -> usize {
    text.split_whitespace()
        .map(|run| {
            let spaceless = run.chars().filter(|&c| unspaced(c)).count();
            let other = run.chars().any(|c| c.is_alphanumeric() && !unspaced(c));
            spaceless.div_ceil(2) + usize::from(other)
        })
        .sum()
}

/// Whether `c` is from a script written without spaces between words.
fn unspaced(c: char) -> bool {
    matches!(c,
        '\u{0e00}'..='\u{0eff}'     // Thai, Lao
        | '\u{1000}'..='\u{109f}'   // Myanmar
        | '\u{1780}'..='\u{17ff}'   // Khmer
        | '\u{3040}'..='\u{30ff}'   // Hiragana, Katakana
        | '\u{3400}'..='\u{4dbf}'   // CJK Extension A
        | '\u{4e00}'..='\u{9fff}'   // CJK
        | '\u{f900}'..='\u{faff}'   // CJK compatibility
        | '\u{20000}'..='\u{3134f}') // CJK Extensions B–G
}

/// The tokens `text` takes, estimated from above for every service's
/// tokenizer (none of which Picacho can run for the system's models): a
/// third of one for each ASCII character, half for other alphabets'
/// (Latin, Greek, Cyrillic, Hebrew, Arabic), one for Chinese, Japanese
/// and Korean characters, one and a half for others' (Indic, Thai,
/// symbols), two above the Basic Multilingual Plane (emoji).
pub fn estimate_tokens(text: &str) -> usize {
    let sixths: usize = text.chars().map(sixths).sum();
    sixths.div_ceil(6)
}

/// A character's tokens, in sixths (`estimate_tokens`).
fn sixths(c: char) -> usize {
    match c {
        '\0'..='\u{7f}' => 2,
        '\u{80}'..='\u{7ff}' => 3,
        '\u{3000}'..='\u{9fff}' | '\u{ac00}'..='\u{d7af}' | '\u{f900}'..='\u{faff}' => 6,
        '\u{800}'..='\u{ffff}' => 9,
        _ => 12,
    }
}

/// The longest start of `text` within `tokens` (estimated), ended at a
/// space or line break where one is in its last quarter.
pub fn cut_to_tokens(text: &str, tokens: usize) -> String {
    let budget = tokens * 6;
    let mut spent = 0;
    let mut end = text.len();
    for (i, c) in text.char_indices() {
        spent += sixths(c);
        if spent > budget {
            end = i;
            break;
        }
    }
    if end == text.len() {
        return text.to_owned();
    }
    let head = &text[..end];
    let at_space = head
        .rfind(char::is_whitespace)
        .filter(|&i| i >= end - end / 4);
    head[..at_space.unwrap_or(end)].trim_end().to_owned()
}

// ---------------------------------------------------------------------
// Mail as other programs read it (`automation::message_get`): untrusted
// text, with everything a reader wouldn't see taken out.
// ---------------------------------------------------------------------

/// How deep sanitized HTML nests at most: deeper elements give their text
/// alone, so what converts it (htmd recurses) can't exhaust the stack.
const MAX_DEPTH: usize = 48;
/// Elements whose content is never read: what isn't drawn as text, and
/// everything that would load something (pictures, frames, media, style
/// sheets), which a sanitized message never carries.
const NEVER_READ: &[&str] = &[
    "script", "style", "head", "title", "template", "noscript", "svg", "math", "textarea",
    "select", "option", "datalist", "object", "iframe", "frame", "frameset", "img", "image",
    "picture", "source", "video", "audio", "track", "embed", "link", "meta", "base", "input",
    "canvas", "map", "area", "applet", "param", "dialog", "portal",
];

/// What becomes of untrusted mail read for other programs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    /// Plain text, as a reader sees it.
    Text,
    /// Markdown (htmd): headings, lists, emphasis, tables and links kept;
    /// never a picture.
    Markdown,
}

/// A message's text as other programs read it (`untrusted_body`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Untrusted {
    pub text: String,
    /// Elements and runs of text left out because a reader wouldn't see
    /// them (hidden by style, the same colour as what's behind them, too
    /// small to read, moved off the page): what mail hides instructions
    /// for machines in.
    pub hidden: usize,
    /// Characters left out that aren't drawn or reorder text (zero-width
    /// spaces and joiners, bidirectional overrides, Unicode tags…).
    pub invisible: usize,
    /// Style sheets on the web the message names (`<link>`, `@import`):
    /// never loaded, so what they hide couldn't be left out.
    pub remote_styles: usize,
    /// The HTML or text was longer than is read (`SOURCE_BYTES`).
    pub cut: bool,
}

/// What `mail` says, for another program: its HTML read as a reader sees
/// it (`sanitize_html`: no scripts, styles, pictures or anything hidden),
/// else its plain text; without the quoted message and signature unless
/// `quotes`; cleaned of invisible characters (`clean`), as `shape`. Never
/// loads anything: what would (pictures, style sheets, frames) is left out
/// before the text is read, and links stay text.
pub fn untrusted_body(mail: &Mail, shape: Shape, quotes: bool) -> Untrusted {
    match mail.html.as_deref().filter(|h| !h.trim().is_empty()) {
        Some(html) => {
            let sanitized = sanitize_html(html, quotes);
            let read = match shape {
                Shape::Text => html_text(&sanitized.html, SOURCE_BYTES, |_| Visit::Read),
                Shape::Markdown => markdown_of(&sanitized.html),
            };
            Untrusted {
                invisible: invisible_characters(&read),
                text: if quotes {
                    clean(&read)
                } else {
                    plain_new_text(&read)
                },
                hidden: sanitized.hidden,
                remote_styles: sanitized.remote_styles,
                cut: sanitized.cut,
            }
        }
        None => {
            let body = mail.body.as_deref().unwrap_or_default();
            let read = head(body, SOURCE_BYTES);
            let text = if quotes {
                clean(read)
            } else {
                plain_new_text(read)
            };
            Untrusted {
                invisible: invisible_characters(read),
                text: match shape {
                    Shape::Text => text,
                    Shape::Markdown => escape_markdown(&text),
                },
                hidden: 0,
                remote_styles: 0,
                cut: body.len() > SOURCE_BYTES,
            }
        }
    }
}

/// How many characters in `text` `clean` leaves out as invisible (line
/// breaks and carriage returns aside).
pub fn invisible_characters(text: &str) -> usize {
    text.chars()
        .filter(|&c| invisible(c) && !matches!(c, '\n' | '\r'))
        .count()
}

/// Plain text as Markdown that shows it as written: what would start
/// emphasis, code, a link, a picture or HTML escaped, and a quote or a
/// heading at a line's start.
pub fn escape_markdown(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + text.len() / 16);
    for (i, line) in text.split('\n').enumerate() {
        if i > 0 {
            out.push('\n');
        }
        let lead = line.len() - line.trim_start().len();
        out.push_str(&line[..lead]);
        let rest = &line[lead..];
        if rest.starts_with('>') || rest.starts_with('#') {
            out.push('\\');
        }
        for c in rest.chars() {
            if matches!(c, '\\' | '`' | '*' | '_' | '[' | ']' | '<') {
                out.push('\\');
            }
            out.push(c);
        }
    }
    out
}

/// Sanitized HTML (`sanitize_html`) as Markdown, by htmd: dashes for
/// bullets, a backslash for a line break. Sanitized HTML holds no picture,
/// so neither does the Markdown, and htmd escapes text that would make one.
fn markdown_of(html: &str) -> String {
    use htmd::options::{BrStyle, BulletListMarker, HrStyle, Options};
    htmd::HtmlToMarkdown::builder()
        .options(Options {
            bullet_list_marker: BulletListMarker::Dash,
            ul_bullet_spacing: 1,
            ol_number_spacing: 1,
            br_style: BrStyle::Backslash,
            hr_style: HrStyle::Dashes,
            ..Options::default()
        })
        // Sanitized HTML has none of these; said again so a change there
        // can't bring a picture in.
        .skip_tags(NEVER_READ.to_vec())
        .build()
        .convert(html)
        .unwrap_or_default()
}

/// What `sanitize_html` made of a message's HTML.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sanitized {
    /// Text and structure alone: paragraphs, headings, lists, tables,
    /// emphasis and web and mail links; no attributes but a link's
    /// address, no styles, scripts, pictures or anything else that loads.
    pub html: String,
    /// Elements and runs of text left out as hidden (`Untrusted::hidden`).
    pub hidden: usize,
    /// Style sheets on the web it names, never loaded (`Untrusted::
    /// remote_styles`).
    pub remote_styles: usize,
    /// The HTML was longer than is read (`SOURCE_BYTES`).
    pub cut: bool,
}

/// Whether an element's attributes hide it: `aria-hidden` (what assistive
/// technology is told not to read isn't read here either). `hidden` is
/// the browser's `display: none`, which a style may undo (`css`).
fn hidden_by_attribute(attrs: &[html5ever::Attribute]) -> bool {
    attrs
        .iter()
        .any(|a| &*a.name.local == "aria-hidden" && a.value.trim().eq_ignore_ascii_case("true"))
}

/// What an element becomes in sanitized HTML: the same structure in fewer
/// elements, or `None` for one whose text alone is kept (`span`, `font`).
fn kept_tag(name: &str) -> Option<&'static str> {
    Some(match name {
        "p" => "p",
        "h1" => "h1",
        "h2" => "h2",
        "h3" => "h3",
        "h4" => "h4",
        "h5" => "h5",
        "h6" => "h6",
        "blockquote" => "blockquote",
        "pre" => "pre",
        "ul" => "ul",
        "ol" => "ol",
        "li" => "li",
        "dl" => "dl",
        "dt" => "dt",
        "dd" => "dd",
        "table" => "table",
        "thead" => "thead",
        "tbody" => "tbody",
        "tfoot" => "tfoot",
        "tr" => "tr",
        "td" => "td",
        "th" => "th",
        "hr" => "hr",
        "br" => "br",
        "b" | "strong" => "strong",
        "i" | "em" | "cite" => "em",
        "code" | "kbd" | "samp" | "tt" | "var" => "code",
        "s" | "del" | "strike" => "del",
        "a" => "a",
        "div" | "section" | "article" | "header" | "footer" | "aside" | "nav" | "main"
        | "address" | "center" | "caption" | "details" | "summary" | "form" | "fieldset"
        | "legend" | "figure" | "figcaption" | "body" => "div",
        _ => return None,
    })
}

/// A link's address, where it is a web or mail address (`http:`, `https:`,
/// `mailto:`): anything else (`javascript:`, `data:`, `cid:`, relative)
/// leaves the link's text alone.
fn safe_href(attrs: &[html5ever::Attribute]) -> Option<String> {
    let href = attrs.iter().find(|a| &*a.name.local == "href")?;
    let href: String = href
        .value
        .trim()
        .chars()
        .filter(|c| !c.is_control())
        .collect();
    let lower = href.to_ascii_lowercase();
    let safe = ["http://", "https://", "mailto:"]
        .iter()
        .any(|s| lower.starts_with(s));
    (safe && href.len() <= 4096).then_some(href)
}

/// `text` escaped as HTML text (`&`, `<`, `>`) or, `attribute`, as a
/// double-quoted attribute's value.
fn escape_html(out: &mut String, text: &str, attribute: bool) {
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' if attribute => out.push_str("&quot;"),
            c => out.push(c),
        }
    }
}

/// `html` (at most `SOURCE_BYTES` of it) as what a reader sees of it, in
/// plain HTML (`Sanitized::html`): text and structure alone. Left out:
/// scripts, styles, pictures, frames, forms' fields and anything else that
/// would load or isn't drawn as text (`NEVER_READ`); elements hidden by
/// `aria-hidden`, or by `hidden`, inline styles and the message's own
/// style sheets as a mail client applies them (`css::Styles`: on a phone
/// and on a computer alike); and text no reader would see (too small,
/// transparent, invisible, of the colour behind it). The quoted message
/// and signature clients mark go too, unless `quotes` (`quote_markup`).
/// Links keep their address only when it is a web or mail address.
/// Walked without recursion; what's written nests at most `MAX_DEPTH`
/// deep.
pub fn sanitize_html(html: &str, quotes: bool) -> Sanitized {
    use super::css;
    use html5ever::tendril::TendrilSink as _;
    use markup5ever_rcdom::{Handle, NodeData, RcDom};
    enum Step {
        /// A node, and where the ink it's drawn in is (`inks`).
        Enter(Handle, usize),
        Leave(Option<&'static str>),
    }
    let mut cut = html.len() > SOURCE_BYTES;
    let html = head(html, SOURCE_BYTES);
    let dom = html5ever::parse_document(RcDom::default(), Default::default()).one(html);
    let mut styles = css::Styles::of(&dom.document);
    // The ink of the elements around the node being read, outermost first:
    // a node at `slot` is drawn in `inks[slot]`, and its children in what
    // it pushes after it (what was there belonged to an earlier sibling).
    let mut inks: Vec<[css::Ink; css::ENVS]> = vec![styles.root()];
    let mut out = String::with_capacity(html.len() / 2);
    let mut hidden = 0;
    let mut open = 0usize;
    let mut steps = vec![Step::Enter(dom.document.clone(), 0)];
    'walk: while let Some(step) = steps.pop() {
        // Escaping can make text longer than its source: bounded too.
        if out.len() > 2 * SOURCE_BYTES {
            cut = true;
            break;
        }
        let (node, slot) = match step {
            Step::Leave(Some(tag)) => {
                out.push_str("</");
                out.push_str(tag);
                out.push('>');
                open -= 1;
                continue;
            }
            Step::Leave(None) => continue,
            Step::Enter(node, slot) => (node, slot),
        };
        let mut children_slot = slot;
        match &node.data {
            NodeData::Text { contents } => {
                let text = contents.borrow();
                if css::text_hidden_everywhere(&inks[slot]) {
                    hidden += usize::from(!text.trim().is_empty());
                } else {
                    escape_html(&mut out, &text, false);
                }
                continue;
            }
            NodeData::Element { name, attrs, .. } => {
                let local: &str = &name.local;
                if NEVER_READ.contains(&local) {
                    continue;
                }
                let attrs = attrs.borrow();
                if hidden_by_attribute(&attrs) {
                    hidden += 1;
                    continue;
                }
                let ink = styles.element(&node, local, &attrs, &inks[slot]);
                if css::gone_everywhere(&ink) {
                    hidden += 1;
                    continue;
                }
                if !quotes {
                    match quote_markup(&Element::new(&node, local, &attrs)) {
                        Visit::Read => {}
                        Visit::Skip => continue,
                        Visit::Stop => break 'walk,
                    }
                }
                inks.truncate(slot + 1);
                inks.push(ink);
                children_slot = slot + 1;
                let href = (local == "a").then(|| safe_href(&attrs)).flatten();
                let tag = kept_tag(local)
                    .filter(|t| *t != "a" || href.is_some())
                    .filter(|_| open < MAX_DEPTH);
                let mut close = None;
                if let Some(tag) = tag {
                    out.push('<');
                    out.push_str(tag);
                    if let Some(href) = &href {
                        out.push_str(" href=\"");
                        escape_html(&mut out, href, true);
                        out.push('"');
                    }
                    out.push('>');
                    if !matches!(tag, "br" | "hr") {
                        close = Some(tag);
                        open += 1;
                    }
                }
                steps.push(Step::Leave(close));
            }
            NodeData::Document => {}
            _ => continue,
        }
        for child in node.children.borrow().iter().rev() {
            steps.push(Step::Enter(child.clone(), children_slot));
        }
    }
    Sanitized {
        html: out,
        hidden,
        remote_styles: styles.remote(),
        cut,
    }
}

/// The start of `text`, at most `bytes`, ended at a character's boundary.
fn head(text: &str, bytes: usize) -> &str {
    if text.len() <= bytes {
        return text;
    }
    let mut end = bytes;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

#[cfg(test)]
#[path = "text_tests.rs"]
mod tests;
