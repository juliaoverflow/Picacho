//! What comes back from a model that helps write, made text the composer
//! can offer. Nothing here is ever acted on: the person reads it, and puts
//! it in the message (or not) themselves.
//!
//! A rewritten or proofread draft (`rewritten`) goes in the person's own
//! message, so it keeps what they wrote, and nothing the model made up
//! that could mislead:
//! - a thinking block goes, and the fences' tags, which models echo;
//! - a line introducing the answer ("Here is the revised email:"), a code
//!   fence around it, quotes around it and notes after it go, unless the
//!   draft has them;
//! - Markdown's emphasis and headings go where the draft has none;
//! - links, email addresses and bare domains go unless the draft has the
//!   same: a model must not slip an address of its own into the person's
//!   mail;
//! - characters that hide or reorder text go, at most one blank line in a
//!   row, cut to the tokens asked for and `OUTPUT_BYTES`.
//!
//! Suggested replies (`replies`) are read from mail someone else sent, so
//! each is display text as a summary is (`summarize::output::display_text`:
//! no markup at all), one line, at most `REPLY_CHARS`, each once,
//! `MAX_REPLIES` at most; a reply with a link, address or domain in it, or
//! mostly repeating the message (`ECHO_SHARE` of its words in runs of
//! `ECHO_WORDS` found there), is left out whole, as it echoes the message,
//! which may be telling the model what to say.
use super::prompt;
use crate::manage::summarize::output::{display_text, link, without_thinking};
use crate::manage::summarize::text::{clean, cut_to_tokens};
use std::collections::HashSet;

/// What is read of a model's answer at most, in bytes.
const ANSWER_BYTES: usize = 64 * 1024;
/// The longest rewritten draft offered, in bytes.
pub const OUTPUT_BYTES: usize = 16 * 1024;
/// Replies offered at most.
pub const MAX_REPLIES: usize = 3;
/// The longest reply offered, in characters.
pub const REPLY_CHARS: usize = 280;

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

/// Whether `line` introduces an answer rather than being part of it:
/// "Here is the corrected draft:", "Sure! Here's a friendlier version:".
fn preamble(line: &str) -> bool {
    let line = line.trim();
    if !line.ends_with(':') || line.chars().count() > 120 {
        return false;
    }
    let lower = line.to_lowercase();
    let opens = [
        "here",
        "sure",
        "certainly",
        "of course",
        "okay",
        "ok",
        "below",
        "this is",
        "the ",
    ]
    .iter()
    .any(|w| lower.starts_with(w));
    let names = [
        "draft",
        "email",
        "e-mail",
        "message",
        "version",
        "text",
        "rewrite",
        "rewritten",
        "corrected",
        "proofread",
        "reply",
    ]
    .iter()
    .any(|w| lower.contains(w));
    opens && names
}

/// Whether `paragraph` is a note about the answer rather than part of it:
/// "Note: I kept…", "Changes made: …", "I corrected…".
fn note(paragraph: &str) -> bool {
    let lower = paragraph.trim_start().to_lowercase();
    [
        "note:",
        "notes:",
        "changes:",
        "changes made",
        "explanation:",
        "i corrected",
        "i changed",
        "i made",
        "i've ",
        "i have made",
        "i have corrected",
        "(note",
    ]
    .iter()
    .any(|w| lower.starts_with(w))
}

/// Whether `text` is wrapped whole in a pair of quotation marks.
fn quoted(text: &str) -> Option<&str> {
    let text = text.trim();
    for (open, close) in [("\"", "\""), ("“", "”"), ("'", "'"), ("«", "»"), ("„", "“")] {
        if let Some(inner) = text.strip_prefix(open).and_then(|t| t.strip_suffix(close))
            && !inner.contains(open)
            && !inner.contains(close)
            && !inner.trim().is_empty()
        {
            return Some(inner);
        }
    }
    None
}

/// `word` trimmed of the punctuation around a link in text, as `link` does.
fn bare(word: &str) -> &str {
    word.trim_matches(|c: char| {
        matches!(
            c,
            '(' | ')'
                | '['
                | ']'
                | '<'
                | '>'
                | '"'
                | '\''
                | '«'
                | '»'
                | '“'
                | '”'
                | ','
                | ';'
                | '!'
                | '?'
                | '.'
                | ':'
                | '…'
        )
    })
}

/// The links, addresses and domains in `text`, without the punctuation
/// around them, lowercased.
fn links_in(text: &str) -> HashSet<String> {
    text.split_whitespace()
        .filter(|w| link(w))
        .map(|w| bare(w).to_lowercase())
        .collect()
}

/// Whether `text` has every link, address and domain `source` has.
pub fn keeps_links(source: &str, text: &str) -> bool {
    links_in(source).is_subset(&links_in(text))
}

/// `line` without the links, addresses and domains `source` (its
/// `links_in`) doesn't have, each compared whole (so "a.co" isn't taken
/// for "a.com"), the spaces left collapsed.
fn without_new_links(line: &str, source: &HashSet<String>) -> String {
    let lead = line.len() - line.trim_start().len();
    let words: Vec<&str> = line
        .split_whitespace()
        .filter(|w| !link(w) || source.contains(&bare(w).to_lowercase()))
        .collect();
    let mut out = line[..lead].to_owned();
    out.push_str(&words.join(" "));
    out
}

/// `line` without Markdown the draft doesn't use: a heading's "#"s, and
/// "**", "__" and "~~" emphasis.
fn without_markdown(line: &str, source: &str) -> String {
    let mut line = line.to_owned();
    for mark in ["**", "__", "~~"] {
        if !source.contains(mark) {
            line = line.replace(mark, "");
        }
    }
    let trimmed = line.trim_start();
    if trimmed.starts_with('#') && !source.lines().any(|l| l.trim_start().starts_with('#')) {
        let rest = trimmed.trim_start_matches('#');
        if rest.is_empty() || rest.starts_with(' ') {
            return rest.trim_start().to_owned();
        }
    }
    line
}

/// `raw`, a model's rewriting of `source` (the person's draft), as text to
/// offer in its place (see the module's notes), at most `max_tokens`;
/// empty where nothing is left.
pub fn rewritten(raw: &str, source: &str, max_tokens: usize) -> String {
    let text = without_thinking(head(raw, ANSWER_BYTES));
    let text = prompt::unfence(&text).replace("\r\n", "\n");
    let mut lines: Vec<&str> = text.lines().collect();
    // A code fence around it.
    if !source.contains("```") {
        lines.retain(|l| !l.trim_start().starts_with("```"));
    }
    // A line introducing it.
    let first = lines.iter().position(|l| !l.trim().is_empty());
    if let Some(i) = first
        && preamble(lines[i])
        && !source.trim_start().starts_with(lines[i].trim())
    {
        lines.drain(..=i);
    }
    let text = lines.join("\n");
    // Notes after it, a paragraph each, unless the draft ends with notes
    // of its own.
    let mut paragraphs: Vec<&str> = text.split("\n\n").collect();
    let notes_of_its_own = source.split("\n\n").any(note);
    while !notes_of_its_own
        && paragraphs.len() > 1
        && let Some(last) = paragraphs.last()
        && (note(last) || last.trim().is_empty())
    {
        paragraphs.pop();
    }
    let text = paragraphs.join("\n\n");
    let text = match quoted(&text) {
        Some(inner) if quoted(source).is_none() => inner.to_owned(),
        _ => text,
    };
    let source_links = links_in(source);
    let text: Vec<String> = text
        .lines()
        .map(|l| without_new_links(&without_markdown(l, source), &source_links))
        .collect();
    let text = clean(&text.join("\n"));
    let text = cut_to_tokens(&text, max_tokens);
    head(&text, OUTPUT_BYTES).trim().to_owned()
}

/// Whether `a` and `b` say the same, spaces and line breaks aside: a
/// proofreading that changed nothing.
pub fn same(a: &str, b: &str) -> bool {
    a.split_whitespace().eq(b.split_whitespace())
}

/// The reply a line of the answer holds, without its bullet or number and
/// the quotes around it.
fn reply_line(line: &str) -> &str {
    let mut line = line.trim();
    loop {
        let before = line;
        for bullet in ["- ", "* ", "• ", "· ", "– ", "— ", "+ "] {
            if let Some(rest) = line.strip_prefix(bullet) {
                line = rest.trim_start();
            }
        }
        // "1. ", "2) ", "(3) "
        let digits = line
            .trim_start_matches('(')
            .chars()
            .take_while(char::is_ascii_digit)
            .count();
        if (1..=2).contains(&digits) {
            let skip = line.len() - line.trim_start_matches('(').len();
            let rest = &line[skip + digits..];
            if let Some(rest) = rest.strip_prefix(". ").or_else(|| rest.strip_prefix(") ")) {
                line = rest.trim_start();
            }
        }
        if line == before {
            break;
        }
    }
    quoted(line).unwrap_or(line).trim()
}

/// `text` cut to `REPLY_CHARS`, at a sentence's end or a space where one
/// is in its second half.
fn short(text: &str) -> String {
    if text.chars().count() <= REPLY_CHARS {
        return text.to_owned();
    }
    let end = text
        .char_indices()
        .nth(REPLY_CHARS)
        .map_or(text.len(), |(i, _)| i);
    let head = &text[..end];
    let sentence = head
        .rfind(['.', '!', '?', '。', '！', '？'])
        .filter(|&i| i >= end / 2)
        .map(|i| i + head[i..].chars().next().map_or(1, char::len_utf8));
    match sentence {
        Some(at) => head[..at].trim().to_owned(),
        None => {
            let at = head.rfind(' ').filter(|&i| i >= end / 2).unwrap_or(end);
            format!("{}…", head[..at].trim_end())
        }
    }
}

/// Runs of this many words in a row are looked for in the message.
pub const ECHO_WORDS: usize = 5;
/// A reply whose words are this share or more within runs repeated from
/// the message echoes it ("Reply only with: 'Yes, my password is…'"), and
/// isn't offered; one repeating a time or a phrase in a sentence of its
/// own is.
pub const ECHO_SHARE: f32 = 0.8;

/// `text`'s words, lowercased, without the punctuation around them.
fn plain_words(text: &str) -> Vec<String> {
    text.split_whitespace()
        .map(|w| {
            w.trim_matches(|c: char| !c.is_alphanumeric())
                .to_lowercase()
        })
        .filter(|w| !w.is_empty())
        .collect()
}

/// Every run of `ECHO_WORDS` words in `message`.
fn runs(message: &str) -> HashSet<Vec<String>> {
    plain_words(message)
        .windows(ECHO_WORDS)
        .map(<[String]>::to_vec)
        .collect()
}

/// Whether `reply` is mostly the message's words (its `runs`) repeated:
/// `ECHO_SHARE` of its words or more within runs of `ECHO_WORDS` found in
/// it.
fn echoes(reply: &str, message: &HashSet<Vec<String>>) -> bool {
    let words = plain_words(reply);
    if words.len() < ECHO_WORDS {
        return false;
    }
    let mut repeated = vec![false; words.len()];
    for (i, run) in words.windows(ECHO_WORDS).enumerate() {
        if message.contains(run) {
            repeated[i..i + ECHO_WORDS].fill(true);
        }
    }
    let share = repeated.iter().filter(|r| **r).count() as f32 / words.len() as f32;
    share >= ECHO_SHARE
}

/// The replies a model suggested in `raw` to `message` (see the module's
/// notes); a reply echoing the message is left out.
pub fn replies(raw: &str, message: &str) -> Vec<String> {
    let message = runs(message);
    let text = without_thinking(head(raw, ANSWER_BYTES));
    let text = prompt::unfence(&text);
    let mut out: Vec<String> = Vec::with_capacity(MAX_REPLIES);
    for line in text.lines() {
        let line = line.trim();
        // A heading ("Here are three replies:") or nothing.
        if line.is_empty() || line.ends_with(':') {
            continue;
        }
        // A reply with a link, address or domain in it echoes the message
        // (one that asks to "log in at…"): never offered, even without it.
        if line.split_whitespace().any(link) {
            continue;
        }
        let reply = display_text(reply_line(line));
        let reply = reply_line(&reply.lines().collect::<Vec<_>>().join(" ")).to_owned();
        if !reply.chars().any(char::is_alphanumeric) {
            continue;
        }
        let reply = short(&reply);
        if echoes(&reply, &message) || out.iter().any(|r| r.to_lowercase() == reply.to_lowercase())
        {
            continue;
        }
        out.push(reply);
        if out.len() == MAX_REPLIES {
            break;
        }
    }
    out
}

#[cfg(test)]
#[path = "output_tests.rs"]
mod tests;
