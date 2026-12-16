---
license: mit
library_name: picacho
tags:
- packages
- tracking
- coreml
- multilingual
---


# Vast Parcel: the tracking number model

Confirms tracking numbers found in mail (`src/manage/parcels/text.rs`). The app
finds candidates without a model: runs of uppercase letters and digits
(possibly in groups split by spaces) that have a carrier's format and check
digit, checked by the [`tracking-numbers`](https://crates.io/crates/tracking-numbers)
crate against the [tracking_number_data](https://github.com/jkeen/tracking_number_data)
catalog. About one random 10- or 12-digit number in ten passes some carrier's
check, so order, invoice, phone, SKU, and legal registration numbers would pass
too. This model decides from the context around each candidate whether the
message gives it as a tracking number.

It is installed when **Settings → Local AI → Find tracking numbers** is
turned on, and deleted when it is turned off. Like the other models, it
isn't kept in git:

| File | Used on | Runtime |
| --- | --- | --- |
| `parcel-v2.mlmodel` | macOS | Core ML (compiled for the Mac when installed) |
| `parcel-v2.bin` | Windows, Linux, phones | Picacho's own (`src/manage/local_ai/runtime.rs`) |

Both hold the same network, and each is checked against the size and
SHA-256 of `PARCEL_COREML` / `PARCEL_NATIVE` in `src/manage/local_ai/mod.rs`.

Published on Hugging Face as
[pinaltech/vast-parcel](https://huggingface.co/pinaltech/vast-parcel).
While a new version is marked `local: true` in `src/manage/local_ai/mod.rs`,
Picacho installs it from this directory (or `PICACHO_LOCAL_MODELS`);
`PICACHO_MODELS_URL` still downloads from a mirror.

Without the model, the app accepts a candidate only with a shipping word
shortly before it on its line (or in the subject), and never a bare number
shorter than 12 digits. Tracking numbers in schema.org `ParcelDelivery`
markup are taken as the sender gives them, with or without the model.

The reader shows the tracking numbers of the open message, and each
account's **Summary** (under its Inbox) lists every parcel its mail tells
of, last updated first: the newest update date a message gives (a delivery
event's time in the markup, or an "Updated:" date in the text), or else when
the newest message was sent.

## How it works

1. **Features.** For each candidate (`features.py`): the words before and after
   it and their 4-character prefixes, nearest words and multi-step word pairs,
   adjacent punctuation, normalized candidate pattern (`digits`, `1z`, `s10`,
   `prefix_digits`, `digits_suffix`, `mixed`) and length bucket, line layout
   (`ownline`, line length, quoted line), document position (`insubject`,
   absolute and relative offset, body length, candidate count), subject words
   and bigrams, and the **concepts** (`lexicon_v2.json`: *track*, *parcel*,
   *deliver*, *ship*, *carrier*, *pickup*, *return_ship*, *order*, *invoice*,
   *customer*, *phone*, *reference*, *product*, *promo*, *legal_id*, *tech*,
   *cancel_review* across 30+ languages) over the surrounding window, close
   60-char windows, same line, clause-bounded windows, subject, and the one or
   two preceding non-empty label lines for own-line numbers. Structural cues
   flag tracking vs. non-tracking URLs, footer zones, currencies, and
   free-shipping promotional phrasing. Everything is hashed into 32,768 slots.
2. **Model.** A bag-of-features network with one hidden layer of 32 units and
   a logistic output (1,048,641 parameters, 4.19 MB). A candidate scoring 0.5
   or more is a tracking number.

`features.py` and `lexicon_v2.json` are the reference (`lexicon.json` is kept
untouched for `manage::parcels` heuristics); the app builds the same features
in `src/manage/local_ai/parcel.rs`, with the lexicon compiled in, so a lexicon
change needs an app update as well as a new model. `parity.json` is checked by
`cargo test matches_the_training_code`: each of its numbers is found by the app
as a candidate at the same place, with the same features, vector, and score.

## Training

```sh
python3 train.py            # numpy: parcel-v2.bin, parity.json
python3 train.py --coreml   # also parcel-v2.mlmodel (needs coremltools)
python3 train.py --sweep    # compare hyperparameters on held-out + real eval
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

After training, update both sizes and digests in `src/manage/local_ai/mod.rs`
with what `train.py` prints (`parity.json` is rewritten to match).

The training mail is synthetic (`data.py`, `data_neg.py`). Every number in it
is one of the catalog's valid test numbers (`numbers.json`: those the
`tracking-numbers` crate identifies), appearing as tracking numbers across
carrier notifications, HTML-to-text key-value tables, same-line order+tracking
pairs, subject-embedded numbers, multi-package shipments, tracking URLs,
pickup/customs/return alerts, and informal human mail, and as non-tracking
numbers in shipping-worded emails without tracking numbers, free-shipping
promotions, legal/company-registration footers, bare footer phones, invoices,
wire transfers, prescriptions, bookings, meetings, support tickets, and CI
alerts. Training is deterministic (500,000 messages, ~1.28M candidates, with
cosine LR decay, feature dropout, lexical dropout, and two-stage hard-example
weighting).

On 10,000 messages built from templates held out of training (every fourth
template) and an independent 120-case real-world suite (`eval_real.py`):

| Evaluation | Precision | Recall | Messages exactly right |
| --- | --- | --- | --- |
| Held-out wording (10,000 msgs) | 98.2% | 97.1% | 97.6% |
| Seen wording (10,000 msgs) | 100.0% | 100.0% | 100.0% |
| Real-world suite (120 cases) | 100.0% | 100.0% | 100.0% (120/120) |

Real mail will have phrasings the templates don't cover; more varied
examples improve it.

## Publishing a new version

1. Retrain with `--coreml`, then update the sizes and digests `train.py`
   prints in `PARCEL_NATIVE` and `PARCEL_COREML`
   (`src/manage/local_ai/mod.rs`). Bump the version in the file names when
   the features or lexicon change.
2. Upload both files:
   `hf upload pinaltech/vast-parcel models/parcel/parcel-v2.bin parcel-v2.bin`,
   and the same for `parcel-v2.mlmodel`. Then set `local: false` on both
   models, so the app downloads them. Upload before releasing that app.
3. `cargo test the_published_models_are_the_ones_the_app_expects` checks the
   uploaded file (delete `target/test-models` first).
