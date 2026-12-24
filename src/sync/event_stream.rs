//! Reading an event stream (`text/event-stream`, HTML's server-sent
//! events) over a blocking response: JMAP's event source (`jmap`) and
//! zero-access Pinal Mail's (`za::events`).
use anyhow::{Result, bail};
use std::io::BufRead;
use std::time::Duration;

/// A response body read on a thread of its own, so that a stream which
/// goes silent (a dead connection, which a blocking read waits on for
/// good) ends after `silence`, and `stop` is noticed within a second.
///
/// The reading thread can't be interrupted: given up on, it ends when the
/// connection does, at the request's own timeout at the latest.
pub(crate) struct Watched<'a> {
    chunks: std::sync::mpsc::Receiver<Vec<u8>>,
    pending: Vec<u8>,
    at: usize,
    stop: &'a std::sync::atomic::AtomicBool,
    silence: Duration,
}
impl<'a> Watched<'a> {
    pub(crate) fn new(
        mut body: impl std::io::Read + Send + 'static,
        stop: &'a std::sync::atomic::AtomicBool,
        silence: Duration,
    ) -> Self {
        let (tx, chunks) = std::sync::mpsc::sync_channel::<Vec<u8>>(4);
        crate::sys::thread::spawn(move || {
            let mut buf = vec![0; 8192];
            // Ends with the body, or once nobody reads (the receiver gone);
            // a dead connection's read ends at the request's own timeout.
            while let Ok(n) = body.read(&mut buf) {
                if n == 0 || tx.send(buf[..n].to_vec()).is_err() {
                    break;
                }
            }
        });
        Self {
            chunks,
            pending: Vec::new(),
            at: 0,
            stop,
            silence,
        }
    }
}
impl std::io::Read for Watched<'_> {
    fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
        use std::sync::mpsc::RecvTimeoutError;
        if self.at >= self.pending.len() {
            let since = web_time::Instant::now();
            loop {
                if self.stop.load(std::sync::atomic::Ordering::Acquire) {
                    return Ok(0);
                }
                match self.chunks.recv_timeout(Duration::from_secs(1)) {
                    Ok(chunk) => {
                        self.pending = chunk;
                        self.at = 0;
                        break;
                    }
                    Err(RecvTimeoutError::Disconnected) => return Ok(0),
                    Err(RecvTimeoutError::Timeout) if since.elapsed() >= self.silence => {
                        return Err(std::io::Error::new(
                            std::io::ErrorKind::TimedOut,
                            t!("sync-jmap-the-jmap-event-stream-went-silent"),
                        ));
                    }
                    Err(RecvTimeoutError::Timeout) => {}
                }
            }
        }
        let n = out.len().min(self.pending.len() - self.at);
        out[..n].copy_from_slice(&self.pending[self.at..self.at + n]);
        self.at += n;
        Ok(n)
    }
}

/// Reads an event stream until `stop` or its end, calling `on_event` with
/// each event's name and data (both empty for a block of comments alone,
/// which still says the stream is alive); answering false ends it. Each
/// event's id is kept in `last_id`, for the next stream's `Last-Event-ID`.
pub(crate) fn read(
    mut reader: impl BufRead,
    stop: &std::sync::atomic::AtomicBool,
    last_id: &std::sync::Mutex<String>,
    on_event: &mut dyn FnMut(&str, &str) -> Result<bool>,
) -> Result<()> {
    use std::io::Read as _;
    use std::sync::atomic::Ordering;
    let mut event = String::new();
    let mut data = String::new();
    // A state change is a few hundred bytes: a stream that sends more
    // than this without ending an event (or a line) is cut off rather
    // than held in memory as it grows.
    const MOST: u64 = 1 << 20;
    let mut line = String::new();
    loop {
        if stop.load(Ordering::Acquire) {
            return Ok(());
        }
        line.clear();
        match (&mut reader).take(MOST).read_line(&mut line) {
            // The stream ended (a timeout, or the server closed it).
            Ok(0) | Err(_) => return Ok(()),
            Ok(_) => {}
        }
        if !line.ends_with('\n') || data.len() as u64 > MOST {
            bail!(t!("sync-jmap-the-jmap-event-stream-sent-more"));
        }
        let line = line.trim_end_matches(['\r', '\n']);
        if line.is_empty() {
            if !on_event(&event, &data)? {
                return Ok(());
            }
            event.clear();
            data.clear();
        } else if let Some(v) = line.strip_prefix("event:") {
            event = v.trim().to_owned();
        } else if let Some(v) = line.strip_prefix("id:") {
            let v = v.strip_prefix(' ').unwrap_or(v);
            if !v.contains('\0') && v.len() < 1024 {
                *last_id.lock().unwrap_or_else(|e| e.into_inner()) = v.to_owned();
            }
        } else if let Some(v) = line.strip_prefix("data:") {
            // A field's lines are one value, joined by line feeds.
            if !data.is_empty() {
                data.push('\n');
            }
            // One space after the colon is the field's, not the value's.
            data.push_str(v.strip_prefix(' ').unwrap_or(v));
        }
    }
}
