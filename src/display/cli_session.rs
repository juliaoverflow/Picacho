//! `picacho session`: many requests over one connection, for programs
//! that ask a lot (AI agents) and would otherwise start a command, and
//! open Picacho's store, for each.
//!
//! Requests come a JSON line each on standard input (`Line`: an id of the
//! program's, the socket's `Asked`, and how long to wait), are asked over
//! one `instance::Session` with the Picacho running on the profile, as many
//! at once as it takes (`Slots`), and are answered on standard output as
//! the session's frames (`instance::Frame`), tagged with the program's ids:
//! `ready`, then `progress` and `answer` for each request as it goes.
//!
//! Where no Picacho runs, this process becomes one for as long as the
//! session lasts (`resident::Headless`: the store opened once, the socket
//! held so launches and other commands reach it too), and asks itself over
//! its own socket, so every request takes the same way, bounds included.
//! With `--ensure-background` it starts the background process instead
//! (`resident::ensure_background`). A launch asking for the window
//! meanwhile opens it once nothing is being answered, and the session goes
//! on with the window's process; one whose Picacho quits goes on with the
//! next to run (`connect`). A Picacho from before sessions is asked a
//! request per connection, as other commands ask it.
//!
//! A line `{"cancel": ID}` cancels a request asked before: Picacho stops
//! it where that's safe (one not started isn't done, a check stops between
//! accounts, a change under way finishes), and its answer still comes,
//! saying which (`cancelled`, or what it came to).
use super::*;
use crate::display::instance::{Exchange, Frame, Session, Unopened};
use crate::manage::automation::{Cancel, Progress};
use resident::Headless;
use serde::Deserialize;
use std::collections::HashMap;
use std::io::{BufRead, Write};
use std::path::Path;
use std::sync::{Arc, Condvar, Mutex};

/// The longest request line read: a request as the socket takes it, with
/// the id and wait around it.
const MAX_LINE: usize = MAX_INPUT + 4096;
/// How long opening a session waits for Picacho to say it's open.
const OPEN_WAIT: Duration = Duration::from_secs(10);
/// How long the session looks for a Picacho to go on with, once the one
/// answering is gone (the window it handed over to starting, say).
pub(super) const RECONNECT_FOR: Duration = Duration::from_secs(20);
/// How often the session looks whether the window was asked for while
/// it waits for a request.
const TICK: Duration = Duration::from_millis(250);
/// How long a request Picacho was too busy for waits before it's asked
/// again (it wasn't started, so asking again does it once).
const BUSY_AGAIN: Duration = Duration::from_millis(200);

/// A request line.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Line {
    id: u64,
    #[serde(default)]
    timeout: Option<u64>,
    asked: serde_json::Value,
}

/// A line cancelling a request asked before (`protocol.cancel`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CancelLine {
    cancel: u64,
}

/// The request line `bytes` cancels, if it's a cancelling line.
fn cancel_of(bytes: &[u8]) -> Option<u64> {
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    serde_json::from_slice::<CancelLine>(bytes)
        .ok()
        .map(|line| line.cancel)
}

/// A request read, to be asked.
#[derive(Debug)]
struct Pending {
    id: u64,
    asked: Asked,
    wait: Duration,
}

/// Why a line isn't asked: answered at once, under its id where it has one.
#[derive(Debug, PartialEq)]
enum Unasked {
    Answer(u64, Reply),
    Refused(Reply),
}

/// Reads request line `bytes`: its id, request (checked as Picacho will
/// check it) and wait.
fn read_request(bytes: &[u8]) -> Result<Pending, Box<Unasked>> {
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    let line: Line = serde_json::from_slice(bytes).map_err(|e| {
        let detail = clip(&e.to_string());
        // Under the id the line gave, where it gave one.
        Box::new(
            match serde_json::from_slice::<serde_json::Value>(bytes)
                .ok()
                .and_then(|v| v.get("id").and_then(serde_json::Value::as_u64))
            {
                Some(id) => Unasked::Answer(id, Reply::failed(Failure::BadRequest, detail)),
                None => Unasked::Refused(Reply::failed(Failure::BadRequest, detail)),
            },
        )
    })?;
    let id = line.id;
    let asked =
        automation::parse(&line.asked.to_string()).map_err(|r| Box::new(Unasked::Answer(id, r)))?;
    let wait = match line.timeout {
        None => default_wait(asked.request.operation().command),
        Some(secs) if (1..=MAX_TIMEOUT).contains(&secs) => Duration::from_secs(secs),
        Some(_) => {
            return Err(Box::new(Unasked::Answer(
                id,
                Reply::failed(Failure::BadRequest, "timeout"),
            )));
        }
    };
    Ok(Pending { id, asked, wait })
}

/// Where the frames go, a whole line at a time from any thread.
#[derive(Clone)]
struct Out(Arc<Mutex<Box<dyn Write + Send>>>);

impl Out {
    fn new(writer: Box<dyn Write + Send>) -> Self {
        Self(Arc::new(Mutex::new(writer)))
    }

    fn frame(&self, frame: &Frame) {
        let Some(line) = frame.line() else {
            return;
        };
        let mut writer = self.0.lock().unwrap_or_else(|e| e.into_inner());
        let _ = writer.write_all(&line);
        let _ = writer.flush();
    }

    fn unasked(&self, unasked: Unasked, capabilities: &[String]) {
        let frame = match unasked {
            Unasked::Answer(id, reply) => Frame::Answer {
                id,
                answered: answered_here(reply, capabilities),
            },
            Unasked::Refused(reply) => Frame::Refused {
                answered: answered_here(reply, capabilities),
            },
        };
        self.frame(&frame);
    }
}

/// `reply`, said by this command line for the Picacho that can do
/// `capabilities` (it never reached it).
pub(super) fn answered_here(reply: Reply, capabilities: &[String]) -> Answered {
    Answered {
        v: automation::PROTOCOL,
        reply,
        capabilities: capabilities.to_vec(),
    }
}

/// How requests reach the Picacho answering.
pub(super) enum Asker {
    /// Over one session.
    Session(Session),
    /// A connection each: a Picacho from before sessions.
    OneShot(PathBuf),
}

impl Asker {
    /// Whether it still reaches a Picacho (one asked a request per
    /// connection is asked whether it runs).
    fn usable(&self) -> bool {
        match self {
            Asker::Session(session) => session.is_open(),
            Asker::OneShot(dir) => instance::running(dir),
        }
    }

    pub(super) fn capabilities(&self) -> Vec<String> {
        match self {
            Asker::Session(session) => session.capabilities().to_vec(),
            Asker::OneShot(_) => Vec::new(),
        }
    }

    /// Asks `asked`; once `stopped` says so Picacho is told to cancel it,
    /// and it's no longer waited for unless `keep_waiting` (then its
    /// answer says whether it was done). A Picacho asked a request per
    /// connection can't be told, and is waited for all the same.
    fn ask(
        &self,
        asked: &Asked,
        wait: Duration,
        progress: impl FnMut(&Progress),
        stopped: &dyn Fn() -> bool,
        keep_waiting: bool,
    ) -> Exchange {
        match self {
            Asker::Session(session) if keep_waiting => {
                session.ask_cancellable(asked.clone(), wait, progress, stopped)
            }
            Asker::Session(session) => session.ask_until(asked.clone(), wait, progress, stopped),
            Asker::OneShot(dir) => instance::ask(dir, asked.clone(), wait),
        }
    }
}

/// The Picacho the session asks, and this process's own where it is that
/// one.
pub(super) struct Link {
    pub(super) asker: Arc<Asker>,
    pub(super) headless: Option<Headless>,
}

impl Link {
    /// Lets go: this process's Picacho hands over to the window where it
    /// was asked for.
    pub(super) fn close(self) {
        drop(self.asker);
        if let Some(headless) = self.headless
            && let Err(e) = headless.close()
        {
            eprintln!("Picacho: could not open the mail window: {e}");
        }
    }

    /// Whether it must be let go of before the next request: closed, or
    /// this process's Picacho was asked for the window.
    pub(super) fn spent(&self) -> bool {
        !self.asker.usable() || self.headless.as_ref().is_some_and(Headless::wants_window)
    }
}

/// Finds a Picacho on `dir` to ask, within `within`: the one running,
/// else the background process started for it (`ensure_background`), else
/// this process.
pub(super) fn connect(
    dir: &Path,
    ensure_background: bool,
    within: Duration,
) -> Result<Link, Problem> {
    let unavailable = || {
        Problem::new(
            "unavailable",
            t!("main-picacho-is-already-running-but-isnt"),
            UNAVAILABLE,
        )
    };
    let deadline = web_time::Instant::now() + within;
    let mut ensured = !ensure_background;
    loop {
        match Session::open(dir, OPEN_WAIT) {
            Ok(session) => {
                return Ok(Link {
                    asker: Arc::new(Asker::Session(session)),
                    headless: None,
                });
            }
            // One from before sessions: a request per connection.
            Err(Unopened::Unsupported) if instance::running(dir) => {
                return Ok(Link {
                    asker: Arc::new(Asker::OneShot(dir.to_owned())),
                    headless: None,
                });
            }
            Err(Unopened::NotRunning) => {
                crate::manage::paths::prepare();
                if !ensured {
                    ensured = true;
                    if resident::ensure_background(dir, resident::ENSURE_WAIT) {
                        continue;
                    }
                }
                match Headless::open(dir) {
                    Ok(Some(headless)) => {
                        return match Session::open(dir, OPEN_WAIT) {
                            Ok(session) => Ok(Link {
                                asker: Arc::new(Asker::Session(session)),
                                headless: Some(headless),
                            }),
                            Err(_) => {
                                let _ = headless.close();
                                Err(unavailable())
                            }
                        };
                    }
                    // A Picacho started meanwhile: asked next.
                    Ok(None) => {}
                    Err(e) => {
                        return Err(Problem::new(
                            "internal",
                            automation::clean(&format!("{e:#}")),
                            FAILED,
                        ));
                    }
                }
            }
            // Starting, quitting, or busy with other sessions.
            Err(Unopened::Unsupported | Unopened::NoAnswer | Unopened::Refused) => {}
        }
        if web_time::Instant::now() >= deadline {
            return Err(unavailable());
        }
        crate::sys::thread::sleep(RETRY_EVERY);
    }
}

/// The requests being answered: at most `max` at once.
struct Slots {
    busy: Mutex<usize>,
    freed: Condvar,
    max: usize,
}

impl Slots {
    fn new(max: usize) -> Self {
        Self {
            busy: Mutex::new(0),
            freed: Condvar::new(),
            max: max.max(1),
        }
    }

    fn busy(&self) -> std::sync::MutexGuard<'_, usize> {
        self.busy.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Waits for a free slot and takes it.
    fn take(&self) {
        let mut busy = self.busy();
        while *busy >= self.max {
            busy = self.freed.wait(busy).unwrap_or_else(|e| e.into_inner());
        }
        *busy += 1;
    }

    fn free(&self) {
        *self.busy() -= 1;
        self.freed.notify_all();
    }

    /// Waits until nothing is being answered.
    fn wait_idle(&self) {
        let mut busy = self.busy();
        while *busy > 0 {
            busy = self.freed.wait(busy).unwrap_or_else(|e| e.into_inner());
        }
    }

    fn idle(&self) -> bool {
        *self.busy() == 0
    }
}

/// A line read from standard input: too long ones are read to their end
/// and passed by.
enum Input {
    Line(Vec<u8>),
    TooLong,
}

/// The next line of `input` (`None` once it ends), read no further than
/// `max` bytes into it.
fn next_line(input: &mut impl BufRead, max: usize) -> std::io::Result<Option<Input>> {
    let mut line = Vec::new();
    let mut too_long = false;
    let mut any = false;
    loop {
        let buffer = match input.fill_buf() {
            Ok(buffer) => buffer,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        };
        if buffer.is_empty() {
            return Ok(any.then_some(if too_long {
                Input::TooLong
            } else {
                Input::Line(line)
            }));
        }
        any = true;
        let (part, ended) = match buffer.iter().position(|&b| b == b'\n') {
            Some(end) => (&buffer[..end], Some(end + 1)),
            None => (buffer, None),
        };
        if !too_long {
            if line.len() + part.len() > max {
                too_long = true;
                line = Vec::new();
            } else {
                line.extend_from_slice(part);
            }
        }
        let used = ended.unwrap_or(buffer.len());
        input.consume(used);
        if ended.is_some() {
            return Ok(Some(if too_long {
                Input::TooLong
            } else {
                Input::Line(line)
            }));
        }
    }
}

/// Runs a session on `dir` for standard input's requests, printing its
/// frames; returns the exit status.
pub(super) fn run(dir: &Path, ensure_background: bool) -> i32 {
    // Standard input is read on a thread of its own (`serve`); locked
    // there, as nothing else reads it.
    let input = std::io::BufReader::new(std::io::stdin());
    serve(
        dir,
        ensure_background,
        input,
        Out::new(Box::new(std::io::stdout())),
    )
}

/// Answers `input`'s requests through the Picacho on `dir`, writing frames
/// to `out`, until `input` ends and each is answered.
fn serve(
    dir: &Path,
    ensure_background: bool,
    input: impl BufRead + Send + 'static,
    out: Out,
) -> i32 {
    let link = match connect(dir, ensure_background, RECONNECT_FOR) {
        Ok(link) => link,
        Err(problem) => {
            out.unasked(
                Unasked::Refused(Reply::failed(Failure::Unavailable, problem.message)),
                &[],
            );
            return problem.status;
        }
    };
    let max_in_flight = match &*link.asker {
        Asker::Session(session) => session.max_in_flight(),
        Asker::OneShot(_) => 1,
    };
    out.frame(&Frame::Ready {
        v: automation::PROTOCOL,
        capabilities: link.asker.capabilities(),
        max_in_flight,
    });
    // Read ahead one line at most: requests wait for a slot meanwhile.
    let (lines, read) = std::sync::mpsc::sync_channel::<Input>(1);
    let reader = crate::sys::thread::Builder::new()
        .name("picacho-session-stdin".into())
        .spawn(move || {
            let mut input = input;
            while let Ok(Some(line)) = next_line(&mut input, MAX_LINE) {
                if lines.send(line).is_err() {
                    break;
                }
            }
        });
    if reader.is_err() {
        link.close();
        return UNAVAILABLE;
    }
    let slots = Arc::new(Slots::new(max_in_flight));
    // The requests being answered, by their ids, and what cancels each.
    let flying: Arc<Mutex<HashMap<u64, Cancel>>> = Arc::default();
    let mut link = Some(link);
    loop {
        let line = match read.recv_timeout(TICK) {
            Ok(line) => line,
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                // The window, asked for while nothing is answered, opens
                // now; the next request goes to it.
                if slots.idle()
                    && let Some(open) = &link
                    && open.headless.as_ref().is_some_and(Headless::wants_window)
                    && let Some(open) = link.take()
                {
                    open.close();
                }
                continue;
            }
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
        };
        let capabilities = link
            .as_ref()
            .map(|l| l.asker.capabilities())
            .unwrap_or_default();
        // Cancelling: its answer comes as ever (`cancelled`, or what it
        // came to). One answered already, or never asked, is passed by.
        if let Input::Line(bytes) = &line
            && let Some(id) = cancel_of(bytes)
        {
            if let Some(cancel) = flying.lock().unwrap_or_else(|e| e.into_inner()).get(&id) {
                cancel.cancel();
            }
            continue;
        }
        let request = match line {
            Input::Line(bytes) if bytes.iter().all(u8::is_ascii_whitespace) => continue,
            Input::Line(bytes) => read_request(&bytes).map_err(|unasked| *unasked),
            Input::TooLong => Err(Unasked::Refused(Reply::failed(Failure::TooLarge, "line"))),
        };
        let request = match request {
            Ok(request) => request,
            Err(unasked) => {
                out.unasked(unasked, &capabilities);
                continue;
            }
        };
        // Its answer couldn't be told from the other's.
        let cancel = Cancel::new();
        let fresh = match flying
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .entry(request.id)
        {
            std::collections::hash_map::Entry::Occupied(_) => false,
            std::collections::hash_map::Entry::Vacant(free) => {
                free.insert(cancel.clone());
                true
            }
        };
        if !fresh {
            out.unasked(
                Unasked::Refused(Reply::failed(Failure::BadRequest, "id")),
                &capabilities,
            );
            continue;
        }
        // A Picacho gone, or this one's to hand over: once nothing is
        // answered, the session goes on with the next.
        if link.as_ref().is_none_or(Link::spent) {
            slots.wait_idle();
            if let Some(spent) = link.take() {
                spent.close();
            }
            link = connect(dir, ensure_background, RECONNECT_FOR).ok();
        }
        let Some(open) = &link else {
            flying
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .remove(&request.id);
            out.unasked(
                Unasked::Answer(
                    request.id,
                    Reply::failed(
                        Failure::Unavailable,
                        t!("main-picacho-is-already-running-but-isnt"),
                    ),
                ),
                &capabilities,
            );
            continue;
        };
        if matches!(
            request.asked.request,
            automation::Request::Compose(_) | automation::Request::Open(_)
        ) && !request.asked.dry_run
        {
            // The window comes forward once it shows.
            instance::pass_activation(dir);
        }
        slots.take();
        let asker = open.asker.clone();
        let (told, slots_done, flying_done) = (out.clone(), slots.clone(), flying.clone());
        let spawned = crate::sys::thread::Builder::new()
            .name("picacho-session-ask".into())
            .spawn(move || {
                let Pending { id, asked, wait } = request;
                let answered = ask(
                    &asker,
                    &asked,
                    wait,
                    |progress| {
                        told.frame(&Frame::Progress {
                            id,
                            progress: progress.clone(),
                        });
                    },
                    &|| cancel.is_cancelled(),
                    true,
                );
                flying_done
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .remove(&id);
                told.frame(&Frame::Answer { id, answered });
                slots_done.free();
            });
        if spawned.is_err() {
            slots.free();
            out.unasked(
                Unasked::Refused(Reply::failed(Failure::Busy, "")),
                &capabilities,
            );
        }
    }
    slots.wait_idle();
    if let Some(open) = link {
        open.close();
    }
    OK
}

/// Asks `asked` through `asker`, waiting up to `wait`, telling `progress`
/// of each step; asked again while Picacho is too busy to start it. Once
/// `stopped` says so it isn't asked again, and Picacho is told to cancel
/// it: it's then no longer waited for and said unavailable (`stopped`),
/// or, `keep_waiting`, its answer is still waited for (`cancelled`, or
/// what it came to).
pub(super) fn ask(
    asker: &Asker,
    asked: &Asked,
    wait: Duration,
    mut progress: impl FnMut(&Progress),
    stopped: &dyn Fn() -> bool,
    keep_waiting: bool,
) -> Answered {
    let deadline = web_time::Instant::now() + wait;
    loop {
        let left = deadline.saturating_duration_since(web_time::Instant::now());
        let unavailable = |detail: &str| {
            answered_here(
                Reply::failed(Failure::Unavailable, detail),
                &asker.capabilities(),
            )
        };
        if stopped() {
            // Not asked (again): nothing was done.
            if keep_waiting {
                return answered_here(Reply::failed(Failure::Cancelled, ""), &asker.capabilities());
            }
            return unavailable("stopped");
        }
        match asker.ask(asked, left, &mut progress, stopped, keep_waiting) {
            Exchange::Answered(answered) => {
                let busy = matches!(
                    answered.reply,
                    Reply::Failed {
                        error: Failure::Busy,
                        ..
                    }
                );
                if busy && left > BUSY_AGAIN * 2 && !stopped() {
                    crate::sys::thread::sleep(BUSY_AGAIN);
                    continue;
                }
                let reply = negotiated(asked, answered.clone());
                return Answered { reply, ..answered };
            }
            Exchange::NoAnswer => return unavailable("no_answer"),
            Exchange::Unanswered | Exchange::NotRunning => return unavailable("connection"),
        }
    }
}

#[cfg(test)]
#[path = "cli_session_tests.rs"]
mod tests;
