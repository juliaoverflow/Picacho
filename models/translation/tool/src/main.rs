//! Envoy Translate, Picacho's translation models: packs a Helsinki-NLP OPUS-MT checkpoint
//! into the one file Picacho downloads (q8_0 weights, see
//! src/manage/local_ai/marian), lists it and the language pairs it
//! translates in ../catalog.json, and checks it.
//!
//!   cargo run --release -- pack <checkpoint dir> <model>
//!   cargo run --release -- pack-marian <Marian model dir> <model>
//!   cargo run --release -- pair <from> <to> <model> [target token]
//!   cargo run --release -- bench <model file> [text file] [target token]
//!
//! ../build.sh does all of it for ../plan.tsv.
//!
//! A checkpoint dir holds the Hugging Face repository's config.json,
//! source.spm, vocab.json and model.safetensors (../fetch.sh downloads
//! them). Packed models go to ../out; `published` stays false in the
//! catalog (Picacho installs them from ../out) until the file is uploaded
//! to huggingface.co/pinaltech/envoy-translate.
// Shared with Picacho; the app uses parts the tool doesn't.
#[allow(dead_code)]
#[path = "../../../../src/manage/local_ai/marian/net.rs"]
mod net;
#[path = "../../../../src/manage/local_ai/marian/spm.rs"]
mod spm;

use anyhow::{Context, Result, bail, ensure};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::time::Instant;

const MAGIC: &[u8; 8] = b"PICAMT01";

fn here() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |i: usize| args.get(i).map(String::as_str);
    match arg(0) {
        Some("pack") if args.len() == 3 => pack(Path::new(&args[1]), &args[2]),
        Some("pair") if args.len() == 4 || args.len() == 5 => pair(&args[1], &args[2], &args[3], arg(4)),
        Some("relist") if args.len() == 2 => relist(&args[1]),
        Some("pack-marian") if args.len() == 3 => pack_marian(Path::new(&args[1]), &args[2]),
        Some("prune") if args.len() == 2 => prune(Path::new(&args[1])),
        Some("bench") if args.len() >= 2 => bench(
            Path::new(&args[1]),
            arg(2).filter(|a| !a.starts_with(">>")).map(Path::new),
            args.iter().find(|a| a.starts_with(">>")).map(String::as_str),
        ),
        _ => bail!(
            "usage: pack <checkpoint dir> <model> | pair <from> <to> <model> [token] | \
             bench <model file> [text file] [token]"
        ),
    }
}

/// The catalog: the models, and the language pairs each translates.
fn catalog() -> Result<serde_json::Value> {
    let text = std::fs::read_to_string(here().join("catalog.json")).unwrap_or_default();
    let mut catalog: serde_json::Value = if text.trim().is_empty() {
        serde_json::json!({})
    } else {
        serde_json::from_str(&text)?
    };
    for key in ["models", "pairs"] {
        if !catalog[key].is_array() {
            catalog[key] = serde_json::json!([]);
        }
    }
    Ok(catalog)
}

fn save(mut catalog: serde_json::Value) -> Result<()> {
    let key = |e: &serde_json::Value, k: &str| e[k].as_str().unwrap_or("").to_owned();
    catalog["models"]
        .as_array_mut()
        .unwrap()
        .sort_by_key(|e| key(e, "id"));
    catalog["pairs"]
        .as_array_mut()
        .unwrap()
        .sort_by_key(|e| (key(e, "from"), key(e, "to")));
    std::fs::write(here().join("catalog.json"), serde_json::to_string_pretty(&catalog)? + "\n")?;
    Ok(())
}

fn pack(dir: &Path, model: &str) -> Result<()> {
    let read = |name: &str| std::fs::read(dir.join(name)).with_context(|| format!("no {name} in {}", dir.display()));
    let config_bytes = read("config.json")?;
    let config: net::Config = serde_json::from_slice(&config_bytes)?;
    config.check().map_err(anyhow::Error::msg)?;
    let source = read("source.spm")?;
    let vocab = read("vocab.json")?;
    // Both must read before anything is written.
    spm::Unigram::load(&source)?;
    spm::Vocab::load(std::str::from_utf8(&vocab)?)?;

    let started = Instant::now();
    let tensors: Vec<(String, candle_core::Tensor)> = if dir.join("model.safetensors").exists() {
        candle_core::safetensors::load(dir.join("model.safetensors"), &candle_core::Device::Cpu)?
            .into_iter()
            .collect()
    } else {
        // Hugging Face's PyTorch names start with "model." as safetensors' do.
        candle_core::pickle::read_all(dir.join("pytorch_model.bin"))
            .context("pytorch_model.bin: candle reads only the zip format (PyTorch 1.6 and later)")?
    };
    let mut gguf = std::io::Cursor::new(Vec::new());
    net::write_gguf(tensors, &mut gguf)?;
    let gguf = gguf.into_inner();
    eprintln!("{model}: quantized in {:.1}s", started.elapsed().as_secs_f64());

    let out = package(&[
        ("config.json", &config_bytes),
        ("source.spm", &source),
        ("vocab.json", &vocab),
        ("model.gguf", &gguf),
    ]);
    // It has to load as Picacho loads it.
    net::Network::load(config, &gguf)?;

    let file = format!("{model}-q8.picamt");
    std::fs::create_dir_all(here().join("out"))?;
    let path = here().join("out").join(&file);
    std::fs::write(&path, &out)?;
    list(model, &out)
}

/// The package of `parts`, each its name's length, name, data's length and
/// data. The weights' part starts at a multiple of `ALIGN` bytes in the
/// file (a "pad" part before it, which Picacho skips as it skips any part
/// it doesn't know): Picacho maps the weights where they are in the file
/// (`local_ai::mapped`), which it can only do where each tensor's blocks
/// are at their alignment.
fn package(parts: &[(&str, &Vec<u8>)]) -> Vec<u8> {
    const ALIGN: usize = 64;
    fn put(out: &mut Vec<u8>, name: &str, data: &[u8]) {
        out.extend((name.len() as u32).to_le_bytes());
        out.extend(name.as_bytes());
        out.extend((data.len() as u64).to_le_bytes());
        out.extend(data);
    }
    let mut out = MAGIC.to_vec();
    for (name, data) in parts {
        if *name == "model.gguf" {
            // The weights' header: 4 + name + 8 bytes; a pad part's 4 + 3 + 8.
            let header = 4 + name.len() + 8;
            let at = out.len() + 15 + header;
            put(&mut out, "pad", &vec![0; (ALIGN - at % ALIGN) % ALIGN]);
        }
        put(&mut out, name, data);
    }
    out
}

/// Packs a model in Marian's own format (a .npz and its one .spm, as HPLT
/// publishes them) as Hugging Face's conversion would: the weights renamed
/// and transposed, a padding token (a zero row) added as the decoder's
/// start, the vocabulary the SentencePiece model's pieces in order.
fn pack_marian(dir: &Path, model: &str) -> Result<()> {
    use candle_core::{DType, Device, Tensor};
    let find = |ext: &str| -> Result<PathBuf> {
        std::fs::read_dir(dir)?
            .flatten()
            .map(|e| e.path())
            .find(|p| p.extension().is_some_and(|e| e == ext))
            .with_context(|| format!("no .{ext} in {}", dir.display()))
    };
    let npz = find("npz")?;
    let source = std::fs::read(find("spm")?)?;
    spm::Unigram::load(&source)?;
    let pieces = spm::all_pieces(&source)?;

    // Marian's settings, kept in the .npz as "special:model.yml" (bytes).
    let mut zip = zip::ZipArchive::new(std::fs::File::open(&npz)?)?;
    let mut yml = Vec::new();
    std::io::Read::read_to_end(&mut zip.by_name("special:model.yml.npy")?, &mut yml)?;
    let header = 10 + u16::from_le_bytes([yml[8], yml[9]]) as usize;
    let yml = String::from_utf8_lossy(&yml[header..]).into_owned();
    let setting = |key: &str| -> Option<String> {
        yml.lines()
            .find_map(|l| l.strip_prefix(&format!("{key}: ")).map(|v| v.trim().to_owned()))
    };
    let num = |key: &str| -> Result<usize> {
        setting(key)
            .and_then(|v| v.parse().ok())
            .with_context(|| format!("model.yml has no {key}"))
    };
    ensure!(setting("type").as_deref() == Some("transformer"), "not a transformer");
    ensure!(
        setting("transformer-decoder-autoreg").as_deref() == Some("self-attention"),
        "only self-attention decoders are supported (not SSRU)"
    );
    ensure!(
        setting("transformer-preprocess").is_none_or(|v| v.trim_matches('"').is_empty())
            && setting("transformer-postprocess").as_deref() == Some("dan"),
        "only post-norm transformers are supported"
    );
    ensure!(setting("tied-embeddings-all").as_deref() == Some("true"), "only one shared vocabulary is supported");
    let (enc, dec, heads, d) = (num("enc-depth")?, num("dec-depth")?, num("transformer-heads")?, num("dim-emb")?);
    let activation = setting("transformer-ffn-activation").unwrap_or_else(|| "relu".into());

    let npz = candle_core::npy::NpzTensors::new(&npz)?;
    let get = |name: &str| -> Result<Tensor> {
        Ok(npz
            .get(name)?
            .with_context(|| format!("no {name} in the .npz"))?
            .to_dtype(DType::F32)?)
    };
    let wemb = get("Wemb")?;
    let vocab = wemb.dim(0)?;
    ensure!(vocab == pieces.len(), "the vocabulary ({}) isn't the .spm's ({})", vocab, pieces.len());
    let pad = vocab;
    let mut tensors: Vec<(String, Tensor)> = vec![
        (
            "model.shared.weight".into(),
            Tensor::cat(&[&wemb, &Tensor::zeros((1, d), DType::F32, &Device::Cpu)?], 0)?,
        ),
        (
            "final_logits_bias".into(),
            Tensor::cat(
                &[&get("decoder_ff_logit_out_b")?, &Tensor::zeros((1, 1), DType::F32, &Device::Cpu)?],
                1,
            )?,
        ),
    ];
    let mut attention = |to: &str, from: &str, norm: &str| -> Result<()> {
        for (p, m) in [("q_proj", "q"), ("k_proj", "k"), ("v_proj", "v"), ("out_proj", "o")] {
            let w = get(&format!("{from}_W{m}"))?.t()?.contiguous()?;
            let b = get(&format!("{from}_b{m}"))?.flatten_all()?;
            tensors.push((format!("{to}.{p}.weight"), w));
            tensors.push((format!("{to}.{p}.bias"), b));
        }
        tensors.push((format!("{norm}.weight"), get(&format!("{from}_Wo_ln_scale"))?.flatten_all()?));
        tensors.push((format!("{norm}.bias"), get(&format!("{from}_Wo_ln_bias"))?.flatten_all()?));
        Ok(())
    };
    for (side, depth) in [("encoder", enc), ("decoder", dec)] {
        for i in 0..depth {
            let to = format!("model.{side}.layers.{i}");
            let from = format!("{side}_l{}", i + 1);
            attention(&format!("{to}.self_attn"), &format!("{from}_self"), &format!("{to}.self_attn_layer_norm"))?;
            if side == "decoder" {
                attention(
                    &format!("{to}.encoder_attn"),
                    &format!("{from}_context"),
                    &format!("{to}.encoder_attn_layer_norm"),
                )?;
            }
        }
    }
    drop(attention);
    for (side, depth) in [("encoder", enc), ("decoder", dec)] {
        for i in 0..depth {
            let to = format!("model.{side}.layers.{i}");
            let from = format!("{side}_l{}_ffn", i + 1);
            for (fc, n) in [("fc1", "1"), ("fc2", "2")] {
                tensors.push((format!("{to}.{fc}.weight"), get(&format!("{from}_W{n}"))?.t()?.contiguous()?));
                tensors.push((format!("{to}.{fc}.bias"), get(&format!("{from}_b{n}"))?.flatten_all()?));
            }
            tensors.push((format!("{to}.final_layer_norm.weight"), get(&format!("{from}_ffn_ln_scale"))?.flatten_all()?));
            tensors.push((format!("{to}.final_layer_norm.bias"), get(&format!("{from}_ffn_ln_bias"))?.flatten_all()?));
        }
    }
    let ffn = get("encoder_l1_ffn_W1")?.dim(1)?;
    let mut ids: serde_json::Map<String, serde_json::Value> = serde_json::Map::new();
    for (i, p) in pieces.iter().enumerate() {
        ids.entry(p.clone()).or_insert(i.into());
    }
    ids.insert("<pad>".into(), pad.into());
    let eos = ids.get("</s>").and_then(|v| v.as_u64()).context("no </s>")?;
    let config = serde_json::json!({
        "architectures": ["MarianMTModel"],
        "model_type": "marian",
        "vocab_size": vocab + 1,
        "decoder_vocab_size": vocab + 1,
        "max_position_embeddings": 512,
        "encoder_layers": enc,
        "decoder_layers": dec,
        "encoder_attention_heads": heads,
        "decoder_attention_heads": heads,
        "encoder_ffn_dim": ffn,
        "decoder_ffn_dim": ffn,
        "activation_function": activation,
        "d_model": d,
        "decoder_start_token_id": pad,
        "pad_token_id": pad,
        "eos_token_id": eos,
        "scale_embedding": true,
        "share_encoder_decoder_embeddings": true,
        "marian_positions": true,
    });
    let config_bytes = serde_json::to_vec_pretty(&config)?;
    let net_config: net::Config = serde_json::from_slice(&config_bytes)?;
    net_config.check().map_err(anyhow::Error::msg)?;
    let vocab_bytes = serde_json::to_vec(&ids)?;
    spm::Vocab::load(std::str::from_utf8(&vocab_bytes)?)?;

    let mut gguf = std::io::Cursor::new(Vec::new());
    net::write_gguf(tensors, &mut gguf)?;
    let gguf = gguf.into_inner();
    net::Network::load(net_config, &gguf)?;
    let out = package(&[
        ("config.json", &config_bytes),
        ("source.spm", &source),
        ("vocab.json", &vocab_bytes),
        ("model.gguf", &gguf),
    ]);
    std::fs::create_dir_all(here().join("out"))?;
    std::fs::write(here().join("out").join(format!("{model}-q8.picamt")), &out)?;
    list(model, &out)
}

/// Lists a model packed earlier (in ../out) in the catalog again.
fn relist(model: &str) -> Result<()> {
    let bytes = std::fs::read(here().join("out").join(format!("{model}-q8.picamt")))?;
    unpack(&bytes)?;
    list(model, &bytes)
}

/// Takes models and pairs no longer in `plan` out of the catalog.
fn prune(plan: &Path) -> Result<()> {
    let plan = std::fs::read_to_string(plan)?;
    let planned: Vec<(String, String, String)> = plan
        .lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .map(|l| {
            let c: Vec<&str> = l.split('\t').collect();
            (c[0].to_owned(), c[1].to_owned(), c[2].to_owned())
        })
        .collect();
    let mut catalog = catalog()?;
    catalog["pairs"].as_array_mut().unwrap().retain(|e| {
        planned
            .iter()
            .any(|(f, t, m)| e["from"] == f.as_str() && e["to"] == t.as_str() && e["model"] == m.as_str())
    });
    catalog["models"]
        .as_array_mut()
        .unwrap()
        .retain(|e| planned.iter().any(|(_, _, m)| e["id"] == m.as_str()));
    save(catalog)
}

/// Lists `model`, packed as `out`, in the catalog.
fn list(model: &str, out: &[u8]) -> Result<()> {
    let file = format!("{model}-q8.picamt");
    let path = here().join("out").join(&file);
    let sha256: String = Sha256::digest(&out).iter().map(|b| format!("{b:02x}")).collect();
    eprintln!("{} ({:.1} MB) {sha256}", path.display(), out.len() as f64 / 1e6);

    let mut catalog = catalog()?;
    let models = catalog["models"].as_array_mut().unwrap();
    let published = models
        .iter()
        .find(|e| e["id"] == model)
        .is_some_and(|e| e["published"] == true && e["sha256"] == sha256.as_str());
    models.retain(|e| e["id"] != model);
    models.push(serde_json::json!({
        "id": model,
        "source": if model.contains("--") { model.replacen("--", "/", 1) } else { format!("Helsinki-NLP/{model}") },
        "file": file,
        "sha256": sha256,
        "size": out.len(),
        "published": published,
    }));
    save(catalog)
}

/// Lists `model` as translating `from` into `to`, asked for with `token`
/// where it translates into several languages (it must be in its vocabulary).
fn pair(from: &str, to: &str, model: &str, token: Option<&str>) -> Result<()> {
    let mut catalog = catalog()?;
    let file = catalog["models"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["id"] == model)
        .and_then(|e| e["file"].as_str().map(str::to_owned))
        .with_context(|| format!("{model} isn't packed: pack it first"))?;
    let bytes = std::fs::read(here().join("out").join(&file))?;
    let parts = unpack(&bytes)?;
    let vocab: std::collections::HashMap<String, u32> =
        serde_json::from_slice(parts.get("vocab.json").context("no vocab.json")?)?;
    let tokens: Vec<&String> = vocab
        .keys()
        .filter(|k| k.starts_with(">>") && k.ends_with("<<") && k.len() > 4)
        .collect();
    match token {
        Some(t) => ensure!(vocab.contains_key(t), "{model} has no {t}; it has {tokens:?}"),
        None => ensure!(
            tokens.is_empty(),
            "{model} translates into several languages: name one of {tokens:?}"
        ),
    }
    let pairs = catalog["pairs"].as_array_mut().unwrap();
    pairs.retain(|e| !(e["from"] == from && e["to"] == to));
    pairs.push(serde_json::json!({ "from": from, "to": to, "model": model, "token": token }));
    save(catalog)?;
    eprintln!("{from} → {to}: {model}{}", token.map(|t| format!(" {t}")).unwrap_or_default());
    Ok(())
}

/// The parts of a packed model.
fn unpack(bytes: &[u8]) -> Result<std::collections::HashMap<String, &[u8]>> {
    ensure!(bytes.starts_with(MAGIC), "not a Picacho translation model");
    let mut parts = std::collections::HashMap::new();
    let mut at = 8;
    while at < bytes.len() {
        let n = u32::from_le_bytes(bytes[at..at + 4].try_into()?) as usize;
        let name = std::str::from_utf8(&bytes[at + 4..at + 4 + n])?.to_owned();
        at += 4 + n;
        let len = u64::from_le_bytes(bytes[at..at + 8].try_into()?) as usize;
        at += 8;
        parts.insert(name, &bytes[at..at + len]);
        at += len;
    }
    Ok(parts)
}

const SAMPLE: &str = "Hallo Julia,
vielen Dank für deine schnelle Antwort. Ich wollte nur kurz bestätigen, dass wir uns am Donnerstag um 15 Uhr im Büro treffen.
Falls dir der Termin nicht passt, sag bitte bis Mittwoch Bescheid, dann suchen wir einen neuen.
Die Rechnung für März habe ich dir als PDF angehängt; bitte überweise den Betrag innerhalb von 14 Tagen.
Liebe Grüße und ein schönes Wochenende,
Thomas";

fn bench(model: &Path, text: Option<&Path>, token: Option<&str>) -> Result<()> {
    let started = Instant::now();
    let bytes = std::fs::read(model)?;
    let parts = unpack(&bytes)?;
    let part = |n: &str| parts.get(n).copied().with_context(|| format!("no {n}"));
    let config: net::Config = serde_json::from_slice(part("config.json")?)?;
    let source = spm::Unigram::load(part("source.spm")?)?;
    let vocab = spm::Vocab::load(std::str::from_utf8(part("vocab.json")?)?)?;
    let mut network = net::Network::load(config, part("model.gguf")?)?;
    eprintln!("loaded in {:.2}s", started.elapsed().as_secs_f64());
    let text = match text {
        Some(p) => std::fs::read_to_string(p)?,
        None => SAMPLE.to_owned(),
    };
    let segmenter = icu_segmenter::SentenceSegmenter::new(Default::default());
    let started = Instant::now();
    let mut tokens = 0;
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let breaks: Vec<usize> = segmenter.segment_str(line).collect();
        let mut out = Vec::new();
        for w in breaks.windows(2) {
            let sentence = line[w[0]..w[1]].trim();
            if sentence.is_empty() {
                continue;
            }
            let mut ids = vocab.encode(&source.pieces(sentence));
            if let Some(t) = token {
                ids.insert(0, vocab.id(t).with_context(|| format!("no {t}"))?);
            }
            let translated = network.translate(&ids, ids.len() * 2 + 16)?;
            tokens += translated.len() + 1;
            out.push(vocab.decode(&translated));
        }
        println!("{line}\n  → {}", out.join(" "));
    }
    let secs = started.elapsed().as_secs_f64();
    eprintln!("{secs:.2}s, {:.0} tokens/s", tokens as f64 / secs);
    Ok(())
}

#[cfg(test)]
mod package_tests {
    use super::*;

    /// The weights' part starts at a multiple of 64 bytes, whatever comes
    /// before it.
    #[test]
    fn weights_are_aligned() {
        for extra in 0..70 {
            let config = vec![b'x'; extra];
            let gguf = b"GGUF".to_vec();
            let out = package(&[("config.json", &config), ("model.gguf", &gguf)]);
            let at = out.windows(4).rposition(|w| w == b"GGUF").unwrap();
            assert_eq!(at % 64, 0, "{extra}");
        }
    }
}
