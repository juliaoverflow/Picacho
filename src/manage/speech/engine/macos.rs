//! macOS: AVSpeechSynthesizer from Rust (objc2-avf-audio). One synthesizer
//! and its delegate live on the main thread (`SPEAKER`), reached from the
//! player's thread by submitting work to the main queue; pausing and going
//! on wait (at most `MAIN_WAIT`) for their answer. The delegate's messages
//! arrive on the main thread and go to `super::answered` with the id given
//! the utterance spoken.
use super::{Callback, kind};
use dispatch2::DispatchQueue;
use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2::{AllocAnyThread, define_class, msg_send};
use objc2_avf_audio::{
    AVSpeechBoundary, AVSpeechSynthesisVoice, AVSpeechSynthesizer, AVSpeechSynthesizerDelegate,
    AVSpeechUtterance, AVSpeechUtteranceMaximumSpeechRate, AVSpeechUtteranceMinimumSpeechRate,
};
use objc2_foundation::{NSObject, NSObjectProtocol, NSRange, NSString};
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::mpsc;
use std::time::Duration;

/// How long pausing and going on wait for the main thread's answer.
const MAIN_WAIT: Duration = Duration::from_secs(1);
/// Utterances remembered at most (each is forgotten as it ends).
const KNOWN: usize = 64;

/// The synthesizer, its delegate, and the id of each utterance given it
/// (by the utterance's address), on the main thread.
struct Speaker {
    synthesizer: Retained<AVSpeechSynthesizer>,
    _delegate: Retained<Delegate>,
    ids: HashMap<usize, u64>,
    callback: Option<Callback>,
}

thread_local! {
    /// Made on first use, on the main thread only.
    static SPEAKER: RefCell<Option<Speaker>> = const { RefCell::new(None) };
}

/// Runs `body` with the speaker (made first where needed), on the main
/// thread.
fn with_speaker<R>(body: impl FnOnce(&mut Speaker) -> R) -> R {
    SPEAKER.with_borrow_mut(|speaker| {
        let speaker = speaker.get_or_insert_with(|| {
            // SAFETY: plain allocation and init, on the main thread.
            let synthesizer = unsafe { AVSpeechSynthesizer::new() };
            let delegate = Delegate::new();
            // SAFETY: the delegate is kept alive with the synthesizer (it
            // holds it weakly).
            unsafe { synthesizer.setDelegate(Some(ProtocolObject::from_ref(&*delegate))) };
            Speaker {
                synthesizer,
                _delegate: delegate,
                ids: HashMap::new(),
                callback: None,
            }
        });
        body(speaker)
    })
}

/// Reports what happened to `utterance` (on the main thread).
fn report(utterance: &AVSpeechUtterance, what: i32, range: Option<NSRange>, forget: bool) {
    let key = utterance as *const AVSpeechUtterance as usize;
    let found = SPEAKER.with_borrow_mut(|speaker| {
        let speaker = speaker.as_mut()?;
        let id = if forget {
            speaker.ids.remove(&key)?
        } else {
            *speaker.ids.get(&key)?
        };
        Some((id, speaker.callback?))
    });
    if let Some((id, callback)) = found {
        let (location, length) = range.map_or((0, 0), |r| (r.location as i64, r.length as i64));
        callback(id, what, location, length);
    }
}

define_class!(
    #[unsafe(super(NSObject))]
    #[name = "PicachoSpeechDelegate"]
    struct Delegate;

    unsafe impl NSObjectProtocol for Delegate {}

    unsafe impl AVSpeechSynthesizerDelegate for Delegate {
        #[unsafe(method(speechSynthesizer:didStartSpeechUtterance:))]
        fn did_start(&self, _synthesizer: &AVSpeechSynthesizer, utterance: &AVSpeechUtterance) {
            report(utterance, kind::STARTED, None, false);
        }

        #[unsafe(method(speechSynthesizer:willSpeakRangeOfSpeechString:utterance:))]
        fn will_speak(
            &self,
            _synthesizer: &AVSpeechSynthesizer,
            range: NSRange,
            utterance: &AVSpeechUtterance,
        ) {
            if range.location != usize::MAX {
                report(utterance, kind::WORD, Some(range), false);
            }
        }

        #[unsafe(method(speechSynthesizer:didFinishSpeechUtterance:))]
        fn did_finish(&self, _synthesizer: &AVSpeechSynthesizer, utterance: &AVSpeechUtterance) {
            report(utterance, kind::FINISHED, None, true);
        }

        #[unsafe(method(speechSynthesizer:didCancelSpeechUtterance:))]
        fn did_cancel(&self, _synthesizer: &AVSpeechSynthesizer, utterance: &AVSpeechUtterance) {
            report(utterance, kind::CANCELLED, None, true);
        }
    }
);

// SAFETY: it holds nothing; its methods run on the main thread, where the
// synthesizer calls them, and reach only main-thread state.
unsafe impl Send for Delegate {}
// SAFETY: as above.
unsafe impl Sync for Delegate {}

impl Delegate {
    fn new() -> Retained<Self> {
        let this = Self::alloc().set_ivars(());
        // SAFETY: NSObject's init, on a freshly allocated object.
        unsafe { msg_send![super(this), init] }
    }
}

/// Runs `work` on the main thread and waits for its answer, at most
/// `MAIN_WAIT` (`fallback` if it took longer).
fn on_main<T: Send + 'static>(fallback: T, work: impl FnOnce() -> T + Send + 'static) -> T {
    let (sender, answer) = mpsc::channel();
    DispatchQueue::main().exec_async(move || {
        let _ = sender.send(work());
    });
    answer.recv_timeout(MAIN_WAIT).unwrap_or(fallback)
}

/// Voices are part of every macOS Picacho runs on.
pub fn available() -> bool {
    true
}

pub fn speak(id: u64, text: &str, language: &str, rate: f32, callback: Callback) -> bool {
    let text = text.to_owned();
    let language = language.to_owned();
    DispatchQueue::main().exec_async(move || {
        with_speaker(|speaker| {
            speaker.callback = Some(callback);
            // SAFETY: AVFAudio's API, on the main thread, with valid objects.
            unsafe {
                if speaker.synthesizer.isSpeaking() || speaker.synthesizer.isPaused() {
                    speaker
                        .synthesizer
                        .stopSpeakingAtBoundary(AVSpeechBoundary::Immediate);
                }
                let utterance =
                    AVSpeechUtterance::speechUtteranceWithString(&NSString::from_str(&text));
                if !language.is_empty()
                    && let Some(voice) = AVSpeechSynthesisVoice::voiceWithLanguage(Some(
                        &NSString::from_str(&language),
                    ))
                {
                    utterance.setVoice(Some(&voice));
                }
                utterance.setRate(rate.clamp(
                    AVSpeechUtteranceMinimumSpeechRate,
                    AVSpeechUtteranceMaximumSpeechRate,
                ));
                if speaker.ids.len() >= KNOWN {
                    speaker.ids.clear();
                }
                speaker
                    .ids
                    .insert(Retained::as_ptr(&utterance) as usize, id);
                speaker.synthesizer.speakUtterance(&utterance);
            }
        });
    });
    true
}

pub fn pause() -> bool {
    on_main(false, || {
        with_speaker(|speaker| {
            // SAFETY: AVFAudio's API, on the main thread.
            unsafe {
                speaker.synthesizer.isSpeaking()
                    && !speaker.synthesizer.isPaused()
                    && speaker
                        .synthesizer
                        .pauseSpeakingAtBoundary(AVSpeechBoundary::Word)
            }
        })
    })
}

pub fn resume() -> bool {
    on_main(false, || {
        with_speaker(|speaker| {
            // SAFETY: AVFAudio's API, on the main thread.
            unsafe { speaker.synthesizer.isPaused() && speaker.synthesizer.continueSpeaking() }
        })
    })
}

pub fn stop() {
    DispatchQueue::main().exec_async(|| {
        SPEAKER.with_borrow_mut(|speaker| {
            if let Some(speaker) = speaker.as_mut() {
                // SAFETY: AVFAudio's API, on the main thread.
                unsafe {
                    if speaker.synthesizer.isSpeaking() || speaker.synthesizer.isPaused() {
                        speaker
                            .synthesizer
                            .stopSpeakingAtBoundary(AVSpeechBoundary::Immediate);
                    }
                }
            }
        });
    });
}

/// Nothing more to read: stops (a Mac has no audio session to give back).
pub fn idle() {
    stop();
}

/// A Mac's Now Playing isn't asked for: Picacho's own window has the player.
pub fn now_playing(_title: &str) {}
