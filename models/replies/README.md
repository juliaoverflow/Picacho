---
license: mit
library_name: picacho
tags:
- email
- smart-reply
- multilingual
---

# Echo Replies: the reply suggestion model

The model behind **Settings → Local AI → Suggest replies**. It reads a
received message and offers a few short replies under it, worded in the
message's language: a meeting request gets "That works for me." and "Let me
check my calendar.", a German one "Das passt mir." and "Ich schaue in meinen
Kalender.", news of a new job "Congratulations!". Choosing one starts a reply
with it written in, ready to send or to go on writing.

It doesn't write text. It picks from the replies in `catalog.json`: 59 of
them, each worded by hand in 37 languages (38 codes: Chinese in simplified
and traditional characters). So every suggestion is a sentence a person
wrote, and the model stays small and fast enough to run whenever a message
opens.

| File | Used on | Runtime |
| --- | --- | --- |
| `replies-v2.bin` | every platform | Picacho's own (`NativeTagger` in `src/manage/local_ai/runtime.rs`) |

Like the other models, it isn't kept in git: it is published on Hugging Face
as [pinaltech/echo-replies](https://huggingface.co/pinaltech/echo-replies),
and Picacho downloads it from there when the feature is turned on, checking
its size and SHA-256 (`REPLIES` in `src/manage/local_ai/mod.rs`). While a
new version is marked `local: true` in `src/manage/local_ai/mod.rs`, Picacho
installs it from this directory (or `PICACHO_LOCAL_MODELS`). Before releasing
the app that names a new version, upload the model file and this README,
then flip `local` to `false`:

```sh
hf upload pinaltech/echo-replies models/replies/replies-v2.bin replies-v2.bin
hf upload pinaltech/echo-replies models/replies/README.md README.md
```

## Languages

English, Spanish, German, French, Portuguese, Italian, Dutch, Swedish,
Danish, Norwegian, Polish, Russian, Ukrainian, Czech, Slovak, Croatian,
Bulgarian, Romanian, Hungarian, Finnish, Greek, Turkish, Arabic, Persian,
Hebrew, Hindi, Bengali, Indonesian, Malay, Vietnamese, Thai, Japanese,
Chinese (simplified and traditional), Korean, Tagalog, Swahili and Catalan:
the date model's languages.

The wordings were written for this catalog and haven't been reviewed by
native speakers yet. Where a language marks the speaker's gender in the
verb (Hebrew, Hindi, Polish, Russian…), most wordings are phrased to avoid
it; a few in Hindi ("मैं इसे देखता हूँ।", "मैं जाँच करके बताता हूँ।") are
masculine. Review before relying on them.

## How it works

1. **Cleaning.** The body up to the sender's signature (`--`, mobile footers
   like `Sent from my iPhone`) or a forwarded/quoted original (`-----`,
   `_____`, `On ... wrote:`, `Am ... schrieb:`, `Le ... a écrit:`,
   `El ... escribió:`), without quoted lines (`>`), at most 4,000 characters.
2. **Words.** The sign-in code model's (`../otp/features.py`): lowercase
   runs of letters, marks and digits, with scripts written without spaces
   split into pairs of characters.
3. **Features** (`features.py`). The subject's words, 4-character word
   prefixes (`SP:`), and bigrams (`SB:`); the body's words (first 160),
   4-character prefixes (`BP:`, first 80), and bigrams (`BB:`); the words,
   prefixes, and concepts of up to four question lines (`?`, `？`, `؟`, `¿`,
   `;`, and Greek `;`); the words and concepts of the closing substantive
   line (`LW:`, `LC:`); the **concepts** (`lexicon.json`: 41 concepts, ~4,985
   stems across all 38 languages) of the body and subject; question counts,
   subject question marker, exclamation, body length, reply/forward/bracket
   subject tags (`re`, `fwd`, `repotag`, `tag`), quoted-thread marker, clock
   times, URLs, currency amounts, percentages, `#123` numbers, standalone
   numeric codes, ALL-CAPS subject words, and emoji groups. Everything is
   hashed into 131,072 slots (`1 << 17`).
4. **Network.** The features, summed into 64 hidden units, then a softmax
   over the 59 replies and "none" (mail that wants no reply): 8,392,572
   parameters. The embedding is stored as 8-bit integers with a scale per
   row (`PICAWHN1` format): 8.93 MB.
5. **Suggestions** (`src/manage/local_ai/replies.rs`). Nothing when "none"
   wins; else the likeliest replies (at most four, each at least 3%),
   worded in the message's language. The language is told from the script
   of its letters and, among languages sharing one, their common words
   (`stopwords.json`) and particular letters (ñ, ø, ő, ș…); when it can't be
   told, the computer's language is used, or English. What the person
   chooses makes it likelier (up to three times), and a reply turned away
   ("Don't Suggest This") isn't offered again; this history stays on the
   device and can be forgotten in Settings.

The app also offers nothing for mail from addresses like `no-reply@`, for
mailing lists (`List-Unsubscribe`), sign-in codes, receipts and package
updates, and for drafts and sent mail.

## Data

`languages.py`, `phrases_a.py`–`phrases_d.py`, `phrases_extra_en.py`,
`phrases_extra_west.py`, `phrases_extra_east.py`, `phrases_extra_global.py`,
`data_auto.py`, `data_hard.py`, and `data.py` write the synthetic mail;
nothing in it is real.

- **Human mail** spans 33 situations across all 38 languages (8,844 situation
  templates total: 18 per situation in English, 6–8 per situation across the
  other 37 languages), covering formal business, casual coworker, friend and
  family, terse mobile, implicit questions without `?`, neutral context
  preambles, natural compound pairs, situation-specific subjects, quoted
  reply tails, and hard human near-misses using transactional words (orders,
  invoices, receipts, passwords, newsletters, PRs, cancelled flights).
- **Automated mail (`none`)** (`data_auto.py`) covers 14 real-world no-reply
  categories in English (orders, shipping/delivery, refunds, receipts,
  OTP/2FA/security, newsletters/digests, promos/carts, GitHub/Jira/calendar
  notifications, social alerts, out-of-office auto-replies, support tickets,
  bounces, surveys, finance/legal/travel) plus 8 paired automated templates
  per language across all 37 other languages.

Training drops 14% of individual features, all lexical words/prefixes on 22%
of messages, and all concepts on 15% (mutually exclusive), so both lexical
and concept paths generalize independently.

## Training

```sh
python3 train.py --quick     # fast check on held-out + real-world suite
python3 train.py --held-out  # 600k held-out wording eval + real-world suite
python3 train.py --sweep     # compare dim, hidden size, dropout, L2, weights
python3 train.py             # full run: replies-v2.bin, classes.json, parity.json, eval.json
```

Pass `--device auto|cuda|cpu` (default `auto`: uses an NVIDIA CUDA GPU when
PyTorch with CUDA is installed, else pure-numpy CPU). You can reuse
`../otp/.venv/bin/python train.py --device cuda` or create a local venv with
`numpy` and `torch`.

`train.py` first trains a 600,000-message model on half the wordings and
evaluates it on 24,000 messages from the unseen half across all 38 languages
plus the independent 252-case real-world suite (`eval_real.py`, spanning all
38 languages, hard human near-misses, quoted threads, and 39 real-world
automated emails). It then trains the published 8-bit model on 2,000,000
messages across all wordings using two-stage hard-example weighting (12
epochs discovery + 24 epochs weighted with cosine LR decay).

| Evaluation (8-bit quantized) | Human top-1 fits | Main fit in top 3 | No-reply found | Human wrongly none |
| --- | ---: | ---: | ---: | ---: |
| Held-out wordings (24k, 38 langs) | **69.4%** (en: **89.0%**) | **74.5%** | **96.8%** | 0.36% (71/19,713) |
| Real-world suite, half-wording model (252 cases) | **98.1%** (209/213) | **100.0%** (213/213) | **100.0%** (39/39) | **0/213** |
| Final model, fresh synthetic (24k, 38 langs) | **100.0%** | **99.8%** | **100.0%** | **0/19,697** |
| Final model, real-world suite (252 cases) | **99.5%** (212/213) | **99.5%** (212/213) | **100.0%** (39/39) | **0/213** |

For comparison, `replies-v1.bin` scored 184/252 (73.0%) overall on the same
252-case real-world suite: 177/213 (83.1%) human top-1, 194/213 (91.1%)
human top-3, and 7/39 (17.9%) automated mail found.

Afterwards update `REPLIES`' file name, size, and SHA-256 in
`src/manage/local_ai/mod.rs`. `parity.json` holds 24 messages whose features,
vectors, and top scores the app must reproduce (`cargo test replies`), and
`eval.json` holds 6,000 held-out messages in every language checked by the
app's tests.

`catalog.json`'s wordings can change without retraining. Its list of
replies can't: the model's outputs are in `classes.json`'s order.
