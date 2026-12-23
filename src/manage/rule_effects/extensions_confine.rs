//! Confining an extension's process where the system can: what it may
//! write and whether it may use the network, and stopping everything it
//! started.
//!
//! - Linux: Landlock (5.13 and later), set up by Picacho before the
//!   program starts, so it holds for everything the program runs too.
//!   Writing (making, changing, removing, renaming files) is allowed only
//!   in its `data/` folder, the folders its manifest names (`writes_to`)
//!   and `/dev/null`; reading isn't restricted (interpreters read their
//!   libraries everywhere). Without `network`, TCP connections and
//!   listening are refused (Landlock ABI 4, Linux 6.7), and from ABI 6
//!   (Linux 6.12) it can't signal processes outside its sandbox or reach
//!   abstract Unix sockets. Along with `no_new_privs`, so no setuid program
//!   escapes it.
//! - macOS: the same rules as a Seatbelt profile, through `sandbox-exec`.
//! - Windows: a job object, so a run stopped for its time ends what it
//!   started too. Its files and network aren't confined there.
//!
//! What the system can't do is left undone rather than refused, and
//! Settings says what holds here (`available`).
use std::path::{Path, PathBuf};

/// What confining does on this computer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Confinement {
    /// Writing is kept to the extension's own folders.
    pub files: bool,
    /// The network is refused unless its manifest asks for it.
    pub network: bool,
}

/// What confining does on this computer.
pub fn available() -> Confinement {
    #[cfg(target_os = "linux")]
    {
        let abi = landlock::abi();
        Confinement {
            files: abi >= 1,
            network: abi >= 4,
        }
    }
    #[cfg(target_os = "macos")]
    {
        let on = Path::new(seatbelt::SANDBOX_EXEC).is_file();
        Confinement {
            files: on,
            network: on,
        }
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    Confinement::default()
}

/// The folders an extension may write to: its `data` folder and `writes_to`.
pub fn writable(data: &Path, writes_to: &[PathBuf]) -> Vec<PathBuf> {
    let mut out = vec![crate::sys::fs::canonicalize(data).unwrap_or_else(|_| data.to_path_buf())];
    out.extend(writes_to.iter().cloned());
    out
}

#[cfg(target_os = "linux")]
pub mod landlock {
    //! Landlock through its system calls (no library: three calls and two
    //! structures, `linux/landlock.h`).
    use std::os::fd::{AsRawFd as _, FromRawFd as _, OwnedFd};
    use std::path::PathBuf;

    const CREATE_RULESET_VERSION: u32 = 1 << 0;
    const RULE_PATH_BENEATH: libc::c_int = 1;

    const WRITE_FILE: u64 = 1 << 1;
    const REMOVE_DIR: u64 = 1 << 4;
    const REMOVE_FILE: u64 = 1 << 5;
    const MAKE_CHAR: u64 = 1 << 6;
    const MAKE_DIR: u64 = 1 << 7;
    const MAKE_REG: u64 = 1 << 8;
    const MAKE_SOCK: u64 = 1 << 9;
    const MAKE_FIFO: u64 = 1 << 10;
    const MAKE_BLOCK: u64 = 1 << 11;
    const MAKE_SYM: u64 = 1 << 12;
    /// ABI 2: linking or renaming between directories.
    const REFER: u64 = 1 << 13;
    /// ABI 3: truncating.
    const TRUNCATE: u64 = 1 << 14;

    /// ABI 4.
    const NET_BIND_TCP: u64 = 1 << 0;
    const NET_CONNECT_TCP: u64 = 1 << 1;

    /// ABI 6.
    const SCOPE_ABSTRACT_UNIX_SOCKET: u64 = 1 << 0;
    const SCOPE_SIGNAL: u64 = 1 << 1;

    #[repr(C)]
    struct RulesetAttr {
        handled_access_fs: u64,
        handled_access_net: u64,
        scoped: u64,
    }

    #[repr(C, packed)]
    struct PathBeneathAttr {
        allowed_access: u64,
        parent_fd: i32,
    }

    /// The Landlock ABI this kernel speaks; 0 without Landlock.
    pub fn abi() -> i64 {
        // SAFETY: the version query takes no attribute (null, size 0) and
        // touches no memory.
        let v = unsafe {
            libc::syscall(
                libc::SYS_landlock_create_ruleset,
                std::ptr::null::<RulesetAttr>(),
                0usize,
                CREATE_RULESET_VERSION,
            )
        };
        v.max(0)
    }

    /// A ruleset to restrict a process to, made in Picacho (where paths can
    /// be opened and memory allocated); the child only calls
    /// `restrict_self` with it.
    pub struct Ruleset(OwnedFd);

    impl Ruleset {
        pub fn raw(&self) -> libc::c_int {
            self.0.as_raw_fd()
        }
    }

    /// The rights that write, as this ABI knows them.
    fn write_rights(abi: i64) -> u64 {
        let mut rights = WRITE_FILE
            | REMOVE_DIR
            | REMOVE_FILE
            | MAKE_CHAR
            | MAKE_DIR
            | MAKE_REG
            | MAKE_SOCK
            | MAKE_FIFO
            | MAKE_BLOCK
            | MAKE_SYM;
        if abi >= 2 {
            rights |= REFER;
        }
        if abi >= 3 {
            rights |= TRUNCATE;
        }
        rights
    }

    /// Allows `rights` beneath `path` in `ruleset`; false if it couldn't.
    fn allow(ruleset: &OwnedFd, path: &std::path::Path, rights: u64) -> bool {
        use std::os::unix::ffi::OsStrExt as _;
        let Ok(c) = std::ffi::CString::new(path.as_os_str().as_bytes()) else {
            return false;
        };
        // SAFETY: a NUL-terminated path; the descriptor is owned below.
        let fd = unsafe { libc::open(c.as_ptr(), libc::O_PATH | libc::O_CLOEXEC) };
        if fd < 0 {
            return false;
        }
        // SAFETY: `fd` was just opened and is ours.
        let fd = unsafe { OwnedFd::from_raw_fd(fd) };
        let attr = PathBeneathAttr {
            allowed_access: rights,
            parent_fd: fd.as_raw_fd(),
        };
        // SAFETY: the attribute lives through the call.
        let r = unsafe {
            libc::syscall(
                libc::SYS_landlock_add_rule,
                ruleset.as_raw_fd(),
                RULE_PATH_BENEATH,
                &raw const attr,
                0u32,
            )
        };
        r == 0
    }

    /// A ruleset allowing writes only beneath `writable` (and to
    /// `/dev/null`), and TCP only with `network`; `None` without Landlock.
    /// Where Landlock is there but the ruleset can't be made (a folder in
    /// `writable` gone, say), an error: the extension mustn't then run
    /// unconfined.
    pub fn ruleset(writable: &[PathBuf], network: bool) -> std::io::Result<Option<Ruleset>> {
        let abi = abi();
        if abi < 1 {
            return Ok(None);
        }
        let fs = write_rights(abi);
        let attr = RulesetAttr {
            handled_access_fs: fs,
            handled_access_net: if abi >= 4 && !network {
                NET_BIND_TCP | NET_CONNECT_TCP
            } else {
                0
            },
            scoped: match abi {
                ..6 => 0,
                _ if network => SCOPE_SIGNAL,
                _ => SCOPE_SIGNAL | SCOPE_ABSTRACT_UNIX_SOCKET,
            },
        };
        // Older kernels know a shorter structure.
        let size = match abi {
            1..=3 => 8,
            4..=5 => 16,
            _ => std::mem::size_of::<RulesetAttr>(),
        };
        // SAFETY: the attribute lives through the call, `size` within it.
        let fd = unsafe {
            libc::syscall(
                libc::SYS_landlock_create_ruleset,
                &raw const attr,
                size,
                0u32,
            )
        };
        if fd < 0 {
            return Err(std::io::Error::last_os_error());
        }
        // SAFETY: a new descriptor (close-on-exec), ours.
        let ruleset = unsafe { OwnedFd::from_raw_fd(fd as libc::c_int) };
        for dir in writable {
            if !allow(&ruleset, dir, fs) {
                return Err(std::io::Error::other(format!(
                    "{} can't be allowed to the extension",
                    dir.display()
                )));
            }
        }
        let file_rights = WRITE_FILE | if abi >= 3 { TRUNCATE } else { 0 };
        allow(&ruleset, std::path::Path::new("/dev/null"), file_rights);
        Ok(Some(Ruleset(ruleset)))
    }

    /// Restricts the calling process to the ruleset `fd`: for the child,
    /// between fork and exec. Only system calls, async-signal-safe.
    pub fn restrict_self(fd: libc::c_int) -> std::io::Result<()> {
        // SAFETY: plain system calls on a descriptor the parent opened.
        unsafe {
            if libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) != 0 {
                return Err(std::io::Error::last_os_error());
            }
            if libc::syscall(libc::SYS_landlock_restrict_self, fd, 0u32) != 0 {
                return Err(std::io::Error::last_os_error());
            }
        }
        Ok(())
    }
}

#[cfg(any(target_os = "macos", test))]
pub mod seatbelt {
    //! A Seatbelt profile for `sandbox-exec`.
    use std::path::PathBuf;

    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub const SANDBOX_EXEC: &str = "/usr/bin/sandbox-exec";

    /// A path as the profile's string literal.
    fn quoted(path: &std::path::Path) -> String {
        let text = path.to_string_lossy();
        let mut out = String::with_capacity(text.len() + 2);
        out.push('"');
        for c in text.chars() {
            match c {
                '"' | '\\' => {
                    out.push('\\');
                    out.push(c);
                }
                // No line breaks or other controls in a literal.
                c if c.is_control() => out.push('?'),
                c => out.push(c),
            }
        }
        out.push('"');
        out
    }

    /// The profile allowing writes only beneath `writable` (and to the
    /// terminal and `/dev/null`), and IP networking only with `network`.
    pub fn profile(writable: &[PathBuf], network: bool) -> String {
        let mut out = String::from("(version 1)\n(allow default)\n(deny file-write*)\n");
        out.push_str("(allow file-write* (literal \"/dev/null\") (literal \"/dev/dtracehelper\")");
        for dir in writable {
            out.push_str(&format!(" (subpath {})", quoted(dir)));
        }
        out.push_str(")\n");
        if !network {
            out.push_str(
                "(deny network-outbound (remote ip))\n(deny network-inbound (local ip))\n",
            );
        }
        out
    }
}

#[cfg(windows)]
pub mod job {
    //! A job object holding an extension and what it starts, ended whole
    //! when it runs too long.
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, TerminateJobObject,
    };

    pub struct Job(HANDLE);

    // SAFETY: a job handle may be used from any thread.
    unsafe impl Send for Job {}

    impl Job {
        /// A new job holding the process `process`; `None` if it can't be
        /// made (the process then runs as before, stopped alone).
        pub fn holding(process: HANDLE) -> Option<Self> {
            // SAFETY: a new, unnamed job; the process handle is the
            // child's, open while it's waited for.
            unsafe {
                let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
                if job.is_null() {
                    return None;
                }
                if AssignProcessToJobObject(job, process) == 0 {
                    CloseHandle(job);
                    return None;
                }
                Some(Self(job))
            }
        }
        /// Ends every process in it.
        pub fn terminate(&self) {
            // SAFETY: our open job handle.
            unsafe {
                TerminateJobObject(self.0, 1);
            }
        }
    }

    impl Drop for Job {
        fn drop(&mut self) {
            // SAFETY: closed once. Processes still in it (a program it
            // opened, such as a note app) go on.
            unsafe {
                CloseHandle(self.0);
            }
        }
    }
}
