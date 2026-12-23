//! Turning text into vectors whose closeness is closeness of meaning, for
//! searching mail by what it's about (`manage::semantic`): Microsoft's
//! multilingual-e5-small (`local_ai::SEARCH`; the `semantic` feature), a
//! 12-layer BERT of 118 million weights, in 8 bits, run on the device.
//!
//! The network is `net` (candle, on the CPU); its tokenizer is read from
//! the same GGUF file: XLM-RoBERTa's SentencePiece unigram model, its
//! pieces and their scores, built as a `tokenizers` Unigram with NFKC
//! normalization and SentencePiece's word boundaries (`▁`). Each text is
//! read as E5 was trained: "query: " before what is searched for,
//! "passage: " before what is searched (`Role`), `<s>` and `</s>` around.
//!
//! Mail is untrusted, so the file's control pieces (`<s>`, `</s>`…) never
//! come out of text: they score below every other piece, and a text is cut
//! to `Role::tokens` before it reaches the network. Nothing it reads can do
//! more than move its vector.
//!
//! The model (130 MB on disk, about as much in memory) is loaded on first
//! use and let go once unused for `IDLE`, or when it is deleted (`unload`).
pub mod net;

use crate::manage::store::Store;
use anyhow::{Context, Result, ensure};
use candle_core::quantized::gguf_file;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;
use tokenizers::Tokenizer;
use tokenizers::models::unigram::Unigram;
use tokenizers::normalizers::unicode::NFKC;
use tokenizers::pre_tokenizers::metaspace::{Metaspace, PrependScheme};
use web_time::Instant;

/// How long the model stays loaded unused.
const IDLE: Duration = Duration::from_secs(120);
/// How often the idle model is looked at.
const IDLE_CHECK: Duration = Duration::from_secs(15);
/// The most of a text tokenized, in bytes: far more than `Role::tokens`
/// pieces take, so nothing is lost, and a hostile text costs no more.
const TEXT_BYTES: usize = 16 * 1024;
/// The most pieces a vocabulary may have.
const MOST_PIECES: usize = 1 << 20;

/// What a text is to the search: what is looked for, or what is looked in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Query,
    Passage,
}

impl Role {
    /// What E5 reads before the text.
    fn prefix(self) -> &'static str {
        match self {
            Role::Query => "query: ",
            Role::Passage => "passage: ",
        }
    }
    /// The most tokens read, `<s>` and `</s>` included: a search's words
    /// are few; of a message, its subject and first paragraphs say what
    /// it's about, and each token more costs time on every message.
    pub fn tokens(self) -> usize {
        match self {
            Role::Query => 64,
            Role::Passage => 256,
        }
    }
}

/// A loaded model and its tokenizer.
pub struct Embedder {
    net: net::Bert,
    tokenizer: Tokenizer,
    bos: u32,
    eos: u32,
}

impl Embedder {
    /// The model in the GGUF file at `path`.
    pub fn load(path: &Path) -> Result<Embedder> {
        // Its weights stay in the file, mapped (`mapped`).
        let (mut file, content) = crate::manage::local_ai::mapped::Gguf::open(path)?;
        let (tokenizer, bos, eos) = tokenizer(&content)?;
        let net = net::Bert::load(&content, &mut file)?;
        ensure!(
            tokenizer.get_vocab_size(false) <= net.config().vocab,
            "the tokenizer has more pieces than the model"
        );
        Ok(Embedder {
            net,
            tokenizer,
            bos,
            eos,
        })
    }

    /// The vector's length.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn dimensions(&self) -> usize {
        self.net.config().hidden
    }

    /// The tokens the network reads for `text` as `role`: `<s>`, the
    /// prefix and the text, cut to fit, `</s>`.
    pub fn tokens(&self, text: &str, role: Role) -> Result<Vec<u32>> {
        let text = prepare(text);
        let encoding = self
            .tokenizer
            .encode(format!("{}{text}", role.prefix()), false)
            .map_err(anyhow::Error::msg)?;
        let most = role.tokens().min(self.net.config().positions) - 2;
        let mut ids = Vec::with_capacity(most + 2);
        ids.push(self.bos);
        ids.extend(encoding.get_ids().iter().take(most));
        ids.push(self.eos);
        Ok(ids)
    }

    /// The vector of `text` as `role`: `dimensions` numbers, length one.
    pub fn embed(&self, text: &str, role: Role) -> Result<Vec<f32>> {
        let ids = self.tokens(text, role)?;
        Ok(self.net.embed(&ids)?)
    }
}

/// `text` as the tokenizer reads it: at most `TEXT_BYTES` (on a character
/// boundary), without control characters, its runs of white space one
/// space (as XLM-RoBERTa's normalizer leaves them).
fn prepare(text: &str) -> String {
    let mut end = text.len().min(TEXT_BYTES);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    let mut out = String::with_capacity(end);
    let mut space = false;
    for ch in text[..end].chars() {
        if ch.is_whitespace() || ch.is_control() {
            space = !out.is_empty();
            continue;
        }
        if space {
            out.push(' ');
            space = false;
        }
        out.push(ch);
    }
    out
}

/// The tokenizer the GGUF metadata describes (a SentencePiece unigram
/// model: `tokenizer.ggml.tokens`, `scores` and `token_type`), and its
/// `<s>` and `</s>`.
fn tokenizer(content: &gguf_file::Content) -> Result<(Tokenizer, u32, u32)> {
    let get = |key: &str| {
        content
            .metadata
            .get(key)
            .with_context(|| format!("the model names no {key}"))
    };
    let pieces = get("tokenizer.ggml.tokens")?.to_vec()?;
    let scores = get("tokenizer.ggml.scores")?.to_vec()?;
    ensure!(
        !pieces.is_empty() && pieces.len() <= MOST_PIECES && scores.len() == pieces.len(),
        "the tokenizer's pieces don't match their scores"
    );
    let types = match content.metadata.get("tokenizer.ggml.token_type") {
        Some(v) => {
            let types = v.to_vec()?;
            ensure!(
                types.len() == pieces.len(),
                "the tokenizer's types don't match"
            );
            types
                .iter()
                .map(|t| t.to_i32())
                .collect::<Result<Vec<_>, _>>()?
        }
        None => vec![1; pieces.len()],
    };
    let id = |key: &str| -> Result<u32> {
        let id = get(key)?.to_u32()?;
        ensure!(
            (id as usize) < pieces.len(),
            "{key} is outside the vocabulary"
        );
        Ok(id)
    };
    let bos = id("tokenizer.ggml.bos_token_id")?;
    let eos = id("tokenizer.ggml.eos_token_id")?;
    let unk =
        id("tokenizer.ggml.unknown_token_id").or_else(|_| id("tokenizer.ggml.unk_token_id"))?;
    let mut vocab = Vec::with_capacity(pieces.len());
    let mut text_pieces = 0;
    for (id, ((piece, score), &kind)) in pieces
        .iter()
        .zip(scores.iter())
        .zip(types.iter())
        .enumerate()
    {
        let score = f64::from(score.to_f32()?);
        ensure!(score.is_finite(), "the tokenizer's scores aren't numbers");
        // Normal pieces (1) and user-defined ones (4) come out of text.
        // Control, unknown and unused ones never do: each is named by
        // what text can't hold (`prepare` leaves no control characters),
        // keeping its place in the vocabulary.
        let piece = if matches!(kind, 1 | 4) {
            text_pieces += 1;
            piece.to_string()?.clone()
        } else {
            format!("\u{0}{id}")
        };
        vocab.push((piece, score));
    }
    ensure!(text_pieces > 0, "the tokenizer has no pieces of text");
    let model = Unigram::from(vocab, Some(unk as usize), false)
        .map_err(|e| anyhow::anyhow!("the tokenizer won't load: {e}"))?;
    let mut tokenizer = Tokenizer::new(model);
    tokenizer
        .with_normalizer(Some(NFKC))
        .map_err(anyhow::Error::msg)?;
    tokenizer.with_pre_tokenizer(Some(Metaspace::new('▁', PrependScheme::Always, true)));
    Ok((tokenizer, bos, eos))
}

/// The model loaded, the file it came from, and when it was last used.
struct Loaded {
    embedder: Arc<Embedder>,
    path: PathBuf,
    used: Instant,
}

static LOADED: Mutex<Option<Loaded>> = Mutex::new(None);
/// Whether a thread is watching for the model to go unused.
static WATCHING: AtomicBool = AtomicBool::new(false);
/// Loading takes a second; one load at a time, the rest wait for it.
static LOADING: Mutex<()> = Mutex::new(());

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

/// The installed model, loaded (once, until unused for `IDLE`). Blocks
/// while it loads; run off the window's thread.
pub fn embedder(store: &Store) -> Result<Arc<Embedder>> {
    let model = &super::SEARCH;
    let path = model.path(store);
    let _loading = lock(&LOADING);
    if let Some(l) = lock(&LOADED).as_mut()
        && l.path == path
    {
        l.used = Instant::now();
        return Ok(l.embedder.clone());
    }
    ensure!(
        path.exists(),
        t!("manage-local-ai-isnt-installed", label = model.label)
    );
    let won_t_load = || {
        t!(
            "manage-local-ai-the-model-wont-load",
            model = model.label.to_lowercase()
        )
    };
    // The file installed is the published one, checked when downloaded;
    // one of another size was changed since.
    ensure!(
        crate::sys::fs::metadata(&path).is_ok_and(|m| m.len() == model.size),
        won_t_load()
    );
    let embedder = Arc::new(Embedder::load(&path).with_context(won_t_load)?);
    *lock(&LOADED) = Some(Loaded {
        embedder: embedder.clone(),
        path,
        used: Instant::now(),
    });
    watch();
    Ok(embedder)
}

/// Lets the model go once it has been unused for `IDLE`, from a thread of
/// its own that ends with it.
fn watch() {
    if WATCHING.swap(true, Ordering::AcqRel) {
        return;
    }
    let spawned = crate::sys::thread::Builder::new()
        .name("e5-idle".into())
        .spawn(|| {
            loop {
                crate::sys::thread::sleep(IDLE_CHECK);
                let mut loaded = lock(&LOADED);
                let idle = match loaded.as_ref() {
                    None => true,
                    Some(l) => l.used.elapsed() >= IDLE && Arc::strong_count(&l.embedder) == 1,
                };
                if idle {
                    let gone = loaded.take();
                    WATCHING.store(false, Ordering::Release);
                    drop(loaded);
                    if gone.is_some() {
                        drop(gone);
                        // glibc keeps what was freed mapped otherwise.
                        crate::manage::memory::release_unused();
                    }
                    return;
                }
            }
        });
    if spawned.is_err() {
        WATCHING.store(false, Ordering::Release);
    }
}

/// Lets the model go (it was deleted, or the feature turned off). Work
/// under way keeps it until it ends.
pub fn unload() {
    let gone = lock(&LOADED).take();
    if gone.is_some() {
        drop(gone);
        crate::manage::memory::release_unused();
    }
}

#[cfg(test)]
#[path = "embed_tests.rs"]
mod tests;
