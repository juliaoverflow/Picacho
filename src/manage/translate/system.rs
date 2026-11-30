//! The system's own translation, on the device: Apple's Translation
//! framework (macOS and iOS 26 and later) and Google's ML Kit (Android,
//! where Google Play services are installed and the build has it).
//!
//! Apple: the Swift side is `packaging/apple/translation.swift`, linked
//! into the iOS app and, on macOS, built by scripts/bundle.sh into
//! `Contents/Frameworks/libpicacho_translation.dylib`, loaded here when
//! first used (a Mac without it, or older than macOS 26, has none).
//! Android: `Translation.java` (src/android.rs), whose F-Droid build says
//! it has none.
use super::Service;
use anyhow::Result;
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "android"))]
use anyhow::{Context, bail};
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "android"))]
use std::collections::HashMap;
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "android"))]
use std::sync::{LazyLock, Mutex};

/// Whether a language pair is ready on the device, as the system says:
/// "installed" (ready), "supported" (would need downloading) or
/// "unsupported". Asked once per pair.
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "android"))]
static STATUS: LazyLock<Mutex<HashMap<(String, String), String>>> = LazyLock::new(Mutex::default);

/// Pieces sent across in one request, so each answer stays small.
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "android"))]
const BATCH_BYTES: usize = 8 * 1024;

/// The system's translation service, where this device has one.
pub fn service() -> Option<Service> {
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    if apple::available() {
        return Some(Service::Apple);
    }
    #[cfg(target_os = "android")]
    if crate::android::translation_available() {
        return Some(Service::MlKit);
    }
    None
}

#[cfg(any(target_os = "macos", target_os = "ios", target_os = "android"))]
fn status(from: &str, to: &str) -> String {
    let key = (from.to_owned(), to.to_owned());
    if let Some(known) = STATUS.lock().unwrap_or_else(|e| e.into_inner()).get(&key) {
        return known.clone();
    }
    let request = serde_json::json!({ "op": "status", "from": from, "to": to }).to_string();
    let answer = ask(&request).unwrap_or_else(|| "unsupported".into());
    STATUS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .insert(key, answer.clone());
    answer
}

/// Whether the system translates `from` into `to` now. Apple's languages
/// are downloaded only from the system's settings (or a prompt Picacho
/// can't show), so only those installed count; ML Kit downloads a
/// language's model (about 30 MB) the first time it is used.
pub fn supports(service: Service, from: &str, to: &str) -> bool {
    if from == to {
        return false;
    }
    match service {
        #[cfg(any(target_os = "macos", target_os = "ios"))]
        Service::Apple => status(from, to) == "installed",
        #[cfg(target_os = "android")]
        Service::MlKit => matches!(status(from, to).as_str(), "installed" | "supported"),
        _ => {
            let _ = (from, to);
            false
        }
    }
}

/// `segments` translated by the system, one for each.
pub fn translate(
    service: Service,
    from: &str,
    to: &str,
    segments: &[String],
) -> Result<Vec<String>> {
    #[cfg(any(target_os = "macos", target_os = "ios", target_os = "android"))]
    {
        let _ = service;
        let mut out = Vec::with_capacity(segments.len());
        let mut start = 0;
        while start < segments.len() {
            let mut end = start;
            let mut bytes = 0;
            while end < segments.len()
                && (end == start || bytes + segments[end].len() <= BATCH_BYTES)
            {
                bytes += segments[end].len();
                end += 1;
            }
            let batch = &segments[start..end];
            let request = serde_json::json!({
                "op": "translate", "from": from, "to": to, "texts": batch,
            })
            .to_string();
            let answer = ask(&request)
                .with_context(|| t!("manage-translate-system-failed", service = service.label()))?;
            let translated: Vec<String> = serde_json::from_str(&answer)?;
            if translated.len() != batch.len() {
                bail!(t!("manage-translate-incomplete", service = service.label()));
            }
            out.extend(translated);
            start = end;
        }
        Ok(out)
    }
    #[cfg(not(any(target_os = "macos", target_os = "ios", target_os = "android")))]
    {
        let _ = (from, to, segments);
        anyhow::bail!(t!(
            "manage-translate-system-failed",
            service = service.label()
        ))
    }
}

/// The system's answer to `request` (JSON), or `None` where it failed.
#[cfg(any(target_os = "macos", target_os = "ios"))]
fn ask(request: &str) -> Option<String> {
    apple::ask(request)
}
#[cfg(target_os = "android")]
fn ask(request: &str) -> Option<String> {
    crate::android::translation_request(request)
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
mod apple {
    use std::ffi::c_void;
    use std::sync::mpsc;
    use std::time::Duration;

    /// Called once by Swift with the answer (UTF-8), or null where there is none.
    pub type Done = extern "C" fn(context: *mut c_void, answer: *const u8, len: usize);

    /// How long a translation may take; the first of a language pair loads
    /// its model.
    const LONGEST: Duration = Duration::from_secs(120);

    #[cfg(target_os = "ios")]
    unsafe extern "C" {
        fn picacho_translation_available() -> bool;
        fn picacho_translation_request(
            json: *const u8,
            len: usize,
            done: Done,
            context: *mut c_void,
        );
    }

    /// The Swift library's two functions.
    struct Library {
        available: unsafe extern "C" fn() -> bool,
        request: unsafe extern "C" fn(*const u8, usize, Done, *mut c_void),
    }

    #[cfg(target_os = "ios")]
    fn library() -> Option<&'static Library> {
        static LIBRARY: Library = Library {
            available: picacho_translation_available,
            request: picacho_translation_request,
        };
        Some(&LIBRARY)
    }

    /// `Contents/Frameworks/libpicacho_translation.dylib`, loaded once.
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
                    .join("Frameworks/libpicacho_translation.dylib");
                if !path.is_file() {
                    return None;
                }
                // SAFETY: Picacho's own signed library; its exports have
                // the signatures declared here (translation.swift).
                unsafe {
                    let lib = libloading::Library::new(&path).ok()?;
                    let available = *lib
                        .get::<unsafe extern "C" fn() -> bool>(b"picacho_translation_available\0")
                        .ok()?;
                    let request = *lib
                        .get::<unsafe extern "C" fn(*const u8, usize, Done, *mut c_void)>(
                            b"picacho_translation_request\0",
                        )
                        .ok()?;
                    Some((lib, Library { available, request }))
                }
            })
            .as_ref()
            .map(|(_, l)| l)
    }

    pub fn available() -> bool {
        // SAFETY: takes nothing, returns a Bool (translation.swift).
        library().is_some_and(|l| unsafe { (l.available)() })
    }

    extern "C" fn answered(context: *mut c_void, answer: *const u8, len: usize) {
        // SAFETY: `context` is the sender boxed in `ask`, given back once.
        let sender = unsafe { Box::from_raw(context as *mut mpsc::Sender<Option<String>>) };
        let answer = (!answer.is_null()).then(|| {
            // SAFETY: Swift passes `len` readable bytes for the call.
            let bytes = unsafe { std::slice::from_raw_parts(answer, len) };
            String::from_utf8_lossy(bytes).into_owned()
        });
        let _ = sender.send(answer);
    }

    pub fn ask(request: &str) -> Option<String> {
        let library = library()?;
        let (sender, answers) = mpsc::channel();
        let context = Box::into_raw(Box::new(sender)) as *mut c_void;
        // SAFETY: the request's bytes are read before the call returns;
        // `answered` is called once, from any thread, with `context`.
        unsafe { (library.request)(request.as_ptr(), request.len(), answered, context) };
        answers.recv_timeout(LONGEST).ok().flatten()
    }
}
