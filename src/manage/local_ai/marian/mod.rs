//! Envoy Translate, Picacho's own translation models: Marian networks
//! (Helsinki-NLP's OPUS-MT, and HPLT's where OPUS-MT has none that works),
//! one per language direction, with 8-bit weights (about 80 MB each), run
//! on the CPU (`net`). Published together as `pinaltech/envoy-translate`. None is in the app: each is downloaded
//! the first time a message in its language is translated with them, and
//! checked against its size and SHA-256 like Local AI's other models.
//!
//! A pair without a model of its own goes through English (German →
//! English → French) where both halves have one.
//!
//! Each model is one file (`Package`): the network's config.json, its
//! SentencePiece model, vocabulary and GGUF weights, packed by
//! `models/translation/tool` from Hugging Face's checkpoint, which also
//! lists it in `models/translation/catalog.json`.
pub mod net;
pub mod spm;

use super::{Kind, Model};
use crate::manage::store::Store;
use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;
use std::sync::{Arc, LazyLock, Mutex};

/// Where every Envoy Translate model is published, in Picacho's models on
/// Hugging Face (`local_ai::MODELS_URL`).
pub const REPO: &str = "pinaltech/envoy-translate";

/// The file format's first bytes.
pub const MAGIC: &[u8; 8] = b"PICAMT01";

/// The longest sentence translated at once, in tokens; longer ones are
/// translated in parts.
const LONGEST_INPUT: usize = 400;
/// Models kept loaded (each about 260 MB in memory): a direction and,
/// through English, its second half.
const KEPT: usize = 2;

/// The catalog (`models/translation/catalog.json`): the models, and the
/// language pairs each translates.
#[derive(Deserialize, Default)]
struct Catalog {
    models: Vec<Listed>,
    pairs: Vec<ListedPair>,
}

/// One model in the catalog.
#[derive(Deserialize)]
struct Listed {
    /// Its name, as Helsinki-NLP's: "opus-mt-de-en", "opus-mt-en-ROMANCE".
    id: String,
    file: String,
    sha256: String,
    size: u64,
    /// Downloaded from Picacho's models on Hugging Face; else installed
    /// from `models/translation/out` (not published yet).
    #[serde(default)]
    published: bool,
}

#[derive(Deserialize)]
struct ListedPair {
    from: String,
    to: String,
    model: String,
    #[serde(default)]
    token: Option<String>,
}

/// A language direction and the model that translates it.
pub struct Pair {
    pub from: &'static str,
    pub to: &'static str,
    pub model: &'static Model,
    /// The target language's token, for a model translating into several
    /// (">>pol<<"), put before each sentence.
    pub token: Option<&'static str>,
}

fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

/// The models and pairs there are, from the catalog. Models not published
/// yet are installed from this checkout (`super::local_dir`): in development
/// builds, with PICACHO_LOCAL_MODELS naming where they are, or where the
/// packed file is there (a release build on the computer that packed them;
/// elsewhere the checkout's folder doesn't exist).
static CATALOG: LazyLock<(Vec<&'static Model>, Vec<Pair>)> = LazyLock::new(|| {
    let catalog: Catalog =
        serde_json::from_str(include_str!("../../../../models/translation/catalog.json"))
            .unwrap_or_default();
    let local_ok =
        cfg!(debug_assertions) || crate::sync::app_config::get("PICACHO_LOCAL_MODELS").is_some();
    let packed_here = |l: &Listed| {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("models/translation/out")
            .join(&l.file)
            .is_file()
    };
    let models: Vec<&'static Model> = catalog
        .models
        .into_iter()
        .filter(|l| l.published || local_ok || packed_here(l))
        .map(|l| {
            let id = leak(l.id);
            let file = leak(l.file);
            &*Box::leak(Box::new(Model {
                id,
                label: leak(format!("Envoy Translate ({id})")),
                features: &["Translate mail"],
                // Every model is a file in the one repository.
                repo: REPO,
                revision: "main",
                kind: Kind::Translator,
                file,
                local: !l.published,
                installed: leak(format!("{}/{file}", super::TRANSLATION_DIR)),
                sha256: leak(l.sha256),
                size: l.size,
                dim: 0,
                threshold: 0.,
            }))
        })
        .collect();
    let pairs = catalog
        .pairs
        .into_iter()
        .filter_map(|p| {
            let model = *models.iter().find(|m| m.id == p.model)?;
            Some(Pair {
                from: leak(p.from),
                to: leak(p.to),
                model,
                token: p.token.map(leak),
            })
        })
        .collect();
    (models, pairs)
});

/// Every translation model there is.
pub fn models() -> &'static [&'static Model] {
    &CATALOG.0
}

/// Every language direction a model translates.
pub fn pairs() -> &'static [Pair] {
    &CATALOG.1
}

fn pair(from: &str, to: &str) -> Option<&'static Pair> {
    pairs().iter().find(|p| p.from == from && p.to == to)
}

/// The model with this id.
pub fn by_id(id: &str) -> Option<&'static Model> {
    models().iter().copied().find(|m| m.id == id)
}

/// The languages translated into `to`, with a model or through English,
/// by code, sorted.
pub fn languages_into(to: &str) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = pairs()
        .iter()
        .flat_map(|p| [p.from, p.to])
        .filter(|l| *l != to && route(l, to).is_some())
        .collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// The models that translate `from` into `to`, in order: its own, or
/// through English.
pub fn route(from: &str, to: &str) -> Option<Vec<&'static Pair>> {
    if from == to {
        return None;
    }
    if let Some(direct) = pair(from, to) {
        return Some(vec![direct]);
    }
    if from == "en" || to == "en" {
        return None;
    }
    Some(vec![pair(from, "en")?, pair("en", to)?])
}

/// A model's file, read: its parts, by name.
pub struct Package {
    config: net::Config,
    source: Vec<u8>,
    vocab: String,
    gguf: Vec<u8>,
}

impl Package {
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        ensure!(
            bytes.len() > 8 && &bytes[..8] == MAGIC,
            "not a Picacho translation model"
        );
        let mut at = 8;
        fn take<'a>(bytes: &'a [u8], at: &mut usize, n: usize) -> Result<&'a [u8]> {
            let part = bytes
                .get(*at..at.saturating_add(n))
                .context("the model file is cut short")?;
            *at += n;
            Ok(part)
        }
        let (mut config, mut source, mut vocab, mut gguf) = (None, None, None, None);
        while at < bytes.len() {
            let name_len = u32::from_le_bytes(take(bytes, &mut at, 4)?.try_into()?) as usize;
            let name = std::str::from_utf8(take(bytes, &mut at, name_len)?)?.to_owned();
            let len = u64::from_le_bytes(take(bytes, &mut at, 8)?.try_into()?) as usize;
            let data = take(bytes, &mut at, len)?;
            match name.as_str() {
                "config.json" => config = Some(serde_json::from_slice::<net::Config>(data)?),
                "source.spm" => source = Some(data.to_vec()),
                "vocab.json" => vocab = Some(String::from_utf8(data.to_vec())?),
                "model.gguf" => gguf = Some(data.to_vec()),
                _ => {}
            }
        }
        Ok(Self {
            config: config.context("the model has no config.json")?,
            source: source.context("the model has no source.spm")?,
            vocab: vocab.context("the model has no vocab.json")?,
            gguf: gguf.context("the model has no weights")?,
        })
    }

    /// The model, ready to translate.
    pub fn load(self) -> Result<Translator> {
        self.config.check().map_err(anyhow::Error::msg)?;
        Ok(Translator {
            source: spm::Unigram::load(&self.source)?,
            vocab: spm::Vocab::load(&self.vocab)?,
            net: net::Network::load(self.config, &self.gguf)?,
        })
    }
}

/// A loaded model.
pub struct Translator {
    source: spm::Unigram,
    vocab: spm::Vocab,
    net: net::Network,
}

impl Translator {
    /// One sentence translated, into `token`'s language where the model
    /// translates into several.
    fn sentence(&mut self, text: &str, token: Option<u32>) -> Result<String> {
        let pieces = self.source.pieces(text);
        let mut out = Vec::new();
        for part in pieces.chunks(LONGEST_INPUT) {
            let mut ids = self.vocab.encode(part);
            if let Some(token) = token {
                ids.insert(0, token);
            }
            let longest = (ids.len() * 2 + 16).min(self.net.config().max_position_embeddings - 1);
            let translated = self.net.translate(&ids, longest)?;
            out.push(self.vocab.decode(&translated));
        }
        Ok(out.join(" "))
    }

    /// `text` translated sentence by sentence, the space between sentences
    /// kept; sentences without letters (numbers, symbols) left as they are.
    pub fn text(&mut self, text: &str, token: Option<&str>) -> Result<String> {
        let token = match token {
            Some(t) => Some(
                self.vocab
                    .id(t)
                    .with_context(|| format!("the model has no {t}"))?,
            ),
            None => None,
        };
        use icu_segmenter::SentenceSegmenter;
        let segmenter = SentenceSegmenter::new(Default::default());
        let breaks: Vec<usize> = segmenter.segment_str(text).collect();
        let mut out = String::with_capacity(text.len() + 16);
        for window in breaks.windows(2) {
            let sentence = &text[window[0]..window[1]];
            let words = sentence.trim();
            if words.chars().filter(|c| c.is_alphabetic()).count() < 2 {
                out.push_str(sentence);
                continue;
            }
            let start = sentence.len() - sentence.trim_start().len();
            let end = sentence.trim_end().len();
            out.push_str(&sentence[..start]);
            out.push_str(&self.sentence(words, token)?);
            out.push_str(&sentence[end..]);
        }
        Ok(out)
    }
}

/// A loaded model, shared by the translations using it.
type Shared = Arc<Mutex<Translator>>;

/// The models loaded, by id, most recently used last.
static LOADED: LazyLock<Mutex<Vec<(&'static str, Shared)>>> = LazyLock::new(Mutex::default);

fn loaded(store: &Store, pair: &'static Pair) -> Result<Shared> {
    let mut all = LOADED.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(i) = all.iter().position(|(id, _)| *id == pair.model.id) {
        let entry = all.remove(i);
        let translator = entry.1.clone();
        all.push(entry);
        return Ok(translator);
    }
    let path = pair.model.path(store);
    ensure!(
        path.exists(),
        t!("manage-local-ai-isnt-installed", label = pair.model.label)
    );
    let bytes = std::fs::read(&path).with_context(|| {
        t!(
            "manage-local-ai-runtime-couldnt-read",
            path = path.display()
        )
    })?;
    let translator = Package::parse(&bytes)
        .and_then(Package::load)
        .with_context(|| t!("manage-translate-model-wont-load", model = pair.model.id))?;
    let translator = Arc::new(Mutex::new(translator));
    if all.len() >= KEPT {
        all.remove(0);
    }
    all.push((pair.model.id, translator.clone()));
    Ok(translator)
}

/// Forgets a loaded model (it was deleted).
pub fn unload(id: &str) {
    LOADED
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .retain(|(loaded, _)| *loaded != id);
}

/// `segments` translated from `from` into `to` with the installed models,
/// one for each. Blocks; run off the window's thread.
pub fn translate(store: &Store, from: &str, to: &str, segments: &[String]) -> Result<Vec<String>> {
    let Some(route) = route(from, to) else {
        bail!(t!("manage-translate-unavailable"));
    };
    let mut texts = segments.to_vec();
    for pair in route {
        let translator = loaded(store, pair)?;
        let mut translator = translator.lock().unwrap_or_else(|e| e.into_inner());
        texts = texts
            .iter()
            .map(|t| translator.text(t, pair.token))
            .collect::<Result<_>>()?;
    }
    Ok(texts)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// models/translation/plan.tsv and catalog.json agree: every direction
    /// planned is listed with the model and target token planned, and every
    /// model listed is used.
    #[test]
    fn the_catalog_lists_what_the_plan_says() {
        let catalog: Catalog =
            serde_json::from_str(include_str!("../../../../models/translation/catalog.json"))
                .unwrap();
        let plan = include_str!("../../../../models/translation/plan.tsv");
        let mut planned = 0;
        for line in plan
            .lines()
            .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        {
            let cols: Vec<&str> = line.split('\t').collect();
            let (from, to, model, token) = (cols[0], cols[1], cols[2], cols[3]);
            let token = (token != "-").then_some(token);
            let listed = catalog
                .pairs
                .iter()
                .find(|p| p.from == from && p.to == to)
                .unwrap_or_else(|| {
                    panic!("{from} → {to} isn't in catalog.json: run models/translation/build.sh")
                });
            assert_eq!(
                (listed.model.as_str(), listed.token.as_deref()),
                (model, token),
                "{from} → {to}"
            );
            planned += 1;
        }
        assert_eq!(
            catalog.pairs.len(),
            planned,
            "catalog.json lists pairs plan.tsv doesn't"
        );
        for m in &catalog.models {
            assert!(
                catalog.pairs.iter().any(|p| p.model == m.id),
                "{} is used by no pair",
                m.id
            );
        }
    }

    #[test]
    fn every_language_goes_through_english() {
        // In development builds every listed model counts (published or not).
        let into_english = languages_into("en");
        // The 37 languages but English (models/translation/plan.tsv).
        assert_eq!(into_english.len(), 36, "{into_english:?}");
        let zh_de = route("zh", "de").unwrap();
        assert_eq!(
            zh_de.iter().map(|p| (p.from, p.to)).collect::<Vec<_>>(),
            [("zh", "en"), ("en", "de")]
        );
        // Every one of them into every other, Japanese, Korean, Thai and
        // Persian (HPLT's models) too.
        for l in ["ja", "ko", "th", "fa"] {
            assert!(route("de", l).is_some());
            assert!(route(l, "de").is_some());
            assert_eq!(languages_into(l).len(), 36, "{l}");
        }
        assert_eq!(pair("en", "pl").unwrap().token, Some(">>pol<<"));
        // Family models are shared, not listed twice.
        assert_eq!(
            pair("pt", "en").unwrap().model.id,
            pair("ro", "en").unwrap().model.id
        );
    }

    /// A model packed from Marian's own files (HPLT's), where packed here.
    #[test]
    fn models_packed_from_marians_files_translate() {
        let Some(pair) = pair("en", "ja") else { return };
        let path = super::super::local_dir(pair.model).join(pair.model.file);
        let Ok(bytes) = std::fs::read(&path) else {
            eprintln!("{} isn't packed here; skipped", path.display());
            return;
        };
        let mut translator = Package::parse(&bytes).and_then(Package::load).unwrap();
        let japanese = translator
            .text("Thank you for your quick answer.", None)
            .unwrap();
        assert!(japanese.contains("ありがとう"), "{japanese}");
    }

    /// Picacho's own models translating through a family model's token,
    /// where they have been packed here (models/translation/build.sh).
    #[test]
    fn family_models_translate_into_the_language_asked_for() {
        let Some(pair) = pair("en", "pl") else { return };
        let path = super::super::local_dir(pair.model).join(pair.model.file);
        let Ok(bytes) = std::fs::read(&path) else {
            eprintln!("{} isn't packed here; skipped", path.display());
            return;
        };
        let mut translator = Package::parse(&bytes).and_then(Package::load).unwrap();
        let polish = translator
            .text("Thank you for your quick answer.", pair.token)
            .unwrap();
        assert!(polish.to_lowercase().contains("dziękuję"), "{polish}");
    }
}
