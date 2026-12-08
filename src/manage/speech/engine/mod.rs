//! The system's speech engines, behind one small interface the player
//! drives (`Engine`): speak one utterance, stop it, and where the system
//! can, pause and go on. Each reports back through `Events`, tagged with
//! the id the player gave the utterance.
use super::player::Events;
use super::{Availability, Rate};

#[cfg(target_os = "android")]
pub(crate) mod android;
#[cfg(any(target_os = "macos", target_os = "ios"))]
mod apple;

#[cfg(all(
    unix,
    not(any(target_os = "android", target_os = "ios", target_os = "macos"))
))]
mod ssip;
#[cfg(windows)]
mod windows;

/// What an engine says about the utterance it was given. (Windows' engine
/// fails by its `speak`'s answer, and nothing interrupts it.)
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(
    any(windows, not(any(target_os = "ios", target_os = "macos"))),
    allow(dead_code)
)]
pub(crate) enum Event {
    /// It started to be heard.
    Started(u64),
    /// A word starts being spoken at byte `start` of the text given, and is
    /// `len` bytes long where the system says.
    Word {
        id: u64,
        start: usize,
        len: Option<usize>,
    },
    /// It was spoken to its end.
    Done(u64),
    /// The system stopped it for something else (a call, another app
    /// taking the sound, a screen reader speaking).
    Interrupted(u64),
    /// It couldn't be spoken, and why.
    Failed(u64, String),
    /// The system's media controls (the lock screen's, headphones'),
    /// about whatever is being read rather than one utterance.
    Remote(Control),
}

/// What the system's media controls ask for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(
    not(any(target_os = "ios", target_os = "macos", test)),
    allow(dead_code)
)]
pub(crate) enum Control {
    Toggle,
    Play,
    Pause,
    Next,
    Previous,
}

impl Event {
    pub(crate) fn id(&self) -> u64 {
        match self {
            Self::Started(id)
            | Self::Word { id, .. }
            | Self::Done(id)
            | Self::Interrupted(id)
            | Self::Failed(id, _) => *id,
            Self::Remote(_) => 0,
        }
    }
}

/// A system's speech engine, as the player drives it: on the player's
/// thread only (so it needn't be `Send`; Windows' audio output isn't).
pub(super) trait Engine {
    /// Starts speaking `text` (in `language`, where the system has a voice
    /// for it) at `rate`, in place of anything it was speaking. Events about
    /// it carry `id`.
    fn speak(
        &mut self,
        id: u64,
        text: &str,
        language: Option<&str>,
        rate: Rate,
    ) -> anyhow::Result<()>;
    /// Stops what it's speaking (or paused in), saying nothing more of it.
    fn stop(&mut self);
    /// Pauses where it is, if the system can go on from there (`resume`);
    /// false where it can't, and the player stops it instead.
    fn pause(&mut self) -> bool {
        false
    }
    /// Goes on from where `pause` paused; false where it can't.
    fn resume(&mut self) -> bool {
        false
    }
    /// Whether it wants `tick` called while speaking.
    fn ticks(&self) -> bool {
        false
    }
    /// Called every few dozen milliseconds while speaking, where `ticks`.
    fn tick(&mut self) {}
    /// Nothing more to read for now: what it holds while reading (the
    /// sound, an audio session) can go.
    fn idle(&mut self) {}
    /// What is being read, for the system's Now Playing (iOS's lock screen).
    fn now_playing(&mut self, _title: &str) {}
}

/// Opens this system's engine.
pub(super) fn open(events: Events) -> anyhow::Result<Box<dyn Engine>> {
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    return apple::Apple::open(events).map(|e| Box::new(e) as Box<dyn Engine>);
    #[cfg(target_os = "android")]
    return android::AndroidTts::open(events).map(|e| Box::new(e) as Box<dyn Engine>);
    #[cfg(all(
        unix,
        not(any(target_os = "android", target_os = "ios", target_os = "macos"))
    ))]
    return ssip::Ssip::open(events).map(|e| Box::new(e) as Box<dyn Engine>);
    #[cfg(windows)]
    return windows::WinRt::open(events).map(|e| Box::new(e) as Box<dyn Engine>);
    #[allow(unreachable_code)]
    {
        let _ = events;
        anyhow::bail!(t!("read-aloud-unavailable"))
    }
}

/// Whether this system's engine can be expected to speak.
pub(super) fn availability() -> Availability {
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    return apple::availability();
    #[cfg(all(
        unix,
        not(any(target_os = "android", target_os = "ios", target_os = "macos"))
    ))]
    return ssip::availability();
    #[cfg(windows)]
    return windows::availability();
    // Android's engine is known only once started: reading says so.
    #[allow(unreachable_code)]
    Availability::Ready
}

/// The byte offset in `text` of its `units`th UTF-16 code unit (where
/// Apple's, Android's and Windows' engines count), on a character's start;
/// `None` past its end.
#[cfg_attr(
    not(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "android",
        windows,
        test
    )),
    allow(dead_code)
)]
pub(crate) fn utf16_to_byte(text: &str, units: usize) -> Option<usize> {
    let mut counted = 0;
    for (at, c) in text.char_indices() {
        if counted >= units {
            return Some(at);
        }
        counted += c.len_utf16();
    }
    (counted >= units).then_some(text.len())
}

/// A range given in UTF-16 code units (`location`, `length`) as a byte
/// start and length in `text`, where it lies within it.
#[cfg_attr(
    not(any(target_os = "macos", target_os = "ios", target_os = "android", test)),
    allow(dead_code)
)]
pub(crate) fn utf16_range(text: &str, location: i64, length: i64) -> Option<(usize, usize)> {
    let location = usize::try_from(location).ok()?;
    let length = usize::try_from(length).ok()?;
    let start = utf16_to_byte(text, location)?;
    let end = utf16_to_byte(text, location.checked_add(length)?).unwrap_or(text.len());
    (start < text.len()).then_some((start, end.saturating_sub(start)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utf16_offsets_become_byte_offsets_on_character_starts() {
        let text = "añ😀b";
        assert_eq!(utf16_to_byte(text, 0), Some(0));
        assert_eq!(utf16_to_byte(text, 1), Some(1));
        assert_eq!(utf16_to_byte(text, 2), Some(3));
        // Inside the emoji's surrogate pair: its end.
        assert_eq!(utf16_to_byte(text, 3), Some(7));
        assert_eq!(utf16_to_byte(text, 4), Some(7));
        assert_eq!(utf16_to_byte(text, 5), Some(8));
        assert_eq!(utf16_to_byte(text, 6), None);
        assert_eq!(utf16_range(text, 2, 2), Some((3, 4)));
        assert_eq!(utf16_range(text, 4, 50), Some((7, 1)));
        assert_eq!(utf16_range(text, 5, 1), None, "past the text");
        assert_eq!(utf16_range(text, -1, 2), None);
        assert_eq!(utf16_range(text, 0, -2), None);
    }

    #[test]
    fn events_name_their_utterance() {
        assert_eq!(Event::Started(3).id(), 3);
        assert_eq!(
            Event::Word {
                id: 4,
                start: 0,
                len: None
            }
            .id(),
            4
        );
        assert_eq!(Event::Failed(5, String::new()).id(), 5);
    }
}
