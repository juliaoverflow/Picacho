//! Windows: Picacho started by its console shim (`picacho-cli`, installed
//! as `bin\picacho.exe`; src/shim/main.rs), which waits for it in a console
//! or with pipes so commands (`picacho unread`, `picacho mcp`) behave as a
//! console program's would.
//!
//! [`take`] reads the shim's release event from the environment
//! ([`protocol::RELEASE_VAR`]), first thing in `main`, and removes it, so
//! nothing Picacho starts sees it or inherits the handle. [`Shim::attach`]
//! joins the shim's console, so Ctrl+C reaches Picacho; standard input,
//! output and error stay the ones the shim passed (its console, or the
//! pipes it was given). Right before a window is shown, [`Shim::release`]
//! lets go of the console and those handles and signals the event: the
//! shim returns, and the window goes on without it. Until then the shim
//! waits, so whatever stops Picacho before its window (no such profile,
//! a Picacho running but not answering) reaches the shim's standard error
//! through [`Shim::report`] and its exit status.

#[allow(
    dead_code,
    reason = "each side uses its half: the shim encodes, Picacho decodes"
)]
#[path = "../shim/protocol.rs"]
mod protocol;

use windows_sys::Win32::Foundation::{
    CloseHandle, GetHandleInformation, HANDLE, HANDLE_FLAG_INHERIT, INVALID_HANDLE_VALUE,
    SetHandleInformation,
};
use windows_sys::Win32::System::Console::{
    ATTACH_PARENT_PROCESS, AttachConsole, FreeConsole, GetStdHandle, STD_ERROR_HANDLE, STD_HANDLE,
    STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, SetStdHandle,
};
use windows_sys::Win32::System::Threading::SetEvent;

/// The standard handles, in the order they're kept.
const STANDARD: [STD_HANDLE; 3] = [STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, STD_ERROR_HANDLE];

/// The shim that started this process: its release event, ours to
/// signal, and the standard handles it passed (`take`), which `release`
/// closes even after the log has taken standard error's place.
pub struct Shim {
    event: HANDLE,
    passed: [HANDLE; 3],
}

fn is_set(handle: HANDLE) -> bool {
    !handle.is_null() && handle != INVALID_HANDLE_VALUE
}

/// The shim that started Picacho, if one did. Call before any thread
/// starts: it removes [`protocol::RELEASE_VAR`] from the environment.
pub fn take() -> Option<Shim> {
    let value = std::env::var_os(protocol::RELEASE_VAR)?;
    // SAFETY: called first thing in `main`, before any thread of Picacho's
    // starts, so nothing reads the environment meanwhile.
    unsafe { std::env::remove_var(protocol::RELEASE_VAR) };
    let event = std::ptr::with_exposed_provenance_mut(protocol::decode(&value)?);
    let mut flags = 0u32;
    // SAFETY: these take and return plain values; a value that isn't an
    // open handle is refused by the first.
    unsafe {
        if GetHandleInformation(event, &mut flags) == 0 {
            return None;
        }
        // Processes Picacho starts (the background process, helpers)
        // never get it.
        SetHandleInformation(event, HANDLE_FLAG_INHERIT, 0);
    }
    // SAFETY: takes and returns plain values.
    let passed = STANDARD.map(|which| unsafe { GetStdHandle(which) });
    Some(Shim { event, passed })
}

impl Shim {
    /// Joins the shim's console, if it has one, so Ctrl+C there reaches
    /// Picacho too. The standard handles stay the shim's: where attaching
    /// changed one the shim had passed (a pipe), it is put back.
    pub fn attach(&self) {
        // SAFETY: these take and return plain values.
        unsafe {
            let before = self.passed;
            if AttachConsole(ATTACH_PARENT_PROCESS) == 0 {
                return;
            }
            for (which, handle) in STANDARD.into_iter().zip(before) {
                if is_set(handle) && GetStdHandle(which) != handle {
                    SetStdHandle(which, handle);
                }
            }
        }
    }

    /// Says `message` on the shim's standard error (Picacho's own may be
    /// the log by now), as `Picacho: …`, before Picacho exits without a
    /// window.
    pub fn report(&self, message: &str) {
        let error = self.passed[2];
        if !is_set(error) {
            return;
        }
        // SAFETY: these take and return plain values. Standard error is
        // the shim's for this one write (std looks it up for each, and
        // writes a console's text as UTF-16), then the log's again.
        unsafe {
            let current = GetStdHandle(STD_ERROR_HANDLE);
            SetStdHandle(STD_ERROR_HANDLE, error);
            {
                use std::io::Write as _;
                let mut err = std::io::stderr().lock();
                let _ = writeln!(err, "Picacho: {message}");
                let _ = err.flush();
            }
            SetStdHandle(STD_ERROR_HANDLE, current);
        }
    }

    /// Lets the shim go: Picacho shows a window. The standard handles the
    /// shim passed (its console or pipes, which a reader would otherwise
    /// wait on until the window closes) are closed, and cleared where
    /// they're still standard (not where the log replaced standard error),
    /// the console left, and the event signalled.
    pub fn release(self) {
        // SAFETY: these take and return plain values; each handle the shim
        // passed is cleared before it's closed, and closed once.
        unsafe {
            let passed = self.passed;
            for (which, handle) in STANDARD.into_iter().zip(passed) {
                if GetStdHandle(which) == handle {
                    SetStdHandle(which, std::ptr::null_mut());
                }
            }
            let mut closed: Vec<HANDLE> = Vec::with_capacity(passed.len());
            for handle in passed {
                if is_set(handle) && !closed.contains(&handle) {
                    CloseHandle(handle);
                    closed.push(handle);
                }
            }
            FreeConsole();
            SetEvent(self.event);
        }
    }
}

impl Drop for Shim {
    fn drop(&mut self) {
        // SAFETY: ours, closed once.
        unsafe { CloseHandle(self.event) };
    }
}
