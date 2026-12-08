//! Read aloud: a message, or a daily digest, spoken by the system's own
//! voices, with play, pause, skipping by sentence and the speed chosen, for
//! people who don't run a whole screen reader (whom the interface's
//! accessibility tree already serves, `display::announce`).
//!
//! The voices are each system's, on the device:
//!
//! - macOS and iOS: `AVSpeechSynthesizer` (`engine/apple.rs`): driven from
//!   Rust on macOS (`engine/macos.rs`), through the app's Swift on iOS
//!   (`packaging/apple/speech.swift`), which also reads on in the
//!   background with the lock screen's controls.
//! - Windows: WinRT's `SpeechSynthesizer`, each sentence synthesized to a
//!   WAV in memory with its word boundaries and played with rodio
//!   (`engine/windows.rs`).
//! - Android: `TextToSpeech` (`Speech.java`), with a voice on the device
//!   only: mail is never handed to a network voice (`engine/android.rs`);
//!   each sentence synthesized into memory and played with an `AudioTrack`.
//! - Linux and the BSDs: Speech Dispatcher, spoken to over its socket in
//!   its own protocol, SSIP (`engine/ssip.rs`; the Flatpak sees its socket
//!   read only), started as libspeechd would where it isn't running.
//!
//! What is read is a `Script` (`script.rs`): a message's sender, subject,
//! date and text (without the quoted message and signature unless Settings
//! → Reading says otherwise), or a digest's overview and lines, cleaned for
//! speaking (links named by their site, rules of dashes left out) and cut
//! into sentences of at most `script::UTTERANCE_CHARS`, each with the
//! language it is written in, so a voice of that language reads it. The
//! `Player` (`player.rs`) speaks them one at a time on a thread of its own:
//! nothing waits on the window's thread, which only sends it commands and
//! reads its `Status` when woken.
//!
//! Every engine pauses at a word and goes on from it. Where one can't (a
//! Speech Dispatcher module without word marks), or the speed changes
//! while speaking (none takes a new speed mid-sentence), the sentence is
//! spoken again from the word it had got to, as its engine reported it.
//!
//! Dictation (`dictation`), the other way round, gives the composer the
//! system's speech recognition.
use super::store::Store;
use serde::{Deserialize, Serialize};

/// Dictating a message with the system's speech recognition.
pub mod dictation;
mod engine;
mod player;
pub mod script;

/// Speech.java's events, from `Native.speechEvent` (src/android.rs).
#[cfg(target_os = "android")]
pub(crate) use engine::android::event as android_event;
pub use player::{Player, State, Status};
pub use script::Script;

/// The preference holding the read-aloud `Settings` (JSON).
pub const PREFERENCE: &str = "read-aloud";

/// The longest preference read back, in bytes; the settings take a few dozen.
const PREFERENCE_BYTES: usize = 4096;

/// How fast the voice reads: hundredths of its normal speed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(from = "u16", into = "u16")]
pub struct Rate(u16);

impl Rate {
    pub const NORMAL: Self = Self(100);
    /// The slowest and fastest offered: every system's voices reach these.
    const SLOWEST: u16 = 50;
    const FASTEST: u16 = 300;
    /// The speeds offered, slowest first.
    pub const STEPS: [Self; 9] = [
        Self(50),
        Self(75),
        Self(100),
        Self(125),
        Self(150),
        Self(175),
        Self(200),
        Self(250),
        Self(300),
    ];

    /// `hundredths` of the normal speed, within what's offered.
    pub fn new(hundredths: u16) -> Self {
        Self(hundredths.clamp(Self::SLOWEST, Self::FASTEST))
    }
    pub fn hundredths(self) -> u16 {
        self.0
    }
    /// As a factor of the normal speed (1.0).
    pub fn factor(self) -> f32 {
        f32::from(self.0) / 100.
    }
    /// The next speed offered above this one (itself at the fastest).
    pub fn faster(self) -> Self {
        Self::STEPS
            .into_iter()
            .find(|s| s.0 > self.0)
            .unwrap_or(Self(Self::FASTEST))
    }
    /// The next speed offered below this one (itself at the slowest).
    pub fn slower(self) -> Self {
        Self::STEPS
            .into_iter()
            .rev()
            .find(|s| s.0 < self.0)
            .unwrap_or(Self(Self::SLOWEST))
    }
    /// As the player shows it: "1×", "1.5×", "1.25×", with the language's
    /// decimal mark.
    pub fn label(self) -> String {
        let places = if self.0.is_multiple_of(100) {
            0
        } else if self.0.is_multiple_of(10) {
            1
        } else {
            2
        };
        t!(
            "read-aloud-speed-value",
            speed = crate::i18n::decimal(f64::from(self.0) / 100., places)
        )
    }
}

impl Default for Rate {
    fn default() -> Self {
        Self::NORMAL
    }
}

impl From<u16> for Rate {
    fn from(hundredths: u16) -> Self {
        Self::new(hundredths)
    }
}

impl From<Rate> for u16 {
    fn from(rate: Rate) -> Self {
        rate.0
    }
}

/// How messages are read aloud (Settings → Reading → Read Aloud).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub rate: Rate,
    /// The quoted message a reply carries, and the signature, are read too.
    pub quoted: bool,
}

impl Settings {
    pub fn load(store: &Store) -> Self {
        store
            .preference(PREFERENCE)
            .filter(|json| json.len() <= PREFERENCE_BYTES)
            .and_then(|json| serde_json::from_str(&json).ok())
            .unwrap_or_default()
    }
    pub fn save(&self, store: &Store) {
        if let Ok(json) = serde_json::to_string(self) {
            store.set_preference_soon(PREFERENCE, &json);
        }
    }
}

/// Whether this computer has the voices read aloud needs.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(target_os = "android", allow(dead_code))]
pub enum Availability {
    Ready,
    /// Not here, and why (what to install), as Settings says it.
    Missing(String),
}

/// How long what `availability` found is kept: it looks at files (Speech
/// Dispatcher's socket and program), and Settings asks as it draws.
const AVAILABILITY_KEPT: std::time::Duration = std::time::Duration::from_secs(10);

/// Whether reading aloud can work here, as far as can be told without
/// starting anything; asked of the system at most every
/// `AVAILABILITY_KEPT`, so drawing Settings stays cheap.
pub fn availability() -> Availability {
    use std::sync::Mutex;
    use std::time::Instant;
    static KNOWN: Mutex<Option<(Availability, Instant)>> = Mutex::new(None);
    let mut known = KNOWN.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((availability, at)) = known.as_ref()
        && at.elapsed() < AVAILABILITY_KEPT
    {
        return availability.clone();
    }
    let availability = engine::availability();
    *known = Some((availability.clone(), Instant::now()));
    availability
}

#[cfg(test)]
#[path = "speech_tests.rs"]
mod tests;
