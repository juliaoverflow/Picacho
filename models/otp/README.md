---
license: mit
library_name: picacho
tags:
- email
- one-time-password
- multilingual
---


# Veil OTP: the sign-in code model

The model behind **Settings → Local AI → Hide sign-in codes**. It decides
whether a number in an email is the message's sign-in, verification or
one-time code, so Picacho can show it as `••••••` in the subject, the message
and notifications.

This directory holds the training code and data; the model files themselves
are published on Hugging Face as
[pinaltech/veil-otp](https://huggingface.co/pinaltech/veil-otp) and aren't
kept in git. Nothing ships inside the app: when the feature is turned on,
Picacho downloads one file from there (`MODELS_URL` in
`src/manage/local_ai/mod.rs`), checks its size and SHA-256, and keeps it in the data directory under `models/`. Turning the feature (or
Local AI) off deletes it, and a model left from an earlier version is deleted
when the new one is installed.

| File | Used on | Runtime |
| --- | --- | --- |
| `otp-v2.bin` | every platform | Picacho's own (`NativeModel` in `src/manage/local_ai/runtime.rs`) |

## Languages

The model is trained on sign-in mail in English, Spanish, German, French,
Portuguese, Italian, Dutch, Swedish, Polish, Japanese, Chinese (simplified
and traditional), Korean, Russian, Ukrainian, Turkish, Arabic, Persian,
Hebrew, Hindi, Bengali, Indonesian, Malay, Vietnamese, Thai, Greek, Czech,
Slovak, Danish, Norwegian, Finnish, Romanian, Hungarian, Catalan, Croatian,
Bulgarian, Tagalog, Swahili, Estonian, Latvian, Lithuanian, Slovenian, Urdu,
Tamil, Telugu and Marathi, with codes in ASCII, fullwidth, Arabic-Indic,
Persian, Devanagari, Bengali and Thai digits. Copy Code gives ASCII digits.

## How it works

1. **Candidates.** A two-pass finder locates numbers and codes: 2–4
   hyphenated groups of 3–6 uppercase letters and digits with a letter among
   them (`BAJ6K-654XM`), three 2-digit groups (`48 29 13`), two groups of
   3–4 digits or alphanumeric chars (`482 913`, `482-913`, `A1B 2C3`), 4–10
   uppercase letters and digits (`AB12CD`, `482913`), 4–10 digits in any
   script (`４８２９１３`, `٤٨٢٩١٣`), optionally with a short prefix
   (`G-482913`), and 4–8 single characters split across horizontal whitespace,
   hyphens, or separate lines (`4 8 2 9 1 3`, `A B 1 2 C D`, `4\n8\n2\n9\n1\n3`
   from HTML elements styled with CSS margins or table cells). A candidate may
   touch Chinese, Japanese, or Korean text but not a Latin letter or another
   digit; parts of phone numbers, dates, and amounts are skipped.
2. **Words.** Runs of letters, marks and digits. Scripts written without
   spaces (Chinese, Japanese kana, Thai, Lao, Khmer, Myanmar) are split into
   overlapping pairs of characters (`验证码是` → `验证`, `证码`, `码是`).
3. **Features.** For each candidate: the words before and after it and their
   first four letters, the nearest words and multi-step word pairs, the
   characters next to it, its normalized shape (`999999`, `9 9 9 9 9 9`,
   `A-999999`), split/year/round-number/leading-zero/monotonic/repeat/unit/word-digit
   indicators, whether it sits on its own line or in the subject, document
   position, candidate index and count, the subject's words and bigrams, and
   the **concepts** (`lexicon_v2.json`: code, verify, sign in, one-time,
   expiry, don't share, enter, order, money, shipping, contact, promotion,
   reference, address, digest, stats, tech, link-only, travel/events,
   physical/non-auth access) across nearby words, the 200-character windows,
   the same line, the same sentence, and the preceding label line for own-line
   codes. Soft structural cues flag US `ST ZIP` and `ST, US ZIP` pairs,
   international postcode shapes, postal/non-OTP `"X code"` phrases, URLs,
   email addresses, copyright lines, footers, street addresses, currencies,
   digest headers, and local/document contrast interactions. Everything is
   hashed into 65,536 slots.
4. **Model.** A bag-of-features network (fastText style): one hidden layer of
   96 units and a logistic output, about 6.3M weights stored as 8-bit integers
   with a scale per row (`PICAOTP2` format, 6.55 MB). A candidate scoring 0.55
   or more is a code.

`features.py` and `lexicon_v2.json` are the reference (`lexicon.json` is kept
untouched for `parcel-v1`); the app builds the same features in
`src/manage/local_ai/otp.rs`, with the lexicon compiled in, so a lexicon change
needs an app update as well as a new model. `parity.json` (candidates,
features, vectors and scores for messages in several languages and scripts) is
checked by `cargo test matches_the_training_code`.

## Training

```sh
python3 train.py                  # auto-uses CUDA GPU if torch+CUDA is installed, else numpy CPU
.venv/bin/python train.py --device cuda   # require NVIDIA CUDA GPU
python3 train.py --device cpu             # force pure-numpy CPU backend
```

To use an NVIDIA GPU (CUDA):

```sh
uv venv --python 3.13 .venv && uv pip install --python .venv numpy torch
.venv/bin/python train.py --device cuda
```

The files it writes here are ignored by git. Tests use them when they are
the published ones; otherwise they download the published files once into
`target/test-models` (so the first `cargo test` needs to reach Hugging Face).

The training mail is synthetic (`data.py`, `data_neg.py`, `data_extra.py`):
compositional and template sign-in messages (including split-character codes,
dual magic-link + OTP emails, and 3D Secure banking OTPs) in 45 languages,
mail full of numbers that aren't codes (Quora and newsletter digests, US ZIP
and international postal codes, code-less magic-link/verification/password-reset/security
emails, hotel/flight/Airbnb/event confirmation codes, promos and invite codes,
locker/Wi-Fi/door/parking/meeting/classroom codes, POS approval codes, orders,
invoices, tracking and booking references, GitHub/CI/hardware/storage/error
codes, phone numbers, addresses, rating scales, account endings, license keys),
and sign-in messages with footer ZIPs and other distractors beside the code.
Training is deterministic (2,500,000 messages, ~7.94M candidates, with lexical
dropout, asymmetric precision weighting, and two-stage hard-example boosting).

On messages built from strictly disjoint templates and compositional pools
held out of training (10,000 each) and an independent 241-case real-world
suite (`eval_real.py`):

| Evaluation | Precision | Recall | Messages exactly right |
| --- | --- | --- | --- |
| Held-out English (and Latin-script) templates | 99.94% | 96.36% | 98.80% |
| Held-out templates in the other languages | 100.00% | 96.44% | 98.83% |
| Real-world suite (241 cases: digests, ZIPs, auth links, travel, promos, lockers, split codes) | 100.00% | 100.00% | 100.00% (241/241) |

Those are the honest figures for wording the model hasn't seen; on familiar
wording it is right nearly every time. The lexicon was written knowing every
template, so for an unseen language the second row is optimistic. Real mail
will have phrasings the templates don't cover; more varied examples improve
it.

## Publishing a new version

1. Retrain, then update the size and digest `train.py` prints in
   `src/manage/local_ai/mod.rs`. Bump the version in the file name when the
   features or lexicon change.
2. Upload the new file to the model repository (it is found by name):
   `hf upload pinaltech/veil-otp models/otp/otp-v2.bin otp-v2.bin`. Upload
   before releasing the app that names it; a file whose digest doesn't match
   is never installed.
3. `cargo test the_published_models_are_the_ones_the_app_expects` checks the
   uploaded files against those sizes and digests (delete
   `target/test-models` first so it downloads them again).

`PICACHO_MODELS_URL` makes the app download from somewhere else (an HTTPS
mirror) while developing.
