//! What comes back from a model, made display text: a summary is shown as
//! plain text and nothing else, whatever the model wrote (or the mail
//! steered it to write).
//!
//! - A thinking block (`<think>…</think>`) goes, and everything after an
//!   unclosed one.
//! - Markup goes: HTML and XML tags (the fence's too, which models echo),
//!   Markdown's emphasis, headings, code marks and rules; a Markdown link
//!   or picture leaves its text.
//! - Links go: web addresses (with or without a scheme), `mailto:` and
//!   other schemes', email addresses, and bare domains ("example.com",
//!   "portal.example/verify").
//! - Bullets are written one way ("- "), however the model wrote them
//!   ("* ", "• ", or doubled as "- - ").
//! - Then as mail is (`text::clean`): no characters that hide or reorder
//!   text, at most one blank line in a row, and cut to `SUMMARY_TOKENS`.
//!
//! The result is only ever shown: Picacho never follows, opens or acts on
//! anything in a summary.
use super::SUMMARY_TOKENS;
use super::text::{clean, cut_to_tokens};

/// The longest summary kept, in bytes, whatever its tokens.
pub const SUMMARY_BYTES: usize = 4 * 1024;
/// What is read of a model's answer at most, in bytes.
const ANSWER_BYTES: usize = 64 * 1024;
/// A tag is closed within this many bytes, or isn't one.
const TAG_BYTES: usize = 256;

/// `raw`, a model's answer, as display text (see the module's notes);
/// empty where nothing is left.
pub fn display_text(raw: &str) -> String {
    display_text_within(raw, SUMMARY_TOKENS, SUMMARY_BYTES)
}

/// `display_text`, cut to `tokens` and `bytes` rather than a summary's:
/// a longer answer (Ask Your Inbox).
pub fn display_text_within(raw: &str, tokens: usize, bytes: usize) -> String {
    let raw = head(raw, ANSWER_BYTES);
    let text = without_thinking(raw);
    let text = without_tags(&text);
    let lines: Vec<String> = text
        .lines()
        .map(|line| without_links(&markdown_line(line)))
        .collect();
    let text = clean(&lines.join("\n"));
    let text = cut_to_tokens(&text, tokens);
    let text = head(&text, bytes);
    // A line left as a bare bullet, or only punctuation, says nothing.
    let kept: Vec<&str> = text
        .lines()
        .filter(|l| {
            let l = l.trim();
            l.is_empty() || l.chars().any(char::is_alphanumeric)
        })
        .collect();
    clean(&kept.join("\n"))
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

/// `text` without `<think>…</think>` blocks (any case), and without
/// whatever follows an unclosed `<think>`.
pub(crate) fn without_thinking(text: &str) -> String {
    // ASCII lowercasing keeps every byte where it was.
    let lower = text.to_ascii_lowercase();
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    loop {
        match lower[at..].find("<think>") {
            None => {
                out.push_str(&text[at..]);
                break;
            }
            Some(open) => {
                out.push_str(&text[at..at + open]);
                match lower[at + open..].find("</think>") {
                    Some(end) => at += open + end + "</think>".len(),
                    None => break,
                }
            }
        }
    }
    // A stray closing tag (the model skipped the opening one): what came
    // before it was thinking.
    let lower = out.to_ascii_lowercase();
    match lower.rfind("</think>") {
        Some(at) => out[at + "</think>".len()..].to_owned(),
        None => out,
    }
}

/// `text` without HTML and XML tags and comments: "<" then a letter, "/",
/// "!" or "?", up to the next ">" within `TAG_BYTES`. A "<" that starts no
/// tag ("a < b") stays. A line-breaking element ends a line.
fn without_tags(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('<') {
        out.push_str(&rest[..at]);
        let tail = &rest[at..];
        let starts_tag = tail[1..]
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || matches!(c, '/' | '!' | '?'));
        let end = tail
            .bytes()
            .take(TAG_BYTES)
            .position(|b| b == b'>')
            .filter(|_| starts_tag);
        match end {
            Some(end) => {
                let name = tail[1..end]
                    .trim_start_matches('/')
                    .split(|c: char| !c.is_ascii_alphanumeric())
                    .next()
                    .unwrap_or_default()
                    .to_ascii_lowercase();
                if matches!(
                    name.as_str(),
                    "br" | "p" | "div" | "li" | "ul" | "ol" | "tr" | "h1" | "h2" | "h3"
                ) {
                    out.push('\n');
                }
                rest = &tail[end + 1..];
            }
            None => {
                out.push('<');
                rest = &tail[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// A line without Markdown: headings' "#"s, quotes' ">", rules, emphasis
/// ("**", "__", "~~"; single "*" and "_" around words), code marks, and
/// links and pictures (`[text](address)` → text); bullets as "- "
/// (numbered lists are kept: "12. Dezember" starts a German sentence).
fn markdown_line(line: &str) -> String {
    let trimmed = line.trim();
    // A rule: "---", "***", "___".
    if trimmed.len() >= 3
        && trimmed
            .chars()
            .all(|c| matches!(c, '-' | '*' | '_' | ' ' | '='))
    {
        return String::new();
    }
    let mut body = trimmed;
    loop {
        let before = body;
        body = body.trim_start_matches('>').trim_start();
        body = body.trim_start_matches('#').trim_start();
        if body == before {
            break;
        }
    }
    // Bullets, however written, and doubled ("- - ").
    let mut bullet = false;
    loop {
        let next = ["- ", "* ", "• ", "· ", "+ ", "– ", "— "]
            .iter()
            .find_map(|b| body.strip_prefix(b));
        match next {
            Some(rest) => {
                bullet = true;
                body = rest.trim_start();
            }
            None => break,
        }
    }
    let body = markdown_links(body);
    let body = body
        .replace("**", "")
        .replace("__", "")
        .replace("~~", "")
        .replace('`', "");
    let body = single_emphasis(&body);
    if bullet && !body.trim().is_empty() {
        format!("- {}", body.trim())
    } else {
        body.trim().to_owned()
    }
}

/// `text` with Markdown links and pictures as their text alone:
/// `[text](address)` and `![text](address)` are "text".
fn markdown_links(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find('[') {
        let tail = &rest[open..];
        // Without a "](" and a ")" after it, no later "[" starts a link
        // either.
        let Some(close) = tail.find("](") else {
            break;
        };
        let Some(end) = tail[close..].find(')') else {
            break;
        };
        if tail[1..close].contains('[') {
            // "[a [b](c)": the link is the inner one.
            let inner = 1 + tail[1..close].rfind('[').unwrap_or(0);
            out.push_str(&rest[..open + inner]);
            rest = &rest[open + inner..];
            continue;
        }
        let before = rest[..open].strip_suffix('!').unwrap_or(&rest[..open]);
        out.push_str(before);
        out.push_str(&tail[1..close]);
        rest = &tail[close + end + 1..];
    }
    out.push_str(rest);
    out
}

/// `text` without single "*" or "_" emphasis around words ("*this*"):
/// marks at a word's edge go; others ("2*3", "snake_case") stay.
fn single_emphasis(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    for (i, &c) in chars.iter().enumerate() {
        if matches!(c, '*' | '_') {
            let before = i.checked_sub(1).map(|j| chars[j]);
            let after = chars.get(i + 1).copied();
            let word = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
            // Inside a word on both sides: kept.
            if word(before) && word(after) {
                out.push(c);
            }
            continue;
        }
        out.push(c);
    }
    out
}

/// `line` without links: each word that is a web address, an address in
/// another scheme, an email address or a bare domain goes, and the spaces
/// left are collapsed.
fn without_links(line: &str) -> String {
    let lead = line.len() - line.trim_start().len();
    let mut words: Vec<&str> = Vec::new();
    for word in line.split_whitespace() {
        if !link(word) {
            words.push(word);
        }
    }
    let mut out = line[..lead].to_owned();
    out.push_str(&words.join(" "));
    out
}

/// Whether `word` (punctuation around it aside) is a link: a scheme's
/// address ("https://…", "mailto:…", "tel:…"), "www.…", an email address,
/// or a bare domain.
pub fn link(word: &str) -> bool {
    let word = word.trim_matches(|c: char| {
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
    });
    if word.is_empty() {
        return false;
    }
    let lower = word.to_lowercase();
    if lower.contains("://") || lower.starts_with("www.") {
        return true;
    }
    if let Some((scheme, rest)) = lower.split_once(':')
        && !rest.is_empty()
        && matches!(
            scheme,
            "mailto" | "tel" | "sms" | "javascript" | "data" | "file" | "ftp" | "news" | "callto"
        )
    {
        return true;
    }
    if let Some((user, host)) = lower.split_once('@')
        && !user.is_empty()
        && domain(host)
    {
        return true;
    }
    let host = lower.split(['/', '?', '#']).next().unwrap_or_default();
    let host = host.split(':').next().unwrap_or_default();
    domain(host) && (lower.len() > host.len() || listed_tld(host) || host.matches('.').count() >= 2)
}

/// Whether `host` is shaped like a domain: two or more labels of letters,
/// digits and hyphens (punycode's too), the last of 2 to 24 letters, and
/// not every label a single letter ("e.g", "U.S").
fn domain(host: &str) -> bool {
    let labels: Vec<&str> = host.split('.').collect();
    if labels.len() < 2 || labels.iter().all(|l| l.chars().count() <= 1) {
        return false;
    }
    let ok = labels.iter().all(|l| {
        !l.is_empty()
            && !l.starts_with('-')
            && !l.ends_with('-')
            && l.chars().all(|c| c.is_alphanumeric() || c == '-')
    });
    let tld = labels[labels.len() - 1];
    ok && (2..=24).contains(&tld.chars().count())
        && (tld.chars().all(char::is_alphabetic) || tld.starts_with("xn--"))
}

/// Whether `host` ends in a top-level domain common enough that a bare
/// "name.tld" is taken as a link without a path.
fn listed_tld(host: &str) -> bool {
    const TLDS: &[&str] = &[
        "com", "org", "net", "edu", "gov", "info", "biz", "io", "co", "app", "dev", "me", "ly",
        "gl", "to", "xyz", "link", "click", "top", "site", "online", "shop", "store", "page", "ru",
        "cn", "de", "uk", "fr", "es", "it", "nl", "br", "in", "jp", "au", "ca", "eu", "us",
        "example", "test",
    ];
    host.rsplit('.')
        .next()
        .is_some_and(|tld| TLDS.contains(&tld))
}

#[cfg(test)]
#[path = "output_tests.rs"]
mod tests;
