//! Windows: WinRT's `SpeechRecognizer` in continuous dictation, as Windows'
//! own voice typing (Win+H) is: it needs Settings → Privacy & security →
//! Speech → Online speech recognition on (failing with `privacy`
//! otherwise), and the microphone allowed for desktop apps.
//!
//! Each session runs on a thread of its own in the multithreaded
//! apartment, which holds the recognizer until the session ends: the
//! recognizer's events (hypotheses as partial results, results as final
//! ones, completion as the end) report from WinRT's threads; `stop` asks
//! the thread to stop the session, which then completes.
use super::{kind, report};
use std::sync::Mutex;
use std::sync::mpsc;
use std::time::Duration;
use windows::Foundation::TypedEventHandler;
use windows::Globalization::Language;
use windows::Media::SpeechRecognition::{
    SpeechContinuousRecognitionCompletedEventArgs,
    SpeechContinuousRecognitionResultGeneratedEventArgs, SpeechContinuousRecognitionSession,
    SpeechRecognitionHypothesisGeneratedEventArgs, SpeechRecognitionResultStatus, SpeechRecognizer,
};
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize};
use windows::core::HSTRING;

/// `HRESULT`s that mean Windows' Speech privacy setting is off
/// (SPERR_SPEECH_PRIVACY_POLICY_NOT_ACCEPTED) or the microphone isn't
/// allowed (E_ACCESSDENIED).
const PRIVACY_DECLINED: i32 = 0x8004_5509_u32 as i32;
const ACCESS_DENIED: i32 = 0x8007_0005_u32 as i32;
/// How long the session's end is waited for after it is asked to stop.
const STOP_WAIT: Duration = Duration::from_secs(5);

/// The session listening: its id, and how its thread is asked to stop.
static LIVE: Mutex<Option<(u64, mpsc::Sender<()>)>> = Mutex::new(None);

/// COM, on this thread, for as long as it is held.
struct Apartment(bool);

impl Apartment {
    fn new() -> Self {
        // SAFETY: paired with CoUninitialize in Drop when it succeeded.
        Self(unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok())
    }
}

impl Drop for Apartment {
    fn drop(&mut self) {
        if self.0 {
            // SAFETY: CoInitializeEx succeeded on this thread.
            unsafe { CoUninitialize() };
        }
    }
}

/// Whether Windows has a dictation language to recognize.
pub fn available() -> bool {
    SpeechRecognizer::SupportedTopicLanguages()
        .and_then(|languages| languages.Size())
        .is_ok_and(|n| n > 0)
}

/// Why `e` failed, as `super::report` takes it.
fn reason(e: &windows::core::Error) -> &'static str {
    match e.code().0 {
        PRIVACY_DECLINED => "privacy",
        ACCESS_DENIED => "denied",
        _ => "failed",
    }
}

/// What a session's end says, as `super::report` takes it.
fn ended(status: SpeechRecognitionResultStatus) -> (i32, &'static str) {
    match status {
        SpeechRecognitionResultStatus::Success
        | SpeechRecognitionResultStatus::UserCanceled
        | SpeechRecognitionResultStatus::TimeoutExceeded
        | SpeechRecognitionResultStatus::PauseLimitExceeded => (kind::ENDED, ""),
        SpeechRecognitionResultStatus::TopicLanguageNotSupported
        | SpeechRecognitionResultStatus::GrammarLanguageMismatch => (kind::FAILED, "language"),
        SpeechRecognitionResultStatus::MicrophoneUnavailable => (kind::FAILED, "microphone"),
        SpeechRecognitionResultStatus::NetworkFailure => (kind::FAILED, "privacy"),
        _ => (kind::FAILED, "failed"),
    }
}

/// The recognizer for `language` (the system's where it has none for it),
/// its dictation compiled, its events reporting as session `id`.
/// A live recognizer and its session.
type Live = (SpeechRecognizer, SpeechContinuousRecognitionSession);

fn recognizer(id: u64, language: &str) -> Result<Live, &'static str> {
    let failed = |e: windows::core::Error| reason(&e);
    let recognizer = (!language.is_empty())
        .then(|| Language::CreateLanguage(&HSTRING::from(language)).ok())
        .flatten()
        .and_then(|l| SpeechRecognizer::Create(&l).ok())
        .map_or_else(SpeechRecognizer::new, Ok)
        .map_err(failed)?;
    let compiled = recognizer
        .CompileConstraintsAsync()
        .and_then(|op| op.join())
        .and_then(|c| c.Status())
        .map_err(failed)?;
    if compiled != SpeechRecognitionResultStatus::Success {
        return Err(ended(compiled).1);
    }
    listen(id, recognizer).map_err(failed)
}

/// `recognizer`'s events reporting as session `id`.
fn listen(id: u64, recognizer: SpeechRecognizer) -> windows::core::Result<Live> {
    recognizer.HypothesisGenerated(&TypedEventHandler::<
        SpeechRecognizer,
        SpeechRecognitionHypothesisGeneratedEventArgs,
    >::new(move |_, args| {
        if let Some(args) = args.as_ref() {
            let text = args.Hypothesis()?.Text()?;
            report(id, kind::PARTIAL, &text.to_string_lossy());
        }
        Ok(())
    }))?;
    let session = recognizer.ContinuousRecognitionSession()?;
    session.ResultGenerated(&TypedEventHandler::<
        SpeechContinuousRecognitionSession,
        SpeechContinuousRecognitionResultGeneratedEventArgs,
    >::new(move |_, args| {
        if let Some(args) = args.as_ref() {
            let result = args.Result()?;
            if result.Status()? == SpeechRecognitionResultStatus::Success {
                report(id, kind::FINAL, &result.Text()?.to_string_lossy());
            }
        }
        Ok(())
    }))?;
    Ok((recognizer, session))
}

pub fn start(id: u64, language: &str) -> anyhow::Result<()> {
    let language = language.to_owned();
    let (started, answer) = mpsc::channel::<Result<(), &'static str>>();
    let (stopper, asked_to_stop) = mpsc::channel::<()>();
    *LIVE.lock().unwrap_or_else(|e| e.into_inner()) = Some((id, stopper));
    crate::sys::thread::Builder::new()
        .name("dictation".into())
        .spawn(move || {
            let _apartment = Apartment::new();
            let (done, finished) = mpsc::channel::<()>();
            let begun = recognizer(id, &language).and_then(|(recognizer, session)| {
                let completed = TypedEventHandler::<
                    SpeechContinuousRecognitionSession,
                    SpeechContinuousRecognitionCompletedEventArgs,
                >::new(move |_, args| {
                    let status = args
                        .as_ref()
                        .and_then(|a| a.Status().ok())
                        .unwrap_or(SpeechRecognitionResultStatus::Unknown);
                    let (what, why) = ended(status);
                    report(id, what, why);
                    let _ = done.send(());
                    Ok(())
                });
                session
                    .Completed(&completed)
                    .and_then(|_| session.StartAsync())
                    .and_then(|op| op.join())
                    .map_err(|e| reason(&e))?;
                Ok((recognizer, session))
            });
            let (recognizer, session) = match begun {
                Ok(live) => live,
                Err(why) => {
                    let _ = started.send(Err(why));
                    return;
                }
            };
            let _ = started.send(Ok(()));
            // Until asked to stop (or the stopper is gone), or the session
            // ends by itself.
            loop {
                match asked_to_stop.recv_timeout(Duration::from_millis(200)) {
                    Ok(()) | Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    Err(mpsc::RecvTimeoutError::Timeout) => {
                        if finished.try_recv().is_ok() {
                            // Ended by itself: let go of the recognizer
                            // (its audio and model) now, as when stopped.
                            let _ = recognizer.Close();
                            return;
                        }
                    }
                }
            }
            if session.StopAsync().and_then(|a| a.join()).is_err() {
                let _ = session.CancelAsync().and_then(|a| a.join());
            }
            let _ = finished.recv_timeout(STOP_WAIT);
            let _ = recognizer.Close();
        })?;
    match answer.recv_timeout(Duration::from_secs(30)) {
        Ok(Ok(())) => Ok(()),
        Ok(Err(why)) => {
            stop(id);
            Err(anyhow::anyhow!(
                super::failure(why).unwrap_or_else(|| t!("dictation-failed").to_owned())
            ))
        }
        Err(_) => {
            stop(id);
            Err(anyhow::anyhow!(t!("dictation-failed")))
        }
    }
}

pub fn stop(id: u64) {
    let mut live = LIVE.lock().unwrap_or_else(|e| e.into_inner());
    if live.as_ref().is_some_and(|(l, _)| *l == id)
        && let Some((_, stopper)) = live.take()
    {
        let _ = stopper.send(());
    }
}
