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
//!   up (`QTensor::embedding`), not the whole table up front (622 MB for
//!   0.6B, 1.2 GB for 1.7B), and it is the output layer too when tied.
//! - Matrices are multiplied where they lie in the file (`Matrix`), never
//!   kept in candle's repacked copy; a long prompt repacks one layer at a
//!   time while it reads it (`forward_until`).
//! - Keys and values are kept once (`Cache`), sized to the request, not
//!   twice at the model's full context, and as f16 for long requests.
//! - Attention is two matrix multiplications over the cached keys and
//!   values (queries of a key-value head together), not one query at a
//!   time, so prefill stays fast as the prompt grows.
//! - Positions are computed only as far as `MAX_POSITIONS`.
use crate::manage::local_ai::mapped::{Matrix, TensorSource};
use candle_core::quantized::{QMatMul, QTensor, gguf_file};
use candle_core::{DType, Device, Module, Result, Tensor, bail};
use candle_nn::kv_cache::KvCache;

/// The furthest position computed: every request fits the summaries'
/// context (`summarize::CONTEXT_TOKENS`).
pub const MAX_POSITIONS: usize = 4096;
/// Tokens read in one step (attention's scores for a step are
/// `heads × PREFILL_CHUNK × context` floats: 64 MB at most here).
const PREFILL_CHUNK: usize = 256;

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
    q_norm: Norm,
    k_norm: Norm,
    ffn_norm: Norm,
    matrices: Matrices<Matrix>,
}

/// A layer's matrices: as kept (`Matrix`), or repacked for a pass over many
/// tokens (`QMatMul`).
struct Matrices<M> {
    q: M,
    k: M,
    v: M,
    o: M,
    gate: M,
    up: M,
    down: M,
}

impl Matrices<Matrix> {
    fn packed(&self) -> Result<Matrices<QMatMul>> {
        Ok(Matrices {
            q: self.q.packed()?,
            k: self.k.packed()?,
            v: self.v.packed()?,
            o: self.o.packed()?,
            gate: self.gate.packed()?,
            up: self.up.packed()?,
            down: self.down.packed()?,
        })
    }
}

trait Multiply {
    fn multiply(&self, x: &Tensor) -> Result<Tensor>;
}

impl Multiply for Matrix {
    fn multiply(&self, x: &Tensor) -> Result<Tensor> {
        self.forward(x)
    }
}

impl Multiply for QMatMul {
    fn multiply(&self, x: &Tensor) -> Result<Tensor> {
        self.forward(x)
    }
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
    fn matrix(&mut self, name: &str, rows: Option<usize>, cols: usize) -> Result<Matrix> {
        let t = self.tensor(name)?;
        match (t.shape().dims(), rows) {
            ([r, c], Some(rows)) if *r == rows && *c == cols => {}
            ([r, c], None) if *r > 0 && *r <= 1 << 18 && *c == cols => {}
            _ => bail!("{name} has the wrong shape"),
        }
        Matrix::new(t)
    }
}

/// Requests of at least this many tokens keep their keys and values as
/// f16, as llama.cpp does: half the memory (450 MB rather than 900 at the
/// 1.7B model's full context), for a quarter longer to write each token.
/// Shorter ones keep f32, as fast as ever.
const HALF_FROM: usize = 1024;

/// The keys and values of the tokens seen, per layer, sized to one
/// request (prompt and answer).
pub struct Cache {
    layers: Vec<KvCache>,
    len: usize,
    capacity: usize,
    dtype: DType,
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
    embedding: Matrix,
    head: Option<Matrix>,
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
            let ffn = gate.rows();
            layers.push(Layer {
                attn_norm: file.norm(&name("attn_norm"), config.hidden)?,
                q_norm: file.norm(&name("attn_q_norm"), config.head_dim)?,
                k_norm: file.norm(&name("attn_k_norm"), config.head_dim)?,
                ffn_norm: file.norm(&name("ffn_norm"), config.hidden)?,
                matrices: Matrices {
                    q: file.matrix(&name("attn_q"), Some(attn), config.hidden)?,
                    k: file.matrix(&name("attn_k"), Some(kv), config.hidden)?,
                    v: file.matrix(&name("attn_v"), Some(kv), config.hidden)?,
                    o: file.matrix(&name("attn_output"), Some(config.hidden), attn)?,
                    up: file.matrix(&name("ffn_up"), Some(ffn), config.hidden)?,
                    down: file.matrix(&name("ffn_down"), Some(config.hidden), ffn)?,
                    gate,
                },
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
        let embedding = Matrix::new(embedding)?;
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
        let dtype = if capacity >= HALF_FROM {
            DType::F16
        } else {
            DType::F32
        };
        self.cache_as(capacity, dtype)
    }

    /// `cache`, keeping keys and values as `dtype` (f16 or f32).
    pub fn cache_as(&self, capacity: usize, dtype: DType) -> Cache {
        let capacity = capacity.clamp(1, MAX_POSITIONS);
        Cache {
            layers: (0..self.config.layers)
                .map(|_| KvCache::new(2, capacity))
                .collect(),
            len: 0,
            capacity,
            dtype,
        }
    }

    /// Reads `ids` after the tokens `cache` holds, and returns the logits
    /// for the token after the last (one per vocabulary entry).
    pub fn forward(&self, ids: &[u32], cache: &mut Cache) -> Result<Vec<f32>> {
        match self.forward_until(ids, cache, || false)? {
            Some(logits) => Ok(logits),
            None => bail!("stopped"),
        }
    }

    /// `forward`, asking `stop` between layers: `None` once it says to,
    /// the cache then of no further use.
    ///
    /// Many tokens go through one layer after another, `PREFILL_CHUNK` at a
    /// time, with that layer's matrices repacked (`Matrix::packed`) for as
    /// long as it reads them: as fast as candle's repacked kernels, without
    /// a second copy of the whole model.
    pub fn forward_until(
        &self,
        ids: &[u32],
        cache: &mut Cache,
        stop: impl Fn() -> bool,
    ) -> Result<Option<Vec<f32>>> {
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
        let device = Device::Cpu;
        let mut chunks = ids
            .chunks(PREFILL_CHUNK)
            .map(|chunk| {
                let input = Tensor::new(chunk, &device)?;
                self.embedding.tensor().embedding(&input)?.unsqueeze(0)
            })
            .collect::<Result<Vec<_>>>()?;
        let dtype = cache.dtype;
        for (layer, kv) in self.layers.iter().zip(cache.layers.iter_mut()) {
            if stop() {
                return Ok(None);
            }
            let mut kv = Keys { kv, dtype };
            if l == 1 {
                chunks[0] = self.block(layer, &layer.matrices, &chunks[0], &mut kv, cache.len)?;
                continue;
            }
            let packed = layer.matrices.packed()?;
            let mut offset = cache.len;
            for h in &mut chunks {
                let n = h.dim(1)?;
                *h = self.block(layer, &packed, h, &mut kv, offset)?;
                offset += n;
            }
        }
        cache.len += l;
        let Some(h) = chunks.last() else {
            bail!("nothing to read");
        };
        let last = h.narrow(1, h.dim(1)? - 1, 1)?;
        let last = self.norm.forward(&last)?;
        let logits = match &self.head {
            Some(head) => head.forward(&last)?,
            None => self.embedding.forward(&last)?,
        };
        Ok(Some(logits.flatten_all()?.to_dtype(DType::F32)?.to_vec1()?))
    }

    /// A layer over `h` (1 × l × hidden), the tokens after the `offset`
    /// that `kv` holds, its keys and values added to `kv`.
    fn block<M: Multiply>(
        &self,
        layer: &Layer,
        matrices: &Matrices<M>,
        h: &Tensor,
        kv: &mut Keys,
        offset: usize,
    ) -> Result<Tensor> {
        let l = h.dim(1)?;
        let c = &self.config;
        let mask = mask(l, offset, c.heads / c.kv_heads, &Device::Cpu)?;
        let cos = self.cos.narrow(0, offset, l)?;
        let sin = self.sin.narrow(0, offset, l)?;
        let x = layer.attn_norm.forward(h)?;
        let x = self.attention(layer, matrices, &x, kv, mask.as_ref(), &cos, &sin)?;
        let h = (h + x)?;
        let x = layer.ffn_norm.forward(&h)?;
        let gate = matrices.gate.multiply(&x)?;
        let up = matrices.up.multiply(&x)?;
        let x = matrices.down.multiply(&(gate.silu()? * up)?)?;
        h + x
    }

    /// A layer's attention over `x` (1 × l × hidden), its keys and values
    /// added to `kv`.
    #[allow(clippy::too_many_arguments)]
    fn attention<M: Multiply>(
        &self,
        layer: &Layer,
        matrices: &Matrices<M>,
        x: &Tensor,
        kv: &mut Keys,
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
        let q = heads(matrices.q.multiply(x)?, Some(&layer.q_norm), c.heads)?;
        let k = heads(matrices.k.multiply(x)?, Some(&layer.k_norm), c.kv_heads)?;
        let v = heads(matrices.v.multiply(x)?, None, c.kv_heads)?;
        let q = candle_nn::rotary_emb::rope(&q, cos, sin)?;
        let k = candle_nn::rotary_emb::rope(&k, cos, sin)?;
        // Every key and value so far: views into the cache, not copies.
        let (k, v) = kv
            .kv
            .append(&k.to_dtype(kv.dtype)?, &v.to_dtype(kv.dtype)?)?;
        // f16 ones: many queries in f32, the keys and values widened once
        // for all of them (f16 multiplications took a third longer); one in
        // f16, as widening every key for each token took three times as long.
        let dtype = if l == 1 { kv.dtype } else { DType::F32 };
        let (k, v) = (k.to_dtype(dtype)?, v.to_dtype(dtype)?);
        // The queries a key-value head serves, together: 1 × kv × (g·l) × d.
        let scale = 1. / (c.head_dim as f64).sqrt();
        let q = (q.reshape((1, c.kv_heads, groups * l, c.head_dim))? * scale)?.to_dtype(dtype)?;
        let scores = q.matmul(&k.t()?)?.to_dtype(DType::F32)?;
        let scores = match mask {
            Some(mask) => scores.broadcast_add(mask)?,
            None => scores,
        };
        let probs = candle_nn::ops::softmax_last_dim(&scores)?;
        let out = probs.to_dtype(dtype)?.matmul(&v)?.to_dtype(DType::F32)?;
        let out = out
            .reshape((1, c.heads, l, c.head_dim))?
            .transpose(1, 2)?
            .reshape((1, l, c.heads * c.head_dim))?;
        matrices.o.multiply(&out)
    }
}

/// A layer's keys and values, and the type they're kept as.
struct Keys<'a> {
    kv: &'a mut KvCache,
    dtype: DType,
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
