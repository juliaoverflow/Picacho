//! Local AI: small models that run on this computer to label mail. Off by
//! default; nothing is downloaded until a feature that needs a model is
//! turned on in Settings → Local AI, and turning it off deletes the model.
//! Mail never leaves the computer for any of it.
//!
//! The features: hiding sign-in and verification codes (see `otp`), and
//! understanding dates and times typed where Picacho asks when ("tmrw at 6",
//! see `when`), confirming tracking numbers found in mail (see `parcel`),
//! suggesting replies to received mail in its own language (see
//! `replies`), sorting the inbox into its categories (see
//! `categories`), summarizing mail where the system has no model of
//! its own (`SUMMARIES`, see `manage::summarize`), and searching mail by
//! meaning beside the full-text index (`SEARCH`, see `manage::semantic`).
pub mod categories;
#[cfg(target_os = "macos")]
mod coreml;
/// multilingual-e5-small, run by Picacho, for searching mail by meaning
/// (`manage::semantic`; the `semantic` feature).
#[cfg(feature = "semantic")]
pub mod embed;
mod gguf;
#[cfg(any(feature = "envoy", feature = "qwen3", feature = "semantic"))]
pub(crate) mod mapped;
/// Picacho's own translation models (OPUS-MT), for translating mail
/// (`manage::translate`). Kept apart from the other models: Local AI's
/// switch leaves them, Translation's deletes them.
#[cfg(feature = "envoy")]
pub mod marian;
pub mod otp;
pub mod parcel;
pub mod replies;
pub mod runtime;
/// Qwen3, run by Picacho, for summaries where the system has no model of
/// its own (`manage::summarize`; the `qwen3` feature).
#[cfg(feature = "qwen3")]
pub mod summarize;
pub mod when;

use crate::manage::store::Store;
use anyhow::{Context, Result, ensure};
use sha2::{Digest, Sha256};
use std::path::PathBuf;
use std::sync::atomic::AtomicU64;

/// Preference: Local AI is on ("true"/"false"; off when unset).
pub const ENABLED_PREFERENCE: &str = "local_ai";
/// Preference: sign-in codes are found and hidden.
pub const OTP_PREFERENCE: &str = "local_ai_otp";
/// Preference: typed dates and times are understood.
pub const WHEN_PREFERENCE: &str = "local_ai_when";
/// Preference: tracking numbers found in mail are confirmed by the model.
pub const PARCEL_PREFERENCE: &str = "local_ai_parcel";
/// Preference: replies are suggested under received mail.
pub const REPLIES_PREFERENCE: &str = "local_ai_replies";
/// Preference: the suggested replies chosen and turned away (JSON,
/// `replies::History`).
pub const REPLY_HISTORY_PREFERENCE: &str = "local_ai_reply_history";
/// Preference: the inbox category model sorts the inbox.
pub const CATEGORIES_PREFERENCE: &str = "local_ai_categories";
/// Preference: what was learned from the mail the person moved to another
/// category (JSON, `categories::Learned`).
pub const CATEGORIES_LEARNED_PREFERENCE: &str = "local_ai_categories_learned";
/// Preference: mail is searched by meaning too (`manage::semantic`).
pub const SEMANTIC_PREFERENCE: &str = "local_ai_semantic";

/// Where the models are published: Hugging Face. Picacho's own are its
/// repositories in the pinaltech "Picacho Models" collection, one per model;
/// a model published by others (Qwen3) is downloaded from the repository
/// its maker's quantizer publishes, at a fixed commit. Each file is checked
/// against the size and SHA-256 below, so a changed file is never installed.
/// `PICACHO_MODELS_URL` points elsewhere (a mirror holding every model's
/// files, or a local server while developing).
const MODELS_URL: &str = "https://huggingface.co";

/// How a model is run.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// Scores one candidate at a time (Core ML on macOS).
    Scorer,
    /// Labels every token of a text, with Picacho's own runtime everywhere:
    /// it runs for every keystroke, where Core ML's overhead per call would
    /// cost more than the whole network.
    Tagger,
    /// Translates text (OPUS-MT, `marian`), with candle everywhere.
    #[cfg_attr(not(feature = "envoy"), allow(dead_code))]
    Translator,
    /// Writes text: a language model (GGUF), for summaries. Hundreds of
    /// megabytes or more, so downloaded straight to disk, never held in
    /// memory.
    Generator,
    /// Turns text into a vector of its meaning: a sentence embedding model
    /// (GGUF, BERT), for searching by meaning. Over a hundred megabytes, so
    /// downloaded straight to disk like `Generator`.
    Embedder,
}

impl Kind {
    /// Whether the model is a GGUF file too large to hold in memory while
    /// it downloads, and the architecture its metadata must name.
    fn gguf(self) -> Option<&'static str> {
        match self {
            Kind::Generator => Some(SUMMARIES_ARCHITECTURE),
            Kind::Embedder => Some(SEARCH_ARCHITECTURE),
            Kind::Scorer | Kind::Tagger | Kind::Translator => None,
        }
    }
}

/// A downloadable model: its file there and here, and what it must be.
pub struct Model {
    /// Names the model in actions and settings.
    pub id: &'static str,
    pub label: &'static str,
    /// The features that need it, as Settings names them.
    pub features: &'static [&'static str],
    /// Its repository on Hugging Face (`owner/name`), and how it runs.
    repo: &'static str,
    /// The revision downloaded: `main` for Picacho's own repositories, a
    /// commit for someone else's, so a later change there can't be asked for.
    revision: &'static str,
    pub kind: Kind,
    /// The published file.
    pub(crate) file: &'static str,
    /// Not published yet: installed from `local_dir` (the training
    /// directory in Picacho's source, where `train.py` writes it) rather
    /// than downloaded.
    local: bool,
    /// What is kept in the models directory once installed: the file
    /// itself, or (Core ML) the model compiled from it.
    installed: &'static str,
    sha256: &'static str,
    pub size: u64,
    /// The features the model takes (Core ML needs the size), and the
    /// probability from which a candidate counts.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    dim: usize,
    pub threshold: f32,
}

/// The sign-in code model: a Core ML model on macOS, Picacho's own format
/// elsewhere. The same network either way (see `models/otp/train.py`).
#[cfg(target_os = "macos")]
pub const OTP: Model = OTP_COREML;
#[cfg(not(target_os = "macos"))]
pub const OTP: Model = OTP_NATIVE;

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
const OTP_COREML: Model = Model {
    id: "otp",
    label: "Sign-in code model",
    features: &["Hide sign-in codes"],
    repo: "pinaltech/veil-otp",
    revision: "main",
    kind: Kind::Scorer,
    file: "otp-v2.mlmodel",
    local: false,
    installed: "otp-v2.mlmodelc",
    sha256: "6fdb940c2ec3eb2fb69e5d0dd410baabba06151b7818b56b54a655243906afdc",
    size: 4_194_892,
    dim: otp::DIM,
    threshold: 0.5,
};
#[cfg_attr(target_os = "macos", allow(dead_code))]
const OTP_NATIVE: Model = Model {
    id: "otp",
    label: "Sign-in code model",
    features: &["Hide sign-in codes"],
    repo: "pinaltech/veil-otp",
    revision: "main",
    kind: Kind::Scorer,
    file: "otp-v2.bin",
    local: false,
    installed: "otp-v2.bin",
    sha256: "7a08e7aa401e9f8e89d0a9c247f290230382c42c4c2a03f7b38dbeea274a89f3",
    size: 4_194_584,
    dim: otp::DIM,
    threshold: 0.5,
};

/// Epoch TBS, the date and time model (see `models/tbs/train.py`): the
/// same file on every platform.
pub const WHEN: Model = Model {
    id: "tbs",
    label: "Date and time model",
    features: &["Understand typed dates"],
    repo: "pinaltech/epoch-tbs",
    revision: "main",
    kind: Kind::Tagger,
    file: "tbs-v1.bin",
    local: false,
    installed: "tbs-v1.bin",
    sha256: "5035ed09e644033d7b53a7ea3dee558ba2099da874b0a5fc68baf2c032de0de5",
    size: 603_700,
    dim: when::DIM,
    threshold: 0.,
};

/// Vast Parcel, the tracking number model (see `models/parcel/train.py`):
/// a Core ML model on macOS, Picacho's own format elsewhere, the same
/// network either way. Until it is on Hugging Face, it is installed from
/// the files `train.py` writes in `models/parcel` (see `local_dir`).
#[cfg(target_os = "macos")]
pub const PARCEL: Model = PARCEL_COREML;
#[cfg(not(target_os = "macos"))]
pub const PARCEL: Model = PARCEL_NATIVE;

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
const PARCEL_COREML: Model = Model {
    id: "parcel",
    label: "Tracking number model",
    features: &["Find tracking numbers"],
    repo: "pinaltech/vast-parcel",
    revision: "main",
    kind: Kind::Scorer,
    file: "parcel-v2.mlmodel",
    local: false,
    installed: "parcel-v2.mlmodelc",
    sha256: "879eff48a99e95773029941ce3eb8c28787fe1b0ab3211a448f8d1e12dd547ca",
    size: 4_194_893,
    dim: parcel::DIM,
    threshold: 0.5,
};
#[cfg_attr(target_os = "macos", allow(dead_code))]
const PARCEL_NATIVE: Model = Model {
    id: "parcel",
    label: "Tracking number model",
    features: &["Find tracking numbers"],
    repo: "pinaltech/vast-parcel",
    revision: "main",
    kind: Kind::Scorer,
    file: "parcel-v2.bin",
    local: false,
    installed: "parcel-v2.bin",
    sha256: "be356d4e950411be8f863f101d82afbffaed44fb7a46e30e4744dec2dbfd1cf9",
    size: 4_194_584,
    dim: parcel::DIM,
    threshold: 0.5,
};

/// Echo Replies, the reply suggestion model (see `models/replies/train.py`):
/// the same file on every platform, run by Picacho's own runtime, published
/// as `pinaltech/echo-replies`.
pub const REPLIES: Model = Model {
    id: "replies",
    label: "Reply suggestion model",
    features: &["Suggest replies"],
    repo: "pinaltech/echo-replies",
    revision: "main",
    kind: Kind::Tagger,
    file: "replies-v2.bin",
    local: false,
    installed: "replies-v2.bin",
    sha256: "513859aa33dae62b7466ba03648ff8ccb5b2b918a9dfbcca4c3f058674c84312",
    size: 8_928_772,
    dim: replies::DIM,
    threshold: 0.,
};

/// Sift Categories, the inbox category model (see
/// `models/categories/train.py`): the same file on every platform, run by
/// Picacho's own runtime, published as `pinaltech/sift-categories`.
pub const CATEGORIES: Model = Model {
    id: "categories",
    label: "Inbox category model",
    features: &["Sort the inbox"],
    repo: "pinaltech/sift-categories",
    revision: "main",
    kind: Kind::Tagger,
    file: "categories-v2.bin",
    local: false,
    installed: "categories-v2.bin",
    sha256: "f5127299e74be63c14369e3f5ee62bf1ca415e2794038b7380e226e800ab7022",
    size: 4_459_064,
    dim: categories::DIM,
    threshold: 0.,
};

/// The summary model (`manage::summarize`), where the system has none of
/// its own: Alibaba's Qwen3 as published (Apache 2.0), thinking turned off
/// in each prompt, in 4 bits (Q4_K_M; Qwen publishes only Q8_0 itself):
/// Qwen3 0.6B on phones (about 400 MB), Qwen3 1.7B on computers (about
/// 1.1 GB), as measured in `spikes/summarize-qwen3`. Both are kept in
/// downloaded from `unsloth/Qwen3-0.6B-GGUF` and `unsloth/Qwen3-1.7B-GGUF`
/// at the commits below (Apache 2.0, as Qwen3 is).
#[cfg(any(target_os = "android", target_os = "ios"))]
pub const SUMMARIES: Model = SUMMARIES_SMALL;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub const SUMMARIES: Model = SUMMARIES_LARGE;

#[cfg_attr(not(any(target_os = "android", target_os = "ios")), allow(dead_code))]
pub(crate) const SUMMARIES_SMALL: Model = Model {
    id: "summaries",
    label: "Summary model",
    features: &["Summaries", "Writing help"],
    repo: "unsloth/Qwen3-0.6B-GGUF",
    revision: "50968a4468ef4233ed78cd7c3de230dd1d61a56b",
    kind: Kind::Generator,
    file: "Qwen3-0.6B-Q4_K_M.gguf",
    local: false,
    installed: "Qwen3-0.6B-Q4_K_M.gguf",
    sha256: "ac2d97712095a558e31573f62f466a3f9d93990898b0ec79d7c974c1780d524a",
    size: 396_705_472,
    dim: 0,
    threshold: 0.,
};
#[cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
pub(crate) const SUMMARIES_LARGE: Model = Model {
    id: "summaries",
    label: "Summary model",
    features: &["Summaries", "Writing help", "Extract action items"],
    repo: "unsloth/Qwen3-1.7B-GGUF",
    revision: "d7f544eead698dbd1f15126ef60b45a1e1933222",
    kind: Kind::Generator,
    file: "Qwen3-1.7B-Q4_K_M.gguf",
    local: false,
    installed: "Qwen3-1.7B-Q4_K_M.gguf",
    sha256: "b139949c5bd74937ad8ed8c8cf3d9ffb1e99c866c823204dc42c0d91fa181897",
    size: 1_107_409_472,
    dim: 0,
    threshold: 0.,
};

/// The architecture the summary model's metadata must name.
const SUMMARIES_ARCHITECTURE: &str = "qwen3";

/// The search model (`manage::semantic`): Microsoft's multilingual-e5-small
/// (MIT; 118M weights, 384 numbers a vector, about 100 languages) in 8 bits
/// (Q8_0, within 0.0001 cosine of the original), the same file on every
/// platform, from `cstr/multilingual-e5-small-GGUF` at the commit below
/// (MIT, as the model is).
pub const SEARCH: Model = Model {
    id: "semantic",
    label: "Search model",
    features: &["Search by meaning"],
    repo: "cstr/multilingual-e5-small-GGUF",
    revision: "178420da727e544c2689e89b6648b205ad176eda",
    kind: Kind::Embedder,
    file: "multilingual-e5-small-q8_0.gguf",
    local: false,
    installed: "multilingual-e5-small-q8_0.gguf",
    sha256: "0a34067a40f25d3149b36885faa62bee0e5284d0f9edc102acfc00e115d953e8",
    size: 131_624_960,
    dim: 0,
    threshold: 0.,
};

/// The architecture the search model's metadata must name.
const SEARCH_ARCHITECTURE: &str = "bert";

/// Every model Local AI can download.
pub const MODELS: [&Model; 7] = [
    &OTP,
    &WHEN,
    &PARCEL,
    &REPLIES,
    &CATEGORIES,
    &SUMMARIES,
    &SEARCH,
];

/// The model with this id.
pub fn model(id: &str) -> Option<&'static Model> {
    MODELS.into_iter().find(|m| m.id == id)
}

/// Whether Local AI is turned on.
pub fn enabled(store: &Store) -> bool {
    store.preference(ENABLED_PREFERENCE).as_deref() == Some("true")
}
/// Whether sign-in codes are to be hidden (Local AI on, and the feature on).
pub fn otp_enabled(store: &Store) -> bool {
    enabled(store) && store.preference(OTP_PREFERENCE).as_deref() == Some("true")
}
/// Whether tracking numbers are confirmed by the model (Local AI on, and the
/// feature on).
pub fn parcel_enabled(store: &Store) -> bool {
    enabled(store) && store.preference(PARCEL_PREFERENCE).as_deref() == Some("true")
}
/// Whether replies are suggested (Local AI on, and the feature on).
pub fn replies_enabled(store: &Store) -> bool {
    enabled(store) && store.preference(REPLIES_PREFERENCE).as_deref() == Some("true")
}
/// The suggested replies chosen and turned away so far.
pub fn reply_history(store: &Store) -> replies::History {
    store
        .preference(REPLY_HISTORY_PREFERENCE)
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}
/// Whether the inbox category model sorts the inbox (Local AI on, and the
/// feature on).
pub fn categories_enabled(store: &Store) -> bool {
    enabled(store) && store.preference(CATEGORIES_PREFERENCE).as_deref() == Some("true")
}
/// What was learned from the mail the person moved to another category.
pub fn categories_learned(store: &Store) -> categories::Learned {
    store
        .preference(CATEGORIES_LEARNED_PREFERENCE)
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}
/// Whether typed dates are understood (Local AI on, and the feature on).
pub fn when_enabled(store: &Store) -> bool {
    enabled(store) && store.preference(WHEN_PREFERENCE).as_deref() == Some("true")
}
/// Whether mail is searched by meaning (Local AI on, the feature on, and
/// built with it).
pub fn semantic_enabled(store: &Store) -> bool {
    cfg!(feature = "semantic")
        && enabled(store)
        && store.preference(SEMANTIC_PREFERENCE).as_deref() == Some("true")
}

/// Where an unpublished model is installed from: `PICACHO_LOCAL_MODELS`
/// (a directory holding its files; Settings → Developer → Config, or the
/// environment, `sync::app_config`), or else its training directory in the
/// source Picacho was built from (`models/<id>`, where `train.py` writes
/// them).
pub fn local_dir(model: &Model) -> PathBuf {
    match crate::sync::app_config::get("PICACHO_LOCAL_MODELS") {
        Some(dir) => PathBuf::from(dir),
        // Translation models are packed into models/translation/out
        // (models/translation/tool).
        None if model.kind == Kind::Translator => {
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("models/translation/out")
        }
        None => PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("models")
            .join(model.id),
    }
}

/// The directory the models are kept in: `models/` in Picacho's folder
/// on computers, else inside the data directory (see `paths`).
pub fn models_dir(store: &Store) -> PathBuf {
    crate::manage::paths::models_dir_for(&store.path)
}

impl Model {
    fn path(&self, store: &Store) -> PathBuf {
        models_dir(store).join(self.installed)
    }

    /// The published file's SHA-256 digest (hex): which file it is.
    pub fn sha256(&self) -> &'static str {
        self.sha256
    }

    /// Whether the model is on this computer.
    pub fn is_installed(&self, store: &Store) -> bool {
        self.path(store).exists()
    }

    /// Downloads the model, checks it is exactly the published file, and
    /// keeps it (compiled for Core ML on macOS). `received` counts the bytes
    /// downloaded so far. Blocks; run off the main thread.
    pub fn install(&self, store: &Store, received: &AtomicU64) -> Result<()> {
        lock(&INSTALLING).push(self.file);
        let installed = self.install_now(store, received);
        let mut installing = lock(&INSTALLING);
        if let Some(i) = installing.iter().position(|f| *f == self.file) {
            installing.swap_remove(i);
        }
        drop(installing);
        changed_on_disk();
        installed
    }
    fn install_now(&self, store: &Store, received: &AtomicU64) -> Result<()> {
        if self.kind.gguf().is_some() || self.kind == Kind::Translator {
            return self.install_to_disk(store, received);
        }
        // Another server for every model (Settings → Developer → Config, or
        // the environment): what it sends is checked as the published file.
        let bytes = match crate::sync::app_config::get("PICACHO_MODELS_URL").ok_or(()) {
            Ok(base) => {
                let url = format!("{}/{}", base.trim_end_matches('/'), self.file);
                crate::sync::models::download(&url, self.size, received)?
            }
            Err(_) if self.local => self.read_local(received)?,
            // The published file, where this checkout already has it (just
            // trained or packed here): the same bytes, checked below.
            Err(_) => match self.same_local(received) {
                Some(bytes) => bytes,
                None => crate::sync::models::download(&self.url(), self.size, received)?,
            },
        };
        let digest: String = Sha256::digest(&bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        ensure!(
            bytes.len() as u64 == self.size && digest == self.sha256,
            t!("manage-local-ai-the-downloaded-model-isnt-the-published")
        );
        let dir = models_dir(store);
        let target = self.path(store);
        std::fs::create_dir_all(target.parent().unwrap_or(&dir))?;
        let partial = target.with_file_name(format!("{}.partial", self.file));
        std::fs::write(&partial, &bytes)?;
        let result = self.place(&partial, &self.path(store));
        let _ = std::fs::remove_file(&partial);
        result?;
        // What was installed has to load. One that doesn't is removed:
        // left, it counted as installed (`installed` checks the file is
        // there), and failed again each time it was used.
        let loaded = match self.kind {
            Kind::Scorer => self.load(store).map(drop),
            Kind::Tagger => self.load_tagger(store).map(drop),
            Kind::Translator => self.check_translator(&self.path(store)),
            Kind::Generator | Kind::Embedder => self.check_gguf(&self.path(store)),
        };
        if loaded.is_err() {
            let path = self.path(store);
            let _ = std::fs::remove_dir_all(&path).or_else(|_| std::fs::remove_file(&path));
        }
        loaded
    }

    /// `install_now` for a model too large to hold in memory (a GGUF
    /// model, or a translation model of some 80 MB): written to a
    /// `.partial` file as it arrives (or is copied from `local_dir`), hashed
    /// on the way, and kept only once it is exactly the published file and
    /// its header reads.
    fn install_to_disk(&self, store: &Store, received: &AtomicU64) -> Result<()> {
        let target = self.path(store);
        std::fs::create_dir_all(target.parent().unwrap_or(&models_dir(store)))?;
        let partial = target.with_file_name(format!("{}.partial", self.file));
        let installed = (|| {
            let local = local_dir(self).join(self.file);
            let (size, digest) = match crate::sync::app_config::get("PICACHO_MODELS_URL") {
                Some(base) => {
                    let url = format!("{}/{}", base.trim_end_matches('/'), self.file);
                    crate::sync::models::download_to(&url, self.size, &partial, received)?
                }
                // Unpublished, or already in this checkout at the published
                // size: copied (and checked like a download).
                None if self.local
                    || std::fs::metadata(&local).is_ok_and(|m| m.len() == self.size) =>
                {
                    let from = std::fs::File::open(&local).with_context(|| {
                        t!(
                            "manage-local-ai-runtime-couldnt-read",
                            path = local.display()
                        )
                    })?;
                    let mut to = std::io::BufWriter::new(std::fs::File::create(&partial)?);
                    let copied = crate::sync::models::stream(from, &mut to, self.size, received)?;
                    to.into_inner().map_err(|e| e.into_error())?.sync_all()?;
                    copied
                }
                None => {
                    crate::sync::models::download_to(&self.url(), self.size, &partial, received)?
                }
            };
            ensure!(
                size == self.size && hex(&digest) == self.sha256,
                t!("manage-local-ai-the-downloaded-model-isnt-the-published")
            );
            match self.kind {
                Kind::Translator => self.check_translator(&partial)?,
                _ => self.check_gguf(&partial)?,
            }
            std::fs::rename(&partial, &target)?;
            Ok(())
        })();
        if installed.is_err() {
            let _ = std::fs::remove_file(&partial);
        }
        installed
    }

    /// Whether the model at `path` is one Picacho runs: a GGUF file of the
    /// architecture its kind expects (`Kind::gguf`). Only its header is
    /// read.
    fn check_gguf(&self, path: &std::path::Path) -> Result<()> {
        let mut file = std::io::BufReader::new(std::fs::File::open(path)?);
        let architecture = gguf::architecture(&mut file).with_context(|| {
            t!(
                "manage-local-ai-the-model-wont-load",
                model = self.label.to_lowercase()
            )
        })?;
        ensure!(
            Some(architecture.as_str()) == self.kind.gguf(),
            t!(
                "manage-local-ai-the-model-wont-load",
                model = self.label.to_lowercase()
            )
        );
        Ok(())
    }

    /// The published file from `local_dir`, if it's there and the same
    /// size: a development checkout that trained or packed it needn't
    /// download it again. (On other computers the folder isn't there.)
    fn same_local(&self, received: &AtomicU64) -> Option<Vec<u8>> {
        let path = local_dir(self).join(self.file);
        if std::fs::metadata(&path).ok()?.len() != self.size {
            return None;
        }
        let bytes = std::fs::read(&path).ok()?;
        let digest: String = Sha256::digest(&bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        (digest == self.sha256).then(|| {
            received.store(bytes.len() as u64, std::sync::atomic::Ordering::Relaxed);
            bytes
        })
    }

    /// The unpublished model's file from `local_dir`.
    fn read_local(&self, received: &AtomicU64) -> Result<Vec<u8>> {
        let path = local_dir(self).join(self.file);
        let bytes = std::fs::read(&path).with_context(|| {
            t!(
                "manage-local-ai-the-isnt-published-yet-and-isnt",
                model = self.label.to_lowercase(),
                path = path.display(),
                id = self.id
            )
        })?;
        received.store(bytes.len() as u64, std::sync::atomic::Ordering::Relaxed);
        Ok(bytes)
    }

    /// Where the model is published.
    fn url(&self) -> String {
        format!(
            "{MODELS_URL}/{}/resolve/{}/{}",
            self.repo, self.revision, self.file
        )
    }

    #[cfg(target_os = "macos")]
    fn place(&self, downloaded: &std::path::Path, target: &std::path::Path) -> Result<()> {
        match self.kind {
            Kind::Scorer => coreml::compile(downloaded, target),
            Kind::Translator => {
                self.check_translator(downloaded)?;
                std::fs::rename(downloaded, target)?;
                Ok(())
            }
            Kind::Tagger => {
                runtime::NativeTagger::load(downloaded)?;
                std::fs::rename(downloaded, target)?;
                Ok(())
            }
            Kind::Generator | Kind::Embedder => {
                self.check_gguf(downloaded)?;
                std::fs::rename(downloaded, target)?;
                Ok(())
            }
        }
    }
    #[cfg(not(target_os = "macos"))]
    fn place(&self, downloaded: &std::path::Path, target: &std::path::Path) -> Result<()> {
        match self.kind {
            Kind::Scorer => drop(runtime::NativeModel::load(downloaded)?),
            Kind::Tagger => drop(runtime::NativeTagger::load(downloaded)?),
            Kind::Translator => self.check_translator(downloaded)?,
            Kind::Generator | Kind::Embedder => self.check_gguf(downloaded)?,
        }
        std::fs::rename(downloaded, target)?;
        Ok(())
    }

    /// The installed model, ready to score.
    pub fn load(&self, store: &Store) -> Result<Box<dyn runtime::Scorer>> {
        let path = self.path(store);
        ensure!(
            path.exists(),
            t!("manage-local-ai-isnt-installed", label = self.label)
        );
        #[cfg(target_os = "macos")]
        let scorer: Box<dyn runtime::Scorer> = Box::new(
            coreml::CoreMlModel::load(&path, self.dim)
                .with_context(|| t!("manage-local-ai-core-ml-couldnt-load-the-model"))?,
        );
        #[cfg(not(target_os = "macos"))]
        let scorer: Box<dyn runtime::Scorer> = {
            let model = runtime::NativeModel::load(&path)?;
            ensure!(
                model.threshold.is_finite(),
                t!("manage-local-ai-the-model-has-no-threshold")
            );
            Box::new(model)
        };
        Ok(scorer)
    }

    /// Whether the translation model at `path` reads (its parts are all
    /// there, its configuration is one Picacho runs).
    fn check_translator(&self, path: &std::path::Path) -> Result<()> {
        #[cfg(feature = "envoy")]
        {
            let package = marian::Package::open(path)
                .with_context(|| t!("manage-translate-model-wont-load", model = self.id))?;
            drop(package);
            Ok(())
        }
        #[cfg(not(feature = "envoy"))]
        {
            let _ = path;
            anyhow::bail!(t!("manage-translate-model-wont-load", model = self.id))
        }
    }

    /// The installed labeller (a `Kind::Tagger` model).
    pub fn load_tagger(&self, store: &Store) -> Result<runtime::NativeTagger> {
        let path = self.path(store);
        ensure!(
            path.exists(),
            t!("manage-local-ai-isnt-installed", label = self.label)
        );
        runtime::NativeTagger::load(&path)
    }

    /// The space the installed model takes, in bytes (0 when it isn't).
    pub fn installed_size(&self, store: &Store) -> u64 {
        size_of(&self.path(store))
    }

    /// Deletes the model from this computer.
    pub fn remove(&self, store: &Store) -> Result<()> {
        changed_on_disk();
        #[cfg(feature = "envoy")]
        if self.kind == Kind::Translator {
            marian::unload(self.id);
        }
        #[cfg(feature = "qwen3")]
        if self.kind == Kind::Generator {
            summarize::unload();
        }
        #[cfg(feature = "semantic")]
        if self.kind == Kind::Embedder {
            embed::unload();
        }
        let path = self.path(store);
        if path.is_dir() {
            std::fs::remove_dir_all(&path)
        } else if path.exists() {
            std::fs::remove_file(&path)
        } else {
            Ok(())
        }
        .with_context(|| t!("manage-local-ai-couldnt-delete", path = path.display()))
    }
}

/// The sign-in code detector, with the installed model.
pub fn otp_detector(store: &Store) -> Result<otp::Detector> {
    Ok(otp::Detector::new(OTP.load(store)?, OTP.threshold))
}

/// The tracking number confirmer, with the installed model.
pub fn parcel_confirmer(store: &Store) -> Result<parcel::Confirmer> {
    Ok(parcel::Confirmer::new(
        PARCEL.load(store)?,
        PARCEL.threshold,
    ))
}

/// The reply suggester, with the installed model.
pub fn reply_suggester(store: &Store) -> Result<replies::Suggester> {
    replies::Suggester::new(REPLIES.load_tagger(store)?)
}

/// The inbox category model, with what was learned here.
pub fn category_ai(store: &Store) -> Result<categories::Ai> {
    let model = categories::Model::new(CATEGORIES.load_tagger(store)?)?;
    Ok(categories::Ai::new(model, categories_learned(store)))
}

/// The date and time reader, with the installed model.
pub fn when_parser(store: &Store) -> Result<when::Parser> {
    Ok(when::Parser::new(WHEN.load_tagger(store)?))
}

/// The date and time reader for work off the window's thread (reading the
/// time a search names, `semantic::period`), where Understand typed dates
/// is on and its model loads: loaded once and kept (600 KB) until the
/// model is installed or deleted again.
#[cfg_attr(not(any(feature = "semantic", feature = "qwen3")), allow(dead_code))]
pub fn when_labeller(store: &Store) -> Option<std::sync::Arc<when::Parser>> {
    type Kept = (PathBuf, u64, std::sync::Arc<when::Parser>);
    static KEPT: std::sync::Mutex<Option<Kept>> = std::sync::Mutex::new(None);
    if !when_enabled(store) {
        return None;
    }
    let path = WHEN.path(store);
    let generation = DISK_CHANGES.load(std::sync::atomic::Ordering::Acquire);
    let mut kept = lock(&KEPT);
    if let Some((p, g, parser)) = kept.as_ref()
        && *p == path
        && *g == generation
    {
        return Some(parser.clone());
    }
    let parser = std::sync::Arc::new(when_parser(store).ok()?);
    *kept = Some((path, generation, parser.clone()));
    Some(parser)
}

/// Deletes what isn't a current model: one left from an earlier version
/// (an `otp-v1.bin` once a later one is used), or a download that never
/// finished.
pub fn remove_stale(store: &Store) -> Result<()> {
    changed_on_disk();
    let Ok(entries) = std::fs::read_dir(models_dir(store)) else {
        return Ok(());
    };
    let current: Vec<&str> = MODELS.iter().map(|m| m.installed).collect();
    // Downloads still under way (the summary model's takes minutes).
    let partials: Vec<String> = lock(&INSTALLING)
        .iter()
        .map(|f| format!("{f}.partial"))
        .collect();
    for entry in entries.flatten() {
        let name = entry.file_name();
        if partials.iter().any(|p| name.to_str() == Some(p)) {
            continue;
        }
        // Translation's models are kept apart (`TRANSLATION_DIR`).
        if current.iter().any(|c| name.to_str() == Some(c)) || name == TRANSLATION_DIR {
            continue;
        }
        let path = entry.path();
        if path.is_dir() {
            std::fs::remove_dir_all(&path)
        } else {
            std::fs::remove_file(&path)
        }
        .with_context(|| t!("manage-local-ai-couldnt-delete", path = path.display()))?;
    }
    Ok(())
}

/// Lets every loaded model go (Picacho locked, left the front on a phone,
/// or its models were deleted). Work under way keeps its model until it
/// ends.
pub fn unload_all() {
    #[cfg(feature = "envoy")]
    marian::unload_all();
    #[cfg(feature = "qwen3")]
    summarize::unload();
    #[cfg(feature = "semantic")]
    embed::unload();
}

/// Deletes every installed model.
pub fn remove_all(store: &Store) -> Result<()> {
    changed_on_disk();
    // Translation's stay installed, and may stay loaded.
    #[cfg(feature = "qwen3")]
    summarize::unload();
    #[cfg(feature = "semantic")]
    embed::unload();
    let dir = models_dir(store);
    if !dir.exists() {
        return Ok(());
    }
    // Translation's models are Translation's to delete.
    let entries = std::fs::read_dir(&dir)
        .with_context(|| t!("manage-local-ai-couldnt-delete-2", dir = dir.display()))?;
    for entry in entries.flatten() {
        let path = entry.path();
        if entry.file_name() == TRANSLATION_DIR {
            continue;
        }
        if path.is_dir() {
            std::fs::remove_dir_all(&path)
        } else {
            std::fs::remove_file(&path)
        }
        .with_context(|| t!("manage-local-ai-couldnt-delete-2", dir = dir.display()))?;
    }
    // Nothing of Translation's left: the folder goes too, as before.
    if std::fs::read_dir(&dir).is_ok_and(|mut d| d.next().is_none()) {
        let _ = std::fs::remove_dir(&dir);
    }
    Ok(())
}

/// The folder in the models directory translation models are kept in.
pub const TRANSLATION_DIR: &str = "translation";

/// The translation models' folder.
pub fn translation_dir(store: &Store) -> PathBuf {
    models_dir(store).join(TRANSLATION_DIR)
}

/// Deletes every translation model (Translation was turned off).
pub fn remove_translation_models(store: &Store) -> Result<()> {
    changed_on_disk();
    let dir = translation_dir(store);
    #[cfg(feature = "envoy")]
    for model in marian::models() {
        marian::unload(model.id);
    }
    if dir.exists() {
        std::fs::remove_dir_all(&dir)
            .with_context(|| t!("manage-local-ai-couldnt-delete-2", dir = dir.display()))?;
    }
    Ok(())
}

/// The space the translation models take, in bytes.
pub fn translation_size(store: &Store) -> u64 {
    size_of(&translation_dir(store))
}

/// The files of the models being installed now, whose `.partial`
/// downloads `remove_stale` leaves.
static INSTALLING: std::sync::Mutex<Vec<&'static str>> = std::sync::Mutex::new(Vec::new());

fn lock<T>(mutex: &std::sync::Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

/// Raised whenever Picacho installs or deletes models (`on_disk`).
static DISK_CHANGES: AtomicU64 = AtomicU64::new(0);
fn changed_on_disk() {
    DISK_CHANGES.fetch_add(1, std::sync::atomic::Ordering::AcqRel);
}

/// What's installed, as `on_disk` found it.
#[derive(Clone, Debug, Default)]
pub struct OnDisk {
    /// The space the installed models take, in bytes.
    pub total: u64,
    /// The installed models' ids, and the space each takes.
    pub installed: Vec<(&'static str, u64)>,
}
impl OnDisk {
    pub fn has(&self, model: &Model) -> bool {
        self.installed.iter().any(|(id, _)| *id == model.id)
    }
    /// The space `model` takes, 0 when it isn't installed.
    pub fn size(&self, model: &Model) -> u64 {
        self.installed
            .iter()
            .find(|(id, _)| *id == model.id)
            .map_or(0, |(_, size)| *size)
    }
}

/// What models are installed, and the space they take, for Settings, which
/// draws often (each tick of a download's progress): looked for on disk
/// again only once Picacho installed or deleted one, or a second later
/// (one placed by hand), not walking the folder on every frame.
pub fn on_disk(store: &Store) -> OnDisk {
    type Seen = (PathBuf, u64, std::time::Instant, OnDisk);
    static SEEN: std::sync::Mutex<Option<Seen>> = std::sync::Mutex::new(None);
    let dir = models_dir(store);
    let generation = DISK_CHANGES.load(std::sync::atomic::Ordering::Acquire);
    let mut seen = SEEN.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((d, g, at, found)) = seen.as_ref()
        && *d == dir
        && *g == generation
        && at.elapsed() < std::time::Duration::from_secs(1)
    {
        return found.clone();
    }
    let found = OnDisk {
        total: installed_size(store),
        installed: MODELS
            .iter()
            .filter(|m| m.is_installed(store))
            .map(|m| (m.id, m.installed_size(store)))
            .collect(),
    };
    *seen = Some((dir, generation, std::time::Instant::now(), found.clone()));
    found
}

/// The space the installed models take, in bytes.
pub fn installed_size(store: &Store) -> u64 {
    size_of(&models_dir(store)).saturating_sub(translation_size(store))
}

/// The size of a file, or of everything in a directory.
fn size_of(path: &std::path::Path) -> u64 {
    match std::fs::metadata(path) {
        Ok(m) if m.is_dir() => std::fs::read_dir(path)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| size_of(&e.path()))
            .sum(),
        Ok(m) => m.len(),
        Err(_) => 0,
    }
}

/// A published model file for tests: the one `models/otp/train.py` just
/// wrote, if it is there and is the published one, else the published file,
/// downloaded once into `target/test-models` and checked like an install.
/// The model files aren't kept in git; they are published on Hugging Face.
#[cfg(test)]
pub(crate) fn test_model(file: &str) -> PathBuf {
    use std::sync::Mutex;
    static FETCHING: Mutex<()> = Mutex::new(());
    let model = [
        &OTP_NATIVE,
        &OTP_COREML,
        &WHEN,
        &PARCEL_NATIVE,
        &PARCEL_COREML,
        &REPLIES,
        &CATEGORIES,
    ]
    .into_iter()
    .find(|m| m.file == file)
    .unwrap_or_else(|| panic!("no published model is named {file}"));
    let published = |path: &std::path::Path| {
        std::fs::read(path).is_ok_and(|bytes| {
            bytes.len() as u64 == model.size && hex(&Sha256::digest(&bytes)) == model.sha256
        })
    };
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let trained = root.join("models").join(model.id).join(file);
    if published(&trained) {
        return trained;
    }
    assert!(
        !model.local,
        "{} isn't published yet and the trained file isn't the one the app expects: \
         run models/{}/train.py --coreml and update its size and digest",
        trained.display(),
        model.id
    );
    let cached = root.join("target/test-models").join(file);
    let _fetching = FETCHING.lock().unwrap_or_else(|e| e.into_inner());
    if published(&cached) {
        return cached;
    }
    let url = model.url();
    // A few tries: one dropped connection shouldn't fail the whole run
    // (CI also keeps `target/test-models` between runs).
    let mut tries = 0;
    let bytes = loop {
        tries += 1;
        match crate::sync::models::download(&url, model.size, &AtomicU64::new(0)) {
            Ok(bytes) => break bytes,
            Err(e) if tries >= 4 => {
                panic!("couldn't download {url} for the tests ({tries} tries): {e:#}")
            }
            Err(_) => std::thread::sleep(std::time::Duration::from_secs(2 * tries)),
        }
    };
    assert_eq!(
        (bytes.len() as u64, hex(&Sha256::digest(&bytes)).as_str()),
        (model.size, model.sha256),
        "{url} isn't the model the app expects: update its size and digest"
    );
    std::fs::create_dir_all(cached.parent().unwrap()).unwrap();
    let partial = cached.with_extension("partial");
    std::fs::write(&partial, &bytes).unwrap();
    std::fs::rename(&partial, &cached).unwrap();
    cached
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every model is downloaded from a repository that exists: Picacho's
    /// own at `main`, someone else's (Qwen3's quantizer) at a fixed commit,
    /// so what is asked for can't change under the digest. The summary
    /// model asked for `pinaltech/qwen3-gguf`, never published, and every
    /// download answered 401.
    #[test]
    fn models_come_from_their_repositories() {
        let all = [
            OTP_NATIVE,
            OTP_COREML,
            WHEN,
            PARCEL_NATIVE,
            PARCEL_COREML,
            REPLIES,
            CATEGORIES,
            SUMMARIES_SMALL,
            SUMMARIES_LARGE,
            SEARCH,
        ];
        for model in &all {
            let (owner, name) = model.repo.split_once('/').expect("owner/name");
            assert!(!owner.is_empty() && !name.is_empty() && !name.contains('/'));
            let commit =
                model.revision.len() == 40 && model.revision.bytes().all(|b| b.is_ascii_hexdigit());
            if owner == "pinaltech" {
                assert_eq!(model.revision, "main", "{}", model.id);
            } else {
                assert!(commit, "{} is pinned to a commit", model.id);
            }
            assert_eq!(
                model.url(),
                format!(
                    "https://huggingface.co/{}/resolve/{}/{}",
                    model.repo, model.revision, model.file
                )
            );
        }
        assert_eq!(
            SUMMARIES_LARGE.url(),
            "https://huggingface.co/unsloth/Qwen3-1.7B-GGUF/resolve/\
             d7f544eead698dbd1f15126ef60b45a1e1933222/Qwen3-1.7B-Q4_K_M.gguf"
        );
        assert!(!all.iter().any(|m| m.repo.contains("qwen3-gguf")));
        // Envoy Translate's models exist only with its feature.
        #[cfg(feature = "envoy")]
        assert!(super::marian::REPO.starts_with("pinaltech/"));
    }

    #[test]
    fn the_published_models_are_the_ones_the_app_expects() {
        // The files on Hugging Face (or just trained) match the sizes and
        // digests here; `test_model` checks both, downloading if needed.
        for model in [
            OTP_NATIVE,
            OTP_COREML,
            WHEN,
            PARCEL_NATIVE,
            PARCEL_COREML,
            CATEGORIES,
        ] {
            let bytes = std::fs::read(test_model(model.file)).unwrap();
            assert_eq!(hex(&Sha256::digest(&bytes)), model.sha256, "{}", model.file);
            assert_eq!(bytes.len() as u64, model.size, "{}", model.file);
        }
        assert_eq!(OTP_NATIVE.threshold, OTP_COREML.threshold);
        runtime::NativeTagger::load(&test_model(WHEN.file)).unwrap();
    }

    /// Installs the date and time model as the app does, from Hugging
    /// Face, and reads a time with it. Needs the network:
    /// `cargo test installs_the_date_model -- --ignored`.
    #[test]
    #[ignore]
    fn installs_the_date_model_from_hugging_face() -> Result<()> {
        let p = std::env::temp_dir().join(format!("mail-test-{}", uuid::Uuid::new_v4()));
        let store = Store::open(&p)?;
        let received = AtomicU64::new(0);
        WHEN.install(&store, &received)?;
        assert!(WHEN.is_installed(&store));
        assert_eq!(
            received.load(std::sync::atomic::Ordering::Relaxed),
            WHEN.size
        );
        let parser = when_parser(&store)?;
        let now = chrono::Utc::now();
        assert!(parser.parse("tmrw at 6", &now).is_some());
        assert!(parser.parse("übermorgen um 18 uhr", &now).is_some());
        assert!(parser.parse("hello there", &now).is_none());
        WHEN.remove(&store)?;
        drop(store);
        std::fs::remove_dir_all(p)?;
        Ok(())
    }

    /// A GGUF header naming `architecture`, and nothing else.
    fn gguf_header(architecture: &str) -> Vec<u8> {
        let mut out = b"GGUF".to_vec();
        out.extend(3u32.to_le_bytes());
        out.extend(0u64.to_le_bytes());
        out.extend(1u64.to_le_bytes());
        let key = b"general.architecture";
        out.extend((key.len() as u64).to_le_bytes());
        out.extend(key);
        out.extend(8u32.to_le_bytes());
        out.extend((architecture.len() as u64).to_le_bytes());
        out.extend(architecture.as_bytes());
        out
    }

    #[test]
    fn only_a_qwen3_gguf_counts_as_the_summary_model() -> Result<()> {
        let dir = std::env::temp_dir().join(format!("mail-test-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir)?;
        let file = dir.join("model.gguf");
        std::fs::write(&file, gguf_header("qwen3"))?;
        SUMMARIES.check_gguf(&file)?;
        std::fs::write(&file, gguf_header("llama"))?;
        assert!(SUMMARIES.check_gguf(&file).is_err());
        std::fs::write(&file, b"<html>Not found</html>")?;
        assert!(SUMMARIES.check_gguf(&file).is_err());
        assert!(SUMMARIES.check_gguf(&dir.join("missing")).is_err());
        std::fs::remove_dir_all(dir)?;
        // Both sizes have the same id, so settings and plans name either.
        assert_eq!(SUMMARIES_SMALL.id, SUMMARIES_LARGE.id);
        assert_eq!(model("summaries").map(|m| m.file), Some(SUMMARIES.file));
        Ok(())
    }

    #[test]
    fn only_a_bert_gguf_counts_as_the_search_model() -> Result<()> {
        let dir = std::env::temp_dir().join(format!("mail-test-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir)?;
        let file = dir.join("model.gguf");
        std::fs::write(&file, gguf_header("bert"))?;
        SEARCH.check_gguf(&file)?;
        // The summary model isn't the search model, nor the other way round.
        assert!(SUMMARIES.check_gguf(&file).is_err());
        std::fs::write(&file, gguf_header("qwen3"))?;
        assert!(SEARCH.check_gguf(&file).is_err());
        std::fs::remove_dir_all(dir)?;
        assert_eq!(model("semantic").map(|m| m.file), Some(SEARCH.file));
        assert_eq!(SEARCH.kind.gguf(), Some("bert"));
        assert_eq!(Kind::Tagger.gguf(), None);
        Ok(())
    }

    #[test]
    fn a_download_under_way_isnt_stale() -> Result<()> {
        let p = std::env::temp_dir().join(format!("mail-test-{}", uuid::Uuid::new_v4()));
        let store = Store::open(&p)?;
        std::fs::create_dir_all(models_dir(&store))?;
        let partial = models_dir(&store).join(format!("{}.partial", SUMMARIES.file));
        std::fs::write(&partial, b"half")?;
        lock(&INSTALLING).push(SUMMARIES.file);
        let kept = remove_stale(&store).map(|()| partial.exists());
        lock(&INSTALLING).retain(|f| *f != SUMMARIES.file);
        assert!(kept?);
        remove_stale(&store)?;
        assert!(!partial.exists());
        drop(store);
        std::fs::remove_dir_all(p)?;
        Ok(())
    }

    #[test]
    fn models_are_installed_loaded_and_removed_in_the_data_directory() -> Result<()> {
        let p = std::env::temp_dir().join(format!("mail-test-{}", uuid::Uuid::new_v4()));
        let store = Store::open(&p)?;
        assert!(!OTP.is_installed(&store) && OTP.load(&store).is_err());
        // As install leaves it, without the download.
        std::fs::create_dir_all(models_dir(&store))?;
        std::fs::copy(
            test_model("otp-v2.bin"),
            models_dir(&store).join("otp-v2.bin"),
        )?;
        #[cfg(not(target_os = "macos"))]
        {
            assert!(OTP.is_installed(&store));
            assert_eq!(OTP.installed_size(&store), OTP.size);
            assert_eq!(model("otp").unwrap().id, OTP.id);
            assert!(model("nope").is_none());
            let detector = otp_detector(&store)?;
            assert_eq!(
                detector.codes("Your code", "Your verification code is 482913."),
                ["482913"]
            );
            OTP.remove(&store)?;
            assert!(!OTP.is_installed(&store));
        }
        // An older version's file and an unfinished download go; the
        // current model stays.
        std::fs::copy(
            test_model("otp-v2.bin"),
            models_dir(&store).join(OTP.installed),
        )?;
        std::fs::write(models_dir(&store).join("otp-v1.bin"), b"old")?;
        std::fs::write(models_dir(&store).join("otp-v2.bin.partial"), b"half")?;
        remove_stale(&store)?;
        assert!(!models_dir(&store).join("otp-v1.bin").exists());
        assert!(!models_dir(&store).join("otp-v2.bin.partial").exists());
        assert!(OTP.is_installed(&store) || cfg!(target_os = "macos"));
        assert!(installed_size(&store) > 0 || cfg!(not(target_os = "macos")));
        remove_all(&store)?;
        assert!(!models_dir(&store).exists());
        assert_eq!(installed_size(&store), 0);
        drop(store);
        std::fs::remove_dir_all(p)?;
        Ok(())
    }
}
