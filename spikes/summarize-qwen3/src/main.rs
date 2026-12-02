//! Spike: mail summaries with Qwen3 (quantized, GGUF) on the CPU, using
//! candle-transformers' `quantized_qwen3`, for Picacho's on-device
//! summaries. Measures, for each sample, the time to the first token, the
//! decoding speed and the peak memory.
//!
//!   cargo run --release -- <model.gguf> [--threads N] [--chunk N] [--greedy] <sample>...
//!
//! Samples are text files (see `prompt::Sample::parse` and `samples/`).
//! Thinking is off (`/no_think`), and the prompt is held to the 4k tokens
//! of context every summary service is assumed to have.
mod prompt;

use anyhow::{Context, Result, bail};
use candle_core::quantized::gguf_file;
use candle_core::quantized::tokenizer::TokenizerFromGguf;
use candle_core::{Device, Tensor};
use candle_transformers::generation::{LogitsProcessor, Sampling};
use candle_transformers::models::quantized_qwen3::ModelWeights;
use prompt::{Kind, MAX_SUMMARY, Sample};
use std::{path::PathBuf, time::Instant};
use tokenizers::Tokenizer;

/// A line of `/proc/self/status` in MB (VmRSS now, VmHWM the peak).
fn status_mb(key: &str) -> u64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with(key))
                .and_then(|l| l.split_whitespace().nth(1)?.parse::<u64>().ok())
        })
        .map_or(0, |kb| kb / 1024)
}

struct Options {
    model: PathBuf,
    threads: Option<usize>,
    chunk: usize,
    greedy: bool,
    samples: Vec<PathBuf>,
}

fn options() -> Result<Options> {
    let mut args = std::env::args().skip(1);
    let mut model = None;
    let (mut threads, mut chunk, mut greedy, mut samples) = (None, 512, false, Vec::new());
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--threads" => threads = Some(args.next().context("--threads N")?.parse()?),
            "--chunk" => chunk = args.next().context("--chunk N")?.parse()?,
            "--greedy" => greedy = true,
            flag if flag.starts_with("--") => bail!("unknown option {flag}"),
            path if model.is_none() => model = Some(PathBuf::from(path)),
            path => samples.push(PathBuf::from(path)),
        }
    }
    if chunk == 0 {
        bail!("--chunk must be at least 1");
    }
    Ok(Options {
        model: model.context("usage: summarize-qwen3-spike <model.gguf> [--threads N] [--chunk N] [--greedy] <sample>...")?,
        threads,
        chunk,
        greedy,
        samples,
    })
}

fn main() -> Result<()> {
    let options = options()?;
    if let Some(threads) = options.threads {
        // candle's CPU kernels use rayon; set before its pool starts.
        unsafe { std::env::set_var("RAYON_NUM_THREADS", threads.to_string()) };
    }
    let device = Device::Cpu;

    let started = Instant::now();
    let mut file = std::fs::File::open(&options.model).with_context(|| options.model.display().to_string())?;
    let content = gguf_file::Content::read(&mut file)?;
    let mut tokenizer = Tokenizer::from_gguf(&content)?;
    let mut model = ModelWeights::from_gguf(content, &mut file, &device)?;
    eprintln!(
        "loaded {} in {:.2}s on {} threads (avx {}, neon {}), rss {} MB",
        options.model.display(),
        started.elapsed().as_secs_f64(),
        candle_core::utils::get_num_threads(),
        candle_core::utils::with_avx(),
        candle_core::utils::with_neon(),
        status_mb("VmRSS:"),
    );

    let token = |t: &str| tokenizer.token_to_id(t).with_context(|| format!("no {t} token"));
    let stops = [token("<|im_end|>")?, token("<|endoftext|>")?];
    let encode = |tokenizer: &Tokenizer, text: &str| -> Result<Vec<u32>> {
        Ok(tokenizer.encode(text, false).map_err(anyhow::Error::msg)?.get_ids().to_vec())
    };
    // The template's own special tokens must be one token each.
    if encode(&tokenizer, "<|im_start|>")?.len() != 1 {
        bail!("the tokenizer splits <|im_start|>");
    }

    for path in &options.samples {
        let name = path.file_stem().unwrap_or_default().to_string_lossy();
        let sample = Sample::parse(&std::fs::read_to_string(path).with_context(|| path.display().to_string())?)?;
        let request = Instant::now();

        let (before, after) = prompt::template(sample.kind, &sample.reader);
        let (before, after) = (encode(&tokenizer, &before)?, encode(&tokenizer, &after)?);
        // The mail's own `<|im_start|>`s are plain text, not turns.
        tokenizer.set_encode_special_tokens(true);
        let mail = encode(&tokenizer, &prompt::fence(&sample.mail));
        tokenizer.set_encode_special_tokens(false);
        let mut mail = mail?;
        let mail_tokens = mail.len();
        let cut = prompt::fit(sample.kind, &mut mail, before.len() + after.len());
        let ids: Vec<u32> = before.into_iter().chain(mail).chain(after).collect();

        model.clear_kv_cache();
        let sampling = if options.greedy {
            Sampling::ArgMax
        } else {
            // Qwen3's recommendation without thinking.
            Sampling::TopKThenTopP { k: 20, p: 0.8, temperature: 0.7 }
        };
        let mut logits_processor = LogitsProcessor::from_sampling(299_792_458, sampling);

        let mut logits = None;
        for (i, chunk) in ids.chunks(options.chunk).enumerate() {
            let input = Tensor::new(chunk, &device)?.unsqueeze(0)?;
            logits = Some(model.forward(&input, i * options.chunk)?);
        }
        let logits = logits.context("empty prompt")?.squeeze(0)?;
        let mut next = logits_processor.sample(&logits)?;
        let ttft = request.elapsed().as_secs_f64();

        let decoding = Instant::now();
        let mut out = vec![next];
        let max = if sample.kind == Kind::Message { MAX_SUMMARY / 2 } else { MAX_SUMMARY };
        while !stops.contains(&next) && out.len() < max {
            let input = Tensor::new(&[next], &device)?.unsqueeze(0)?;
            let logits = model.forward(&input, ids.len() + out.len() - 1)?.squeeze(0)?;
            let recent = &out[out.len().saturating_sub(64)..];
            let logits = candle_transformers::utils::apply_repeat_penalty(&logits, 1.1, recent)?;
            next = logits_processor.sample(&logits)?;
            out.push(next);
        }
        let decode_secs = decoding.elapsed().as_secs_f64();
        // Tokens after the first, over the time they took.
        let speed = (out.len() - 1) as f64 / decode_secs.max(1e-9);
        let summary = tokenizer.decode(&out, true).map_err(anyhow::Error::msg)?;

        println!(
            "== {name}  (reader {}, prompt {} tokens{}, mail {mail_tokens})\n{}\n",
            sample.reader,
            ids.len(),
            if cut { ", cut" } else { "" },
            summary.trim()
        );
        eprintln!(
            "RESULT {name}: prompt {} tok, ttft {:.2}s ({:.0} tok/s prefill), {} tok at {:.1} tok/s, peak {} MB",
            ids.len(),
            ttft,
            ids.len() as f64 / ttft,
            out.len(),
            speed,
            status_mb("VmHWM:"),
        );
    }
    eprintln!("total {:.1}s, peak {} MB", started.elapsed().as_secs_f64(), status_mb("VmHWM:"));
    Ok(())
}
