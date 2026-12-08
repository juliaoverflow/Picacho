//! macOS and iOS: `AVSpeechSynthesizer`.
//!
//! On macOS it is driven from Rust (`macos.rs`, objc2) on the main queue,
//! so every build has it. On iOS it is the Swift in
//! `packaging/apple/speech.swift`, linked into the app, which also keeps
//! the audio session (so reading goes on in the background, the app having
//! the `audio` background mode) and the lock screen's Now Playing controls
//! (play, pause, next and previous sentence).
//!
//! Either side keeps one synthesizer, used on the main queue, and calls
//! back (`answered`, from the main thread) as each utterance starts, as
//! each word is about to be spoken (where in the text, in UTF-16 code
//! units, turned into bytes here with the text spoken), as it ends, when
//! the system interrupts it (a call, Siri, another app's audio on iOS),
//! and when the lock screen's controls are used. It pauses and goes on at
//! a word boundary itself.
use super::{Control, Engine, Event, utf16_range};
use crate::manage::speech::player::Events;
use crate::manage::speech::{Availability, Rate};
use std::sync::Mutex;

/// What either side calls back with: the utterance, what happened and (for
/// a word) where, in UTF-16 code units.
pub(super) type Callback = extern "C" fn(id: u64, kind: i32, location: i64, length: i64);

/// `kind`s reported (speech.swift's `Kind`, `macos.rs`).
pub(super) mod kind {
    pub const STARTED: i32 = 1;
    pub const WORD: i32 = 2;
    pub const FINISHED: i32 = 3;
    pub const CANCELLED: i32 = 4;
    pub const INTERRUPTED: i32 = 5;
    pub const FAILED: i32 = 6;
    /// The lock screen's (or headphones') controls.
    pub const REMOTE_TOGGLE: i32 = 7;
    pub const REMOTE_NEXT: i32 = 8;
    pub const REMOTE_PREVIOUS: i32 = 9;
    pub const REMOTE_PLAY: i32 = 10;
    pub const REMOTE_PAUSE: i32 = 11;
}

/// AVSpeechUtterance's rates: its default, and the slowest and fastest.
const DEFAULT_RATE: f32 = 0.5;
const MIN_RATE: f32 = 0.0;
const MAX_RATE: f32 = 1.0;

/// The iOS app's Swift (speech.swift).
#[cfg(target_os = "ios")]
mod backend {
    use super::Callback;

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
        fn picacho_speech_now_playing(title: *const u8, len: usize);
    }

    pub fn available() -> bool {
        // SAFETY: takes nothing, returns a Bool (speech.swift).
        unsafe { picacho_speech_available() }
    }
    pub fn speak(id: u64, text: &str, language: &str, rate: f32, callback: Callback) -> bool {
        // SAFETY: the text's and language's bytes are copied before the
        // call returns; `callback` may be called from any thread, any time.
        unsafe {
            picacho_speech_speak(
                id,
                text.as_ptr(),
                text.len(),
                language.as_ptr(),
                language.len(),
                rate,
                callback,
            )
        }
    }
    pub fn pause() -> bool {
        // SAFETY: takes nothing, returns a Bool (speech.swift).
        unsafe { picacho_speech_pause() }
    }
    pub fn resume() -> bool {
        // SAFETY: takes nothing, returns a Bool (speech.swift).
        unsafe { picacho_speech_resume() }
    }
    pub fn stop() {
        // SAFETY: takes nothing (speech.swift).
        unsafe { picacho_speech_stop() }
    }
    pub fn idle() {
        // SAFETY: takes nothing (speech.swift).
        unsafe { picacho_speech_idle() }
    }
    pub fn now_playing(title: &str) {
        // SAFETY: the title's bytes are copied before the call returns.
        unsafe { picacho_speech_now_playing(title.as_ptr(), title.len()) }
    }
}

/// macOS: AVFAudio, from Rust.
#[cfg(target_os = "macos")]
#[path = "macos.rs"]
mod backend;

/// Where the synthesizer's calls go: the open engine's events, and the
/// utterance being spoken with its text (for turning UTF-16 offsets into
/// bytes).
struct Listener {
    events: Events,
    current: Option<(u64, String)>,
}

static LISTENER: Mutex<Option<Listener>> = Mutex::new(None);

fn listener() -> std::sync::MutexGuard<'static, Option<Listener>> {
    LISTENER.lock().unwrap_or_else(|e| e.into_inner())
}

/// What a callback says, as the player's event (`None` for what it needn't
/// hear).
fn event_for(
    id: u64,
    kind: i32,
    location: i64,
    length: i64,
    current: Option<&(u64, String)>,
) -> Option<Event> {
    Some(match kind {
        kind::STARTED => Event::Started(id),
        kind::WORD => {
            let (_, text) = current.filter(|(c, _)| *c == id)?;
            let (start, len) = utf16_range(text, location, length)?;
            Event::Word {
                id,
                start,
                len: Some(len),
            }
        }
        kind::FINISHED => Event::Done(id),
        // Stopped by the player: it no longer waits for it.
        kind::CANCELLED => return None,
        kind::INTERRUPTED => Event::Interrupted(id),
        kind::FAILED => Event::Failed(id, t!("read-aloud-synthesis-failed").to_owned()),
        kind::REMOTE_TOGGLE => Event::Remote(Control::Toggle),
        kind::REMOTE_NEXT => Event::Remote(Control::Next),
        kind::REMOTE_PREVIOUS => Event::Remote(Control::Previous),
        kind::REMOTE_PLAY => Event::Remote(Control::Play),
        kind::REMOTE_PAUSE => Event::Remote(Control::Pause),
        _ => return None,
    })
}

pub(super) extern "C" fn answered(id: u64, kind: i32, location: i64, length: i64) {
    let guard = listener();
    let Some(listener) = guard.as_ref() else {
        return;
    };
    let Some(event) = event_for(id, kind, location, length, listener.current.as_ref()) else {
        return;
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

pub(in crate::manage::speech) struct Apple;

impl Apple {
    pub(in crate::manage::speech) fn open(events: Events) -> anyhow::Result<Self> {
        if !backend::available() {
            anyhow::bail!(t!("read-aloud-unavailable"));
        }
        *listener() = Some(Listener {
            events,
            current: None,
        });
        Ok(Self)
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
        if !backend::speak(id, text, &language, apple_rate(rate), answered) {
            anyhow::bail!(t!("read-aloud-synthesis-failed"));
        }
        Ok(())
    }

    fn stop(&mut self) {
        if let Some(listener) = listener().as_mut() {
            listener.current = None;
        }
        backend::stop();
    }

    fn pause(&mut self) -> bool {
        backend::pause()
    }

    fn resume(&mut self) -> bool {
        backend::resume()
    }

    fn idle(&mut self) {
        backend::idle();
    }

    fn now_playing(&mut self, title: &str) {
        backend::now_playing(title);
    }
}

impl Drop for Apple {
    fn drop(&mut self) {
        backend::idle();
        *listener() = None;
    }
}

pub(super) fn availability() -> Availability {
    if backend::available() {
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

    #[test]
    fn callbacks_become_events_of_the_utterance_spoken() {
        let current = (7, "añb word".to_owned());
        assert_eq!(
            event_for(7, kind::STARTED, 0, 0, None),
            Some(Event::Started(7))
        );
        assert_eq!(
            event_for(7, kind::WORD, 4, 4, Some(&current)),
            Some(Event::Word {
                id: 7,
                start: 5,
                len: Some(4)
            })
        );
        // Another utterance's word, or one past the text: nothing.
        assert_eq!(event_for(8, kind::WORD, 0, 1, Some(&current)), None);
        assert_eq!(event_for(7, kind::WORD, 99, 1, Some(&current)), None);
        assert_eq!(event_for(7, kind::CANCELLED, 0, 0, None), None);
        assert_eq!(
            event_for(0, kind::REMOTE_NEXT, 0, 0, None),
            Some(Event::Remote(Control::Next))
        );
        assert_eq!(event_for(7, 99, 0, 0, None), None);
    }
}
