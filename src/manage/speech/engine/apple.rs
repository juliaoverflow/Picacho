//! macOS and iOS: `AVSpeechSynthesizer`, through the Swift in
//! `packaging/apple/speech.swift`, linked into the iOS app and, on macOS,
//! built by scripts/bundle.sh into
//! `Contents/Frameworks/libpicacho_speech.dylib`, loaded here when first
//! used (a build without swiftc has none, and says so).
//!
//! Swift's side keeps one synthesizer, used on the main queue, and calls
//! back (`answered`, from the main thread) as each utterance starts, as
//! each word is about to be spoken (where in the text, in UTF-16 code
//! units, turned into bytes here with the text spoken), as it ends, and
//! when the system interrupts it (a call, Siri, another app's audio on
//! iOS). It pauses and goes on at a word boundary itself.
use super::{Engine, Event, utf16_range};
use crate::manage::speech::player::Events;
use crate::manage::speech::{Availability, Rate};
use std::sync::Mutex;

/// What Swift calls back with: the utterance, what happened and (for a
/// word) where, in UTF-16 code units.
type Callback = extern "C" fn(id: u64, kind: i32, location: i64, length: i64);

/// `kind`s Swift reports (speech.swift's `Kind`).
mod kind {
    pub const STARTED: i32 = 1;
    pub const WORD: i32 = 2;
    pub const FINISHED: i32 = 3;
    pub const CANCELLED: i32 = 4;
    pub const INTERRUPTED: i32 = 5;
    pub const FAILED: i32 = 6;
}

/// AVSpeechUtterance's rates: its default, and the slowest and fastest.
const DEFAULT_RATE: f32 = 0.5;
const MIN_RATE: f32 = 0.0;
const MAX_RATE: f32 = 1.0;

#[cfg(target_os = "ios")]
unsafe extern "C" {
    fn picacho_speech_available() -> bool;
    fn picacho_speech_speak(
        id: u64,
        text: *const u8,
        len: usize,
        language: *const u8,
        language_len: usize,
        rate: f32,
        callback: Callback,
    ) -> bool;
    fn picacho_speech_pause() -> bool;
    fn picacho_speech_resume() -> bool;
    fn picacho_speech_stop();
    fn picacho_speech_idle();
}

/// The Swift library's functions.
struct Library {
    available: unsafe extern "C" fn() -> bool,
    speak: unsafe extern "C" fn(u64, *const u8, usize, *const u8, usize, f32, Callback) -> bool,
    pause: unsafe extern "C" fn() -> bool,
    resume: unsafe extern "C" fn() -> bool,
    stop: unsafe extern "C" fn(),
    idle: unsafe extern "C" fn(),
}

#[cfg(target_os = "ios")]
fn library() -> Option<&'static Library> {
    static LIBRARY: Library = Library {
        available: picacho_speech_available,
        speak: picacho_speech_speak,
        pause: picacho_speech_pause,
        resume: picacho_speech_resume,
        stop: picacho_speech_stop,
        idle: picacho_speech_idle,
    };
    Some(&LIBRARY)
}

/// `Contents/Frameworks/libpicacho_speech.dylib`, loaded once.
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
                .join("Frameworks/libpicacho_speech.dylib");
            if !path.is_file() {
                return None;
            }
            // SAFETY: Picacho's own signed library; its exports have the
            // signatures declared here (speech.swift).
            unsafe {
                let lib = libloading::Library::new(&path).ok()?;
                let available = *lib
                    .get::<unsafe extern "C" fn() -> bool>(b"picacho_speech_available\0")
                    .ok()?;
                let speak = *lib
                    .get::<unsafe extern "C" fn(
                        u64,
                        *const u8,
                        usize,
                        *const u8,
                        usize,
                        f32,
                        Callback,
                    ) -> bool>(b"picacho_speech_speak\0")
                    .ok()?;
                let pause = *lib
                    .get::<unsafe extern "C" fn() -> bool>(b"picacho_speech_pause\0")
                    .ok()?;
                let resume = *lib
                    .get::<unsafe extern "C" fn() -> bool>(b"picacho_speech_resume\0")
                    .ok()?;
                let stop = *lib
                    .get::<unsafe extern "C" fn()>(b"picacho_speech_stop\0")
                    .ok()?;
                let idle = *lib
                    .get::<unsafe extern "C" fn()>(b"picacho_speech_idle\0")
                    .ok()?;
                Some((
                    lib,
                    Library {
                        available,
                        speak,
                        pause,
                        resume,
                        stop,
                        idle,
                    },
                ))
            }
        })
        .as_ref()
        .map(|(_, l)| l)
}

/// Where Swift's calls go: the open engine's events, and the utterance
/// being spoken with its text (for turning UTF-16 offsets into bytes).
struct Listener {
    events: Events,
    current: Option<(u64, String)>,
}

static LISTENER: Mutex<Option<Listener>> = Mutex::new(None);

fn listener() -> std::sync::MutexGuard<'static, Option<Listener>> {
    LISTENER.lock().unwrap_or_else(|e| e.into_inner())
}

extern "C" fn answered(id: u64, kind: i32, location: i64, length: i64) {
    let guard = listener();
    let Some(listener) = guard.as_ref() else {
        return;
    };
    let event = match kind {
        kind::STARTED => Event::Started(id),
        kind::WORD => {
            let Some((_, text)) = listener.current.as_ref().filter(|(c, _)| *c == id) else {
                return;
            };
            let Some((start, len)) = utf16_range(text, location, length) else {
                return;
            };
            Event::Word {
                id,
                start,
                len: Some(len),
            }
        }
        kind::FINISHED => Event::Done(id),
        // Stopped by the player: it no longer waits for it.
        kind::CANCELLED => return,
        kind::INTERRUPTED => Event::Interrupted(id),
        kind::FAILED => Event::Failed(id, t!("read-aloud-synthesis-failed").to_owned()),
        _ => return,
    };
    let events = listener.events.clone();
    drop(guard);
    events.send(event);
}

/// A speed as AVSpeechUtterance's rate: its default at normal, its range's
/// ends at the slowest and fastest offered.
fn apple_rate(rate: Rate) -> f32 {
    let factor = rate.factor();
    let value = if factor >= 1. {
        DEFAULT_RATE + (MAX_RATE - DEFAULT_RATE) * (factor - 1.) / 2.
    } else {
        DEFAULT_RATE * factor
    };
    value.clamp(MIN_RATE, MAX_RATE)
}

pub(in crate::manage::speech) struct Apple {
    library: &'static Library,
}

impl Apple {
    pub(in crate::manage::speech) fn open(events: Events) -> anyhow::Result<Self> {
        let library = library()
            // SAFETY: takes nothing, returns a Bool (speech.swift).
            .filter(|l| unsafe { (l.available)() })
            .ok_or_else(|| anyhow::anyhow!(t!("read-aloud-unavailable")))?;
        *listener() = Some(Listener {
            events,
            current: None,
        });
        Ok(Self { library })
    }
}

impl Engine for Apple {
    fn speak(
        &mut self,
        id: u64,
        text: &str,
        language: Option<&str>,
        rate: Rate,
    ) -> anyhow::Result<()> {
        if let Some(listener) = listener().as_mut() {
            listener.current = Some((id, text.to_owned()));
        }
        let language = language
            .and_then(crate::manage::speech::script::language_tag)
            .unwrap_or_default();
        // SAFETY: the text's and language's bytes are copied before the
        // call returns; `answered` may be called from any thread, any time.
        let queued = unsafe {
            (self.library.speak)(
                id,
                text.as_ptr(),
                text.len(),
                language.as_ptr(),
                language.len(),
                apple_rate(rate),
                answered,
            )
        };
        if !queued {
            anyhow::bail!(t!("read-aloud-synthesis-failed"));
        }
        Ok(())
    }

    fn stop(&mut self) {
        if let Some(listener) = listener().as_mut() {
            listener.current = None;
        }
        // SAFETY: takes nothing (speech.swift).
        unsafe { (self.library.stop)() };
    }

    fn pause(&mut self) -> bool {
        // SAFETY: takes nothing, returns a Bool (speech.swift).
        unsafe { (self.library.pause)() }
    }

    fn resume(&mut self) -> bool {
        // SAFETY: takes nothing, returns a Bool (speech.swift).
        unsafe { (self.library.resume)() }
    }

    fn idle(&mut self) {
        // SAFETY: takes nothing (speech.swift).
        unsafe { (self.library.idle)() };
    }
}

impl Drop for Apple {
    fn drop(&mut self) {
        // SAFETY: takes nothing (speech.swift).
        unsafe { (self.library.stop)() };
        *listener() = None;
    }
}

pub(super) fn availability() -> Availability {
    // SAFETY: takes nothing, returns a Bool (speech.swift).
    if library().is_some_and(|l| unsafe { (l.available)() }) {
        Availability::Ready
    } else {
        Availability::Missing(t!("read-aloud-unavailable").to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speeds_span_avspeechutterances_rates() {
        assert_eq!(apple_rate(Rate::NORMAL), DEFAULT_RATE);
        assert_eq!(apple_rate(Rate::new(300)), MAX_RATE);
        assert_eq!(apple_rate(Rate::new(50)), 0.25);
        assert!(apple_rate(Rate::new(150)) > DEFAULT_RATE);
    }
}
