//! `picacho-cli`: Picacho's command line as a console program.
//!
//! Release builds of `picacho.exe` are Windows GUI programs
//! (`windows_subsystem = "windows"`, src/main.rs), so opening Picacho shows
//! no console. But a GUI program typed in Command Prompt or PowerShell
//! returns at once, its output landing after the next prompt, and is
//! awkward for programs that start it with pipes and wait (an AI agent's
//! MCP server, a script). This small console program stands in for it:
//! installed as `bin\picacho.exe` (packaging/windows/picacho.wxs, with that
//! folder on the user's `PATH`), it starts the `picacho.exe` beside it or a
//! folder up with the same arguments, standard input, output and error,
//! waits for it and exits with its status. Ctrl+C reaches Picacho (attached
//! to this console, `display/console_shim.rs`), not this program, which
//! goes on waiting for Picacho's status.
//!
//! When the arguments open a window rather than run a command, Picacho
//! signals the event this program passes it ([`protocol::RELEASE_VAR`]),
//! lets go of the console, and this program returns at once with status 0.
//!
//! Elsewhere `picacho` is already a console program; there this replaces
//! itself with the `picacho` beside it (or a folder up), so the same
//! command works in an agent's configuration on every system.

#[allow(
    dead_code,
    reason = "each side uses its half: the shim encodes on Windows, Picacho decodes"
)]
mod protocol;

/// The shim's messages in the system's language (`messages::text`):
/// `t!("cli-shim-not-found", dir = x)`, as Picacho's own `t!` is written.
macro_rules! t {
    ($id:literal $(, $name:ident = $value:expr)* $(,)?) => {
        $crate::messages::text($id, &[$((stringify!($name), ($value).to_string())),*])
    };
}

mod messages;

use std::path::{Path, PathBuf};

/// The exit status when Picacho can't be found or started, as a shell's
/// for a command it can't find.
const NOT_FOUND: i32 = 127;

/// Picacho's own program, which this one starts.
const APP: &str = if cfg!(windows) {
    "picacho.exe"
} else {
    "picacho"
};

fn main() {
    std::process::exit(run());
}

/// Where Picacho may be for a shim at `shim` (its real path): beside it
/// (a build's `target/release`, or a copy beside the app), then a folder up
/// (the installed `bin\`).
fn candidates(shim: &Path) -> Vec<PathBuf> {
    let Some(dir) = shim.parent() else {
        return Vec::new();
    };
    let mut found = vec![dir.join(APP)];
    if let Some(up) = dir.parent() {
        found.push(up.join(APP));
    }
    found
}

/// The Picacho to start for the shim at `shim`: the first of [`candidates`]
/// that is a file and isn't this program itself (installed as
/// `bin\picacho.exe`, the shim's own name is the app's). Symbolic links to
/// the shim are followed first, so a link on `PATH` finds the app beside
/// the shim it names.
fn find_app(shim: &Path) -> Option<PathBuf> {
    let real = std::fs::canonicalize(shim).ok();
    let base = real.clone().unwrap_or_else(|| shim.to_path_buf());
    candidates(&base).into_iter().find(|candidate| {
        candidate.is_file() && {
            let resolved = std::fs::canonicalize(candidate).ok();
            resolved.is_some() && resolved != real
        }
    })
}

/// Says why Picacho couldn't be started; returns the exit status.
fn cannot_start(why: &str) -> i32 {
    eprintln!("picacho: {why}");
    NOT_FOUND
}

/// The Picacho to start, or why there is none.
fn app() -> Result<PathBuf, String> {
    let shim = std::env::current_exe().map_err(|e| t!("cli-shim-no-location", error = e))?;
    find_app(&shim).ok_or_else(|| {
        let dir = shim.parent().unwrap_or(Path::new("."));
        t!("cli-shim-not-found", dir = dir.display())
    })
}

#[cfg(windows)]
fn run() -> i32 {
    windows::run()
}

#[cfg(unix)]
fn run() -> i32 {
    use std::os::unix::process::CommandExt as _;
    let app = match app() {
        Ok(app) => app,
        Err(why) => return cannot_start(&why),
    };
    // Replaces this process: Picacho gets its standard input, output and
    // error, its signals, and its exit status goes straight to the caller.
    let error = std::process::Command::new(&app)
        .args(std::env::args_os().skip(1))
        .exec();
    cannot_start(&t!(
        "cli-shim-cannot-start",
        program = app.display(),
        error = error
    ))
}

#[cfg(not(any(unix, windows)))]
fn run() -> i32 {
    let app = match app() {
        Ok(app) => app,
        Err(why) => return cannot_start(&why),
    };
    match std::process::Command::new(&app)
        .args(std::env::args_os().skip(1))
        .status()
    {
        Ok(status) => status.code().unwrap_or(1),
        Err(error) => cannot_start(&t!(
            "cli-shim-cannot-start",
            program = app.display(),
            error = error
        )),
    }
}

#[cfg(windows)]
mod windows {
    use super::{app, cannot_start, protocol};
    use std::os::windows::io::AsRawHandle as _;
    use windows_sys::Win32::Foundation::{
        CloseHandle, FALSE, HANDLE, HANDLE_FLAG_INHERIT, SetHandleInformation, TRUE, WAIT_OBJECT_0,
    };
    use windows_sys::Win32::Security::SECURITY_ATTRIBUTES;
    use windows_sys::Win32::System::Console::{
        CTRL_BREAK_EVENT, CTRL_C_EVENT, SetConsoleCtrlHandler,
    };
    use windows_sys::Win32::System::Threading::{CreateEventW, INFINITE, WaitForMultipleObjects};
    use windows_sys::core::BOOL;

    /// Ctrl+C and Ctrl+Break are Picacho's to act on (it shares this
    /// console): this program keeps waiting for its status. Closing the
    /// console, logging off and shutting down end both as usual.
    unsafe extern "system" fn ctrl_handler(kind: u32) -> BOOL {
        if kind == CTRL_C_EVENT || kind == CTRL_BREAK_EVENT {
            TRUE
        } else {
            FALSE
        }
    }

    /// An inheritable, manual-reset event, not yet signalled; null if none
    /// could be made (Picacho then holds the console until it exits).
    fn release_event() -> HANDLE {
        let attributes = SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: std::ptr::null_mut(),
            bInheritHandle: TRUE,
        };
        // SAFETY: the attributes outlive the call; no name is given.
        unsafe { CreateEventW(&attributes, TRUE, FALSE, std::ptr::null()) }
    }

    /// This program's standard handles, as its parent passed them, are
    /// often inheritable (a pipe's end made so for it). Starting Picacho
    /// inherits every inheritable handle besides the copies std gives it
    /// as its standard handles, and a pipe Picacho holds a copy of that it
    /// can't name stays open while its window does: whoever reads it (an
    /// agent, a script's `$(picacho)`) would wait until the window closes.
    /// So these aren't inherited; std still passes Picacho its own,
    /// inheritable duplicates, which it closes when it shows a window.
    fn keep_standard_handles() {
        use windows_sys::Win32::System::Console::{
            GetStdHandle, STD_ERROR_HANDLE, STD_INPUT_HANDLE, STD_OUTPUT_HANDLE,
        };
        for which in [STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, STD_ERROR_HANDLE] {
            // SAFETY: these take and return plain values; a handle that
            // isn't one (none given, a console's pseudo-handle) fails
            // harmlessly.
            unsafe {
                let handle = GetStdHandle(which);
                if !handle.is_null() {
                    SetHandleInformation(handle, HANDLE_FLAG_INHERIT, 0);
                }
            }
        }
    }

    pub(super) fn run() -> i32 {
        // Picacho removes the variable before it starts anything, so
        // seeing it here means the "Picacho" started was a shim again.
        if std::env::var_os(protocol::RELEASE_VAR).is_some() {
            return cannot_start(&t!("cli-shim-started-by-itself"));
        }
        let app = match app() {
            Ok(app) => app,
            Err(why) => return cannot_start(&why),
        };
        let event = release_event();
        // SAFETY: the handler is a plain function, kept for the process's life.
        unsafe { SetConsoleCtrlHandler(Some(ctrl_handler), TRUE) };
        keep_standard_handles();
        let mut command = std::process::Command::new(&app);
        command.args(std::env::args_os().skip(1));
        if !event.is_null() {
            command.env(protocol::RELEASE_VAR, protocol::encode(event as usize));
        }
        // Standard input, output and error are this program's (spawn's
        // default), inherited with the event.
        let mut child = match command.spawn() {
            Ok(child) => child,
            Err(error) => {
                return cannot_start(&t!(
                    "cli-shim-cannot-start",
                    program = app.display(),
                    error = error
                ));
            }
        };
        if !event.is_null() {
            let waited = [child.as_raw_handle() as HANDLE, event];
            // SAFETY: both handles are open until after the wait.
            let which = unsafe {
                WaitForMultipleObjects(waited.len() as u32, waited.as_ptr(), FALSE, INFINITE)
            };
            // SAFETY: ours, closed once; Picacho has its own copy.
            unsafe { CloseHandle(event) };
            if which == WAIT_OBJECT_0 + 1 {
                // A window: Picacho goes on without this console.
                return 0;
            }
        }
        match child.wait() {
            Ok(status) => status.code().unwrap_or(1),
            Err(error) => {
                cannot_start(&t!("cli-shim-lost", program = app.display(), error = error))
            }
        }
    }
}

#[cfg(test)]
#[path = "main_tests.rs"]
mod tests;
