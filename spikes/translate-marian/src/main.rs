//! Spike: OPUS-MT (Marian) translation with candle on the CPU, for
//! Picacho's on-device translation. Measures load time, speed and memory
//! for fp32, fp16 and int8 (q8_0) weights.
//!
//!   cargo run --release -- <model dir> [f32|f16|q8] [threads]
//!
//! The model dir holds Helsinki-NLP/opus-mt-xx-yy's config.json,
//! model.safetensors (its safetensors PR), source.spm, target.spm and vocab.json.
mod quantized;
mod spm;

use anyhow::{Context, Result};
use candle_core::{DType, Device, Tensor};
use candle_nn::VarBuilder;
use candle_transformers::models::marian;
use std::{path::PathBuf, time::Instant};

const EMAIL: &[&str] = &[
    "Hallo Julia,",
    "vielen Dank für deine schnelle Antwort.",
    "Ich wollte nur kurz bestätigen, dass wir uns am Donnerstag um 15 Uhr im Büro treffen.",
    "Falls dir der Termin nicht passt, sag bitte bis Mittwoch Bescheid, dann suchen wir einen neuen.",
    "Die Rechnung für März habe ich dir als PDF angehängt; bitte überweise den Betrag innerhalb von 14 Tagen.",
    "Außerdem hat sich unsere Bankverbindung geändert, die neuen Daten findest du unten in der Signatur.",
    "Liebe Grüße und ein schönes Wochenende,",
    "Thomas",
];

enum Net {
    Full(marian::MTModel),
    Quantized(quantized::MTModel),
}

impl Net {
    fn encode(&mut self, xs: &Tensor) -> candle_core::Result<Tensor> {
        match self {
            Net::Full(m) => m.encoder().forward(xs, 0),
            Net::Quantized(m) => m.encoder().forward(xs, 0),
        }
    }
    fn decode(&mut self, xs: &Tensor, enc: &Tensor, past: usize) -> candle_core::Result<Tensor> {
        match self {
            Net::Full(m) => m.decode(xs, enc, past),
            Net::Quantized(m) => m.decode(xs, enc, past),
        }
    }
    fn reset(&mut self) {
        match self {
            Net::Full(m) => m.reset_kv_cache(),
            Net::Quantized(m) => m.reset_kv_cache(),
        }
    }
}

fn rss_mb() -> u64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("VmRSS:"))
                .and_then(|l| l.split_whitespace().nth(1)?.parse::<u64>().ok())
        })
        .map_or(0, |kb| kb / 1024)
}

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let dir = PathBuf::from(args.next().context("model dir")?);
    let precision = args.next().unwrap_or_else(|| "f32".into());
    if let Some(threads) = args.next() {
        // candle's CPU kernels use rayon.
        unsafe { std::env::set_var("RAYON_NUM_THREADS", &threads) };
    }
    let device = Device::Cpu;

    let started = Instant::now();
    let config: marian::Config =
        serde_json::from_str(&std::fs::read_to_string(dir.join("config.json"))?)?;
    let source = spm::Unigram::load(&std::fs::read(dir.join("source.spm"))?)?;
    let vocab = spm::Vocab::load(&std::fs::read_to_string(dir.join("vocab.json"))?)?;
    let gguf = dir.join("model-q8_0.gguf");
    let mut net = match precision.as_str() {
        "f32" | "f16" => {
            let dtype = if precision == "f16" { DType::F16 } else { DType::F32 };
            let vb = unsafe { VarBuilder::from_mmaped_safetensors(&[dir.join("model.safetensors")], dtype, &device)? };
            Net::Full(marian::MTModel::new(&config, vb)?)
        }
        "q8" => {
            if !gguf.exists() {
                let t = Instant::now();
                quantized::write_gguf(&dir.join("model.safetensors"), &gguf)?;
                eprintln!(
                    "wrote {} ({:.1} MB) in {:.1}s",
                    gguf.display(),
                    std::fs::metadata(&gguf)?.len() as f64 / 1e6,
                    t.elapsed().as_secs_f64()
                );
            }
            let started = Instant::now();
            let vb = candle_transformers::quantized_var_builder::VarBuilder::from_gguf(&gguf, &device)?;
            let m = quantized::MTModel::new(&config, vb)?;
            eprintln!("(gguf load {:.2}s)", started.elapsed().as_secs_f64());
            Net::Quantized(m)
        }
        other => anyhow::bail!("unknown precision {other}"),
    };
    eprintln!(
        "loaded {precision} in {:.2}s, rss {} MB",
        started.elapsed().as_secs_f64(),
        rss_mb()
    );

    let mut total_tokens = 0;
    let started = Instant::now();
    for (i, line) in EMAIL.iter().enumerate() {
        let t = Instant::now();
        let ids = vocab.encode(&source.pieces(line));
        let input = Tensor::new(ids.as_slice(), &device)?.unsqueeze(0)?;
        let encoded = net.encode(&input)?;
        let mut out = vec![config.decoder_start_token_id];
        for step in 0..(ids.len() * 3 + 10) {
            let context = if step == 0 { out.len() } else { 1 };
            let past = out.len() - context;
            let xs = Tensor::new(&out[past..], &device)?.unsqueeze(0)?;
            let logits = net.decode(&xs, &encoded, past)?.squeeze(0)?;
            let logits = logits.get(logits.dim(0)? - 1)?.to_dtype(DType::F32)?;
            let mut logits = logits.to_vec1::<f32>()?;
            // bad_words_ids: never the pad token.
            logits[config.pad_token_id as usize] = f32::NEG_INFINITY;
            let next = logits
                .iter()
                .enumerate()
                .max_by(|a, b| a.1.total_cmp(b.1))
                .map(|(i, _)| i as u32)
                .unwrap();
            out.push(next);
            if next == config.eos_token_id {
                break;
            }
        }
        net.reset();
        total_tokens += out.len();
        println!(
            "[{i}] {:>5.0} ms  {line}\n             → {}",
            t.elapsed().as_secs_f64() * 1e3,
            vocab.decode(&out[1..])
        );
    }
    let secs = started.elapsed().as_secs_f64();
    eprintln!(
        "{precision}: {:.2}s for {} sentences, {:.0} tokens/s, rss {} MB",
        secs,
        EMAIL.len(),
        total_tokens as f64 / secs,
        rss_mb()
    );
    Ok(())
}
