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
| `otp-v2.mlmodel` | macOS | Core ML (compiled for the Mac when installed) |
| `otp-v2.bin` | Windows, Linux | Picacho's own (`src/manage/local_ai/runtime.rs`) |

Both hold the same network.

## Languages

The model is trained on sign-in mail in English, Spanish, German, French,
Portuguese, Italian, Dutch, Swedish, Polish, Japanese, Chinese (simplified
and traditional), Korean, Russian, Ukrainian, Turkish, Arabic, Persian,
Hebrew, Hindi, Bengali, Indonesian, Malay, Vietnamese, Thai, Greek, Czech,
Slovak, Danish, Norwegian, Finnish, Romanian, Hungarian, Catalan, Croatian,
Bulgarian, Tagalog and Swahili, with codes in ASCII, fullwidth, Arabic-Indic,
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
   `A-999999`), split/year/round-number/leading-zero indicators, whether it
   sits on its own line or in the subject, document position and candidate
   count, the subject's words and bigrams, and the **concepts** (`lexicon_v2.json`:
   code, verify, sign in, one-time, expiry, don't share, enter, order, money,
   shipping, contact, promotion, reference, address, digest, stats, tech,
   link-only) across nearby words, the 200-character windows, the same line,
   the same sentence, and the preceding label line for own-line codes. Soft
   structural cues flag US `ST ZIP` pairs, postal/non-OTP `"X code"` phrases,
   URLs, copyright lines, currencies, and digest headers. Everything is hashed
   into 32,768 slots.
4. **Model.** A bag-of-features network (fastText style): one hidden layer of
   32 units and a logistic output, about 1,050,000 weights (4.2 MB). A
   candidate scoring 0.5 or more is a code.

`features.py` and `lexicon_v2.json` are the reference (`lexicon.json` is kept
untouched for `parcel-v1`); the app builds the same features in
`src/manage/local_ai/otp.rs`, with the lexicon compiled in, so a lexicon change
needs an app update as well as a new model. `parity.json` (candidates,
features, vectors and scores for messages in several languages and scripts) is
checked by `cargo test matches_the_training_code`.

## Training

```sh
python3 train.py            # numpy: otp-v2.bin, parity.json
python3 train.py --coreml   # also otp-v2.mlmodel (needs coremltools)
```

`--coreml` needs [coremltools](https://pypi.org/project/coremltools/),
which has builds only for Python 3.13 and older: on a newer Python it
installs without its compiled parts and can't write the file, so
`train.py` stops before training. Use a Python 3.13 environment, on any
system (Linux works too: only *running* the model needs a Mac):

```sh
uv venv --python 3.13 .venv && uv pip install --python .venv numpy coremltools
.venv/bin/python train.py --coreml
```

Lines saying `Failed to load ... libcoremlpython` are expected outside
macOS: those parts run models, and writing one doesn't need them.

The files it writes here are ignored by git. Tests use them when they are
the published ones; otherwise they download the published files once into
`target/test-models` (so the first `cargo test` needs to reach Hugging Face).

The training mail is synthetic (`data.py`, `data_neg.py`): sign-in messages
(including split-character codes) in the languages above, mail full of numbers
that aren't codes (Quora and newsletter digests, US ZIP and international
postal codes, code-less magic-link/verification/password-reset/security emails,
orders, invoices, tracking and booking references, GitHub/CI/error codes, phone
numbers, addresses, rating scales, account endings, coupons, license keys,
meeting IDs), and sign-in messages with footer ZIPs and other distractors beside
the code. Training is deterministic (400,000 messages, ~1.68M candidates, with
lexical dropout and two-stage hard-example weighting).

On messages built from templates held out of training (6,000 each) and an
independent 86-case real-world suite (`eval_real.py`):

| Evaluation | Precision | Recall | Messages exactly right |
| --- | --- | --- | --- |
| Held-out English (and Latin-script) templates | 100.0% | 98.6% | 99.5% |
| Held-out templates in the other languages | 100.0% | 98.2% | 99.3% |
| Real-world suite (Quora, ZIPs, auth links, split codes) | 100.0% | 100.0% | 100.0% (86/86) |

Those are the honest figures for wording the model hasn't seen; on familiar
wording it is right nearly every time. The lexicon was written knowing every
template, so for an unseen language the second row is optimistic. Real mail
will have phrasings the templates don't cover; more varied examples improve
it.

## Publishing a new version

1. Retrain, then update the sizes and digests `train.py` prints in
   `src/manage/local_ai/mod.rs`. Bump the version in the file names when the
   features or lexicon change.
2. Upload the new files to the model repository (they are found by name):
   `hf upload pinaltech/veil-otp models/otp/otp-v2.bin otp-v2.bin`, and the
   same for the `.mlmodel`. Upload before releasing the app that names them;
   a file whose digest doesn't match is never installed.
3. `cargo test the_published_models_are_the_ones_the_app_expects` checks the
   uploaded files against those sizes and digests (delete
   `target/test-models` first so it downloads them again).

`PICACHO_MODELS_URL` makes the app download from somewhere else (an HTTPS
mirror) while developing.
