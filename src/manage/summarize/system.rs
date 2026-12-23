//! The system's own model, on the device: Apple's Foundation Models (macOS
//! and iOS 26 and later, with Apple Intelligence on) and Gemini Nano through
//! ML Kit's GenAI summarization (Android phones with AICore, where the
//! build has it).
//!
//! Apple: the Swift side is `packaging/apple/summarize.swift`, linked into
//! the iOS app and, on macOS, built by scripts/bundle.sh into
//! `Contents/Frameworks/libpicacho_summarize.dylib`, loaded here when first
//! used (a Mac without it, or older than macOS 26, has none).
//! Android: `Summarize.java` (src/android.rs), whose F-Droid build says it
//! has none.
//!
//! Requests and answers are JSON, as for translation:
//!   {"op": "status", "language": "de"}
//!       → "ready", "downloadable", "preparing" or "unsupported"
//!   {"op": "version"}
//!       → the model's version, for the cache (Apple's: the system's
//!         version, which its model comes with; ML Kit's: its base model's
//!         name)
//!   {"op": "summarize", "language": "de", "kind": "thread",
//!    "instructions": "…", "text": "…", "input": "conversation",
//!    "bullets": 3, "max_tokens": 256}
//!       → {"summary": "…"} or {"error": "too-long" | "refused" |
//!         "language" | "unavailable" | "busy" | "failed"}
//! Writing help (`manage::compose_assist`) asks the same bridge:
//!   {"op": "status", "language": "de", "feature": "rewrite" | "proofread"}
//!       → as above, for ML Kit's rewriting or proofreading feature (Apple's
//!         model is asked without a feature: it does both)
//!   {"op": "write", "language": "de", "instructions": "…", "text": "…",
//!    "max_tokens": 1024}
//!       → Apple: {"summary": "…"} or {"error": …}, as "summarize"
//!   {"op": "rewrite", "language": "de", "text": "…", "style": "elaborate" |
//!    "professional" | "friendly" | "shorten"}
//!   {"op": "proofread", "language": "de", "text": "…"}
//!   {"op": "prompt", "instructions": "…", "text": "…", "max_tokens": 192,
//!    "temperature": 0.8, "seed": 1}
//!       → ML Kit: {"text": "…"} or {"error": …}
//! ML Kit's rewriter and proofreader take no instructions either, and read
//! at most `NANO_WRITING_TOKENS` of text; its Prompt API (feature "prompt")
//! is Gemini Nano itself, which follows Picacho's instructions.
//! "ready": the model writes the language now. "downloadable" (ML Kit):
//! the summarization feature is fetched by the system on first use (by
//! "summarize"). "preparing" (Apple): the system is still downloading its
//! model, or Apple Intelligence is off; asked again later.
//!
//! Apple's model reads `instructions` as its session's, and `text` (the
//! mail, fenced) as the prompt. ML Kit's summarizer has instructions of
//! its own and takes none: it reads `text` unfenced, as an article (a
//! message, or summaries to combine) or a conversation (a thread), and
//! writes `bullets` (one to three) in `language`, one of `NANO_LANGUAGES`,
//! which must be the mail's too. What it can't do (`super::Service::handles`)
//! goes to the next service.
use super::Service;
use super::prompt;
use super::prompt::Kind;
use super::text::Request;
use anyhow::Result;
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "android"))]
use std::collections::HashMap;
use std::sync::atomic::AtomicBool;
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "android"))]
use std::sync::atomic::Ordering;
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "android"))]
use std::sync::{LazyLock, Mutex, mpsc};
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "android"))]
use std::time::Duration;
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "android"))]
use web_time::Instant;

/// What the system said about each language, and when. Asked again once
/// `FRESH` has passed: the model can arrive, or Apple Intelligence be
/// turned on, while Picacho runs.
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "android"))]
static STATUS: LazyLock<Mutex<HashMap<String, (String, Instant)>>> = LazyLock::new(Mutex::default);

/// How long the system's answer about a language, or its model's version,
/// is kept.
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "android"))]
const FRESH: Duration = Duration::from_secs(120);
/// Languages remembered at most (each a few bytes; only well-formed base
/// languages are asked about).
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "android"))]
const REMEMBERED: usize = 64;
/// How long the system may take to say what it has.
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "android"))]
const STATUS_WAIT: Duration = Duration::from_secs(10);
/// How long a summary may take: the first loads the model, and ML Kit may
/// fetch its summarization feature first.
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "android"))]
const SUMMARY_WAIT: Duration = Duration::from_secs(180);
/// The longest answer read, in bytes (a summary is a few hundred).
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "android"))]
const ANSWER_BYTES: usize = 64 * 1024;
/// A model's version kept at most, in characters.
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "android"))]
const VERSION_CHARS: usize = 128;
/// The longest request sent, in bytes; the Swift side reads no more
/// (summarize.swift's `longestRequest`). The largest Picacho makes, a chunk
/// of `MAIL_TOKENS` at most six bytes a token once escaped, with the
/// instructions, is about 32 KiB.
#[cfg_attr(
    not(any(target_os = "macos", target_os = "ios", target_os = "android")),
    allow(dead_code)
)]
const REQUEST_BYTES: usize = 256 * 1024;

/// The languages ML Kit's GenAI summarization reads and writes, by base
/// language (Summarize.java's `language`); others aren't asked about.
pub const NANO_LANGUAGES: &[&str] = &["en", "ja", "ko"];

/// The languages ML Kit's GenAI rewriting and proofreading read and write,
/// by base language (Summarize.java's `writingLanguage`).
pub const NANO_WRITING_LANGUAGES: &[&str] = &["en", "ja", "ko", "de", "fr", "it", "es"];

/// The most text ML Kit's rewriter and proofreader take, in tokens (their
/// documented limit is 256; `text::estimate_tokens` estimates from above).
pub const NANO_WRITING_TOKENS: usize = 256;

/// The longest answer to a writing request, in tokens (Apple's; the Swift
/// side caps it the same, summarize.swift's `longestWriting`).
pub const WRITING_TOKENS: usize = 1536;

/// What ML Kit is asked to do with the person's text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Writing {
    /// Rewriting, in one of ML Kit's styles ("elaborate", "professional",
    /// "friendly", "shorten").
    Rewrite(&'static str),
    /// Proofreading.
    Proofread,
    /// A prompt of Picacho's own (ML Kit's Prompt API).
    Prompt,
}

impl Writing {
    /// The feature the system is asked about.
    fn feature(self) -> &'static str {
        match self {
            Writing::Rewrite(_) => "rewrite",
            Writing::Proofread => "proofread",
            Writing::Prompt => "prompt",
        }
    }
}

/// The system's model, where this device has one. Asked again once `FRESH`
/// has passed (on Android each ask goes through Google Play services).
pub fn service() -> Option<Service> {
    #[cfg(any(target_os = "macos", target_os = "ios", target_os = "android"))]
    {
        static SEEN: Mutex<Option<(Option<Service>, Instant)>> = Mutex::new(None);
        if let Some((service, at)) = *SEEN.lock().unwrap_or_else(|e| e.into_inner())
            && at.elapsed() < FRESH
        {
            return service;
        }
        #[cfg(any(target_os = "macos", target_os = "ios"))]
        let service = apple::available().then_some(Service::Apple);
        #[cfg(target_os = "android")]
        let service = crate::android::summarize_available().then_some(Service::Nano);
        *SEEN.lock().unwrap_or_else(|e| e.into_inner()) = Some((service, Instant::now()));
        service
    }
    #[cfg(not(any(target_os = "macos", target_os = "ios", target_os = "android")))]
    None
}

/// The system's status for summaries in `language`, from `STATUS` while
/// fresh, waiting at most `wait` (`STATUS_WAIT` at most) for it. A system
/// that doesn't answer in `STATUS_WAIT` counts as "unsupported" until asked
/// again; one cut short by a shorter `wait` (a background pass's budget)
/// counts so for this ask only.
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "android"))]
fn status(language: &str, wait: Duration) -> String {
    status_of(None, language, wait)
}

/// `status`, for one of ML Kit's features (`Writing::feature`) where one is
/// named; remembered apart from the summarizer's.
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "android"))]
fn status_of(feature: Option<&str>, language: &str, wait: Duration) -> String {
    let wait = wait.min(STATUS_WAIT);
    let key = match feature {
        Some(feature) => format!("{feature}:{language}"),
        None => language.to_owned(),
    };
    let lock = || STATUS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((known, at)) = lock().get(&key)
        && at.elapsed() < FRESH
    {
        return known.clone();
    }
    let request = match feature {
        Some(feature) => {
            serde_json::json!({ "op": "status", "language": language, "feature": feature })
        }
        None => serde_json::json!({ "op": "status", "language": language }),
    }
    .to_string();
    let answer = ask(&request, wait, None)
        .filter(|a| matches!(a.as_str(), "ready" | "downloadable" | "preparing"));
    let Some(answer) = answer.or_else(|| (wait >= STATUS_WAIT).then(|| "unsupported".into()))
    else {
        return "unsupported".into();
    };
    let mut known = lock();
    if known.len() >= REMEMBERED {
        known.retain(|_, (_, at)| at.elapsed() < FRESH);
        if known.len() >= REMEMBERED {
            known.clear();
        }
    }
    known.insert(key, (answer.clone(), Instant::now()));
    answer
}

/// Whether the system's model summarizes into `language` (a base language)
/// now. Apple's counts once it is ready; ML Kit's also where the system
/// would fetch the summarization feature first (as ML Kit's translation
/// fetches a language).
pub fn supports(service: Service, language: &str) -> bool {
    supports_within(service, language, super::SYSTEM_WAIT)
}

/// `supports`, waiting at most `wait` for the system to say (a background
/// pass's budget): one that doesn't say in time doesn't, this time.
pub fn supports_within(service: Service, language: &str, wait: std::time::Duration) -> bool {
    match service {
        #[cfg(any(target_os = "macos", target_os = "ios"))]
        Service::Apple => status(language, wait) == "ready",
        #[cfg(target_os = "android")]
        Service::Nano => {
            NANO_LANGUAGES.contains(&language)
                && matches!(status(language, wait).as_str(), "ready" | "downloadable")
        }
        _ => {
            let _ = (language, wait);
            false
        }
    }
}

/// Whether the system's model helps write in `language` (a base language)
/// now, doing `writing` (ML Kit's feature; Apple's model does it all),
/// waiting at most `wait` for the system to say.
pub fn supports_writing_within(
    service: Service,
    writing: Writing,
    language: &str,
    wait: std::time::Duration,
) -> bool {
    match service {
        #[cfg(any(target_os = "macos", target_os = "ios"))]
        Service::Apple => {
            let _ = writing;
            status(language, wait) == "ready"
        }
        #[cfg(target_os = "android")]
        Service::Nano => {
            NANO_WRITING_LANGUAGES.contains(&language)
                && matches!(
                    status_of(Some(writing.feature()), language, wait).as_str(),
                    "ready" | "downloadable"
                )
        }
        _ => {
            let _ = (writing.feature(), language, wait);
            false
        }
    }
}

/// The version of the model the system runs, as it says (one line, at most
/// `VERSION_CHARS`), kept for `FRESH`; "unknown" where it doesn't say.
pub fn version(service: Service) -> String {
    version_within(service, super::SYSTEM_WAIT)
}

/// `version`, waiting at most `wait`; "unknown" where it doesn't say in
/// time (kept only when it had `STATUS_WAIT`).
pub fn version_within(service: Service, wait: std::time::Duration) -> String {
    #[cfg(any(target_os = "macos", target_os = "ios", target_os = "android"))]
    {
        let _ = service;
        let wait = wait.min(STATUS_WAIT);
        static KNOWN: Mutex<Option<(String, Instant)>> = Mutex::new(None);
        let lock = || KNOWN.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((version, at)) = lock().as_ref()
            && at.elapsed() < FRESH
        {
            return version.clone();
        }
        let request = serde_json::json!({ "op": "version" }).to_string();
        let Some(answer) =
            ask(&request, wait, None).or_else(|| (wait >= STATUS_WAIT).then(String::new))
        else {
            return "unknown".to_owned();
        };
        let version: String = answer
            .chars()
            .filter(|c| !c.is_control())
            .take(VERSION_CHARS)
            .collect();
        let version = if version.trim().is_empty() {
            "unknown".to_owned()
        } else {
            version.trim().to_owned()
        };
        *lock() = Some((version.clone(), Instant::now()));
        version
    }
    #[cfg(not(any(target_os = "macos", target_os = "ios", target_os = "android")))]
    {
        let _ = (service, wait);
        "unknown".to_owned()
    }
}

/// What the system answers a "summarize" request with.
#[derive(serde::Deserialize, Debug, PartialEq, Eq)]
#[cfg_attr(
    not(any(target_os = "macos", target_os = "ios", target_os = "android")),
    allow(dead_code)
)]
struct Answer {
    #[serde(default)]
    summary: Option<String>,
    /// ML Kit's rewriter's and proofreader's answer.
    #[serde(default)]
    text: Option<String>,
    #[serde(default)]
    error: Option<String>,
}

/// The system's summary for `request`, about mail of `kind`, in
/// `language`, with `instructions` (Apple's model reads them; ML Kit's has
/// its own). Waits until it answers, `SUMMARY_WAIT` passes or `cancel` is
/// raised (then `super::Stopped`). Run off the window's thread.
pub fn summarize(
    service: Service,
    kind: Kind,
    request: &Request,
    instructions: &str,
    language: &str,
    cancel: &AtomicBool,
) -> Result<String> {
    #[cfg(any(target_os = "macos", target_os = "ios", target_os = "android"))]
    {
        use anyhow::bail;
        let json = request_json(service, kind, request, instructions, language);
        let label = service.label();
        if json.len() > REQUEST_BYTES {
            bail!(t!("manage-summarize-too-long", service = label));
        }
        let Some(answer) = ask(&json, SUMMARY_WAIT, Some(cancel)) else {
            if cancel.load(Ordering::Relaxed) {
                return Err(super::Stopped.into());
            }
            bail!(t!("manage-summarize-system-failed", service = label));
        };
        let answer: Answer = serde_json::from_str(&answer)
            .map_err(|_| anyhow::anyhow!(t!("manage-summarize-system-failed", service = label)))?;
        match (answer.summary, answer.error.as_deref()) {
            (Some(summary), None) => Ok(summary),
            (_, Some("too-long")) => bail!(t!("manage-summarize-too-long", service = label)),
            (_, Some("refused")) => bail!(t!("manage-summarize-system-refused", service = label)),
            (_, Some("language")) => {
                bail!(t!("manage-summarize-system-language", service = label))
            }
            (_, Some("unavailable")) => {
                bail!(t!("manage-summarize-system-unavailable", service = label))
            }
            (_, Some("busy")) => bail!(t!("manage-summarize-system-busy", service = label)),
            _ => bail!(t!("manage-summarize-system-failed", service = label)),
        }
    }
    #[cfg(not(any(target_os = "macos", target_os = "ios", target_os = "android")))]
    {
        let _ = (kind, request, instructions, language, cancel);
        anyhow::bail!(t!(
            "manage-summarize-system-failed",
            service = service.label()
        ))
    }
}

/// Apple's model's answer to `instructions` about `text` (the person's
/// draft and any mail, fenced by `compose_assist::prompt`), at most
/// `max_tokens` (`WRITING_TOKENS` at most), in `language`: writing help.
/// Waits as `summarize` does. Run off the window's thread.
pub fn write(
    service: Service,
    instructions: &str,
    text: &str,
    language: &str,
    max_tokens: usize,
    cancel: &AtomicBool,
) -> Result<String> {
    let json = serde_json::json!({
        "op": "write",
        "language": language,
        "instructions": instructions,
        "text": text,
        "max_tokens": max_tokens.min(WRITING_TOKENS),
    })
    .to_string();
    writing_answer(service, &json, cancel)
}

/// ML Kit's answer to `writing` the person's `text` in `language`: the
/// text rewritten in a style, or proofread. Waits as `summarize` does. Run
/// off the window's thread.
pub fn nano_write(
    writing: Writing,
    text: &str,
    language: &str,
    cancel: &AtomicBool,
) -> Result<String> {
    let json = match writing {
        Writing::Rewrite(style) => serde_json::json!({
            "op": "rewrite",
            "language": language,
            "text": text,
            "style": style,
        }),
        Writing::Proofread => serde_json::json!({
            "op": "proofread",
            "language": language,
            "text": text,
        }),
        Writing::Prompt => anyhow::bail!(t!(
            "manage-compose-assist-system-failed",
            service = Service::Nano.label()
        )),
    }
    .to_string();
    writing_answer(Service::Nano, &json, cancel)
}

/// The longest answer asked of ML Kit's Prompt API, in tokens (the Java
/// side's `LONGEST_ANSWER`).
pub const NANO_PROMPT_ANSWER: usize = 512;

/// Gemini Nano's answer, through ML Kit's Prompt API, to `instructions`
/// about `text` (fenced by `compose_assist::prompt`), at most `max_tokens`
/// (`NANO_PROMPT_ANSWER` at most), sampled at `temperature` from `seed`.
/// Waits as `summarize` does. Run off the window's thread.
pub fn nano_prompt(
    instructions: &str,
    text: &str,
    max_tokens: usize,
    temperature: f32,
    seed: u32,
    cancel: &AtomicBool,
) -> Result<String> {
    let json = serde_json::json!({
        "op": "prompt",
        "instructions": instructions,
        "text": text,
        "max_tokens": max_tokens.min(NANO_PROMPT_ANSWER),
        "temperature": temperature,
        "seed": seed,
    })
    .to_string();
    writing_answer(Service::Nano, &json, cancel)
}

/// The system's answer to a writing request (`json`): its text, or why
/// there is none.
fn writing_answer(service: Service, json: &str, cancel: &AtomicBool) -> Result<String> {
    #[cfg(any(target_os = "macos", target_os = "ios", target_os = "android"))]
    {
        use anyhow::bail;
        let label = service.label();
        if json.len() > REQUEST_BYTES {
            bail!(t!("manage-compose-assist-system-too-long", service = label));
        }
        let Some(answer) = ask(json, SUMMARY_WAIT, Some(cancel)) else {
            if cancel.load(Ordering::Relaxed) {
                return Err(super::Stopped.into());
            }
            bail!(t!("manage-compose-assist-system-failed", service = label));
        };
        let answer: Answer = serde_json::from_str(&answer).map_err(|_| {
            anyhow::anyhow!(t!("manage-compose-assist-system-failed", service = label))
        })?;
        match (answer.text.or(answer.summary), answer.error.as_deref()) {
            (Some(text), None) => Ok(text),
            (_, Some("too-long")) => {
                bail!(t!("manage-compose-assist-system-too-long", service = label))
            }
            (_, Some("refused")) => {
                bail!(t!("manage-compose-assist-system-refused", service = label))
            }
            (_, Some("language")) => {
                bail!(t!("manage-summarize-system-language", service = label))
            }
            (_, Some("unavailable")) => {
                bail!(t!("manage-summarize-system-unavailable", service = label))
            }
            (_, Some("busy")) => bail!(t!("manage-summarize-system-busy", service = label)),
            _ => bail!(t!("manage-compose-assist-system-failed", service = label)),
        }
    }
    #[cfg(not(any(target_os = "macos", target_os = "ios", target_os = "android")))]
    {
        let _ = (json, cancel);
        anyhow::bail!(t!(
            "manage-compose-assist-system-failed",
            service = service.label()
        ))
    }
}

/// The "summarize" request for `request`, as JSON. Apple's model is told
/// where the mail is (fenced, after `instructions`); ML Kit's reads it as
/// it is (it has no instructions to keep it apart from), as an article or
/// a conversation, in one to three bullets.
#[cfg_attr(
    not(any(target_os = "macos", target_os = "ios", target_os = "android")),
    allow(dead_code)
)]
fn request_json(
    service: Service,
    kind: Kind,
    request: &Request,
    instructions: &str,
    language: &str,
) -> String {
    let input = prompt::input(request);
    let text = match service {
        Service::Nano => prompt::unfence(input),
        _ => prompt::fenced(input),
    };
    let (input_type, bullets) = match (kind, request) {
        (_, Request::Combine(_)) => ("article", kind.bullets().min(3)),
        (Kind::Thread, _) => ("conversation", 3),
        (Kind::Message, Request::Whole(_)) => ("article", 1),
        _ => ("article", 3),
    };
    serde_json::json!({
        "op": "summarize",
        "language": language,
        "kind": kind.id(),
        "instructions": instructions,
        "text": text,
        "input": input_type,
        "bullets": bullets,
        "max_tokens": super::SUMMARY_TOKENS,
    })
    .to_string()
}

/// The answer that arrives on `answers`, waiting at most `wait`, and no
/// longer once `cancel` is raised; `None` where none came (in time).
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "android"))]
fn wait(
    answers: mpsc::Receiver<Option<String>>,
    wait: Duration,
    cancel: Option<&AtomicBool>,
) -> Option<String> {
    let deadline = Instant::now() + wait;
    loop {
        if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
            return None;
        }
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return None;
        }
        match answers.recv_timeout(left.min(Duration::from_millis(100))) {
            Ok(answer) => {
                return answer.filter(|a| a.len() <= ANSWER_BYTES);
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => return None,
        }
    }
}

/// The system's answer to `request` (JSON), or `None` where it failed,
/// took longer than `limit` or `cancel` was raised. The answer still
/// arriving after that is dropped.
#[cfg(any(target_os = "macos", target_os = "ios"))]
fn ask(request: &str, limit: Duration, cancel: Option<&AtomicBool>) -> Option<String> {
    wait(apple::send(request)?, limit, cancel)
}
/// Calls into Summarize.java at most at once. A call Rust stopped waiting
/// for (the person stopped it) still runs to its end there, minutes at
/// most; past this, requests fail (and the next service is tried) rather
/// than pile up threads.
#[cfg(target_os = "android")]
const JAVA_CALLS: usize = 4;

/// The same, from ML Kit, asked on a thread of its own: its call blocks
/// until ML Kit answers (Summarize.java bounds each wait). At most
/// `JAVA_CALLS` at once.
#[cfg(target_os = "android")]
fn ask(request: &str, limit: Duration, cancel: Option<&AtomicBool>) -> Option<String> {
    use std::sync::atomic::AtomicUsize;
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    /// Gives the call's place back when its thread ends (or isn't started).
    struct Call;
    impl Drop for Call {
        fn drop(&mut self) {
            CALLS.fetch_sub(1, Ordering::AcqRel);
        }
    }
    CALLS
        .try_update(Ordering::AcqRel, Ordering::Acquire, |n| {
            (n < JAVA_CALLS).then_some(n + 1)
        })
        .ok()?;
    let call = Call;
    let (sender, answers) = mpsc::channel();
    let request = request.to_owned();
    crate::sys::thread::Builder::new()
        .name("summarize-java".into())
        .spawn(move || {
            let _call = call;
            let _ = sender.send(crate::android::summarize_request(&request));
        })
        .ok()?;
    wait(answers, limit, cancel)
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
mod apple {
    use std::ffi::c_void;
    use std::sync::mpsc;

    /// Called once by Swift with the answer (UTF-8), or null where there is none.
    pub type Done = extern "C" fn(context: *mut c_void, answer: *const u8, len: usize);

    #[cfg(target_os = "ios")]
    unsafe extern "C" {
        fn picacho_summarize_available() -> bool;
        fn picacho_summarize_request(json: *const u8, len: usize, done: Done, context: *mut c_void);
    }

    /// The Swift library's two functions.
    struct Library {
        available: unsafe extern "C" fn() -> bool,
        request: unsafe extern "C" fn(*const u8, usize, Done, *mut c_void),
    }

    #[cfg(target_os = "ios")]
    fn library() -> Option<&'static Library> {
        static LIBRARY: Library = Library {
            available: picacho_summarize_available,
            request: picacho_summarize_request,
        };
        Some(&LIBRARY)
    }

    /// `Contents/Frameworks/libpicacho_summarize.dylib`, loaded once.
    #[cfg(target_os = "macos")]
    fn library() -> Option<&'static Library> {
        static LOADED: std::sync::OnceLock<Option<(libloading::Library, Library)>> =
            std::sync::OnceLock::new();
        LOADED
            .get_or_init(|| {
                let exe = std::env::current_exe().ok()?;
                let path = exe
                    .parent()?
                    .parent()?
                    .join("Frameworks/libpicacho_summarize.dylib");
                if !path.is_file() {
                    return None;
                }
                // SAFETY: Picacho's own signed library; its exports have
                // the signatures declared here (summarize.swift).
                unsafe {
                    let lib = libloading::Library::new(&path).ok()?;
                    let available = *lib
                        .get::<unsafe extern "C" fn() -> bool>(b"picacho_summarize_available\0")
                        .ok()?;
                    let request = *lib
                        .get::<unsafe extern "C" fn(*const u8, usize, Done, *mut c_void)>(
                            b"picacho_summarize_request\0",
                        )
                        .ok()?;
                    Some((lib, Library { available, request }))
                }
            })
            .as_ref()
            .map(|(_, l)| l)
    }

    pub fn available() -> bool {
        // SAFETY: takes nothing, returns a Bool (summarize.swift).
        library().is_some_and(|l| unsafe { (l.available)() })
    }

    extern "C" fn answered(context: *mut c_void, answer: *const u8, len: usize) {
        // SAFETY: `context` is the sender boxed in `send`, given back once.
        let sender = unsafe { Box::from_raw(context as *mut mpsc::Sender<Option<String>>) };
        let answer = (!answer.is_null()).then(|| {
            // SAFETY: Swift passes `len` readable bytes for the call.
            let bytes = unsafe { std::slice::from_raw_parts(answer, len) };
            String::from_utf8_lossy(bytes).into_owned()
        });
        // Nobody listens once the wait gave up; the answer is dropped.
        let _ = sender.send(answer);
    }

    /// Sends `request` to Swift; its answer arrives on what's returned.
    pub fn send(request: &str) -> Option<mpsc::Receiver<Option<String>>> {
        let library = library()?;
        let (sender, answers) = mpsc::channel();
        let context = Box::into_raw(Box::new(sender)) as *mut c_void;
        // SAFETY: the request's bytes are read before the call returns;
        // `answered` is called once, from any thread, with `context`.
        unsafe { (library.request)(request.as_ptr(), request.len(), answered, context) };
        Some(answers)
    }
}

#[cfg(test)]
#[path = "system_tests.rs"]
mod tests;
