//! A model's answer made display text, with its citations: as summaries
//! are cleaned (`summarize::output`: thinking, markup and links taken
//! out, invisible characters too), then each citation mark ("[S2]",
//! "[S1, S3]", "[S1][S4]", "【S2】") read, kept only where it names a source
//! the model was given, and written as the number the reader sees ("[1]"),
//! numbered in the order the answer first cites them. Only those sources
//! are listed with it. An answer citing nothing says so (`grounded`).
use super::retrieve::Source;
use crate::manage::summarize::output;
use std::ops::Range;

/// What is read of a model's answer at most, in bytes.
const ANSWER_BYTES: usize = 64 * 1024;
/// The most ids one mark may name.
const MOST_IDS: usize = 16;

/// An answer, and what it cites.
#[derive(Clone, Debug, Default)]
pub struct Answer {
    /// Display text, its citations written "[1]", "[2]"…
    pub text: String,
    /// Where each citation is in `text` (bytes), and which of `sources`
    /// it opens.
    pub citations: Vec<(Range<usize>, usize)>,
    /// The sources cited, in the order of their numbers ("[1]" is the
    /// first).
    pub sources: Vec<Source>,
    /// How many sources the model was given.
    pub read: usize,
    /// Who wrote it.
    pub engine: String,
    /// Whether it cites anything.
    pub grounded: bool,
    /// Nothing on this computer matched the question: no model was asked.
    pub nothing_found: bool,
    /// Sources left out for a model server off this computer.
    pub withheld: usize,
}

impl Answer {
    /// The answer where nothing matched.
    pub fn nothing_found(withheld: usize) -> Self {
        Self {
            nothing_found: true,
            withheld,
            ..Self::default()
        }
    }
}

/// The source numbers `inner` (what's between a mark's brackets) names:
/// "S2", "S1, S3", "S1 S4", "s2"; `None` where it isn't only that.
pub fn citation_ids(inner: &str) -> Option<Vec<usize>> {
    let mut ids = Vec::new();
    for part in inner.split([',', ';', ' ', '、', '，']) {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let digits = part.strip_prefix(['S', 's'])?;
        if digits.is_empty() || digits.len() > 4 || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        ids.push(digits.parse().ok()?);
        if ids.len() > MOST_IDS {
            return None;
        }
    }
    (!ids.is_empty()).then_some(ids)
}

/// `raw`, a model's answer about `given` (the sources it was told of), as
/// an answer: cleaned, at most `tokens` long, its citations read.
pub fn parse(raw: &str, given: Vec<Source>, tokens: usize) -> Answer {
    let raw = head(raw, ANSWER_BYTES);
    let cleaned = output::display_text_within(raw, tokens, ANSWER_BYTES);
    let read = given.len();
    let mut order: Vec<usize> = Vec::new();
    let mut text = String::with_capacity(cleaned.len());
    let mut citations = Vec::new();
    let mut rest = cleaned.trim();
    while let Some(open) = rest.find(['[', '【', '(']) {
        let tail = &rest[open..];
        let bracket = tail.chars().next().unwrap_or('[');
        let close = match bracket {
            '[' => ']',
            '【' => '】',
            _ => ')',
        };
        let inner_start = bracket.len_utf8();
        let ids = tail
            .find(close)
            .and_then(|end| citation_ids(&tail[inner_start..end]).map(|ids| (end, ids)));
        let Some((end, ids)) = ids else {
            text.push_str(&rest[..open + inner_start]);
            rest = &tail[inner_start..];
            continue;
        };
        // A space before a mark goes with it: "May [S1]." reads "May[1]."
        // shown as a superscript-like mark right after the fact.
        let before = rest[..open].trim_end_matches(' ');
        text.push_str(before);
        for id in ids {
            let Some(index) = given.iter().position(|s| s.number == id) else {
                continue;
            };
            let shown = match order.iter().position(|&i| i == index) {
                Some(n) => n,
                None => {
                    order.push(index);
                    order.len() - 1
                }
            };
            if citations
                .last()
                .is_some_and(|(r, n): &(Range<usize>, usize)| r.end == text.len() && *n == shown)
            {
                continue;
            }
            let mark = format!("[{}]", shown + 1);
            let start = text.len();
            text.push_str(&mark);
            citations.push((start..text.len(), shown));
        }
        rest = &tail[end + close.len_utf8()..];
    }
    text.push_str(rest);
    let mut slots: Vec<Option<Source>> = given.into_iter().map(Some).collect();
    let sources: Vec<Source> = order.iter().filter_map(|&i| slots[i].take()).collect();
    Answer {
        grounded: !citations.is_empty(),
        text,
        citations,
        sources,
        read,
        ..Answer::default()
    }
}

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
#[path = "cite_tests.rs"]
mod tests;
