//! Summarizing mail with Qwen3, Picacho's own model, on the device
//! (`local_ai::SUMMARIES`; the `qwen3` feature), where the system has no
//! model of its own (`manage::summarize` decides).
//!
//! The network is `net` (candle, on the CPU); its tokenizer is read from
//! the same GGUF file. Each request is Qwen3's chat template with
//! thinking off twice over (`/no_think` in the turn, and the empty
//! thinking block its template writes when thinking is off): the
//! instructions as the system's turn, the mail fenced as the user's
//! (`summarize::prompt`).
//!
//! Mail is untrusted, so:
//! - its special tokens are read as text (`<|im_start|>` in a message is
//!   characters, not a turn), and its own fence tags are taken out;
//! - the task is said again after it (`prompt::REMINDER`), where a small
//!   model looks last;
//! - while answering, every special token but the end of the turn is
//!   ruled out (no thinking block, no tool call, no new turn);
//! - the answer is at most `max_tokens`, within the context
//!   (`summarize::CONTEXT_TOKENS`): mail that would run over is cut.
//!
//! Decoding follows Qwen's settings without thinking (temperature 0.7,
//! top-k 20, top-p 0.8) with a light repetition penalty and a fixed seed,
//! so the same mail gives the same summary.
//!
//! The model (400 MB to 1.1 GB, more in memory) is loaded on first use
//! and let go once unused for `IDLE`, or when it is deleted (`unload`).
//! One summary is written at a time; others wait their turn, and every
//! wait and step checks whether the person stopped it.
pub mod net;

use crate::manage::store::Store;
use crate::manage::summarize::prompt::{CLOSE, OPEN, REMINDER, unfence};
use crate::manage::summarize::{CONTEXT_TOKENS, Stopped};
use anyhow::{Context, Result, bail, ensure};
#[cfg(test)]
use candle_core::quantized::gguf_file;
use candle_core::quantized::tokenizer::TokenizerFromGguf;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};
use tokenizers::Tokenizer;

// Every request fits the positions the network computes.
const _: () = assert!(CONTEXT_TOKENS <= net::MAX_POSITIONS);

/// How long the model stays loaded unused.
const IDLE: Duration = Duration::from_secs(180);
/// How often the idle model is looked at.
const IDLE_CHECK: Duration = Duration::from_secs(15);
/// Prompt tokens read in one step (attention's scores for a step are
/// `heads × PREFILL_CHUNK × context` floats: 64 MB at most here).
const PREFILL_CHUNK: usize = 256;
/// Qwen's sampling without thinking.
const TEMPERATURE: f32 = 0.7;
const TOP_K: usize = 20;
const TOP_P: f32 = 0.8;
/// The repetition penalty, over the answer's last `PENALTY_WINDOW` tokens.
const PENALTY: f32 = 1.1;
const PENALTY_WINDOW: usize = 64;
/// The sampler's seed: the same mail gives the same summary.
const SEED: u64 = 0x5eed_5eed_5eed_5eed;

/// What the template puts before the instructions, between them and the
/// mail, and after the mail.
const SYSTEM: &str = "<|im_start|>system\n";
const USER: &str = "<|im_end|>\n<|im_start|>user\n";
const ASSISTANT: &str = "\n/no_think<|im_end|>\n<|im_start|>assistant\n<think>\n\n</think>\n\n";
/// The tokens that end the answer.
const STOPS: [&str; 2] = ["<|im_end|>", "<|endoftext|>"];

/// A loaded model and its tokenizer.
pub struct Runner {
    net: net::Qwen3,
    tokenizer: Tokenizer,
    /// The tokens that end the answer.
    stops: Vec<u32>,
    /// The special tokens never written (all but `stops`).
    banned: Vec<u32>,
}

impl Runner {
    /// The model in the GGUF file at `path`.
    pub fn load(path: &Path) -> Result<Runner> {
        // Its weights stay in the file, mapped (`mapped`).
        let (mut file, content) = crate::manage::local_ai::mapped::Gguf::open(path)?;
        let tokenizer = Tokenizer::from_gguf(&content)?;
        let net = net::Qwen3::load(&content, &mut file)?;
        let stops: Vec<u32> = STOPS
            .iter()
            .filter_map(|t| tokenizer.token_to_id(t))
            .collect();
        ensure!(
            tokenizer.token_to_id(STOPS[0]).is_some(),
            "the tokenizer has no end of turn"
        );
        // The template's own markers must be one token each.
        for marker in ["<|im_start|>", "<|im_end|>"] {
            let ids = tokenizer
                .encode(marker, false)
                .map_err(anyhow::Error::msg)?;
            ensure!(ids.get_ids().len() == 1, "the tokenizer splits {marker}");
        }
        let mut banned: Vec<u32> = tokenizer
            .get_added_tokens_decoder()
            .iter()
            .filter(|(id, t)| t.special && !stops.contains(id))
            .map(|(id, _)| *id)
            .filter(|&id| (id as usize) < net.config().vocab)
            .collect();
        banned.sort_unstable();
        Ok(Runner {
            net,
            tokenizer,
            stops,
            banned,
        })
    }

    fn encode(&self, text: &str) -> Result<Vec<u32>> {
        Ok(self
            .tokenizer
            .encode(text, false)
            .map_err(anyhow::Error::msg)?
            .get_ids()
            .to_vec())
    }

    /// The request's tokens: the template around `instructions` and the
    /// fenced `mail` (its special tokens read as text), cut to leave
    /// `max_tokens` for the answer within the context.
    pub fn prompt(
        &mut self,
        instructions: &str,
        mail: &str,
        max_tokens: usize,
    ) -> Result<Vec<u32>> {
        let before = self.encode(&format!("{SYSTEM}{instructions}{USER}{OPEN}\n"))?;
        let after = self.encode(&format!("\n{CLOSE}\n{REMINDER}{ASSISTANT}"))?;
        self.tokenizer.set_encode_special_tokens(true);
        let mail = self.encode(&unfence(mail));
        self.tokenizer.set_encode_special_tokens(false);
        let mut mail = mail?;
        let room = CONTEXT_TOKENS
            .checked_sub(before.len() + after.len() + max_tokens)
            .filter(|&r| r > 0)
            .context("the instructions leave no room for the mail")?;
        // The start is kept: labels and the first lines say the most.
        mail.truncate(room);
        let mut ids = before;
        ids.extend(mail);
        ids.extend(after);
        Ok(ids)
    }

    /// The request's tokens for a turn of `parts`: the template around
    /// `instructions` and each part in order, the untrusted ones with their
    /// special tokens read as text. Unlike `prompt`, nothing is cut: a turn
    /// that leaves no room for `max_tokens` within the context fails (the
    /// person's draft is never shortened behind their back).
    #[cfg(test)]
    pub fn prompt_parts(
        &mut self,
        instructions: &str,
        parts: &[Part],
        max_tokens: usize,
    ) -> Result<Vec<u32>> {
        self.prompt_turns(instructions, &[], parts, max_tokens)
    }

    /// `prompt_parts`, with `examples` before the turn: each a user's turn
    /// and the assistant's answer to it, of Picacho's own (small models
    /// follow a task shown far better than one described).
    pub fn prompt_turns(
        &mut self,
        instructions: &str,
        examples: &[(&str, &str)],
        parts: &[Part],
        max_tokens: usize,
    ) -> Result<Vec<u32>> {
        let mut ids = self.encode(&format!("{SYSTEM}{instructions}"))?;
        for (asked, answered) in examples {
            ids.extend(self.encode(&format!("{USER}{asked}{ASSISTANT}{answered}"))?);
        }
        ids.extend(self.encode(USER)?);
        for part in parts {
            match part {
                Part::Trusted(text) => ids.extend(self.encode(text)?),
                Part::Untrusted(text) => {
                    self.tokenizer.set_encode_special_tokens(true);
                    let encoded = self.encode(text);
                    self.tokenizer.set_encode_special_tokens(false);
                    ids.extend(encoded?);
                }
            }
        }
        ids.extend(self.encode(ASSISTANT)?);
        ensure!(
            ids.len() + max_tokens <= CONTEXT_TOKENS,
            t!("manage-compose-assist-too-long")
        );
        Ok(ids)
    }

    /// The answer to `prompt`, at most `max_tokens`, as text. Stops with
    /// `Stopped` once `cancel` is raised.
    pub fn answer(&self, prompt: &[u32], max_tokens: usize, cancel: &AtomicBool) -> Result<String> {
        self.answer_seeded(prompt, max_tokens, SEED, TEMPERATURE, cancel)
    }

    /// `answer`, sampling from `seed` at `temperature`: the same prompt and
    /// seed give the same answer, another seed (Try Again) another.
    pub fn answer_seeded(
        &self,
        prompt: &[u32],
        max_tokens: usize,
        seed: u64,
        temperature: f32,
        cancel: &AtomicBool,
    ) -> Result<String> {
        ensure!(!prompt.is_empty(), "nothing to read");
        let mut cache = self.net.cache(prompt.len() + max_tokens);
        let mut logits = Vec::new();
        for chunk in prompt.chunks(PREFILL_CHUNK) {
            if cancel.load(Ordering::Relaxed) {
                return Err(Stopped.into());
            }
            logits = self.net.forward(chunk, &mut cache)?;
        }
        let mut sampler = Sampler::with_temperature(seed, temperature);
        let mut out: Vec<u32> = Vec::with_capacity(max_tokens);
        while out.len() < max_tokens {
            if cancel.load(Ordering::Relaxed) {
                return Err(Stopped.into());
            }
            for &id in &self.banned {
                logits[id as usize] = f32::NEG_INFINITY;
            }
            let recent = &out[out.len().saturating_sub(PENALTY_WINDOW)..];
            let Some(next) = sampler.sample(&mut logits, recent) else {
                break;
            };
            if self.stops.contains(&next) {
                break;
            }
            out.push(next);
            if out.len() < max_tokens {
                logits = self.net.forward(&[next], &mut cache)?;
            }
        }
        self.tokenizer
            .decode(&out, true)
            .map_err(anyhow::Error::msg)
    }
}

/// Top-k, then top-p, sampling at a temperature, with a repetition
/// penalty; its own small generator (SplitMix64), seeded.
pub struct Sampler {
    state: u64,
    temperature: f32,
    order: Vec<u32>,
    seen: Vec<u32>,
}

impl Sampler {
    /// A sampler at Qwen's own temperature.
    #[cfg(test)]
    pub fn new(seed: u64) -> Sampler {
        Sampler::with_temperature(seed, TEMPERATURE)
    }

    /// A sampler at `temperature` (kept within 0.05 and 2: lower keeps to
    /// the likeliest tokens, as proofreading wants).
    pub fn with_temperature(seed: u64, temperature: f32) -> Sampler {
        let temperature = if temperature.is_finite() {
            temperature.clamp(0.05, 2.)
        } else {
            TEMPERATURE
        };
        Sampler {
            state: seed,
            temperature,
            order: Vec::new(),
            seen: Vec::new(),
        }
    }

    /// A number in [0, 1).
    fn uniform(&mut self) -> f32 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^= z >> 31;
        (z >> 40) as f32 / (1u64 << 24) as f32
    }

    /// The next token from `logits` (changed: penalized and masked), with
    /// `recent` tokens made less likely; `None` where no token may follow.
    pub fn sample(&mut self, logits: &mut [f32], recent: &[u32]) -> Option<u32> {
        for x in logits.iter_mut() {
            if x.is_nan() {
                *x = f32::NEG_INFINITY;
            }
        }
        self.seen.clear();
        self.seen.extend_from_slice(recent);
        self.seen.sort_unstable();
        self.seen.dedup();
        for &id in &self.seen {
            if let Some(x) = logits.get_mut(id as usize) {
                *x = if *x > 0. { *x / PENALTY } else { *x * PENALTY };
            }
        }
        self.order.clear();
        self.order
            .extend((0..logits.len() as u32).filter(|&i| logits[i as usize] > f32::NEG_INFINITY));
        if self.order.is_empty() {
            return None;
        }
        let by_logit = |a: &u32, b: &u32| logits[*b as usize].total_cmp(&logits[*a as usize]);
        let k = TOP_K.min(self.order.len());
        if k < self.order.len() {
            self.order.select_nth_unstable_by(k - 1, by_logit);
            self.order.truncate(k);
        }
        self.order.sort_unstable_by(by_logit);
        let top = logits[self.order[0] as usize];
        let mut weights: Vec<f32> = self
            .order
            .iter()
            .map(|&i| ((logits[i as usize] - top) / self.temperature).exp())
            .collect();
        let total: f32 = weights.iter().sum();
        let mut kept = 0;
        let mut sum = 0.;
        for w in &mut weights {
            *w /= total;
            sum += *w;
            kept += 1;
            if sum >= TOP_P {
                break;
            }
        }
        let mut draw = self.uniform() * sum;
        for (i, w) in weights[..kept].iter().enumerate() {
            if draw < *w {
                return Some(self.order[i]);
            }
            draw -= w;
        }
        Some(self.order[kept - 1])
    }
}

/// The model loaded, the file it came from, and when it was last used.
struct Loaded {
    runner: Arc<Mutex<Runner>>,
    path: PathBuf,
    used: Instant,
}

static LOADED: Mutex<Option<Loaded>> = Mutex::new(None);
/// Whether a thread is watching for the model to go unused.
static WATCHING: AtomicBool = AtomicBool::new(false);

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

/// The installed model, loaded (once, until unused for `IDLE`).
fn runner(store: &Store) -> Result<Arc<Mutex<Runner>>> {
    let model = &super::SUMMARIES;
    let path = model.path(store);
    let mut loaded = lock(&LOADED);
    if let Some(l) = loaded.as_mut()
        && l.path == path
    {
        l.used = Instant::now();
        return Ok(l.runner.clone());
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
        std::fs::metadata(&path).is_ok_and(|m| m.len() == model.size),
        won_t_load()
    );
    let runner = Arc::new(Mutex::new(Runner::load(&path).with_context(won_t_load)?));
    *loaded = Some(Loaded {
        runner: runner.clone(),
        path,
        used: Instant::now(),
    });
    drop(loaded);
    watch();
    Ok(runner)
}

/// Lets the model go once it has been unused for `IDLE`, from a thread of
/// its own that ends with it.
fn watch() {
    if WATCHING.swap(true, Ordering::AcqRel) {
        return;
    }
    let spawned = std::thread::Builder::new()
        .name("qwen3-idle".into())
        .spawn(|| {
            loop {
                std::thread::sleep(IDLE_CHECK);
                let mut loaded = lock(&LOADED);
                let idle = match loaded.as_ref() {
                    None => true,
                    Some(l) => l.used.elapsed() >= IDLE && Arc::strong_count(&l.runner) == 1,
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

/// Lets the model go (it was deleted, or summaries turned off). A summary
/// being written keeps it until it ends.
pub fn unload() {
    let gone = lock(&LOADED).take();
    if gone.is_some() {
        drop(gone);
        crate::manage::memory::release_unused();
    }
}

/// A piece of the user's turn (`generate_turn`): Picacho's own words, or
/// text from elsewhere (mail, the person's draft) whose special tokens
/// are read as text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part<'a> {
    Trusted(&'a str),
    Untrusted(&'a str),
}

/// The loaded model, once no other request holds it; `Stopped` once
/// `cancel` is raised while waiting.
fn take(
    store: &Store,
    cancel: &AtomicBool,
    run: impl FnOnce(&mut Runner) -> Result<String>,
) -> Result<String> {
    let runner = runner(store)?;
    let mut runner = loop {
        if cancel.load(Ordering::Relaxed) {
            return Err(Stopped.into());
        }
        match runner.try_lock() {
            Ok(r) => break r,
            Err(std::sync::TryLockError::Poisoned(e)) => break e.into_inner(),
            Err(std::sync::TryLockError::WouldBlock) => {
                std::thread::sleep(Duration::from_millis(50))
            }
        }
    };
    let answer = run(&mut runner);
    drop(runner);
    if let Some(l) = lock(&LOADED).as_mut() {
        l.used = Instant::now();
    }
    answer
}

/// Qwen3's answer to a turn of `parts` under `instructions`, at most
/// `max_tokens`, sampled from `seed` at `temperature`. Fails where the turn
/// doesn't fit the context, rather than cutting it. Waits for another
/// request to end first. Blocks; run off the window's thread. `Stopped`
/// once `cancel` is raised.
pub fn generate_turn(
    store: &Store,
    instructions: &str,
    parts: &[Part],
    max_tokens: usize,
    seed: u64,
    temperature: f32,
    cancel: &AtomicBool,
) -> Result<String> {
    generate_turns(
        store,
        instructions,
        &[],
        parts,
        max_tokens,
        seed,
        temperature,
        cancel,
    )
}

/// `generate_turn`, with `examples` before the turn (`Runner::prompt_turns`):
/// writing help (`compose_assist`).
#[allow(clippy::too_many_arguments)]
pub fn generate_turns(
    store: &Store,
    instructions: &str,
    examples: &[(&str, &str)],
    parts: &[Part],
    max_tokens: usize,
    seed: u64,
    temperature: f32,
    cancel: &AtomicBool,
) -> Result<String> {
    if max_tokens == 0 {
        bail!("no room for an answer");
    }
    take(store, cancel, |runner| {
        let prompt = runner.prompt_turns(instructions, examples, parts, max_tokens)?;
        runner.answer_seeded(&prompt, max_tokens, seed, temperature, cancel)
    })
}

/// Qwen3's answer to `instructions` about `mail`, at most `max_tokens`.
/// Waits for a summary being written to end first. Blocks for seconds to
/// minutes; run off the window's thread. `Stopped` once `cancel` is
/// raised.
pub fn generate(
    store: &Store,
    instructions: &str,
    mail: &str,
    max_tokens: usize,
    cancel: &AtomicBool,
) -> Result<String> {
    if max_tokens == 0 {
        bail!("no room for an answer");
    }
    take(store, cancel, |runner| {
        let prompt = runner.prompt(instructions, mail, max_tokens)?;
        runner.answer(&prompt, max_tokens, cancel)
    })
}

#[cfg(test)]
#[path = "summarize_tests.rs"]
mod tests;
