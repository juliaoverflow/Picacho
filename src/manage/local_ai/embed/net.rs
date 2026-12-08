//! A BERT encoder (XLM-RoBERTa's, as multilingual-e5-small is), run on the
//! CPU with candle from its GGUF file: every matrix multiplication with the
//! file's quantized weights (Q8_0), the norms, biases and positions f32.
//!
//! The architecture is Hugging Face's BertModel/XLMRobertaModel without
//! its pooler: the token, position and token-type embeddings summed and
//! normalized, then post-norm encoder layers (self-attention over every
//! token, then a GELU feed-forward, each added back and layer-normalized).
//! The sentence's vector is the tokens' mean (or the first token's, where
//! the file says so), scaled to length one.
//!
//! As with Qwen3 (`summarize::net`), the token embedding stays quantized
//! and its rows are dequantized as they're looked up: it is most of the
//! file (250,000 rows), and a sentence reads a few hundred of them. One
//! sentence is read at a time, so there is no padding and no mask.
use crate::manage::local_ai::mapped::TensorSource;
use candle_core::quantized::{QMatMul, QTensor, gguf_file};
use candle_core::{D, DType, Device, Module, Result, Tensor, bail};
use std::sync::Arc;

/// How the tokens' states become the sentence's vector (GGUF's
/// `bert.pooling_type`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pooling {
    /// The tokens' mean (1).
    Mean,
    /// The first token's (2).
    Cls,
}

/// What of the file's metadata the network needs, checked to be in bounds
/// before anything is allocated by it.
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub layers: usize,
    pub heads: usize,
    pub hidden: usize,
    pub ffn: usize,
    pub vocab: usize,
    /// The positions the network has embeddings for: the longest sentence.
    pub positions: usize,
    pub eps: f64,
    pub pooling: Pooling,
}

impl Config {
    /// The configuration the GGUF metadata gives, for a "bert" file.
    pub fn from_gguf(content: &gguf_file::Content) -> Result<Config> {
        let get = |key: &str| match content.metadata.get(key) {
            Some(v) => Ok(v),
            None => bail!("the model names no {key}"),
        };
        let architecture = get("general.architecture")?.to_string()?;
        if architecture != "bert" {
            bail!("the model is a {architecture}, not a bert");
        }
        let int = |key: &str| -> Result<usize> { Ok(get(key)?.to_u32()? as usize) };
        let vocab = match content
            .tensor_infos
            .get("token_embd.weight")
            .map(|t| t.shape.dims().to_vec())
            .as_deref()
        {
            Some([vocab, _]) => *vocab,
            _ => bail!("the model has no embedding"),
        };
        let pooling = match content.metadata.get("bert.pooling_type") {
            None => Pooling::Mean,
            Some(v) => match v.to_u32()? {
                1 => Pooling::Mean,
                2 => Pooling::Cls,
                other => bail!("the model pools its tokens in a way Picacho doesn't ({other})"),
            },
        };
        let config = Config {
            layers: int("bert.block_count")?,
            heads: int("bert.attention.head_count")?,
            hidden: int("bert.embedding_length")?,
            ffn: int("bert.feed_forward_length")?,
            vocab,
            positions: int("bert.context_length")?,
            eps: get("bert.attention.layer_norm_epsilon")?.to_f32()? as f64,
            pooling,
        };
        config.check()?;
        Ok(config)
    }

    /// Whether the numbers are a network this runs, within bounds.
    pub fn check(&self) -> Result<()> {
        let within = |n: usize, most: usize| n > 0 && n <= most;
        if !(within(self.layers, 64)
            && within(self.heads, 64)
            && within(self.hidden, 4096)
            && within(self.ffn, 16_384)
            && within(self.vocab, 1 << 20)
            && within(self.positions, 8192))
            || !self.hidden.is_multiple_of(self.heads)
            || !(self.eps > 0. && self.eps < 1.)
        {
            bail!("the model's configuration isn't one Picacho runs: {self:?}");
        }
        Ok(())
    }

    fn head_dim(&self) -> usize {
        self.hidden / self.heads
    }
}

/// A layer norm: its weights, biases and epsilon.
struct Norm {
    weight: Tensor,
    bias: Tensor,
    eps: f32,
}

impl Norm {
    fn forward(&self, x: &Tensor) -> Result<Tensor> {
        candle_nn::ops::layer_norm(&x.contiguous()?, &self.weight, &self.bias, self.eps)
    }
}

/// A quantized matrix and its bias.
struct Linear {
    weight: QMatMul,
    bias: Tensor,
}

impl Linear {
    fn forward(&self, x: &Tensor) -> Result<Tensor> {
        self.weight.forward(x)?.broadcast_add(&self.bias)
    }
}

struct Layer {
    q: Linear,
    k: Linear,
    v: Linear,
    o: Linear,
    attn_norm: Norm,
    up: Linear,
    down: Linear,
    ffn_norm: Norm,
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

    /// A vector of `len` floats.
    fn vector(&mut self, name: &str, len: usize) -> Result<Tensor> {
        let t = self
            .tensor(name)?
            .dequantize(self.device)?
            .to_dtype(DType::F32)?;
        if t.dims() != [len] {
            bail!("{name} has the wrong shape");
        }
        Ok(t)
    }

    /// A table of `rows` × `cols` floats.
    fn table(&mut self, name: &str, rows: usize, cols: usize) -> Result<Tensor> {
        let t = self
            .tensor(name)?
            .dequantize(self.device)?
            .to_dtype(DType::F32)?;
        if t.dims() != [rows, cols] {
            bail!("{name} has the wrong shape");
        }
        Ok(t)
    }

    /// A layer norm over `len` (`<name>.weight`, `<name>.bias`).
    fn norm(&mut self, name: &str, len: usize) -> Result<Norm> {
        Ok(Norm {
            weight: self.vector(&format!("{name}.weight"), len)?,
            bias: self.vector(&format!("{name}.bias"), len)?,
            eps: self.eps,
        })
    }

    /// A matrix of `rows` × `cols` and its bias (`<name>.weight`,
    /// `<name>.bias`).
    fn linear(&mut self, name: &str, rows: usize, cols: usize) -> Result<Linear> {
        let weight_name = format!("{name}.weight");
        let t = self.tensor(&weight_name)?;
        if t.shape().dims() != [rows, cols] {
            bail!("{weight_name} has the wrong shape");
        }
        Ok(Linear {
            weight: QMatMul::from_arc(Arc::new(t))?,
            bias: self.vector(&format!("{name}.bias"), rows)?,
        })
    }
}

/// A loaded encoder.
pub struct Bert {
    config: Config,
    /// The token embedding, quantized, its rows looked up as needed.
    embedding: QMatMul,
    positions: Tensor,
    /// The first token type's embedding (every token is of the first).
    token_type: Option<Tensor>,
    embedding_norm: Norm,
    layers: Vec<Layer>,
}

impl Bert {
    /// The network in a GGUF file whose header is `content`, its tensors
    /// read from `reader`.
    pub fn load<R: TensorSource>(content: &gguf_file::Content, reader: &mut R) -> Result<Bert> {
        let config = Config::from_gguf(content)?;
        let device = Device::Cpu;
        let mut file = Weights {
            content,
            reader,
            device: &device,
            eps: config.eps as f32,
        };
        let h = config.hidden;
        let mut layers = Vec::with_capacity(config.layers);
        for i in 0..config.layers {
            let name = |part: &str| format!("blk.{i}.{part}");
            layers.push(Layer {
                q: file.linear(&name("attn_q"), h, h)?,
                k: file.linear(&name("attn_k"), h, h)?,
                v: file.linear(&name("attn_v"), h, h)?,
                o: file.linear(&name("attn_output"), h, h)?,
                attn_norm: file.norm(&name("attn_output_norm"), h)?,
                up: file.linear(&name("ffn_up"), config.ffn, h)?,
                down: file.linear(&name("ffn_down"), h, config.ffn)?,
                ffn_norm: file.norm(&name("layer_output_norm"), h)?,
            });
        }
        let embedding = file.tensor("token_embd.weight")?;
        if embedding.shape().dims() != [config.vocab, h] {
            bail!("the embedding has the wrong shape");
        }
        if !h.is_multiple_of(embedding.dtype().block_size()) {
            bail!("the embedding's rows aren't whole blocks");
        }
        let embedding = QMatMul::QTensor(Arc::new(embedding));
        let positions = file.table("position_embd.weight", config.positions, h)?;
        let token_type = if content.tensor_infos.contains_key("token_types.weight") {
            let types = file.tensor("token_types.weight")?;
            match types.shape().dims() {
                [rows, cols] if *rows >= 1 && *rows <= 16 && *cols == h => {}
                _ => bail!("token_types.weight has the wrong shape"),
            }
            Some(types.dequantize(&device)?.to_dtype(DType::F32)?.get(0)?)
        } else {
            None
        };
        let embedding_norm = file.norm("token_embd_norm", h)?;
        Ok(Bert {
            config,
            embedding,
            positions,
            token_type,
            embedding_norm,
            layers,
        })
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    /// The vector of the sentence `ids` (its special tokens included), of
    /// `hidden` numbers, length one.
    pub fn embed(&self, ids: &[u32]) -> Result<Vec<f32>> {
        let c = &self.config;
        let l = ids.len();
        if l == 0 {
            bail!("nothing to read");
        }
        if l > c.positions {
            bail!("the sentence is longer than the model reads");
        }
        if let Some(&bad) = ids.iter().find(|&&id| id as usize >= c.vocab) {
            bail!("token {bad} is outside the vocabulary");
        }
        let device = Device::Cpu;
        let input = Tensor::new(ids, &device)?;
        let mut h = self.embedding.embedding(&input)?;
        h = (h + self.positions.narrow(0, 0, l)?)?;
        if let Some(t) = &self.token_type {
            h = h.broadcast_add(t)?;
        }
        let mut h = self.embedding_norm.forward(&h.unsqueeze(0)?)?;
        for layer in &self.layers {
            let x = self.attention(layer, &h)?;
            h = layer.attn_norm.forward(&(h + x)?)?;
            let x = layer.down.forward(&layer.up.forward(&h)?.gelu_erf()?)?;
            h = layer.ffn_norm.forward(&(h + x)?)?;
        }
        let pooled = match c.pooling {
            Pooling::Mean => h.mean(1)?,
            Pooling::Cls => h.narrow(1, 0, 1)?.squeeze(1)?,
        };
        let norm = pooled.sqr()?.sum_keepdim(D::Minus1)?.sqrt()?;
        let unit = pooled.broadcast_div(&(norm + 1e-12)?)?;
        let out: Vec<f32> = unit.flatten_all()?.to_dtype(DType::F32)?.to_vec1()?;
        if out.iter().any(|v| !v.is_finite()) {
            bail!("the model's vector isn't finite");
        }
        Ok(out)
    }

    /// A layer's self-attention over `x` (1 × l × hidden), every token
    /// seeing every other.
    fn attention(&self, layer: &Layer, x: &Tensor) -> Result<Tensor> {
        let c = &self.config;
        let (_, l, _) = x.dims3()?;
        let d = c.head_dim();
        let heads = |t: Tensor| -> Result<Tensor> {
            t.reshape((1, l, c.heads, d))?.transpose(1, 2)?.contiguous()
        };
        let q = heads(layer.q.forward(x)?)?;
        let k = heads(layer.k.forward(x)?)?;
        let v = heads(layer.v.forward(x)?)?;
        let scale = 1. / (d as f64).sqrt();
        let scores = (q.matmul(&k.t()?.contiguous()?)? * scale)?;
        let probs = candle_nn::ops::softmax_last_dim(&scores)?;
        let out = probs
            .matmul(&v)?
            .transpose(1, 2)?
            .reshape((1, l, c.hidden))?;
        layer.o.forward(&out)
    }
}
