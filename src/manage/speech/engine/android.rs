//! Android: `TextToSpeech`, through `Speech.java` (src/android.rs calls it,
//! and hands its events back through `Native.speechEvent`).
//!
//! Java's side starts the engine when first asked (its start is
//! asynchronous: an utterance asked for meanwhile waits for it), picks a
//! voice for the language that runs on the device (mail is never handed to
//! a network voice), synthesizes each utterance into memory and plays it
//! with an `AudioTrack` (so it pauses and goes on where it was), asks for
//! the sound (audio focus, given back by `idle`) and reports each
//! utterance's start, each word as it is heard (from `onRangeStart`'s
//! frames, in UTF-16 code units, turned into bytes here), its end, and its
//! interruption when another app takes the sound.
use super::{Engine, Event, utf16_range};
use crate::manage::speech::Rate;
use crate::manage::speech::player::Events;
use std::sync::Mutex;

/// `kind`s Speech.java reports.
mod kind {
    pub const STARTED: i32 = 1;
    pub const WORD: i32 = 2;
    pub const FINISHED: i32 = 3;
    pub const INTERRUPTED: i32 = 5;
    pub const FAILED: i32 = 6;
    /// No voice on the device for any language it was asked for.
    pub const NO_VOICE: i32 = 7;
}

/// Where Java's events go: the open engine's, and the utterance being
/// spoken with its text.
struct Listener {
    events: Events,
    current: Option<(u64, String)>,
}

static LISTENER: Mutex<Option<Listener>> = Mutex::new(None);

fn listener() -> std::sync::MutexGuard<'static, Option<Listener>> {
    LISTENER.lock().unwrap_or_else(|e| e.into_inner())
}

/// An event from Speech.java (`Native.speechEvent`): the utterance, what
/// happened, and for a word its range (`start` to `end`, UTF-16).
pub(crate) fn event(id: i64, kind: i32, start: i32, end: i32) {
    let Ok(id) = u64::try_from(id) else {
        return;
    };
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
            let Some((start, len)) =
                utf16_range(text, i64::from(start), i64::from(end) - i64::from(start))
            else {
                return;
            };
            Event::Word {
                id,
                start,
                len: Some(len),
            }
        }
        kind::FINISHED => Event::Done(id),
        kind::INTERRUPTED => Event::Interrupted(id),
        kind::NO_VOICE => Event::Failed(id, t!("read-aloud-no-voices").to_owned()),
        kind::FAILED => Event::Failed(id, t!("read-aloud-synthesis-failed").to_owned()),
        _ => return,
    };
    let events = listener.events.clone();
    drop(guard);
    events.send(event);
}

pub(in crate::manage::speech) struct AndroidTts;

impl AndroidTts {
    pub(in crate::manage::speech) fn open(events: Events) -> anyhow::Result<Self> {
        *listener() = Some(Listener {
            events,
            current: None,
        });
        Ok(Self)
    }
}

impl Engine for AndroidTts {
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
        let id = i64::try_from(id).map_err(|_| anyhow::anyhow!(t!("read-aloud-unavailable")))?;
        if !crate::android::speech_speak(id, text, &language, rate.factor()) {
            anyhow::bail!(t!("read-aloud-unavailable"));
        }
        Ok(())
    }

    fn stop(&mut self) {
        if let Some(listener) = listener().as_mut() {
            listener.current = None;
        }
        crate::android::speech_stop();
    }

    fn pause(&mut self) -> bool {
        crate::android::speech_pause()
    }

    fn resume(&mut self) -> bool {
        crate::android::speech_resume()
    }

    fn idle(&mut self) {
        crate::android::speech_idle();
    }
}

impl Drop for AndroidTts {
    fn drop(&mut self) {
        *listener() = None;
        // The engine's service is let go until reading starts again.
        crate::android::speech_release();
    }
}
