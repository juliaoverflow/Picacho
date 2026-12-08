//! Qwen3 (the dense models, as Alibaba published them), run on the CPU with
//! candle from its GGUF file: every matrix multiplication with the file's
//! quantized weights (Q4_K, Q6_K…), the norms and positions f32.
//!
//! The architecture is Hugging Face's Qwen3ForCausalLM: pre-norm decoder
//! layers with grouped-query attention, RMS norms on each head's queries
//! and keys, rotary positions (the "neox" halves, as GGUF keeps Qwen's
//! weights unpermuted), a SwiGLU feed-forward, and the output tied to the
//! embedding where the file has no `output.weight`.
//!
//! Written for the summaries' budget rather than taken from
//! candle-transformers (`spikes/summarize-qwen3` measured that one):
//! - The embedding stays quantized: rows are dequantized as they're looked
//!   up (`QMatMul::embedding`), not the whole table up front (622 MB for
//!   0.6B, 1.2 GB for 1.7B), and it is the output layer too when tied.
//! - Keys and values are kept once (`Cache`), sized to the request, not
//!   twice at the model's full context.
//! - Attention is two matrix multiplications over the cached keys and
//!   values (queries of a key-value head together), not one query at a
//!   time, so prefill stays fast as the prompt grows.
//! - Positions are computed only as far as `MAX_POSITIONS`.
//! - Decoding multiplies a token's row by the query, key and value
//!   matrices (and the gate and up ones) in one pass where the CPU has a
//!   kernel for it (`project`).
use crate::manage::local_ai::mapped::TensorSource;
use candle_core::quantized::{QMatMul, QTensor, gguf_file};
use candle_core::{DType, Device, Module, Result, Tensor, bail};
use candle_nn::kv_cache::KvCache;
use std::sync::Arc;

/// The furthest position computed: every request fits the summaries'
/// context (`summarize::CONTEXT_TOKENS`).
pub const MAX_POSITIONS: usize = 4096;

/// What of the file's metadata the network needs, checked to be in bounds
/// before anything is allocated by it.
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub layers: usize,
    pub heads: usize,
    pub kv_heads: usize,
    pub head_dim: usize,
    pub hidden: usize,
    pub vocab: usize,
    pub eps: f64,
    pub rope_theta: f64,
}

impl Config {
    /// The configuration the GGUF metadata gives, for a "qwen3" file.
    pub fn from_gguf(content: &gguf_file::Content) -> Result<Config> {
        let get = |key: &str| match content.metadata.get(key) {
            Some(v) => Ok(v),
            None => bail!("the model names no {key}"),
        };
        let architecture = get("general.architecture")?.to_string()?;
        if architecture != "qwen3" {
            bail!("the model is a {architecture}, not a qwen3");
        }
        let int = |key: &str| -> Result<usize> { Ok(get(key)?.to_u32()? as usize) };
        let float = |key: &str| -> Result<f64> { Ok(get(key)?.to_f32()? as f64) };
        let embedding = content
            .tensor_infos
            .get("token_embd.weight")
            .map(|t| t.shape.dims().to_vec());
        let vocab = match embedding.as_deref() {
            Some([vocab, _]) => *vocab,
            _ => bail!("the model has no embedding"),
        };
        let config = Config {
            layers: int("qwen3.block_count")?,
            heads: int("qwen3.attention.head_count")?,
            kv_heads: int("qwen3.attention.head_count_kv")?,
            head_dim: int("qwen3.attention.key_length")?,
            hidden: int("qwen3.embedding_length")?,
            vocab,
            eps: float("qwen3.attention.layer_norm_rms_epsilon")?,
            rope_theta: float("qwen3.rope.freq_base")?,
        };
        config.check()?;
        Ok(config)
    }

    /// Whether the numbers are a network this runs, within bounds.
    pub fn check(&self) -> Result<()> {
        let within = |n: usize, most: usize| n > 0 && n <= most;
        if !(within(self.layers, 256)
            && within(self.heads, 256)
            && within(self.kv_heads, self.heads)
            && within(self.head_dim, 512)
            && within(self.hidden, 32_768)
            && within(self.vocab, 1 << 20))
            || !self.heads.is_multiple_of(self.kv_heads)
            || !self.head_dim.is_multiple_of(2)
            || !(self.eps > 0. && self.eps < 1.)
            || !(self.rope_theta > 1. && self.rope_theta.is_finite())
        {
            bail!("the model's configuration isn't one Picacho runs: {self:?}");
        }
        Ok(())
    }
}

/// An RMS norm: its weights, and epsilon.
struct Norm {
    weight: Tensor,
    eps: f32,
}

impl Norm {
    fn forward(&self, x: &Tensor) -> Result<Tensor> {
        candle_nn::ops::rms_norm(&x.contiguous()?, &self.weight, self.eps)
    }
}

struct Layer {
    attn_norm: Norm,
    q: QMatMul,
    k: QMatMul,
    v: QMatMul,
    o: QMatMul,
    q_norm: Norm,
    k_norm: Norm,
    ffn_norm: Norm,
    gate: QMatMul,
    up: QMatMul,
    down: QMatMul,
}

/// Reading the network's tensors from its file, each checked for shape.
struct Weights<'a, R: TensorSource> {
    content: &'a gguf_file::Content,
    reader: &'a mut R,
    device: &'a Device,
    eps: f32,
}

impl<R: TensorSource> Weights<'_, R> {
    fn tensor(&mut self, name: &str) -> Result<QTensor> {
        self.reader.tensor(self.content, name, self.device)
    }

    /// A norm's weights, `len` of them.
    fn norm(&mut self, name: &str, len: usize) -> Result<Norm> {
        let weight = self
            .tensor(name)?
            .dequantize(self.device)?
            .to_dtype(DType::F32)?;
        if weight.dims() != [len] {
            bail!("{name} has the wrong shape");
        }
        Ok(Norm {
            weight,
            eps: self.eps,
        })
    }

    /// A matrix of `rows` (any, where none) × `cols`.
    fn matrix(&mut self, name: &str, rows: Option<usize>, cols: usize) -> Result<QMatMul> {
        let t = self.tensor(name)?;
        match (t.shape().dims(), rows) {
            ([r, c], Some(rows)) if *r == rows && *c == cols => {}
            ([r, c], None) if *r > 0 && *r <= 1 << 18 && *c == cols => {}
            _ => bail!("{name} has the wrong shape"),
        }
        QMatMul::from_arc(Arc::new(t))
    }
}

/// A matrix's rows.
fn rows(m: &QMatMul) -> usize {
    match m {
        QMatMul::QTensor(t) => t.shape().dims()[0],
        QMatMul::Tensor(t) | QMatMul::TensorF16(t) => t.dims()[0],
    }
}

/// The keys and values of the tokens seen, per layer, sized to one
/// request (prompt and answer).
pub struct Cache {
    layers: Vec<KvCache>,
    len: usize,
    capacity: usize,
}

#[cfg_attr(not(test), allow(dead_code))]
impl Cache {
    /// Tokens seen so far.
    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

/// A loaded Qwen3.
pub struct Qwen3 {
    config: Config,
    /// The embedding, quantized; the output layer too when `head` is none.
    embedding: QMatMul,
    head: Option<QMatMul>,
    layers: Vec<Layer>,
    norm: Norm,
    cos: Tensor,
    sin: Tensor,
}

impl Qwen3 {
    /// The network in a GGUF file whose header is `content`, its tensors
    /// from `reader` (the file mapped, `mapped::Gguf`).
    pub fn load<R: TensorSource>(content: &gguf_file::Content, reader: &mut R) -> Result<Qwen3> {
        let config = Config::from_gguf(content)?;
        let device = Device::Cpu;
        let eps = config.eps as f32;
        let mut file = Weights {
            content,
            reader,
            device: &device,
            eps,
        };
        let attn = config.heads * config.head_dim;
        let kv = config.kv_heads * config.head_dim;
        let mut layers = Vec::with_capacity(config.layers);
        for i in 0..config.layers {
            let name = |part: &str| format!("blk.{i}.{part}.weight");
            let gate = file.matrix(&name("ffn_gate"), None, config.hidden)?;
            let ffn = rows(&gate);
            layers.push(Layer {
                attn_norm: file.norm(&name("attn_norm"), config.hidden)?,
                q: file.matrix(&name("attn_q"), Some(attn), config.hidden)?,
                k: file.matrix(&name("attn_k"), Some(kv), config.hidden)?,
                v: file.matrix(&name("attn_v"), Some(kv), config.hidden)?,
                o: file.matrix(&name("attn_output"), Some(config.hidden), attn)?,
                q_norm: file.norm(&name("attn_q_norm"), config.head_dim)?,
                k_norm: file.norm(&name("attn_k_norm"), config.head_dim)?,
                ffn_norm: file.norm(&name("ffn_norm"), config.hidden)?,
                up: file.matrix(&name("ffn_up"), Some(ffn), config.hidden)?,
                down: file.matrix(&name("ffn_down"), Some(config.hidden), ffn)?,
                gate,
            });
        }
        let embedding = file.tensor("token_embd.weight")?;
        if embedding.shape().dims() != [config.vocab, config.hidden] {
            bail!("the embedding has the wrong shape");
        }
        if !config.hidden.is_multiple_of(embedding.dtype().block_size()) {
            bail!("the embedding's rows aren't whole blocks");
        }
        // Kept quantized whatever its type, its rows looked up as needed.
        let embedding = QMatMul::QTensor(Arc::new(embedding));
        let head = if content.tensor_infos.contains_key("output.weight") {
            Some(file.matrix("output.weight", Some(config.vocab), config.hidden)?)
        } else {
            None
        };
        let norm = file.norm("output_norm.weight", config.hidden)?;
        let (cos, sin) = rope_tables(config.head_dim, config.rope_theta, &device)?;
        Ok(Qwen3 {
            config,
            embedding,
            head,
            layers,
            norm,
            cos,
            sin,
        })
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    /// A cache for a request of at most `capacity` tokens (at most
    /// `MAX_POSITIONS`); its memory is taken as the first tokens arrive.
    pub fn cache(&self, capacity: usize) -> Cache {
        let capacity = capacity.clamp(1, MAX_POSITIONS);
        Cache {
            layers: (0..self.config.layers)
                .map(|_| KvCache::new(2, capacity))
                .collect(),
            len: 0,
            capacity,
        }
    }

    /// Reads `ids` after the tokens `cache` holds, and returns the logits
    /// for the token after the last (one per vocabulary entry).
    pub fn forward(&self, ids: &[u32], cache: &mut Cache) -> Result<Vec<f32>> {
        let l = ids.len();
        if l == 0 {
            bail!("nothing to read");
        }
        if cache.len + l > cache.capacity {
            bail!("the request is longer than its cache");
        }
        if let Some(&bad) = ids.iter().find(|&&id| id as usize >= self.config.vocab) {
            bail!("token {bad} is outside the vocabulary");
        }
        let offset = cache.len;
        let device = Device::Cpu;
        let input = Tensor::new(ids, &device)?;
        let mut h = self.embedding.embedding(&input)?.unsqueeze(0)?;
        let mask = mask(l, offset, self.config.heads / self.config.kv_heads, &device)?;
        let cos = self.cos.narrow(0, offset, l)?;
        let sin = self.sin.narrow(0, offset, l)?;
        for (layer, kv) in self.layers.iter().zip(cache.layers.iter_mut()) {
            let x = layer.attn_norm.forward(&h)?;
            let x = self.attention(layer, &x, kv, mask.as_ref(), &cos, &sin)?;
            h = (h + x)?;
            let x = layer.ffn_norm.forward(&h)?;
            let [gate, up] = project([&layer.gate, &layer.up], &x)?;
            let x = layer.down.forward(&(gate.silu()? * up)?)?;
            h = (h + x)?;
        }
        cache.len += l;
        let last = h.narrow(1, l - 1, 1)?;
        let last = self.norm.forward(&last)?;
        let logits = match &self.head {
            Some(head) => head.forward(&last)?,
            None => self.embedding.forward(&last)?,
        };
        logits.flatten_all()?.to_dtype(DType::F32)?.to_vec1()
    }

    /// A layer's attention over `x` (1 × l × hidden), its keys and values
    /// added to `kv`.
    fn attention(
        &self,
        layer: &Layer,
        x: &Tensor,
        kv: &mut KvCache,
        mask: Option<&Tensor>,
        cos: &Tensor,
        sin: &Tensor,
    ) -> Result<Tensor> {
        let c = &self.config;
        let (_, l, _) = x.dims3()?;
        let groups = c.heads / c.kv_heads;
        let heads = |t: Tensor, norm: Option<&Norm>, n: usize| -> Result<Tensor> {
            let t = t.reshape((1, l, n, c.head_dim))?;
            let t = match norm {
                Some(norm) => norm.forward(&t)?,
                None => t,
            };
            t.transpose(1, 2)?.contiguous()
        };
        let [q, k, v] = project([&layer.q, &layer.k, &layer.v], x)?;
        let q = heads(q, Some(&layer.q_norm), c.heads)?;
        let k = heads(k, Some(&layer.k_norm), c.kv_heads)?;
        let v = heads(v, None, c.kv_heads)?;
        let q = candle_nn::rotary_emb::rope(&q, cos, sin)?;
        let k = candle_nn::rotary_emb::rope(&k, cos, sin)?;
        // Every key and value so far: views into the cache, not copies.
        let (k, v) = kv.append(&k, &v)?;
        // The queries a key-value head serves, together: 1 × kv × (g·l) × d.
        let q = q.reshape((1, c.kv_heads, groups * l, c.head_dim))?;
        let scale = 1. / (c.head_dim as f64).sqrt();
        let scores = (q.matmul(&k.t()?)? * scale)?;
        let scores = match mask {
            Some(mask) => scores.broadcast_add(mask)?,
            None => scores,
        };
        let probs = candle_nn::ops::softmax_last_dim(&scores)?;
        let out = probs.matmul(&v)?;
        let out = out
            .reshape((1, c.heads, l, c.head_dim))?
            .transpose(1, 2)?
            .reshape((1, l, c.heads * c.head_dim))?;
        layer.o.forward(&out)
    }
}

/// `x` times each of `matrices`: in one pass where `x` is one row
/// (decoding) and the CPU has a kernel for it (ARM's dot products,
/// AVX-512), sharing the row's quantization; else one by one.
fn project<const N: usize>(matrices: [&QMatMul; N], x: &Tensor) -> Result<[Tensor; N]> {
    let rows: usize = x.dims().iter().rev().skip(1).product();
    let quantized: Option<Vec<&QTensor>> = matrices
        .iter()
        .map(|m| match m {
            QMatMul::QTensor(t) => Some(t.as_ref()),
            _ => None,
        })
        .collect();
    if rows == 1
        && let Some(tensors) = quantized
        && let Some(out) = QTensor::gemv_fused_shared_lhs(&tensors, &x.contiguous()?)?
        && let Ok(out) = <[Tensor; N]>::try_from(out)
    {
        return Ok(out);
    }
    let mut out = Vec::with_capacity(N);
    for m in matrices {
        out.push(m.forward(x)?);
    }
    match <[Tensor; N]>::try_from(out) {
        Ok(out) => Ok(out),
        Err(_) => bail!("a projection is missing"),
    }
}

/// The causal mask for `l` queries after `offset` tokens, each of
/// `groups` query heads per key-value head in turn (rows `g·l + i`):
/// 0 where a query may see a key, −∞ after it. None for one query, which
/// sees them all.
fn mask(l: usize, offset: usize, groups: usize, device: &Device) -> Result<Option<Tensor>> {
    if l == 1 {
        return Ok(None);
    }
    let keys = offset + l;
    let mut data = vec![0f32; groups * l * keys];
    for g in 0..groups {
        for i in 0..l {
            let row = (g * l + i) * keys;
            for value in &mut data[row + offset + i + 1..row + keys] {
                *value = f32::NEG_INFINITY;
            }
        }
    }
    Ok(Some(Tensor::from_vec(data, (groups * l, keys), device)?))
}

/// The rotary positions' cosines and sines, `MAX_POSITIONS` × d/2.
fn rope_tables(head_dim: usize, theta: f64, device: &Device) -> Result<(Tensor, Tensor)> {
    let half = head_dim / 2;
    let mut cos = Vec::with_capacity(MAX_POSITIONS * half);
    let mut sin = Vec::with_capacity(MAX_POSITIONS * half);
    for position in 0..MAX_POSITIONS {
        for i in 0..half {
            let frequency = 1. / theta.powf((2 * i) as f64 / head_dim as f64);
            let angle = position as f64 * frequency;
            cos.push(angle.cos() as f32);
            sin.push(angle.sin() as f32);
        }
    }
    Ok((
        Tensor::from_vec(cos, (MAX_POSITIONS, half), device)?,
        Tensor::from_vec(sin, (MAX_POSITIONS, half), device)?,
    ))
}
