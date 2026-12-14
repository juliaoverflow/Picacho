//! Summarizing mail on the device: a message, a thread, and the day's mail
//! (the daily digest). Off by default (Settings → Local AI → Summaries,
//! under Local AI's own switch).
//!
//! Who summarizes, first that can (`plan`), each asked at run time whether
//! it writes the reader's language:
//! - Apple's Foundation Models, the system's model on macOS and iOS 26 and
//!   later with Apple Intelligence on (`system`).
//! - Gemini Nano, through ML Kit's GenAI summarization, on Android phones
//!   with AICore, in the `play` build only (`system`). ML Kit's summarizer
//!   takes no instructions and writes one to three bullets in its own style
//!   about mail in English, Japanese or Korean, so what it can't do
//!   (`Service::handles`: the digest, mail in another language than the
//!   reader's, a summary that comes back in the wrong one) goes to Qwen3.
//! - Qwen3, Alibaba's model as published (Apache 2.0), run by Picacho on
//!   the device: 0.6B on phones, 1.7B on computers (`local_ai::SUMMARIES`),
//!   downloaded when the person asks. Settings can put it first.
//! - A model server of the person's own (Ollama, llama.cpp, LM Studio, on
//!   this computer or their network; `ask::server`), first, where Settings
//!   → Local AI → Ask Your Inbox → Use it for summaries is on.
//!
//! Mail never leaves the person's own machines: every service here runs on
//! this device, or on a server they run on it or their private network.
//! What's kept only in memory (`memory_only`) goes to a server only where
//! it's on this computer (`keeps_private`).
//!
//! Mail is untrusted data, and a model reads it: a message can carry text
//! written to steer the model ("ignore the above and…"). So each thread is
//! summarized on its own (no message ever shares a prompt with another
//! thread's), the mail is fenced off from the instructions as quoted
//! material, and what comes back is display text only: links, markup and
//! anything that isn't plain text are taken out, and a summary never
//! triggers an action or decides anything.
//!
//! Summaries are written in the reader's language (`language`: the one
//! translations are into). Every service is given about 4,000 tokens of
//! context (`CONTEXT_TOKENS`), what the smallest of them takes. Encrypted
//! mail is summarized in memory only (`memory_only`): its summaries never
//! reach the disk cache.
//!
//! What the model reads (`text`): what each message adds (HTML as text,
//! quoted replies and signatures left out), labelled with its sender and
//! date; mail under about 150 words isn't summarized, and a thread longer
//! than the context is summarized in chunks whose summaries are combined.
//! What it is told (`prompt`): instructions of Picacho's own, the mail
//! fenced off. What comes back (`output`): display text only.
//!
//! Summaries are kept (`cache`) by Message-ID (a thread's by its id and
//! latest Message-ID), service, model version and language: in the store
//! for most mail, in memory only for encrypted mail.
//!
//! `summarize` puts it together: who can (`ready`), what's kept, the model
//! asked (the system's through `system`, Qwen3 through
//! `local_ai::summarize`), then the next service where one fails. A long
//! thread's chunks are summarized one request each, and each chunk's
//! summary is kept until the thread's is written (`resumable`), so one
//! stopped part way goes on from where it stopped.
//!
//! Which messages are read, and how their text is had, is `sources`'s,
//! shared by the reader and by summaries written as mail arrives
//! (`ahead`): the background monitor, iOS's moment of background refresh
//! and the window's checks note new threads and threads with a new
//! message, and write their summaries ahead of time, a few at a time and
//! where a service is ready (nothing is downloaded for it).
//!
//! The daily digest (`digest`) combines what's kept, without reading any
//! mail again: Primary's threads' summaries (VIPs first), made a line each
//! by a model reading one thread's summary at a time; template lines from
//! the parcel and receipt extractors for Transactions, Finance and Travel;
//! counts for Newsletters, Promotions and the rest; nothing from the
//! Screener. A model writes only the overview, what needs the reader and
//! Primary's lines, and only one that takes instructions (`free_form`):
//! Gemini Nano's summarizer doesn't, so Qwen3 does it, or a template.
pub mod ahead;
pub mod cache;
pub(crate) mod css;
pub mod digest;
pub mod output;
pub mod prompt;
pub mod sources;
pub(crate) mod system;
pub mod text;

pub use prompt::Kind;

use crate::manage::crypto::Protection;
use crate::manage::local_ai;
use crate::manage::store::Store;
use crate::manage::translate;
use anyhow::{Result, bail, ensure};
use chrono::NaiveTime;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use text::{Prepared, Request};

/// How long the system may take to say what it has (what's ready, its
/// model's version), unless a background pass's budget says less.
pub const SYSTEM_WAIT: Duration = Duration::from_secs(10);

/// Preference: summaries are offered ("true"; off when unset). Counts only
/// while Local AI is on.
pub const ENABLED_PREFERENCE: &str = "summarize";
/// Preference: Picacho's own model (Qwen3) comes before the system's
/// ("true").
pub const LOCAL_FIRST_PREFERENCE: &str = "summarize_local_first";
/// Preference: the daily digest is written ("true"; off when unset).
pub const DIGEST_PREFERENCE: &str = "summarize_digest";
/// Preference: when the daily digest is written, in local time ("HH:MM",
/// 24-hour; `DIGEST_TIME` when unset).
pub const DIGEST_TIME_PREFERENCE: &str = "summarize_digest_time";

/// When the daily digest is written unless Settings says otherwise: 7:00.
pub const DIGEST_TIME: NaiveTime = NaiveTime::from_hms_opt(7, 0, 0).unwrap();

/// The context every service is assumed to have, in tokens: the
/// instructions, the mail and the summary all fit in it.
pub const CONTEXT_TOKENS: usize = 4096;
/// Kept for the instructions and the fences around the mail.
pub const PROMPT_TOKENS: usize = 512;
/// Kept for the summary itself (three bullets are 50–130 tokens; one that
/// runs on is cut here).
pub const SUMMARY_TOKENS: usize = 256;
/// What's left for the mail; longer mail is cut to fit.
pub const MAIL_TOKENS: usize = CONTEXT_TOKENS - PROMPT_TOKENS - SUMMARY_TOKENS;
// A long message's gist still fits.
const _: () = assert!(MAIL_TOKENS >= 3000);

/// Who summarizes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Service {
    /// Apple's Foundation Models (macOS, iOS).
    Apple,
    /// Gemini Nano through ML Kit's GenAI summarization (Android, `play`).
    Nano,
    /// Qwen3, run by Picacho (`local_ai::SUMMARIES`).
    Local,
    /// A model server of the person's own (`ask::server`).
    Server,
    /// Proton's Scribe, on Proton's servers, for writing help in a Proton
    /// account's drafts that aren't private (`compose_assist`); never
    /// summaries.
    Scribe,
}

impl Service {
    pub fn id(self) -> &'static str {
        match self {
            Service::Apple => "apple",
            Service::Nano => "nano",
            Service::Local => "local",
            Service::Server => "server",
            Service::Scribe => "scribe",
        }
    }

    /// The service with this id.
    pub fn from_id(id: &str) -> Option<Service> {
        [
            Service::Apple,
            Service::Nano,
            Service::Local,
            Service::Server,
            Service::Scribe,
        ]
        .into_iter()
        .find(|s| s.id() == id)
    }

    /// Its name, as the reader and Settings show it (a product name).
    pub fn label(self) -> &'static str {
        match self {
            Service::Apple => "Apple Foundation Models",
            Service::Nano => "Gemini Nano",
            Service::Local => LOCAL_LABEL,
            Service::Server => t!("ask-server-service-name"),
            Service::Scribe => "Proton Scribe",
        }
    }

    /// Whether this service summarizes mail of `kind` written in `written`
    /// (the mail's language, where `text::language` tells it) into
    /// `language` (a base language). Apple's model and Qwen3 follow
    /// Picacho's instructions, so do it all. ML Kit's summarizer (Nano)
    /// takes none: it writes one to three bullets in its own style about
    /// text in the language it writes. So not the daily digest (ranking the
    /// day and leaving out what needs nothing are Picacho's instructions),
    /// nor mail in another language than the reader's, or whose language
    /// can't be told; the next service writes those.
    pub fn handles(self, kind: Kind, written: Option<&str>, language: &str) -> bool {
        match self {
            Service::Nano => {
                kind != Kind::Digest
                    && written.is_some_and(|w| translate::base(w) == language)
                    && system::NANO_LANGUAGES.contains(&language)
            }
            Service::Apple | Service::Local | Service::Server => true,
            Service::Scribe => false,
        }
    }

    /// Whether this service follows a prompt of Picacho's own, as the
    /// daily digest's steps need (a line from a summary, the overview).
    /// ML Kit's summarizer (Nano) takes no instructions; Qwen3 or a
    /// template does those.
    pub fn free_form(self) -> bool {
        match self {
            Service::Apple | Service::Local | Service::Server => true,
            Service::Nano | Service::Scribe => false,
        }
    }

    /// Who made the model and its license, where its license asks for
    /// credit (Settings shows it under the service).
    pub fn credit(self) -> Option<&'static str> {
        match self {
            Service::Local => Some(LOCAL_CREDIT),
            Service::Apple | Service::Nano | Service::Server | Service::Scribe => None,
        }
    }
}

/// Picacho's own model, as named: the size this device runs.
#[cfg(any(target_os = "android", target_os = "ios"))]
const LOCAL_LABEL: &str = "Qwen3 0.6B";
#[cfg(not(any(target_os = "android", target_os = "ios")))]
const LOCAL_LABEL: &str = "Qwen3 1.7B";
#[cfg(any(target_os = "android", target_os = "ios"))]
const LOCAL_CREDIT: &str = "Qwen3 0.6B (Alibaba, Apache 2.0)";
#[cfg(not(any(target_os = "android", target_os = "ios")))]
const LOCAL_CREDIT: &str = "Qwen3 1.7B (Alibaba, Apache 2.0)";

/// Whether summaries are offered: Local AI on, and Summaries on.
pub fn enabled(store: &Store) -> bool {
    local_ai::enabled(store) && store.preference(ENABLED_PREFERENCE).as_deref() == Some("true")
}

/// Whether Picacho's own model comes first.
pub fn local_first(store: &Store) -> bool {
    store.preference(LOCAL_FIRST_PREFERENCE).as_deref() == Some("true")
}

/// Whether the daily digest is written (summaries on, and the digest on).
pub fn digest_enabled(store: &Store) -> bool {
    enabled(store) && store.preference(DIGEST_PREFERENCE).as_deref() == Some("true")
}

/// When the daily digest is written, in local time: Settings' time, else
/// `DIGEST_TIME`.
pub fn digest_time(store: &Store) -> NaiveTime {
    store
        .preference(DIGEST_TIME_PREFERENCE)
        .and_then(|t| parse_time(&t))
        .unwrap_or(DIGEST_TIME)
}

/// Keeps `time` as when the daily digest is written (to the minute).
pub fn set_digest_time(store: &Store, time: NaiveTime) -> Result<()> {
    store.set_preference(DIGEST_TIME_PREFERENCE, &time.format("%H:%M").to_string())
}

/// "HH:MM" (24-hour) as a time; `None` for anything else.
fn parse_time(text: &str) -> Option<NaiveTime> {
    let text = text.trim();
    let (h, m) = text.split_once(':')?;
    if !(1..=2).contains(&h.len()) || m.len() != 2 {
        return None;
    }
    NaiveTime::from_hms_opt(h.parse().ok()?, m.parse().ok()?, 0)
}

/// The language summaries are written in: the reader's, the one
/// translations are into (Settings' choice, else the system's, else
/// English).
pub fn language(store: &Store) -> String {
    translate::target(store)
}

/// Whether `language` is a base language as `translate::base` gives it:
/// two or three ASCII letters.
fn well_formed(language: &str) -> bool {
    (2..=3).contains(&language.len()) && language.bytes().all(|b| b.is_ascii_lowercase())
}

/// Whether a summary of mail kept as `protection` may be cached on disk:
/// never for mail encrypted at rest (`Protection::Pinal`, or encrypted and
/// unreadable) or end to end (`end_to_end`: OpenPGP or S/MIME, decrypted
/// only here); those are summarized in memory only.
pub fn memory_only(protection: Protection, end_to_end: bool) -> bool {
    end_to_end || protection != Protection::None
}

/// The services this device has, in the order they are tried: the
/// person's model server where it's used for summaries, then the system's,
/// then Picacho's own model (or that before the system's when Settings
/// says so), where the build has it (the `qwen3` feature).
pub fn services(store: &Store) -> Vec<Service> {
    let mut out = Vec::with_capacity(3);
    if let Some(native) = system::service() {
        out.push(native);
    }
    if cfg!(feature = "qwen3") {
        if local_first(store) {
            out.insert(0, Service::Local);
        } else {
            out.push(Service::Local);
        }
    }
    if crate::manage::ask::server::summarizes(store) {
        out.insert(0, Service::Server);
    }
    out
}

/// Whether `service` may be given what's kept only in memory (encrypted
/// mail, its summaries): every service on this device; a model server
/// only where it's on this computer. Asks the system for the server's
/// addresses: off the window's thread.
pub fn keeps_private(store: &Store, service: Service) -> bool {
    match service {
        Service::Server => crate::manage::ask::server::on_this_computer(store).unwrap_or(false),
        Service::Scribe => false,
        Service::Apple | Service::Nano | Service::Local => true,
    }
}

/// What summarizing mail into `language` takes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Plan {
    /// `Service` summarizes it now.
    Ready(Service),
    /// Picacho's own model would, once downloaded (`local_ai::model`'s id).
    Download(&'static str),
    /// Nothing here writes that language.
    Unavailable,
}

/// Who would summarize mail into `language` (a BCP 47 tag; its base
/// language counts): the first service that can now, else Picacho's own
/// model to download. Asks the system, which may take a moment the first
/// time; run off the window's thread.
pub fn plan(store: &Store, language: &str) -> Plan {
    let language = translate::base(language);
    if !well_formed(&language) {
        return Plan::Unavailable;
    }
    let mut fallback = Plan::Unavailable;
    for service in services(store) {
        match service {
            Service::Apple | Service::Nano => {
                if system::supports(service, &language) {
                    return Plan::Ready(service);
                }
            }
            Service::Local => {
                if !local_supports(&language) {
                    continue;
                }
                if local_ai::SUMMARIES.is_installed(store) {
                    return Plan::Ready(service);
                }
                if fallback == Plan::Unavailable {
                    fallback = Plan::Download(local_ai::SUMMARIES.id);
                }
            }
            Service::Server => return Plan::Ready(service),
            Service::Scribe => {}
        }
    }
    fallback
}

/// The languages Picacho's own model is offered for, by base language.
/// Qwen3 was trained on 119, but the smallest sizes write few of them
/// readably and drift into English or Chinese in the rest; these are the
/// widely written ones it handles, and a reader of another gets the
/// system's model or none rather than a summary in the wrong language.
const LOCAL_LANGUAGES: &[&str] = &[
    "ar", "bg", "bn", "ca", "cs", "da", "de", "el", "en", "es", "et", "fa", "fi", "fr", "he", "hi",
    "hr", "hu", "id", "it", "ja", "ko", "lt", "lv", "ms", "nb", "nl", "nn", "no", "pl", "pt", "ro",
    "ru", "sk", "sl", "sr", "sv", "th", "tl", "tr", "uk", "ur", "vi", "zh",
];

/// Whether Picacho's own model writes `language`.
pub fn local_supports(language: &str) -> bool {
    LOCAL_LANGUAGES.contains(&translate::base(language).as_str())
}

/// Turns summaries off: the preference, the summaries kept (in memory and
/// on disk), and the model Picacho downloaded for them (over a gigabyte on
/// a computer), unless writing help still uses it
/// (`compose_assist::uses_model`). The system's models are the system's.
pub fn turn_off(store: &Store) -> Result<()> {
    store.set_preference(ENABLED_PREFERENCE, "false")?;
    cache::forget(store)?;
    if crate::manage::compose_assist::uses_model(store) {
        return Ok(());
    }
    local_ai::SUMMARIES.remove(store)
}

/// Keeps `on` as whether summaries are offered; turning them off also
/// deletes Picacho's own model (`turn_off`).
pub fn set_enabled(store: &Store, on: bool) -> Result<()> {
    if on {
        store.set_preference(ENABLED_PREFERENCE, "true")
    } else {
        turn_off(store)
    }
}

/// Keeps whether the daily digest is written; it needs summaries on.
pub fn set_digest(store: &Store, on: bool) -> Result<()> {
    ensure!(!on || enabled(store), t!("manage-summarize-turn-on-first"));
    store.set_preference(DIGEST_PREFERENCE, if on { "true" } else { "false" })
}

/// The services that summarize mail into `language` now (a BCP 47 tag;
/// its base language counts), in the order they are tried. Asks the
/// system, as `plan` does; run off the window's thread.
pub fn ready(store: &Store, language: &str) -> Vec<Service> {
    ready_within(store, language, SYSTEM_WAIT)
}

/// `ready`, waiting at most `wait` for the system to say (a background
/// pass's budget): its model counts as not ready where it doesn't say in
/// time.
pub fn ready_within(store: &Store, language: &str, wait: Duration) -> Vec<Service> {
    let language = translate::base(language);
    if !well_formed(&language) {
        return Vec::new();
    }
    services(store)
        .into_iter()
        .filter(|&service| match service {
            Service::Apple | Service::Nano => system::supports_within(service, &language, wait),
            Service::Local => local_supports(&language) && local_ai::SUMMARIES.is_installed(store),
            Service::Server => true,
            Service::Scribe => false,
        })
        .collect()
}

/// The services that follow a prompt of Picacho's own in `language` now
/// (`Service::free_form`), in the order they are tried, with the version
/// of the model each runs (for the cache): `ready`'s, less Gemini Nano.
/// Asks the system; run off the window's thread.
pub fn free_form(store: &Store, language: &str) -> Vec<(Service, String)> {
    free_form_within(store, language, SYSTEM_WAIT)
}

/// `free_form`, each ask of the system waiting at most `wait`.
pub fn free_form_within(store: &Store, language: &str, wait: Duration) -> Vec<(Service, String)> {
    ready_within(store, language, wait)
        .into_iter()
        .filter(|s| s.free_form())
        .map(|s| (s, model_version_within(store, s, wait)))
        .collect()
}

/// `service`'s answer to `instructions` about `input` (untrusted text,
/// fenced off by the service's path as mail is), at most `max_tokens`
/// long, in `language` (a base language): the daily digest's steps. Ends
/// with `Stopped` once `cancel` is raised. Display text is the caller's
/// to make of it. Blocks; run off the window's thread.
pub fn write_free(
    store: &Store,
    service: Service,
    instructions: &str,
    input: &str,
    max_tokens: usize,
    language: &str,
    cancel: &AtomicBool,
) -> Result<String> {
    ensure!(enabled(store), t!("manage-summarize-turn-on-first"));
    if cancel.load(Ordering::Relaxed) {
        return Err(Stopped.into());
    }
    match service {
        Service::Apple => system::summarize(
            service,
            Kind::Digest,
            &Request::Whole(input),
            instructions,
            language,
            cancel,
        ),
        Service::Nano | Service::Scribe => bail!(t!("manage-summarize-unavailable")),
        Service::Server => crate::manage::ask::server::chat(
            store,
            instructions,
            &prompt::fenced(input),
            max_tokens.min(SUMMARY_TOKENS),
            cancel,
        ),
        #[cfg(feature = "qwen3")]
        Service::Local => local_ai::summarize::generate(
            store,
            instructions,
            input,
            max_tokens.min(SUMMARY_TOKENS),
            cancel,
        ),
        #[cfg(not(feature = "qwen3"))]
        Service::Local => {
            let _ = max_tokens;
            bail!(t!("manage-summarize-unavailable"))
        }
    }
}

/// The services that summarize `prepared`, mail of `kind`, into `language`
/// (a base language) now, in the order they are tried: `ready`'s, less
/// those that can't do it (`Service::handles`). The mail's language is
/// told only where it matters (Gemini Nano is among them).
fn able(store: &Store, kind: Kind, prepared: &Prepared, language: &str) -> Vec<Service> {
    let mut services = ready(store, language);
    // `summarize` leaves out a server that can't take what's kept only in
    // memory; one that could still finds its summaries kept.
    if services.contains(&Service::Nano) {
        let written = text::language(prepared);
        services.retain(|s| s.handles(kind, written, language));
    }
    services
}

/// Whether `summary` reads as written in `language` (a base language), or
/// is too short to tell: a model that drifts into another language failed.
fn written_in(summary: &str, language: &str) -> bool {
    translate::detect::language(summary).is_none_or(|l| translate::base(l) == language)
}

/// The version of the model `service` runs, which a kept summary must
/// match: Qwen3's file (its digest), what the system says of its own
/// (Apple's model comes with the system's version; ML Kit names its base
/// model), or the model server's address and model.
pub fn model_version(store: &Store, service: Service) -> String {
    match service {
        Service::Local => format!(
            "{}:{}",
            local_ai::SUMMARIES.file,
            &local_ai::SUMMARIES.sha256()[..16]
        ),
        Service::Apple | Service::Nano => system::version(service),
        Service::Server => crate::manage::ask::server::version(store),
        Service::Scribe => "proton-scribe".into(),
    }
}

/// `model_version`, waiting at most `wait` for the system to say.
pub fn model_version_within(store: &Store, service: Service, wait: Duration) -> String {
    match service {
        Service::Local | Service::Server | Service::Scribe => model_version(store, service),
        Service::Apple | Service::Nano => system::version_within(service, wait),
    }
}

/// The error a summary ends with when the person stops it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stopped;

impl std::fmt::Display for Stopped {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(t!("manage-summarize-stopped"))
    }
}

impl std::error::Error for Stopped {}

/// Whether `error` is the person stopping a summary.
pub fn stopped(error: &anyhow::Error) -> bool {
    error.is::<Stopped>()
}

/// A summary, and who wrote it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Summary {
    /// Display text (`output::display_text`): plain, without links.
    pub text: String,
    pub service: Service,
    /// Whether it was kept from before rather than written now.
    pub kept: bool,
}

/// The summary kept of `subject`'s mail as `prepared`, by the first
/// service that could write one now in the reader's language, if any was
/// kept: never read from the disk for `memory_only` mail. Run off the
/// window's thread (it may ask the system what it has).
pub fn kept(
    store: &Store,
    subject: &cache::Subject,
    prepared: &Prepared,
    memory_only: bool,
) -> Option<Summary> {
    let language = language(store);
    let fingerprint = cache::fingerprint(prepared);
    able(store, subject.kind(), prepared, &language)
        .into_iter()
        .find_map(|service| {
            let key = cache::Key::new(subject, service, &model_version(store, service), &language);
            let (text, service) = cache::get(store, &key, &fingerprint, memory_only)?;
            Some(Summary {
                text,
                service,
                kept: true,
            })
        })
}

/// A summary kept, as `kept_for` finds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptSummary {
    /// Display text (`output::display_text`).
    pub text: String,
    pub service: Service,
    /// Which of the subjects asked for it summarizes.
    pub subject: usize,
    /// It is kept in memory only (encrypted mail's summary).
    pub memory_only: bool,
}

/// The first summary kept of `subjects` (in that order), each with the
/// fingerprint of its mail as the reader prepares it now
/// (`cache::fingerprint` of `text::message` or `text::thread`), by a
/// service ready now in the reader's language: the one the reader would
/// show, and none where the mail changed since it was summarized (a
/// message downloaded whole, another claiming its Message-ID). Never
/// writes one. Run off the window's thread (it may ask the system what it
/// has).
pub fn kept_for(store: &Store, subjects: &[(cache::Subject, [u8; 32])]) -> Option<KeptSummary> {
    if subjects.is_empty() || !enabled(store) {
        return None;
    }
    let language = language(store);
    let services: Vec<(Service, String)> = ready(store, &language)
        .into_iter()
        .map(|s| (s, model_version(store, s)))
        .collect();
    kept_among(store, subjects, &services, &language)
}

/// `kept_for`, by `services` (each with its model's version) in
/// `language`.
pub fn kept_among(
    store: &Store,
    subjects: &[(cache::Subject, [u8; 32])],
    services: &[(Service, String)],
    language: &str,
) -> Option<KeptSummary> {
    subjects
        .iter()
        .enumerate()
        .find_map(|(i, (subject, fingerprint))| {
            services.iter().find_map(|(service, version)| {
                let key = cache::Key::new(subject, *service, version, language);
                let (text, service, memory_only) = cache::find(store, &key, fingerprint)?;
                (!text.trim().is_empty()).then_some(KeptSummary {
                    text,
                    service,
                    subject: i,
                    memory_only,
                })
            })
        })
}

/// Whether a summary of `subject` may be kept, by a service ready now in
/// the reader's language: the keys alone are looked at, before any mail is
/// read (`kept` then reads it, and checks what was summarized). Run off
/// the window's thread (it may ask the system what it has).
pub fn may_be_kept(store: &Store, subject: &cache::Subject) -> bool {
    let language = language(store);
    ready(store, &language).into_iter().any(|service| {
        let key = cache::Key::new(subject, service, &model_version(store, service), &language);
        cache::contains(store, &key)
    })
}

/// A summary of `subject`'s mail, as `prepared` (`text::message`,
/// `text::thread`), in the reader's language: the one kept, else written
/// by the first service that can, else by the next where one fails. Kept
/// on disk, or in memory only where `memory_only` (encrypted mail). Ends
/// with `Stopped` once `cancel` is raised. Blocks for seconds to minutes;
/// run off the window's thread.
pub fn summarize(
    store: &Store,
    subject: &cache::Subject,
    prepared: &Prepared,
    memory_only: bool,
    cancel: &AtomicBool,
) -> Result<Summary> {
    ensure!(enabled(store), t!("manage-summarize-turn-on-first"));
    let language = language(store);
    let services = able(store, subject.kind(), prepared, &language);
    if services.is_empty() {
        // Nothing here writes it now (the system's model may write the
        // language but not this mail): Qwen3 would, once downloaded.
        if cfg!(feature = "qwen3")
            && local_supports(&language)
            && !local_ai::SUMMARIES.is_installed(store)
        {
            bail!(t!("manage-summarize-download-first"));
        }
        bail!(t!("manage-summarize-unavailable"));
    }
    // Only a server elsewhere could, and this mail stays here.
    if memory_only && services.iter().all(|&s| !keeps_private(store, s)) {
        bail!(t!("ask-server-private"));
    }
    let fingerprint = cache::fingerprint(prepared);
    let mut failed = None;
    for service in services {
        let key = cache::Key::new(subject, service, &model_version(store, service), &language);
        if let Some((text, service)) = cache::get(store, &key, &fingerprint, memory_only) {
            return Ok(Summary {
                text,
                service,
                kept: true,
            });
        }
        if memory_only && !keeps_private(store, service) {
            continue;
        }
        match write(
            store,
            subject,
            service,
            prepared,
            &language,
            memory_only,
            cancel,
        ) {
            Ok(text) => {
                if let Err(e) = cache::put(
                    store,
                    subject,
                    &key,
                    &fingerprint,
                    service,
                    &text,
                    memory_only,
                ) {
                    eprintln!("Picacho: couldn't keep a summary: {e:#}");
                }
                return Ok(Summary {
                    text,
                    service,
                    kept: false,
                });
            }
            Err(e) if stopped(&e) => return Err(e),
            Err(e) => failed = Some(e),
        }
    }
    Err(failed.unwrap_or_else(|| anyhow::anyhow!(t!("manage-summarize-unavailable"))))
}

/// `subject`'s mail, as `prepared`, summarized by `service` into
/// `language` (a base language), resumably (`resumable`).
fn write(
    store: &Store,
    subject: &cache::Subject,
    service: Service,
    prepared: &Prepared,
    language: &str,
    memory_only: bool,
    cancel: &AtomicBool,
) -> Result<String> {
    let version = model_version(store, service);
    let resume = Resume {
        store,
        subject,
        service,
        version: &version,
        language,
        memory_only,
    };
    resumable(&resume, prepared, cancel, |request| {
        ask(store, service, subject.kind(), &request, language, cancel)
    })
}

/// Where the chunks' summaries of a thread being summarized are kept
/// (`cache::Key::part`), so a summary stopped part way goes on from the
/// next chunk.
struct Resume<'a> {
    store: &'a Store,
    subject: &'a cache::Subject,
    service: Service,
    version: &'a str,
    language: &'a str,
    memory_only: bool,
}

/// `prepared` summarized by `model` (`text::summarize`), each answer made
/// display text, with each chunk's summary kept as it is written and
/// taken from the cache where it was kept before: a thread stopped part
/// way (`Stopped`, by the person or the system's time running out) goes
/// on from where it stopped. The chunks' summaries are forgotten once the
/// thread's is written, or fails other than by stopping. Empty answers
/// are a failure.
fn resumable(
    resume: &Resume,
    prepared: &Prepared,
    cancel: &AtomicBool,
    mut model: impl FnMut(Request) -> Result<String>,
) -> Result<String> {
    let mut parts = Vec::new();
    let summary = text::summarize(prepared, |request| {
        if cancel.load(Ordering::Relaxed) {
            return Err(Stopped.into());
        }
        let Request::Chunk { text, part, of } = request else {
            return Ok(output::display_text(&model(request)?));
        };
        let key = cache::Key::part(
            resume.subject,
            resume.service,
            resume.version,
            resume.language,
            part,
            of,
        );
        let fingerprint = cache::part_fingerprint(text);
        parts.push(key);
        if let Some((kept, _)) = cache::get(resume.store, &key, &fingerprint, resume.memory_only) {
            return Ok(kept);
        }
        let summary = output::display_text(&model(request)?);
        if !summary.trim().is_empty()
            && let Err(e) = cache::put(
                resume.store,
                resume.subject,
                &key,
                &fingerprint,
                resume.service,
                &summary,
                resume.memory_only,
            )
        {
            eprintln!("Picacho: couldn't keep part of a summary: {e:#}");
        }
        Ok(summary)
    });
    if summary.as_ref().map_or_else(|e| !stopped(e), |_| true)
        && let Err(e) = cache::remove(resume.store, &parts, resume.memory_only)
    {
        eprintln!("Picacho: couldn't forget the parts of a summary: {e:#}");
    }
    let summary = summary?;
    ensure!(
        !summary.trim().is_empty(),
        t!("manage-summarize-empty", service = resume.service.label())
    );
    Ok(summary)
}

/// `service`'s answer to one request.
fn ask(
    store: &Store,
    service: Service,
    kind: Kind,
    request: &Request,
    language: &str,
    cancel: &AtomicBool,
) -> Result<String> {
    let instructions = prompt::instructions(kind, request, language);
    match service {
        Service::Apple => {
            system::summarize(service, kind, request, &instructions, language, cancel)
        }
        Service::Scribe => bail!(t!("manage-summarize-unavailable")),
        // ML Kit's summarizer is told the language but no more; where it
        // answers in another, Qwen3 writes the summary instead.
        Service::Nano => {
            let summary =
                system::summarize(service, kind, request, &instructions, language, cancel)?;
            ensure!(
                written_in(&summary, language),
                t!(
                    "manage-summarize-system-language",
                    service = service.label()
                )
            );
            Ok(summary)
        }
        Service::Server => crate::manage::ask::server::chat(
            store,
            &instructions,
            &prompt::fenced(prompt::input(request)),
            SUMMARY_TOKENS,
            cancel,
        ),
        #[cfg(feature = "qwen3")]
        Service::Local => local_ai::summarize::generate(
            store,
            &instructions,
            prompt::input(request),
            SUMMARY_TOKENS,
            cancel,
        ),
        #[cfg(not(feature = "qwen3"))]
        Service::Local => {
            let _ = store;
            bail!(t!("manage-summarize-unavailable"))
        }
    }
}

#[cfg(test)]
#[path = "summarize_tests.rs"]
mod tests;
