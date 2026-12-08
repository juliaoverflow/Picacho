//! Voice dictation: speaking a message into the composer with the system's
//! own speech recognition.
//!
//! - macOS: the system's Dictation (`Way::System`): Picacho asks AppKit to
//!   start it (`startDictation:`), and macOS types what is said into the
//!   focused field through the text input every field already takes
//!   (GPUI's `NSTextInputClient`), with its own window and stop button.
//! - iOS: `SFSpeechRecognizer` on the device only (`packaging/apple/
//!   dictation.swift`), from the microphone through `AVAudioEngine`.
//! - Android: `SpeechRecognizer` (`Dictation.java`): the on-device
//!   recognizer where the phone has one (Android 12 and later), else the
//!   system's recognizer, asked to keep to the device.
//! - Windows: WinRT's `SpeechRecognizer` in continuous dictation
//!   (`windows.rs`), as Windows' own voice typing is, under its Speech
//!   privacy setting.
//!
//! Linux and the BSDs have no system speech recognition, so they offer
//! none (`way` is `None`).
//!
//! A `Session` (`Way::Session`) listens until stopped (or `LONGEST`), and
//! tells its hearer what it heard: words still being recognized
//! (`Heard::Partial`, shown and replaced), words settled (`Heard::Final`,
//! typed at the caret), and its end. One session listens at a time: the
//! systems have one microphone and one recognizer. What is heard is
//! cleaned (`clean`: one line, no control or direction characters, at most
//! `HEARD_CHARS`) before anyone sees it, and events of a session already
//! stopped are dropped.
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[cfg(target_os = "ios")]
mod apple;
#[cfg(windows)]
mod windows;

/// The most of one result kept, in characters.
pub const HEARD_CHARS: usize = 2000;
/// The longest a session listens before it stops by itself.
pub const LONGEST: Duration = Duration::from_secs(10 * 60);

/// What a session heard.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Heard {
    /// Words still being recognized: shown, and replaced by what follows.
    Partial(String),
    /// Words settled: typed where the caret is.
    Final(String),
    /// It stopped listening; why, where it failed.
    Ended(Option<String>),
}

/// How this system offers dictation (Linux and the BSDs: neither).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub enum Way {
    /// The system's own Dictation, which types into the focused field.
    System,
    /// A `Session` of Picacho's, whose words the composer types.
    Session,
}

/// `kind`s the platforms report (dictation.swift, Dictation.java,
/// windows.rs).
#[cfg_attr(
    not(any(target_os = "ios", target_os = "android", windows, test)),
    allow(dead_code)
)]
pub(crate) mod kind {
    pub const PARTIAL: i32 = 1;
    pub const FINAL: i32 = 2;
    pub const ENDED: i32 = 3;
    /// Failed: the text is why ("denied", "language", "microphone",
    /// "privacy", "busy", or anything else for "failed").
    pub const FAILED: i32 = 4;
}

/// How long what `way` found is kept: the composer asks as it draws, and
/// asking goes to the system (JNI on Android, WinRT on Windows).
const WAY_KEPT: Duration = Duration::from_secs(30);

/// How dictation is offered here, if it is; asked of the system at most
/// every `WAY_KEPT`.
pub fn way() -> Option<Way> {
    use std::time::Instant;
    static KNOWN: Mutex<Option<(Option<Way>, Instant)>> = Mutex::new(None);
    let mut known = KNOWN.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((way, at)) = *known
        && at.elapsed() < WAY_KEPT
    {
        return way;
    }
    let way = system_way();
    *known = Some((way, Instant::now()));
    way
}

fn system_way() -> Option<Way> {
    #[cfg(target_os = "macos")]
    return Some(Way::System);
    #[cfg(target_os = "ios")]
    return apple::available().then_some(Way::Session);
    #[cfg(target_os = "android")]
    return crate::android::dictation_available().then_some(Way::Session);
    #[cfg(windows)]
    return windows::available().then_some(Way::Session);
    #[allow(unreachable_code)]
    None
}

/// Starts the system's own Dictation into the focused field (macOS); false
/// where it couldn't be asked. On the main thread.
pub fn start_system() -> bool {
    #[cfg(target_os = "macos")]
    {
        use objc2::sel;
        use objc2_app_kit::NSApplication;
        let Some(main) = objc2::MainThreadMarker::new() else {
            return false;
        };
        let app = NSApplication::sharedApplication(main);
        // Sent along the responder chain, as Edit → Start Dictation is.
        // SAFETY: an action message with no sender, on the main thread.
        return unsafe { app.sendAction_to_from(sel!(startDictation:), None, None) };
    }
    #[allow(unreachable_code)]
    false
}

/// Where a session's events go, from any thread.
type Hearer = Arc<dyn Fn(Heard) + Send + Sync>;

/// The session listening, if one is.
static CURRENT: Mutex<Option<(u64, Hearer)>> = Mutex::new(None);
static NEXT: AtomicU64 = AtomicU64::new(0);

fn current() -> std::sync::MutexGuard<'static, Option<(u64, Hearer)>> {
    CURRENT.lock().unwrap_or_else(|e| e.into_inner())
}

/// What a platform reports of session `id`: its `kind` and text.
#[cfg_attr(
    not(any(target_os = "ios", target_os = "android", windows, test)),
    allow(dead_code)
)]
pub(crate) fn report(id: u64, what: i32, text: &str) {
    let hearer = {
        let mut current = current();
        let Some((listening, hearer)) = current.as_ref() else {
            return;
        };
        if *listening != id {
            return;
        }
        let hearer = hearer.clone();
        if matches!(what, kind::ENDED | kind::FAILED) {
            // Nothing more of it is heard.
            *current = None;
        }
        hearer
    };
    let heard = match what {
        kind::PARTIAL => Heard::Partial(clean(text)),
        kind::FINAL => {
            let text = clean(text);
            if text.is_empty() {
                return;
            }
            Heard::Final(text)
        }
        kind::ENDED => Heard::Ended(None),
        kind::FAILED => Heard::Ended(failure(text)),
        _ => return,
    };
    hearer(heard);
}

/// Why a session failed, as the composer says it (`None`: it only heard
/// nothing).
fn failure(reason: &str) -> Option<String> {
    Some(match reason {
        "silence" => return None,
        "denied" => t!("dictation-denied").to_owned(),
        "language" => t!("dictation-language").to_owned(),
        "microphone" => t!("dictation-microphone").to_owned(),
        "privacy" => t!("dictation-privacy").to_owned(),
        "busy" => t!("dictation-busy").to_owned(),
        _ => t!("dictation-failed").to_owned(),
    })
}

/// A session listening (`Way::Session`). Dropping it stops listening, and
/// nothing more is heard of it.
pub struct Session {
    id: u64,
}

impl Session {
    /// Starts listening for `language` (a BCP 47 tag; `None` for the
    /// system's), in place of any session listening; what is heard goes to
    /// `hearer`, from any thread.
    pub fn start(
        language: Option<&str>,
        hearer: impl Fn(Heard) + Send + Sync + 'static,
    ) -> anyhow::Result<Self> {
        let language = language
            .and_then(super::script::language_tag)
            .unwrap_or_default();
        Self::start_with(hearer, |id| backend_start(id, &language))
    }

    /// `start`, with `begin` starting the platform's recognizer for the id.
    fn start_with(
        hearer: impl Fn(Heard) + Send + Sync + 'static,
        begin: impl FnOnce(u64) -> anyhow::Result<()>,
    ) -> anyhow::Result<Self> {
        let id = NEXT.fetch_add(1, Ordering::Relaxed) + 1;
        let replaced = current().replace((id, Arc::new(hearer)));
        if let Some((old, hearer)) = replaced {
            backend_stop(old);
            hearer(Heard::Ended(None));
        }
        if let Err(e) = begin(id) {
            let mut current = current();
            if current.as_ref().is_some_and(|(c, _)| *c == id) {
                *current = None;
            }
            return Err(e);
        }
        Ok(Self { id })
    }

    /// Stops listening: what was being said is still settled and heard,
    /// then `Heard::Ended`.
    pub fn stop(&self) {
        if current().as_ref().is_some_and(|(c, _)| *c == self.id) {
            backend_stop(self.id);
        }
    }

    /// A session for the window's tests: nothing listens, and dropping it
    /// stops nothing.
    #[cfg(test)]
    pub fn for_tests() -> Self {
        Self {
            id: NEXT.fetch_add(1, Ordering::Relaxed) + 1,
        }
    }

    /// Whether it is still the session listening.
    #[cfg(test)]
    pub fn listening(&self) -> bool {
        current().as_ref().is_some_and(|(c, _)| *c == self.id)
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let mut current = current();
        if current.as_ref().is_some_and(|(c, _)| *c == self.id) {
            *current = None;
            drop(current);
            backend_stop(self.id);
        }
    }
}

fn backend_start(id: u64, language: &str) -> anyhow::Result<()> {
    #[cfg(target_os = "ios")]
    return apple::start(id, language);
    #[cfg(target_os = "android")]
    return if crate::android::dictation_start(id, language) {
        Ok(())
    } else {
        Err(anyhow::anyhow!(t!("dictation-failed")))
    };
    #[cfg(windows)]
    return windows::start(id, language);
    #[allow(unreachable_code)]
    {
        let _ = (id, language);
        Err(anyhow::anyhow!(t!("dictation-unavailable")))
    }
}

fn backend_stop(id: u64) {
    #[cfg(target_os = "ios")]
    apple::stop(id);
    #[cfg(target_os = "android")]
    crate::android::dictation_stop(id);
    #[cfg(windows)]
    windows::stop(id);
    let _ = id;
}

/// `text` as heard, fit to type: one line, without control, invisible or
/// direction characters, whitespace single spaces, at most `HEARD_CHARS`.
pub fn clean(text: &str) -> String {
    let mut out = String::with_capacity(text.len().min(HEARD_CHARS * 4));
    let mut space = false;
    let mut count = 0;
    for c in text.chars() {
        if count >= HEARD_CHARS {
            break;
        }
        if c.is_whitespace() {
            space = !out.is_empty();
            continue;
        }
        if c.is_control()
            || matches!(
                c as u32,
                0x061C | 0x200B..=0x200F | 0x202A..=0x202E | 0x2060..=0x206F | 0xFEFF
            )
        {
            continue;
        }
        if std::mem::take(&mut space) {
            if count + 2 > HEARD_CHARS {
                break;
            }
            out.push(' ');
            count += 1;
        }
        out.push(c);
        count += 1;
    }
    out
}

/// Whether `c` belongs to a script written without spaces between words.
fn unspaced(c: char) -> bool {
    matches!(c as u32,
        0x0E00..=0x0EFF // Thai, Lao
        | 0x1000..=0x109F // Burmese
        | 0x1780..=0x17FF // Khmer
        | 0x3000..=0x30FF // CJK punctuation, Hiragana, Katakana
        | 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF // Han
        | 0xFF00..=0xFFEF) // full-width forms
}

/// `heard` as typed after `before` (the character before the caret, if
/// any): a space between it and what was written, unless the caret is at a
/// line's start, after a space or an opening bracket, or either side is a
/// script written without spaces, or what's heard starts with punctuation
/// that follows a word.
pub fn spaced(before: Option<char>, heard: &str) -> String {
    let Some(first) = heard.chars().next() else {
        return String::new();
    };
    let needs = before.is_some_and(|b| {
        !b.is_whitespace()
            && !matches!(
                b,
                '(' | '[' | '{' | '"' | '\'' | '“' | '‘' | '«' | '¿' | '¡' | '/'
            )
            && !unspaced(b)
            && !unspaced(first)
            && !matches!(
                first,
                '.' | ',' | ';' | ':' | '!' | '?' | ')' | ']' | '}' | '…'
            )
    });
    if needs {
        format!(" {heard}")
    } else {
        heard.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    /// The tests share `CURRENT`: one at a time.
    fn serial() -> std::sync::MutexGuard<'static, ()> {
        static SERIAL: Mutex<()> = Mutex::new(());
        SERIAL.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn session() -> (Session, mpsc::Receiver<Heard>) {
        let (sender, heard) = mpsc::channel();
        let sender = Mutex::new(sender);
        let session = Session::start_with(
            move |h| {
                let _ = sender.lock().unwrap().send(h);
            },
            |_| Ok(()),
        )
        .unwrap();
        (session, heard)
    }

    #[test]
    fn what_is_heard_goes_to_the_session_listening_cleaned() {
        let _serial = serial();
        let (session, heard) = session();
        assert!(session.listening());
        report(session.id, kind::PARTIAL, "hello\u{202E} wor");
        report(session.id, kind::FINAL, " hello\n world\u{0007} ");
        report(session.id, kind::FINAL, "   ");
        report(session.id + 99, kind::FINAL, "not ours");
        report(session.id, kind::ENDED, "");
        report(session.id, kind::FINAL, "after its end");
        let all: Vec<Heard> = heard.try_iter().collect();
        assert_eq!(
            all,
            [
                Heard::Partial("hello wor".into()),
                Heard::Final("hello world".into()),
                Heard::Ended(None),
            ]
        );
        assert!(!session.listening());
    }

    #[test]
    fn a_new_session_ends_the_one_before() {
        let _serial = serial();
        let (first, first_heard) = session();
        let (second, second_heard) = session();
        assert_eq!(first_heard.try_recv(), Ok(Heard::Ended(None)));
        assert!(!first.listening() && second.listening());
        report(first.id, kind::FINAL, "late");
        report(second.id, kind::FINAL, "now");
        assert!(first_heard.try_recv().is_err());
        assert_eq!(second_heard.try_recv(), Ok(Heard::Final("now".into())));
        // Dropping the old one leaves the new one listening.
        drop(first);
        assert!(second.listening());
        drop(second);
        assert!(current().is_none());
    }

    #[test]
    fn failures_say_why_and_silence_is_no_failure() {
        let _serial = serial();
        crate::i18n::in_language("en", || {
            let (denied, heard) = session();
            report(denied.id, kind::FAILED, "denied");
            match heard.try_recv() {
                Ok(Heard::Ended(Some(why))) => assert_eq!(why, t!("dictation-denied")),
                other => panic!("{other:?}"),
            }
            let (session, heard) = session();
            report(session.id, kind::FAILED, "silence");
            assert_eq!(heard.try_recv(), Ok(Heard::Ended(None)));
        });
    }

    #[test]
    fn a_recognizer_that_cant_start_leaves_none_listening() {
        let _serial = serial();
        let failed = Session::start_with(|_| {}, |_| Err(anyhow::anyhow!("no microphone")));
        assert!(failed.is_err());
        assert!(current().is_none());
    }

    #[test]
    fn heard_text_is_bounded() {
        let long = "word ".repeat(HEARD_CHARS);
        let kept = clean(&long).chars().count();
        assert!((HEARD_CHARS - 5..=HEARD_CHARS).contains(&kept), "{kept}");
        assert!(!clean(&long).ends_with(' '));
        let unbroken = "a".repeat(HEARD_CHARS * 2);
        assert_eq!(clean(&unbroken).chars().count(), HEARD_CHARS);
        assert_eq!(clean("\u{200B}a\tb\r\nc"), "a b c");
    }

    #[test]
    fn dictated_words_are_spaced_from_what_was_written() {
        assert_eq!(spaced(None, "Hello"), "Hello");
        assert_eq!(spaced(Some('o'), "world"), " world");
        assert_eq!(spaced(Some(' '), "world"), "world");
        assert_eq!(spaced(Some('\n'), "Dear Ana"), "Dear Ana");
        assert_eq!(spaced(Some('('), "see"), "see");
        assert_eq!(spaced(Some('d'), ", then"), ", then");
        assert_eq!(spaced(Some('す'), "明日"), "明日");
        assert_eq!(spaced(Some('a'), "明日"), "明日");
        assert_eq!(spaced(Some('a'), ""), "");
    }
}
