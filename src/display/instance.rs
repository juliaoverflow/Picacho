//! One Picacho per data directory. Picacho may be running with no window
//! (the background process, see `resident`), so launching it again must
//! not start a second app on the same mail cache: the new process asks the
//! running one to show its window, then exits.
//!
//! The running app listens on a socket in its data directory: a Unix socket,
//! or on Windows a loopback TCP port written to a file there, with a random
//! key so other local programs can't drive it.
//!
//! Becoming the running one takes a lock on a file beside the socket, held
//! for as long as the process serves (`Serving`; the system lets go of it if
//! the process dies): two launches at once can't both replace the socket and
//! run on the same mail cache. Handing over (to the background process, or
//! back to the window) stops serving first, so the next one finds it free.
//!
//! The command line (`picacho unread`, `search`, `sync`, `lock`, `compose`:
//! `cli`) asks over the same socket and waits for an answer: a line of JSON
//! after `CLI` (`automation::Asked`), answered with one
//! (`automation::Answered`) by a `Handler` on a thread of its own, a few at
//! a time, so a long check never holds up a launch. Where the system tells
//! who connected, only this user's commands are answered. Every answer
//! lists what this Picacho can do (`automation::CAPABILITIES`), so a newer
//! command line can tell what an older Picacho lacks.
//!
//! A program that asks many things (`picacho session`, an agent) keeps one
//! connection instead (`Session`): after a `session` line it is told the
//! session is `Ready`, then writes requests a line each, `ID JSON`, as many
//! at once as it likes, and each is answered as soon as it's done, tagged
//! with its id (`Frame::Answer`), in whatever order they finish. A long
//! one tells how far it has got first (`Frame::Progress`: started, still
//! working every few seconds, a check's accounts as each is done), so a
//! program can tell a slow answer from none. The same bounds hold as for
//! single requests: lines as long, the same few workers for every
//! connection, and a few sessions at once (`MAX_SESSIONS`), each closed
//! once idle (`SESSION_IDLE`), when a line is too long or slow to come, or
//! for anything that isn't a request.
/// Whether the peer runs this same program, which alone is taken as the
/// client it says it is.
#[path = "instance_peer.rs"]
mod peer;

use crate::manage::automation::{
    self, Answered, Asked, Cancel, Failure, Progress, Reply, Stage, Watch,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    io::{BufRead, BufReader, Read, Write},
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};

/// What a second launch sends.
const SHOW: &str = "show";
/// What the background process sends to learn whether a Picacho is running,
/// without asking it to show anything.
const PING: &str = "ping";
/// What the background process asks, finding a Picacho on the socket:
/// whether that one is passing (`PASSING`: the command line answering by
/// itself, or a program's session, which lets go once done) or there to
/// stay (`LASTING`; a Picacho from before this asked never answers).
const WHO: &str = "who";
const PASSING: &str = "passing";
const LASTING: &str = "lasting";
/// How often the background process asks again while a passing Picacho
/// holds the socket.
const PASSING_EVERY: Duration = Duration::from_millis(500);
/// Before a request a launch passes on (`launch::request`): a `mailto:`
/// address or an email file to open.
const OPEN: &str = "open ";
/// Before the activation token the desktop gave a launch (Wayland's
/// xdg-activation, `XDG_ACTIVATION_TOKEN`): the window the background process
/// starts for it uses it, so the window comes forward and the launcher's
/// "starting" feedback (a bouncing or busy dock item) ends as it shows.
const ACTIVATE: &str = "activate ";
/// Before a command line's request (`automation::Asked`'s JSON), which is
/// answered on the same connection.
const CLI: &str = "cli ";
/// What a program says to keep the connection for many requests (a
/// session; see `Session`).
const SESSION: &str = "session";
/// Before the id of a session's request to cancel (`protocol.cancel`).
const CANCEL: &str = "cancel ";

/// Answers the command line's requests (`automation::answer_reporting`,
/// where the window or the background process runs), telling the `Watch`
/// how far it has got and stopping where it safely can once it says the
/// request was cancelled (both heard on sessions only).
pub type Handler = Arc<dyn Fn(Asked, Watch) -> Reply + Send + Sync>;

/// The longest command line request read: a new message's text and files
/// (`automation::MAX_BODY`, `MAX_ATTACHMENTS`) written as JSON, with room.
const MAX_CLI_LINE: u64 = 2 * 1024 * 1024;
/// The longest answer read (a search's results at most).
const MAX_REPLY: u64 = 16 * 1024 * 1024;
/// How many requests are answered at once; more are told Picacho is busy.
const MAX_WORKERS: usize = 4;
/// How long an answer may take to be written.
const REPLY_WITHIN: Duration = Duration::from_secs(5);
/// How many sessions may be open at once; more are refused as busy.
const MAX_SESSIONS: usize = 8;
/// How long a session with nothing being answered waits for a request
/// before it's closed.
const SESSION_IDLE: Duration = Duration::from_secs(10 * 60);
/// How long the rest of a session's line may take once it has begun.
const LINE_WITHIN: Duration = Duration::from_secs(10);
/// How long the rest of a frame read from a session may take (an answer
/// up to `MAX_REPLY`).
const FRAME_WITHIN: Duration = Duration::from_secs(30);
/// How often a request still being answered on a session says so.
const HEARTBEAT: Duration = Duration::from_secs(2);
/// The most frames waiting to be written to a session: progress past it
/// is dropped (answers wait for room).
const OUT_QUEUE: usize = 64;
/// The longest frame read from a session: an answer, and its id and tag.
const MAX_FRAME: u64 = MAX_REPLY + 64 * 1024;
/// The most progress frames kept for a request whose asker hasn't read
/// them yet; later ones are dropped.
const MAX_QUEUED_PROGRESS: usize = 64;
/// The most digits in a session request's id (`u64::MAX`'s).
const MAX_ID_DIGITS: usize = 20;
/// How much is read from a session at a time.
const READ_CHUNK: usize = 64 * 1024;

/// The latest launch's activation token, until it is used (`take_activation`).
static ACTIVATION: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

/// Whether `token` can be an activation token: a short run of visible ASCII,
/// as compositors make them (it goes into another process's environment).
fn usable_token(token: &str) -> bool {
    !token.is_empty() && token.len() <= 256 && token.bytes().all(|b| b.is_ascii_graphic())
}

/// The activation token this process was started with, if any.
fn launch_token() -> Option<String> {
    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    {
        std::env::var("XDG_ACTIVATION_TOKEN")
            .ok()
            .filter(|token| usable_token(token))
    }
    #[cfg(not(any(target_os = "linux", target_os = "freebsd")))]
    {
        None
    }
}

/// Passes the activation token this process was started with to the
/// Picacho running on `dir`, for the window it shows next (the command
/// line's `compose`, started from a launcher), or keeps it for the window
/// this process starts, when none runs.
pub fn pass_activation(dir: &Path) {
    let Some(token) = launch_token() else {
        return;
    };
    if forward(&socket_path(dir), &format!("{ACTIVATE}{token}")).is_err() {
        *ACTIVATION.lock().unwrap_or_else(|e| e.into_inner()) = Some(token);
    }
}

/// Keeps `token` (the tray's, for its Open) for the window opened next.
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
pub fn offer_activation(token: String) {
    if usable_token(&token) {
        *ACTIVATION.lock().unwrap_or_else(|e| e.into_inner()) = Some(token);
    }
}

/// The activation token the latest launch passed on, once.
pub fn take_activation() -> Option<String> {
    ACTIVATION.lock().unwrap_or_else(|e| e.into_inner()).take()
}

/// The outcome of [`claim`].
pub enum Claim {
    /// This is the only Picacho: it listens for later launches.
    Primary(Listener),
    /// Another Picacho is running and was asked to show its window.
    Forwarded,
    /// Another Picacho holds the lock but didn't answer: this one must not
    /// open the same mail cache.
    Busy,
}

/// The most a launch's message may be: a key and a word, or a request to
/// open. Anything longer is read no further.
const MAX_LINE: u64 = 128 + super::launch::MAX_REQUEST as u64;
/// How long a launch has to say it, in all.
const SAY_WITHIN: Duration = Duration::from_secs(2);

/// Listens for later launches; see [`Listener::serve`].
pub struct Listener {
    #[cfg(unix)]
    listener: std::os::unix::net::UnixListener,
    #[cfg(windows)]
    listener: std::net::TcpListener,
    #[cfg(windows)]
    key: String,
    /// Removed when the app quits (see [`release`]).
    path: PathBuf,
    /// The instance lock, held while this listens (`None` where the file
    /// system can't lock).
    _lock: Option<crate::sys::fs::File>,
    /// It's the command line's, answering by itself for a while
    /// (`claim_passing`): the background process waits for it to end.
    passing: bool,
}

/// How long a launch waits for a Picacho that holds the lock, but isn't
/// listening yet, to start listening.
const STARTING: Duration = Duration::from_secs(3);

fn lock_path(dir: &Path) -> PathBuf {
    dir.join("picacho.lock")
}

/// Takes the instance lock: `Ok(Some)` when this process now holds it,
/// `Ok(None)` when another does.
fn lock(dir: &Path) -> std::io::Result<Option<crate::sys::fs::File>> {
    let file = crate::sys::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(lock_path(dir))?;
    match file.try_lock() {
        Ok(()) => Ok(Some(file)),
        Err(crate::sys::fs::TryLockError::WouldBlock) => Ok(None),
        Err(crate::sys::fs::TryLockError::Error(e)) => Err(e),
    }
}

#[cfg(unix)]
fn socket_path(dir: &Path) -> PathBuf {
    dir.join("picacho.sock")
}
#[cfg(windows)]
fn socket_path(dir: &Path) -> PathBuf {
    dir.join("picacho.instance")
}

/// Hands over to a Picacho already using `dir`, or becomes the one others
/// hand over to. `None` when neither works (an unusable data directory, a
/// path too long for a socket); Picacho then just runs.
/// Makes the data directory readable by this user alone from the start:
/// made with the usual permissions, it was open to others until the store
/// restricted it, after the lock and socket were already made inside it.
///
/// One already there is used only if it is this user's: made by another
/// account (on a shared computer, beforehand, or open to all), whoever can
/// reach the socket inside could drive Picacho. Left open to others, it is
/// limited to this user before the socket is made in it.
fn private_dir(dir: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::{DirBuilderExt as _, MetadataExt as _, PermissionsExt as _};
        crate::sys::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(dir)?;
        // Where a link leads: the folder itself is what must be private.
        let meta = crate::sys::fs::metadata(dir)?;
        if !meta.is_dir() || meta.uid() != current_uid() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                "the data folder belongs to another user",
            ));
        }
        if meta.mode() & 0o077 != 0 {
            crate::sys::fs::set_permissions(dir, crate::sys::fs::Permissions::from_mode(0o700))?;
        }
        Ok(())
    }
    #[cfg(not(unix))]
    crate::sys::fs::create_dir_all(dir)
}

#[cfg(unix)]
fn current_uid() -> u32 {
    unsafe extern "C" {
        fn getuid() -> u32;
    }
    // SAFETY: getuid takes nothing and can't fail (POSIX).
    unsafe { getuid() }
}

/// The user on the other end of a Unix socket, where the system tells it.
#[cfg(unix)]
fn peer_uid(stream: &std::os::unix::net::UnixStream) -> Option<u32> {
    use std::os::fd::AsRawFd as _;
    let fd = stream.as_raw_fd();
    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    {
        #[cfg(target_os = "linux")]
        {
            let mut cred = libc::ucred {
                pid: 0,
                uid: 0,
                gid: 0,
            };
            let mut len = std::mem::size_of::<libc::ucred>() as libc::socklen_t;
            // SAFETY: `cred` and `len` are valid for writes of their sizes.
            let r = unsafe {
                libc::getsockopt(
                    fd,
                    libc::SOL_SOCKET,
                    libc::SO_PEERCRED,
                    (&raw mut cred).cast(),
                    &mut len,
                )
            };
            (r == 0).then_some(cred.uid)
        }
        #[cfg(target_os = "freebsd")]
        {
            let (mut uid, mut gid) = (0, 0);
            // SAFETY: both are valid for writes.
            (unsafe { libc::getpeereid(fd, &mut uid, &mut gid) } == 0).then_some(uid)
        }
    }
    #[cfg(target_os = "macos")]
    {
        unsafe extern "C" {
            fn getpeereid(fd: std::ffi::c_int, uid: *mut u32, gid: *mut u32) -> std::ffi::c_int;
        }
        let (mut uid, mut gid) = (0u32, 0u32);
        // SAFETY: both are valid for writes.
        (unsafe { getpeereid(fd, &mut uid, &mut gid) } == 0).then_some(uid)
    }
    #[cfg(not(any(target_os = "linux", target_os = "freebsd", target_os = "macos")))]
    {
        let _ = fd;
        None
    }
}

pub fn claim(dir: &Path, requests: &[String]) -> Option<Claim> {
    let path = socket_path(dir);
    // Read before GPUI starts (it takes the token from the environment).
    let token = launch_token();
    // What this launch was to open goes to the running Picacho first, then
    // the token its window may come forward with.
    let pass_on = |path: &Path| -> std::io::Result<()> {
        for r in requests {
            forward(path, &format!("{OPEN}{r}"))?;
        }
        if let Some(token) = &token {
            forward(path, &format!("{ACTIVATE}{token}"))?;
        }
        forward(path, SHOW)
    };
    if pass_on(&path).is_ok() {
        return Some(Claim::Forwarded);
    }
    private_dir(dir).ok()?;
    match lock(dir) {
        Ok(Some(held)) => listen(path, Some(held)).ok().map(Claim::Primary),
        // Another launch got here first and is starting: show its window
        // once it listens.
        // Or one is ending: the background process that started this one
        // (to show its window) lets go of the lock as it stops serving. The
        // lock is asked for again meanwhile; asked for only once, this
        // launch said Picacho wasn't responding should it be a moment late.
        Ok(None) => {
            let start = web_time::Instant::now();
            while start.elapsed() < STARTING {
                crate::sys::thread::sleep(Duration::from_millis(100));
                if pass_on(&path).is_ok() {
                    return Some(Claim::Forwarded);
                }
                if let Ok(Some(held)) = lock(dir) {
                    return listen(path, Some(held)).ok().map(Claim::Primary);
                }
            }
            Some(Claim::Busy)
        }
        // No locking here: as before, the socket alone.
        Err(_) => listen(path, None).ok().map(Claim::Primary),
    }
}

/// For the background process (see `resident`): listens for launches
/// unless a Picacho already runs on `dir`, which is left alone (`None`, as
/// when the socket can't be used).
/// Whether a Picacho (its window or its background process) runs on
/// `dir` now: one answers there.
pub fn running(dir: &Path) -> bool {
    forward(&socket_path(dir), PING).is_ok()
}

/// Whether a Picacho that stays runs on `dir`: one answers there, and
/// isn't the command line answering by itself for a while.
pub fn lasting(dir: &Path) -> bool {
    holder(&socket_path(dir)) == Holder::Lasting
}

/// Who holds the socket at `path`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Holder {
    Nobody,
    /// The command line answering by itself, or a program's session: it
    /// lets go once done.
    Passing,
    /// A window's or background process (or one from before `WHO`).
    Lasting,
}

fn holder(path: &Path) -> Holder {
    // One stopping hangs up without an answer, its socket gone a moment
    // later; one from before `WHO` does so each time.
    for _ in 0..5 {
        let Ok(stream) = connect_and_say(path, WHO) else {
            return Holder::Nobody;
        };
        if stream
            .set_read_timeout(Some(Duration::from_secs(2)))
            .is_err()
        {
            return Holder::Lasting;
        }
        let mut answer = String::new();
        let read = BufReader::new(stream.take(32)).read_line(&mut answer);
        if answer.trim() == PASSING {
            return Holder::Passing;
        }
        let hung_up = match read {
            Ok(n) => n == 0,
            Err(e) => e.kind() == std::io::ErrorKind::ConnectionReset,
        };
        if !hung_up {
            return Holder::Lasting;
        }
        crate::sys::thread::sleep(Duration::from_millis(100));
    }
    Holder::Lasting
}

/// For the background process: listens for launches unless a Picacho
/// already runs on `dir` and stays, which is left alone (`None`, as when
/// the socket can't be used). One that's only passing (the command line
/// answering by itself, `claim_passing`) is waited for, however long its
/// work takes: once it lets go, this takes over, unless a window it opened
/// took the socket first. One starting (the lock held, no socket yet) or
/// ending (the socket gone, the lock not yet let go of) is given a moment
/// to say which.
pub fn claim_resident(dir: &Path) -> Option<Listener> {
    let path = socket_path(dir);
    // Since when the lock has been held with nobody answering.
    let mut unanswered: Option<web_time::Instant> = None;
    loop {
        match holder(&path) {
            Holder::Lasting => return None,
            Holder::Passing => {
                unanswered = None;
                crate::sys::thread::sleep(PASSING_EVERY);
                continue;
            }
            Holder::Nobody => {}
        }
        private_dir(dir).ok()?;
        match lock(dir) {
            Ok(Some(held)) => return listen(path, Some(held)).ok(),
            Ok(None) => {
                let since = *unanswered.get_or_insert_with(web_time::Instant::now);
                // A Picacho that took the lock but never listens: it is
                // left to run.
                if since.elapsed() >= STARTING {
                    return None;
                }
                crate::sys::thread::sleep(Duration::from_millis(100));
            }
            Err(_) => return listen(path, None).ok(),
        }
    }
}

/// For the command line answering by itself (`resident::Headless`): as
/// `claim_resident`, but never waiting for another, and marked passing,
/// so a background process starting meanwhile waits for it to end rather
/// than not run.
pub fn claim_passing(dir: &Path) -> Option<Listener> {
    let path = socket_path(dir);
    if forward(&path, PING).is_ok() {
        return None;
    }
    private_dir(dir).ok()?;
    let mut listener = match lock(dir) {
        Ok(Some(held)) => listen(path, Some(held)).ok(),
        // A Picacho is starting on `dir`: it is asked instead.
        Ok(None) => None,
        Err(_) => listen(path, None).ok(),
    }?;
    listener.passing = true;
    Some(listener)
}

#[cfg(unix)]
fn forward(path: &Path, message: &str) -> std::io::Result<()> {
    let mut stream = std::os::unix::net::UnixStream::connect(path)?;
    stream.set_write_timeout(Some(Duration::from_secs(2)))?;
    writeln!(stream, "{message}")
}

/// A connection to the running Picacho, `message` already written to it.
#[cfg(unix)]
fn connect_and_say(path: &Path, message: &str) -> std::io::Result<Stream> {
    let mut stream = std::os::unix::net::UnixStream::connect(path)?;
    stream.set_write_timeout(Some(Duration::from_secs(5)))?;
    stream.write_all(message.as_bytes())?;
    stream.write_all(b"\n")?;
    stream.flush()?;
    Ok(stream)
}

#[cfg(unix)]
type Stream = std::os::unix::net::UnixStream;
#[cfg(windows)]
type Stream = std::net::TcpStream;

/// Whether the other end of `stream` is this user: where the system can't
/// tell (some Unix systems), the private folder the socket is in decides.
#[cfg(unix)]
fn peer_is_this_user(stream: &Stream) -> bool {
    match peer_uid(stream) {
        Some(uid) => uid == current_uid(),
        None => !cfg!(any(
            target_os = "linux",
            target_os = "freebsd",
            target_os = "macos"
        )),
    }
}
#[cfg(windows)]
fn peer_is_this_user(_: &Stream) -> bool {
    // The key, which only this user can read, was checked.
    true
}

/// What came of asking the running Picacho (`ask`).
#[derive(Debug)]
pub enum Exchange {
    /// Its answer, with what it can do (`Answered::peer_capabilities`).
    Answered(Answered),
    /// No Picacho runs on the data directory.
    NotRunning,
    /// It didn't answer in time.
    NoAnswer,
    /// It closed the connection without answering: a Picacho from before
    /// the command line, or one quitting.
    Unanswered,
}

/// Asks the Picacho running on `dir` for `asked` (a request, with its
/// options), waiting up to `wait` for its answer.
pub fn ask(dir: &Path, asked: impl Into<Asked>, wait: Duration) -> Exchange {
    let message = format!("{CLI}{}", automation::write(&asked.into()));
    let stream = match connect_and_say(&socket_path(dir), &message) {
        Ok(stream) => stream,
        Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => return Exchange::Unanswered,
        Err(_) => return Exchange::NotRunning,
    };
    read_reply(&stream, wait)
}

/// The answer to a request written to `stream`.
fn read_reply(stream: &Stream, wait: Duration) -> Exchange {
    if stream
        .set_read_timeout(Some(wait.max(Duration::from_millis(1))))
        .is_err()
    {
        return Exchange::Unanswered;
    }
    let mut reader = BufReader::new(stream.take(MAX_REPLY));
    let mut line = Vec::new();
    match reader.read_until(b'\n', &mut line) {
        Ok(0) => Exchange::Unanswered,
        Ok(_) => match serde_json::from_slice::<Answered>(&line) {
            Ok(mut answered) if answered.v == automation::PROTOCOL => {
                answered.capabilities.truncate(automation::MAX_CAPABILITIES);
                Exchange::Answered(answered)
            }
            _ => Exchange::Unanswered,
        },
        Err(e)
            if matches!(
                e.kind(),
                std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
            ) =>
        {
            Exchange::NoAnswer
        }
        Err(_) => Exchange::Unanswered,
    }
}

/// Writes `reply` to the command line that asked.
fn write_reply(stream: &Stream, reply: Reply) {
    let Ok(mut json) = serde_json::to_vec(&Answered::new(reply)) else {
        return;
    };
    json.push(b'\n');
    write_line(stream, &json);
}

/// One of the requests being answered (`MAX_WORKERS`), or of the sessions
/// open (`MAX_SESSIONS`), until dropped.
struct Working(Arc<AtomicUsize>);
impl Drop for Working {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
    }
}

/// One of `max` turns counted by `counter`, if one is free.
fn take_turn(counter: &Arc<AtomicUsize>, max: usize) -> Option<Working> {
    if counter.fetch_add(1, Ordering::AcqRel) >= max {
        counter.fetch_sub(1, Ordering::AcqRel);
        return None;
    }
    Some(Working(counter.clone()))
}

/// Where a request's answer, and the steps before it, go: its own
/// connection, or its session's.
trait Respond: Send + 'static {
    /// Where its steps go (never blocking), and what cancels it.
    fn watch(&self) -> Watch;
    fn reply(self, reply: Reply);
}

/// A request on a connection of its own: only its answer is written.
struct Alone(Stream);

impl Respond for Alone {
    fn watch(&self) -> Watch {
        Watch::unwatched()
    }
    fn reply(self, reply: Reply) {
        write_reply(&self.0, reply);
    }
}

/// Answers a command line's request (`json`, after `CLI`) on a thread of
/// its own, or says why it can't be.
/// Refusals before a `Host` answers are noted for the log of programs'
/// requests beside the database in `dir` (`automation::note_refused`).
fn answer(
    stream: Stream,
    json: &str,
    handler: Option<&Handler>,
    working: &Arc<AtomicUsize>,
    dir: &Arc<Path>,
) {
    let picacho = peer::is_picacho(&stream);
    match handler {
        Some(handler) => dispatch(json, handler, working, Alone(stream), dir, picacho),
        None => {
            let reply = Reply::failed(Failure::Unavailable, "");
            automation::note_refused_json(dir, json, &reply, picacho);
            write_reply(&stream, reply);
        }
    }
}

/// Reads request `json` and answers it through `respond`, on a thread of
/// its own, a few at a time (`MAX_WORKERS`, `working` counting them for
/// every connection); refused at once when it can't be read or Picacho
/// is busy. What the handler doesn't answer (refused here, cancelled
/// before it started, a panic) is noted for the log of programs' requests
/// beside the database in `dir`; the handler records the rest. Asked by
/// a peer not running this program (`picacho`: `peer::is_picacho`), it is
/// `Client::Other`'s, whatever it says.
fn dispatch<R: Respond>(
    json: &str,
    handler: &Handler,
    working: &Arc<AtomicUsize>,
    respond: R,
    dir: &Arc<Path>,
    picacho: bool,
) {
    let asked = match automation::parse(json) {
        Ok(asked) => automation::from_peer(asked, picacho),
        Err(reply) => {
            automation::note_unreadable(dir, Some(json), &reply, picacho);
            return respond.reply(reply);
        }
    };
    let asker = automation::Asker::of(&asked);
    let Some(turn) = take_turn(working, MAX_WORKERS) else {
        let reply = Reply::failed(Failure::Busy, "");
        asker.note(dir, &reply);
        return respond.reply(reply);
    };
    let handler = handler.clone();
    let (noting, noted) = (asker.clone(), dir.clone());
    // Kept here too, to say Picacho is busy should no thread start.
    let slot = Arc::new(Mutex::new(Some(respond)));
    let taken = slot.clone();
    let spawned = crate::sys::thread::Builder::new()
        .name("picacho-command".into())
        .spawn(move || {
            let Some(respond) = taken.lock().unwrap_or_else(|e| e.into_inner()).take() else {
                return;
            };
            let watch = respond.watch();
            // Cancelled before it started: nothing was done.
            if watch.cancelled() {
                drop(turn);
                let reply = Reply::failed(Failure::Cancelled, "");
                noting.note(&noted, &reply);
                return respond.reply(reply);
            }
            watch.tell(Progress::at(Stage::Started));
            let reply =
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| handler(asked, watch)))
                    .unwrap_or_else(|_| {
                        // The handler never got to record it.
                        let reply = Reply::failed(Failure::Internal, "");
                        noting.note(&noted, &reply);
                        reply
                    });
            // Done: the next request may start while this one's answer
            // is written.
            drop(turn);
            respond.reply(reply);
        });
    if spawned.is_err()
        && let Some(respond) = slot.lock().unwrap_or_else(|e| e.into_inner()).take()
    {
        let reply = Reply::failed(Failure::Busy, "");
        asker.note(dir, &reply);
        respond.reply(reply);
    }
}

/// What a session's connection carries back, a line of JSON each.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "frame", rename_all = "snake_case")]
pub enum Frame {
    /// The session is open: what the Picacho answering can do, and how
    /// many requests it answers at once (more are answered as busy).
    Ready {
        v: u32,
        capabilities: Vec<String>,
        max_in_flight: usize,
    },
    /// How far request `id` has got.
    Progress { id: u64, progress: Progress },
    /// Request `id`'s answer: nothing more comes for it.
    Answer { id: u64, answered: Answered },
    /// The session can't be opened, or a line wasn't a request (an id
    /// that can't be read or is in use, a line too long or slow): the
    /// connection closes once what's being answered is.
    Refused { answered: Answered },
}

impl Frame {
    /// The session's first frame, from this Picacho.
    fn ready() -> Self {
        Frame::Ready {
            v: automation::PROTOCOL,
            capabilities: automation::CAPABILITIES
                .iter()
                .map(|c| (*c).to_owned())
                .collect(),
            max_in_flight: MAX_WORKERS,
        }
    }

    fn refused(reply: Reply) -> Self {
        Frame::Refused {
            answered: Answered::new(reply),
        }
    }

    /// It as a line.
    pub fn line(&self) -> Option<Vec<u8>> {
        let mut json = serde_json::to_vec(self).ok()?;
        json.push(b'\n');
        Some(json)
    }
}

/// Why no more lines come (`Lines::next`).
#[derive(Debug, PartialEq, Eq)]
enum LineEnd {
    /// The other end closed it.
    Closed,
    /// No line began in time.
    Idle,
    /// A line began but didn't end in time.
    Slow,
    /// A line longer than allowed.
    TooLong,
    /// The connection failed.
    Failed,
}

/// The lines read off a connection, each within limits of length and time;
/// what came after one is kept for the next.
struct Lines<S> {
    stream: S,
    pending: Vec<u8>,
    /// How much of `pending` holds no line's end.
    scanned: usize,
    chunk: Box<[u8]>,
}

impl<S> Lines<S>
where
    S: Timed,
    for<'a> &'a S: Read,
{
    /// The lines on `stream`, after `pending` (what was read of it before).
    fn new(stream: S, pending: Vec<u8>) -> Self {
        Self {
            stream,
            pending,
            scanned: 0,
            chunk: vec![0; READ_CHUNK].into_boxed_slice(),
        }
    }

    /// The next line, without its end: at most `max` bytes, begun within
    /// `idle` (`None`: waiting as long as it takes) and ended `within` of
    /// beginning.
    fn next(
        &mut self,
        max: u64,
        idle: Option<Duration>,
        within: Duration,
    ) -> Result<Vec<u8>, LineEnd> {
        let mut began = (!self.pending.is_empty()).then(Instant::now);
        loop {
            if let Some(at) = self.pending[self.scanned..]
                .iter()
                .position(|&b| b == b'\n')
            {
                let end = self.scanned + at;
                self.scanned = 0;
                if end as u64 > max {
                    return Err(LineEnd::TooLong);
                }
                let mut line: Vec<u8> = self.pending.drain(..=end).collect();
                line.pop();
                // A long line's room isn't kept for the next ones.
                if self.pending.capacity() > 4 * READ_CHUNK {
                    self.pending.shrink_to(READ_CHUNK);
                }
                return Ok(line);
            }
            self.scanned = self.pending.len();
            if self.pending.len() as u64 > max {
                return Err(LineEnd::TooLong);
            }
            let wait = match began {
                None => idle,
                Some(at) => Some(
                    within
                        .checked_sub(at.elapsed())
                        .filter(|left| !left.is_zero())
                        .ok_or(LineEnd::Slow)?,
                ),
            };
            self.stream.wait(wait).map_err(|_| LineEnd::Failed)?;
            match (&self.stream).read(&mut self.chunk) {
                Ok(0) => return Err(LineEnd::Closed),
                Ok(n) => {
                    began.get_or_insert_with(Instant::now);
                    self.pending.extend_from_slice(&self.chunk[..n]);
                }
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                Err(e)
                    if matches!(
                        e.kind(),
                        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                    ) =>
                {
                    return Err(if began.is_some() {
                        LineEnd::Slow
                    } else {
                        LineEnd::Idle
                    });
                }
                Err(_) => return Err(LineEnd::Failed),
            }
        }
    }
}

/// A session request line's id and JSON (`ID JSON`): the id up to
/// `MAX_ID_DIGITS` digits.
fn request_line(line: &[u8]) -> Option<(u64, &str)> {
    let line = std::str::from_utf8(line).ok()?;
    let (id, json) = line.split_once(' ')?;
    if id.is_empty() || id.len() > MAX_ID_DIGITS || !id.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some((id.parse().ok()?, json))
}

/// The requests being answered on a session, with when each was taken.
type InFlight = Arc<Mutex<HashMap<u64, Flying>>>;

/// A request being answered on a session.
struct Flying {
    since: Instant,
    cancel: Cancel,
}

fn lock_flying(in_flight: &InFlight) -> std::sync::MutexGuard<'_, HashMap<u64, Flying>> {
    in_flight.lock().unwrap_or_else(|e| e.into_inner())
}

/// Cancels every request `in_flight`: its session went away.
fn cancel_all(in_flight: &InFlight) {
    for flying in lock_flying(in_flight).values() {
        flying.cancel.cancel();
    }
}

/// What a session's `cancel ID` line names.
fn cancel_line(line: &[u8]) -> Option<u64> {
    let id = line.strip_prefix(CANCEL.as_bytes())?;
    if id.is_empty() || id.len() > MAX_ID_DIGITS || !id.iter().all(u8::is_ascii_digit) {
        return None;
    }
    std::str::from_utf8(id).ok()?.parse().ok()
}

/// Milliseconds since `since`.
fn elapsed_ms(since: Instant) -> u64 {
    u64::try_from(since.elapsed().as_millis()).unwrap_or(u64::MAX)
}

/// A request on a session: its steps and answer are queued for the
/// session's writer, tagged with its id.
struct InSession {
    id: u64,
    out: mpsc::SyncSender<Vec<u8>>,
    in_flight: InFlight,
    since: Instant,
    cancel: Cancel,
    /// Its answer was queued: nothing more is told of it (a window's
    /// check forgotten late may still tell an account).
    answered: Arc<AtomicBool>,
}

impl Respond for InSession {
    fn watch(&self) -> Watch {
        let (id, out, since) = (self.id, self.out.clone(), self.since);
        let answered = self.answered.clone();
        let report = Arc::new(move |mut progress: Progress| {
            if answered.load(Ordering::Acquire) {
                return;
            }
            progress.elapsed_ms = elapsed_ms(since);
            if let Some(line) = (Frame::Progress { id, progress }).line() {
                // Dropped when the session is behind: a hint only.
                let _ = out.try_send(line);
            }
        });
        Watch::new(report, self.cancel.clone())
    }
    fn reply(self, reply: Reply) {
        self.answered.store(true, Ordering::Release);
        let answered = Answered::new(reply);
        if let Some(line) = (Frame::Answer {
            id: self.id,
            answered,
        })
        .line()
        {
            // Queued before it's no longer in flight: the writer ends
            // only once nothing is, with all it was given written.
            let _ = self.out.send(line);
        }
        lock_flying(&self.in_flight).remove(&self.id);
    }
}

/// Opens a session on `stream`, after its `session` line (`rest`: what
/// came after it), on a thread of its own; refused as busy past
/// `MAX_SESSIONS` (`sessions` counts them), as unavailable without a
/// handler. Refusals are noted for the log of programs' requests beside
/// the database in `dir`.
fn open_session(
    stream: Stream,
    rest: Vec<u8>,
    handler: Option<&Handler>,
    working: &Arc<AtomicUsize>,
    sessions: &Arc<AtomicUsize>,
    dir: &Arc<Path>,
) {
    let picacho = peer::is_picacho(&stream);
    let refuse = |stream: &Stream, reply: Reply| {
        automation::note_unreadable(dir, None, &reply, picacho);
        if let Some(line) = Frame::refused(reply).line() {
            write_line(stream, &line);
        }
    };
    let Some(handler) = handler else {
        return refuse(&stream, Reply::failed(Failure::Unavailable, ""));
    };
    let Some(open) = take_turn(sessions, MAX_SESSIONS) else {
        return refuse(&stream, Reply::failed(Failure::Busy, ""));
    };
    let spare = stream.try_clone();
    let (handler, working, noted) = (handler.clone(), working.clone(), dir.clone());
    let spawned = crate::sys::thread::Builder::new()
        .name("picacho-session".into())
        .spawn(move || serve_session(stream, rest, handler, working, open, noted, picacho));
    if spawned.is_err()
        && let Ok(spare) = spare
    {
        refuse(&spare, Reply::failed(Failure::Busy, ""));
    }
}

/// Writes `line` to `stream` within `REPLY_WITHIN`.
fn write_line(stream: &Stream, line: &[u8]) {
    // Made blocking again where reading made it not (`Timed`).
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_write_timeout(Some(REPLY_WITHIN));
    let mut writer = stream;
    let _ = writer.write_all(line);
    let _ = writer.flush();
}

/// Answers a session's requests until it closes: read here, answered by
/// workers, written by a writer of its own (which holds `open`, the
/// session's turn, until it's done).
fn serve_session(
    stream: Stream,
    rest: Vec<u8>,
    handler: Handler,
    working: Arc<AtomicUsize>,
    open: Working,
    dir: Arc<Path>,
    picacho: bool,
) {
    // Made blocking again where reading the first line made it not.
    let _ = stream.set_nonblocking(false);
    let Ok(to_write) = stream.try_clone() else {
        return;
    };
    let (out, outgoing) = mpsc::sync_channel::<Vec<u8>>(OUT_QUEUE);
    let in_flight: InFlight = Arc::default();
    let reading = Arc::new(AtomicBool::new(true));
    let writer = {
        let (in_flight, reading) = (in_flight.clone(), reading.clone());
        crate::sys::thread::Builder::new()
            .name("picacho-session-out".into())
            .spawn(move || write_session(to_write, outgoing, in_flight, reading, open))
    };
    if writer.is_err() {
        return;
    }
    let say = |frame: Frame| {
        if let Some(line) = frame.line() {
            let _ = out.send(line);
        }
    };
    // The session refused as a whole: noted for the log of programs'
    // requests, with nothing of what was sent.
    let refuse = |reply: Reply| {
        automation::note_unreadable(&dir, None, &reply, picacho);
        say(Frame::refused(reply));
    };
    say(Frame::ready());
    let mut lines = Lines::new(stream, rest);
    loop {
        let line = match lines.next(MAX_CLI_LINE, Some(SESSION_IDLE), LINE_WITHIN) {
            Ok(line) => line,
            // Idle while something is still being answered: kept open.
            Err(LineEnd::Idle) if !lock_flying(&in_flight).is_empty() => continue,
            Err(LineEnd::TooLong) => {
                refuse(Reply::failed(Failure::TooLarge, "line"));
                break;
            }
            Err(LineEnd::Slow) => {
                refuse(Reply::failed(Failure::BadRequest, "line"));
                break;
            }
            Err(_) => break,
        };
        // Stops what it names where that's safe; its answer comes as
        // ever (cancelled, or what it came to). One no longer in flight
        // (answered meanwhile) is passed by.
        if let Some(id) = cancel_line(&line) {
            if let Some(flying) = lock_flying(&in_flight).get(&id) {
                flying.cancel.cancel();
            }
            continue;
        }
        let Some((id, json)) = request_line(&line) else {
            refuse(Reply::failed(Failure::BadRequest, "id"));
            break;
        };
        let cancel = {
            let mut flying = lock_flying(&in_flight);
            // Its answer couldn't be told from the other's.
            if flying.contains_key(&id) {
                drop(flying);
                let reply = Reply::failed(Failure::BadRequest, "id");
                automation::note_refused_json(&dir, json, &reply, picacho);
                say(Frame::refused(reply));
                break;
            }
            if flying.len() >= MAX_WORKERS {
                drop(flying);
                let reply = Reply::failed(Failure::Busy, "");
                automation::note_refused_json(&dir, json, &reply, picacho);
                say(Frame::Answer {
                    id,
                    answered: Answered::new(reply),
                });
                continue;
            }
            let cancel = Cancel::new();
            flying.insert(
                id,
                Flying {
                    since: Instant::now(),
                    cancel: cancel.clone(),
                },
            );
            cancel
        };
        let respond = InSession {
            id,
            out: out.clone(),
            in_flight: in_flight.clone(),
            since: Instant::now(),
            cancel,
            answered: Arc::default(),
        };
        dispatch(json, &handler, &working, respond, &dir, picacho);
    }
    reading.store(false, Ordering::Release);
}

/// Writes a session's frames as they're queued, and every `HEARTBEAT`
/// that each request in flight is still being answered; ends once the
/// session is read no more and nothing is in flight, or writing fails
/// (the connection is shut, so reading ends too, and what's in flight is
/// cancelled: nobody is left to answer; a client gone is found within a
/// `HEARTBEAT`).
fn write_session(
    stream: Stream,
    outgoing: mpsc::Receiver<Vec<u8>>,
    in_flight: InFlight,
    reading: Arc<AtomicBool>,
    _open: Working,
) {
    let _ = stream.set_write_timeout(Some(REPLY_WITHIN));
    let mut writer = &stream;
    let mut beat = Instant::now() + HEARTBEAT;
    'session: loop {
        match outgoing.recv_timeout(beat.saturating_duration_since(Instant::now())) {
            Ok(line) => {
                if writer.write_all(&line).is_err() {
                    cancel_all(&in_flight);
                    break;
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                beat = Instant::now() + HEARTBEAT;
                let flying: Vec<(u64, Instant)> = lock_flying(&in_flight)
                    .iter()
                    .map(|(id, flying)| (*id, flying.since))
                    .collect();
                if flying.is_empty() && !reading.load(Ordering::Acquire) {
                    break;
                }
                for (id, since) in flying {
                    let progress = Progress {
                        elapsed_ms: elapsed_ms(since),
                        ..Progress::at(Stage::Working)
                    };
                    let Some(line) = (Frame::Progress { id, progress }).line() else {
                        continue;
                    };
                    if writer.write_all(&line).is_err() {
                        cancel_all(&in_flight);
                        break 'session;
                    }
                }
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }
    let _ = stream.shutdown(std::net::Shutdown::Both);
}

/// Why a session couldn't be opened (`Session::open`).
#[derive(Debug)]
pub enum Unopened {
    /// No Picacho runs on the data directory.
    NotRunning,
    /// It didn't say the session was open in time.
    NoAnswer,
    /// It closed the connection: a Picacho from before sessions, or one
    /// quitting.
    Unsupported,
    /// It refused: busy with other sessions, or answering no requests.
    Refused,
}

/// What reaches a request asked on a session.
enum Incoming {
    Progress(Progress),
    Answer(Answered),
}

/// A request asked on a session, waiting for its answer.
struct Waiting {
    tx: mpsc::Sender<Incoming>,
    /// Progress frames sent it and not read yet.
    queued: Arc<AtomicUsize>,
}

/// How often a request asked on a session looks whether it was stopped
/// (`Session::ask_until`).
const STOP_EVERY: Duration = Duration::from_millis(100);

/// What a session's reader shares with those asking.
#[derive(Default)]
struct Joined {
    waiting: Mutex<HashMap<u64, Waiting>>,
    open: AtomicBool,
}

impl Joined {
    fn waiting(&self) -> std::sync::MutexGuard<'_, HashMap<u64, Waiting>> {
        self.waiting.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// One connection to the running Picacho for many requests, asked from
/// any number of threads at once (`ask`), each answered as soon as it's
/// done and telling how far it has got meanwhile. Dropped, it closes.
pub struct Session {
    writer: Mutex<Stream>,
    joined: Arc<Joined>,
    next: AtomicU64,
    capabilities: Vec<String>,
    max_in_flight: usize,
}

impl Session {
    /// Opens a session with the Picacho running on `dir`, waiting up to
    /// `wait` for it to say it's open.
    pub fn open(dir: &Path, wait: Duration) -> Result<Session, Unopened> {
        let stream = match connect_and_say(&socket_path(dir), SESSION) {
            Ok(stream) => stream,
            Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => {
                return Err(Unopened::Unsupported);
            }
            Err(_) => return Err(Unopened::NotRunning),
        };
        Self::join(stream, wait)
    }

    /// The session `stream` (its `session` line written) opens.
    fn join(stream: Stream, wait: Duration) -> Result<Session, Unopened> {
        let reader = stream.try_clone().map_err(|_| Unopened::Unsupported)?;
        let mut lines = Lines::new(reader, Vec::new());
        let first = match lines.next(
            MAX_FRAME,
            Some(wait.max(Duration::from_millis(1))),
            FRAME_WITHIN,
        ) {
            Ok(line) => line,
            Err(LineEnd::Idle | LineEnd::Slow) => return Err(Unopened::NoAnswer),
            Err(_) => return Err(Unopened::Unsupported),
        };
        let (mut capabilities, max_in_flight) = match serde_json::from_slice::<Frame>(&first) {
            Ok(Frame::Ready {
                v,
                capabilities,
                max_in_flight,
            }) if v == automation::PROTOCOL => (capabilities, max_in_flight),
            Ok(Frame::Refused { .. }) => return Err(Unopened::Refused),
            _ => return Err(Unopened::Unsupported),
        };
        capabilities.truncate(automation::MAX_CAPABILITIES);
        capabilities.retain(|c| automation::capability_name_ok(c));
        let joined = Arc::new(Joined {
            waiting: Mutex::default(),
            open: AtomicBool::new(true),
        });
        let reading = joined.clone();
        crate::sys::thread::Builder::new()
            .name("picacho-session-in".into())
            .spawn(move || read_frames(lines, &reading))
            .map_err(|_| Unopened::Unsupported)?;
        Ok(Session {
            writer: Mutex::new(stream),
            joined,
            next: AtomicU64::new(1),
            capabilities,
            max_in_flight: max_in_flight.clamp(1, MAX_WORKERS * 4),
        })
    }

    /// What the Picacho answering can do (`automation::CAPABILITIES`).
    pub fn capabilities(&self) -> &[String] {
        &self.capabilities
    }

    /// How many requests it answers at once.
    pub fn max_in_flight(&self) -> usize {
        self.max_in_flight
    }

    /// Whether the connection is still open.
    pub fn is_open(&self) -> bool {
        self.joined.open.load(Ordering::Acquire)
    }

    /// Asks for `asked`, waiting up to `wait` for its answer and calling
    /// `progress` with each step told before it.
    #[cfg(all(test, unix))]
    pub fn ask(
        &self,
        asked: impl Into<Asked>,
        wait: Duration,
        progress: impl FnMut(&Progress),
    ) -> Exchange {
        self.ask_until(asked, wait, progress, &|| false)
    }

    /// `ask`, no longer waiting once `stopped` says so (looked at every
    /// `STOP_EVERY`): Picacho is told to cancel it (`protocol.cancel`,
    /// where it can), its answer when it comes is dropped, and it's said
    /// `NoAnswer`. What it changed meanwhile stays changed.
    pub fn ask_until(
        &self,
        asked: impl Into<Asked>,
        wait: Duration,
        progress: impl FnMut(&Progress),
        stopped: &dyn Fn() -> bool,
    ) -> Exchange {
        self.exchange(asked.into(), wait, progress, stopped, false)
    }

    /// `ask`, Picacho told to cancel it once `cancelled` says so, but its
    /// answer still waited for: `Failure::Cancelled`, or what it came to
    /// where it was too far along to stop (a change done in full, its undo
    /// token with it). A Picacho without `protocol.cancel` finishes it.
    pub fn ask_cancellable(
        &self,
        asked: impl Into<Asked>,
        wait: Duration,
        progress: impl FnMut(&Progress),
        cancelled: &dyn Fn() -> bool,
    ) -> Exchange {
        self.exchange(asked.into(), wait, progress, cancelled, true)
    }

    /// Whether the Picacho answering takes `cancel ID` lines.
    fn cancels(&self) -> bool {
        self.capabilities.iter().any(|c| c == "protocol.cancel")
    }

    /// Tells the Picacho answering to cancel request `id`, where it can
    /// (an older one would end the session over a line it can't read).
    fn send_cancel(&self, id: u64) {
        if !self.cancels() || !self.is_open() {
            return;
        }
        let writer = self.writer.lock().unwrap_or_else(|e| e.into_inner());
        let mut writer = &*writer;
        let _ = writer
            .write_all(format!("{CANCEL}{id}\n").as_bytes())
            .and_then(|()| writer.flush());
    }

    /// Asks `asked` as `ask_until` (`keep_waiting` false) or
    /// `ask_cancellable` (true) do; a request no longer waited for once
    /// `wait` is over is cancelled too, as nobody will read its answer.
    fn exchange(
        &self,
        asked: Asked,
        wait: Duration,
        mut progress: impl FnMut(&Progress),
        stop: &dyn Fn() -> bool,
        keep_waiting: bool,
    ) -> Exchange {
        let id = self.next.fetch_add(1, Ordering::Relaxed);
        let line = format!("{id} {}\n", automation::write(&asked));
        // Picacho would close the session for it.
        if line.len() as u64 > MAX_CLI_LINE {
            return Exchange::Answered(Answered::new(Reply::failed(Failure::TooLarge, "request")));
        }
        let (tx, rx) = mpsc::channel();
        let queued = Arc::new(AtomicUsize::new(0));
        self.joined.waiting().insert(
            id,
            Waiting {
                tx,
                queued: queued.clone(),
            },
        );
        let forget = || {
            self.joined.waiting().remove(&id);
        };
        // Closed meanwhile: nothing will answer (the reader let go of
        // those waiting before it said so).
        if !self.is_open() {
            forget();
            return Exchange::Unanswered;
        }
        let written = {
            let writer = self.writer.lock().unwrap_or_else(|e| e.into_inner());
            let mut writer = &*writer;
            writer
                .write_all(line.as_bytes())
                .and_then(|()| writer.flush())
        };
        if written.is_err() {
            forget();
            return Exchange::Unanswered;
        }
        let deadline = Instant::now() + wait;
        let mut cancelled = false;
        loop {
            if !cancelled && stop() {
                cancelled = true;
                self.send_cancel(id);
                if !keep_waiting {
                    forget();
                    return Exchange::NoAnswer;
                }
            }
            let left = deadline.saturating_duration_since(Instant::now());
            match rx.recv_timeout(left.min(STOP_EVERY)) {
                Err(mpsc::RecvTimeoutError::Timeout) if !left.is_zero() => {}
                Ok(Incoming::Progress(step)) => {
                    queued.fetch_sub(1, Ordering::AcqRel);
                    progress(&step);
                }
                Ok(Incoming::Answer(mut answered)) => {
                    if answered.v != automation::PROTOCOL {
                        return Exchange::Unanswered;
                    }
                    answered.capabilities.truncate(automation::MAX_CAPABILITIES);
                    return Exchange::Answered(answered);
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    forget();
                    if !cancelled {
                        self.send_cancel(id);
                    }
                    return Exchange::NoAnswer;
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => return Exchange::Unanswered,
            }
        }
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let writer = self.writer.lock().unwrap_or_else(|e| e.into_inner());
        let _ = writer.shutdown(std::net::Shutdown::Both);
    }
}

/// Hands a session's frames to the requests they're for until it closes,
/// then lets go of those still waiting (they're unanswered).
fn read_frames(mut lines: Lines<Stream>, joined: &Joined) {
    while let Ok(line) = lines.next(MAX_FRAME, None, FRAME_WITHIN) {
        // A frame a newer Picacho added, or one not understood: passed by.
        let Ok(frame) = serde_json::from_slice::<Frame>(&line) else {
            continue;
        };
        match frame {
            Frame::Progress { id, progress } => {
                let waiting = joined.waiting();
                if let Some(w) = waiting.get(&id)
                    && w.queued.load(Ordering::Acquire) < MAX_QUEUED_PROGRESS
                {
                    w.queued.fetch_add(1, Ordering::AcqRel);
                    let _ = w.tx.send(Incoming::Progress(progress));
                }
            }
            Frame::Answer { id, answered } => {
                if let Some(w) = joined.waiting().remove(&id) {
                    let _ = w.tx.send(Incoming::Answer(answered));
                }
            }
            Frame::Refused { .. } => break,
            Frame::Ready { .. } => {}
        }
    }
    joined.open.store(false, Ordering::Release);
    joined.waiting().clear();
}

#[cfg(unix)]
fn listen(path: PathBuf, lock: Option<crate::sys::fs::File>) -> std::io::Result<Listener> {
    use std::os::unix::fs::PermissionsExt;
    // Nobody answered: the file is left from a Picacho that didn't quit
    // cleanly.
    let _ = crate::sys::fs::remove_file(&path);
    let listener = std::os::unix::net::UnixListener::bind(&path)?;
    let _ = crate::sys::fs::set_permissions(&path, crate::sys::fs::Permissions::from_mode(0o600));
    Ok(Listener {
        listener,
        path,
        _lock: lock,
        passing: false,
    })
}

#[cfg(windows)]
fn forward(path: &Path, message: &str) -> std::io::Result<()> {
    connect_and_say(path, message).map(drop)
}

/// A connection to the running Picacho, `message` (after the key) already
/// written to it.
#[cfg(windows)]
fn connect_and_say(path: &Path, message: &str) -> std::io::Result<Stream> {
    // The port and key are a short line: anything longer isn't Picacho's.
    let mut saved = String::new();
    crate::sys::fs::File::open(path)?
        .take(256)
        .read_to_string(&mut saved)?;
    let (port, key) = saved
        .trim()
        .split_once(' ')
        .ok_or(std::io::ErrorKind::InvalidData)?;
    let port: u16 = port.parse().map_err(|_| std::io::ErrorKind::InvalidData)?;
    let address = std::net::SocketAddr::from(([127, 0, 0, 1], port));
    let mut stream = std::net::TcpStream::connect_timeout(&address, Duration::from_secs(1))?;
    stream.set_write_timeout(Some(Duration::from_secs(5)))?;
    stream.write_all(format!("{key} {message}\n").as_bytes())?;
    stream.flush()?;
    Ok(stream)
}

/// Windows has no Unix sockets for every version Picacho runs on: a port on
/// the loopback address, and a key only this user can read (the file is in
/// the data directory, limited to this user first), so other accounts on
/// the computer can't open Picacho's window.
#[cfg(windows)]
fn listen(path: PathBuf, lock: Option<crate::sys::fs::File>) -> std::io::Result<Listener> {
    // Best effort, as in `Store::open`: FAT and some network drives keep no
    // access lists, and Picacho still runs there.
    if let Some(dir) = path.parent() {
        let _ = super::windows::restrict_to_user(dir);
    }
    let listener = std::net::TcpListener::bind(("127.0.0.1", 0))?;
    let port = listener.local_addr()?.port();
    let key = uuid::Uuid::new_v4().simple().to_string();
    crate::sys::fs::write(&path, format!("{port} {key}"))?;
    Ok(Listener {
        listener,
        key,
        path,
        _lock: lock,
        passing: false,
    })
}

impl Listener {
    /// Answers later launches on a thread of its own for the rest of the
    /// process, calling `show` for each; it returns false once the app is
    /// gone. The command line's requests go to `cli` (refused without
    /// one).
    ///
    /// The `Serving` returned holds the instance lock: stopping it (or
    /// dropping it) removes the socket, then lets go of the lock, so
    /// another Picacho may start on the data directory while this process
    /// goes on (handing over to the window or the background process).
    pub fn serve(
        mut self,
        mut show: impl FnMut() -> bool + Send + 'static,
        cli: Option<Handler>,
    ) -> Serving {
        let path = self.path.clone();
        // The data directory: where refusals are noted for the log of
        // programs' requests (`automation::note_refused`).
        let dir: Arc<Path> = Arc::from(path.parent().unwrap_or(Path::new(".")));
        let lock = self._lock.take();
        let passing = self.passing;
        let working = Arc::new(AtomicUsize::new(0));
        let sessions = Arc::new(AtomicUsize::new(0));
        let stop = Arc::new(AtomicBool::new(false));
        let stopping = stop.clone();
        let spawned = crate::sys::thread::Builder::new()
            .name("picacho-instance".into())
            .spawn(move || {
                for stream in self.listener.incoming() {
                    if stopping.load(Ordering::Acquire) {
                        break;
                    }
                    let Ok(stream) = stream else {
                        continue;
                    };
                    // Only this user's launches (where the system says
                    // who connected); the folder is this user's alone too.
                    #[cfg(unix)]
                    if peer_uid(&stream).is_some_and(|uid| uid != current_uid()) {
                        continue;
                    }
                    // A launch that connects and says nothing, or a great
                    // deal slowly, can't hold the next one up for long: a
                    // few bytes, within a deadline for them all.
                    let Some((line, rest)) = read_first(&stream) else {
                        continue;
                    };
                    // Stopped while it was being read: it's another
                    // Picacho's to answer now.
                    if stopping.load(Ordering::Acquire) {
                        break;
                    }
                    #[cfg(windows)]
                    let line = match line.trim_start().split_once(' ') {
                        Some((key, rest)) if constant_time_eq(key, &self.key) => rest.to_owned(),
                        _ => continue,
                    };
                    if line.trim() == WHO {
                        let answer = if passing { PASSING } else { LASTING };
                        write_line(&stream, format!("{answer}\n").as_bytes());
                        continue;
                    }
                    if line.trim() == SESSION {
                        if peer_is_this_user(&stream) {
                            open_session(stream, rest, cli.as_ref(), &working, &sessions, &dir);
                        }
                        continue;
                    }
                    if let Some(json) = line.strip_prefix(CLI) {
                        // What it shows of the mail goes to this user alone.
                        if peer_is_this_user(&stream) {
                            answer(stream, json, cli.as_ref(), &working, &dir);
                        }
                        continue;
                    }
                    if let Some(request) = line.strip_prefix(OPEN) {
                        // Checked again: anyone who can reach the socket
                        // could send anything.
                        if let Some(request) = super::launch::request(request) {
                            super::launch::push(request);
                        }
                        continue;
                    }
                    if let Some(token) = line.strip_prefix(ACTIVATE) {
                        let token = token.trim();
                        if usable_token(token) {
                            *ACTIVATION.lock().unwrap_or_else(|e| e.into_inner()) =
                                Some(token.to_owned());
                        }
                        continue;
                    }
                    if line.trim() == SHOW && !show() {
                        // The app is gone.
                        break;
                    }
                }
            });
        if spawned.is_err() {
            eprintln!("Picacho: later launches can't reach this one");
        }
        Serving { path, stop, lock }
    }
}

/// A listener being served (`Listener::serve`), and the instance lock,
/// held until it's stopped or dropped.
pub struct Serving {
    path: PathBuf,
    stop: Arc<AtomicBool>,
    /// The instance lock (`None` where the file system can't lock).
    lock: Option<crate::sys::fs::File>,
}

impl Serving {
    /// The socket (or, on Windows, the port file).
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Stops listening: the socket is removed, then the instance lock let
    /// go of, at once. Sessions and requests under way finish on their own
    /// threads.
    pub fn stop(self) {
        drop(self);
    }
}

impl AsRef<Path> for Serving {
    fn as_ref(&self) -> &Path {
        &self.path
    }
}

impl Drop for Serving {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        // Woken from waiting for the next connection, while the socket is
        // still there to reach.
        let _ = forward(&self.path, PING);
        // The socket goes before the lock: a Picacho that takes the lock
        // makes a socket of its own there, which mustn't be removed.
        release(&self.path);
        // Let go of, not only closed: a program being started at this moment
        // has the file too, and would hold the lock until it runs.
        if let Some(lock) = self.lock.take() {
            let _ = lock.unlock();
        }
    }
}

/// Whether the key a launch sent is `key`, compared in constant time.
#[cfg(windows)]
fn constant_time_eq(sent: &str, key: &str) -> bool {
    sent.len() == key.len()
        && sent
            .bytes()
            .zip(key.bytes())
            .fold(0u8, |acc, (a, b)| acc | (a ^ b))
            == 0
}

/// Whether what a launch has sent so far starts a command line's request
/// (on Windows, after its key): it may then be as long as `MAX_CLI_LINE`.
fn starts_command(sent: &[u8]) -> bool {
    let cli = CLI.as_bytes();
    sent.starts_with(cli)
        || sent
            .iter()
            .position(|&b| b == b' ')
            .is_some_and(|space| sent[space + 1..].starts_with(cli))
}

/// The line a launch sends, read within `SAY_WITHIN` and `MAX_LINE` (or
/// `MAX_CLI_LINE` for a command line's request).
#[cfg(all(test, unix))]
fn read_message<S>(stream: &S) -> Option<String>
where
    S: Timed,
    for<'a> &'a S: Read,
{
    read_first(stream).map(|(line, _)| line)
}

/// As `read_message`, with what came after the line already read (a
/// session's first requests).
fn read_first<S>(stream: &S) -> Option<(String, Vec<u8>)>
where
    S: Timed,
    for<'a> &'a S: Read,
{
    let deadline = web_time::Instant::now() + SAY_WITHIN;
    let mut reader = BufReader::new(stream.take(MAX_LINE));
    let mut line = Vec::new();
    let mut rest = Vec::new();
    let mut longer = false;
    loop {
        let left = deadline.checked_duration_since(web_time::Instant::now())?;
        if left.is_zero() {
            return None;
        }
        reader.get_ref().get_ref().timeout(left).ok()?;
        let buffer = reader.fill_buf().ok()?;
        if buffer.is_empty() {
            // `MAX_LINE` reached by a command line's request: it may go on.
            if !longer && reader.get_ref().limit() == 0 && starts_command(&line) {
                longer = true;
                reader.get_mut().set_limit(MAX_CLI_LINE - MAX_LINE);
                continue;
            }
            // Closed, or the limit reached.
            break;
        }
        if let Some(end) = buffer.iter().position(|&b| b == b'\n') {
            line.extend_from_slice(&buffer[..end]);
            rest.extend_from_slice(&buffer[end + 1..]);
            break;
        }
        let n = buffer.len();
        line.extend_from_slice(buffer);
        reader.consume(n);
    }
    Some((String::from_utf8(line).ok()?, rest))
}

/// A stream whose reads can be given a timeout.
trait Timed {
    fn timeout(&self, left: Duration) -> std::io::Result<()> {
        self.wait(Some(left))
    }
    /// Reads wait up to `left`, or as long as it takes for `None`.
    fn wait(&self, left: Option<Duration>) -> std::io::Result<()>;
}
#[cfg(unix)]
impl Timed for std::os::unix::net::UnixStream {
    fn wait(&self, left: Option<Duration>) -> std::io::Result<()> {
        // macOS refuses socket options (EINVAL) on a socket whose other end
        // has already closed, as a launch does right after its line: every
        // handover was dropped. Everything it sent is here already then, so
        // it is read without waiting, never blocking.
        self.set_read_timeout(left)
            .or_else(|_| self.set_nonblocking(true))
    }
}
#[cfg(windows)]
impl Timed for std::net::TcpStream {
    fn wait(&self, left: Option<Duration>) -> std::io::Result<()> {
        self.set_read_timeout(left)
    }
}

impl Listener {
    /// Stops listening without serving, removing the socket.
    pub fn abandon(self) {
        release(&self.path);
    }
}

/// Removes the socket (or port file) as the app quits, so the next launch
/// starts afresh rather than trying to reach this one. (Stopping a
/// `Serving` does this, and lets go of the instance lock too.)
pub fn release(path: impl AsRef<Path>) {
    let _ = crate::sys::fs::remove_file(path);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(unix)]
    use crate::manage::automation::Request;

    /// The reply in `exchange`, if it was answered.
    #[cfg(unix)]
    fn replied(exchange: Exchange) -> Option<Reply> {
        match exchange {
            Exchange::Answered(answered) => Some(answered.reply),
            _ => None,
        }
    }

    /// A fresh folder for a test's socket, its name short: a Unix
    /// socket's path holds at most 104 bytes on macOS, which `temp_dir()`
    /// there (`/var/folders/…/T/`) with a whole UUID in it overran.
    fn test_dir(name: &str) -> std::path::PathBuf {
        let id = uuid::Uuid::new_v4().simple().to_string();
        crate::sys::temp_dir().join(format!("picacho-{name}-{}", &id[..12]))
    }

    /// A launch's message is read to its line's end, and no further than
    /// a few bytes however much is sent.
    #[cfg(unix)]
    #[test]
    fn messages_are_short() {
        let (mut a, b) = std::os::unix::net::UnixStream::pair().unwrap();
        a.write_all(b"show\nmore").unwrap();
        assert_eq!(read_message(&b).as_deref(), Some("show"));
        let (mut a, b) = std::os::unix::net::UnixStream::pair().unwrap();
        // Written from another thread: more than a socket's buffer may hold.
        let writer = crate::sys::thread::spawn(move || {
            let _ = a.write_all(&vec![b'x'; 2 * MAX_LINE as usize]);
        });
        assert_eq!(read_message(&b).map(|l| l.len()), Some(MAX_LINE as usize));
        let _ = writer.join();
        // Saying nothing: given up on after the deadline.
        let (_a, b) = std::os::unix::net::UnixStream::pair().unwrap();
        let start = web_time::Instant::now();
        assert_eq!(read_message(&b), None);
        assert!(start.elapsed() < SAY_WITHIN + Duration::from_secs(1));
    }

    /// A launch's activation token reaches the running Picacho before it is
    /// asked to show, for the window it opens; anything else isn't kept.
    #[cfg(unix)]
    #[test]
    fn activation_tokens_are_passed_on() {
        assert!(usable_token("kwin-1234_TIME5678"));
        assert!(!usable_token(""));
        assert!(!usable_token("two words"));
        assert!(!usable_token("line\nbreak"));
        assert!(!usable_token(&"x".repeat(300)));
        let dir = test_dir("activate");
        crate::sys::fs::create_dir_all(&dir).unwrap();
        let listener = claim_resident(&dir).expect("a fresh folder is claimed");
        let (tx, rx) = std::sync::mpsc::channel::<Option<String>>();
        let socket = listener.serve(
            move || {
                let _ = tx.send(take_activation());
                false
            },
            None,
        );
        forward(socket.path(), "activate bad token").unwrap();
        forward(socket.path(), &format!("{ACTIVATE}kwin-1234_TIME5678")).unwrap();
        forward(socket.path(), SHOW).unwrap();
        let token = rx.recv_timeout(Duration::from_secs(2)).expect("shown");
        assert_eq!(token.as_deref(), Some("kwin-1234_TIME5678"));
        assert_eq!(take_activation(), None, "used once");
        socket.stop();
        let _ = crate::sys::fs::remove_dir_all(&dir);
    }

    /// The command line's requests are answered on their connection, a
    /// few at a time, without holding up launches; what isn't a request
    /// is answered as such, and nothing answers where nothing runs.
    #[cfg(unix)]
    #[test]
    fn commands_are_answered_on_their_connection() {
        use std::sync::atomic::AtomicBool;
        let dir = test_dir("cli");
        crate::sys::fs::create_dir_all(&dir).unwrap();
        assert!(matches!(
            ask(&dir, &Request::Lock {}, Duration::from_secs(1)),
            Exchange::NotRunning
        ));
        let listener = claim_resident(&dir).expect("a fresh folder is claimed");
        let entered = Arc::new(AtomicUsize::new(0));
        let release_syncs = Arc::new(AtomicBool::new(false));
        let handler: Handler = {
            let (entered, release_syncs) = (entered.clone(), release_syncs.clone());
            Arc::new(move |asked: Asked, _| match asked.request {
                Request::Lock {} => Reply::Locked { was_locked: false },
                Request::Compose(c) => Reply::failed(Failure::Internal, c.body.len().to_string()),
                Request::Sync { .. } => {
                    entered.fetch_add(1, Ordering::SeqCst);
                    while !release_syncs.load(Ordering::SeqCst) {
                        crate::sys::thread::sleep(Duration::from_millis(10));
                    }
                    Reply::Synced { accounts: vec![] }
                }
                _ => Reply::failed(Failure::Internal, "unexpected"),
            })
        };
        let (shown, was_shown) = std::sync::mpsc::channel();
        let socket = listener.serve(
            move || {
                let _ = shown.send(());
                true
            },
            Some(handler),
        );
        // Every answer says what this Picacho can do.
        match ask(&dir, &Request::Lock {}, Duration::from_secs(5)) {
            Exchange::Answered(answered) => {
                assert_eq!(answered.reply, Reply::Locked { was_locked: false });
                assert_eq!(answered.capabilities, automation::CAPABILITIES);
            }
            other => panic!("{other:?}"),
        }
        // Not a request: said so, on the same connection.
        let stream =
            connect_and_say(socket.path(), r#"cli {"v":1,"request":{"command":"nope"}}"#).unwrap();
        assert!(matches!(
            replied(read_reply(&stream, Duration::from_secs(5))),
            Some(Reply::Failed {
                error: Failure::BadRequest,
                ..
            })
        ));
        // A request needing what this Picacho lacks: named, before the
        // handler is asked, though the rest isn't a request it knows.
        let stream = connect_and_say(
            socket.path(),
            r#"cli {"v":1,"request":{"command":"teleport"},"requires":["operation.teleport","option.dry_run"]}"#,
        )
        .unwrap();
        assert_eq!(
            replied(read_reply(&stream, Duration::from_secs(5))),
            Some(Reply::failed(Failure::Unsupported, "operation.teleport"))
        );
        // A request longer than a launch's line is read whole.
        let long = Request::Compose(crate::manage::automation::Compose {
            body: "x".repeat(100 * 1024),
            ..Default::default()
        });
        match ask(&dir, &long, Duration::from_secs(5)) {
            Exchange::Answered(Answered {
                reply: Reply::Failed { detail, .. },
                ..
            }) => assert_eq!(detail, "102400"),
            other => panic!("{other:?}"),
        }
        // Long checks: a few at a time, the next told Picacho is busy, and
        // launches still shown meanwhile.
        let waiting: Vec<_> = (0..MAX_WORKERS)
            .map(|_| {
                let dir = dir.clone();
                crate::sys::thread::spawn(move || {
                    ask(
                        &dir,
                        &Request::Sync { account: None },
                        Duration::from_secs(20),
                    )
                })
            })
            .collect();
        let start = web_time::Instant::now();
        while entered.load(Ordering::SeqCst) < MAX_WORKERS {
            assert!(start.elapsed() < Duration::from_secs(10), "checks started");
            crate::sys::thread::sleep(Duration::from_millis(10));
        }
        assert!(matches!(
            replied(ask(
                &dir,
                &Request::Sync { account: None },
                Duration::from_secs(5)
            )),
            Some(Reply::Failed {
                error: Failure::Busy,
                ..
            })
        ));
        forward(socket.path(), SHOW).unwrap();
        was_shown
            .recv_timeout(Duration::from_secs(2))
            .expect("shown while checks run");
        release_syncs.store(true, Ordering::SeqCst);
        for w in waiting {
            assert!(matches!(
                replied(w.join().unwrap()),
                Some(Reply::Synced { .. })
            ));
        }
        // An answer that doesn't come in time.
        release_syncs.store(false, Ordering::SeqCst);
        assert!(matches!(
            ask(
                &dir,
                &Request::Sync { account: None },
                Duration::from_millis(200)
            ),
            Exchange::NoAnswer
        ));
        release_syncs.store(true, Ordering::SeqCst);
        socket.stop();
        let _ = crate::sys::fs::remove_dir_all(&dir);
    }

    /// A Picacho that doesn't answer commands (one from before them, here
    /// one that closes the connection) is told from one not running.
    #[cfg(unix)]
    #[test]
    fn a_picacho_without_commands_is_told_apart() {
        let dir = test_dir("old");
        crate::sys::fs::create_dir_all(&dir).unwrap();
        let path = socket_path(&dir);
        let listener = std::os::unix::net::UnixListener::bind(&path).unwrap();
        let old = crate::sys::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let _ = read_message(&stream);
        });
        assert!(matches!(
            ask(&dir, &Request::Lock {}, Duration::from_secs(5)),
            Exchange::Unanswered
        ));
        old.join().unwrap();
        let _ = crate::sys::fs::remove_dir_all(&dir);
    }

    /// What the listener refuses before its handler answers (unreadable,
    /// a panic, a session's line that isn't a request) is noted beside
    /// the database for the log of programs' requests; what the handler
    /// answers is the handler's to record, and isn't noted twice.
    #[cfg(unix)]
    #[test]
    fn refusals_before_the_handler_are_noted_for_the_log() {
        let handler: Handler = Arc::new(|asked: Asked, _watch: Watch| match asked.request {
            Request::Lock {} => Reply::Locked { was_locked: true },
            _ => panic!("a handler that fails"),
        });
        let (dir, socket) = session_picacho("noted", Some(handler));
        let say = |message: &str| {
            let stream = connect_and_say(socket.path(), message).unwrap();
            read_message(&stream)
        };
        let lock = automation::write(&Asked::new(Request::Lock {}));
        let sync = automation::write(&Asked::new(Request::Sync { account: None }));
        assert!(say(&format!("{CLI}{lock}")).is_some_and(|r| r.contains("locked")));
        assert!(say(&format!("{CLI}not json, secret")).is_some_and(|r| r.contains("bad_request")));
        assert!(say(&format!("{CLI}{sync}")).is_some_and(|r| r.contains("internal")));
        let stream = connect_and_say(socket.path(), &format!("{SESSION}\nfirst {lock}")).unwrap();
        frames_until_closed(stream);
        socket.stop();
        let noted = crate::sys::fs::read_to_string(dir.join(automation::PENDING_FILE)).unwrap();
        let noted: Vec<(String, String)> = noted
            .lines()
            .map(|l| {
                let e: automation::AuditEntry = serde_json::from_str(l).unwrap();
                (e.command, e.status)
            })
            .collect();
        let unknown = automation::UNKNOWN_COMMAND.to_owned();
        assert_eq!(
            noted,
            vec![
                (unknown.clone(), "bad_request".to_owned()),
                ("sync".to_owned(), "internal".to_owned()),
                (unknown, "bad_request".to_owned()),
            ]
        );
        assert!(
            !crate::sys::fs::read_to_string(dir.join(automation::PENDING_FILE))
                .unwrap()
                .contains("secret")
        );
        let _ = crate::sys::fs::remove_dir_all(&dir);
    }

    /// A request is its client's as it says only from this same program;
    /// from another (here Python, where it's installed) it is
    /// `Client::Other`'s, whatever it says, alone or in a session.
    #[cfg(target_os = "linux")]
    #[test]
    fn only_picachos_own_program_is_taken_as_the_client_it_says() {
        let seen: Arc<Mutex<Vec<automation::Client>>> = Arc::default();
        let noting = seen.clone();
        let handler: Handler = Arc::new(move |asked: Asked, _watch: Watch| {
            noting.lock().unwrap().push(asked.client);
            Reply::Locked { was_locked: true }
        });
        let (dir, socket) = session_picacho("peer", Some(handler));
        let mcp = automation::write(&Asked {
            client: automation::Client::Mcp,
            ..Asked::new(Request::Lock {})
        });
        let stream = connect_and_say(socket.path(), &format!("{CLI}{mcp}")).unwrap();
        assert!(read_message(&stream).is_some());
        assert_eq!(*seen.lock().unwrap(), [automation::Client::Mcp]);
        let foreign = std::process::Command::new("python3")
            .args([
                "-I",
                "-c",
                r#"import socket, sys
for line in sys.argv[2:]:
    s = socket.socket(socket.AF_UNIX)
    s.connect(sys.argv[1])
    s.sendall(line.encode() + b"\n")
    s.recv(65536)
    s.close()
"#,
            ])
            .arg(socket.path())
            .arg(format!("{CLI}{mcp}"))
            .arg(format!(
                "{CLI}{}",
                automation::write(&Asked::new(Request::Lock {}))
            ))
            .status();
        if let Ok(status) = foreign {
            assert!(status.success(), "{status}");
            assert_eq!(
                *seen.lock().unwrap(),
                [
                    automation::Client::Mcp,
                    automation::Client::Other,
                    automation::Client::Other
                ]
            );
        }
        socket.stop();
        let _ = crate::sys::fs::remove_dir_all(&dir);
    }

    /// A handler for sessions' tests: `lock` at once, `sync` once
    /// `go` is set (saying it started) or it's cancelled (then answered
    /// so), anything else failed.
    #[cfg(unix)]
    fn held_handler(go: Arc<AtomicBool>) -> Handler {
        Arc::new(move |asked: Asked, watch: Watch| match asked.request {
            Request::Lock {} => Reply::Locked { was_locked: true },
            Request::Sync { .. } => {
                let each = automation::counting(watch.report(), 1);
                while !go.load(Ordering::SeqCst) {
                    if watch.cancelled() {
                        return Reply::failed(Failure::Cancelled, "");
                    }
                    crate::sys::thread::sleep(Duration::from_millis(10));
                }
                each(automation::AccountSync {
                    id: "a1".into(),
                    email: "a1@example.com".into(),
                    name: "A1".into(),
                    outcome: automation::SyncOutcome::Checked { new: 1 },
                });
                Reply::Synced { accounts: vec![] }
            }
            _ => Reply::failed(Failure::Internal, "unexpected"),
        })
    }

    /// A session on a fresh folder's Picacho, answered by `handler`.
    #[cfg(unix)]
    fn session_picacho(name: &str, handler: Option<Handler>) -> (PathBuf, Serving) {
        let dir = test_dir(name);
        crate::sys::fs::create_dir_all(&dir).unwrap();
        let listener = claim_resident(&dir).expect("a fresh folder is claimed");
        let socket = listener.serve(|| true, handler);
        (dir, socket)
    }

    /// The frames read off a raw session connection until it closes.
    #[cfg(unix)]
    fn frames_until_closed(stream: Stream) -> Vec<Frame> {
        let mut lines = Lines::new(stream, Vec::new());
        let mut frames = Vec::new();
        while let Ok(line) = lines.next(MAX_FRAME, Some(Duration::from_secs(10)), FRAME_WITHIN) {
            frames.push(serde_json::from_slice(&line).unwrap());
        }
        frames
    }

    /// A listener holds the instance lock for as long as it serves (it
    /// once let go of it as it started), and stopped it lets go of the
    /// socket and the lock at once, so another Picacho can start while this
    /// process goes on.
    #[cfg(unix)]
    #[test]
    fn serving_can_be_stopped() {
        let dir = test_dir("stop");
        crate::sys::fs::create_dir_all(&dir).unwrap();
        let listener = claim_resident(&dir).expect("a fresh folder is claimed");
        let serving = listener.serve(|| true, None);
        assert!(running(&dir));
        assert!(lock(&dir).unwrap().is_none(), "held while served");
        // As a program being started has it, until it runs.
        let _copy = serving.lock.as_ref().unwrap().try_clone().unwrap();
        serving.stop();
        assert!(!running(&dir));
        assert!(lock(&dir).unwrap().is_some(), "let go of once stopped");
        // Dropped, as when a process ends without stopping it: the same.
        let listener = claim_resident(&dir).expect("claimed again");
        let serving = listener.serve(|| true, None);
        assert!(running(&dir) && lock(&dir).unwrap().is_none());
        drop(serving);
        assert!(!running(&dir));
        assert!(lock(&dir).unwrap().is_some(), "let go of once dropped");
        let _ = crate::sys::fs::remove_dir_all(&dir);
    }

    #[test]
    fn session_request_lines_carry_an_id() {
        assert_eq!(request_line(b"7 {}"), Some((7, "{}")));
        assert_eq!(
            request_line(b"18446744073709551615 {\"v\":1}"),
            Some((u64::MAX, "{\"v\":1}"))
        );
        assert_eq!(request_line(b"18446744073709551616 {}"), None);
        assert_eq!(request_line(b"000000000000000000001 {}"), None);
        assert_eq!(request_line(b"-1 {}"), None);
        assert_eq!(request_line(b" {}"), None);
        assert_eq!(request_line(b"{}"), None);
        assert_eq!(request_line(b"1\xff {}"), None);
    }

    /// Lines are read one at a time however they come, never longer than
    /// allowed, and one begun must end in time.
    #[cfg(unix)]
    #[test]
    fn session_lines_are_bounded() {
        let (mut a, b) = std::os::unix::net::UnixStream::pair().unwrap();
        a.write_all(b"one\ntwo\nthr").unwrap();
        let mut lines = Lines::new(b, b"zero\n".to_vec());
        let next = |lines: &mut Lines<_>| {
            lines.next(16, Some(Duration::from_secs(2)), Duration::from_millis(300))
        };
        assert_eq!(next(&mut lines), Ok(b"zero".to_vec()));
        assert_eq!(next(&mut lines), Ok(b"one".to_vec()));
        assert_eq!(next(&mut lines), Ok(b"two".to_vec()));
        // Begun, never ended.
        assert_eq!(next(&mut lines), Err(LineEnd::Slow));
        let (mut a, b) = std::os::unix::net::UnixStream::pair().unwrap();
        a.write_all(&[b'x'; 40]).unwrap();
        let mut lines = Lines::new(b, Vec::new());
        assert_eq!(next(&mut lines), Err(LineEnd::TooLong));
        let (a, b) = std::os::unix::net::UnixStream::pair().unwrap();
        let mut lines = Lines::new(b, Vec::new());
        assert_eq!(
            lines.next(16, Some(Duration::from_millis(100)), Duration::from_secs(1)),
            Err(LineEnd::Idle)
        );
        drop(a);
        assert_eq!(next(&mut lines), Err(LineEnd::Closed));
    }

    /// Many requests over one connection, from several threads: each
    /// answered as soon as it's done (a quick one before a slow one asked
    /// first), a slow one saying it's still being worked on meanwhile and
    /// telling its steps before its answer.
    #[cfg(unix)]
    #[test]
    fn sessions_answer_requests_as_each_is_done() {
        let go = Arc::new(AtomicBool::new(false));
        let (dir, socket) = session_picacho("sess", Some(held_handler(go.clone())));
        let session = Arc::new(Session::open(&dir, Duration::from_secs(5)).expect("opened"));
        assert_eq!(session.capabilities(), automation::CAPABILITIES);
        assert_eq!(session.max_in_flight(), MAX_WORKERS);
        let slow = {
            let session = session.clone();
            crate::sys::thread::spawn(move || {
                let mut steps = Vec::new();
                let exchange = session.ask(
                    &Request::Sync { account: None },
                    Duration::from_secs(30),
                    |p| steps.push(p.clone()),
                );
                (exchange, steps)
            })
        };
        // Answered while the check waits.
        for _ in 0..3 {
            match session.ask(&Request::Lock {}, Duration::from_secs(5), |_| {}) {
                Exchange::Answered(answered) => {
                    assert_eq!(answered.reply, Reply::Locked { was_locked: true });
                }
                other => panic!("{other:?}"),
            }
        }
        // Long enough to be told it's still being worked on.
        crate::sys::thread::sleep(HEARTBEAT + Duration::from_millis(500));
        go.store(true, Ordering::SeqCst);
        let (exchange, steps) = slow.join().unwrap();
        assert!(matches!(
            exchange,
            Exchange::Answered(Answered {
                reply: Reply::Synced { .. },
                ..
            })
        ));
        let stages: Vec<Stage> = steps.iter().map(|p| p.stage).collect();
        assert_eq!(stages.first(), Some(&Stage::Started), "{stages:?}");
        assert!(stages.contains(&Stage::Working), "{stages:?}");
        assert_eq!(stages.last(), Some(&Stage::Account), "{stages:?}");
        assert_eq!(steps.last().and_then(|p| p.done), Some(1));
        // An answer that doesn't come in time, and the session still
        // answers after it.
        go.store(false, Ordering::SeqCst);
        assert!(matches!(
            session.ask(
                &Request::Sync { account: None },
                Duration::from_millis(200),
                |_| {}
            ),
            Exchange::NoAnswer
        ));
        go.store(true, Ordering::SeqCst);
        assert!(matches!(
            session.ask(&Request::Lock {}, Duration::from_secs(5), |_| {}),
            Exchange::Answered(_)
        ));
        assert!(session.is_open());
        drop(session);
        socket.stop();
        let _ = crate::sys::fs::remove_dir_all(&dir);
    }

    /// Only a few sessions at once; one without a handler, or for a
    /// Picacho from before sessions, isn't opened; nothing runs, nothing
    /// opens.
    #[cfg(unix)]
    #[test]
    fn sessions_are_bounded() {
        let missing = test_dir("nosess");
        assert!(matches!(
            Session::open(&missing, Duration::from_secs(1)),
            Err(Unopened::NotRunning)
        ));
        let go = Arc::new(AtomicBool::new(true));
        let (dir, socket) = session_picacho("many", Some(held_handler(go)));
        let open: Vec<Session> = (0..MAX_SESSIONS)
            .map(|_| Session::open(&dir, Duration::from_secs(5)).expect("opened"))
            .collect();
        assert!(matches!(
            Session::open(&dir, Duration::from_secs(5)),
            Err(Unopened::Refused)
        ));
        // One closed makes room.
        drop(open);
        let start = web_time::Instant::now();
        let again = loop {
            match Session::open(&dir, Duration::from_secs(5)) {
                Ok(session) => break session,
                Err(_) => {
                    assert!(start.elapsed() < Duration::from_secs(10), "room again");
                    crate::sys::thread::sleep(HEARTBEAT / 4);
                }
            }
        };
        assert!(again.is_open());
        drop(again);
        socket.stop();
        let _ = crate::sys::fs::remove_dir_all(&dir);
        let (dir, socket) = session_picacho("nohand", None);
        assert!(matches!(
            Session::open(&dir, Duration::from_secs(5)),
            Err(Unopened::Refused)
        ));
        socket.stop();
        let _ = crate::sys::fs::remove_dir_all(&dir);
        // One from before sessions reads the line and closes.
        let dir = test_dir("oldsess");
        crate::sys::fs::create_dir_all(&dir).unwrap();
        let path = socket_path(&dir);
        let listener = std::os::unix::net::UnixListener::bind(&path).unwrap();
        let old = crate::sys::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let _ = read_message(&stream);
        });
        assert!(matches!(
            Session::open(&dir, Duration::from_secs(5)),
            Err(Unopened::Unsupported)
        ));
        old.join().unwrap();
        let _ = crate::sys::fs::remove_dir_all(&dir);
    }

    /// What isn't a request ends a session, said first, after what's
    /// being answered is: an id that can't be read or is in use, a line
    /// too long. Requests written with the `session` line are answered.
    #[cfg(unix)]
    #[test]
    fn sessions_end_at_what_isnt_a_request() {
        let go = Arc::new(AtomicBool::new(false));
        let (dir, socket) = session_picacho("badsess", Some(held_handler(go.clone())));
        let lock = automation::write(&Asked::new(Request::Lock {}));
        let sync = automation::write(&Asked::new(Request::Sync { account: None }));
        // Written with the line that opens it.
        let stream = connect_and_say(socket.path(), &format!("{SESSION}\n1 {lock}")).unwrap();
        stream.shutdown(std::net::Shutdown::Write).unwrap();
        let frames = frames_until_closed(stream);
        assert!(matches!(frames[0], Frame::Ready { .. }), "{frames:?}");
        assert!(
            frames
                .iter()
                .any(|f| matches!(f, Frame::Answer { id: 1, .. })),
            "{frames:?}"
        );
        // An id in use, while its request is being answered: refused, and
        // the first still answered before it closes.
        let stream =
            connect_and_say(socket.path(), &format!("{SESSION}\n5 {sync}\n5 {lock}")).unwrap();
        let waiting = crate::sys::thread::spawn(move || frames_until_closed(stream));
        crate::sys::thread::sleep(Duration::from_millis(300));
        go.store(true, Ordering::SeqCst);
        let frames = waiting.join().unwrap();
        let refused = frames
            .iter()
            .position(|f| matches!(f, Frame::Refused { .. }))
            .expect("refused");
        let answered = frames
            .iter()
            .position(|f| matches!(f, Frame::Answer { id: 5, answered } if matches!(answered.reply, Reply::Synced { .. })))
            .expect("answered");
        assert!(refused < answered, "{frames:?}");
        // An id that isn't one.
        let stream = connect_and_say(socket.path(), &format!("{SESSION}\nfirst {lock}")).unwrap();
        let frames = frames_until_closed(stream);
        assert!(matches!(
            frames.last(),
            Some(Frame::Refused { answered }) if answered.reply == Reply::failed(Failure::BadRequest, "id")
        ));
        // A line too long.
        let stream = connect_and_say(socket.path(), SESSION).unwrap();
        let writer = stream.try_clone().unwrap();
        let flood = crate::sys::thread::spawn(move || {
            let mut writer = writer;
            let _ = writer.write_all(&vec![b'9'; MAX_CLI_LINE as usize + 2]);
        });
        let frames = frames_until_closed(stream);
        assert!(matches!(
            frames.last(),
            Some(Frame::Refused { answered }) if answered.reply == Reply::failed(Failure::TooLarge, "line")
        ));
        let _ = flood.join();
        socket.stop();
        let _ = crate::sys::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cancel_lines_name_an_id() {
        assert_eq!(cancel_line(b"cancel 7"), Some(7));
        assert_eq!(cancel_line(b"cancel 18446744073709551615"), Some(u64::MAX));
        assert_eq!(cancel_line(b"cancel 18446744073709551616"), None);
        assert_eq!(cancel_line(b"cancel "), None);
        assert_eq!(cancel_line(b"cancel -1"), None);
        assert_eq!(cancel_line(b"cancel 7 8"), None);
        assert_eq!(cancel_line(b"7 cancel"), None);
    }

    /// The next frame on `lines`, within a few seconds.
    #[cfg(unix)]
    fn next_frame(lines: &mut Lines<Stream>) -> Frame {
        let line = lines
            .next(MAX_FRAME, Some(Duration::from_secs(10)), FRAME_WITHIN)
            .expect("a frame");
        serde_json::from_slice(&line).unwrap()
    }

    /// A handler whose `sync` runs until cancelled (or ten seconds), each
    /// cancellation counted.
    #[cfg(unix)]
    fn cancellable_handler(entered: Arc<AtomicUsize>, cancelled: Arc<AtomicUsize>) -> Handler {
        Arc::new(move |asked: Asked, watch: Watch| match asked.request {
            Request::Lock {} => Reply::Locked { was_locked: true },
            Request::Sync { .. } => {
                entered.fetch_add(1, Ordering::SeqCst);
                let start = Instant::now();
                while start.elapsed() < Duration::from_secs(10) {
                    if watch.cancelled() {
                        cancelled.fetch_add(1, Ordering::SeqCst);
                        return Reply::failed(Failure::Cancelled, "");
                    }
                    crate::sys::thread::sleep(Duration::from_millis(10));
                }
                Reply::Synced { accounts: vec![] }
            }
            _ => Reply::failed(Failure::Internal, "unexpected"),
        })
    }

    /// Waits until `counter` reaches `n`, within `within`.
    #[cfg(unix)]
    fn reaches(counter: &AtomicUsize, n: usize, within: Duration) -> bool {
        let start = Instant::now();
        while counter.load(Ordering::SeqCst) < n {
            if start.elapsed() > within {
                return false;
            }
            crate::sys::thread::sleep(Duration::from_millis(10));
        }
        true
    }

    /// A session's request is cancelled by a `cancel ID` line: it stops
    /// where it can and is answered `cancelled`; an id not in flight is
    /// passed by, and the session goes on.
    #[cfg(unix)]
    #[test]
    fn session_requests_can_be_cancelled() {
        let (entered, cancelled) = (Arc::default(), Arc::default());
        let handler = cancellable_handler(Arc::clone(&entered), Arc::clone(&cancelled));
        let (dir, socket) = session_picacho("cancel", Some(handler));
        let lock = automation::write(&Asked::new(Request::Lock {}));
        let sync = automation::write(&Asked::new(Request::Sync { account: None }));
        let stream = connect_and_say(socket.path(), &format!("{SESSION}\n5 {sync}")).unwrap();
        let mut lines = Lines::new(stream.try_clone().unwrap(), Vec::new());
        assert!(
            matches!(next_frame(&mut lines), Frame::Ready { capabilities, .. }
            if capabilities.iter().any(|c| c == "protocol.cancel"))
        );
        assert!(reaches(&entered, 1, Duration::from_secs(5)));
        let mut writer = &stream;
        writer
            .write_all(format!("cancel 99\ncancel 5\n6 {lock}\n").as_bytes())
            .unwrap();
        let mut answers = HashMap::new();
        while answers.len() < 2 {
            if let Frame::Answer { id, answered } = next_frame(&mut lines) {
                answers.insert(id, answered.reply);
            }
        }
        assert_eq!(answers[&5], Reply::failed(Failure::Cancelled, ""));
        assert_eq!(answers[&6], Reply::Locked { was_locked: true });
        assert_eq!(cancelled.load(Ordering::SeqCst), 1);
        drop(stream);
        socket.stop();
        let _ = crate::sys::fs::remove_dir_all(&dir);
    }

    /// The client cancels: kept waiting, it's told `cancelled`; no longer
    /// waiting (stopped, or past its wait), Picacho is told all the same;
    /// and a client gone has what it asked cancelled.
    #[cfg(unix)]
    #[test]
    fn clients_cancel_what_they_no_longer_wait_for() {
        let (entered, cancelled): (Arc<AtomicUsize>, Arc<AtomicUsize>) =
            (Arc::default(), Arc::default());
        let handler = cancellable_handler(entered.clone(), cancelled.clone());
        let (dir, socket) = session_picacho("cancel2", Some(handler));
        let session = Session::open(&dir, Duration::from_secs(5)).expect("opened");
        let sync = || Request::Sync { account: None };
        // Kept waiting: the answer says it was cancelled.
        let seen = entered.clone();
        let exchange = session.ask_cancellable(sync(), Duration::from_secs(20), |_| {}, &|| {
            seen.load(Ordering::SeqCst) >= 1
        });
        assert!(matches!(
            exchange,
            Exchange::Answered(Answered {
                reply: Reply::Failed {
                    error: Failure::Cancelled,
                    ..
                },
                ..
            })
        ));
        assert_eq!(cancelled.load(Ordering::SeqCst), 1);
        // Stopped: not waited for, but cancelled there too.
        let seen = entered.clone();
        let start = Instant::now();
        let exchange = session.ask_until(sync(), Duration::from_secs(20), |_| {}, &|| {
            seen.load(Ordering::SeqCst) >= 2
        });
        assert!(matches!(exchange, Exchange::NoAnswer));
        assert!(start.elapsed() < Duration::from_secs(5));
        assert!(reaches(&cancelled, 2, Duration::from_secs(5)));
        // Past its wait: cancelled.
        let exchange = session.ask_until(sync(), Duration::from_millis(300), |_| {}, &|| false);
        assert!(matches!(exchange, Exchange::NoAnswer));
        assert!(reaches(&cancelled, 3, Duration::from_secs(5)));
        assert!(session.is_open());
        drop(session);
        // Gone: what it asked is cancelled once a write to it fails.
        let stream = connect_and_say(
            socket.path(),
            &format!("{SESSION}\n1 {}", automation::write(&Asked::new(sync()))),
        )
        .unwrap();
        assert!(reaches(&entered, 4, Duration::from_secs(5)));
        drop(stream);
        assert!(reaches(
            &cancelled,
            4,
            HEARTBEAT * 2 + Duration::from_secs(2)
        ));
        socket.stop();
        let _ = crate::sys::fs::remove_dir_all(&dir);
    }

    /// A Picacho without `protocol.cancel` would end a session over a
    /// `cancel` line: none is sent it, and its answer is waited for.
    #[cfg(unix)]
    #[test]
    fn older_picachos_are_never_sent_cancel_lines() {
        let (client, server) = std::os::unix::net::UnixStream::pair().unwrap();
        let heard = crate::sys::thread::spawn(move || {
            let ready = Frame::Ready {
                v: automation::PROTOCOL,
                capabilities: vec!["protocol.session".into()],
                max_in_flight: 1,
            };
            let mut writer = &server;
            writer.write_all(&ready.line().unwrap()).unwrap();
            let mut lines = Lines::new(server.try_clone().unwrap(), Vec::new());
            let mut heard = Vec::new();
            while let Ok(line) =
                lines.next(MAX_CLI_LINE, Some(Duration::from_secs(5)), FRAME_WITHIN)
            {
                let line = String::from_utf8(line).unwrap();
                if let Some((id, _)) = request_line(line.as_bytes()) {
                    let answer = Frame::Answer {
                        id,
                        answered: Answered::new(Reply::Locked { was_locked: false }),
                    };
                    // Answered a moment after the client was stopped.
                    crate::sys::thread::sleep(Duration::from_millis(300));
                    writer.write_all(&answer.line().unwrap()).unwrap();
                }
                heard.push(line);
            }
            heard
        });
        let session = Session::join(client, Duration::from_secs(5)).expect("joined");
        let exchange =
            session.ask_cancellable(Request::Lock {}, Duration::from_secs(5), |_| {}, &|| true);
        assert!(matches!(
            exchange,
            Exchange::Answered(Answered {
                reply: Reply::Locked { .. },
                ..
            })
        ));
        drop(session);
        let heard = heard.join().unwrap();
        assert_eq!(heard.len(), 1, "{heard:?}");
        assert!(!heard[0].starts_with(CANCEL));
    }

    /// Frames are written as JSON lines, read back as written; a frame a
    /// newer Picacho added isn't one this reads.
    #[test]
    fn frames_are_lines_of_json() {
        let frame = Frame::Progress {
            id: 3,
            progress: Progress::at(Stage::Working),
        };
        let line = frame.line().unwrap();
        assert_eq!(line.last(), Some(&b'\n'));
        assert_eq!(
            std::str::from_utf8(&line).unwrap().trim_end(),
            r#"{"frame":"progress","id":3,"progress":{"stage":"working","elapsed_ms":0}}"#
        );
        assert_eq!(serde_json::from_slice::<Frame>(&line).unwrap(), frame);
        assert!(serde_json::from_str::<Frame>(r#"{"frame":"later","id":1}"#).is_err());
        assert!(matches!(
            Frame::ready(),
            Frame::Ready {
                max_in_flight: MAX_WORKERS,
                ..
            }
        ));
    }

    #[test]
    fn commands_may_be_longer_than_launches() {
        assert!(starts_command(b"cli {"));
        assert!(starts_command(b"0123abcd cli {"));
        assert!(!starts_command(b"open mailto:x"));
        assert!(!starts_command(b"key open cli "));
    }

    /// One that hangs up without an answer is asked again: stopping, it's
    /// gone then, and isn't taken for one that stays.
    #[cfg(unix)]
    #[test]
    fn one_hanging_up_is_asked_again() {
        for stops in [true, false] {
            let dir = test_dir(if stops { "hangs-up" } else { "from-before" });
            crate::sys::fs::create_dir_all(&dir).unwrap();
            let path = socket_path(&dir);
            let listener = std::os::unix::net::UnixListener::bind(&path).unwrap();
            let asked = {
                let path = path.clone();
                crate::sys::thread::spawn(move || {
                    for n in 1.. {
                        let (stream, _) = listener.accept().unwrap();
                        let _ = read_message(&stream);
                        if stops {
                            let _ = crate::sys::fs::remove_file(&path);
                        }
                        drop(stream);
                        if stops || n == 5 {
                            return n;
                        }
                    }
                    0
                })
            };
            let wanted = if stops {
                Holder::Nobody
            } else {
                Holder::Lasting
            };
            assert_eq!(holder(&path), wanted);
            assert_eq!(asked.join().unwrap(), if stops { 1 } else { 5 });
            let _ = crate::sys::fs::remove_dir_all(&dir);
        }
    }

    /// The background process starting while the command line answers by
    /// itself waits for it to end, then runs: it isn't skipped. One that
    /// stays (a window, another background process) is left alone at once.
    #[cfg(unix)]
    #[test]
    fn the_background_waits_for_the_command_line_to_finish() {
        let dir = test_dir("passing");
        crate::sys::fs::create_dir_all(&dir).unwrap();
        let passing = claim_passing(&dir).expect("a fresh folder is claimed");
        let serving = passing.serve(|| true, None);
        assert_eq!(holder(serving.path()), Holder::Passing);
        assert!(!lasting(&dir));
        assert!(running(&dir));
        // Another command doesn't wait: it asks the one there.
        assert!(claim_passing(&dir).is_none());
        let waiting = {
            let dir = dir.clone();
            crate::sys::thread::spawn(move || claim_resident(&dir))
        };
        crate::sys::thread::sleep(PASSING_EVERY * 3);
        assert!(!waiting.is_finished(), "waits while the command runs");
        serving.stop();
        let resident = waiting
            .join()
            .unwrap()
            .expect("takes over once the command is done");
        let serving = resident.serve(|| true, None);
        assert_eq!(holder(serving.path()), Holder::Lasting);
        assert!(lasting(&dir));
        let start = web_time::Instant::now();
        assert!(claim_resident(&dir).is_none());
        assert!(start.elapsed() < Duration::from_secs(2), "not waited for");
        assert!(claim_passing(&dir).is_none());
        serving.stop();
        let _ = crate::sys::fs::remove_dir_all(&dir);
    }

    #[test]
    fn one_process_holds_the_lock() {
        let dir = test_dir("instance");
        crate::sys::fs::create_dir_all(&dir).unwrap();
        let held = lock(&dir).unwrap();
        assert!(held.is_some());
        // Another holder (here, another handle) is refused while it's held.
        assert!(lock(&dir).unwrap().is_none());
        drop(held);
        assert!(lock(&dir).unwrap().is_some());
        let _ = crate::sys::fs::remove_dir_all(&dir);
    }

    /// Exercises the full background-process handover path:
    /// 1. Background process claims the resident listener and serves it.
    /// 2. A second launch forwards `mailto:`, `.eml`, `.msg`, and `notification:`
    ///    requests to the background process over the real IPC socket.
    /// 3. The background process wakes, saves pending requests to the private
    ///    handover file, and releases the socket + lock.
    /// 4. The newly started main window claims primary and consumes the handed-over
    ///    requests cleanly without needing them on the command line.
    #[test]
    fn background_handover_passes_requests_to_main_window() {
        let dir = test_dir("handover");
        crate::sys::fs::create_dir_all(&dir).unwrap();
        let eml = dir.join("note.eml");
        let msg = dir.join("outlook.msg");
        crate::sys::fs::write(&eml, "Subject: Hi\r\n\r\nHello").unwrap();
        crate::sys::fs::write(&msg, b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1").unwrap();

        // Drain any stale global requests from earlier tests.
        let _ = super::super::launch::take();

        let listener = claim_resident(&dir).expect("resident should claim fresh dir");
        let (tx, rx) = std::sync::mpsc::channel::<()>();
        let socket = listener.serve(
            move || {
                let _ = tx.send(());
                // Stop serving after waking to hand over (as resident does on exit).
                false
            },
            None,
        );

        let notif = format!(
            "{}{}",
            super::super::launch::NOTIFICATION,
            serde_json::to_string(&super::super::notify::Target {
                account: "acc1".into(),
                mailbox: crate::manage::model::Folder::Inbox.into(),
                message: Some("msg42".into()),
                messages: vec!["msg42".into()],
                action: Some("reply".into()),
                join: None,
                link: None,
                reminder: None,
            })
            .unwrap()
        );
        let forwarded_requests = vec![
            "mailto:alice@example.com?subject=Hello".to_owned(),
            super::super::launch::request(eml.to_str().unwrap()).unwrap(),
            super::super::launch::request(msg.to_str().unwrap()).unwrap(),
            notif.clone(),
        ];

        let outcome = claim(&dir, &forwarded_requests);
        assert!(matches!(outcome, Some(Claim::Forwarded)));

        // Resident received SHOW after all OPEN requests.
        rx.recv_timeout(Duration::from_secs(2))
            .expect("resident should wake on SHOW");

        // Resident persists queued requests into the private handover file and releases.
        let queued = super::super::launch::take();
        assert_eq!(queued.len(), 4);
        super::super::launch::save_pending(&dir, &queued).unwrap();
        socket.stop();

        // Give the listener thread a moment to exit and drop its lock file handle.
        let main_claim = claim(&dir, &[]);
        assert!(
            matches!(main_claim, Some(Claim::Primary(_))),
            "main window should claim primary after resident releases"
        );
        if let Some(Claim::Primary(l)) = main_claim {
            l.abandon();
        }

        // Main window loads and clears the handover file.
        let loaded = super::super::launch::load_pending(&dir);
        assert_eq!(loaded.len(), 4);
        assert_eq!(loaded[0], "mailto:alice@example.com?subject=Hello");
        assert!(loaded[1].starts_with("file:") && loaded[1].ends_with("note.eml"));
        assert!(loaded[2].starts_with("file:") && loaded[2].ends_with("outlook.msg"));
        assert_eq!(loaded[3], notif);
        // Second load must be empty (file removed on consume).
        assert!(super::super::launch::load_pending(&dir).is_empty());

        let _ = crate::sys::fs::remove_dir_all(&dir);
    }
}
