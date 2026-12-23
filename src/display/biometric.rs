//! Unlocking with the body (or the system's own sign-in) rather than the
//! app's passcode, for the app lock:
//!
//! - macOS and iOS: Touch ID, Face ID or Optic ID (LocalAuthentication);
//! - Android 10 and later: the phone's fingerprint or face unlock
//!   (`android.hardware.biometrics`, through the Java side);
//! - Windows 10 and later: Windows Hello (`UserConsentVerifier`, its prompt
//!   owned by Picacho's window), which may be a face, a fingerprint or the
//!   Windows Hello PIN (`windows_hello`);
//! - Linux and FreeBSD: an enrolled fingerprint, read through fprintd over
//!   the system bus (`fprintd`), or, where there is none, the desktop's own
//!   authentication dialog through polkit, for Picacho's
//!   `tech.pinal.picacho.unlock` action (`polkit`, installed from
//!   `packaging/linux/tech.pinal.picacho.policy`).
//!
//! Elsewhere there is none, and the lock asks for its passcode.
//!
//! The system draws and runs its own prompt, except for fprintd, which has
//! no interface: the lock screen says what the reader wants (`Prompt::status`).
//! The answer arrives on another thread, through `Prompt::answer`. Dropping
//! `Prompt::cancel` takes a prompt away (the
//! passcode unlocked, or the lock screen left the front) where the system
//! allows it, releasing the fingerprint reader for other apps.
//!
//! `available` may ask other processes (D-Bus, WinRT) and wait for them:
//! call it off the UI thread unless `QUICK`.
use futures::channel::{mpsc, oneshot};

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
mod fprintd;
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
mod polkit;
#[cfg(any(windows, test))]
mod windows_hello;

/// Whether `available` answers at once (an in-process query), so the lock
/// screen can know before it is first drawn; otherwise it is asked off the
/// UI thread and the answer arrives a moment later.
pub const QUICK: bool = cfg!(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "android"
));

/// How long a status message for the lock screen may be, in bytes.
const MAX_MESSAGE: usize = 240;

/// The kind of unlocking this device has, enrolled and ready.
// Each system constructs only its own kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Biometry {
    #[cfg_attr(not(any(target_os = "macos", target_os = "ios")), allow(dead_code))]
    TouchId,
    #[cfg_attr(not(any(target_os = "macos", target_os = "ios")), allow(dead_code))]
    FaceId,
    #[cfg_attr(not(any(target_os = "macos", target_os = "ios")), allow(dead_code))]
    OpticId,
    /// Android's: a fingerprint or the face, whichever the phone has.
    #[cfg_attr(not(target_os = "android"), allow(dead_code))]
    Android,
    /// Windows Hello: the face, a fingerprint or its PIN, as set up.
    #[cfg_attr(not(windows), allow(dead_code))]
    WindowsHello,
    /// A fingerprint enrolled with fprintd (Linux, FreeBSD).
    #[cfg_attr(not(any(target_os = "linux", target_os = "freebsd")), allow(dead_code))]
    Fingerprint,
    /// The desktop's authentication dialog, through polkit: the account's
    /// password, or whatever its sign-in accepts (a fingerprint, a smart
    /// card).
    #[cfg_attr(not(any(target_os = "linux", target_os = "freebsd")), allow(dead_code))]
    System,
}

impl Biometry {
    /// What Settings and the lock screen call it.
    pub fn label(self) -> &'static str {
        match self {
            Self::TouchId => t!("biometric-touch-id"),
            Self::FaceId => t!("biometric-face-id"),
            Self::OpticId => t!("biometric-optic-id"),
            Self::Android => t!("biometric-fingerprint-or-face"),
            Self::WindowsHello => t!("biometric-windows-hello"),
            Self::Fingerprint => t!("biometric-fingerprint"),
            Self::System => t!("biometric-system-authentication"),
        }
    }
    /// The label at the start of a sentence or on a button.
    pub fn title(self) -> &'static str {
        match self {
            Self::Android => t!("biometric-fingerprint-or-face-2"),
            Self::Fingerprint => t!("biometric-fingerprint-2"),
            Self::System => t!("biometric-system-authentication-2"),
            other => other.label(),
        }
    }
    pub fn icon(self) -> &'static str {
        match self {
            Self::TouchId | Self::Android | Self::Fingerprint => "fingerprint",
            Self::FaceId | Self::OpticId => "face-id",
            Self::WindowsHello | Self::System => "lock",
        }
    }
    /// The name kept with the lock's settings, so turning it on for one
    /// kind doesn't turn on another found later (a Linux computer whose
    /// fingerprints were removed falls back to its password dialog).
    pub fn id(self) -> &'static str {
        match self {
            Self::TouchId => "touch-id",
            Self::FaceId => "face-id",
            Self::OpticId => "optic-id",
            Self::Android => "android",
            Self::WindowsHello => "windows-hello",
            Self::Fingerprint => "fingerprint",
            Self::System => "system",
        }
    }
    /// Whether the system draws the prompt (and so takes the front from
    /// Picacho's window while it is up). fprintd has no interface: the lock
    /// screen shows what it says, and the prompt ends when the window
    /// leaves the front.
    pub fn draws_prompt(self) -> bool {
        !matches!(self, Self::Fingerprint)
    }
}

/// How asking ended, when it didn't unlock.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    /// The person cancelled, chose the passcode, or the system took the
    /// prompt away (another app came forward): nothing to report.
    Cancelled,
    /// It couldn't be used (too many tries, no longer enrolled); why.
    Failed(String),
}

pub type Answer = Result<(), Failure>;

/// The window a prompt belongs to, where the system can tie it to one
/// (Windows Hello's dialog is owned by it, rather than opening behind it).
#[derive(Clone, Copy, Debug, Default)]
pub struct Parent {
    #[cfg(windows)]
    hwnd: Option<isize>,
}

impl Parent {
    pub fn of(window: &gpui::Window) -> Self {
        #[cfg(windows)]
        {
            use raw_window_handle::{HasWindowHandle, RawWindowHandle};
            let hwnd = match HasWindowHandle::window_handle(window).map(|h| h.as_raw()) {
                Ok(RawWindowHandle::Win32(handle)) => Some(handle.hwnd.get()),
                _ => None,
            };
            Self { hwnd }
        }
        #[cfg(not(windows))]
        {
            let _ = window;
            Self::default()
        }
    }
}

/// Takes a prompt away when dropped.
pub struct Cancel(Option<oneshot::Sender<()>>);

impl Drop for Cancel {
    fn drop(&mut self) {
        if let Some(tx) = self.0.take() {
            let _ = tx.send(());
        }
    }
}

/// A prompt that is up.
pub struct Prompt {
    /// How it ended; exactly one answer (a dropped sender counts as
    /// cancelled).
    pub answer: oneshot::Receiver<Answer>,
    /// What the lock screen should say meanwhile, for prompts the system
    /// doesn't draw (fprintd's "touch the reader", "try again"). Bounded:
    /// messages the screen hasn't taken yet are dropped, not queued.
    pub status: mpsc::Receiver<String>,
    pub cancel: Cancel,
}

/// The sending halves a platform's prompt works with.
pub(crate) struct Asking {
    answer: Option<oneshot::Sender<Answer>>,
    status: mpsc::Sender<String>,
    cancelled: Option<oneshot::Receiver<()>>,
}

// Not every platform reports status or watches for cancelling.
#[allow(dead_code)]
impl Asking {
    /// Sends the answer (only the first counts).
    pub(crate) fn answer(&mut self, answer: Answer) {
        if let Some(tx) = self.answer.take() {
            let _ = tx.send(answer);
        }
    }
    /// Tells the lock screen what to say; dropped when it hasn't taken the
    /// last one yet, or is gone.
    pub(crate) fn status(&mut self, message: &str) {
        let _ = self.status.try_send(tidy(message));
    }
    /// The future that resolves once the prompt is to be taken away (also
    /// when its `Cancel` is dropped). Taken once.
    pub(crate) fn cancelled(&mut self) -> impl std::future::Future<Output = ()> + use<> {
        let rx = self.cancelled.take();
        async move {
            if let Some(rx) = rx {
                // Sent or dropped: either way, the prompt is to go.
                let _ = rx.await;
            } else {
                futures::future::pending::<()>().await;
            }
        }
    }
}

/// Text from another process (a D-Bus error's message, a system's
/// description), made fit for the lock screen: one line, no control
/// characters, bounded in length.
pub(crate) fn tidy(message: &str) -> String {
    let mut out = String::with_capacity(message.len().min(MAX_MESSAGE));
    let mut space = false;
    for c in message.trim().chars() {
        let c = if c.is_control() || c.is_whitespace() {
            ' '
        } else {
            c
        };
        // Bidirectional overrides and isolates could reorder what follows.
        if matches!(c, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}') {
            continue;
        }
        if c == ' ' {
            if space || out.is_empty() {
                continue;
            }
            space = true;
        } else {
            space = false;
        }
        if out.len() + c.len_utf8() > MAX_MESSAGE {
            out.push('…');
            break;
        }
        out.push(c);
    }
    out.trim_end().to_owned()
}

/// The unlocking this device can do now, if any. May wait on other
/// processes (see `QUICK`).
pub fn available() -> Option<Biometry> {
    // Unit tests don't use this computer's readers or ask its daemons.
    if cfg!(test) {
        return None;
    }
    platform::available()
}

/// Asks the system to check the person with `kind` (what `available`
/// found, and the lock's settings allow), saying why (`reason`), over
/// `parent` where the system ties prompts to windows.
pub fn authenticate(kind: Biometry, reason: &str, parent: Parent) -> Prompt {
    let (answer_tx, answer) = oneshot::channel();
    let (status_tx, status) = mpsc::channel(2);
    let (cancel_tx, cancelled) = oneshot::channel();
    let asking = Asking {
        answer: Some(answer_tx),
        status: status_tx,
        cancelled: Some(cancelled),
    };
    platform::authenticate(kind, reason, parent, asking);
    Prompt {
        answer,
        status,
        cancel: Cancel(Some(cancel_tx)),
    }
}

/// The passcode unlocked: tries the reader refused count again from zero.
pub fn passcode_used() {
    platform::restore_misses(0);
}

/// Fingerprints not recognized in a row, where Picacho counts them itself
/// (fprintd; the other systems lock their readers out themselves), for
/// keeping across restarts.
pub fn misses() -> u32 {
    platform::misses()
}

/// The count `misses` kept, as Picacho starts.
pub fn restore_misses(misses: u32) {
    platform::restore_misses(misses);
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
mod platform {
    use super::{Answer, Asking, Biometry, Failure, Parent};
    use block2::RcBlock;
    use objc2::runtime::Bool;
    use objc2_foundation::{NSError, NSString};
    use objc2_local_authentication::{LABiometryType, LAContext, LAPolicy};
    use std::sync::Mutex;

    // LAError's codes for a prompt that ended without a failure to report:
    // the person cancelled (-2) or chose the fallback (-3), the system
    // (-4) or the app (-9) took it away.
    const CANCELLED: [isize; 4] = [-2, -3, -4, -9];

    pub fn available() -> Option<Biometry> {
        // Safety: a new context, asked on this thread; nothing else holds it.
        unsafe {
            let context = LAContext::new();
            context
                .canEvaluatePolicy_error(LAPolicy::DeviceOwnerAuthenticationWithBiometrics)
                .ok()?;
            match context.biometryType() {
                LABiometryType::TouchID => Some(Biometry::TouchId),
                LABiometryType::FaceID => Some(Biometry::FaceId),
                LABiometryType::OpticID => Some(Biometry::OpticId),
                _ => None,
            }
        }
    }

    pub fn misses() -> u32 {
        0
    }

    pub fn restore_misses(_: u32) {}

    pub fn authenticate(_kind: Biometry, reason: &str, _parent: Parent, asking: Asking) {
        let asking = Mutex::new(asking);
        // Safety: LocalAuthentication calls the reply once, on a queue of
        // its own; the block only touches what it owns. The context is
        // kept alive by the block until then.
        unsafe {
            let context = LAContext::new();
            // No "Enter Password" button: the lock screen's own passcode
            // field is the fallback, and the system's password isn't the
            // app's passcode.
            context.setLocalizedFallbackTitle(Some(&NSString::from_str("")));
            let kept = context.clone();
            let reply = RcBlock::new(move |ok: Bool, error: *mut NSError| {
                let _ = &kept;
                let answer: Answer = if ok.as_bool() {
                    Ok(())
                } else if error.is_null() {
                    Err(Failure::Cancelled)
                } else {
                    let error = &*error;
                    if CANCELLED.contains(&error.code()) {
                        Err(Failure::Cancelled)
                    } else {
                        Err(Failure::Failed(super::tidy(
                            &error.localizedDescription().to_string(),
                        )))
                    }
                };
                asking
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .answer(answer);
            });
            context.evaluatePolicy_localizedReason_reply(
                LAPolicy::DeviceOwnerAuthenticationWithBiometrics,
                &NSString::from_str(reason),
                &reply,
            );
        }
    }
}

#[cfg(target_os = "android")]
mod platform {
    use super::{Asking, Biometry, Failure, Parent};

    pub fn available() -> Option<Biometry> {
        crate::android::biometrics_available().then_some(Biometry::Android)
    }

    pub fn misses() -> u32 {
        0
    }

    pub fn restore_misses(_: u32) {}

    pub fn authenticate(_kind: Biometry, reason: &str, _parent: Parent, mut asking: Asking) {
        let reason = reason.to_owned();
        // The Java side answers on its UI thread; this one waits for it.
        let _ = crate::sys::thread::Builder::new()
            .name("biometrics".into())
            .spawn(move || {
                let answer = crate::android::authenticate_biometrics(&reason);
                // Android's own words, made fit for the lock screen.
                asking.answer(answer.map_err(|failure| match failure {
                    Failure::Failed(why) => Failure::Failed(super::tidy(&why)),
                    cancelled => cancelled,
                }));
            });
    }
}

#[cfg(windows)]
mod platform {
    pub use super::windows_hello::{authenticate, available};

    pub fn misses() -> u32 {
        0
    }

    pub fn restore_misses(_: u32) {}
}

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
mod platform {
    use super::{Asking, Biometry, Failure, Parent, fprintd, polkit};

    /// A fingerprint where one is enrolled (the body, as on other
    /// systems); else the desktop's authentication dialog, where Picacho's
    /// polkit action is installed and asks to authenticate.
    pub fn available() -> Option<Biometry> {
        if fprintd::available() {
            return Some(Biometry::Fingerprint);
        }
        polkit::available().then_some(Biometry::System)
    }

    pub fn misses() -> u32 {
        fprintd::misses()
    }

    pub fn restore_misses(misses: u32) {
        fprintd::restore_misses(misses);
    }

    pub fn authenticate(kind: Biometry, reason: &str, _parent: Parent, asking: Asking) {
        // Only the kind the lock screen offered (and Settings turned on):
        // never the password dialog in place of a fingerprint. polkit's
        // dialog says why itself (the action's message).
        let _ = reason;
        let spawned = crate::sys::thread::Builder::new()
            .name("biometrics".into())
            .spawn(move || {
                let mut asking = asking;
                match kind {
                    Biometry::Fingerprint => fprintd::authenticate(&mut asking),
                    Biometry::System => polkit::authenticate(&mut asking),
                    _ => asking.answer(Err(Failure::Failed(
                        t!("biometric-this-computer-has-no-biometrics-picacho").into(),
                    ))),
                }
            });
        // Its `Asking` went with the closure: the dropped answer reads as
        // cancelled, and the passcode field takes over.
        if let Err(e) = spawned {
            eprintln!("Picacho: couldn't start the biometric prompt: {e}");
        }
    }
}

#[cfg(not(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "android",
    target_os = "linux",
    target_os = "freebsd",
    windows
)))]
mod platform {
    use super::{Asking, Biometry, Failure, Parent};

    pub fn available() -> Option<Biometry> {
        None
    }

    pub fn misses() -> u32 {
        0
    }

    pub fn restore_misses(_: u32) {}

    pub fn authenticate(_kind: Biometry, _reason: &str, _parent: Parent, mut asking: Asking) {
        asking.answer(Err(Failure::Failed(
            t!("biometric-this-computer-has-no-biometrics-picacho").into(),
        )));
    }
}

/// A private message bus of its own (`dbus-daemon`) for the D-Bus
/// backends' tests, with mock services on it: never the computer's.
#[cfg(all(test, any(target_os = "linux", target_os = "freebsd")))]
pub(crate) mod testbus {
    use std::io::{BufRead, BufReader};
    use std::process::{Child, Command, Stdio};

    pub struct PrivateBus {
        child: Child,
        pub address: String,
    }

    impl PrivateBus {
        /// Starts one, or `None` (the test is skipped) without dbus-daemon.
        pub fn start() -> Option<Self> {
            let mut child = Command::new("dbus-daemon")
                .args(["--session", "--nofork", "--nopidfile", "--print-address=1"])
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|e| eprintln!("skipped: no dbus-daemon ({e})"))
                .ok()?;
            let mut line = String::new();
            let read = child
                .stdout
                .take()
                .map(|out| BufReader::new(out).read_line(&mut line));
            let address = line.trim().to_owned();
            if !matches!(read, Some(Ok(n)) if n > 0) || address.is_empty() {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
            Some(Self { child, address })
        }

        pub fn connect(
            &self,
        ) -> impl std::future::Future<Output = zbus::Result<zbus::Connection>> + use<> {
            let address = self.address.clone();
            async move {
                zbus::connection::Builder::address(address.as_str())?
                    .build()
                    .await
            }
        }
    }

    impl Drop for PrivateBus {
        fn drop(&mut self) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

#[cfg(all(test, any(target_os = "linux", target_os = "freebsd")))]
pub(crate) fn test_asking() -> (
    Asking,
    oneshot::Receiver<Answer>,
    mpsc::Receiver<String>,
    Cancel,
) {
    let (answer_tx, answer) = oneshot::channel();
    let (status_tx, status) = mpsc::channel(8);
    let (cancel_tx, cancelled) = oneshot::channel();
    (
        Asking {
            answer: Some(answer_tx),
            status: status_tx,
            cancelled: Some(cancelled),
        },
        answer,
        status,
        Cancel(Some(cancel_tx)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::future::Future;

    #[test]
    fn tidy_keeps_one_bounded_line() {
        assert_eq!(tidy("  The reader\nis   busy.\t"), "The reader is busy.");
        assert_eq!(tidy("a\u{202E}b\u{2066}c"), "abc");
        assert_eq!(tidy("\u{7}bell"), "bell");
        let long = "é".repeat(500);
        let short = tidy(&long);
        assert!(short.len() <= MAX_MESSAGE + '…'.len_utf8());
        assert!(short.ends_with('…'));
        assert_eq!(tidy(""), "");
    }

    #[test]
    fn each_kind_has_its_own_id() {
        let all = [
            Biometry::TouchId,
            Biometry::FaceId,
            Biometry::OpticId,
            Biometry::Android,
            Biometry::WindowsHello,
            Biometry::Fingerprint,
            Biometry::System,
        ];
        let mut ids: Vec<_> = all.iter().map(|b| b.id()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), all.len());
        assert!(!Biometry::Fingerprint.draws_prompt());
        assert!(Biometry::WindowsHello.draws_prompt());
        assert!(Biometry::System.draws_prompt());
    }

    #[test]
    fn dropping_cancel_takes_the_prompt_away() {
        let (answer_tx, _answer) = oneshot::channel();
        let (status, _status) = mpsc::channel(2);
        let (cancel_tx, cancelled) = oneshot::channel();
        let mut asking = Asking {
            answer: Some(answer_tx),
            status,
            cancelled: Some(cancelled),
        };
        let mut waiting = Box::pin(asking.cancelled());
        let waker = futures::task::noop_waker();
        let mut context = std::task::Context::from_waker(&waker);
        assert!(waiting.as_mut().poll(&mut context).is_pending());
        drop(Cancel(Some(cancel_tx)));
        assert!(waiting.as_mut().poll(&mut context).is_ready());
        // Taken once: a second wait never ends by itself.
        let mut again = Box::pin(asking.cancelled());
        assert!(again.as_mut().poll(&mut context).is_pending());
    }

    #[test]
    fn status_is_bounded_and_answer_counts_once() {
        let (answer_tx, mut answer) = oneshot::channel();
        let (status_tx, mut status) = mpsc::channel(2);
        let mut asking = Asking {
            answer: Some(answer_tx),
            status: status_tx,
            cancelled: None,
        };
        for _ in 0..100 {
            asking.status("Touch the reader");
        }
        let mut taken = 0;
        while status.try_recv().is_ok() {
            taken += 1;
        }
        // The channel's buffer, plus one slot for its sender.
        assert!(taken <= 3, "{taken}");
        asking.answer(Ok(()));
        asking.answer(Err(Failure::Cancelled));
        assert_eq!(answer.try_recv(), Ok(Some(Ok(()))));
    }
}
