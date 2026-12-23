//! Speech Dispatcher (Linux and the BSDs), spoken to over its socket in its
//! own protocol, SSIP, without libspeechd: commands are lines, each
//! answered with a reply of numbered lines (`208 OK CLIENT NAME SET`), and
//! with `SET SELF NOTIFICATION ALL on` it also sends events (7xx) as each
//! message begins, reaches an index mark, ends or is cancelled. A reader
//! thread tells the two apart: replies go to the command waiting for one,
//! events to the player.
//!
//! Each utterance is sent as SSML with a `<mark>` before every word (ICU's
//! word breaks, so text written without spaces has them too), named after
//! the word's byte offset and length: the index mark events say which
//! word is being spoken, for highlighting it and for going on from it
//! after a change of speed. Pausing is Speech Dispatcher's own PAUSE, which
//! stops at the next mark (the next word) and says so (event 704), RESUME
//! going on from there; a module that sends no marks would only pause at
//! the message's end, so a pause not made within `PAUSE_WAIT` is cancelled
//! instead, and the player speaks the sentence again from the word reached.
//!
//! The socket is `$SPEECHD_ADDRESS`'s (a Unix socket, or TCP to this
//! computer only: mail is never sent across the network to be read), else
//! the one in `$XDG_RUNTIME_DIR/speech-dispatcher`, which must belong to
//! this user. Where nothing listens, Speech Dispatcher is started as
//! libspeechd starts it (`speech-dispatcher --spawn`), outside Flatpak; the
//! Flatpak sees the host's socket (`--filesystem=xdg-run/speech-dispatcher:ro`).
//!
//! Everything read is bounded: a line at `LINE_BYTES`, a reply at
//! `REPLY_LINES`, replies waiting at `WAITING_REPLIES`, the message ids
//! remembered at `KNOWN_MESSAGES`; a reply that doesn't come within
//! `REPLY_WAIT` ends the connection (the next utterance opens a new one).
use super::{Engine, Event};
use crate::manage::speech::player::Events;
use crate::manage::speech::{Availability, Rate};
use std::collections::{HashMap, VecDeque};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{IpAddr, Ipv4Addr, Shutdown, SocketAddr, TcpStream};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;
use web_time::Instant;

/// How long a PAUSE may take to stop at the next word before it is given
/// up for a CANCEL.
const PAUSE_WAIT: Duration = Duration::from_millis(400);
/// How long a command's reply may take.
const REPLY_WAIT: Duration = Duration::from_secs(3);
/// How long a write to the socket may block.
const WRITE_WAIT: Duration = Duration::from_secs(3);
/// How long connecting over TCP may take.
const TCP_WAIT: Duration = Duration::from_secs(2);
/// How long `speech-dispatcher --spawn` may take to start the server.
const SPAWN_WAIT: Duration = Duration::from_secs(5);
/// How long the server started is waited for to listen.
const LISTEN_WAIT: Duration = Duration::from_secs(3);
/// The longest line read; Speech Dispatcher's are a few dozen bytes.
const LINE_BYTES: usize = 8 * 1024;
/// The most lines one reply (or event) has; SSIP's have two to four, a
/// voice list more (never asked for here).
const REPLY_LINES: usize = 64;
/// Speech Dispatcher's message ids remembered (each maps to the
/// utterance it speaks; forgotten as each ends).
const KNOWN_MESSAGES: usize = 64;
/// Replies waiting to be read at most: one command waits for one reply at
/// a time, so more means the server answers what nobody asked.
const WAITING_REPLIES: usize = 4;
/// SSIP's TCP port, where `$SPEECHD_ADDRESS` names none.
const DEFAULT_PORT: u16 = 6560;

/// Where Speech Dispatcher listens.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Address {
    Unix(PathBuf),
    /// On this computer only (a loopback address).
    Tcp(SocketAddr),
}

/// A connection to it.
enum Conn {
    Unix(UnixStream),
    Tcp(TcpStream),
}

impl Conn {
    fn try_clone(&self) -> std::io::Result<Self> {
        Ok(match self {
            Self::Unix(s) => Self::Unix(s.try_clone()?),
            Self::Tcp(s) => Self::Tcp(s.try_clone()?),
        })
    }
    fn set_write_timeout(&self, wait: Duration) -> std::io::Result<()> {
        match self {
            Self::Unix(s) => s.set_write_timeout(Some(wait)),
            Self::Tcp(s) => s.set_write_timeout(Some(wait)),
        }
    }
    fn shutdown(&self) {
        let _ = match self {
            Self::Unix(s) => s.shutdown(Shutdown::Both),
            Self::Tcp(s) => s.shutdown(Shutdown::Both),
        };
    }
}

impl Read for Conn {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        match self {
            Self::Unix(s) => s.read(buf),
            Self::Tcp(s) => s.read(buf),
        }
    }
}

impl Write for Conn {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        match self {
            Self::Unix(s) => s.write(buf),
            Self::Tcp(s) => s.write(buf),
        }
    }
    fn flush(&mut self) -> std::io::Result<()> {
        match self {
            Self::Unix(s) => s.flush(),
            Self::Tcp(s) => s.flush(),
        }
    }
}

/// A reply (or event): its code, its continued lines' text (`225-21`:
/// "21"), and its last line's (`225 OK MESSAGE QUEUED`).
#[derive(Debug, Default, PartialEq, Eq)]
struct Reply {
    code: u16,
    data: Vec<String>,
    last: String,
}

impl Reply {
    fn ok(&self) -> bool {
        (200..300).contains(&self.code)
    }
}

/// What the engine and its reader thread share.
#[derive(Default)]
struct Shared {
    /// The utterance whose SPEAK waits for its message id (in the reply
    /// the reader thread reads first).
    pending: Option<u64>,
    /// Speech Dispatcher's message ids, and the utterance each speaks.
    messages: HashMap<u64, u64>,
    /// Their order, oldest first, for forgetting past `KNOWN_MESSAGES`.
    order: VecDeque<u64>,
    /// The last utterance given: told when the connection ends.
    last: u64,
}

impl Shared {
    fn remember(&mut self, message: u64, utterance: u64) {
        if self.messages.insert(message, utterance).is_none() {
            self.order.push_back(message);
        }
        while self.order.len() > KNOWN_MESSAGES {
            if let Some(old) = self.order.pop_front() {
                self.messages.remove(&old);
            }
        }
    }
    fn forget(&mut self, message: u64) -> Option<u64> {
        let utterance = self.messages.remove(&message)?;
        self.order.retain(|m| *m != message);
        Some(utterance)
    }
}

pub(in crate::manage::speech) struct Ssip {
    conn: Conn,
    replies: mpsc::Receiver<Reply>,
    /// Pause events (704: true) and resume events (705: false).
    pauses: mpsc::Receiver<bool>,
    /// PAUSE was sent (and not yet RESUME): the client holds its messages
    /// until it is.
    paused: bool,
    shared: Arc<Mutex<Shared>>,
    /// The language and rate last set, so each is set only when it changes.
    language: Option<String>,
    rate: Option<i32>,
    /// A reply went missing or a write failed: replies may no longer match
    /// commands, so nothing more is sent on this connection.
    broken: bool,
}

impl Ssip {
    pub(in crate::manage::speech) fn open(events: Events) -> anyhow::Result<Self> {
        Self::start(connect()?, events)
    }

    /// Sets up the connection `conn`: its reader thread, the client's name,
    /// SSML, events and its priority.
    fn start(conn: Conn, events: Events) -> anyhow::Result<Self> {
        conn.set_write_timeout(WRITE_WAIT)?;
        let reader = conn.try_clone()?;
        let (sender, replies) = mpsc::sync_channel(WAITING_REPLIES);
        let (paused, pauses) = mpsc::sync_channel(WAITING_REPLIES);
        let shared = Arc::new(Mutex::new(Shared::default()));
        let theirs = shared.clone();
        crate::sys::thread::Builder::new()
            .name("speech-dispatcher".into())
            .spawn(move || read_loop(reader, &sender, &paused, &theirs, &events))?;
        let mut ssip = Self {
            conn,
            replies,
            pauses,
            paused: false,
            shared,
            language: None,
            rate: None,
            broken: false,
        };
        ssip.ok(&format!(
            "SET SELF CLIENT_NAME {}:picacho:read_aloud",
            user_name()
        ))?;
        ssip.ok("SET SELF SSML_MODE on")?;
        ssip.ok("SET SELF NOTIFICATION ALL on")?;
        // Below messages and notifications: a screen reader's speech
        // interrupts it (an event the player takes as a pause).
        ssip.ok("SET SELF PRIORITY text")?;
        Ok(ssip)
    }

    fn shared(&self) -> std::sync::MutexGuard<'_, Shared> {
        self.shared.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn write(&mut self, bytes: &[u8]) -> anyhow::Result<()> {
        let written = self.conn.write_all(bytes).and_then(|()| self.conn.flush());
        if written.is_err() {
            self.broken = true;
        }
        written.map_err(|_| anyhow::anyhow!(t!("read-aloud-dispatcher-gone")))
    }

    fn reply(&mut self) -> anyhow::Result<Reply> {
        match self.replies.recv_timeout(REPLY_WAIT) {
            Ok(reply) => Ok(reply),
            Err(_) => {
                self.broken = true;
                anyhow::bail!(t!("read-aloud-dispatcher-silent"))
            }
        }
    }

    /// Sends one command line (never with a line break of its own) and
    /// waits for its reply.
    fn command(&mut self, line: &str) -> anyhow::Result<Reply> {
        if self.broken {
            anyhow::bail!(t!("read-aloud-dispatcher-gone"));
        }
        debug_assert!(!line.contains(['\r', '\n']));
        self.write(format!("{line}\r\n").as_bytes())?;
        self.reply()
    }

    /// `command`, failing unless it was accepted.
    fn ok(&mut self, line: &str) -> anyhow::Result<Reply> {
        let reply = self.command(line)?;
        if !reply.ok() {
            anyhow::bail!(t!(
                "read-aloud-dispatcher-refused",
                reason = super::super::script::one_line(&reply.last, 120)
            ));
        }
        Ok(reply)
    }
}

impl Engine for Ssip {
    fn speak(
        &mut self,
        id: u64,
        text: &str,
        language: Option<&str>,
        rate: Rate,
    ) -> anyhow::Result<()> {
        self.unpause();
        let language = language.and_then(super::super::script::language_tag);
        if language.is_some() && language != self.language {
            if let Some(tag) = &language {
                // A language it has no voice for keeps the voice it had.
                self.command(&format!("SET SELF LANGUAGE {tag}"))?;
            }
            self.language = language;
        }
        let rate = ssip_rate(rate);
        if self.rate != Some(rate) {
            self.ok(&format!("SET SELF RATE {rate}"))?;
            self.rate = Some(rate);
        }
        {
            let mut shared = self.shared();
            shared.pending = Some(id);
            shared.last = id;
        }
        let accepted = self.command("SPEAK");
        let accepted = match accepted {
            Ok(reply) if reply.code == 230 => Ok(()),
            Ok(reply) => Err(anyhow::anyhow!(t!(
                "read-aloud-dispatcher-refused",
                reason = super::super::script::one_line(&reply.last, 120)
            ))),
            Err(e) => Err(e),
        };
        if let Err(e) = accepted {
            self.shared().pending = None;
            return Err(e);
        }
        let data = data_block(&ssml(text));
        self.write(data.as_bytes())?;
        let queued = self.reply();
        self.shared().pending = None;
        let queued = queued?;
        if queued.code != 225 {
            anyhow::bail!(t!(
                "read-aloud-dispatcher-refused",
                reason = super::super::script::one_line(&queued.last, 120)
            ));
        }
        Ok(())
    }

    fn stop(&mut self) {
        if !self.broken && self.command("CANCEL self").is_err() {
            self.broken = true;
        }
        self.unpause();
    }

    fn pause(&mut self) -> bool {
        if self.broken {
            return false;
        }
        while self.pauses.try_recv().is_ok() {}
        if !self.command("PAUSE self").is_ok_and(|r| r.ok()) {
            return false;
        }
        self.paused = true;
        let deadline = Instant::now() + PAUSE_WAIT;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            match self.pauses.recv_timeout(left) {
                Ok(true) => return true,
                Ok(false) => {}
                Err(_) => break,
            }
        }
        // Not paused at a word (a module without marks): the player
        // cancels it, and this client is let go of its pause.
        false
    }

    fn resume(&mut self) -> bool {
        if self.broken || !self.paused {
            return false;
        }
        let resumed = self.command("RESUME self").is_ok_and(|r| r.ok());
        self.paused = !resumed;
        resumed
    }
}

impl Ssip {
    /// Lets the client go of a pause, so the messages it is sent next are
    /// spoken.
    fn unpause(&mut self) {
        if self.paused && !self.broken {
            if self.command("RESUME self").is_err() {
                self.broken = true;
            }
            self.paused = false;
        }
    }
}

impl Drop for Ssip {
    fn drop(&mut self) {
        // The reader thread sees the end and returns.
        self.conn.shutdown();
    }
}

/// The reader thread: replies to `replies`, events to `events`, until the
/// connection ends (or breaks the protocol's bounds).
fn read_loop(
    conn: Conn,
    replies: &mpsc::SyncSender<Reply>,
    pauses: &mpsc::SyncSender<bool>,
    shared: &Mutex<Shared>,
    events: &Events,
) {
    let mut reader = BufReader::with_capacity(LINE_BYTES, conn);
    let mut reply = Reply::default();
    while let Some(line) = read_line(&mut reader) {
        let Some((code, more, text)) = parse_line(&line) else {
            break;
        };
        if more {
            if reply.data.len() >= REPLY_LINES {
                break;
            }
            reply.data.push(text.to_owned());
            continue;
        }
        reply.code = code;
        reply.last = text.to_owned();
        let done = std::mem::take(&mut reply);
        let mut shared = shared.lock().unwrap_or_else(|e| e.into_inner());
        if matches!(done.code, 704 | 705) {
            // Paused or resumed: for the engine, waiting on PAUSE. A pause
            // nobody waits for any more is dropped (the queue is full).
            let ours = done
                .data
                .first()
                .and_then(|m| m.trim().parse::<u64>().ok())
                .is_some_and(|m| shared.messages.contains_key(&m));
            drop(shared);
            if ours {
                let _ = pauses.try_send(done.code == 704);
            }
            continue;
        }
        if (700..800).contains(&done.code) {
            if let Some(event) = event(&done, &mut shared) {
                drop(shared);
                events.send(event);
            }
            continue;
        }
        if done.code == 225
            && let Some(utterance) = shared.pending.take()
            && let Some(message) = done.data.first().and_then(|m| m.trim().parse().ok())
        {
            shared.remember(message, utterance);
        }
        drop(shared);
        // Replies nobody asked for (or the engine gone): the connection
        // is no good.
        if replies.try_send(done).is_err() {
            break;
        }
    }
    let last = shared.lock().unwrap_or_else(|e| e.into_inner()).last;
    if last != 0 {
        events.send(Event::Failed(
            last,
            t!("read-aloud-dispatcher-gone").to_owned(),
        ));
    }
}

/// One line, without its line break; `None` at the end of the connection,
/// on an error, or for a line past `LINE_BYTES`.
fn read_line(reader: &mut impl BufRead) -> Option<String> {
    let mut line = Vec::new();
    let read = reader
        .by_ref()
        .take(LINE_BYTES as u64 + 1)
        .read_until(b'\n', &mut line)
        .ok()?;
    if read == 0 || line.last() != Some(&b'\n') {
        return None;
    }
    line.pop();
    if line.last() == Some(&b'\r') {
        line.pop();
    }
    Some(String::from_utf8_lossy(&line).into_owned())
}

/// A reply line's code, whether more lines follow (`-`) and its text.
fn parse_line(line: &str) -> Option<(u16, bool, &str)> {
    let bytes = line.as_bytes();
    if bytes.len() < 4 || !bytes[..3].iter().all(u8::is_ascii_digit) {
        return None;
    }
    let code: u16 = line[..3].parse().ok()?;
    let more = match bytes[3] {
        b'-' => true,
        b' ' => false,
        _ => return None,
    };
    Some((code, more, &line[4..]))
}

/// What an event (7xx: its message id, client id and, for an index mark,
/// the mark's name) says about an utterance of ours.
fn event(reply: &Reply, shared: &mut Shared) -> Option<Event> {
    let message: u64 = reply.data.first()?.trim().parse().ok()?;
    match reply.code {
        700 => {
            let utterance = *shared.messages.get(&message)?;
            let (start, len) = parse_mark(reply.data.get(2)?)?;
            Some(Event::Word {
                id: utterance,
                start,
                len: Some(len),
            })
        }
        701 => Some(Event::Started(*shared.messages.get(&message)?)),
        702 => Some(Event::Done(shared.forget(message)?)),
        // Cancelled: by us (the player no longer waits for it), or by
        // speech of a higher priority.
        703 => Some(Event::Interrupted(shared.forget(message)?)),
        _ => None,
    }
}

/// A mark's name, `w<start>_<len>`, as the word's byte offset and length.
fn parse_mark(name: &str) -> Option<(usize, usize)> {
    let (start, len) = name.trim().strip_prefix('w')?.split_once('_')?;
    Some((start.parse().ok()?, len.parse().ok()?))
}

/// `text` as SSML, with a mark before each word naming its byte offset and
/// length in `text`.
fn ssml(text: &str) -> String {
    use icu_segmenter::{WordSegmenter, options::WordBreakInvariantOptions};
    use std::fmt::Write as _;
    let mut out = String::with_capacity(text.len() * 2 + 32);
    out.push_str("<speak>");
    let segmenter = WordSegmenter::new_auto(WordBreakInvariantOptions::default());
    let mut breaks = segmenter.segment_str(text);
    let mut start = 0;
    while let Some(end) = breaks.next() {
        if end <= start {
            continue;
        }
        if breaks.is_word_like() {
            let _ = write!(out, "<mark name=\"w{start}_{}\"/>", end - start);
        }
        escape_into(&mut out, &text[start..end]);
        start = end;
    }
    out.push_str("</speak>");
    out
}

/// `text` escaped for XML, without what XML can't hold (control
/// characters, noncharacters); line breaks and tabs become spaces.
fn escape_into(out: &mut String, text: &str) {
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            '\t' | '\n' | '\r' => out.push(' '),
            c if c.is_control() || matches!(c, '\u{FFFE}' | '\u{FFFF}') => {}
            c => out.push(c),
        }
    }
}

/// `text` as SPEAK's data: its lines ended CRLF, a line starting with a dot
/// given a second (so none reads as the end), and the ending dot's line.
fn data_block(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 8);
    for line in text.split('\n') {
        let line = line.strip_suffix('\r').unwrap_or(line);
        if line.starts_with('.') {
            out.push('.');
        }
        out.push_str(line);
        out.push_str("\r\n");
    }
    out.push_str(".\r\n");
    out
}

/// A speed as SSIP's rate (-100 to 100, 0 the voice's normal speed): the
/// slowest offered at -100 and the fastest at 100, on a log scale, as the
/// voices' own scales go.
fn ssip_rate(rate: Rate) -> i32 {
    let factor = f64::from(rate.factor());
    let scaled = if factor >= 1. {
        100. * factor.ln() / 3f64.ln()
    } else {
        100. * factor.ln() / 2f64.ln()
    };
    scaled.round().clamp(-100., 100.) as i32
}

/// The name the connection gives its client, `user:picacho:read_aloud`:
/// the account's name where it is plain, else "user".
fn user_name() -> String {
    let name = std::env::var("USER").unwrap_or_default();
    let plain = !name.is_empty()
        && name.len() <= 32
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'));
    if plain { name } else { "user".to_owned() }
}

/// Whether Picacho runs inside Flatpak (where it can't start the host's
/// Speech Dispatcher).
fn in_flatpak() -> bool {
    Path::new("/.flatpak-info").exists()
}

/// `$SPEECHD_ADDRESS` read: `unix_socket[:path]` or
/// `inet_socket[:host[:port]]`, TCP only to this computer.
fn parse_address(value: &str, default_socket: Option<PathBuf>) -> Option<Address> {
    let value = value.trim();
    let (method, rest) = match value.split_once(':') {
        Some((method, rest)) => (method, Some(rest)),
        None => (value, None),
    };
    match method {
        "unix_socket" => match rest.filter(|r| !r.is_empty()) {
            Some(path) => {
                let path = PathBuf::from(path);
                path.is_absolute().then_some(Address::Unix(path))
            }
            None => default_socket.map(Address::Unix),
        },
        "inet_socket" => {
            let rest = rest.unwrap_or("");
            // An IPv6 address is written in brackets with its port after.
            let (host, port) = if let Some(after) = rest.strip_prefix('[') {
                let (host, after) = after.split_once(']')?;
                (host, after.strip_prefix(':'))
            } else {
                match rest.rsplit_once(':') {
                    Some((host, port)) => (host, Some(port)),
                    None => (rest, None),
                }
            };
            let port = match port {
                Some(p) => p.parse().ok()?,
                None => DEFAULT_PORT,
            };
            let ip = match host {
                "" | "localhost" => IpAddr::V4(Ipv4Addr::LOCALHOST),
                other => other.parse::<IpAddr>().ok()?,
            };
            // Mail read aloud never crosses the network.
            ip.is_loopback()
                .then_some(Address::Tcp(SocketAddr::new(ip, port)))
        }
        _ => None,
    }
}

/// The socket Speech Dispatcher makes by default:
/// `$XDG_RUNTIME_DIR/speech-dispatcher/speechd.sock`.
fn default_socket() -> Option<PathBuf> {
    let runtime = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from)?;
    runtime
        .is_absolute()
        .then(|| runtime.join("speech-dispatcher").join("speechd.sock"))
}

/// Where to look for Speech Dispatcher: `$SPEECHD_ADDRESS` alone where
/// it's set (and readable), else the default socket and the older place
/// in the home folder's cache.
fn addresses() -> Vec<Address> {
    if let Some(value) = std::env::var_os("SPEECHD_ADDRESS") {
        return value
            .to_str()
            .and_then(|v| parse_address(v, default_socket()))
            .into_iter()
            .collect();
    }
    let mut out: Vec<Address> = default_socket().map(Address::Unix).into_iter().collect();
    if let Some(home) = std::env::var_os("HOME").map(PathBuf::from)
        && home.is_absolute()
    {
        out.push(Address::Unix(
            home.join(".cache/speech-dispatcher/speechd.sock"),
        ));
    }
    out
}

/// Whether the socket at `path` belongs to this user (one another account
/// made can't be listening in place of Speech Dispatcher).
fn ours(path: &Path) -> bool {
    use std::os::unix::fs::MetadataExt as _;
    let Ok(meta) = crate::sys::fs::symlink_metadata(path) else {
        return false;
    };
    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    {
        // SAFETY: getuid has no preconditions and can't fail.
        meta.uid() == unsafe { libc::getuid() }
    }
    #[cfg(not(any(target_os = "linux", target_os = "freebsd")))]
    {
        let _ = meta;
        true
    }
}

fn connect_to(address: &Address) -> Option<Conn> {
    match address {
        Address::Unix(path) => {
            if !ours(path) {
                return None;
            }
            UnixStream::connect(path).ok().map(Conn::Unix)
        }
        Address::Tcp(addr) => TcpStream::connect_timeout(addr, TCP_WAIT)
            .ok()
            .map(Conn::Tcp),
    }
}

/// The `speech-dispatcher` program, from `$PATH`'s absolute folders.
fn program() -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join("speech-dispatcher"))
        .find(|p| p.is_file())
}

/// Starts Speech Dispatcher as libspeechd does (`--spawn`: it starts the
/// server unless one runs, then returns), waiting at most `SPAWN_WAIT`.
fn spawn(program: &Path) -> bool {
    use std::process::{Command, Stdio};
    let Ok(mut child) = Command::new(program)
        .arg("--spawn")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    else {
        return false;
    };
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => return true,
            Ok(None) if started.elapsed() < SPAWN_WAIT => {
                crate::sys::thread::sleep(Duration::from_millis(50));
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return false;
            }
        }
    }
}

/// A connection to Speech Dispatcher, started first where it isn't
/// running (and can be, here).
fn connect() -> anyhow::Result<Conn> {
    let addresses = addresses();
    if addresses.is_empty() {
        anyhow::bail!(t!("read-aloud-dispatcher-address"));
    }
    if let Some(conn) = addresses.iter().find_map(connect_to) {
        return Ok(conn);
    }
    let startable = std::env::var_os("SPEECHD_ADDRESS").is_none() && !in_flatpak();
    if startable
        && let Some(program) = program()
        && spawn(&program)
    {
        let started = Instant::now();
        while started.elapsed() < LISTEN_WAIT {
            if let Some(conn) = addresses.iter().find_map(connect_to) {
                return Ok(conn);
            }
            crate::sys::thread::sleep(Duration::from_millis(100));
        }
    }
    anyhow::bail!(missing_reason())
}

/// Why reading aloud can't work here, as Settings and the player say it.
fn missing_reason() -> String {
    if in_flatpak() {
        t!("read-aloud-flatpak-needs-dispatcher").to_owned()
    } else {
        t!("read-aloud-install-dispatcher").to_owned()
    }
}

pub(super) fn availability() -> Availability {
    let listening = addresses().iter().any(|a| match a {
        Address::Unix(path) => ours(path),
        Address::Tcp(_) => true,
    });
    if listening || (!in_flatpak() && program().is_some()) {
        Availability::Ready
    } else {
        Availability::Missing(missing_reason())
    }
}

#[cfg(test)]
#[path = "ssip_tests.rs"]
mod tests;
