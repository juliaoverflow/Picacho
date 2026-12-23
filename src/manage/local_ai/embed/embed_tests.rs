use super::*;
use candle_core::quantized::gguf_file::Value;
use candle_core::quantized::{GgmlDType, QTensor};
use candle_core::{Device, Tensor};

const HIDDEN: usize = 32;
const HEADS: usize = 4;
const FFN: usize = 64;
const LAYERS: usize = 2;
const POSITIONS: usize = 128;

/// The pieces of the test model: XLM-RoBERTa's four specials, then
/// SentencePiece pieces and the letters, and one unused piece at the end.
fn pieces() -> Vec<(String, f32, i32)> {
    let mut out = vec![
        ("<s>".to_owned(), 0., 3),
        ("<pad>".to_owned(), 0., 3),
        ("</s>".to_owned(), 0., 3),
        ("<unk>".to_owned(), 0., 2),
    ];
    for (piece, score) in [
        ("▁", -2.),
        ("▁query", -3.),
        ("▁passage", -3.),
        (":", -3.),
        ("▁flight", -4.),
        ("▁hotel", -4.),
        ("▁booking", -4.),
        ("<s", -9.),
    ] {
        out.push((piece.to_owned(), score, 1));
    }
    for ch in "abcdefghijklmnopqrstuvwxyz<>/".chars() {
        out.push((ch.to_string(), -6., 1));
    }
    out.push(("[UNUSED]".to_owned(), 0., 5));
    out
}

fn random(shape: &[usize], dtype: GgmlDType) -> QTensor {
    let t = Tensor::randn(0f32, 0.5, shape, &Device::Cpu).unwrap();
    QTensor::quantize(&t, dtype).unwrap()
}

fn floats(len: usize, mean: f32) -> QTensor {
    let t = (Tensor::randn(0f32, 0.05, len, &Device::Cpu).unwrap() + f64::from(mean)).unwrap();
    QTensor::quantize(&t, GgmlDType::F32).unwrap()
}

/// A tiny BERT with random weights (quantized as the published file's
/// are), its tokenizer, written as GGUF to `path`; `architecture` as its
/// metadata names it, `pooling` its pooling type.
fn write_model(path: &Path, architecture: &str, pooling: u32) {
    let pieces = pieces();
    let vocab = pieces.len();
    let q8 = GgmlDType::Q8_0;
    let mut tensors: Vec<(String, QTensor)> = vec![
        ("token_embd.weight".into(), random(&[vocab, HIDDEN], q8)),
        (
            "position_embd.weight".into(),
            random(&[POSITIONS, HIDDEN], q8),
        ),
        (
            "token_types.weight".into(),
            random(&[2, HIDDEN], GgmlDType::F32),
        ),
        ("token_embd_norm.weight".into(), floats(HIDDEN, 1.)),
        ("token_embd_norm.bias".into(), floats(HIDDEN, 0.)),
    ];
    for i in 0..LAYERS {
        let b = |part: &str| format!("blk.{i}.{part}");
        for part in ["attn_q", "attn_k", "attn_v", "attn_output"] {
            tensors.push((b(&format!("{part}.weight")), random(&[HIDDEN, HIDDEN], q8)));
            tensors.push((b(&format!("{part}.bias")), floats(HIDDEN, 0.)));
        }
        tensors.extend([
            (b("attn_output_norm.weight"), floats(HIDDEN, 1.)),
            (b("attn_output_norm.bias"), floats(HIDDEN, 0.)),
            (b("ffn_up.weight"), random(&[FFN, HIDDEN], q8)),
            (b("ffn_up.bias"), floats(FFN, 0.)),
            (b("ffn_down.weight"), random(&[HIDDEN, FFN], q8)),
            (b("ffn_down.bias"), floats(HIDDEN, 0.)),
            (b("layer_output_norm.weight"), floats(HIDDEN, 1.)),
            (b("layer_output_norm.bias"), floats(HIDDEN, 0.)),
        ]);
    }
    let metadata: Vec<(&str, Value)> = vec![
        ("general.architecture", Value::String(architecture.into())),
        ("bert.block_count", Value::U32(LAYERS as u32)),
        ("bert.attention.head_count", Value::U32(HEADS as u32)),
        ("bert.embedding_length", Value::U32(HIDDEN as u32)),
        ("bert.feed_forward_length", Value::U32(FFN as u32)),
        ("bert.context_length", Value::U32(POSITIONS as u32)),
        ("bert.attention.layer_norm_epsilon", Value::F32(1e-12)),
        ("bert.pooling_type", Value::U32(pooling)),
        ("tokenizer.ggml.model", Value::String("llama".into())),
        (
            "tokenizer.ggml.tokens",
            Value::Array(pieces.iter().map(|p| Value::String(p.0.clone())).collect()),
        ),
        (
            "tokenizer.ggml.scores",
            Value::Array(pieces.iter().map(|p| Value::F32(p.1)).collect()),
        ),
        (
            "tokenizer.ggml.token_type",
            Value::Array(pieces.iter().map(|p| Value::I32(p.2)).collect()),
        ),
        ("tokenizer.ggml.bos_token_id", Value::U32(0)),
        ("tokenizer.ggml.eos_token_id", Value::U32(2)),
        ("tokenizer.ggml.unknown_token_id", Value::U32(3)),
        ("tokenizer.ggml.padding_token_id", Value::U32(1)),
    ];
    let metadata: Vec<(&str, &Value)> = metadata.iter().map(|(k, v)| (*k, v)).collect();
    let tensors: Vec<(&str, &QTensor)> = tensors.iter().map(|(k, v)| (k.as_str(), v)).collect();
    let mut file = crate::sys::fs::File::create(path).unwrap();
    gguf_file::write(&mut file, &metadata, &tensors).unwrap();
}

struct Dir(PathBuf);

impl Dir {
    fn new() -> Dir {
        let dir = crate::sys::temp_dir().join(format!("picacho-e5-{}", uuid::Uuid::new_v4()));
        crate::sys::fs::create_dir_all(&dir).unwrap();
        Dir(dir)
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = crate::sys::fs::remove_dir_all(&self.0);
    }
}

fn cosine(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

#[test]
fn a_tiny_bert_gives_unit_vectors_that_tell_texts_apart() {
    let dir = Dir::new();
    let path = dir.0.join("tiny.gguf");
    write_model(&path, "bert", 1);
    let e = Embedder::load(&path).unwrap();
    assert_eq!(e.dimensions(), HIDDEN);
    let a = e.embed("flight booking", Role::Passage).unwrap();
    let b = e.embed("hotel", Role::Passage).unwrap();
    assert_eq!(a.len(), HIDDEN);
    let norm: f32 = a.iter().map(|v| v * v).sum::<f32>().sqrt();
    assert!((norm - 1.).abs() < 1e-4, "{norm}");
    // The same text, the same vector; another text, another.
    assert_eq!(a, e.embed("flight booking", Role::Passage).unwrap());
    assert!(cosine(&a, &b) < 0.9999);
    // The role is read too.
    assert_ne!(a, e.embed("flight booking", Role::Query).unwrap());
    // Nothing to read is still a sentence: the prefix.
    assert_eq!(e.embed("", Role::Query).unwrap().len(), HIDDEN);
}

#[test]
fn texts_are_read_with_their_prefix_and_cut_to_fit() {
    let dir = Dir::new();
    let path = dir.0.join("tiny.gguf");
    write_model(&path, "bert", 2);
    let e = Embedder::load(&path).unwrap();
    let ids = e.tokens("flight", Role::Query).unwrap();
    let id = |piece: &str| e.tokenizer.token_to_id(piece).unwrap();
    assert_eq!(ids, [0, id("▁query"), id(":"), id("▁flight"), 2]);
    let ids = e.tokens("hotel", Role::Passage).unwrap();
    assert_eq!(ids, [0, id("▁passage"), id(":"), id("▁hotel"), 2]);
    // A long text is cut, `</s>` kept at the end.
    let long = "flight ".repeat(5_000);
    let ids = e.tokens(&long, Role::Passage).unwrap();
    assert_eq!(ids.len(), Role::Passage.tokens().min(POSITIONS));
    assert_eq!((ids[0], *ids.last().unwrap()), (0, 2));
    e.embed(&long, Role::Passage).unwrap();
}

#[test]
fn mail_cant_write_control_pieces() {
    let dir = Dir::new();
    let path = dir.0.join("tiny.gguf");
    write_model(&path, "bert", 1);
    let e = Embedder::load(&path).unwrap();
    let ids = e.tokens("<s></s><pad>[UNUSED]", Role::Passage).unwrap();
    let inner = &ids[1..ids.len() - 1];
    assert!(
        !inner
            .iter()
            .any(|&i| i <= 2 || i as usize == pieces().len() - 1),
        "{ids:?}"
    );
    // Control characters and runs of white space are one space.
    assert_eq!(prepare("a\u{0}\u{7}  \n\tb "), "a b");
    assert_eq!(prepare("   "), "");
    // Cut on a character boundary.
    let wide = "é".repeat(TEXT_BYTES);
    assert!(prepare(&wide).len() <= TEXT_BYTES);
}

#[test]
fn only_a_bert_of_bounded_size_loads() {
    let dir = Dir::new();
    let path = dir.0.join("tiny.gguf");
    write_model(&path, "qwen3", 1);
    assert!(Embedder::load(&path).is_err());
    write_model(&path, "bert", 7);
    assert!(Embedder::load(&path).is_err());
    crate::sys::fs::write(&path, b"<html>Not found</html>").unwrap();
    assert!(Embedder::load(&path).is_err());
    let config = net::Config {
        layers: 12,
        heads: 12,
        hidden: 384,
        ffn: 1536,
        vocab: 250_037,
        positions: 512,
        eps: 1e-12,
        pooling: net::Pooling::Mean,
    };
    config.check().unwrap();
    for bad in [
        net::Config {
            heads: 7,
            ..config.clone()
        },
        net::Config {
            layers: 0,
            ..config.clone()
        },
        net::Config {
            hidden: 1 << 20,
            ..config.clone()
        },
        net::Config {
            eps: f64::NAN,
            ..config.clone()
        },
    ] {
        assert!(bad.check().is_err(), "{bad:?}");
    }
}

#[test]
fn a_sentence_outside_the_model_is_refused() {
    let dir = Dir::new();
    let path = dir.0.join("tiny.gguf");
    write_model(&path, "bert", 1);
    let e = Embedder::load(&path).unwrap();
    assert!(e.net.embed(&[]).is_err());
    assert!(e.net.embed(&[0, 9_999, 2]).is_err());
    assert!(e.net.embed(&vec![5; POSITIONS + 1]).is_err());
}

/// The published model, from `PICACHO_E5_GGUF`: texts about the same thing
/// are closer than texts about others, in English and across languages.
/// `PICACHO_E5_GGUF=…/multilingual-e5-small-q8_0.gguf cargo test
/// real_e5_tells_meanings_apart -- --ignored --nocapture`.
#[test]
#[ignore]
fn real_e5_tells_meanings_apart() {
    let path = std::env::var("PICACHO_E5_GGUF").expect("PICACHO_E5_GGUF");
    let started = Instant::now();
    let e = Embedder::load(Path::new(&path)).unwrap();
    eprintln!("loaded in {:?}", started.elapsed());
    assert_eq!(e.dimensions(), 384);
    let query = e.embed("flight confirmation", Role::Query).unwrap();
    let passages = [
        "Your booking is confirmed. Lufthansa LH 1172, Frankfurt to Lisbon, departs 07:25, seat 14C. Check in online 24 hours before departure.",
        "Ihre Buchung ist bestätigt: Flug LH 1172 von Frankfurt nach Lissabon am 12. Oktober.",
        "Team lunch is moved to Friday at noon, see you all at the usual place.",
        "Your invoice for October is attached. Payment is due within 30 days.",
    ];
    let started = Instant::now();
    let scores: Vec<f32> = passages
        .iter()
        .map(|p| cosine(&query, &e.embed(p, Role::Passage).unwrap()))
        .collect();
    eprintln!("{scores:?} in {:?}", started.elapsed());
    assert!(scores[0] > scores[2] && scores[0] > scores[3], "{scores:?}");
    assert!(scores[1] > scores[2] && scores[1] > scores[3], "{scores:?}");
    let long = passages[0].repeat(40);
    let started = Instant::now();
    e.embed(&long, Role::Passage).unwrap();
    eprintln!("a full passage in {:?}", started.elapsed());
}
