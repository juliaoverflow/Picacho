# Spike: OPUS-MT with candle

Can Picacho run Helsinki-NLP's OPUS-MT (Marian) models on the device without
shipping large files? Standalone crate, not part of Picacho's build.

```sh
cargo run --release -- <checkpoint dir> [f32|q8] [threads]
```

The checkpoint dir holds `config.json`, `model.safetensors`, `source.spm` and
`vocab.json` from `Helsinki-NLP/opus-mt-de-en` (its safetensors weights are in
the repository's pull request 6; `main` has only an old-format
`pytorch_model.bin`, which candle can't read).

## Findings (2026-11-30, Linux x86_64, 24 threads)

German → English, an 8-line email, greedy decoding:

| Weights | On disk | Load | Time | Tokens/s | Memory |
|---|---|---|---|---|---|
| fp32 (candle-transformers' Marian) | 298 MB | 0.12 s | 1.41 s | 82 | 326 MB |
| q8_0 (this crate's `quantized.rs`) | 79 MB | 0.04 s | 0.36 s | 325 | 265 MB |
| q8_0, 4 threads | | | 0.32 s | 365 | |
| q8_0, 2 threads | | | 0.56 s | 207 | |
| q8_0, 1 thread | | | 0.76 s | 153 | |

- **Size:** q8_0 is 79 MB per direction, a quarter of fp32, downloaded per
  language pair; nothing needs to ship in the app. The candle runtime adds
  about 5 MB to the binary.
- **Quality:** q8_0's output matches fp32's on the sample (one sentence
  reads better: "I have attached the invoice" vs. "I appended the invoice").
- **Speed:** q8_0 is ~4x faster, partly from keeping the encoder's keys and
  values across decoding steps (candle-transformers recomputes them). A
  phone at a third of one desktop thread would still translate a short email
  in about 2 s.
- **Memory:** ~260 MB, most of it the shared embedding dequantized to f32
  (58k × 512). Keeping it in f16 would save ~60 MB.
- **fp16** fails in candle-transformers' Marian (an f16/f32 add); not
  pursued, since q8_0 is smaller and faster.
- **Android:** builds for aarch64-linux-android with cargo-ndk (no device
  was attached to time it).
- **Tokenizer:** a ~150-line SentencePiece unigram reader (`spm.rs`) is
  enough; no `tokenizers` crate or C++ sentencepiece.

Picacho's version is `src/manage/local_ai/marian` (without
candle-transformers), packed by `models/translation/tool`.
