//! `picacho mcp`: Picacho as a Model Context Protocol server for AI
//! agents, over standard input and output (`manage::mcp`).
//!
//! Standard output carries the protocol alone: before anything is served,
//! the process's own standard output is pointed at standard error
//! (`claim_stdout`), so nothing printed by any part of Picacho, nor by a
//! process it starts (the background process, the window it hands over
//! to), can reach the client as a message; the protocol is written to a
//! copy of the standard output it was started with, kept from processes
//! it starts.
//!
//! Tool calls are asked as `picacho session` asks its requests
//! (`Reaching`): over one `instance::Session` with the Picacho running on
//! the profile, started for it with `--ensure-background`, or this process
//! itself where none runs (`resident::Headless`), which hands over to the
//! window once nothing is asked; each with the command's own wait
//! (`default_wait`), no longer waited for once the client cancels it.
//!
//! The tools listed keep to what that Picacho can do (`capabilities`: the
//! session's, or before one is open what the running Picacho says to
//! `hello`, nothing started for it), and the server is told when calls go
//! to one that can do otherwise (`changed`).
use super::session::{self, Asker, Link};
use super::*;
use crate::manage::automation::Progress;
use crate::manage::mcp;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};

/// What the tools ask: the Picacho on the profile, found as `picacho
/// session` finds it, again once it's gone or this process's hands over.
struct Reaching {
    dir: PathBuf,
    ensure_background: bool,
    link: Mutex<Option<Link>>,
    /// Calls being asked through the link.
    asking: Mutex<usize>,
    idle: Condvar,
    /// What `capabilities` last said, once it was asked.
    reported: Mutex<Option<Option<Vec<String>>>>,
    /// A Picacho that can do otherwise than reported was reached since.
    changed: AtomicBool,
}

/// What `asker` can do: a Picacho from before capabilities what one of
/// then could (`BASELINE`).
fn peer_of(asker: &Asker) -> Vec<String> {
    let capabilities = asker.capabilities();
    if capabilities.is_empty() {
        automation::BASELINE
            .iter()
            .map(|c| (*c).to_owned())
            .collect()
    } else {
        capabilities
    }
}

/// `capabilities` as compared: `None` is everything this Picacho can do.
fn effective(capabilities: Option<&[String]>) -> Vec<String> {
    let mut all: Vec<String> = match capabilities {
        Some(known) => known.to_vec(),
        None => automation::CAPABILITIES
            .iter()
            .map(|c| (*c).to_owned())
            .collect(),
    };
    all.sort();
    all.dedup();
    all
}

impl Reaching {
    fn new(dir: &Path, ensure_background: bool) -> Self {
        Self {
            dir: dir.to_owned(),
            ensure_background,
            link: Mutex::new(None),
            asking: Mutex::new(0),
            idle: Condvar::new(),
            reported: Mutex::new(None),
            changed: AtomicBool::new(false),
        }
    }

    fn reported(&self) -> MutexGuard<'_, Option<Option<Vec<String>>>> {
        self.reported.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Notes that calls now go to a Picacho that can do `reached`: a
    /// change where the tools were listed for another.
    fn reached(&self, reached: &[String]) {
        if let Some(listed) = &*self.reported()
            && effective(listed.as_deref()) != effective(Some(reached))
        {
            self.changed.store(true, Ordering::Release);
        }
    }

    fn link(&self) -> MutexGuard<'_, Option<Link>> {
        self.link.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn asking(&self) -> MutexGuard<'_, usize> {
        self.asking.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The Picacho to ask now, counted as asked until `done`: the one
    /// reached, else (once nothing is asked through one gone or handing
    /// over) the next found.
    fn reach(&self) -> Result<Arc<Asker>, Problem> {
        let mut link = self.link();
        if link.as_ref().is_none_or(Link::spent) {
            let mut asking = self.asking();
            while *asking > 0 {
                asking = self.idle.wait(asking).unwrap_or_else(|e| e.into_inner());
            }
            drop(asking);
            if let Some(spent) = link.take() {
                spent.close();
            }
            let reached =
                session::connect(&self.dir, self.ensure_background, session::RECONNECT_FOR)?;
            self.reached(&peer_of(&reached.asker));
            *link = Some(reached);
        }
        let asker = link.as_ref().map(|l| l.asker.clone()).ok_or_else(|| {
            Problem::new(
                "unavailable",
                t!("main-picacho-is-already-running-but-isnt"),
                UNAVAILABLE,
            )
        })?;
        *self.asking() += 1;
        Ok(asker)
    }

    fn done(&self) {
        *self.asking() -= 1;
        self.idle.notify_all();
    }

    /// Lets go of the Picacho reached: this process's hands over to the
    /// window where it was asked for.
    fn close(&self) {
        if let Some(link) = self.link().take() {
            link.close();
        }
    }
}

impl mcp::Picacho for Reaching {
    fn ask(&self, asked: Asked, progress: &mut dyn FnMut(&Progress)) -> Answered {
        self.ask_until(asked, progress, &|| false)
    }

    fn ask_until(
        &self,
        asked: Asked,
        progress: &mut dyn FnMut(&Progress),
        stopped: &dyn Fn() -> bool,
    ) -> Answered {
        let asker = match self.reach() {
            Ok(asker) => asker,
            Err(problem) => {
                return session::answered_here(
                    Reply::failed(Failure::Unavailable, problem.message),
                    &[],
                );
            }
        };
        if matches!(asked.request, Request::Compose(_) | Request::Open(_)) && !asked.dry_run {
            // The window comes forward once it shows.
            instance::pass_activation(&self.dir);
        }
        let wait = default_wait(asked.request.operation().command);
        // A call cancelled isn't waited for: Picacho is told to stop it.
        let answered = session::ask(&asker, &asked, wait, |step| progress(step), stopped, false);
        self.done();
        answered
    }

    /// The session's, or what the running Picacho says it can do (nothing
    /// started for it); `None` where none runs (this process will answer,
    /// and can do all) or it doesn't say in time.
    fn capabilities(&self) -> Option<Vec<String>> {
        let linked = self
            .link()
            .as_ref()
            .filter(|l| !l.spent())
            .map(|l| peer_of(&l.asker));
        let capabilities = linked.or_else(|| {
            let hello = Asked {
                client: automation::Client::Mcp,
                ..Asked::new(Request::Hello {})
            };
            match instance::ask(&self.dir, hello, HELLO_WAIT) {
                instance::Exchange::Answered(answered) => {
                    Some(automation::Instance::from_answer(&answered).capabilities)
                }
                _ => None,
            }
        });
        *self.reported() = Some(capabilities.clone());
        self.changed.store(false, Ordering::Release);
        capabilities
    }

    fn changed(&self) -> bool {
        self.changed.swap(false, Ordering::AcqRel)
    }

    /// The window, asked for while nothing is asked, opens now; the next
    /// call goes to it.
    fn tick(&self) {
        let Ok(mut link) = self.link.try_lock() else {
            return;
        };
        if *self.asking() == 0
            && link
                .as_ref()
                .and_then(|l| l.headless.as_ref())
                .is_some_and(resident::Headless::wants_window)
            && let Some(open) = link.take()
        {
            open.close();
        }
    }
}

/// Points this process's standard output at standard error, and returns
/// where the protocol goes: the standard output it was started with,
/// which processes it starts don't get. Where that can't be done, standard
/// output itself.
fn claim_stdout() -> Box<dyn std::io::Write + Send> {
    let _ = std::io::stdout().flush();
    #[cfg(any(target_os = "linux", target_os = "freebsd", target_os = "macos"))]
    {
        use std::os::fd::FromRawFd as _;
        // SAFETY: plain calls on the process's own descriptors; the copy
        // is owned by the `File` alone from here.
        unsafe {
            let copy = libc::fcntl(libc::STDOUT_FILENO, libc::F_DUPFD_CLOEXEC, 3);
            if copy >= 0 {
                if libc::dup2(libc::STDERR_FILENO, libc::STDOUT_FILENO) < 0 {
                    libc::close(copy);
                    return Box::new(std::io::stdout());
                }
                return Box::new(crate::sys::fs::File::from_raw_fd(copy));
            }
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::io::FromRawHandle as _;
        use windows_sys::Win32::Foundation::{
            CloseHandle, DUPLICATE_SAME_ACCESS, DuplicateHandle, HANDLE, INVALID_HANDLE_VALUE,
        };
        use windows_sys::Win32::System::Console::{
            GetStdHandle, STD_ERROR_HANDLE, STD_OUTPUT_HANDLE, SetStdHandle,
        };
        use windows_sys::Win32::System::Threading::GetCurrentProcess;
        // SAFETY: these take and return plain values; the copy is owned by
        // the `File` alone from here.
        unsafe {
            let out = GetStdHandle(STD_OUTPUT_HANDLE);
            if !out.is_null() && out != INVALID_HANDLE_VALUE {
                let mut copy: HANDLE = std::ptr::null_mut();
                let process = GetCurrentProcess();
                // Not inheritable: processes started get standard error.
                if DuplicateHandle(
                    process,
                    out,
                    process,
                    &mut copy,
                    0,
                    0,
                    DUPLICATE_SAME_ACCESS,
                ) != 0
                {
                    let err = GetStdHandle(STD_ERROR_HANDLE);
                    SetStdHandle(STD_OUTPUT_HANDLE, err);
                    // The original goes: inheritable, it would keep the
                    // client's pipe open in a process started from here
                    // (the background process) after this one ends. Not
                    // where it's standard error's too.
                    if out != err {
                        CloseHandle(out);
                    }
                    return Box::new(crate::sys::fs::File::from_raw_handle(copy));
                }
            }
        }
    }
    Box::new(std::io::stdout())
}

/// Serves MCP for the Picacho on `dir` until standard input ends;
/// returns the exit status.
pub(super) fn run(
    dir: &Path,
    ensure_background: bool,
    read_only: bool,
    require_confirmation: bool,
) -> i32 {
    let output = claim_stdout();
    // Read on a thread of its own (`mcp::serve`); nothing else reads it.
    let input = std::io::BufReader::new(std::io::stdin());
    let confirm = if require_confirmation {
        mcp::Confirm::Require
    } else {
        mcp::Confirm::Ask
    };
    serve(dir, ensure_background, read_only, confirm, input, output);
    OK
}

/// Serves MCP on `input` and `output` for the Picacho on `dir`.
fn serve(
    dir: &Path,
    ensure_background: bool,
    read_only: bool,
    confirm: mcp::Confirm,
    input: impl std::io::BufRead + Send + 'static,
    output: Box<dyn std::io::Write + Send>,
) {
    let reaching = Arc::new(Reaching::new(dir, ensure_background));
    mcp::serve(
        input,
        output,
        reaching.clone(),
        mcp::Config {
            read_only,
            describe: failure_message,
            confirm,
            // The policy is read once a process: as it starts.
            bound: mcp::tools::Bound::of(&crate::manage::policy::current()),
        },
    );
    reaching.close();
}

#[cfg(test)]
#[path = "cli_mcp_tests.rs"]
mod tests;
