//! candle's Marian (candle-transformers' models/marian.rs) with q8_0
//! weights: every matrix multiplication quantized, the layer norms, biases
//! and positions in f32. `write_gguf` turns a Hugging Face Marian checkpoint
//! (its model.safetensors)
//! into the GGUF file it reads.
use candle_core::quantized::{GgmlDType, QTensor, gguf_file};
use candle_core::{DType, Device, Module, Result, Tensor};
use candle_nn::LayerNorm;
use candle_transformers::models::marian::Config;
use candle_transformers::quantized_nn::{Embedding, Linear, layer_norm, linear};
use candle_transformers::quantized_var_builder::VarBuilder;
use std::sync::Arc;

/// Writes `weights`' tensors (safetensors) as GGUF: matrices q8_0, the rest f32.
pub fn write_gguf(weights: &std::path::Path, out: &std::path::Path) -> anyhow::Result<()> {
    let tensors = candle_core::safetensors::load(weights, &Device::Cpu)?;
    let mut q = Vec::new();
    for (name, t) in tensors {
        // Tied or computed: the shared embedding is the only copy kept.
        if name.ends_with("embed_tokens.weight")
            || name.ends_with("embed_positions.weight")
            || name == "lm_head.weight"
        {
            continue;
        }
        let t = t.to_dtype(DType::F32)?;
        let matrix = t.rank() == 2 && name.ends_with(".weight") && t.dim(1)? % 32 == 0;
        let kind = if matrix { GgmlDType::Q8_0 } else { GgmlDType::F32 };
        q.push((name, QTensor::quantize(&t, kind)?));
    }
    let refs: Vec<(&str, &QTensor)> = q.iter().map(|(n, t)| (n.as_str(), t)).collect();
    let mut f = std::fs::File::create(out)?;
    gguf_file::write(&mut f, &[], &refs)?;
    Ok(())
}

struct Positions {
    emb: candle_nn::Embedding,
}

impl Positions {
    fn new(cfg: &Config, dev: &Device) -> Result<Self> {
        let (n, dim) = (cfg.max_position_embeddings, cfg.d_model);
        let inv: Vec<f32> = (0..dim)
            .step_by(2)
            .map(|i| 1f32 / 10000f32.powf(i as f32 / dim as f32))
            .collect();
        let len = inv.len();
        let inv = Tensor::from_vec(inv, (1, len), dev)?;
        let t = Tensor::arange(0u32, n as u32, dev)?
            .to_dtype(DType::F32)?
            .reshape((n, 1))?;
        let f = t.matmul(&inv)?;
        let w = Tensor::cat(&[&f.sin()?, &f.cos()?], 1)?.contiguous()?;
        Ok(Self {
            emb: candle_nn::Embedding::new(w, dim),
        })
    }
    fn forward(&self, ids: &Tensor, past: usize) -> Result<Tensor> {
        let len = ids.dim(1)?;
        Tensor::arange(past as u32, (past + len) as u32, ids.device())?.apply(&self.emb)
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
    cache: Option<(Tensor, Tensor)>,
    /// The encoder's keys and values, the same for every decoding step.
    cross: Option<(Tensor, Tensor)>,
    decoder: bool,
}

impl Attention {
    fn new(cfg: &Config, heads: usize, decoder: bool, vb: VarBuilder) -> Result<Self> {
        let d = cfg.d_model;
        let head_dim = d / heads;
        Ok(Self {
            q: linear(d, d, vb.pp("q_proj"))?,
            k: linear(d, d, vb.pp("k_proj"))?,
            v: linear(d, d, vb.pp("v_proj"))?,
            out: linear(d, d, vb.pp("out_proj"))?,
            scaling: (head_dim as f64).powf(-0.5),
            heads,
            head_dim,
            cache: None,
            cross: None,
            decoder,
        })
    }

    fn shape(&self, t: &Tensor, b: usize) -> Result<Tensor> {
        t.reshape((b, (), self.heads, self.head_dim))?
            .transpose(1, 2)?
            .contiguous()
    }

    fn forward(&mut self, xs: &Tensor, kv: Option<&Tensor>, mask: Option<&Tensor>) -> Result<Tensor> {
        let (b, tgt, _) = xs.dims3()?;
        let q = (xs.apply(&self.q)? * self.scaling)?;
        let (k, v) = match kv {
            None => {
                let k = self.shape(&xs.apply(&self.k)?, b)?;
                let v = self.shape(&xs.apply(&self.v)?, b)?;
                if self.decoder {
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
            Some(kv) => {
                if self.cross.is_none() {
                    let k = self.shape(&kv.apply(&self.k)?, b)?;
                    let v = self.shape(&kv.apply(&self.v)?, b)?;
                    self.cross = Some((k, v));
                }
                self.cross.clone().unwrap()
            }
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
    act: candle_nn::Activation,
    fc1: Linear,
    fc2: Linear,
    norm: LayerNorm,
}

impl EncoderLayer {
    fn new(cfg: &Config, vb: VarBuilder) -> Result<Self> {
        Ok(Self {
            attn: Attention::new(cfg, cfg.encoder_attention_heads, false, vb.pp("self_attn"))?,
            attn_norm: layer_norm(cfg.d_model, 1e-5, vb.pp("self_attn_layer_norm"))?,
            act: cfg.activation_function,
            fc1: linear(cfg.d_model, cfg.encoder_ffn_dim, vb.pp("fc1"))?,
            fc2: linear(cfg.encoder_ffn_dim, cfg.d_model, vb.pp("fc2"))?,
            norm: layer_norm(cfg.d_model, 1e-5, vb.pp("final_layer_norm"))?,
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
    act: candle_nn::Activation,
    cross: Attention,
    cross_norm: LayerNorm,
    fc1: Linear,
    fc2: Linear,
    norm: LayerNorm,
}

impl DecoderLayer {
    fn new(cfg: &Config, vb: VarBuilder) -> Result<Self> {
        Ok(Self {
            attn: Attention::new(cfg, cfg.decoder_attention_heads, true, vb.pp("self_attn"))?,
            attn_norm: layer_norm(cfg.d_model, 1e-5, vb.pp("self_attn_layer_norm"))?,
            act: cfg.activation_function,
            cross: Attention::new(cfg, cfg.decoder_attention_heads, true, vb.pp("encoder_attn"))?,
            cross_norm: layer_norm(cfg.d_model, 1e-5, vb.pp("encoder_attn_layer_norm"))?,
            fc1: linear(cfg.d_model, cfg.decoder_ffn_dim, vb.pp("fc1"))?,
            fc2: linear(cfg.decoder_ffn_dim, cfg.d_model, vb.pp("fc2"))?,
            norm: layer_norm(cfg.d_model, 1e-5, vb.pp("final_layer_norm"))?,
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

pub struct Encoder {
    embed: Embedding,
    positions: Positions,
    layers: Vec<EncoderLayer>,
    scale: Option<f64>,
}

impl Encoder {
    pub fn forward(&mut self, ids: &Tensor, past: usize) -> Result<Tensor> {
        let mut xs = ids.apply(&self.embed)?;
        if let Some(s) = self.scale {
            xs = (xs * s)?;
        }
        let mut xs = xs.broadcast_add(&self.positions.forward(&xs, past)?.unsqueeze(0)?)?;
        for l in &mut self.layers {
            xs = l.forward(&xs)?;
        }
        Ok(xs)
    }
}

pub struct MTModel {
    encoder: Encoder,
    embed: Embedding,
    positions: Positions,
    layers: Vec<DecoderLayer>,
    scale: Option<f64>,
    lm_head: Linear,
    final_logits_bias: Tensor,
}

impl MTModel {
    pub fn new(cfg: &Config, vb: VarBuilder) -> Result<Self> {
        let dev = vb.device().clone();
        let shared_q: Arc<QTensor> = vb.get((cfg.vocab_size, cfg.d_model), "model.shared.weight")?;
        let embed = Embedding::new(cfg.vocab_size, cfg.d_model, vb.pp("model.shared"))?;
        let scale = cfg.scale_embedding.then(|| (cfg.d_model as f64).sqrt());
        let enc = vb.pp("model.encoder.layers");
        let dec = vb.pp("model.decoder.layers");
        let target = cfg.decoder_vocab_size.unwrap_or(cfg.vocab_size);
        Ok(Self {
            encoder: Encoder {
                embed: embed.clone(),
                positions: Positions::new(cfg, &dev)?,
                layers: (0..cfg.encoder_layers)
                    .map(|i| EncoderLayer::new(cfg, enc.pp(i)))
                    .collect::<Result<_>>()?,
                scale,
            },
            embed,
            positions: Positions::new(cfg, &dev)?,
            layers: (0..cfg.decoder_layers)
                .map(|i| DecoderLayer::new(cfg, dec.pp(i)))
                .collect::<Result<_>>()?,
            scale,
            lm_head: Linear::from_arc(shared_q, None)?,
            final_logits_bias: vb.get((1, target), "final_logits_bias")?.dequantize(&dev)?,
        })
    }

    pub fn encoder(&mut self) -> &mut Encoder {
        &mut self.encoder
    }

    pub fn decode(&mut self, ids: &Tensor, enc: &Tensor, past: usize) -> Result<Tensor> {
        let len = ids.dim(1)?;
        let mask: Vec<f32> = (0..len)
            .flat_map(|i| (0..len).map(move |j| if j > i { f32::NEG_INFINITY } else { 0. }))
            .collect();
        let mask = Tensor::from_vec(mask, (len, len), ids.device())?;
        let mut xs = ids.apply(&self.embed)?;
        if let Some(s) = self.scale {
            xs = (xs * s)?;
        }
        let mut xs = xs.broadcast_add(&self.positions.forward(&xs, past)?.unsqueeze(0)?)?;
        for l in &mut self.layers {
            xs = l.forward(&xs, enc, &mask)?;
        }
        self.lm_head.forward(&xs)?.broadcast_add(&self.final_logits_bias)
    }

    pub fn reset_kv_cache(&mut self) {
        for l in &mut self.layers {
            l.reset();
        }
    }
}
