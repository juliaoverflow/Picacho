---
license: other
license_name: apache-2.0-and-cc-by-4.0
license_link: https://huggingface.co/pinaltech/envoy-translate#licenses
library_name: picacho
tags:
- translation
- marian
- email
- multilingual
---

# Envoy Translate: the translation models

The models behind **Settings → Translation**'s own translation: translating
mail on the device, with nothing sent anywhere. An envoy carries messages
between people who don't share a language; these do it for mail in 37
languages, every pair of them through English.

They're Marian networks, one per language direction: Helsinki-NLP's
[OPUS-MT](https://github.com/Helsinki-NLP/Opus-MT), and the
[HPLT project](https://hplt-project.org)'s where OPUS-MT has none that works,
with their matrices quantized to 8 bits (q8_0) and run on the CPU with
[candle](https://github.com/huggingface/candle) (`src/manage/local_ai/marian`,
used by `src/manage/translate`). Like the other models, they aren't kept in
git or in the app: all of them are files in one repository on Hugging Face,
[pinaltech/envoy-translate](https://huggingface.co/pinaltech/envoy-translate),
and Picacho downloads only the languages chosen, checking each file's size
and SHA-256 against `catalog.json`.

| | Hugging Face checkpoint | Picacho's file |
|---|---|---|
| Size per direction | ~300 MB (fp32) | ~80 MB (q8_0); ~250 MB for the four larger "tc-big" models |
| German → English, 6 sentences (16 threads) | — | 0.37 s |
| Memory, loaded | — | ~260 MB (~500 MB tc-big) |

## Languages

`plan.tsv` says which model translates each direction: 71 models (6.6 GB in
all; reading a language takes its model into English, ~80 MB for most)
covering all 37 languages Picacho's other models read, both ways, and every
pair of them through English (Chinese → English → German). Some directions
use a family model shared by several languages (Romance into English,
English into North Germanic…), which translates into the language named by
a token (`>>pol<<`) put before each sentence.

| | |
|---|---|
| OPUS-MT (66) | every direction but those below |
| HPLT v2.0 (5) | English → Japanese, Korean, Thai, Persian; Persian → English |
| Weak | Malay → English (OPUS-MT's all-languages model) |

HPLT publishes Marian's own files (a `.npz` and one SentencePiece model);
the tool's `pack-marian` renames and transposes the weights as Hugging
Face's converter does, adds the padding token Hugging Face's Marian starts
decoding with (a zero row), and keeps Marian's own position encoding
(`marian_positions` in the packed config).

Each was checked by translating an English email sentence there and back.
Settings → Translation lists each language with its download size; Picacho
downloads only the models for the languages chosen there (or offered in a
message's banner), and deleting one keeps models other downloaded languages
share.

## Building them

```sh
sh build.sh                    # every model in plan.tsv (~22 GB of checkpoints into src/)
sh build.sh opus-mt-de-en      # just these (HPLT's: HPLT--translate-en-ja-v2.0-hplt_opus)
(cd tool && cargo run --release -- bench ../out/opus-mt-en-zlw-q8.picamt email.txt '>>pol<<')
```

`build.sh` runs `fetch.sh` (the Hugging Face checkpoint, or HPLT's Marian
files, into `src/`), then the tool's `pack` (or `pack-marian`) (`out/<model>-q8.picamt`: config.json, source.spm,
vocab.json and the GGUF weights in one file) and `pair` (each direction in
`catalog.json`, its target token checked against the vocabulary), and takes
models no longer planned out of the catalog. A test
(`marian::tests::the_catalog_lists_what_the_plan_says`) keeps the two in
step.

All 71 are published (2026-11-30). New models are listed with `"published": false`: development builds (or
`PICACHO_LOCAL_MODELS` naming a folder holding them, or a release build
where `out/` holds them) install them from `out/`, and release builds
elsewhere leave them out. Once a file is uploaded to
`huggingface.co/pinaltech/envoy-translate` (this README is its model card),
set `"published": true`.

## The spike

`spikes/translate-marian` measured candle with these models before Picacho
used them (fp32 vs. q8_0, threads, an Android arm64 build); its README has
the numbers.

## Licenses

Each file is a converted copy of another project's model, under that
model's license; `catalog.json` names each one's source (`"source"`).

- Helsinki-NLP's OPUS-MT models (`opus-mt-*`): Apache-2.0. Jörg Tiedemann
  and Santhosh Thottingal, "OPUS-MT — Building open translation services
  for the World", EAMT 2020.
- HPLT's models (`HPLT--translate-*`): CC-BY-4.0. The HPLT project,
  [hplt-project.org](https://hplt-project.org), funded by the European
  Union's Horizon Europe programme (grant 101070350).

Picacho changed them only by converting their weights to 8 bits and
packing each with its tokenizer. Settings → Translation names both projects.
