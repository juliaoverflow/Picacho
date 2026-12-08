//! A Marian (OPUS-MT) translation network with 8-bit weights, run on the
//! CPU with candle: every matrix multiplication q8_0, the layer norms,
//! biases and positions f32. The architecture is Hugging Face's
//! MarianMTModel (post-norm, sinusoidal positions, tied embeddings), as in
//! candle-transformers' models/marian.rs, with the encoder's keys and
//! values kept across decoding steps.
//!
//! Also built into `models/translation/tool`, which writes these weights
//! (`write_gguf`) and checks them.
use candle_core::quantized::{GgmlDType, QMatMul, QTensor, gguf_file};
use candle_core::{DType, Device, Module, Result, Tensor};
use candle_nn::{Activation, Embedding, LayerNorm};
use serde::Deserialize;
use std::collections::HashMap;
use std::io::{Read, Seek};
use std::sync::Arc;

/// What of Hugging Face's config.json the network needs.
#[derive(Clone, Debug, Deserialize)]
pub struct Config {
    pub vocab_size: usize,
    pub decoder_vocab_size: Option<usize>,
    pub max_position_embeddings: usize,
    pub encoder_layers: usize,
    pub encoder_attention_heads: usize,
    pub decoder_layers: usize,
    pub decoder_attention_heads: usize,
    pub activation_function: Activation,
    pub d_model: usize,
    pub decoder_start_token_id: u32,
    pub scale_embedding: bool,
    pub pad_token_id: u32,
    pub eos_token_id: u32,
    #[serde(default)]
    pub normalize_before: bool,
    /// Positions as Marian itself computes them (models trained with
    /// Marian and packed from its own files, like HPLT's): its timescales
    /// are spaced by ln(10000) / (d/2 - 1) rather than / (d/2).
    #[serde(default)]
    pub marian_positions: bool,
    #[serde(default = "yes")]
    pub share_encoder_decoder_embeddings: bool,
}

fn yes() -> bool {
    true
}

impl Config {
    /// Whether this is the architecture run here.
    pub fn check(&self) -> std::result::Result<(), String> {
        if self.normalize_before {
            return Err("pre-norm Marian models aren't supported".into());
        }
        if !self.share_encoder_decoder_embeddings {
            return Err("models with separate vocabularies aren't supported".into());
        }
        if !self.d_model.is_multiple_of(self.encoder_attention_heads)
            || !self.d_model.is_multiple_of(self.decoder_attention_heads)
            || !self.d_model.is_multiple_of(32)
        {
            return Err("the model's dimensions don't fit".into());
        }
        Ok(())
    }
}

/// Used by `models/translation/tool`, which packs the models.
/// Writes `tensors` (a Hugging Face Marian checkpoint's) as GGUF: matrices
/// q8_0, the rest f32; the copies of the shared embedding and the
/// positions (computed) left out.
#[allow(dead_code)]
pub fn write_gguf(
    tensors: impl IntoIterator<Item = (String, Tensor)>,
    out: &mut (impl std::io::Write + std::io::Seek),
) -> Result<()> {
    let mut tensors: HashMap<String, Tensor> = tensors.into_iter().collect();
    // Tied weights are saved once, under whichever name the converter kept.
    if !tensors.contains_key("model.shared.weight") {
        let kept = [
            "model.encoder.embed_tokens.weight",
            "model.decoder.embed_tokens.weight",
            "lm_head.weight",
        ]
        .into_iter()
        .find_map(|n| tensors.get(n).cloned())
        .ok_or_else(|| candle_core::Error::Msg("no shared embedding".into()))?;
        tensors.insert("model.shared.weight".into(), kept);
    }
    let mut q = Vec::new();
    for (name, t) in tensors {
        if name.ends_with("embed_tokens.weight")
            || name.ends_with("embed_positions.weight")
            || name == "lm_head.weight"
        {
            continue;
        }
        let t = t.to_dtype(DType::F32)?;
        let matrix = t.rank() == 2 && name.ends_with(".weight") && t.dim(1)? % 32 == 0;
        let kind = if matrix {
            GgmlDType::Q8_0
        } else {
            GgmlDType::F32
        };
        q.push((name, QTensor::quantize(&t, kind)?));
    }
    q.sort_by(|a, b| a.0.cmp(&b.0));
    let refs: Vec<(&str, &QTensor)> = q.iter().map(|(n, t)| (n.as_str(), t)).collect();
    gguf_file::write(out, &[], &refs)
}

/// The weights read from GGUF.
struct Weights {
    tensors: HashMap<String, Arc<QTensor>>,
    device: Device,
}

impl Weights {
    fn read<R: Read + Seek>(reader: &mut R, device: &Device) -> Result<Self> {
        let content = gguf_file::Content::read(reader)?;
        let mut tensors = HashMap::new();
        for name in content.tensor_infos.keys() {
            let t = content.tensor(reader, name, device)?;
            tensors.insert(name.clone(), Arc::new(t));
        }
        Ok(Self {
            tensors,
            device: device.clone(),
        })
    }

    fn q(&self, name: &str) -> Result<Arc<QTensor>> {
        self.tensors
            .get(name)
            .cloned()
            .ok_or_else(|| candle_core::Error::Msg(format!("no tensor {name}")))
    }

    fn f(&self, name: &str) -> Result<Tensor> {
        self.q(name)?.dequantize(&self.device)
    }

    fn linear(&self, prefix: &str) -> Result<Linear> {
        Ok(Linear {
            weight: QMatMul::from_arc(self.q(&format!("{prefix}.weight"))?)?,
            bias: Some(self.f(&format!("{prefix}.bias"))?),
        })
    }

    fn norm(&self, prefix: &str) -> Result<LayerNorm> {
        Ok(LayerNorm::new(
            self.f(&format!("{prefix}.weight"))?,
            self.f(&format!("{prefix}.bias"))?,
            1e-5,
        ))
    }
}

struct Linear {
    weight: QMatMul,
    bias: Option<Tensor>,
}

impl Module for Linear {
    fn forward(&self, xs: &Tensor) -> Result<Tensor> {
        let ys = self.weight.forward(xs)?;
        match &self.bias {
            Some(b) => ys.broadcast_add(b),
            None => Ok(ys),
        }
    }
}

/// Sinusoidal positions, computed rather than stored.
struct Positions {
    emb: Embedding,
}

impl Positions {
    fn new(cfg: &Config, dev: &Device) -> Result<Self> {
        let (n, dim) = (cfg.max_position_embeddings, cfg.d_model);
        let half = (dim / 2) as f32;
        let step = 10000f32.ln()
            / if cfg.marian_positions {
                half - 1.
            } else {
                half
            };
        let inv: Vec<f32> = (0..dim / 2).map(|i| (-(i as f32) * step).exp()).collect();
        let len = inv.len();
        let inv = Tensor::from_vec(inv, (1, len), dev)?;
        let t = Tensor::arange(0u32, n as u32, dev)?
            .to_dtype(DType::F32)?
            .reshape((n, 1))?;
        let f = t.matmul(&inv)?;
        let w = Tensor::cat(&[&f.sin()?, &f.cos()?], 1)?.contiguous()?;
        Ok(Self {
            emb: Embedding::new(w, dim),
        })
    }

    fn forward(&self, len: usize, past: usize, dev: &Device) -> Result<Tensor> {
        Tensor::arange(past as u32, (past + len) as u32, dev)?.apply(&self.emb)
    }
}

struct Attention {
    q: Linear,
    k: Linear,
    v: Linear,
    out: Linear,
    scaling: f64,
    heads: usize,
    head_dim: usize,
    /// The decoder's own keys and values so far.
    cache: Option<(Tensor, Tensor)>,
    /// The encoder's keys and values: the same for every decoding step.
    cross: Option<(Tensor, Tensor)>,
    causal: bool,
}

impl Attention {
    fn new(w: &Weights, prefix: &str, d: usize, heads: usize, causal: bool) -> Result<Self> {
        let head_dim = d / heads;
        Ok(Self {
            q: w.linear(&format!("{prefix}.q_proj"))?,
            k: w.linear(&format!("{prefix}.k_proj"))?,
            v: w.linear(&format!("{prefix}.v_proj"))?,
            out: w.linear(&format!("{prefix}.out_proj"))?,
            scaling: (head_dim as f64).powf(-0.5),
            heads,
            head_dim,
            cache: None,
            cross: None,
            causal,
        })
    }

    fn shape(&self, t: &Tensor, b: usize) -> Result<Tensor> {
        t.reshape((b, (), self.heads, self.head_dim))?
            .transpose(1, 2)?
            .contiguous()
    }

    fn forward(
        &mut self,
        xs: &Tensor,
        kv: Option<&Tensor>,
        mask: Option<&Tensor>,
    ) -> Result<Tensor> {
        let (b, tgt, _) = xs.dims3()?;
        let q = (xs.apply(&self.q)? * self.scaling)?;
        let (k, v) = match kv {
            None => {
                let k = self.shape(&xs.apply(&self.k)?, b)?;
                let v = self.shape(&xs.apply(&self.v)?, b)?;
                if self.causal {
                    let kv = match &self.cache {
                        None => (k, v),
                        Some((pk, pv)) => (Tensor::cat(&[pk, &k], 2)?, Tensor::cat(&[pv, &v], 2)?),
                    };
                    self.cache = Some(kv.clone());
                    kv
                } else {
                    (k, v)
                }
            }
            Some(kv) => match &self.cross {
                Some(cross) => cross.clone(),
                None => {
                    let k = self.shape(&kv.apply(&self.k)?, b)?;
                    let v = self.shape(&kv.apply(&self.v)?, b)?;
                    self.cross = Some((k.clone(), v.clone()));
                    (k, v)
                }
            },
        };
        let shape = (b * self.heads, (), self.head_dim);
        let q = self.shape(&q, b)?.reshape(shape)?;
        let k = k.reshape(shape)?;
        let v = v.reshape(shape)?;
        let w = q.matmul(&k.transpose(1, 2)?)?;
        let w = match mask {
            None => w,
            Some(m) => w.broadcast_add(m)?,
        };
        let p = candle_nn::ops::softmax_last_dim(&w)?;
        p.matmul(&v)?
            .reshape((b, self.heads, tgt, self.head_dim))?
            .transpose(1, 2)?
            .reshape((b, tgt, self.head_dim * self.heads))?
            .apply(&self.out)
    }

    fn reset(&mut self) {
        self.cache = None;
        self.cross = None;
    }
}

struct EncoderLayer {
    attn: Attention,
    attn_norm: LayerNorm,
    act: Activation,
    fc1: Linear,
    fc2: Linear,
    norm: LayerNorm,
}

impl EncoderLayer {
    fn new(w: &Weights, cfg: &Config, p: &str) -> Result<Self> {
        Ok(Self {
            attn: Attention::new(
                w,
                &format!("{p}.self_attn"),
                cfg.d_model,
                cfg.encoder_attention_heads,
                false,
            )?,
            attn_norm: w.norm(&format!("{p}.self_attn_layer_norm"))?,
            act: cfg.activation_function,
            fc1: w.linear(&format!("{p}.fc1"))?,
            fc2: w.linear(&format!("{p}.fc2"))?,
            norm: w.norm(&format!("{p}.final_layer_norm"))?,
        })
    }

    fn forward(&mut self, xs: &Tensor) -> Result<Tensor> {
        let xs = (self.attn.forward(xs, None, None)? + xs)?.apply(&self.attn_norm)?;
        let ff = xs.apply(&self.fc1)?.apply(&self.act)?.apply(&self.fc2)?;
        (ff + xs)?.apply(&self.norm)
    }
}

struct DecoderLayer {
    attn: Attention,
    attn_norm: LayerNorm,
    act: Activation,
    cross: Attention,
    cross_norm: LayerNorm,
    fc1: Linear,
    fc2: Linear,
    norm: LayerNorm,
}

impl DecoderLayer {
    fn new(w: &Weights, cfg: &Config, p: &str) -> Result<Self> {
        let (d, h) = (cfg.d_model, cfg.decoder_attention_heads);
        Ok(Self {
            attn: Attention::new(w, &format!("{p}.self_attn"), d, h, true)?,
            attn_norm: w.norm(&format!("{p}.self_attn_layer_norm"))?,
            act: cfg.activation_function,
            cross: Attention::new(w, &format!("{p}.encoder_attn"), d, h, false)?,
            cross_norm: w.norm(&format!("{p}.encoder_attn_layer_norm"))?,
            fc1: w.linear(&format!("{p}.fc1"))?,
            fc2: w.linear(&format!("{p}.fc2"))?,
            norm: w.norm(&format!("{p}.final_layer_norm"))?,
        })
    }

    fn forward(&mut self, xs: &Tensor, enc: &Tensor, mask: &Tensor) -> Result<Tensor> {
        let xs = (self.attn.forward(xs, None, Some(mask))? + xs)?.apply(&self.attn_norm)?;
        let xs = (self.cross.forward(&xs, Some(enc), None)? + &xs)?.apply(&self.cross_norm)?;
        let ff = xs.apply(&self.fc1)?.apply(&self.act)?.apply(&self.fc2)?;
        (ff + xs)?.apply(&self.norm)
    }

    fn reset(&mut self) {
        self.attn.reset();
        self.cross.reset();
    }
}

/// The whole network: encoder, decoder and the output layer (the shared
/// embedding, quantized).
pub struct Network {
    cfg: Config,
    device: Device,
    /// The shared embedding, kept quantized: rows are dequantized as
    /// they're looked up, not the whole table up front (some 125 MB in
    /// f32 for a 60k-word vocabulary).
    embed: Arc<QTensor>,
    positions: Positions,
    encoder: Vec<EncoderLayer>,
    decoder: Vec<DecoderLayer>,
    scale: Option<f64>,
    lm_head: Linear,
    final_logits_bias: Tensor,
}

impl Network {
    /// The network from `config` and its GGUF weights (for
    /// `models/translation/tool`, which holds them in memory).
    #[allow(dead_code)]
    pub fn load(cfg: Config, gguf: &[u8]) -> Result<Self> {
        Self::read(cfg, &mut std::io::Cursor::new(gguf))
    }

    /// The network from `config` and its GGUF weights, read from `reader`
    /// (a file's, say, without holding all of it in memory first).
    pub fn read<R: Read + Seek>(cfg: Config, reader: &mut R) -> Result<Self> {
        let w = Weights::read(reader, &Device::Cpu)?;
        Self::from_weights(cfg, w)
    }

    /// The network from `config` and its GGUF weights, every tensor of the
    /// file by name (mapped from it, say: `local_ai::mapped`).
    #[allow(dead_code)]
    pub fn from_tensors(cfg: Config, tensors: HashMap<String, Arc<QTensor>>) -> Result<Self> {
        Self::from_weights(
            cfg,
            Weights {
                tensors,
                device: Device::Cpu,
            },
        )
    }

    fn from_weights(cfg: Config, w: Weights) -> Result<Self> {
        cfg.check().map_err(candle_core::Error::Msg)?;
        let device = w.device.clone();
        let shared = w.q("model.shared.weight")?;
        match shared.shape().dims() {
            [_, d] if *d == cfg.d_model && d.is_multiple_of(shared.dtype().block_size()) => {}
            _ => {
                return Err(candle_core::Error::Msg(
                    "the shared embedding's shape is wrong".into(),
                ));
            }
        }
        let embed = shared.clone();
        let encoder = (0..cfg.encoder_layers)
            .map(|i| EncoderLayer::new(&w, &cfg, &format!("model.encoder.layers.{i}")))
            .collect::<Result<_>>()?;
        let decoder = (0..cfg.decoder_layers)
            .map(|i| DecoderLayer::new(&w, &cfg, &format!("model.decoder.layers.{i}")))
            .collect::<Result<_>>()?;
        let target = cfg.decoder_vocab_size.unwrap_or(cfg.vocab_size);
        let final_logits_bias = w.f("final_logits_bias")?;
        if final_logits_bias.dims() != [1, target] {
            return Err(candle_core::Error::Msg(
                "final_logits_bias's shape is wrong".into(),
            ));
        }
        Ok(Self {
            positions: Positions::new(&cfg, &device)?,
            scale: cfg.scale_embedding.then(|| (cfg.d_model as f64).sqrt()),
            lm_head: Linear {
                weight: QMatMul::from_arc(shared)?,
                bias: None,
            },
            final_logits_bias,
            embed,
            encoder,
            decoder,
            device,
            cfg,
        })
    }

    pub fn config(&self) -> &Config {
        &self.cfg
    }

    fn embedded(&self, ids: &Tensor, past: usize) -> Result<Tensor> {
        let mut xs = self.embed.embedding(ids)?;
        if let Some(s) = self.scale {
            xs = (xs * s)?;
        }
        let positions = self.positions.forward(ids.dim(1)?, past, &self.device)?;
        xs.broadcast_add(&positions.unsqueeze(0)?)
    }

    /// `ids` (one sentence's, ending with the end-of-sentence id)
    /// translated greedily: the most likely next token each step, up to
    /// `longest` tokens. The ids, without the start and end ones.
    pub fn translate(&mut self, ids: &[u32], longest: usize) -> Result<Vec<u32>> {
        for l in &mut self.decoder {
            l.reset();
        }
        let input = Tensor::new(ids, &self.device)?.unsqueeze(0)?;
        let mut enc = self.embedded(&input, 0)?;
        for l in &mut self.encoder {
            enc = l.forward(&enc)?;
        }
        let mut out = vec![self.cfg.decoder_start_token_id];
        for step in 0..longest {
            let past = if step == 0 { 0 } else { out.len() - 1 };
            let xs = Tensor::new(&out[past..], &self.device)?.unsqueeze(0)?;
            let len = xs.dim(1)?;
            let mask: Vec<f32> = (0..len)
                .flat_map(|i| (0..len).map(move |j| if j > i { f32::NEG_INFINITY } else { 0. }))
                .collect();
            let mask = Tensor::from_vec(mask, (len, len), &self.device)?;
            let mut xs = self.embedded(&xs, past)?;
            for l in &mut self.decoder {
                xs = l.forward(&xs, &enc, &mask)?;
            }
            let logits = self
                .lm_head
                .forward(&xs)?
                .broadcast_add(&self.final_logits_bias)?
                .squeeze(0)?;
            let last = logits.get(logits.dim(0)? - 1)?;
            let mut last = last.to_vec1::<f32>()?;
            // Never the padding token (Hugging Face's bad_words_ids).
            if let Some(pad) = last.get_mut(self.cfg.pad_token_id as usize) {
                *pad = f32::NEG_INFINITY;
            }
            let next = last
                .iter()
                .enumerate()
                .max_by(|a, b| a.1.total_cmp(b.1))
                .map_or(self.cfg.eos_token_id, |(i, _)| i as u32);
            if next == self.cfg.eos_token_id {
                break;
            }
            out.push(next);
        }
        for l in &mut self.decoder {
            l.reset();
        }
        Ok(out.split_off(1))
    }
}
