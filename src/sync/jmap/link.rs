//! One WebSocket per session (RFC 8887) carrying both method calls and
//! pushed changes. A thread of its own owns the socket: it writes what
//! callers queue, reads everything the server sends and hands each
//! Response or RequestError to the caller waiting on its `requestId`, and
//! each StateChange to the push listener, if one is listening. Several
//! requests are in flight at once (as many as `Slots` lets through), and
//! answers may come in any order (§4.3.3).
//!
//! A TLS stream can't be read on one thread and written on another, and a
//! blocking read can't be woken, so the thread reads with a short timeout
//! and sends what was queued between reads: `POLL_BUSY` while requests are
//! about, `POLL_QUIET` otherwise.
use super::super::websocket::{AnySocket, Incoming};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender, SyncSender, TryRecvError};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use web_time::Instant;

/// How long a read waits before queued messages are sent, while requests
/// are in flight or were lately (`BUSY_FOR`), and otherwise.
const POLL_BUSY: Duration = Duration::from_millis(20);
const POLL_QUIET: Duration = Duration::from_millis(200);
const BUSY_FOR: Duration = Duration::from_secs(5);
/// A connection silent this long is pinged; past `MAX_UNANSWERED` pings in
/// a row it is taken for dead.
const PING_AFTER: Duration = Duration::from_secs(30);
const MAX_UNANSWERED: u32 = 2;
/// A connection with no request in flight and no push listener for this
/// long is closed; the next request opens another.
const LINK_IDLE: Duration = Duration::from_secs(60);
/// The most pushed changes held for a listener that hasn't read them yet:
/// more are dropped, as each one already has the listener ask what changed
/// since its last.
const MAX_QUEUED_PUSHES: usize = 64;

/// What became of a request.
pub(super) enum Outcome {
    /// The server's Response or RequestError naming it.
    Answer(Value),
    /// It never reached the server whole: nothing was done.
    NotSent,
    /// The connection ended, or no answer came in time, after it was sent:
    /// the server may have acted on it.
    Broken(String),
}

enum Out {
    Request { id: String, text: String },
    Text(String),
}

/// Requests waiting for their answer, by id. Once `closed`, nothing more
/// is queued: the thread drains the queue under this lock, so a request is
/// either written or told it wasn't.
#[derive(Default)]
struct Pending {
    closed: bool,
    waiting: HashMap<String, SyncSender<Outcome>>,
}

struct Shared {
    pending: Mutex<Pending>,
    push: Mutex<Option<SyncSender<String>>>,
    /// When a request was last queued.
    used: Mutex<Instant>,
    /// Some answer came over this connection: its WebSocket works.
    answered: AtomicBool,
    /// The server answered in a way that can't be followed (a RequestError
    /// naming no request): requests should go over HTTP for a while.
    confused: AtomicBool,
}

/// The session's connection; dropped, its thread closes the socket.
pub(super) struct Link {
    outbox: Sender<Out>,
    shared: Arc<Shared>,
}

impl Link {
    /// Starts the thread that owns `socket`.
    pub(super) fn start(mut socket: AnySocket) -> anyhow::Result<Self> {
        socket.set_wait(POLL_BUSY)?;
        let (outbox, queued) = mpsc::channel();
        let shared = Arc::new(Shared {
            pending: Mutex::new(Pending::default()),
            push: Mutex::new(None),
            used: Mutex::new(Instant::now()),
            answered: AtomicBool::new(false),
            confused: AtomicBool::new(false),
        });
        let theirs = shared.clone();
        crate::sys::thread::Builder::new()
            .name("jmap-websocket".into())
            .spawn(move || run(socket, queued, &theirs))?;
        Ok(Self { outbox, shared })
    }

    /// Whether the connection is still open.
    pub(super) fn alive(&self) -> bool {
        !lock(&self.shared.pending).closed
    }

    /// Whether requests should go over HTTP for a while: the connection
    /// failed before it ever answered, or answered what can't be followed.
    pub(super) fn faulty(&self) -> bool {
        !self.shared.answered.load(Ordering::Acquire)
            || self.shared.confused.load(Ordering::Acquire)
    }

    /// Sends request `id` and waits up to `wait` for what the server says.
    pub(super) fn request(&self, id: &str, text: String, wait: Duration) -> Outcome {
        let (tx, rx) = mpsc::sync_channel(1);
        {
            let mut pending = lock(&self.shared.pending);
            if pending.closed {
                return Outcome::NotSent;
            }
            pending.waiting.insert(id.to_owned(), tx);
            *lock(&self.shared.used) = Instant::now();
            let queued = self.outbox.send(Out::Request {
                id: id.to_owned(),
                text,
            });
            if queued.is_err() {
                pending.waiting.remove(id);
                return Outcome::NotSent;
            }
        }
        match rx.recv_timeout(wait) {
            Ok(outcome) => outcome,
            Err(RecvTimeoutError::Timeout) => {
                lock(&self.shared.pending).waiting.remove(id);
                Outcome::Broken("no answer in time".into())
            }
            Err(RecvTimeoutError::Disconnected) => Outcome::Broken("the connection closed".into()),
        }
    }

    /// Sends a message that has no answer (WebSocketPushEnable…).
    pub(super) fn send(&self, text: String) -> std::io::Result<()> {
        let pending = lock(&self.shared.pending);
        if pending.closed || self.outbox.send(Out::Text(text)).is_err() {
            return Err(std::io::ErrorKind::ConnectionAborted.into());
        }
        Ok(())
    }

    /// Pushed changes from now on (StateChange messages, as sent), until
    /// `unlisten` or the connection ends (the receiver then disconnects).
    /// One listener at a time: another replaces it.
    pub(super) fn listen(&self) -> Receiver<String> {
        let (tx, rx) = mpsc::sync_channel(MAX_QUEUED_PUSHES);
        *lock(&self.shared.push) = Some(tx);
        rx
    }
    pub(super) fn unlisten(&self) {
        *lock(&self.shared.push) = None;
    }
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// The connection's thread: until the session lets go of it, the server
/// closes it, it fails, or it sits unused for `LINK_IDLE`.
fn run(mut socket: AnySocket, queued: Receiver<Out>, shared: &Shared) {
    let mut heard = Instant::now();
    let mut unanswered = 0;
    let mut wait = POLL_BUSY;
    let end = loop {
        // Queued messages go out between reads.
        let mut gone = false;
        loop {
            match queued.try_recv() {
                Ok(Out::Request { id, text }) => {
                    // A whole message failed to go: the server can't have
                    // acted on it (an incomplete frame isn't read).
                    if socket.send_text(&text).is_err() {
                        if let Some(w) = lock(&shared.pending).waiting.remove(&id) {
                            let _ = w.send(Outcome::NotSent);
                        }
                        gone = true;
                        break;
                    }
                }
                Ok(Out::Text(text)) => {
                    if socket.send_text(&text).is_err() {
                        gone = true;
                        break;
                    }
                }
                Err(TryRecvError::Empty) => break,
                // The session let go: close.
                Err(TryRecvError::Disconnected) => {
                    let _ = socket.close();
                    gone = true;
                    break;
                }
            }
        }
        if gone {
            break "closed";
        }
        let busy =
            !lock(&shared.pending).waiting.is_empty() || lock(&shared.used).elapsed() < BUSY_FOR;
        let now = if busy { POLL_BUSY } else { POLL_QUIET };
        if now != wait && socket.set_wait(now).is_ok() {
            wait = now;
        }
        match socket.receive() {
            Ok(Incoming::Text(text)) => {
                heard = Instant::now();
                unanswered = 0;
                if !dispatch(text, shared) {
                    break "unfollowable answer";
                }
            }
            Ok(Incoming::Pong) => {
                heard = Instant::now();
                unanswered = 0;
            }
            Ok(Incoming::Idle) => {
                if heard.elapsed() >= PING_AFTER * (unanswered + 1) {
                    if unanswered >= MAX_UNANSWERED || socket.ping().is_err() {
                        break "no answer to pings";
                    }
                    unanswered += 1;
                }
                let listening = lock(&shared.push).is_some();
                if !busy && !listening && lock(&shared.used).elapsed() >= LINK_IDLE {
                    let _ = socket.close();
                    break "unused";
                }
            }
            Ok(Incoming::Closed) => break "closed by the server",
            Err(_) => break "failed",
        }
    };
    // Nothing more is queued; what was is told it never went, and what
    // went is told the connection ended.
    let mut pending = lock(&shared.pending);
    pending.closed = true;
    while let Ok(out) = queued.try_recv() {
        if let Out::Request { id, .. } = out
            && let Some(w) = pending.waiting.remove(&id)
        {
            let _ = w.send(Outcome::NotSent);
        }
    }
    for (_, w) in pending.waiting.drain() {
        let _ = w.send(Outcome::Broken(end.to_owned()));
    }
    drop(pending);
    *lock(&shared.push) = None;
}

/// Hands a message to whoever it is for. False: it can't be followed (a
/// RequestError naming no request, while some are in flight).
fn dispatch(text: String, shared: &Shared) -> bool {
    let Ok(v) = serde_json::from_str::<Value>(&text) else {
        return true;
    };
    match v["@type"].as_str() {
        Some("Response" | "RequestError") => {
            let Some(id) = v["requestId"].as_str() else {
                // RFC 8887 §4.3.4: the server couldn't read which request;
                // with several in flight, none can be told it was theirs.
                shared.confused.store(true, Ordering::Release);
                return false;
            };
            shared.answered.store(true, Ordering::Release);
            // An answer nobody waits for any more (it came too late) is
            // passed over.
            if let Some(w) = lock(&shared.pending).waiting.remove(id) {
                let _ = w.send(Outcome::Answer(v));
            }
        }
        Some("StateChange") => {
            drop(v);
            if let Some(push) = lock(&shared.push).as_ref() {
                let _ = push.try_send(text);
            }
        }
        _ => {}
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shared() -> Shared {
        Shared {
            pending: Mutex::new(Pending::default()),
            push: Mutex::new(None),
            used: Mutex::new(Instant::now()),
            answered: AtomicBool::new(false),
            confused: AtomicBool::new(false),
        }
    }

    /// Answers reach the request they name, in whatever order they come;
    /// pushed changes reach the listener; others are passed over.
    #[test]
    fn messages_reach_whoever_they_are_for() {
        let s = shared();
        let (a, a_rx) = mpsc::sync_channel(1);
        let (b, b_rx) = mpsc::sync_channel(1);
        lock(&s.pending).waiting.insert("r1".into(), a);
        lock(&s.pending).waiting.insert("r2".into(), b);
        let (push, pushed) = mpsc::sync_channel(MAX_QUEUED_PUSHES);
        *lock(&s.push) = Some(push);
        assert!(dispatch(
            r#"{"@type":"Response","requestId":"r2","methodResponses":[]}"#.into(),
            &s
        ));
        assert!(dispatch(
            r#"{"@type":"StateChange","changed":{"u1":{"Email":"s2"}}}"#.into(),
            &s
        ));
        assert!(dispatch(
            r#"{"@type":"RequestError","requestId":"r1","status":400}"#.into(),
            &s
        ));
        // Too late, or another's: nobody waits for it.
        assert!(dispatch(
            r#"{"@type":"Response","requestId":"r9","methodResponses":[]}"#.into(),
            &s
        ));
        assert!(dispatch("not json".into(), &s));
        assert!(matches!(b_rx.try_recv(), Ok(Outcome::Answer(v)) if v["requestId"] == "r2"));
        assert!(matches!(a_rx.try_recv(), Ok(Outcome::Answer(v)) if v["@type"] == "RequestError"));
        assert!(pushed.try_recv().unwrap().contains("StateChange"));
        assert!(lock(&s.pending).waiting.is_empty());
        assert!(s.answered.load(Ordering::Acquire));
        assert!(!s.confused.load(Ordering::Acquire));
    }

    /// RFC 8887 §4.3.4: a RequestError naming no request can't be told to
    /// any of several in flight: the connection is given up on.
    #[test]
    fn errors_naming_no_request_end_the_connection() {
        let s = shared();
        assert!(!dispatch(
            r#"{"@type":"RequestError","status":400}"#.into(),
            &s
        ));
        assert!(s.confused.load(Ordering::Acquire));
    }

    /// A listener that doesn't keep up loses pushes past the bound, not
    /// memory.
    #[test]
    fn pushes_waiting_are_bounded() {
        let s = shared();
        let (push, pushed) = mpsc::sync_channel(MAX_QUEUED_PUSHES);
        *lock(&s.push) = Some(push);
        for _ in 0..MAX_QUEUED_PUSHES * 2 {
            dispatch(r#"{"@type":"StateChange","changed":{}}"#.into(), &s);
        }
        assert_eq!(pushed.try_iter().count(), MAX_QUEUED_PUSHES);
    }
}
