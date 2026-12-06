//! Deadlines and action items found in a conversation, for **Extract
//! Action Items** (a message's menu) and `picacho action-items extract
//! --add-tasks`: each becomes a task in the Tasks view, due when the mail
//! says, linking back to the message it came from
//! (`TaskDraft::from_action_item`, `Backend::add_action_items`), once: an
//! item whose task is there already, still to do or done lately, is known
//! by its message's link and its name as `task_key` writes it.
//!
//! Read by rules, on the device, in English (and by Qwen3, in any of its
//! languages, where it is downloaded: `model`): what each message adds (its
//! quote and signature already left out, `summarize::text`), split into
//! lines and sentences, of which these count:
//! - the items under a heading that lists them ("Action items:", "Next
//!   steps:", "To do:"), and unticked checkboxes ("[ ] book the room");
//! - lines marked as one ("TODO: …", "Action: …");
//! - requests ("Please send…", "Could you review…", "Make sure…", "Don't
//!   forget to…"), but not the courtesies mail is full of ("Please let me
//!   know if you have any questions", "Please find attached");
//! - deadlines ("The report is due Friday", "Deadline: March 3");
//! - in the person's own messages, what they said they'd do ("I'll send
//!   the slides by Monday").
//!
//! An item's due date is read from its sentence, against the day its
//! message was sent ("by Friday" in Tuesday's mail is that Friday): today,
//! tonight, end of day, tomorrow, a weekday, "next Friday", end of the
//! week or month, next week or month, "March 3", "3 March", "2026-03-15",
//! "3/15" (month first, unless the first number can't be a month), with a
//! time where it says one ("at 5pm", "by 17:00", "noon"). "ASAP" and
//! "urgent" make it a high priority.
//!
//! Mail is untrusted: every text is bounded (`TEXT_BYTES`, `SENTENCE_CHARS`,
//! `MAX_ITEMS`), and what is found is plain text for a task's name and
//! notes, never acted on.
use chrono::{DateTime, Datelike, Duration, NaiveDate, NaiveTime, TimeZone, Weekday};

/// The same read by Qwen3, in any language and however worded, where it
/// is downloaded.
#[path = "action_items_model.rs"]
pub mod model;

/// The most of a message's text read, in bytes.
pub const TEXT_BYTES: usize = 64 * 1024;
/// A sentence longer than this is no action item, in characters.
const SENTENCE_CHARS: usize = 400;
/// A task's name at most, in characters.
pub const SUMMARY_CHARS: usize = 120;
/// Items found in a conversation at most.
pub const MAX_ITEMS: usize = 15;
/// Items found in one message at most.
const MAX_PER_MESSAGE: usize = 10;
/// The fewest words an item has.
const MIN_WORDS: usize = 2;

/// A message of the conversation, as read.
#[derive(Clone, Copy, Debug)]
pub struct Source<'a> {
    /// Its Message-ID, which the task links back to.
    pub message_id: &'a str,
    /// Who sent it, as shown.
    pub from: &'a str,
    /// When it was sent, in Unix seconds.
    pub date: i64,
    /// What it adds to the conversation (no quote or signature).
    pub text: &'a str,
    /// Sent by the person: what they said they'd do counts.
    pub mine: bool,
}

/// When an item is due.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Due {
    /// Unix seconds: the day's start for a day alone.
    pub at: i64,
    pub all_day: bool,
}

/// A deadline or action item found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    /// What to do, as a task's name.
    pub summary: String,
    /// The sentence it was found in, for the task's notes.
    pub sentence: String,
    pub due: Option<Due>,
    /// "ASAP", "urgent".
    pub urgent: bool,
    pub message_id: String,
    pub from: String,
    pub date: i64,
}

/// A task's name as items are told apart by: trimmed, lowercase, its runs
/// of spaces made one (a server that trims or folds a name keeps the
/// same), at most `SUMMARY_CHARS` characters plus room for an ellipsis, so
/// the key of anything stays short.
pub fn task_key(summary: &str) -> String {
    let mut key = String::with_capacity(summary.len().min(4 * SUMMARY_CHARS));
    for (i, word) in summary.split_whitespace().enumerate() {
        if key.chars().count() > SUMMARY_CHARS {
            break;
        }
        if i > 0 {
            key.push(' ');
        }
        key.extend(word.chars().flat_map(char::to_lowercase));
    }
    key.chars().take(SUMMARY_CHARS + 1).collect()
}

/// What `mail` adds to its conversation, as `extract` reads it: its HTML's
/// text, else its text (or, with neither here, its preview), without the
/// quoted message and the signature (`summarize::text`).
pub fn new_text(mail: &crate::manage::model::Mail) -> String {
    use crate::manage::summarize::text;
    match mail.html.as_deref().filter(|h| !h.trim().is_empty()) {
        Some(html) => text::html_new_text(html),
        None => text::plain_new_text(mail.body.as_deref().unwrap_or(&mail.snippet)),
    }
}

/// Whether the person sent `mail`, so what they said they'd do counts: in
/// Sent or Drafts, or from `address` (its account's).
pub fn sent_by_person(mail: &crate::manage::model::Mail, address: Option<&str>) -> bool {
    use crate::manage::model::Folder;
    matches!(mail.folder, Folder::Sent | Folder::Drafts)
        || address.is_some_and(|address| {
            !address.is_empty()
                && crate::manage::categories::addresses_in(&mail.from)
                    .any(|f| f.eq_ignore_ascii_case(address))
        })
}

/// The deadlines and action items in a conversation's messages as read
/// (oldest first): each with what it adds (`new_text`) and whether the
/// person sent it (`sent_by_person`). As `extract` finds them.
pub fn in_mail<Tz: TimeZone>(
    read: &[(&crate::manage::model::Mail, &str, bool)],
    tz: &Tz,
) -> Vec<Item> {
    let sources: Vec<Source> = read
        .iter()
        .map(|(mail, text, mine)| Source {
            message_id: &mail.message_id,
            from: &mail.from,
            date: mail.date,
            text,
            mine: *mine,
        })
        .collect();
    extract(&sources, tz)
}

/// `in_mail`, with Qwen3 reading the conversation too where `with_model`
/// (`model::available`): its items, then the rules' it didn't find; the
/// rules' alone where it fails. Blocks for seconds to a minute with the
/// model; run off the window's thread. `summarize::Stopped` once `cancel`
/// is raised.
pub fn in_mail_with_model<Tz: TimeZone>(
    store: &crate::manage::store::Store,
    read: &[(&crate::manage::model::Mail, &str, bool)],
    tz: &Tz,
    with_model: bool,
    cancel: &std::sync::atomic::AtomicBool,
) -> anyhow::Result<Vec<Item>> {
    let rules = in_mail(read, tz);
    if !with_model || read.is_empty() {
        return Ok(rules);
    }
    let sources: Vec<Source> = read
        .iter()
        .map(|(mail, text, mine)| Source {
            message_id: &mail.message_id,
            from: &mail.from,
            date: mail.date,
            text,
            mine: *mine,
        })
        .collect();
    match model::extract(store, &sources, tz, cancel) {
        Ok(found) => Ok(model::merge(found, rules)),
        Err(e) if crate::manage::summarize::stopped(&e) => Err(e),
        Err(e) => {
            eprintln!("Picacho: the summary model couldn't read action items: {e:#}");
            if cancel.load(std::sync::atomic::Ordering::Relaxed) {
                return Err(crate::manage::summarize::Stopped.into());
            }
            Ok(rules)
        }
    }
}

/// The deadlines and action items in `sources` (a conversation, oldest
/// first), in the order they come, each once, at most `MAX_ITEMS`. Due
/// dates are read in `tz`.
pub fn extract<Tz: TimeZone>(sources: &[Source], tz: &Tz) -> Vec<Item> {
    let mut out: Vec<Item> = Vec::new();
    for source in sources {
        let Some(sent) = DateTime::from_timestamp(source.date, 0) else {
            continue;
        };
        let sent = sent.with_timezone(tz);
        let mut here = 0;
        for unit in units(head(source.text, TEXT_BYTES)) {
            if out.len() >= MAX_ITEMS || here >= MAX_PER_MESSAGE {
                break;
            }
            let Some(item) = item(&unit, source, &sent) else {
                continue;
            };
            let key = item.summary.to_lowercase();
            if out.iter().any(|o| o.summary.to_lowercase() == key) {
                continue;
            }
            out.push(item);
            here += 1;
        }
    }
    out
}

/// The start of `text`, at most `bytes`, on a character boundary.
fn head(text: &str, bytes: usize) -> &str {
    let mut end = text.len().min(bytes);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

/// A piece of a message that may be an item: a sentence, or a line of a
/// list (`listed`: under a heading of items, or a checkbox).
#[derive(Clone, Debug, PartialEq, Eq)]
struct Unit {
    text: String,
    listed: bool,
}

/// Headings over a list of items.
const HEADINGS: &[&str] = &[
    "action items",
    "action item",
    "actions",
    "next steps",
    "to do",
    "to-do",
    "todo",
    "todos",
    "tasks",
    "follow-ups",
    "follow ups",
    "follow-up items",
    "deliverables",
    "open items",
];

/// Whether `line` is a heading over a list of items ("Next steps:").
fn heading(line: &str) -> bool {
    let line = line.trim().trim_end_matches(':').trim();
    let lower = line.to_lowercase();
    HEADINGS.contains(&lower.as_str()) && line.len() < 40
}

/// The text of a list line without its bullet or number, and whether it
/// was a checkbox (`Some(true)` unticked, `Some(false)` ticked).
fn bullet(line: &str) -> Option<(&str, Option<bool>)> {
    let line = line.trim_start();
    let rest = ["- ", "* ", "• ", "– ", "· "]
        .iter()
        .find_map(|b| line.strip_prefix(b))
        .or_else(|| {
            // "1. ", "2) ", "a) ".
            let end = line.find(['.', ')'])?;
            let (n, rest) = line.split_at(end);
            let numbered = !n.is_empty()
                && n.len() <= 3
                && (n.chars().all(|c| c.is_ascii_digit())
                    || n.len() == 1 && n.chars().all(|c| c.is_ascii_lowercase()));
            numbered.then(|| rest[1..].strip_prefix(' ')).flatten()
        });
    let (text, was_bullet) = match rest {
        Some(rest) => (rest.trim_start(), true),
        None => (line, false),
    };
    for (mark, open) in [
        ("[ ]", true),
        ("[x]", false),
        ("[X]", false),
        ("☐", true),
        ("☑", false),
        ("✅", false),
    ] {
        if let Some(rest) = text.strip_prefix(mark) {
            return Some((rest.trim(), Some(open)));
        }
    }
    was_bullet.then_some((text.trim(), None))
}

/// The pieces of `text` that may be items: list lines under a heading,
/// checkboxes, and the sentences of the rest. Quoted lines (`>`) are
/// passed over, and a "-- " signature ends it.
fn units(text: &str) -> Vec<Unit> {
    let mut out = Vec::new();
    let mut paragraph = String::new();
    // Under a heading of items: `Some(seen)`, whether an item came yet (a
    // blank line before the first doesn't end the list).
    let mut in_list: Option<bool> = None;
    let flush = |paragraph: &mut String, out: &mut Vec<Unit>| {
        for s in sentences(paragraph) {
            out.push(Unit {
                text: s,
                listed: false,
            });
        }
        paragraph.clear();
    };
    for line in text.lines() {
        if line == "-- " || line == "--" {
            break;
        }
        let trimmed = line.trim();
        if trimmed.starts_with('>') {
            continue;
        }
        if trimmed.is_empty() {
            flush(&mut paragraph, &mut out);
            if in_list == Some(true) {
                in_list = None;
            }
            continue;
        }
        if heading(trimmed) {
            flush(&mut paragraph, &mut out);
            in_list = Some(false);
            continue;
        }
        // "Action items: send the deck" on one line.
        if let Some((head, rest)) = trimmed.split_once(':')
            && heading(head)
            && !rest.trim().is_empty()
        {
            flush(&mut paragraph, &mut out);
            out.push(Unit {
                text: rest.trim().to_owned(),
                listed: true,
            });
            continue;
        }
        match bullet(trimmed) {
            Some((_, Some(false))) => {
                flush(&mut paragraph, &mut out);
                continue;
            }
            Some((rest, Some(true))) => {
                flush(&mut paragraph, &mut out);
                out.push(Unit {
                    text: rest.to_owned(),
                    listed: true,
                });
                continue;
            }
            Some((rest, None)) => {
                flush(&mut paragraph, &mut out);
                if in_list.is_some() {
                    in_list = Some(true);
                    out.push(Unit {
                        text: rest.to_owned(),
                        listed: true,
                    });
                } else {
                    paragraph.push_str(rest);
                    flush(&mut paragraph, &mut out);
                }
                continue;
            }
            None => {}
        }
        // A plain line ends the list.
        in_list = None;
        if !paragraph.is_empty() {
            paragraph.push(' ');
        }
        paragraph.push_str(trimmed);
    }
    flush(&mut paragraph, &mut out);
    out
}

/// Words a sentence doesn't end after, though a period follows them.
const ABBREVIATIONS: &[&str] = &[
    "e.g", "i.e", "etc", "mr", "mrs", "ms", "dr", "vs", "approx", "no", "a.m", "p.m", "jan", "feb",
    "mar", "apr", "jun", "jul", "aug", "sep", "sept", "oct", "nov", "dec", "st", "inc",
];

/// The sentences of `paragraph`: ended by `.`, `!` or `?` and a space,
/// not after an abbreviation or a number's point.
fn sentences(paragraph: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut start = 0;
    let chars: Vec<(usize, char)> = paragraph.char_indices().collect();
    for (i, &(at, c)) in chars.iter().enumerate() {
        if !matches!(c, '.' | '!' | '?') {
            continue;
        }
        let next = chars.get(i + 1).map(|&(_, c)| c);
        if !next.is_none_or(char::is_whitespace) {
            continue;
        }
        if c == '.' {
            let word = paragraph[start..at]
                .rsplit(|c: char| c.is_whitespace())
                .next()
                .unwrap_or("")
                .trim_start_matches(|c: char| !c.is_alphanumeric())
                .to_lowercase();
            if ABBREVIATIONS.contains(&word.as_str()) {
                continue;
            }
        }
        let end = at + c.len_utf8();
        let s = paragraph[start..end].trim();
        if !s.is_empty() {
            out.push(s.to_owned());
        }
        start = end;
    }
    let s = paragraph[start..].trim();
    if !s.is_empty() {
        out.push(s.to_owned());
    }
    out
}

/// Courtesies that ask for nothing to be done.
const COURTESIES: &[&str] = &[
    "please let me know if",
    "please let us know if",
    "let me know if you have any",
    "please feel free",
    "feel free to",
    "please don't hesitate",
    "please do not hesitate",
    "please find attached",
    "please find enclosed",
    "please find below",
    "please see attached",
    "please see below",
    "please see the attached",
    "please note that",
    "please note:",
    "please disregard",
    "please do not reply",
    "please don't reply",
    "please consider the environment",
    "please contact us",
    "please reach out if",
    "can you believe",
    "could you believe",
    "would you believe",
    "if you would like to unsubscribe",
    "to unsubscribe",
];

/// What makes a sentence a request, and what of it comes off the front of
/// the task's name (the longer first).
const REQUESTS: &[&str] = &[
    "it would be great if you could",
    "would you be able to",
    "could you please",
    "can you please",
    "would you please",
    "will you please",
    "would you mind",
    "i'd like you to",
    "i would like you to",
    "we need you to",
    "i need you to",
    "need you to",
    "you'll need to",
    "you will need to",
    "you need to",
    "you must",
    "you should",
    "make sure to",
    "make sure you",
    "make sure that",
    "make sure",
    "be sure to",
    "don't forget to",
    "do not forget to",
    "don't forget",
    "remember to",
    "could someone",
    "can someone",
    "someone needs to",
    "we need to",
    "we must",
    "could you",
    "can you",
    "would you",
    "will you",
    "please",
    "pls",
    "kindly",
];

/// Marks before an item ("TODO: …").
const MARKS: &[&str] = &[
    "action item:",
    "action:",
    "todo:",
    "to do:",
    "to-do:",
    "task:",
    "reminder:",
    "ai:",
];

/// What the person says they'll do, in their own mail.
const COMMITMENTS: &[&str] = &[
    "i'll",
    "i will",
    "i'm going to",
    "i am going to",
    "we'll",
    "we will",
    "let me",
];

/// Words that make a date a deadline.
const DEADLINES: &[&str] = &["deadline", "due", "no later than", "expires", "submit"];

/// Words that say something is urgent: English's, and the same in the
/// languages Picacho is translated into (for what Qwen3 finds, `model`).
const URGENT: &[&str] = &[
    "asap",
    "as soon as possible",
    "urgent",
    "urgently",
    "urgente",
    "urgentemente",
    "lo antes posible",
    "cuanto antes",
    "o mais rápido possível",
    "dringend",
    "eilig",
    "so schnell wie möglich",
    "au plus vite",
    "dès que possible",
    "il prima possibile",
    "срочно",
    "как можно скорее",
    "عاجل",
    "في أقرب وقت",
    "דחוף",
    "בהקדם",
];
/// The same, in scripts written without spaces: found anywhere.
const URGENT_DENSE: &[&str] = &["至急", "緊急", "急ぎ", "紧急", "尽快", "儘快", "盡快"];

/// Whether `lower` (lowercased) says something is urgent.
fn urgent(lower: &str) -> bool {
    URGENT.iter().any(|w| has(lower, w).is_some()) || URGENT_DENSE.iter().any(|w| lower.contains(w))
}

/// Whether `lower` has `phrase` as whole words.
fn has(lower: &str, phrase: &str) -> Option<usize> {
    let mut from = 0;
    while let Some(i) = lower[from..].find(phrase) {
        let at = from + i;
        let before = lower[..at].chars().next_back();
        let after = lower[at + phrase.len()..].chars().next();
        let edge = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric() && c != '\'');
        if edge(before) && (edge(after) || phrase.ends_with(':')) {
            return Some(at);
        }
        from = at + phrase.len().max(1);
    }
    None
}

/// The item `unit` is, if any, from `source` sent at `sent`.
fn item<Tz: TimeZone>(unit: &Unit, source: &Source, sent: &DateTime<Tz>) -> Option<Item> {
    let text = unit.text.trim();
    if text.is_empty() || text.chars().count() > SENTENCE_CHARS {
        return None;
    }
    let lower = text.to_lowercase();
    // Where lowercasing changed lengths ("İ"), positions in `lower` aren't
    // positions in `text`: nothing comes off the front then.
    let aligned = lower.len() == text.len();
    let due = due(&lower, sent);
    let urgent = urgent(&lower);
    // What comes off the front of the name.
    let mut lead: Option<usize> = None;
    let kind_found = if unit.listed {
        true
    } else if let Some(mark) = MARKS.iter().find(|m| lower.starts_with(*m)) {
        lead = aligned.then_some(mark.len());
        true
    } else if COURTESIES.iter().any(|c| lower.contains(c)) {
        false
    } else if let Some((at, phrase)) = REQUESTS
        .iter()
        .find_map(|r| has(&lower, r).map(|at| (at, *r)))
    {
        // Within its first words: "Hi Ana, could you…", not a story about
        // someone who asked.
        if aligned && lower[..at].split_whitespace().count() <= 3 {
            lead = Some(at + phrase.len());
        }
        true
    } else if source.mine && COMMITMENTS.iter().any(|c| lower.starts_with(c)) {
        true
    } else {
        due.is_some() && DEADLINES.iter().any(|d| has(&lower, d).is_some())
    };
    if !kind_found {
        return None;
    }
    let summary = summary(text, lead);
    if summary.split_whitespace().count() < MIN_WORDS {
        return None;
    }
    Some(Item {
        summary,
        sentence: text.chars().filter(|c| !c.is_control()).collect(),
        due,
        urgent,
        message_id: source.message_id.to_owned(),
        from: source.from.to_owned(),
        date: source.date,
    })
}

/// `text` as a task's name: what follows `lead` (a request's words, a
/// mark), without "please" and a closing "thanks", its first letter a
/// capital, at most `SUMMARY_CHARS` (cut at a word, with "…").
fn summary(text: &str, lead: Option<usize>) -> String {
    let mut s = match lead {
        Some(at) if text.is_char_boundary(at) => &text[at..],
        _ => text,
    };
    s = s.trim_start_matches(|c: char| c == ',' || c == ':' || c.is_whitespace());
    // A "please" after the request's words ("Could you kindly…") goes too.
    let lower = s.to_lowercase();
    for word in ["please ", "kindly "] {
        if lower.starts_with(word) {
            s = &s[word.len()..];
            break;
        }
    }
    let mut s = s.trim().to_owned();
    loop {
        let lower = s.to_lowercase();
        let cut = [
            ", thanks",
            " thanks",
            ", thank you",
            " thank you",
            ", please",
            " please",
            " pls",
            "?",
            "!",
            ".",
            ",",
            ";",
            ":",
        ]
        .iter()
        .find(|end| lower.ends_with(*end))
        .map(|end| s.len() - end.len());
        match cut {
            Some(at) if s.is_char_boundary(at) => s.truncate(at),
            _ => break,
        }
        s = s.trim_end().to_owned();
    }
    let mut chars = s.chars();
    let mut s = match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect::<String>(),
        None => String::new(),
    };
    s.retain(|c| !c.is_control());
    if s.chars().count() > SUMMARY_CHARS {
        let cut: String = s.chars().take(SUMMARY_CHARS - 1).collect();
        let at = cut
            .rfind(' ')
            .filter(|&i| i > SUMMARY_CHARS / 2)
            .unwrap_or(cut.len());
        s = format!("{}…", cut[..at].trim_end());
    }
    s
}

/// A weekday's name or its abbreviation, and whether the abbreviation is
/// also an everyday word ("sat", "sun", "wed").
fn weekday(word: &str) -> Option<(Weekday, bool)> {
    Some(match word {
        "monday" | "mon" => (Weekday::Mon, false),
        "tuesday" | "tue" | "tues" => (Weekday::Tue, false),
        "wednesday" => (Weekday::Wed, false),
        "wed" => (Weekday::Wed, true),
        "thursday" | "thu" | "thur" | "thurs" => (Weekday::Thu, false),
        "friday" | "fri" => (Weekday::Fri, false),
        "saturday" => (Weekday::Sat, false),
        "sat" => (Weekday::Sat, true),
        "sunday" => (Weekday::Sun, false),
        "sun" => (Weekday::Sun, true),
        _ => return None,
    })
}

fn month(word: &str) -> Option<u32> {
    let months = [
        ["january", "jan"],
        ["february", "feb"],
        ["march", "mar"],
        ["april", "apr"],
        ["may", "may"],
        ["june", "jun"],
        ["july", "jul"],
        ["august", "aug"],
        ["september", "sep"],
        ["october", "oct"],
        ["november", "nov"],
        ["december", "dec"],
    ];
    if word == "sept" {
        return Some(9);
    }
    months
        .iter()
        .position(|names| names.contains(&word))
        .map(|i| i as u32 + 1)
}

/// A day of the month: "3", "3rd", "21st".
fn day_number(word: &str) -> Option<u32> {
    let digits = word.trim_end_matches(|c: char| c.is_ascii_alphabetic());
    let suffix = &word[digits.len()..];
    if !matches!(suffix, "" | "st" | "nd" | "rd" | "th") || digits.is_empty() || digits.len() > 2 {
        return None;
    }
    digits.parse().ok().filter(|d| (1..=31).contains(d))
}

/// Words before a date that make it the deadline.
const BEFORE_DATE: &[&str] = &[
    "by", "before", "until", "till", "due", "deadline", "latest", "than",
];
/// Words before a date that may make it the deadline ("on Friday", "for
/// Thursday"), where no word above does.
const MAYBE_BEFORE_DATE: &[&str] = &["on", "for"];

/// A date found in a sentence: the day, a time it implies, and how surely
/// a word before it makes it the deadline (2: `BEFORE_DATE`, 1:
/// `MAYBE_BEFORE_DATE`, 0: none).
struct Mention {
    day: NaiveDate,
    time: Option<NaiveTime>,
    keyed: u8,
}

/// When `lower` (a sentence, lowercased) says something is due, against
/// `sent`: the first date a deadline word comes before ("by", else "on"),
/// else the first that isn't before the day it was sent; with a time
/// where it says one.
fn due<Tz: TimeZone>(lower: &str, sent: &DateTime<Tz>) -> Option<Due> {
    let today = sent.date_naive();
    let words: Vec<&str> = lower
        .split(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | '(' | ')' | '!' | '?'))
        .map(|w| w.trim_matches(|c: char| matches!(c, '.' | ':' | '"' | '\'' | '“' | '”')))
        .filter(|w| !w.is_empty())
        .take(SENTENCE_CHARS)
        .collect();
    let w = |i: usize| words.get(i).copied().unwrap_or("");
    let keyed_at = |i: usize| {
        let before = |list: &[&str]| (1..=3).any(|back| i >= back && list.contains(&w(i - back)));
        if before(BEFORE_DATE) {
            2
        } else if before(MAYBE_BEFORE_DATE) {
            1
        } else {
            0
        }
    };
    let mut mentions: Vec<Mention> = Vec::new();
    let mut time = None;
    let mut i = 0;
    while i < words.len() {
        if let Some((t, len)) = time_at(&words[i..]) {
            time.get_or_insert(t);
            i += len;
            continue;
        }
        if let Some((day, len, t)) = date_at(&words, i, today) {
            mentions.push(Mention {
                day,
                time: t,
                keyed: keyed_at(i),
            });
            i += len;
            continue;
        }
        i += 1;
    }
    let chosen = mentions
        .iter()
        .find(|m| m.keyed == 2)
        .or_else(|| mentions.iter().find(|m| m.keyed == 1))
        .or_else(|| mentions.iter().find(|m| m.day >= today));
    let (day, time) = match chosen {
        Some(m) => (m.day, m.time.or(time)),
        // A time alone: that day, or the next where it's gone by.
        None => {
            let t = time?;
            let day = if t <= sent.time() {
                today.succ_opt()?
            } else {
                today
            };
            (day, Some(t))
        }
    };
    let tz = sent.timezone();
    match time {
        Some(t) => {
            let at = tz.from_local_datetime(&day.and_time(t)).earliest()?;
            Some(Due {
                at: at.timestamp(),
                all_day: false,
            })
        }
        None => Some(Due {
            // All-day dates are kept as the day at midnight UTC, as the
            // task editor keeps them.
            at: day.and_hms_opt(0, 0, 0)?.and_utc().timestamp(),
            all_day: true,
        }),
    }
}

/// A time at the start of `words`: "5pm", "5 pm", "17:00", "3:30pm",
/// "noon", "midnight", "eod" (17:00); and how many words it takes.
fn time_at(words: &[&str]) -> Option<(NaiveTime, usize)> {
    let word = *words.first()?;
    match word {
        "noon" | "midday" => return Some((NaiveTime::from_hms_opt(12, 0, 0)?, 1)),
        "midnight" => return Some((NaiveTime::from_hms_opt(23, 59, 0)?, 1)),
        "eod" | "cob" => return Some((NaiveTime::from_hms_opt(17, 0, 0)?, 1)),
        _ => {}
    }
    let (clock, mut len) = match words.get(1).copied() {
        Some(m @ ("am" | "pm" | "a.m" | "p.m")) => (format!("{word}{m}"), 2),
        _ => (word.to_owned(), 1),
    };
    let (number, meridiem) = if let Some(n) = clock.strip_suffix("a.m").or(clock.strip_suffix("am"))
    {
        (n.to_owned(), Some(false))
    } else if let Some(n) = clock.strip_suffix("p.m").or(clock.strip_suffix("pm")) {
        (n.to_owned(), Some(true))
    } else {
        (clock.clone(), None)
    };
    let (h, m) = match number.split_once(':') {
        Some((h, m)) => (h.parse::<u32>().ok()?, m.parse::<u32>().ok()?),
        None if meridiem.is_some() => (number.parse::<u32>().ok()?, 0),
        None => return None,
    };
    if number.split_once(':').is_some_and(|(_, m)| m.len() != 2) {
        return None;
    }
    let h = match meridiem {
        Some(pm) => {
            if !(1..=12).contains(&h) {
                return None;
            }
            (h % 12) + if pm { 12 } else { 0 }
        }
        None => h,
    };
    if meridiem.is_none() {
        len = 1;
    }
    Some((NaiveTime::from_hms_opt(h, m, 0)?, len))
}

/// A date at word `i` of `words`, against `today` (the day the mail was
/// sent): the day, how many words it takes, and a time it implies (end of
/// day).
fn date_at(
    words: &[&str],
    i: usize,
    today: NaiveDate,
) -> Option<(NaiveDate, usize, Option<NaiveTime>)> {
    let w = |k: usize| words.get(i + k).copied().unwrap_or("");
    let eod = NaiveTime::from_hms_opt(17, 0, 0);
    match (w(0), w(1), w(2)) {
        ("today", ..) | ("tonight", ..) => return Some((today, 1, None)),
        ("this", "evening", _) | ("this", "afternoon", _) => return Some((today, 2, None)),
        ("end", "of", "day") => return Some((today, 3, eod)),
        ("end", "of", "the") if w(3) == "day" => return Some((today, 4, eod)),
        ("close", "of", "business") => return Some((today, 3, eod)),
        ("day", "after", "tomorrow") => return Some((today + Duration::days(2), 3, None)),
        ("tomorrow", ..) | ("tmrw", ..) | ("tmr", ..) => return Some((today.succ_opt()?, 1, None)),
        ("end", "of", "week") | ("eow", ..) => {
            return Some((friday_of(today), if w(0) == "eow" { 1 } else { 3 }, None));
        }
        ("end", "of", "the") if w(3) == "week" => return Some((friday_of(today), 4, None)),
        ("this", "week", _) => return Some((friday_of(today), 2, None)),
        ("end", "of", "month") | ("eom", ..) => {
            return Some((
                last_of_month(today)?,
                if w(0) == "eom" { 1 } else { 3 },
                None,
            ));
        }
        ("end", "of", "the") if w(3) == "month" => return Some((last_of_month(today)?, 4, None)),
        ("this", "month", _) => return Some((last_of_month(today)?, 2, None)),
        ("next", "week", _) => {
            let monday = today - Duration::days(today.weekday().num_days_from_monday() as i64);
            return Some((monday + Duration::days(7), 2, None));
        }
        ("next", "month", _) => {
            let first = NaiveDate::from_ymd_opt(today.year(), today.month(), 1)?;
            return Some((first.checked_add_months(chrono::Months::new(1))?, 2, None));
        }
        _ => {}
    }
    // "next friday", "this friday", "friday".
    let (qualifier, at) = match w(0) {
        "next" | "this" | "coming" => (Some(w(0)), 1),
        _ => (None, 0),
    };
    if let Some((day, everyday)) = weekday(w(at)) {
        let keyed = i > 0
            && (BEFORE_DATE.contains(&words[i - 1]) || MAYBE_BEFORE_DATE.contains(&words[i - 1]));
        if everyday && qualifier.is_none() && !keyed {
            return None;
        }
        let ahead = (day.num_days_from_monday() as i64
            - today.weekday().num_days_from_monday() as i64)
            .rem_euclid(7);
        let ahead = if ahead == 0 { 7 } else { ahead };
        let mut date = today + Duration::days(ahead);
        // "next Friday" in a week that still has its Friday: the one after.
        if qualifier == Some("next") && date.iso_week() == today.iso_week() {
            date += Duration::days(7);
        }
        return Some((date, at + 1, None));
    }
    // "2026-03-15".
    if let Ok(d) = NaiveDate::parse_from_str(w(0), "%Y-%m-%d") {
        return Some((d, 1, None));
    }
    // "3/15", "3/15/2027", "15/3/27".
    if let Some(d) = slashed(w(0), today) {
        return Some((d, 1, None));
    }
    // "march 3", "mar 3rd, 2027", "3 march", "3rd of march 2027".
    if let Some(m) = month(w(0))
        && let Some(d) = day_number(w(1))
    {
        let (year, len) = match w(2).parse::<i32>() {
            Ok(y) if (1970..=2200).contains(&y) => (Some(y), 3),
            _ => (None, 2),
        };
        // "may" and "mar" are words too: a day after them makes them dates.
        return Some((dated(today, year, m, d)?, len, None));
    }
    if let Some(d) = day_number(w(0)) {
        let (m, len) = match (month(w(1)), w(1), month(w(2))) {
            (Some(m), ..) => (m, 2),
            (None, "of", Some(m)) => (m, 3),
            _ => return None,
        };
        let (year, len) = match w(len).parse::<i32>() {
            Ok(y) if (1970..=2200).contains(&y) => (Some(y), len + 1),
            _ => (None, len),
        };
        return Some((dated(today, year, m, d)?, len, None));
    }
    None
}

/// Day `d` of month `m` in `year`, or (without one) the next such day on
/// or after a week before `today`.
fn dated(today: NaiveDate, year: Option<i32>, m: u32, d: u32) -> Option<NaiveDate> {
    match year {
        Some(y) => NaiveDate::from_ymd_opt(y, m, d),
        None => {
            let this = NaiveDate::from_ymd_opt(today.year(), m, d)?;
            if this < today - Duration::days(7) {
                NaiveDate::from_ymd_opt(today.year() + 1, m, d)
            } else {
                Some(this)
            }
        }
    }
}

/// "3/15", "3/15/2027" or "15/3/27": month first, unless the first number
/// can't be a month.
fn slashed(word: &str, today: NaiveDate) -> Option<NaiveDate> {
    let parts: Vec<&str> = word.split('/').collect();
    if !(2..=3).contains(&parts.len())
        || parts
            .iter()
            .any(|p| p.is_empty() || p.len() > 4 || !p.bytes().all(|b| b.is_ascii_digit()))
    {
        return None;
    }
    let a: u32 = parts[0].parse().ok()?;
    let b: u32 = parts[1].parse().ok()?;
    let (m, d) = if a > 12 { (b, a) } else { (a, b) };
    let year = match parts.get(2) {
        Some(y) if y.len() == 2 => Some(2000 + y.parse::<i32>().ok()?),
        Some(y) if y.len() == 4 => Some(y.parse::<i32>().ok()?),
        Some(_) => return None,
        None => None,
    };
    if !(1..=12).contains(&m) {
        return None;
    }
    dated(today, year, m, d)
}

/// The Friday of `day`'s week (Monday to Sunday); after Friday, the next.
fn friday_of(day: NaiveDate) -> NaiveDate {
    let from_monday = day.weekday().num_days_from_monday() as i64;
    if from_monday <= 4 {
        day + Duration::days(4 - from_monday)
    } else {
        day + Duration::days(11 - from_monday)
    }
}

/// The last day of `day`'s month.
fn last_of_month(day: NaiveDate) -> Option<NaiveDate> {
    NaiveDate::from_ymd_opt(day.year(), day.month(), 1)?
        .checked_add_months(chrono::Months::new(1))?
        .pred_opt()
}

#[cfg(test)]
#[path = "action_items_tests.rs"]
mod tests;
