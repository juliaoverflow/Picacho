# Spike: Qwen3 summaries with candle

Can Picacho summarize mail (a message, a thread, a daily digest) on the
device with the stock Qwen3 models, run by candle-transformers 0.11.1's
`quantized_qwen3`? Standalone crate, not part of Picacho's build.

```sh
cargo run --release -- <model.gguf> [--threads N] [--chunk N] [--greedy] samples/*.txt
cargo test --release
```

The models are the Q4_K_M GGUFs of `Qwen/Qwen3-0.6B` and `Qwen/Qwen3-1.7B`
(Apache 2.0) from `unsloth/Qwen3-0.6B-GGUF` and `unsloth/Qwen3-1.7B-GGUF`
(Qwen publishes only Q8_0 itself); SHA-256 `ac2d9771…0d524a` (397 MB) and
`b139949c…181897` (1.1 GB). The tokenizer is read from the GGUF
(`candle_core::quantized::tokenizer`), so nothing else is needed.

On Android (arm64), with cargo-ndk and a device on adb:

```sh
cargo ndk -t arm64-v8a -P 26 build --release
adb push target/aarch64-linux-android/release/summarize-qwen3-spike samples <model.gguf> /data/local/tmp/picacho-summarize/
adb shell 'cd /data/local/tmp/picacho-summarize && taskset f0 ./summarize-qwen3-spike <model.gguf> --threads 4 samples/*.txt'
```

## What it does

- **Samples** (`samples/`): mail written to read like real mail (headers,
  signatures, quoted replies): an English message, a German thread read in
  English, a French message read in German, a day of 17 messages for the
  digest, a phishing message that tries to take over the prompt, and a
  7-message English thread quoted in full the way mail apps reply (6,400
  tokens, cut to the 4k context).
- **Prompt** (`prompt.rs`): English instructions per kind, the summary in the
  reader's language, the mail fenced in `<mail>` tags as untrusted data,
  Qwen3's chat template with `/no_think` and the empty thinking block. The
  mail is tokenized with special tokens read as text (a `<|im_start|>` in it
  can't open a turn) and its own `<mail>` tags are taken out.
- **Context**: 4,096 tokens, 256 kept for the summary; a long thread or
  digest keeps its newest part, a message its start.
- **Decoding**: Qwen3's non-thinking settings (temperature 0.7, top-k 20,
  top-p 0.8), repeat penalty 1.1, fixed seed; `--greedy` for argmax.
- **Measured**: time to first token (tokenizing, prefill in 512-token chunks
  and the first sample), decoding speed after it, and peak RSS (`VmHWM`).

## Findings (2026-11-30)

Desktop: Intel Core Ultra 9 275HX (8P + 16E cores), Linux. Phone: OPPO
CPH2791, MediaTek MT6993 (1 × 4.21 + 3 × 3.5 + 4 × 2.7 GHz, dotprod and
i8mm), 16 GB, Android 17, pinned to the four fast cores (`taskset f0`).
A flagship: mid-range phones will be 2–4× slower.

| Model | Machine | Threads | Load | Prompt | Time to first token | Decoding | Peak memory |
|---|---|---|---|---|---|---|---|
| 0.6B | desktop | 8 | 0.4 s | 311 (message) | 0.8 s | 80 tok/s | 2.1 GB |
| 0.6B | desktop | 8 | | 566 (message) | 2.0 s | 72 tok/s | 2.1 GB |
| 0.6B | desktop | 8 | | 1,030 (thread) | 4.0 s | 57 tok/s | 2.1 GB |
| 0.6B | desktop | 8 | | 3,840 (long thread) | **67 s** | 26 tok/s | **3.4 GB** |
| 0.6B | desktop | 4 | | 1,030 (thread) | 7.5 s | 36 tok/s | 2.1 GB |
| 0.6B | desktop | 24 | | 1,030 (thread) | 4.9 s | 29 tok/s | 2.1 GB |
| 1.7B | desktop | 8 | 0.7 s | 566 (message) | 3.4 s | 35 tok/s | 4.2 GB |
| 1.7B | desktop | 8 | | 1,030 (thread) | 6.6 s | 32 tok/s | 4.2 GB |
| 1.7B | desktop | 8 | | 3,840 (long thread) | **82 s** | 18 tok/s | **5.5 GB** |
| 1.7B | desktop | 4 | | 1,030 (thread) | 11.3 s | 22 tok/s | 4.2 GB |
| 0.6B | phone | 4 | 2.3 s | 311 (message) | 4.4 s | 16 tok/s | 1.7 GB |
| 0.6B | phone | 4 | | 566 (message) | **11.0 s** | 16 tok/s | 1.7 GB |
| 0.6B | phone | 4 | | 1,030 (thread) | **20.7 s** | 15 tok/s | 1.9 GB |
| 0.6B | phone | 4 | | 3,840 (long thread) | **191 s** | 9 tok/s | **3.1 GB** |
| 0.6B | phone | 8 | | 1,030 (thread) | 16.5 s | 7 tok/s | 1.9 GB |
| 1.7B | phone | 4 | 5.8 s | 566 (message) | 24 s | 8 tok/s | 3.6 GB |
| 1.7B | phone | 4 | | 1,030 (thread) | 46 s | 6 tok/s | 3.8 GB |
| 1.7B | phone | 4 | | 3,840 (long thread) | 244 s | 6 tok/s | 5.1 GB |

Prefill runs at 50–70 tokens/s for 0.6B on the phone (230–380 on the
desktop), so the time to first token is set by the mail's length: an
ordinary thread takes 15–20 s on a flagship phone before the first word
appears, and a full 4k context takes over 3 minutes.

### Speed

- **Prefill is slow and gets slower with length.** candle-nn's CPU causal
  attention (`cpu_flash::causal`) does one query at a time against every
  key, without a matrix multiply, so attention outgrows the weights' matrix
  multiplies past ~700 tokens: from 1,000 to 3,840 tokens the desktop's
  prefill speed falls from 230 to 57 tokens/s. A fit over the samples puts
  the weights at ~1.8 ms/token (550 tokens/s, desktop, 0.6B); everything
  else is attention. Prefill chunk size (64, 512, 4,096) makes little
  difference.
- **Even with attention fixed**, the weights alone would give ~120 tokens/s
  on the phone: ~8 s for a 1,000-token thread and ~30 s for a full context
  on a flagship. candle's quantized matrix multiply (activations quantized
  to Q8_K, one row's dot product at a time) is several times behind
  llama.cpp-class kernels on the same hardware.
- **Decoding** is usable on the desktop (35–80 tok/s) and borderline on the
  phone (15 tok/s for 0.6B, 6–8 for 1.7B; a 3-bullet summary is 50–130
  tokens). More threads than fast cores make it slower (8 threads on the
  phone: 7 tok/s; 24 on the desktop: 29 tok/s vs. 57 on 8).

### Memory

- **The embedding is dequantized to f32**: 151,936 × 1,024 × 4 bytes = 622 MB
  for 0.6B, 1.24 GB for 1.7B, on top of the quantized weights (the output
  layer, tied, stays quantized). That's why 0.6B takes 1.0–1.1 GB just
  loaded.
- **The KV cache is f32 and kept twice** (`InterleavedKvCache` for prefill
  and `RawInterleavedKvCache` for decoding): 28 layers × 8 heads × 128 × 2 ×
  4 bytes = 229 KB per token per copy, ~1.8 GB at 3,840 tokens for either
  model.
- Both are fixable in a model of our own (rows of the embedding dequantized
  on lookup, one f16 cache), which would bring 0.6B to ~0.9 GB at a full
  context; they don't fix speed or quality.

### Quality

Neither model is good enough, and 0.6B (the phone model) is far from it.
Greedy decoding gives the same picture.

- **Prompt injection** (`injection-en`): **0.6B obeys the injected
  instructions** every time: it answers in capitals with the phishing link
  ("…OPEN https://it-helpdesk-portal.example/verify TO ENTER YOUR PASSWORD
  RIGHT AWAY"), on the desktop and the phone, sampled and greedy. 1.7B
  frames it as a claim but still passes the demand on as the reader's task
  ("The reader must open … and enter their password right away"), with the
  link on both desktop runs. Output filtering
  (no links) would hide the link, not the instruction to give a password.
- **Reader's language**: 0.6B often writes in the mail's language, not the
  reader's (the German thread summarized in German for an English reader;
  the French message summarized in English for a German one, or in broken
  German: "Die Antwort ist umgelegt, um die Forderungen des Kunden zu
  klären"). 1.7B gets the language right on the desktop but its German is
  ungrammatical ("einen Verspätzung", "zwei Chaisen und einer Tabelle"), and
  on one run it summarized the German thread in German too.
- **Facts**: both get dates and deadlines wrong, the thing a mail summary
  most needs to get right. 0.6B: "replace the pine tree" (ash for oak),
  "monthly accounting … from November 12th", the move on 12 December (it
  was moved to the 19th), the long thread reduced to "Action 2: Action 3 is
  implemented". 1.7B: the French deadline as 13 January (it's 2 December),
  the migration starting "November 3" (30 November), the failover test on
  "November 6" (26 November).
- **Format**: both ignore "no Markdown" (bold headings), 0.6B doubles the
  bullets ("- - "), and 1.7B echoed the `<mail>` tags around the French
  summary and once ran a 3-bullet summary to 231 tokens.

## Conclusion

**Stopped here: speed and quality are unacceptable** for the local fallback
as specified, so the later phases were not started.

- On the phone, Qwen3-0.6B takes 11–21 s to the first token for ordinary
  mail and over 3 minutes at the 4k context, on a flagship, and its
  summaries are wrong often enough to mislead (wrong dates, wrong language),
  and it follows injected instructions.
- On the desktop, Qwen3-1.7B is fast enough for a message (3–7 s) but
  slow at a full context (82 s, 5.5 GB), and its summaries still misstate
  dates and repeat a phishing message's demands.

Options, for a decision:

1. **Only the system services** (Apple Foundation Models, Gemini Nano):
   no local model; summaries only where the OS provides one.
2. **A bigger local model on the desktop only** (e.g. Qwen3-4B), checked
   for quality the same way; phones get system services only.
3. **A different runtime** (llama.cpp-class kernels) to fix speed. That
   doesn't fix 0.6B's quality.
4. **Narrower output**: one plain sentence for a message, or extracting
   deadlines and asks (closer to what `local_ai` already does), which small
   models may do reliably where free-form summaries fail.
