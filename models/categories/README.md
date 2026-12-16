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
categories: Primary, Transactions, Travel, Finance, Updates, Newsletters,
Promotions, Social and Forums.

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
with **Forget** in Settings → Local AI.

## How it works

1. **Words.** The sign-in code model's (`../otp/features.py`): lowercase
   runs of letters, marks and digits, with scripts written without spaces
   split into pairs of characters.
2. **Features** (`features.py`). The subject's words, 4-character word
   prefixes (`SP:`), and word pairs; the preview's words, prefixes (`PP:`),
   and pairs (first 400 characters); the sender's name; the address's parts
   (`ship-confirm` → *ship*, *confirm*), registrable domain (handling
   two-part country SLDs like `.co.uk`, `.co.jp`, `.com.br`), subdomains
   (`e.`, `alerts.`), and top-level domain; the **concepts** (`lexicon.json`:
   57 concepts, ~2,500 stems across all 38 languages) in the subject+preview
   and subject alone; sender classes (`senders.json`: marketing ESPs,
   automated local parts, personal mail providers, newsletter platforms, and
   mailing list hosts); list headers (`List-Unsubscribe`, `List-Id` and its
   parts, `List-Post`, and explicit `noheaders`); and structural cues
   (percentages, currency amounts with or without a space, `#123` numbers,
   promo and travel emoji, reply vs. forward prefixes, `[group]` vs.
   `[owner/repo]` tags even after `Re:`, `?`/`!`, all-caps words, digit
   counts, `via`, person-like names including lowercase particles like *de*
   and *van*, brand-domain match, quoted reply markers, and subject/preview
   length buckets). Everything is hashed into 65,536 slots (`1 << 16`).
3. **Network.** The features, summed into 64 hidden units, then a softmax
   over the nine categories (4.19M parameters). The embedding is stored as
   8-bit integers with a scale per row (`PICAWHN1` format): 4.46 MB.

## Data

`data.py`, `data_extra.py`, `data_hard.py`, and `templates_a.py`–`templates_i.py`
write the synthetic mail; nothing in them is real.

- **Primary** combines people's mail from the reply model (`../replies/languages.py`)
  in all 38 languages with hard human near-misses (`data_hard.py`): people
  talking about flights, hotels, rent transfers, invoices, tax drafts,
  sales, packages, newsletters, medical follow-ups, recruiting, 1-on-1
  human support replies, and forwarded mail with a personal note.
- **Transactions, Travel, Finance, Updates, Newsletters, Promotions, Social**
  combine the 37 base kinds across all 38 languages (`templates_a.py`–`templates_i.py`)
  with expanded real-world kinds (`data_extra.py`): parcel lockers, pickup
  points, customs duties, food delivery, rideshares, SaaS/app-store digital
  receipts, order cancellations; train e-tickets, car rentals, Airbnb
  check-in instructions, hotel folios, flight gate/schedule changes and
  airline e-ticket receipts; brokerage trade confirmations, dividends,
  paystubs, W-2/1099/tax filing, utility and insurance bills, fraud/card
  alerts; GitHub/GitLab PR/CI alerts, Linear/Jira/Figma/Google Docs
  collaboration, cloud quota/outage alerts, calendar invites, MyChart
  portals, Zendesk/Freshdesk support tickets; editorial briefings,
  Substacks, curated link digests, changelogs, podcasts; subtle lookbooks
  without prices or percentages, abandoned carts, SaaS upgrade offers, and
  cross-category bank/airline/hotel/social marketing offers, security
  alerts, and paid subscription receipts so domains alone don't decide.
- **Forums** combines people's messages sent through discussion lists with
  Google Groups, Mailman digests, `[PATCH]` series, Discourse summaries,
  and GitHub Discussions.

Mail that could be counted either way is trained toward soft targets.
Training drops 14% of individual features, all lexical words/prefixes on
25% of messages, and all sender features on 22%, so neither wording nor
sender alone decides.

## Training

```sh
python3 train.py --quick     # fast check on held-out + real-world suite
python3 train.py --held-out  # 500k held-out wording eval + real-world suite
python3 train.py --sweep     # compare dim, hidden size, dropout, L2, weights
python3 train.py             # full run: categories-v2.bin, classes.json, parity.json, eval.json
```

`train.py` first trains a 500,000-message model on half the wordings and
evaluates it on 24,000 messages from the unseen half across all 38
languages plus the independent 284-case real-world suite (`eval_real.py`,
including 74 completely unseen brands and domains never used in training).
It then trains the published 8-bit model on 1,500,000 messages across all
wordings using two-stage hard-example weighting (10 epochs discovery + 20
epochs weighted with cosine LR decay).

| Evaluation (8-bit quantized) | Accuracy | Primary out (any / ≥ 90%) | Confident wrong (≥ 70%) |
| --- | ---: | ---: | ---: |
| Held-out wordings/kinds (24k, 38 langs) | **97.7%** | 0.29% / **0.05%** | **0.90%** |
| Real-world suite, half-wording model (284 cases) | **99.6%** (283/284) | 0/46 / **0/46** | 0.35% (1/284) |
| — Unseen brands slice, half-wording model (74 cases) | **98.6%** (73/74) | 0/10 / **0/10** | 1.35% (1/74) |
| Final model, fresh synthetic (24k, 38 langs) | **100.0%** | 0.00% / **0.00%** | **0.00%** |
| Final model, real-world suite (284 cases / 74 unseen) | **100.0%** (284/284, 74/74) | 0/46 / **0/46** | **0.00%** (0/284) |

On the 38-language held-out split, 33 of 38 languages scored ≥ 95% on
non-Primary mail (weakest: Swahili 89.5%, Spanish 91.5%, Korean 92.3%).
For comparison, v1 scored 242/284 (85.2%) overall, 58/74 (78.4%) on unseen
brands, 7/46 Primary leaks (3 at ≥ 90%), and 20/284 (7.0%) confident errors
on the same real-world suite.

Afterwards update `CATEGORIES`' file name, size, and SHA-256 in
`src/manage/local_ai/mod.rs`. `parity.json` holds 22 messages whose
features, vectors, and probabilities the app must reproduce
(`cargo test matches_the_training_code`), and `eval.json` holds 6,000
messages across all 38 languages checked by `cargo test sorts_held_out_mail`.

`classes.json`'s order is `Category::ALL`'s; the model's outputs follow it.
