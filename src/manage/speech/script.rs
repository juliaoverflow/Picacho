//! What read aloud speaks: a `Script`, a title and its sentences
//! (`Utterance`s), each cleaned for a voice and with the language it is in.
//!
//! Text is cleaned before it is spoken (`clean`): links become "link to
//! example.com" rather than minutes of spelled-out address, rules of
//! dashes or equals signs and long codes (tracking ids, keys) are left
//! out, invisible and direction marks dropped, whitespace made single
//! spaces. Prose is read paragraph by paragraph and line by line (a line
//! wrapped by a plain-text mailer joins the next), cut into sentences by
//! ICU's sentence rules (every script, including those written without
//! spaces), and a sentence longer than `UTTERANCE_CHARS` is cut at a comma
//! or a space, so pausing, skipping and changing speed lose little.
//!
//! Everything is bounded: at most `SCRIPT_BYTES` of text and `UTTERANCES`
//! sentences are kept (the rest is said to be left out), and a message's
//! HTML is read only to `SOURCE_BYTES`.
use crate::manage::model::{Folder, Mail};
use crate::manage::translate::text::Visit;

/// The longest sentence spoken at once, in characters.
pub const UTTERANCE_CHARS: usize = 300;
/// The most text a script holds, in bytes: about four hours of speech.
pub const SCRIPT_BYTES: usize = 256 * 1024;
/// The most sentences a script holds.
pub const UTTERANCES: usize = 4000;
/// How much of a message's HTML (or text) is read for its words, in bytes.
const SOURCE_BYTES: usize = 4 * 1024 * 1024;
/// A title kept at most, in characters.
const TITLE_CHARS: usize = 160;
/// A word without spaces this long, with digits and letters, is a code
/// rather than a word: left out.
const CODE_CHARS: usize = 40;
/// A run of this many of the same punctuation mark is a rule: left out.
const RULE_RUN: usize = 4;
/// A sentence with fewer letters and digits than this ("1.", "Hi!") is
/// spoken with the next.
const FRAGMENT_CHARS: usize = 3;
/// A line at least this long, not ending a sentence, was wrapped by its
/// mailer: it goes on into the next.
const WRAPPED_LINE: usize = 50;

/// One sentence (or a piece of a long one), spoken at once.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Utterance {
    pub text: String,
    /// The language it is written in (a BCP 47 tag), for the voice; `None`
    /// leaves it to the system's default voice.
    pub language: Option<String>,
}

/// What is read aloud: a title for the player and the sentences to speak.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Script {
    pub title: String,
    pub utterances: Vec<Utterance>,
    /// Text was left out past `SCRIPT_BYTES` or `UTTERANCES`.
    pub cut: bool,
    bytes: usize,
}

impl Script {
    pub fn new(title: &str) -> Self {
        Self {
            title: one_line(title, TITLE_CHARS),
            ..Self::default()
        }
    }

    pub fn len(&self) -> usize {
        self.utterances.len()
    }

    pub fn is_empty(&self) -> bool {
        self.utterances.is_empty()
    }

    /// A line of its own (a heading, a digest's line): cleaned and cut
    /// into sentences, never joined with what follows.
    pub fn line(&mut self, text: &str, language: Option<&str>) {
        self.piece(&clean(text), language);
    }

    /// Prose: paragraphs and lines (list items each on their own), cleaned
    /// and cut into sentences.
    pub fn prose(&mut self, text: &str, language: Option<&str>) {
        for piece in pieces(text) {
            self.piece(&clean(&piece), language);
        }
    }

    /// Says, at the end, that text was left out (in `language`, the
    /// interface's), when it was.
    pub fn finish(&mut self, language: Option<&str>) {
        if self.cut {
            let note = clean(t!("read-aloud-cut"));
            self.utterances.push(Utterance {
                text: note,
                language: language.and_then(language_tag),
            });
        }
    }

    fn piece(&mut self, text: &str, language: Option<&str>) {
        for sentence in sentences(text) {
            for chunk in chunks(&sentence, UTTERANCE_CHARS) {
                self.push(chunk, language);
            }
        }
    }

    fn push(&mut self, text: &str, language: Option<&str>) {
        let text = text.trim();
        if self.cut || !speakable(text) {
            return;
        }
        if self.utterances.len() >= UTTERANCES || self.bytes + text.len() > SCRIPT_BYTES {
            self.cut = true;
            return;
        }
        self.bytes += text.len();
        self.utterances.push(Utterance {
            text: text.to_owned(),
            language: language.and_then(language_tag),
        });
    }
}

/// `mail` as read aloud: who sent it, its subject and date (in the
/// interface's language), then its text (in its own), and its attachments.
/// `quoted`: the quoted message a reply carries, and the signature, too.
pub fn message(mail: &Mail, quoted: bool) -> Script {
    use crate::i18n::dates::Local as _;
    let interface = Some(crate::i18n::language());
    let subject = one_line(&mail.subject, TITLE_CHARS);
    let mut script = Script::new(if subject.is_empty() {
        t!("read-aloud-no-subject")
    } else {
        &subject
    });
    let sender = if mail.sender.trim().is_empty() {
        mail.from.trim()
    } else {
        mail.sender.trim()
    };
    if !sender.is_empty() {
        script.line(
            &t!("read-aloud-from", sender = one_line(sender, TITLE_CHARS)),
            interface,
        );
    }
    if subject.is_empty() {
        script.line(t!("read-aloud-no-subject"), interface);
    } else {
        script.line(&t!("read-aloud-subject", subject = subject), interface);
    }
    if let Some(at) = chrono::DateTime::from_timestamp(mail.date, 0).filter(|_| mail.date > 0) {
        let at = at.with_timezone(&chrono::Local);
        let date = at.local(t!("dates-long-date"));
        let time = at.local(t!("dates-time"));
        let line = if matches!(mail.folder, Folder::Sent | Folder::Drafts) {
            t!("read-aloud-sent", date = date, time = time)
        } else {
            t!("read-aloud-received", date = date, time = time)
        };
        script.line(&line, interface);
    }
    let text = body_text(mail, quoted);
    if text.trim().is_empty() {
        script.line(t!("read-aloud-no-text"), interface);
    } else {
        let language = crate::manage::translate::detect::language(&text);
        script.prose(&text, language.or(interface));
    }
    let attachments = mail.attachments().len();
    if attachments > 0 {
        script.line(
            &t!("read-aloud-attachments", count = attachments),
            interface,
        );
    } else if mail.has_attachments {
        script.line(t!("read-aloud-has-attachments"), interface);
    }
    script.finish(interface);
    script
}

/// The text of `mail` read aloud: what it adds (without the quote and
/// signature), or with `quoted` all of it, from its HTML where it has it.
/// What it adds being nothing (a message only forwarding, or quoting),
/// all of it is read.
pub fn body_text(mail: &Mail, quoted: bool) -> String {
    use crate::manage::summarize::text::{html_new_text, plain_new_text};
    use crate::manage::translate::text::html_text;
    let all = || match mail.html.as_deref().filter(|h| !h.trim().is_empty()) {
        Some(html) => html_text(head(html, SOURCE_BYTES), SCRIPT_BYTES, |_| Visit::Read),
        None => without_quote_marks(head(mail.body.as_deref().unwrap_or_default(), SOURCE_BYTES)),
    };
    if quoted {
        return all();
    }
    let new = match mail.html.as_deref().filter(|h| !h.trim().is_empty()) {
        Some(html) => html_new_text(head(html, SOURCE_BYTES)),
        None => plain_new_text(head(mail.body.as_deref().unwrap_or_default(), SOURCE_BYTES)),
    };
    if new.trim().is_empty() { all() } else { new }
}

/// A plain message's lines without the `>` marks that quote them.
fn without_quote_marks(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for line in text.lines() {
        let line = line.trim_start_matches(['>', ' ']);
        out.push_str(line);
        out.push('\n');
    }
    out
}

/// At most the first `bytes` of `text`, on a character boundary.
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

/// `text` on one line, cleaned, at most `chars` characters.
pub fn one_line(text: &str, chars: usize) -> String {
    let cleaned = clean(text);
    match cleaned.char_indices().nth(chars) {
        Some((at, _)) => format!("{}…", cleaned[..at].trim_end()),
        None => cleaned,
    }
}

/// A language tag as a voice is asked for it: letters, digits and dashes,
/// starting with a language of two or three letters. `None` for anything
/// else.
pub fn language_tag(language: &str) -> Option<String> {
    let tag = language.trim().replace('_', "-");
    let primary = tag.split('-').next().unwrap_or_default();
    (tag.len() <= 16
        && (2..=3).contains(&primary.len())
        && primary.chars().all(|c| c.is_ascii_alphabetic())
        && tag.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        && !tag.ends_with('-'))
    .then_some(tag)
}

/// Whether a voice has anything to say in `text`: a letter, a digit or an
/// emoji (which voices name).
fn speakable(text: &str) -> bool {
    text.chars()
        .any(|c| c.is_alphanumeric() || matches!(c as u32, 0x2600..=0x27BF | 0x1F000..=0x1FAFF))
}

/// Characters never spoken: controls, invisible joiners and spaces, the
/// soft hyphen, and direction marks (the interface's isolation of
/// variables among them).
fn invisible(c: char) -> bool {
    (c.is_control() && !c.is_whitespace())
        || matches!(
            c as u32,
            0x00AD | 0x034F | 0x061C | 0x115F | 0x1160 | 0x17B4 | 0x17B5 | 0x180B..=0x180F
                | 0x200B..=0x200F | 0x202A..=0x202E | 0x2060..=0x206F | 0xFE00..=0xFE0F
                | 0xFEFF | 0xFFF9..=0xFFFB
        )
}

/// Links in text: an address with a scheme (http, https) or starting
/// `www.`, up to a space or a bracket, with the angle brackets mail often
/// puts around one.
static LINK: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || {
        regex::Regex::new(r#"(?i)<?\b(?:https?://|www\.)[^\s<>"'(){}\[\]]+>?"#)
            .expect("link pattern")
    },
    crate::manage::memory::REGEX_IDLE,
);

/// `text` as a voice is to read it: links named by their site, codes and
/// rules left out, invisible characters dropped, whitespace single spaces.
pub fn clean(text: &str) -> String {
    let linked = LINK.get().replace_all(text, |caps: &regex::Captures| {
        let link = caps[0].trim_start_matches('<');
        let link = link.strip_suffix('>').unwrap_or(link);
        // A sentence's own punctuation after a link isn't the link's.
        let trimmed = link.trim_end_matches(['.', ',', ';', ':', '!', '?']);
        let after = &link[trimmed.len()..];
        match site(trimmed) {
            Some(site) => format!("{}{after}", t!("read-aloud-link", site = site)),
            None => after.to_owned(),
        }
    });
    let mut out = String::with_capacity(linked.len());
    // A run of one character, held until it ends: a rule when long.
    let mut run: Option<(char, usize)> = None;
    let flush = |out: &mut String, run: Option<(char, usize)>| {
        if let Some((c, n)) = run {
            if n >= RULE_RUN && !c.is_alphanumeric() {
                out.push(' ');
            } else {
                out.extend(std::iter::repeat_n(c, n));
            }
        }
    };
    for c in linked.chars() {
        if invisible(c) {
            continue;
        }
        let c = if c.is_whitespace() { ' ' } else { c };
        match &mut run {
            Some((r, n)) if *r == c => *n += 1,
            _ => {
                flush(&mut out, run.take());
                run = Some((c, 1));
            }
        }
    }
    flush(&mut out, run);
    out.split(' ')
        .filter(|w| !w.is_empty() && !is_code(w))
        .collect::<Vec<_>>()
        .join(" ")
}

/// The site a link goes to, without `www.`: what is said for it.
fn site(link: &str) -> Option<String> {
    let full = if link.len() >= 4 && link[..4].eq_ignore_ascii_case("www.") {
        format!("http://{link}")
    } else {
        link.to_owned()
    };
    let url = url::Url::parse(&full).ok()?;
    let host = url.host_str()?.trim_end_matches('.');
    let host = host
        .strip_prefix("www.")
        .or_else(|| host.strip_prefix("WWW."))
        .unwrap_or(host);
    (!host.is_empty() && host.len() <= 253).then(|| host.to_ascii_lowercase())
}

/// Whether `word` is a code (an id, a key, a tracking token) a voice
/// would spell out for a minute: long, unbroken, of letters and digits.
fn is_code(word: &str) -> bool {
    let word = word.trim_matches(|c: char| !c.is_alphanumeric());
    word.chars().count() >= CODE_CHARS
        && word.chars().any(|c| c.is_ascii_digit())
        && word.chars().any(|c| c.is_alphabetic())
        && word
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '/' | '=' | '_' | '-' | '%'))
}

/// Whether a line ends a sentence (or a clause that a line break shouldn't
/// join to the next).
fn ends_sentence(line: &str) -> bool {
    line.trim_end().ends_with([
        '.', '!', '?', ':', ';', '。', '！', '？', '؟', '۔', '।', '…',
    ])
}

/// A line that starts a list item ("- ", "* ", "• ", "1. ", "2) "), and
/// the item's text without its mark.
fn list_item(line: &str) -> Option<&str> {
    let line = line.trim_start();
    for mark in ["- ", "* ", "• ", "· ", "– ", "— "] {
        if let Some(rest) = line.strip_prefix(mark) {
            return Some(rest);
        }
    }
    let digits = line.chars().take_while(char::is_ascii_digit).count();
    if (1..=3).contains(&digits) {
        let rest = &line[digits..];
        // The number is said with its item: "1. Milk".
        if rest.starts_with(". ") || rest.starts_with(") ") {
            return Some(line);
        }
    }
    None
}

/// `text`'s pieces, each read as a run of sentences: paragraphs, list
/// items, and lines, a line wrapped by its mailer joined to the next.
fn pieces(text: &str) -> Vec<String> {
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    let mut out: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut joins = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            if !current.is_empty() {
                out.push(std::mem::take(&mut current));
            }
            joins = false;
            continue;
        }
        let item = list_item(trimmed);
        if !current.is_empty() && (!joins || item.is_some()) {
            out.push(std::mem::take(&mut current));
        }
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(item.unwrap_or(trimmed));
        joins = trimmed.chars().count() >= WRAPPED_LINE && !ends_sentence(trimmed);
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

/// `text`'s sentences, by ICU's rules; a fragment too short to say alone
/// goes with the next (the last, with the one before).
fn sentences(text: &str) -> Vec<String> {
    use icu_segmenter::SentenceSegmenter;
    if text.trim().is_empty() {
        return Vec::new();
    }
    let segmenter = SentenceSegmenter::new(Default::default());
    let breaks: Vec<usize> = segmenter.segment_str(text).collect();
    let mut out: Vec<String> = Vec::new();
    let mut held = String::new();
    for pair in breaks.windows(2) {
        let sentence = text[pair[0]..pair[1]].trim();
        if sentence.is_empty() {
            continue;
        }
        if !held.is_empty() {
            held.push(' ');
        }
        held.push_str(sentence);
        if held.chars().filter(|c| c.is_alphanumeric()).count() >= FRAGMENT_CHARS {
            out.push(std::mem::take(&mut held));
        }
    }
    if !held.is_empty() {
        match out.last_mut() {
            Some(last) => {
                last.push(' ');
                last.push_str(&held);
            }
            None => out.push(held),
        }
    }
    out
}

/// `sentence` in pieces of at most `most` characters: cut after a comma
/// (or another clause's mark) where one is in the second half, else at the
/// last space, else (text without spaces) at `most`.
fn chunks(sentence: &str, most: usize) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = sentence.trim();
    while rest.chars().count() > most {
        // The byte where the `most`th character ends.
        let limit = rest
            .char_indices()
            .nth(most)
            .map(|(i, _)| i)
            .unwrap_or(rest.len());
        let window = &rest[..limit];
        let half = window.len() / 2;
        let clause = window
            .char_indices()
            .filter(|&(i, c)| {
                i >= half && matches!(c, ',' | ';' | ':' | '，' | '、' | '；' | '—' | '–')
            })
            .map(|(i, c)| i + c.len_utf8())
            .next_back();
        let space = window.rfind(' ').filter(|&i| i > 0);
        let cut = clause.or(space).unwrap_or(limit);
        let (piece, after) = rest.split_at(cut);
        let piece = piece.trim();
        if !piece.is_empty() {
            out.push(piece);
        }
        rest = after.trim_start();
    }
    if !rest.is_empty() {
        out.push(rest);
    }
    out
}

/// The word that starts at byte `start` of `text` (to the next space, at
/// most 64 bytes), as a byte range: for highlighting what is spoken where
/// a system says only where a word starts.
pub fn word_at(text: &str, start: usize) -> Option<(usize, usize)> {
    if start >= text.len() || !text.is_char_boundary(start) {
        return None;
    }
    let rest = &text[start..];
    let mut end = rest
        .char_indices()
        .find(|(_, c)| c.is_whitespace())
        .map(|(i, _)| i)
        .unwrap_or(rest.len());
    if end > 64 {
        end = 64;
        while !rest.is_char_boundary(end) {
            end -= 1;
        }
    }
    if end == 0 {
        end = rest.chars().next().map_or(0, char::len_utf8);
    }
    Some((start, start + end))
}
