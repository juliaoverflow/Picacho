---
license: mit
library_name: picacho
tags:
- email
- classification
- multilingual
---

# Sift Categories: the inbox category model

The model behind **Settings → Local AI → Sort the inbox**. It reads what a
message list holds of a message (the sender's name and address, the
subject, the preview, and its list headers) and scores the inbox's
categories: Primary, Transactions, Travel, Finance, Security, Events,
Developer, Jobs, Health, Support, Updates, Newsletters, Promotions, Social
and Forums. Travel shows in Transactions, and Finance, Security, Events,
Developer, Jobs, Health, Support and Newsletters show in Updates, unless
they have a tab of their own.

Picacho sorts the inbox without it, by rules (`src/manage/categories.rs`).
The model is asked where the rules are unsure. It runs after the steps that
are nearly certain: senders you sorted yourself, your own mail and mail
you replied to, receipts and package updates, sign-in codes, Gmail's and
Outlook's own sorting, and people you write to. Its category then wins
only when it is sure enough to disagree with the rules: 70% between other
categories, 80% to put mail in Primary, and 90% to take it out of Primary,
so a person's mail stays there.

| File | Used on | Runtime |
| --- | --- | --- |
| `categories-v2.bin` | every platform | Picacho's own (`NativeTagger` in `src/manage/local_ai/runtime.rs`) |

Like the other models, it isn't kept in git: it is published on Hugging Face
as [pinaltech/sift-categories](https://huggingface.co/pinaltech/sift-categories),
and Picacho downloads it from there when the feature is turned on, checking
its size and SHA-256 (`CATEGORIES` in `src/manage/local_ai/mod.rs`). While a
new version is marked `local: true` in `src/manage/local_ai/mod.rs`, Picacho
installs it from this directory (or `PICACHO_LOCAL_MODELS`). Before releasing
the app that names a new version, upload the model file and this README,
then flip `local` to `false`:

```sh
hf upload pinaltech/sift-categories models/categories/categories-v2.bin categories-v2.bin
hf upload pinaltech/sift-categories models/categories/README.md README.md
```

## Languages

Every language the other local models read: English, Spanish, German,
French, Portuguese, Italian, Dutch, Swedish, Danish, Norwegian, Catalan,
Polish, Russian, Ukrainian, Czech, Slovak, Croatian, Bulgarian, Romanian,
Hungarian, Finnish, Greek, Turkish, Arabic, Persian, Hebrew, Hindi,
Bengali, Indonesian, Malay, Vietnamese, Thai, Japanese, Chinese
(simplified and traditional), Korean, Tagalog and Swahili: the reply
model's 38 codes. People's mail comes from the reply model's messages in
each plus hard human near-misses; the rest from the templates.

The sorting rules beside the model (`src/manage/categories.rs`) read the
same languages: their words of offers, trips, money and newsletters are
looked for as whole words, as stems where a language adds endings
("скидк*", "hesap özet*"), and anywhere in scripts that attach words or
write without spaces (Arabic, Persian, Hebrew, Thai, Japanese, Chinese,
Korean).

## Learning on this computer

Moving a sender to another category (**Move to Category…** in a message's
menu, or dragging messages onto a tab) sorts that sender there from now on,
by rule. Where the model is on, the newest messages from that sender (up
to 12 each) also teach it: a small linear layer over the same features,
added to the model's scores (`Learned` in
`src/manage/local_ai/categories.rs`), takes a few gradient steps toward the
category they were moved to. Mail like them from other senders then goes
there too. The model's own weights don't change. What was learned is kept
as a preference on this computer (`local_ai_categories_learned`, at most
6,000 features), survives turning the feature off and on, and is forgotten
with **Forget** in Settings → Local AI. What the nine-category model learned
is read into the 15 categories' columns (`Learned::from_json`, and
`from_compact` for Settings Sync from an older Picacho).

## How it works

1. **Words.** The sign-in code model's (`../otp/features.py`): lowercase
   runs of letters, marks and digits, with scripts written without spaces
   split into pairs of characters.
2. **Features** (`features.py`). The subject's words, 4-character word
   prefixes (`SP:`), stripped first subject word (`SC:`), and word pairs; the
   preview's words, prefixes (`PP:`), and pairs (first 400 characters); the
   sender's name and role cues (`NR:news`, `NR:bank`, `NR:travel`,
   `NR:carrier`, `NR:shop`, `NR:support`); the address's parts
   (`ship-confirm` → *ship*, *confirm*), registrable domain (handling
   two-part country SLDs like `.co.uk`, `.co.jp`, `.com.br`), subdomains
   (`e.`, `alerts.`), subdomain classes (`sub:promo`, `sub:alert`,
   `sub:news`), and top-level domain; the **concepts** (`lexicon.json`:
   58 concepts across all 38 languages, cleaned of cross-language stem
   collisions) in the subject+preview and subject alone; sender classes
   (`senders.json`: marketing ESPs, automated local parts, personal mail
   providers, newsletter platforms, mailing list hosts, social/dating hosts);
   list headers (`List-Unsubscribe`, `List-Id` and its parts, `List-Post`,
   and explicit `noheaders`); structural cues (percentages, currency amounts
   and `#123` numbers overall and in the subject alone, promo and travel
   emoji, reply vs. forward prefixes, `[group]` vs. `[owner/repo]` tags even
   after `Re:`, quoted subject starts, `"and more"` digest endings, structured
   separators, `?`/`!`, all-caps words, digit counts, `via`, person-like names
   including lowercase particles like *de* and *van*, brand-domain match,
   quoted reply markers, empty-preview flag, and subject/preview length
   buckets); and explicit bulk/human/social × concept interaction features
   (`X:`). Everything is hashed into 65,536 slots (`1 << 16`).
3. **Network.** The features, summed into 128 hidden units, then a softmax
   over the 15 categories (8.39M parameters). The embedding is stored as
   8-bit integers with a scale per row (`PICAWHN1` format): 8.66 MB.

## Data

`data.py`, `data_comp.py`, `data_extra.py`, `data_hard.py`,
`templates_a.py`–`templates_i.py`, `templates_new_cats.py` and
`templates_more_a.py`–`templates_more_c.py` write the synthetic mail;
nothing in them is real. Order, tracking, booking, invoice
and ticket numbers are drawn at random in many real-world shapes
(`rand_order_id` in `data_comp.py`).

- **Security, Events, Developer, Jobs, Health, Support** come from
  `templates_new_cats.py` (all 38 languages, at least two wordings each so
  the held-out split stays disjoint) and the compositional generator:
  sign-in alerts, password resets and 2FA; invitations, appointments and
  event tickets; pull requests, CI and monitoring alerts; job alerts and
  applications; patient portals, lab results and pharmacies; helpdesk tickets
  and support cases. `templates_more_*.py` give health, jobs, developer,
  support and security mail at least six wordings in every language
  (prescriptions get their own `rx` numbers, job requisitions `job` ones),
  and people's own mail about passwords, sign-in codes, doctors and job
  interviews in 19 languages, so those words alone don't take mail out of
  Primary. Confirming a new account's email address is trained as mostly
  Updates, partly Security.

- **Primary** combines people's mail from the reply model (`../replies/languages.py`)
  in all 38 languages with hard human near-misses (`data_hard.py`) and
  compositional anti-false-positive human mail (`data_comp.py`): people
  talking about flights, hotels, rent transfers, invoices, tax drafts,
  sales, packages, newsletters, medical follow-ups, recruiting, 1-on-1
  human support replies, forwarded mail, short casual messages, custom
  personal domains, and empty-preview replies.
- **Transactions, Travel, Finance, Updates, Newsletters, Promotions, Social**
  combine the 37 base kinds across all 38 languages (`templates_a.py`–`templates_i.py`)
  with expanded real-world kinds (`data_extra.py`) and the compositional
  generator (`data_comp.py`): parcel lockers, pickup points, customs duties,
  food delivery, rideshares, SaaS/app-store digital receipts, order
  cancellations, Informed Delivery digests; train e-tickets, car rentals,
  Airbnb check-in instructions, hotel folios, flight gate/schedule changes
  and airline e-ticket receipts; brokerage trade confirmations, dividends,
  paystubs, W-2/1099/tax filing, utility and insurance bills, credit score
  updates, card purchase and fraud alerts; GitHub/GitLab PR/CI alerts,
  Linear/Jira/Figma/Google Docs collaboration, cloud quota/outage alerts,
  calendar invites, MyChart portals, Zendesk/Freshdesk support tickets,
  account lifecycle/MFA/password alerts (including from carriers, banks, and
  social networks); editorial briefings, multi-headline news digests without
  `List-Id`, Substacks, curated link digests, changelogs, podcasts; subtle
  lookbooks and product launches without prices or percentages, abandoned
  carts, promo reminders, paid surveys, SaaS upgrade offers, pre-order
  announcements, and cross-category bank/airline/hotel/social marketing
  offers, security alerts, and paid subscription receipts so domains alone
  don't decide. Roughly one-third of training messages have empty previews
  and newsletters often omit `List-Id` to match synced IMAP message lists.
- **Forums** combines people's messages sent through discussion lists with
  Google Groups, Mailman digests, `[PATCH]` series, Discourse summaries,
  and GitHub Discussions.

Mail that could be counted either way is trained toward soft targets with mild
label smoothing (`0.005`) and asymmetric Primary weighting (`1.65`). Training
drops 14% of individual features, all lexical words/prefixes on 26% of
messages, all sender/interaction features on 24%, and bulk headers on 6% of
non-Primary messages, so neither wording nor sender alone decides.

## Training

```sh
python3 train.py --quick     # fast check on held-out + real-world suite
python3 train.py --held-out  # 500k held-out wording eval + real-world suite
python3 train.py --sweep     # compare dim, hidden size, dropout, L2, weights
python3 train.py             # full run: categories-v2.bin, classes.json, parity.json, eval.json
```

Pass `--device auto|cuda|cpu` (default `auto`: uses an NVIDIA CUDA GPU when
PyTorch with CUDA is installed, else pure-numpy CPU). You can reuse
`../otp/.venv/bin/python train.py --device cuda` or create a local venv with
`numpy` and `torch`.

`train.py` first trains a 1,500,000-message model on half the wordings and
synthetic brand stems and evaluates it on 30,000 messages from the unseen half
across all 38 languages plus the independent 381-case real-world suite
(`eval_real.py`, including 74 completely unseen brands/domains and 55
empty-preview lexical false-positive traps). It then trains the published
8-bit model on 12,000,000 messages across all wordings using two-stage
hard-example weighting (10 epochs discovery + 22 epochs weighted with cosine
LR decay and held-out temperature calibration).

| Evaluation (8-bit quantized) | Accuracy | Primary out (any / ≥ 90%) | Confident wrong (≥ 70%) |
| --- | ---: | ---: | ---: |
| Held-out wordings/kinds/brands (30k, 38 langs) | **96.6%** | 0.21% / **0.00%** | 0.75% |
| Real-world suite, half-wording model (381 cases) | **98.2%** (374/381) | 0/60 / **0/60** | 0.26% (1/381) |
| — Unseen brands slice, half-wording model (74 cases) | **97.3%** (72/74) | | **0.00%** (0/74) |
| — Empty-preview FP traps, half-wording model (55 cases) | **90.9%** (50/55) | | 1.82% (1/55) |
| Final model, fresh synthetic (30k, 38 langs) | **100.0%** | 0.00% / **0.00%** | **0.00%** |
| Final model, real-world suite (381 cases / 74 unseen / 55 traps) | **99.5%** (379/381) | 0/60 / **0/60** | **0.00%** (0/381) |

On the held-out split, Updates (90%), Promotions (92%), Support (93%),
Developer (94%) and Health (94%) are the weakest categories; Support's
misses mostly stay in Primary, and Promotions' are mostly card offers read
as Finance. Hebrew (92.6%) and Spanish (92.7%) are the weakest languages on
non-Primary mail.

Afterwards update `CATEGORIES`' file name, size, and SHA-256 in
`src/manage/local_ai/mod.rs`. `parity.json` holds 27 messages whose
features, vectors, and probabilities the app must reproduce
(`cargo test matches_the_training_code`), and `eval.json` holds 6,000
messages across all 38 languages checked by `cargo test sorts_held_out_mail`.

`classes.json`'s order is `Category::ALL`'s; the model's outputs follow it.
