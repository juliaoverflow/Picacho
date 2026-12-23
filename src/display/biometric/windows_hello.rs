//! Windows Hello (Windows 10 and later): `UserConsentVerifier`, which
//! checks the person at the computer with whatever Windows Hello has set
//! up (the face, a fingerprint, or its PIN, which stays on this device).
//!
//! The prompt is owned by Picacho's window
//! (`IUserConsentVerifierInterop::RequestVerificationForWindowAsync`), so
//! it opens over it rather than behind it. Each call runs on a thread of
//! its own in the multithreaded apartment; nothing waits on the UI thread.
use super::{Answer, Failure};

/// `UserConsentVerifierAvailability::Available`.
const AVAILABLE: i32 = 0;

/// `UserConsentVerificationResult`'s values.
mod result {
    pub const VERIFIED: i32 = 0;
    pub const DEVICE_NOT_PRESENT: i32 = 1;
    pub const NOT_CONFIGURED_FOR_USER: i32 = 2;
    pub const DISABLED_BY_POLICY: i32 = 3;
    pub const DEVICE_BUSY: i32 = 4;
    pub const RETRIES_EXHAUSTED: i32 = 5;
    pub const CANCELED: i32 = 6;
}

/// What a `UserConsentVerificationResult` means for the lock.
fn answer_for(code: i32) -> Answer {
    match code {
        result::VERIFIED => Ok(()),
        result::CANCELED => Err(Failure::Cancelled),
        result::DEVICE_BUSY => Err(Failure::Failed(t!("biometric-hello-busy").into())),
        result::RETRIES_EXHAUSTED => Err(Failure::Failed(
            t!("biometric-too-many-tries-enter-passcode").into(),
        )),
        result::DEVICE_NOT_PRESENT | result::NOT_CONFIGURED_FOR_USER => {
            Err(Failure::Failed(t!("biometric-hello-not-set-up").into()))
        }
        result::DISABLED_BY_POLICY => Err(Failure::Failed(
            t!("biometric-hello-disabled-by-policy").into(),
        )),
        // Values later versions add: never an unlock.
        _ => Err(Failure::Failed(
            t!("biometric-hello-couldnt-be-used").into(),
        )),
    }
}

/// Whether a `UserConsentVerifierAvailability` offers Windows Hello.
fn offered(availability: i32) -> bool {
    availability == AVAILABLE
}

#[cfg(windows)]
pub use imp::{authenticate, available};

#[cfg(windows)]
mod imp {
    use super::super::{Asking, Biometry, Failure, Parent};
    use futures::future::{Either, select};
    use std::future::IntoFuture;
    use std::pin::pin;
    use std::time::Duration;
    use web_time::Instant;
    use windows::Security::Credentials::UI::{UserConsentVerificationResult, UserConsentVerifier};
    use windows::Win32::Foundation::{E_ABORT, ERROR_CANCELLED, HWND};
    use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize};
    use windows::Win32::System::WinRT::IUserConsentVerifierInterop;
    use windows::core::{HRESULT, HSTRING, factory};
    use windows_future::{AsyncStatus, IAsyncOperation};

    /// Asking whether Windows Hello is set up, at most.
    const PROBE_TIMEOUT: Duration = Duration::from_secs(5);
    /// How long the reason may be, in characters: Windows shows one line.
    const MAX_REASON: usize = 200;

    /// COM, on this thread, for as long as it is held.
    struct Apartment(bool);

    impl Apartment {
        fn new() -> Self {
            // SAFETY: paired with CoUninitialize in Drop when it succeeded
            // (S_FALSE, already initialized, counts and is paired too).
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

    /// Windows Hello, when it is set up for this account and allowed.
    /// Waits for Windows (at most `PROBE_TIMEOUT`): call it off the UI
    /// thread.
    pub fn available() -> Option<Biometry> {
        let _apartment = Apartment::new();
        let op = UserConsentVerifier::CheckAvailabilityAsync().ok()?;
        let deadline = Instant::now() + PROBE_TIMEOUT;
        let mut nap = Duration::from_millis(1);
        while op.Status().ok()? == AsyncStatus::Started {
            if Instant::now() >= deadline {
                let _ = op.Cancel();
                return None;
            }
            crate::sys::thread::sleep(nap);
            nap = (nap * 2).min(Duration::from_millis(50));
        }
        let availability = op.GetResults().ok()?;
        super::offered(availability.0).then_some(Biometry::WindowsHello)
    }

    pub fn authenticate(_kind: Biometry, reason: &str, parent: Parent, mut asking: Asking) {
        let reason: String = super::super::tidy(reason)
            .chars()
            .take(MAX_REASON)
            .collect();
        let hwnd = parent.hwnd;
        let spawned = crate::sys::thread::Builder::new()
            .name("windows-hello".into())
            .spawn(move || {
                let _apartment = Apartment::new();
                let cancelled = asking.cancelled();
                let answer = ask(&reason, hwnd, cancelled).unwrap_or_else(|e| {
                    if cancelled_code(e.code()) {
                        Err(Failure::Cancelled)
                    } else {
                        eprintln!("Picacho: Windows Hello: {e}");
                        Err(Failure::Failed(
                            t!("biometric-hello-couldnt-be-used").into(),
                        ))
                    }
                });
                asking.answer(answer);
            });
        if let Err(e) = spawned {
            eprintln!("Picacho: couldn't start Windows Hello's prompt: {e}");
        }
    }

    fn ask(
        reason: &str,
        hwnd: Option<isize>,
        cancelled: impl std::future::Future<Output = ()>,
    ) -> windows::core::Result<super::Answer> {
        let message = HSTRING::from(reason);
        let owned = hwnd.map(|hwnd| -> windows::core::Result<_> {
            // SAFETY: the window is Picacho's own (a dead handle only
            // leaves the prompt unowned); the interface is Windows'
            // activation factory for UserConsentVerifier.
            unsafe {
                factory::<UserConsentVerifier, IUserConsentVerifierInterop>()?
                    .RequestVerificationForWindowAsync::<IAsyncOperation<UserConsentVerificationResult>>(
                        HWND(hwnd as *mut _),
                        &message,
                    )
            }
        });
        let op = match owned {
            Some(Ok(op)) => op,
            // Without a window, or where the interop isn't offered: the
            // prompt on its own (it may open behind Picacho's window).
            other => {
                if let Some(Err(e)) = other {
                    eprintln!("Picacho: Windows Hello over the window: {e}");
                }
                UserConsentVerifier::RequestVerificationAsync(&message)?
            }
        };
        let taken_back = op.clone();
        let verifying = pin!(op.into_future());
        let cancelled = pin!(cancelled);
        let outcome = futures::executor::block_on(select(verifying, cancelled));
        match outcome {
            Either::Left((result, _)) => Ok(super::answer_for(result?.0)),
            Either::Right(((), _)) => {
                // The prompt closes with its operation.
                let _ = taken_back.Cancel();
                Ok(Err(Failure::Cancelled))
            }
        }
    }

    /// Errors that mean the prompt was taken away rather than failed.
    fn cancelled_code(code: HRESULT) -> bool {
        // HRESULT_FROM_WIN32: an error in the Win32 facility (7).
        code == E_ABORT || code == HRESULT::from_components(1, 7, ERROR_CANCELLED.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_verified_unlocks() {
        assert_eq!(answer_for(result::VERIFIED), Ok(()));
        assert_eq!(answer_for(result::CANCELED), Err(Failure::Cancelled));
        for code in [
            result::DEVICE_NOT_PRESENT,
            result::NOT_CONFIGURED_FOR_USER,
            result::DISABLED_BY_POLICY,
            result::DEVICE_BUSY,
            result::RETRIES_EXHAUSTED,
            7,
            -1,
            i32::MAX,
        ] {
            assert!(
                matches!(answer_for(code), Err(Failure::Failed(_))),
                "{code}"
            );
        }
    }

    #[test]
    fn offered_only_when_available() {
        assert!(offered(AVAILABLE));
        for other in 1..=4 {
            assert!(!offered(other));
        }
    }
}
