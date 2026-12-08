//! iOS: SFSpeechRecognizer on the device, through the app's Swift
//! (`packaging/apple/dictation.swift`).

/// What Swift calls back with: the session, what happened, and its text.
type Callback = extern "C" fn(id: u64, kind: i32, text: *const u8, len: usize);

unsafe extern "C" {
    fn picacho_dictation_available() -> bool;
    fn picacho_dictation_start(
        id: u64,
        language: *const u8,
        len: usize,
        callback: Callback,
    ) -> bool;
    fn picacho_dictation_stop(id: u64);
}

/// The most text read from one callback, in bytes.
const TEXT_BYTES: usize = 64 * 1024;

extern "C" fn heard(id: u64, kind: i32, text: *const u8, len: usize) {
    let text = if text.is_null() || len == 0 || len > TEXT_BYTES {
        String::new()
    } else {
        // SAFETY: Swift passes `len` readable bytes for the call.
        String::from_utf8_lossy(unsafe { std::slice::from_raw_parts(text, len) }).into_owned()
    };
    super::report(id, kind, &text);
}

pub fn available() -> bool {
    // SAFETY: takes nothing, returns a Bool (dictation.swift).
    unsafe { picacho_dictation_available() }
}

pub fn start(id: u64, language: &str) -> anyhow::Result<()> {
    // SAFETY: the language's bytes are copied before the call returns;
    // `heard` may be called from any thread, any time.
    let asked = unsafe { picacho_dictation_start(id, language.as_ptr(), language.len(), heard) };
    if !asked {
        anyhow::bail!(t!("dictation-failed"));
    }
    Ok(())
}

pub fn stop(id: u64) {
    // SAFETY: takes a plain id (dictation.swift).
    unsafe { picacho_dictation_stop(id) }
}
