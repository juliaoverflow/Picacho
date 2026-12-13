//! Searching mail by meaning beside the full-text index: a hybrid search.
//! Typing "flight confirmation from last autumn" finds the airline's
//! "Your booking is confirmed" of October, though it says neither
//! "flight" nor "confirmation" nor "autumn".
//!
//! - Each message's subject and text (what the full-text index reads,
//!   `passage`) becomes a vector of its meaning, made by the search model
//!   on the device (`local_ai::embed`, multilingual-e5-small) a batch at a
//!   time in the background (`index_pass`), and kept in the store, 8 bits a
//!   number (`encode`; `store_vectors.rs`).
//! - A search's words are read for when the mail came (`period`: "last
//!   autumn", "in March"), and the rest become the query's vector. The
//!   nearest messages within that time and the listed mail (`Scope`) are
//!   found by scanning the vectors (`nearest`, which measures how close the
//!   scope's mail is on the whole too), and the full-text index ranks the
//!   messages holding any of the words (`Store::search_any_texts`).
//! - The two rankings are fused (reciprocal rank fusion, `fuse`), and a
//!   message is let in only where it is clearly close in meaning: within
//!   `SPREAD` of the closest, and standing out from the rest of the mail
//!   looked through by `MIN_Z` standard deviations (`LEXICAL_Z` fewer where
//!   the full-text index found its words too). Sentence embeddings score
//!   every pair of texts high (e5: 0.75 to 0.9), so how far a message stands
//!   out says more than its score; where too little mail was looked
//!   through to tell (`MIN_SCANNED`), `MIN_SIMILARITY` decides instead. At
//!   most `ADMITTED` come in, the best fused first (`search`).
//!
//! What it finds is added to what the words and operators find
//! (`search::TextHits::add_similar`), and must still match the search's
//! operators (`from:`, `in:`…). The model never sees anything that isn't
//! in the database already, and nothing leaves the device.
// Without the search model (the `semantic` feature) only `turn_off` and
// the stand-ins below are reached.
#![cfg_attr(not(feature = "semantic"), allow(dead_code))]
pub mod period;

use crate::manage::store::Store;
use anyhow::Result;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// The vectors' version: which model wrote them from which text. Vectors
/// of another are made again (`index_pass`).
pub const MODEL: i64 = 1;
/// The most of a message's text made into its vector, in characters
/// (the model reads its first 256 tokens anyway).
pub const PASSAGE_CHARS: usize = 2_000;
/// Messages read a batch at a time (each a few tens of milliseconds).
pub const BATCH: usize = 16;
/// The closest messages considered, and the full-text index's best.
const CANDIDATES: usize = 200;
/// Messages let in at most.
pub const ADMITTED: usize = 50;
/// How many standard deviations above the mean of the mail looked through
/// a message must be. On everyday mail, e5's closest message on the
/// subject searched for stands 2.3 to 4.2 above, the closest on another
/// below 2 (`real_hybrid_search_finds_what_is_meant`).
pub const MIN_Z: f32 = 2.0;
/// How many fewer for a message whose words the full-text index found too.
pub const LEXICAL_Z: f32 = 0.5;
/// The fewest messages looked through for `MIN_Z` to tell.
pub const MIN_SCANNED: usize = 30;
/// How close a message must be where too few were looked through to tell
/// (cosine similarity), and at least in any case (`FLOOR`). With e5, a
/// short query and a passage on another subject score about 0.75, one on
/// its subject 0.8 and more (`embed_tests.rs`'s `real_e5_tells_meanings_apart`).
pub const MIN_SIMILARITY: f32 = 0.80;
pub const FLOOR: f32 = 0.78;
/// How far below the closest message another may be.
pub const SPREAD: f32 = 0.04;
/// How much lower a message whose words the full-text index found too may
/// be, where `MIN_SIMILARITY` decides.
pub const LEXICAL_SLACK: f32 = 0.015;
/// Reciprocal rank fusion's constant.
const RRF_K: f64 = 60.;
/// The fewest letters worth searching by meaning.
const MIN_LETTERS: usize = 3;
/// The longest query read, in characters.
const QUERY_CHARS: usize = 512;

/// The text a message's vector is made from: its subject, a colon, then
/// its text (set apart so, e5 tells what a message is about best), without
/// quoted lines (another message's), white space runs as one space, at
/// most `PASSAGE_CHARS`. Mail still encrypted (an armored body) gives its
/// subject alone.
pub fn passage(subject: &str, text: &str) -> String {
    /// Words added within `PASSAGE_CHARS`, never one cut in half.
    struct Out {
        text: String,
        chars: usize,
    }
    impl Out {
        /// Adds `word` after `gap` (a space, or ": " after the subject);
        /// false once it doesn't fit.
        fn push(&mut self, gap: &str, word: &str) -> bool {
            let gap = if self.text.is_empty() { "" } else { gap };
            let n = gap.chars().count() + word.chars().count();
            if self.chars + n > PASSAGE_CHARS {
                return false;
            }
            self.text.push_str(gap);
            self.text.push_str(word);
            self.chars += n;
            true
        }
    }
    let mut out = Out {
        text: String::with_capacity(PASSAGE_CHARS.min(subject.len() + text.len() + 2)),
        chars: 0,
    };
    for word in subject.split_whitespace() {
        if !out.push(" ", word) {
            return out.text;
        }
    }
    if text.contains("-----BEGIN PGP MESSAGE-----") {
        return out.text;
    }
    let mut gap = ": ";
    for line in text.lines() {
        let line = line.trim_start();
        if line.starts_with('>') {
            continue;
        }
        for word in line
            .split(|c: char| c.is_whitespace() || c.is_control())
            .filter(|w| !w.is_empty())
        {
            if !out.push(gap, word) {
                return out.text;
            }
            gap = " ";
        }
    }
    out.text
}

/// A vector kept in 8 bits a number: its largest magnitude as an f32
/// (little-endian), then each number as a signed byte of it. Empty for
/// an empty vector (a message with nothing to read).
pub fn encode(vector: &[f32]) -> Vec<u8> {
    if vector.is_empty() {
        return Vec::new();
    }
    let largest = vector
        .iter()
        .filter(|v| v.is_finite())
        .fold(0f32, |m, v| m.max(v.abs()));
    let scale = if largest > 0. { largest / 127. } else { 1. };
    let mut out = Vec::with_capacity(4 + vector.len());
    out.extend(scale.to_le_bytes());
    for v in vector {
        let q = if v.is_finite() {
            (v / scale).round().clamp(-127., 127.) as i8
        } else {
            0
        };
        out.push(q as u8);
    }
    out
}

/// The cosine similarity of `query` (length one) and the kept `vector`
/// (`encode`), or `None` where it isn't one of `query`'s length.
pub fn similarity(query: &[f32], vector: &[u8]) -> Option<f32> {
    let (scale, values) = vector.split_first_chunk::<4>()?;
    if values.len() != query.len() || query.is_empty() {
        return None;
    }
    let scale = f32::from_le_bytes(*scale);
    if !scale.is_finite() || scale <= 0. {
        return None;
    }
    let mut dot = 0f32;
    let mut norm = 0f32;
    for (q, &v) in query.iter().zip(values) {
        let v = f32::from(v as i8);
        dot += q * v;
        norm += v * v;
    }
    // Quantizing moved the vector off length one: measured again.
    (norm > 0.).then(|| dot / norm.sqrt())
}

/// Where a search by meaning looks: the accounts shown (all, without),
/// the messages listed (all, without), and when they came.
#[derive(Clone, Debug, Default)]
pub struct Scope {
    pub accounts: Option<HashSet<String>>,
    pub listed: Option<Arc<HashSet<String>>>,
    pub period: Option<period::Period>,
}

impl Scope {
    fn admits(&self, id: &str, account: &str) -> bool {
        self.accounts.as_ref().is_none_or(|a| a.contains(account))
            && self.listed.as_ref().is_none_or(|l| l.contains(id))
    }
}

/// The messages closest to a query, and how close the mail looked through
/// was on the whole (for telling which stand out, `admit`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Nearest {
    /// The closest, closest first, with their cosine similarity.
    pub ranked: Vec<(String, f32)>,
    /// How many messages were looked through, their similarities' mean
    /// and standard deviation.
    pub scanned: usize,
    pub mean: f32,
    pub deviation: f32,
}

impl Nearest {
    /// How many standard deviations above the mean `score` is, where
    /// enough mail was looked through to tell (`MIN_SCANNED`).
    fn z(&self, score: f32) -> Option<f32> {
        (self.scanned >= MIN_SCANNED && self.deviation > 1e-6)
            .then(|| (score - self.mean) / self.deviation)
    }
}

/// The `limit` messages within `scope` closest to `query` (a vector of
/// length one), closest first, with their similarity, and how close all
/// of the scope's mail was, whenever it came (Welford's running mean and
/// variance: a period narrows what is found, not what it must stand out
/// from, which a few weeks' mail would tell poorly). Scans the vectors a
/// row at a time, keeping only the best.
pub fn nearest(store: &Store, query: &[f32], scope: &Scope, limit: usize) -> Result<Nearest> {
    // The worst kept first: a min-heap by similarity.
    #[derive(PartialEq)]
    struct Kept(f32, String);
    impl Eq for Kept {}
    impl PartialOrd for Kept {
        fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
            Some(self.cmp(other))
        }
    }
    impl Ord for Kept {
        fn cmp(&self, other: &Self) -> std::cmp::Ordering {
            other
                .0
                .total_cmp(&self.0)
                .then_with(|| self.1.cmp(&other.1))
        }
    }
    let mut heap: std::collections::BinaryHeap<Kept> = std::collections::BinaryHeap::new();
    let (mut scanned, mut mean, mut m2) = (0usize, 0f64, 0f64);
    store.each_vector(MODEL, &mut |id, account, date, vector| {
        if !scope.admits(id, account) {
            return;
        }
        let Some(score) = similarity(query, vector) else {
            return;
        };
        scanned += 1;
        let delta = f64::from(score) - mean;
        mean += delta / scanned as f64;
        m2 += delta * (f64::from(score) - mean);
        if limit == 0 || scope.period.is_some_and(|p| !p.contains(date)) {
            return;
        }
        if heap.len() < limit {
            heap.push(Kept(score, id.to_owned()));
        } else if heap.peek().is_some_and(|worst| score > worst.0) {
            heap.pop();
            heap.push(Kept(score, id.to_owned()));
        }
    })?;
    let mut ranked: Vec<(String, f32)> = heap.into_iter().map(|k| (k.1, k.0)).collect();
    ranked.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let deviation = if scanned > 1 {
        (m2 / scanned as f64).sqrt()
    } else {
        0.
    };
    Ok(Nearest {
        ranked,
        scanned,
        mean: mean as f32,
        deviation: deviation as f32,
    })
}

/// Reciprocal rank fusion of the closest messages (`semantic`, closest
/// first) and the full-text index's best (`keyword`, best first): each
/// message's score is the sum over the lists it is in of 1 / (k + rank).
/// Best first; ties by id.
pub fn fuse(semantic: &[(String, f32)], keyword: &[String]) -> Vec<(String, f64)> {
    let mut scores: HashMap<&str, f64> = HashMap::new();
    for (rank, (id, _)) in semantic.iter().enumerate() {
        *scores.entry(id).or_default() += 1. / (RRF_K + rank as f64 + 1.);
    }
    for (rank, id) in keyword.iter().enumerate() {
        *scores.entry(id).or_default() += 1. / (RRF_K + rank as f64 + 1.);
    }
    let mut out: Vec<(String, f64)> = scores
        .into_iter()
        .map(|(id, s)| (id.to_owned(), s))
        .collect();
    out.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    out
}

/// Which of the closest messages come in (`near`; `keyword`, the
/// full-text index's best): ranked by `fuse`, clearly close (within
/// `SPREAD` of the closest, above `FLOOR`, and `MIN_Z` above the mail
/// looked through, `LEXICAL_Z` less where the full-text index found its
/// words too; or, where too little was looked through to tell, above
/// `MIN_SIMILARITY`, `LEXICAL_SLACK` less), at most `ADMITTED`. A message
/// the full-text index found but that isn't close in meaning stays out:
/// the words and operators decide on it.
pub fn admit(near: &Nearest, keyword: &[String]) -> Vec<String> {
    let Some(best) = near.ranked.first().map(|(_, s)| *s) else {
        return Vec::new();
    };
    let similar: HashMap<&str, f32> = near
        .ranked
        .iter()
        .map(|(id, s)| (id.as_str(), *s))
        .collect();
    let found: HashSet<&str> = keyword.iter().map(String::as_str).collect();
    let close = |score: f32, found: bool| {
        let slack = if found { LEXICAL_SLACK } else { 0. };
        if score < best - SPREAD - slack || score < FLOOR {
            return false;
        }
        match near.z(score) {
            Some(z) => z >= MIN_Z - if found { LEXICAL_Z } else { 0. },
            None => score >= MIN_SIMILARITY - slack,
        }
    };
    fuse(&near.ranked, keyword)
        .into_iter()
        .filter(|(id, _)| {
            similar
                .get(id.as_str())
                .is_some_and(|&s| close(s, found.contains(id.as_str())))
        })
        .take(ADMITTED)
        .map(|(id, _)| id)
        .collect()
}

/// Words too common to rank by in the full-text side.
const STOPWORDS: &[&str] = &[
    "a", "about", "an", "and", "any", "are", "as", "at", "be", "by", "for", "from", "has", "have",
    "i", "in", "is", "it", "me", "my", "of", "on", "or", "our", "that", "the", "their", "this",
    "to", "was", "we", "were", "what", "when", "where", "which", "who", "with", "you", "your",
];

/// The words of `text` worth ranking by in the full-text index: three
/// letters or more, not `STOPWORDS`, each once.
pub fn keywords(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for word in text.split(|c: char| !c.is_alphanumeric()) {
        let lower = word.to_lowercase();
        if lower.chars().count() >= MIN_LETTERS
            && !STOPWORDS.contains(&lower.as_str())
            && !out.contains(&lower)
        {
            out.push(lower);
        }
    }
    out
}

/// What a search by meaning found.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Found {
    /// The messages that come in, best first.
    pub ids: Vec<String>,
    /// The time the search named, if any.
    pub period: Option<period::Period>,
}

/// Searches by meaning for `query` (the search's words, without its
/// operators) within `scope`, `now` reading the time it names: the
/// messages `admit` lets in. `embed` turns the query into its vector
/// (`embed::Role::Query`). Nothing where the query has too few letters.
pub fn search<Tz: chrono::TimeZone>(
    store: &Store,
    query: &str,
    now: &chrono::DateTime<Tz>,
    mut scope: Scope,
    reader: &period::Reader,
    embed: impl FnOnce(&str) -> Result<Vec<f32>>,
) -> Result<Found> {
    let query: String = query.chars().take(QUERY_CHARS).collect();
    let (text, period) = period::split_with(&query, now, reader);
    scope.period = period.or(scope.period);
    let letters = text.chars().filter(|c| c.is_alphanumeric()).count();
    if letters < MIN_LETTERS {
        return Ok(Found {
            ids: Vec::new(),
            period,
        });
    }
    let vector = embed(&text)?;
    let near = nearest(store, &vector, &scope, CANDIDATES)?;
    if near.ranked.is_empty() {
        return Ok(Found {
            ids: Vec::new(),
            period,
        });
    }
    // The full-text side, within the same scope: only the messages it
    // ranks among those close in meaning matter to `admit`.
    let close: HashSet<&str> = near.ranked.iter().map(|(id, _)| id.as_str()).collect();
    let keyword: Vec<String> = store
        .search_any_texts(&keywords(&text), CANDIDATES * 10)?
        .into_iter()
        .filter(|id| close.contains(id.as_str()))
        .collect();
    Ok(Found {
        ids: admit(&near, &keyword),
        period,
    })
}

/// Where a pass making vectors has got to: the date and id of the last
/// message it read (newest first), none before the first.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cursor(Option<(i64, String)>);

/// Makes vectors for up to `batch` messages that have none of `MODEL`,
/// newest first from where `at` has got to, with `embed`
/// (`embed::Role::Passage`), and moves `at` past them. Returns how many
/// were read; 0 once every message past `at` has one. Stops between
/// messages once `cancel` is raised, keeping what was made. A message
/// `embed` fails on gets an empty vector (nothing to find it by), not
/// asked for again until it changes. Mail arriving during a pass is newer
/// than where it is: the next pass (`display::semantic`) reads it.
pub fn index_pass(
    store: &Store,
    at: &mut Cursor,
    batch: usize,
    cancel: &AtomicBool,
    embed: &mut dyn FnMut(&str) -> Result<Vec<f32>>,
) -> Result<usize> {
    let before = at.0.as_ref().map(|(date, id)| (*date, id.as_str()));
    let wanted = store.vectors_wanted(before, MODEL, batch)?;
    if wanted.is_empty() {
        return Ok(0);
    }
    let mut made = Vec::with_capacity(wanted.len());
    for source in &wanted {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        let text = passage(&source.subject, &source.text);
        let vector = if text.is_empty() {
            Vec::new()
        } else {
            embed(&text).map(|v| encode(&v)).unwrap_or_default()
        };
        made.push((source.id.clone(), vector));
    }
    let read = made.len();
    store.save_vectors(MODEL, &made)?;
    if let Some(last) = read.checked_sub(1).map(|i| &wanted[i]) {
        at.0 = Some((last.date, last.id.clone()));
    }
    Ok(read)
}

/// Whether Picacho was built with the search model (the `semantic`
/// feature).
pub const AVAILABLE: bool = cfg!(feature = "semantic");

/// `index_pass` with the installed search model, `BATCH` messages at a
/// time (loading the model first, once). Blocks; run off the window's
/// thread.
#[cfg(feature = "semantic")]
pub fn index_with_model(store: &Store, at: &mut Cursor, cancel: &AtomicBool) -> Result<usize> {
    use crate::manage::local_ai::embed::{self, Role};
    // The model (and its tokenizer, ~150 MB) is loaded only when there is
    // a message to read: most passes find none.
    let before = at.0.as_ref().map(|(date, id)| (*date, id.as_str()));
    if store.vectors_wanted(before, MODEL, 1)?.is_empty() {
        return Ok(0);
    }
    let model = embed::embedder(store)?;
    index_pass(store, at, BATCH, cancel, &mut |text| {
        model.embed(text, Role::Passage)
    })
}
#[cfg(not(feature = "semantic"))]
pub fn index_with_model(_: &Store, _: &mut Cursor, _: &AtomicBool) -> Result<usize> {
    Ok(0)
}

/// `search` with the installed search model, as of now in this computer's
/// time zone and hemisphere, the time it names read in any language the
/// date model reads where it is installed (`local_ai::when_labeller`).
/// Blocks; run off the window's thread.
#[cfg(feature = "semantic")]
pub fn search_with_model(store: &Store, query: &str, scope: Scope) -> Result<Found> {
    use crate::manage::local_ai::embed::{self, Role};
    let dates = crate::manage::local_ai::when_labeller(store);
    let label = |text: &str| -> Vec<period::Labelled> {
        dates
            .as_ref()
            .map_or_else(Vec::new, |parser| labels(parser, text))
    };
    let reader = period::Reader {
        hemisphere: period::Hemisphere::here(),
        labeller: dates.is_some().then_some(&label as &period::Labeller),
    };
    search(
        store,
        query,
        &chrono::Local::now(),
        scope,
        &reader,
        |text| embed::embedder(store)?.embed(text, Role::Query),
    )
}

/// `query`'s words without the time they name, and that time, read as
/// `search_with_model` reads them: as of now in this computer's time zone
/// and hemisphere, in any language the date model reads where it is
/// installed. Asking Your Inbox reads questions this way.
pub fn split_time(store: &Store, query: &str) -> (String, Option<period::Period>) {
    let dates = crate::manage::local_ai::when_labeller(store);
    let label = |text: &str| -> Vec<period::Labelled> {
        dates
            .as_ref()
            .map_or_else(Vec::new, |parser| labels(parser, text))
    };
    let reader = period::Reader {
        hemisphere: period::Hemisphere::here(),
        labeller: dates.is_some().then_some(&label as &period::Labeller),
    };
    let query: String = query.chars().take(QUERY_CHARS).collect();
    period::split_with(&query, &chrono::Local::now(), &reader)
}

/// The date model's labels for `text`, as the period reader takes them.
fn labels(parser: &crate::manage::local_ai::when::Parser, text: &str) -> Vec<period::Labelled> {
    parser
        .label(text)
        .into_iter()
        .map(|(token, label, _)| period::Labelled {
            start: token.start,
            end: token.end,
            text: token.text,
            label,
        })
        .collect()
}
#[cfg(not(feature = "semantic"))]
pub fn search_with_model(_: &Store, _: &str, _: Scope) -> Result<Found> {
    Ok(Found::default())
}

/// Turns searching by meaning off: forgets every vector and lets the model
/// go. Its model is deleted by `local_ai`'s switches.
pub fn turn_off(store: &Store) -> Result<()> {
    #[cfg(feature = "semantic")]
    crate::manage::local_ai::embed::unload();
    store.forget_vectors()
}

#[cfg(test)]
#[path = "semantic_tests.rs"]
mod tests;
