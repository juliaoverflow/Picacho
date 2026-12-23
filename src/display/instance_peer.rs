//! Which program is on the other end of the single-instance socket: this
//! same Picacho program (its command line, `picacho session`, `picacho
//! mcp`), or another.
//!
//! A request says which client it comes from (`automation::Client`), and
//! the organization's policy turns the command line or MCP servers off by
//! it (`DisableCliAutomation`, `DisableMcp`). Picacho's own front ends say
//! it truly; any other program reaching the socket could say anything. So
//! a request is taken as its client's only from a peer running this same
//! program: one from any other, or whose program can't be told, is
//! `Client::Other`, held to both of the policy's switches and recorded in
//! Agent Activity as such.
//!
//! The peer is the process that connected, as the system tells it: its
//! process id (Linux's `SO_PEERCRED`, macOS's `LOCAL_PEERPID`, FreeBSD's
//! `LOCAL_PEERCRED`; on Windows the loopback connection's owner in the TCP
//! table), then that process's program (`/proc/PID/exe`, `proc_pidpath`,
//! `kern.proc.pathname`, `QueryFullProcessImageNameW`), compared with this
//! process's own, links followed and an updated program's old file
//! counting as the new one.
//!
//! A process that connected and then started this program in its place
//! (handing the connection to another first) is taken as Picacho: what it
//! may then ask is what running that Picacho command would let it ask
//! anyway, so nothing is gained by it.
use super::Stream;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// What Linux appends to a running program's path once its file was
/// replaced (an update while Picacho runs).
const REPLACED: &str = " (deleted)";

/// `path` as compared: without Linux's mark of a replaced file, links
/// followed where it still exists, and on Windows without regard to case.
pub(super) fn comparable(path: &Path) -> PathBuf {
    let text = path.to_string_lossy();
    let path = PathBuf::from(text.strip_suffix(REPLACED).unwrap_or(&text));
    let path = crate::sys::fs::canonicalize(&path).unwrap_or(path);
    if cfg!(windows) {
        PathBuf::from(path.to_string_lossy().to_lowercase())
    } else {
        path
    }
}

/// This process's own program, as compared, found once.
fn own() -> Option<&'static Path> {
    static OWN: OnceLock<Option<PathBuf>> = OnceLock::new();
    OWN.get_or_init(|| std::env::current_exe().ok().map(|p| comparable(&p)))
        .as_deref()
}

/// Whether the program on the other end of `stream` is this same program.
/// False where it can't be told.
pub(super) fn is_picacho(stream: &Stream) -> bool {
    match (own(), program(stream)) {
        (Some(own), Some(peer)) => comparable(&peer) == own,
        _ => false,
    }
}

/// The program of the process on the other end of `stream`.
#[cfg(target_os = "linux")]
fn program(stream: &Stream) -> Option<PathBuf> {
    use std::os::fd::AsRawFd as _;
    let mut cred = libc::ucred {
        pid: 0,
        uid: 0,
        gid: 0,
    };
    let mut len = std::mem::size_of::<libc::ucred>() as libc::socklen_t;
    // SAFETY: `cred` and `len` are valid for writes of their sizes.
    let r = unsafe {
        libc::getsockopt(
            stream.as_raw_fd(),
            libc::SOL_SOCKET,
            libc::SO_PEERCRED,
            (&raw mut cred).cast(),
            &mut len,
        )
    };
    // 0: a process this one can't see (another PID namespace).
    if r != 0 || cred.pid <= 0 {
        return None;
    }
    crate::sys::fs::read_link(format!("/proc/{}/exe", cred.pid)).ok()
}

#[cfg(target_os = "macos")]
fn program(stream: &Stream) -> Option<PathBuf> {
    use std::os::fd::AsRawFd as _;
    use std::os::unix::ffi::OsStringExt as _;
    let mut pid: libc::pid_t = 0;
    let mut len = std::mem::size_of::<libc::pid_t>() as libc::socklen_t;
    // SAFETY: `pid` and `len` are valid for writes of their sizes.
    let r = unsafe {
        libc::getsockopt(
            stream.as_raw_fd(),
            libc::SOL_LOCAL,
            libc::LOCAL_PEERPID,
            (&raw mut pid).cast(),
            &mut len,
        )
    };
    if r != 0 || pid <= 0 {
        return None;
    }
    let mut buffer = vec![0u8; libc::PROC_PIDPATHINFO_MAXSIZE as usize];
    // SAFETY: the buffer is valid for writes of its length.
    let n = unsafe { libc::proc_pidpath(pid, buffer.as_mut_ptr().cast(), buffer.len() as u32) };
    let n = usize::try_from(n)
        .ok()
        .filter(|n| (1..=buffer.len()).contains(n))?;
    buffer.truncate(n);
    Some(PathBuf::from(std::ffi::OsString::from_vec(buffer)))
}

#[cfg(target_os = "freebsd")]
fn program(stream: &Stream) -> Option<PathBuf> {
    use std::os::fd::AsRawFd as _;
    use std::os::unix::ffi::OsStringExt as _;
    // SAFETY: plain data; zeroed is a valid value.
    let mut cred: libc::xucred = unsafe { std::mem::zeroed() };
    let mut len = std::mem::size_of::<libc::xucred>() as libc::socklen_t;
    // SAFETY: `cred` and `len` are valid for writes of their sizes.
    let r = unsafe {
        libc::getsockopt(
            stream.as_raw_fd(),
            libc::SOL_LOCAL,
            libc::LOCAL_PEERCRED,
            (&raw mut cred).cast(),
            &mut len,
        )
    };
    if r != 0 || cred.cr_version != libc::XUCRED_VERSION {
        return None;
    }
    // SAFETY: FreeBSD 13 and later fill in the peer's process id here.
    let pid = unsafe { cred.cr_pid__c_anonymous_union.cr_pid };
    if pid <= 0 {
        return None;
    }
    let name = [
        libc::CTL_KERN,
        libc::KERN_PROC,
        libc::KERN_PROC_PATHNAME,
        pid,
    ];
    let mut buffer = vec![0u8; libc::PATH_MAX as usize];
    let mut size = buffer.len();
    // SAFETY: `name` holds its 4 entries; the buffer and `size` are valid
    // for writes of the size given.
    let r = unsafe {
        libc::sysctl(
            name.as_ptr(),
            name.len() as libc::c_uint,
            buffer.as_mut_ptr().cast(),
            &mut size,
            std::ptr::null(),
            0,
        )
    };
    if r != 0 || size == 0 || size > buffer.len() {
        return None;
    }
    buffer.truncate(size);
    // The path ends with its NUL.
    if buffer.last() == Some(&0) {
        buffer.pop();
    }
    Some(PathBuf::from(std::ffi::OsString::from_vec(buffer)))
}

#[cfg(windows)]
fn program(stream: &Stream) -> Option<PathBuf> {
    use std::net::SocketAddr;
    use std::os::windows::ffi::OsStringExt as _;
    use windows_sys::Win32::Foundation::{CloseHandle, NO_ERROR};
    use windows_sys::Win32::NetworkManagement::IpHelper::{
        GetExtendedTcpTable, MIB_TCPROW_OWNER_PID, TCP_TABLE_OWNER_PID_CONNECTIONS,
    };
    use windows_sys::Win32::System::Threading::{
        OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
        QueryFullProcessImageNameW,
    };
    /// IPv4, as the TCP table is asked for (the socket listens on
    /// 127.0.0.1).
    const AF_INET: u32 = 2;
    /// The most connections looked through.
    const MAX_ROWS: usize = 65_536;
    let (SocketAddr::V4(peer), SocketAddr::V4(ours)) =
        (stream.peer_addr().ok()?, stream.local_addr().ok()?)
    else {
        return None;
    };
    // The table's ports are in network order, in the low 16 bits.
    let port = |p: u16| u32::from(p.to_be());
    let mut size = 0u32;
    // SAFETY: asks only for the size needed.
    unsafe {
        GetExtendedTcpTable(
            std::ptr::null_mut(),
            &mut size,
            0,
            AF_INET,
            TCP_TABLE_OWNER_PID_CONNECTIONS,
            0,
        )
    };
    let row = std::mem::size_of::<MIB_TCPROW_OWNER_PID>();
    // Room for connections made meanwhile; bounded.
    let bytes = (size as usize)
        .saturating_add(16 * row)
        .min(4 + MAX_ROWS * row);
    // u32s, so the table (of u32s) is aligned.
    let mut table = vec![0u32; bytes.div_ceil(4)];
    let mut size = (table.len() * 4) as u32;
    // SAFETY: the buffer is valid for writes of `size` bytes.
    let r = unsafe {
        GetExtendedTcpTable(
            table.as_mut_ptr().cast(),
            &mut size,
            0,
            AF_INET,
            TCP_TABLE_OWNER_PID_CONNECTIONS,
            0,
        )
    };
    if r != NO_ERROR {
        return None;
    }
    let count = (table[0] as usize).min((table.len() - 1) * 4 / row);
    // SAFETY: the table's rows follow its count, within the buffer (the
    // count is bounded by it), and are plain u32s.
    let rows = unsafe {
        std::slice::from_raw_parts(table[1..].as_ptr().cast::<MIB_TCPROW_OWNER_PID>(), count)
    };
    // The peer's end: from its port to ours, both on loopback.
    let pid = rows
        .iter()
        .find(|r| {
            r.dwLocalPort == port(peer.port())
                && r.dwRemotePort == port(ours.port())
                && r.dwLocalAddr == u32::from_ne_bytes(peer.ip().octets())
                && r.dwRemoteAddr == u32::from_ne_bytes(ours.ip().octets())
        })?
        .dwOwningPid;
    if pid == 0 {
        return None;
    }
    // SAFETY: a handle opened here, closed below; the buffer is valid for
    // writes of `len` UTF-16 units.
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if process.is_null() {
            return None;
        }
        let mut buffer = vec![0u16; 32_768];
        let mut len = buffer.len() as u32;
        let ok =
            QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, buffer.as_mut_ptr(), &mut len);
        CloseHandle(process);
        if ok == 0 || len == 0 || len as usize > buffer.len() {
            return None;
        }
        buffer.truncate(len as usize);
        Some(PathBuf::from(std::ffi::OsString::from_wide(&buffer)))
    }
}

#[cfg(not(any(
    target_os = "linux",
    target_os = "macos",
    target_os = "freebsd",
    windows
)))]
fn program(_: &Stream) -> Option<PathBuf> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn programs_compare_as_the_same_file() {
        let own = std::env::current_exe().unwrap();
        assert_eq!(comparable(&own), self::own().unwrap());
        // An update replaced the file while it ran: still this program.
        let replaced = PathBuf::from(format!("{}{REPLACED}", own.display()));
        assert_eq!(comparable(&replaced), self::own().unwrap());
        assert_ne!(comparable(Path::new("/usr/bin/env")), self::own().unwrap());
    }

    /// A connection from this process is from this program; on Linux, one
    /// from another program isn't.
    #[cfg(unix)]
    #[test]
    fn the_peer_is_told_by_its_program() {
        let dir = crate::sys::temp_dir().join(format!("picacho-peer-{}", uuid::Uuid::new_v4()));
        crate::sys::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("s");
        let listener = std::os::unix::net::UnixListener::bind(&path).unwrap();
        let _ours = std::os::unix::net::UnixStream::connect(&path).unwrap();
        let (accepted, _) = listener.accept().unwrap();
        assert!(is_picacho(&accepted));
        #[cfg(target_os = "linux")]
        if let Ok(mut child) = std::process::Command::new("python3")
            .args([
                "-I",
                "-c",
                "import socket,sys,time;s=socket.socket(socket.AF_UNIX);s.connect(sys.argv[1]);time.sleep(5)",
            ])
            .arg(&path)
            .spawn()
        {
            let (other, _) = listener.accept().unwrap();
            assert!(!is_picacho(&other));
            let _ = child.kill();
            let _ = child.wait();
        }
        let _ = crate::sys::fs::remove_dir_all(&dir);
    }
}
