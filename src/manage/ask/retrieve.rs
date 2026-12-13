//! What answers a question, found without a model: passages of mail,
//! attachments, calendar events and notes on this computer, ranked.
//!
//! - The question's time ("last month", "in March") is read as a search's
//!   is (`semantic::split_time`), and narrows mail and events to it.
//! - Messages: those the full-text index finds holding any of the
//!   question's words (`Store::search_any_texts`, attachments' text too),
//!   and, where Search by meaning is on, those closest in meaning
//!   (`semantic::nearest`), fused as the search fuses them. Spam, Trash
//!   and Drafts are left out, a message kept in several places once. The
//!   best `MESSAGES_READ` are read as other programs read mail
//!   (`text::untrusted_body`: what a reader sees, nothing hidden, no
//!   quotes or signatures), sign-in codes and secrets hidden.
//! - Attachments of the best `ATTACHMENT_MESSAGES` downloaded whole: each
//!   readable one's text, a PDF a page at a time through the preview's
//!   sandboxed renderer (`preview::pdf`), so a passage names its page.
//! - Events and notes holding the question's words; with a time named,
//!   events then too.
//! - Each text is cut into passages of about `PASSAGE_WORDS` words, ranked
//!   by how many of the question's words they hold, how close in meaning
//!   they are (the search model reading the best `EMBEDDED` of them), the
//!   message's place among those found, and how recent they are.
//!
//! What may be read is `Within`'s to say: everything for the person in the
//! window; for other programs (`automation::ask`) only the mail, calendars
//! and accounts they may read, never notes or what's kept only in memory.
//!
//! `select` then takes the best that fit a model's budget, a source at
//! most `PARTS` passages, never what's kept in memory only for a server
//! off this computer, and numbers them by date.
use crate::manage::backend::Backend;
use crate::manage::local_ai;
use crate::manage::model::{Account, Folder, Mail, Mailbox};
use crate::manage::semantic::{self, period::Period};
use crate::manage::store::Store;
use crate::manage::summarize::{Stopped, sources, text};
use anyhow::Result;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Messages the full-text index and the search model each give at most.
const KEYWORD_CANDIDATES: usize = 300;
const SEMANTIC_CANDIDATES: usize = 60;
/// Messages read whole at most.
pub const MESSAGES_READ: usize = 24;
/// Of those, the best whose attachments are read.
pub const ATTACHMENT_MESSAGES: usize = 8;
/// A PDF's pages read at most.
pub const PDF_PAGES: usize = 40;
/// The words a passage has, about.
pub const PASSAGE_WORDS: usize = 110;
/// The most passages taken from one text (a long message, a document).
const PASSAGES_PER_TEXT: usize = 48;
/// Passages the search model reads at most.
pub const EMBEDDED: usize = 32;
/// Events and notes looked through at most.
const MOST_EVENTS: usize = 20_000;
/// How long either side of now a repeating event's times are looked for,
/// where the question names no time.
const EVENT_WINDOW: i64 = 400 * 86_400;
/// The passages one source holds at most.
pub const PARTS: usize = 2;
/// The least score a passage is taken with.
pub const MIN_SCORE: f32 = 0.2;
/// Similarity counts above this (e5 scores unrelated text about 0.75).
const SIMILARITY_FLOOR: f32 = 0.78;
const SIMILARITY_WEIGHT: f32 = 5.;
/// What an event within the time named counts without any of the words.
const IN_PERIOD: f32 = 0.25;

/// What a source is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SourceKind {
    Message,
    Attachment,
    Event,
    Note,
}

/// What a citation opens.
#[derive(Clone, Debug)]
pub enum Target {
    Message {
        account: String,
        id: String,
        mailbox: Mailbox,
    },
    /// An attachment (its message without its text, and which of its
    /// attachments), at a page of a PDF (from 0).
    Attachment {
        mail: Arc<Mail>,
        index: usize,
        page: Option<usize>,
    },
    /// An event at one of its times; `occurrence`, for one repeat of a
    /// repeating event, its original start.
    Event {
        uid: String,
        start: i64,
        all_day: bool,
        occurrence: Option<i64>,
    },
    Note {
        notebook: String,
        uid: String,
    },
}

impl Target {
    /// What tells it apart from any other source.
    fn key(&self) -> String {
        match self {
            Target::Message { id, .. } => format!("m\u{1f}{id}"),
            Target::Attachment { mail, index, page } => {
                format!("a\u{1f}{}\u{1f}{index}\u{1f}{page:?}", mail.id)
            }
            Target::Event { uid, start, .. } => format!("e\u{1f}{uid}\u{1f}{start}"),
            Target::Note { notebook, uid } => format!("n\u{1f}{notebook}\u{1f}{uid}"),
        }
    }
}

/// A source the model is given, and the citation it becomes.
#[derive(Clone, Debug)]
pub struct Source {
    /// Its number, from 1: the model cites it as "S" and this.
    pub number: usize,
    pub kind: SourceKind,
    pub target: Target,
    /// As shown: the message's subject, the attachment's name, the
    /// event's or note's title.
    pub title: String,
    /// As shown: who sent it, the calendar, the notebook.
    pub who: String,
    /// When it was sent, happens, or last changed (Unix seconds).
    pub date: i64,
    /// For the model: what it is, who wrote it and when.
    pub header: String,
    /// Its passages, for the model.
    pub text: String,
}

impl Source {
    /// Its id for the model ("S3").
    pub fn label(&self) -> String {
        format!("S{}", self.number)
    }
}

/// Whether a message (listed, without its text) may be read.
pub type MessageFilter<'a> = Box<dyn Fn(&Mail) -> bool + 'a>;

/// What may be read to answer a question.
pub struct Within<'a> {
    /// The messages that may be read (listed, without their text); all
    /// where `None`.
    pub messages: Option<MessageFilter<'a>>,
    /// The calendars whose events may be read (their addresses); all where
    /// `None`.
    pub calendars: Option<HashSet<String>>,
    pub notes: bool,
    /// What's kept only in memory (zero-access mailboxes, calendars and
    /// notebooks, mail encrypted end to end) may be read.
    pub private: bool,
}

impl Within<'_> {
    /// Everything on this device: the person's own question.
    pub fn everything() -> Within<'static> {
        Within {
            messages: None,
            calendars: None,
            notes: true,
            private: true,
        }
    }

    fn message(&self, m: &Mail) -> bool {
        self.messages.as_ref().is_none_or(|f| f(m))
    }

    fn calendar(&self, href: &str) -> bool {
        self.calendars.as_ref().is_none_or(|c| c.contains(href))
    }
}

/// A passage found, before any is chosen.
#[derive(Clone, Debug)]
pub struct Passage {
    pub kind: SourceKind,
    pub target: Target,
    pub title: String,
    pub who: String,
    pub date: i64,
    pub header: String,
    pub text: String,
    /// Kept only in memory (zero-access or end-to-end encrypted): never
    /// for a server off this computer.
    pub sensitive: bool,
    /// The share of the question's words it holds.
    pub words: f32,
    /// How close in meaning, where the search model read it.
    pub similarity: Option<f32>,
    /// What its message's place among those found adds, and its age's.
    pub prior: f32,
    pub score: f32,
}

/// Every passage found, best first.
#[derive(Clone, Debug, Default)]
pub struct Pool {
    pub passages: Vec<Passage>,
}

impl Pool {
    /// How many sources worth giving were left out for a server off this
    /// computer (kept in memory only); none where it's on this one.
    pub fn withheld(&self, on_device: bool) -> usize {
        if on_device {
            return 0;
        }
        self.passages
            .iter()
            .filter(|p| p.sensitive && p.score >= MIN_SCORE)
            .map(|p| p.target.key())
            .collect::<HashSet<_>>()
            .len()
    }
}

/// Words that ask rather than say what is asked about.
const QUESTION_WORDS: &[&str] = &[
    "does",
    "did",
    "how",
    "much",
    "many",
    "tell",
    "find",
    "show",
    "please",
    "can",
    "could",
    "would",
    "should",
    "there",
    "any",
    "all",
    "some",
    "get",
    "got",
    "summarize",
    "list",
    "give",
    "whats",
    "whens",
    "wheres",
];

/// The words of `text` a passage is ranked by: `semantic::keywords`, less
/// the words of asking, each English word's ending taken off (`stem`):
/// words are matched by their starts, so "quotes" finds "quote" too.
pub fn keywords(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for w in semantic::keywords(text) {
        if QUESTION_WORDS.contains(&w.as_str()) {
            continue;
        }
        let w = stem(&w);
        if !out.contains(&w) {
            out.push(w);
        }
    }
    out
}

/// `word` without an English plural's or verb's ending ("quotes",
/// "renewed", "renewing"), where at least four letters are left: a
/// start that finds every form.
fn stem(word: &str) -> String {
    if !word.is_ascii() || word.len() < 5 || word.ends_with("ss") {
        return word.to_owned();
    }
    if let Some(base) = word.strip_suffix("sses") {
        return format!("{base}ss");
    }
    for ending in ["ing", "ies", "es", "ed", "s"] {
        if let Some(base) = word.strip_suffix(ending)
            && base.len() >= 4
        {
            return base.to_owned();
        }
    }
    word.to_owned()
}

/// The share of `keywords` that `text` holds: a word starting with one
/// (any case), or for words of scripts written without spaces, one inside.
pub fn share_of_words(text: &str, keywords: &[String]) -> f32 {
    if keywords.is_empty() {
        return 0.;
    }
    let lower = text.to_lowercase();
    let words: Vec<&str> = lower
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    let found = keywords
        .iter()
        .filter(|k| {
            if k.is_ascii() {
                words.iter().any(|w| w.starts_with(k.as_str()))
            } else {
                lower.contains(k.as_str())
            }
        })
        .count();
    found as f32 / keywords.len() as f32
}

/// `text` in passages of about `PASSAGE_WORDS` words: its lines kept
/// together where they fit, a longer line cut between words; at most
/// `PASSAGES_PER_TEXT`.
pub fn passages(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current: Vec<&str> = Vec::new();
    let mut words = 0;
    let flush = |current: &mut Vec<&str>, words: &mut usize, out: &mut Vec<String>| {
        let joined = current.join("\n").trim().to_owned();
        if !joined.is_empty() {
            out.push(joined);
        }
        current.clear();
        *words = 0;
    };
    let mut long = Vec::new();
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let n = line.split_whitespace().count();
        if n > PASSAGE_WORDS {
            flush(&mut current, &mut words, &mut out);
            let all: Vec<&str> = line.split_whitespace().collect();
            for piece in all.chunks(PASSAGE_WORDS) {
                long.push(piece.join(" "));
            }
            out.append(&mut long);
            continue;
        }
        if words + n > PASSAGE_WORDS && !current.is_empty() {
            flush(&mut current, &mut words, &mut out);
        }
        current.push(line);
        words += n;
        if out.len() >= PASSAGES_PER_TEXT {
            break;
        }
    }
    flush(&mut current, &mut words, &mut out);
    out.truncate(PASSAGES_PER_TEXT);
    out
}

/// Hides sign-in codes (the model's where it's on and installed, else
/// every code in mail that names one) and passwords, tokens and keys, as
/// mail given to other programs is.
pub(crate) struct Hider {
    detector: Option<local_ai::otp::Detector>,
}

impl Hider {
    pub(crate) fn new(store: &Store) -> Self {
        let detector = local_ai::otp_enabled(store)
            .then(|| local_ai::otp_detector(store).ok())
            .flatten();
        Self { detector }
    }

    pub(crate) fn hide(&self, subject: &str, text: &str) -> (String, String) {
        use crate::manage::local_ai::otp;
        let (mut subject, mut text) = (subject.to_owned(), text.to_owned());
        let codes = match &self.detector {
            Some(detector) => detector.codes(&subject, &text),
            None if crate::manage::mail_kinds::might_be_code(&subject, &text) => {
                otp::codes_to_hide(None, &subject, &text)
            }
            None => Vec::new(),
        };
        if !codes.is_empty() {
            subject = otp::mask(&subject, &codes).into_owned();
            text = otp::mask(&text, &codes).into_owned();
        }
        use crate::manage::diagnostics::redact::secrets;
        (secrets(&subject).into_owned(), secrets(&text).into_owned())
    }
}

/// A time as the model reads it: "Tuesday, 3 March 2026, 14:05" in this
/// computer's time zone (a day alone for all-day times, kept in UTC).
pub fn when(at: i64, all_day: bool) -> String {
    use chrono::TimeZone;
    if all_day {
        return chrono::Utc
            .timestamp_opt(at, 0)
            .single()
            .map(|d| d.format("%A, %-d %B %Y").to_string())
            .unwrap_or_default();
    }
    chrono::Local
        .timestamp_opt(at, 0)
        .single()
        .map(|d| d.format("%A, %-d %B %Y, %H:%M").to_string())
        .unwrap_or_default()
}

/// `text` without characters that hide or reorder it, on one line, at
/// most `max` characters.
fn shown(text: &str, max: usize) -> String {
    text::clean(text)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(max)
        .collect()
}

/// The longest title or name shown.
const MAX_SHOWN: usize = 200;

/// The search model, as `gather` uses it: a text's vector, as a query
/// (`true`) or a passage.
pub type Embed<'a> = &'a dyn Fn(&str, bool) -> Result<Vec<f32>>;

/// Every passage that may answer `question`, ranked: with the search
/// model where Search by meaning is on. Ends with `Stopped` once `cancel`
/// is raised. Blocks; run off the window's thread.
pub fn gather(b: &Backend, question: &str, within: &Within, cancel: &AtomicBool) -> Result<Pool> {
    #[cfg(feature = "semantic")]
    {
        let model = local_ai::semantic_enabled(&b.store)
            .then(|| local_ai::embed::embedder(&b.store).ok())
            .flatten();
        if let Some(model) = model {
            use local_ai::embed::Role;
            let embed = move |text: &str, query: bool| {
                model.embed(text, if query { Role::Query } else { Role::Passage })
            };
            let (words, period) = semantic::split_time(&b.store, question);
            return gather_with(b, &words, period, within, Some(&embed), cancel);
        }
    }
    let (words, period) = semantic::split_time(&b.store, question);
    gather_with(b, &words, period, within, None, cancel)
}

/// `gather` for `words` (the question without the time it names) within
/// `period`, with `embed` as the search model.
pub fn gather_with(
    b: &Backend,
    words: &str,
    period: Option<Period>,
    within: &Within,
    embed: Option<Embed>,
    cancel: &AtomicBool,
) -> Result<Pool> {
    let keywords = keywords(words);
    let letters = words.chars().filter(|c| c.is_alphanumeric()).count();
    let query = match embed {
        Some(embed) if letters >= 3 => embed(words, true).ok(),
        _ => None,
    };
    let hider = Hider::new(&b.store);
    let mut found = Vec::new();
    messages(
        b,
        &keywords,
        query.as_deref(),
        period,
        within,
        &hider,
        cancel,
        &mut found,
    )?;
    if cancel.load(Ordering::Relaxed) {
        return Err(Stopped.into());
    }
    events(b, &keywords, period, within, &hider, &mut found);
    if within.notes {
        notes(b, &keywords, &hider, &mut found);
    }
    if !within.private {
        found.retain(|p| !p.sensitive);
    }
    rank(&mut found, query.as_deref(), embed, cancel)?;
    Ok(Pool { passages: found })
}

/// Ranks `found`: the search model reads the best `EMBEDDED` by their
/// words and place, then every passage is scored and sorted, best first.
fn rank(
    found: &mut [Passage],
    query: Option<&[f32]>,
    embed: Option<Embed>,
    cancel: &AtomicBool,
) -> Result<()> {
    if let (Some(query), Some(embed)) = (query, embed) {
        let mut order: Vec<usize> = (0..found.len()).collect();
        order.sort_by(|&a, &b| {
            (found[b].words + found[b].prior).total_cmp(&(found[a].words + found[a].prior))
        });
        for i in order.into_iter().take(EMBEDDED) {
            if cancel.load(Ordering::Relaxed) {
                return Err(Stopped.into());
            }
            let p = &mut found[i];
            let text = format!("{}: {}", p.title, p.text);
            if let Ok(vector) = embed(&text, false) {
                p.similarity = Some(cosine(query, &vector));
            }
        }
    }
    for p in found.iter_mut() {
        let meaning = p
            .similarity
            .map_or(0., |s| (s - SIMILARITY_FLOOR).max(0.) * SIMILARITY_WEIGHT);
        // A passage holding none of the words and not close in meaning
        // (a message's other paragraphs, a neighbour found by meaning that
        // isn't near) counts little, whatever its message's place. An
        // event is here without the words only for the time named.
        let relevant = p.words > 0. || meaning > 0. || p.kind == SourceKind::Event;
        let prior = if relevant { p.prior } else { p.prior / 4. };
        p.score = p.words + meaning + prior;
    }
    found.sort_by(|a, b| b.score.total_cmp(&a.score).then(b.date.cmp(&a.date)));
    Ok(())
}

fn cosine(a: &[f32], b: &[f32]) -> f32 {
    let (mut dot, mut na, mut nb) = (0f32, 0f32, 0f32);
    for (x, y) in a.iter().zip(b) {
        dot += x * y;
        na += x * x;
        nb += y * y;
    }
    if na <= 0. || nb <= 0. {
        0.
    } else {
        dot / (na.sqrt() * nb.sqrt())
    }
}

/// What a message's age adds: a little for recent mail, which says how
/// things stand now.
fn recency(date: i64) -> f32 {
    let days = (chrono::Utc::now().timestamp() - date).max(0) as f32 / 86_400.;
    0.1 * (-days / 365.).exp()
}

/// The messages that may answer, read, as passages (their attachments'
/// too).
#[allow(clippy::too_many_arguments)]
fn messages(
    b: &Backend,
    keywords: &[String],
    query: Option<&[f32]>,
    period: Option<Period>,
    within: &Within,
    hider: &Hider,
    cancel: &AtomicBool,
    out: &mut Vec<Passage>,
) -> Result<()> {
    let store = &b.store;
    let near: Vec<(String, f32)> = match query {
        Some(q) => {
            let scope = semantic::Scope {
                accounts: None,
                listed: None,
                period,
            };
            semantic::nearest(store, q, &scope, SEMANTIC_CANDIDATES)?.ranked
        }
        None => Vec::new(),
    };
    let found = if keywords.is_empty() {
        Vec::new()
    } else {
        store.search_any_texts(keywords, KEYWORD_CANDIDATES)?
    };
    let mut ids: Vec<String> = near.iter().map(|(id, _)| id.clone()).collect();
    ids.extend(found.iter().cloned());
    let listed: HashMap<String, Mail> = store
        .summaries_by_ids(&ids)?
        .into_iter()
        .map(|m| (m.id.clone(), m))
        .collect();
    let wanted = |id: &str| {
        listed.get(id).is_some_and(|m| {
            !matches!(m.folder, Folder::Junk | Folder::Trash | Folder::Drafts)
                && period.is_none_or(|p| p.contains(m.date))
                && within.message(m)
        })
    };
    let near: Vec<(String, f32)> = near.into_iter().filter(|(id, _)| wanted(id)).collect();
    let found: Vec<String> = found.into_iter().filter(|id| wanted(id)).collect();
    let accounts: HashMap<String, Account> = store
        .accounts()?
        .into_iter()
        .map(|a| (a.id.clone(), a))
        .collect();
    let mut zero_access: HashMap<String, bool> = HashMap::new();
    let mut seen = HashSet::new();
    let mut read = 0;
    for (id, _) in semantic::fuse(&near, &found) {
        if read >= MESSAGES_READ {
            break;
        }
        if cancel.load(Ordering::Relaxed) {
            return Err(Stopped.into());
        }
        let Some(listed) = listed.get(&id) else {
            continue;
        };
        let once = if listed.message_id.is_empty() {
            id.clone()
        } else {
            listed.message_id.to_ascii_lowercase()
        };
        if !seen.insert(once) {
            continue;
        }
        let Some(m) = store.message(&id)? else {
            continue;
        };
        let account = accounts.get(&*m.account);
        let za = account.is_some_and(|a| {
            *zero_access
                .entry(a.id.clone())
                .or_insert_with(|| sources::zero_access(b, a))
        });
        let sensitive = sources::ciphertext(&m) || sources::keep_in_memory(b, &m, za);
        // Not read at all (nor counted among those read) where it can't
        // be given.
        if sensitive && !within.private {
            continue;
        }
        let prior = 0.3 / (1. + read as f32 / 4.) + recency(m.date);
        message_passages(&m, keywords, sensitive, prior, hider, out);
        // Attachments of mail encrypted end to end aren't decrypted for
        // this (a security key could ask for its PIN): its text alone.
        let end_to_end = sources::ciphertext(&m)
            || (!za
                && b.store
                    .raw(&m.id)
                    .ok()
                    .flatten()
                    .is_some_and(|raw| crate::manage::crypto::is_encrypted(&raw)));
        if read < ATTACHMENT_MESSAGES
            && !end_to_end
            && let Some(account) = account
        {
            attachment_passages(
                b, account, &m, keywords, sensitive, prior, hider, cancel, out,
            );
        }
        read += 1;
    }
    Ok(())
}

/// What a message is, for the model: who sent it, when, its subject.
fn message_header(m: &Mail, subject: &str) -> String {
    format!(
        "from {}, {}, subject \"{}\"",
        shown(&m.from, MAX_SHOWN),
        when(m.date, false),
        shown(subject, MAX_SHOWN)
    )
}

/// Who sent `m`, as shown: their name, else their address.
fn sender(m: &Mail) -> String {
    let name = if m.sender.trim().is_empty() {
        &m.from
    } else {
        &m.sender
    };
    shown(name, MAX_SHOWN)
}

/// `m`'s text (as other programs read it; its preview where it has none
/// here) as passages.
fn message_passages(
    m: &Mail,
    keywords: &[String],
    sensitive: bool,
    prior: f32,
    hider: &Hider,
    out: &mut Vec<Passage>,
) {
    let body = if sources::has_text(m) && !sources::ciphertext(m) {
        text::untrusted_body(m, text::Shape::Text, false).text
    } else {
        m.snippet.clone()
    };
    let (subject, body) = hider.hide(&m.subject, &body);
    let header = message_header(m, &subject);
    let title = shown(&subject, MAX_SHOWN);
    let target = Target::Message {
        account: m.account.to_string(),
        id: m.id.clone(),
        mailbox: m.mailbox(),
    };
    let mut pieces = passages(&body);
    if pieces.is_empty() {
        pieces.push(String::new());
    }
    for piece in pieces {
        let words = share_of_words(&format!("{subject}\n{piece}"), keywords);
        out.push(Passage {
            kind: SourceKind::Message,
            target: target.clone(),
            title: title.clone(),
            who: sender(m),
            date: m.date,
            header: header.clone(),
            text: piece,
            sensitive,
            words,
            similarity: None,
            prior,
            score: 0.,
        });
    }
}

/// The text of `m`'s readable attachments as passages: downloaded whole
/// already (nothing is fetched), each a PDF page by page.
#[allow(clippy::too_many_arguments)]
fn attachment_passages(
    b: &Backend,
    account: &Account,
    m: &Mail,
    keywords: &[String],
    sensitive: bool,
    prior: f32,
    hider: &Hider,
    cancel: &AtomicBool,
    out: &mut Vec<Passage>,
) {
    use crate::manage::{attachment_text, preview};
    if m.attachments().is_empty() || !b.store.has_raw(&m.id).unwrap_or(false) {
        return;
    }
    let bare = Arc::new(Mail {
        body: crate::manage::model::OptText::NONE,
        html: crate::manage::model::OptText::NONE,
        ..m.clone()
    });
    for (index, a) in m.attachments().iter().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            return;
        }
        let pdf = preview::kind(&a.mime, &a.name) == Some(preview::Kind::Pdf);
        let readable = pdf
            || attachment_text::is_text(&a.mime, &a.name)
            || attachment_text::is_document(&a.mime, &a.name);
        if !readable || a.size > preview::MAX_FILE {
            continue;
        }
        let Ok(bytes) = b.attachment(account, m, a.part) else {
            continue;
        };
        if bytes.len() > preview::MAX_FILE {
            continue;
        }
        let name = shown(&a.name, MAX_SHOWN);
        let header = |page: Option<usize>| {
            let page = page
                .map(|p| format!(", page {}", p + 1))
                .unwrap_or_default();
            format!(
                "\"{name}\"{page}, attached to an email from {}, {}, subject \"{}\"",
                shown(&m.from, MAX_SHOWN),
                when(m.date, false),
                shown(&m.subject, MAX_SHOWN)
            )
        };
        let pages: Vec<(Option<usize>, String)> = if pdf {
            pdf_pages(Arc::new(bytes), cancel)
        } else {
            let text = std::panic::catch_unwind(|| {
                attachment_text::part_text(&bytes, &a.mime, &a.name, None)
            })
            .unwrap_or_default();
            vec![(None, text)]
        };
        for (page, text) in pages {
            let (_, text) = hider.hide(&m.subject, &text);
            let target = Target::Attachment {
                mail: bare.clone(),
                index,
                page,
            };
            for piece in passages(&text) {
                let words = share_of_words(&format!("{name}\n{piece}"), keywords);
                out.push(Passage {
                    kind: SourceKind::Attachment,
                    target: target.clone(),
                    title: name.clone(),
                    who: sender(m),
                    date: m.date,
                    header: header(page),
                    text: piece,
                    sensitive,
                    words,
                    similarity: None,
                    prior: prior * 0.8,
                    score: 0.,
                });
            }
        }
    }
}

/// A PDF's pages' text, the first `PDF_PAGES`, read by the preview's
/// renderer (in a process of its own where it can be); none where it
/// can't be opened (a password).
fn pdf_pages(bytes: Arc<Vec<u8>>, cancel: &AtomicBool) -> Vec<(Option<usize>, String)> {
    use crate::manage::preview::pdf::Renderer;
    let Ok((mut renderer, info)) = Renderer::open(bytes) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for page in 0..info.count.min(PDF_PAGES) {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        if let Ok(text) = renderer.text(page)
            && !text.trim().is_empty()
        {
            out.push((Some(page), text));
        }
    }
    out
}

/// Whether calendar source `id`'s server keeps its items sealed (a
/// zero-access Pinal or a Proton account): kept in memory only.
fn zero_access_source(b: &Backend, id: &str) -> bool {
    b.in_calendar_source(id, || {
        b.calendar_server()
            .is_some_and(|s| !s.proton_account.is_empty() || !s.pinal_account.is_empty())
    })
}

/// Events holding the question's words, or within the time it names, as
/// passages: each at its time within that, else the next (or last) one.
fn events(
    b: &Backend,
    keywords: &[String],
    period: Option<Period>,
    within: &Within,
    hider: &Hider,
    out: &mut Vec<Passage>,
) {
    if keywords.is_empty() && period.is_none() {
        return;
    }
    // Each calendar's name, and whether its source keeps it sealed.
    let mut calendars: HashMap<String, (String, bool)> = HashMap::new();
    for id in b.calendar_source_ids() {
        let sealed = zero_access_source(b, &id);
        for c in b.in_calendar_source(&id, || b.calendars()) {
            calendars.insert(c.href.clone(), (c.name.clone(), sealed));
        }
    }
    let now = chrono::Utc::now().timestamp();
    let (from, to) = match period {
        Some(p) => (p.start, p.end),
        None => (now - EVENT_WINDOW, now + EVENT_WINDOW),
    };
    let events = b.cached_events();
    let mut seen = HashSet::new();
    for s in events.iter().take(MOST_EVENTS) {
        let e = &s.event;
        if e.task || e.cancelled || !within.calendar(&s.calendar) {
            continue;
        }
        if !e.uid.is_empty() && !seen.insert((e.uid.clone(), e.start)) {
            continue;
        }
        let (summary, description) = hider.hide(&e.summary, &e.description);
        let words = share_of_words(
            &format!("{summary}\n{}\n{description}", e.location),
            keywords,
        );
        if words == 0. && period.is_none() {
            continue;
        }
        let repeats = !e.recurrence.trim().is_empty() || !e.rdates.is_empty();
        let times = if repeats || period.is_some() {
            crate::sync::ical::occurrences(e, &s.overrides, from, to)
        } else {
            vec![e.clone()]
        };
        let at = times
            .iter()
            .find(|o| o.end >= now)
            .or(times.last())
            .cloned();
        let Some(o) = at else {
            continue;
        };
        if period.is_some_and(|p| !(o.start < p.end && o.end > p.start)) {
            continue;
        }
        let (calendar, sealed) = calendars.get(&s.calendar).cloned().unwrap_or_default();
        let title = shown(&summary, MAX_SHOWN);
        let mut header = format!("\"{title}\", {}", when(o.start, o.all_day));
        if !o.all_day && o.end > o.start {
            header.push_str(&format!(" to {}", when(o.end, false)));
        }
        if !calendar.is_empty() {
            header.push_str(&format!(", calendar \"{}\"", shown(&calendar, MAX_SHOWN)));
        }
        if !e.location.trim().is_empty() {
            header.push_str(&format!(", at {}", shown(&e.location, MAX_SHOWN)));
        }
        if repeats {
            header.push_str(", repeating");
        }
        let text: String = text::clean(&description)
            .split_whitespace()
            .take(PASSAGE_WORDS * 2)
            .collect::<Vec<_>>()
            .join(" ");
        out.push(Passage {
            kind: SourceKind::Event,
            target: Target::Event {
                uid: e.uid.clone(),
                start: o.start,
                all_day: o.all_day,
                occurrence: repeats.then(|| o.recurrence_id.unwrap_or(o.start)),
            },
            title,
            who: shown(&calendar, MAX_SHOWN),
            date: o.start,
            header,
            text,
            sensitive: sealed,
            words,
            similarity: None,
            prior: if words == 0. { IN_PERIOD } else { 0. },
            score: 0.,
        });
    }
}

/// Notes holding the question's words, as passages.
fn notes(b: &Backend, keywords: &[String], hider: &Hider, out: &mut Vec<Passage>) {
    if keywords.is_empty() {
        return;
    }
    let mut notebooks: HashMap<String, (String, bool)> = HashMap::new();
    for note in b.user_notes(None).into_iter().take(MOST_EVENTS) {
        let (title, body) = hider.hide(&note.title(), &note.journal.description);
        let tags = note.journal.categories.join(" ");
        let all = format!("{title}\n{tags}\n{body}");
        if share_of_words(&all, keywords) == 0. {
            continue;
        }
        let (notebook, sealed) = notebooks
            .entry(note.notebook.clone())
            .or_insert_with(|| match b.notebook(&note.notebook) {
                Some(nb) => {
                    let sealed = !nb.local() && zero_access_source(b, &nb.source);
                    (shown(&nb.name, MAX_SHOWN), sealed)
                }
                None => (String::new(), false),
            })
            .clone();
        let title = shown(&title, MAX_SHOWN);
        let date = note.changed();
        let header = format!(
            "\"{title}\" in notebook \"{notebook}\", last changed {}",
            when(date, false)
        );
        let target = Target::Note {
            notebook: note.notebook.clone(),
            uid: note.uid().to_owned(),
        };
        let mut pieces = passages(&body);
        if pieces.is_empty() {
            pieces.push(String::new());
        }
        for piece in pieces {
            let words = share_of_words(&format!("{title}\n{tags}\n{piece}"), keywords);
            out.push(Passage {
                kind: SourceKind::Note,
                target: target.clone(),
                title: title.clone(),
                who: notebook.clone(),
                date,
                header: header.clone(),
                text: piece,
                sensitive: sealed,
                words,
                similarity: None,
                prior: recency(date),
                score: 0.,
            });
        }
    }
}

/// The sources a model with `budget` is given from `pool`: the best
/// passages that fit, `PARTS` at most from one source (joined), nothing
/// kept in memory only unless `on_device`; numbered by date, oldest first.
pub fn select(pool: &Pool, budget: &super::Budget, on_device: bool) -> Vec<Source> {
    struct Chosen {
        key: String,
        source: Source,
        parts: usize,
        tokens: usize,
    }
    let mut chosen: Vec<Chosen> = Vec::new();
    let mut total = 0;
    for p in &pool.passages {
        if p.score < MIN_SCORE || (p.sensitive && !on_device) {
            continue;
        }
        let piece = text::cut_to_tokens(&p.text, budget.per_source);
        let tokens = text::estimate_tokens(&piece);
        let key = p.target.key();
        if let Some(c) = chosen.iter_mut().find(|c| c.key == key) {
            if c.parts >= PARTS
                || c.tokens + tokens > budget.per_source
                || total + tokens > budget.sources
            {
                continue;
            }
            c.source.text.push_str("\n…\n");
            c.source.text.push_str(&piece);
            c.parts += 1;
            c.tokens += tokens;
            total += tokens;
            continue;
        }
        let header_tokens = text::estimate_tokens(&p.header) + 24;
        if chosen.len() >= budget.most_sources || total + tokens + header_tokens > budget.sources {
            continue;
        }
        total += tokens + header_tokens;
        chosen.push(Chosen {
            key,
            parts: 1,
            tokens,
            source: Source {
                number: 0,
                kind: p.kind,
                target: p.target.clone(),
                title: p.title.clone(),
                who: p.who.clone(),
                date: p.date,
                header: p.header.clone(),
                text: piece,
            },
        });
    }
    let mut out: Vec<Source> = chosen.into_iter().map(|c| c.source).collect();
    out.sort_by_key(|s| s.date);
    for (i, s) in out.iter_mut().enumerate() {
        s.number = i + 1;
    }
    out
}

#[cfg(test)]
#[path = "retrieve_tests.rs"]
mod tests;
