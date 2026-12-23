//! Contact photos given by address (vCard 4's `PHOTO:https://…`, 3.0's
//! `VALUE=uri`, 2.1's `VALUE=URL`, Google's photo links): fetched to be
//! shown, never saved into the card. The address is the card's, which
//! anyone who sent or shared it chose: only `https` to servers on the
//! internet (`public_net`), redirected only there, within bounds, and only
//! pictures (`image` must know the format; SVG is never taken).
//!
//! What was fetched is kept in memory for this run, so a photo is fetched
//! once however often the list is drawn, and a failure isn't tried again
//! for `RETRY_AFTER`.
use anyhow::{Result, bail, ensure};
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;
use web_time::Instant;

/// The largest photo read: a contact's picture is tens of kilobytes; a
/// server could otherwise send without end.
pub const MAX_PHOTO_BYTES: u64 = 5 * 1024 * 1024;
/// The longest photo address fetched.
const MAX_URL_LEN: usize = 4096;
/// Redirects followed.
const MAX_REDIRECTS: usize = 5;
/// The whole request's time.
const TIMEOUT: Duration = Duration::from_secs(15);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(6);
/// Photos fetched at once; others wait their turn.
const MAX_PARALLEL: usize = 4;
/// Photos kept fetched, and their bytes together: the oldest go first.
const MAX_KEPT: usize = 512;
const MAX_KEPT_BYTES: usize = 32 * 1024 * 1024;
/// How long a photo that couldn't be fetched isn't asked for again.
const RETRY_AFTER: Duration = Duration::from_secs(10 * 60);

/// The address of a photo given by address, where it is one Picacho
/// fetches: `https` (any `http` in tests, whose servers are plain), with a
/// host and no user name or password in it.
pub fn fetchable(photo: &str) -> Option<url::Url> {
    let photo = photo.trim();
    if photo.is_empty() || photo.len() > MAX_URL_LEN {
        return None;
    }
    let url = url::Url::parse(photo).ok()?;
    let scheme_ok = url.scheme() == "https" || (cfg!(test) && url.scheme() == "http");
    (scheme_ok && url.host().is_some() && url.username().is_empty() && url.password().is_none())
        .then_some(url)
}

/// The client for photo addresses, which strangers choose: only servers
/// on the internet (`public_net::PublicOnly`), redirected only there, over
/// https.
fn client(tls: native_tls::TlsConnector) -> Result<reqwest::blocking::Client> {
    Ok(crate::sync::trust::http_client_public(tls)
        .timeout(TIMEOUT)
        .connect_timeout(CONNECT_TIMEOUT)
        .https_only(!cfg!(test))
        .dns_resolver(Arc::new(crate::sync::public_net::PublicOnly))
        .redirect(crate::sync::public_net::public_redirects(MAX_REDIRECTS))
        .user_agent(crate::sync::PUBLIC_USER_AGENT)
        .build()?)
}

/// The picture at `url`: refused where it would reach this computer or its
/// network, isn't a picture, or is larger than `MAX_PHOTO_BYTES`.
fn fetch(url: &url::Url, tls: native_tls::TlsConnector) -> Result<Vec<u8>> {
    use std::io::Read as _;
    ensure!(
        !crate::sync::public_net::reaches_inside(url),
        t!("sync-public-net-the-address-leads-to-a-local")
    );
    let response = client(tls)?
        .get(url.clone())
        .header(
            reqwest::header::ACCEPT,
            "image/webp,image/png,image/jpeg,image/gif,image/*;q=0.8",
        )
        .send()?
        .error_for_status()?;
    let kind = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if !(kind.is_empty()
        || kind.starts_with("image/")
        || kind.starts_with("application/octet-stream"))
        || kind.starts_with("image/svg")
    {
        bail!("not a picture: {kind}");
    }
    if response
        .content_length()
        .is_some_and(|n| n > MAX_PHOTO_BYTES)
    {
        bail!(t!("sync-public-net-the-servers-answer-is-too-large"));
    }
    let mut bytes = Vec::new();
    response.take(MAX_PHOTO_BYTES + 1).read_to_end(&mut bytes)?;
    ensure!(
        bytes.len() as u64 <= MAX_PHOTO_BYTES,
        t!("sync-public-net-the-servers-answer-is-too-large")
    );
    ensure!(image::guess_format(&bytes).is_ok(), "not a picture: {kind}");
    Ok(bytes)
}

/// What is known of one address.
enum Kept {
    Fetching,
    Fetched(Arc<Vec<u8>>),
    Failed(Instant),
}

#[derive(Default)]
struct Cache {
    by_url: HashMap<String, Kept>,
    /// Fetched addresses, oldest first.
    order: VecDeque<String>,
    bytes: usize,
    running: usize,
}

impl Cache {
    fn keep(&mut self, url: &str, bytes: Arc<Vec<u8>>) {
        self.bytes += bytes.len();
        self.by_url.insert(url.to_owned(), Kept::Fetched(bytes));
        self.order.push_back(url.to_owned());
        while self.order.len() > MAX_KEPT || self.bytes > MAX_KEPT_BYTES {
            let Some(old) = self.order.pop_front() else {
                break;
            };
            if let Some(Kept::Fetched(b)) = self.by_url.remove(&old) {
                self.bytes -= b.len();
            }
        }
    }

    /// Failures are kept only until they may be tried again, and never
    /// more of them than of photos.
    fn note_failure(&mut self, url: &str) {
        let now = Instant::now();
        let failures = self
            .by_url
            .values()
            .filter(|k| matches!(k, Kept::Failed(_)))
            .count();
        if failures >= MAX_KEPT {
            // Those that may be tried again; or, all still fresh, every one
            // (each is then tried again once, sooner than it would be).
            self.by_url.retain(
                |_, k| !matches!(k, Kept::Failed(at) if now.duration_since(*at) >= RETRY_AFTER),
            );
            if failures
                <= self
                    .by_url
                    .values()
                    .filter(|k| matches!(k, Kept::Failed(_)))
                    .count()
            {
                self.by_url.retain(|_, k| !matches!(k, Kept::Failed(_)));
            }
        }
        self.by_url.insert(url.to_owned(), Kept::Failed(now));
    }
}

fn cache() -> &'static (Mutex<Cache>, Condvar) {
    static CACHE: std::sync::OnceLock<(Mutex<Cache>, Condvar)> = std::sync::OnceLock::new();
    CACHE.get_or_init(Default::default)
}

/// A fetch under way: counted while it runs, and its address marked
/// failed should it end without a result (a panic), so those waiting for
/// it don't wait forever.
struct Running<'a> {
    key: &'a str,
    done: bool,
}

impl Drop for Running<'_> {
    fn drop(&mut self) {
        let (lock, ready) = cache();
        let mut cache = lock.lock().unwrap_or_else(|e| e.into_inner());
        cache.running -= 1;
        if !self.done {
            cache.note_failure(self.key);
        }
        drop(cache);
        ready.notify_all();
    }
}

/// The picture at `url`, fetched once (`fetch`, with `tls` asked for only
/// then) and kept; none where it can't be, until `RETRY_AFTER` has passed.
/// Blocks while `MAX_PARALLEL` others are fetched, or the same address is.
fn fetch_kept(
    url: &url::Url,
    tls: impl FnOnce() -> Result<native_tls::TlsConnector>,
) -> Option<Arc<Vec<u8>>> {
    let key = url.as_str();
    let (lock, ready) = cache();
    let mut cache = lock.lock().unwrap_or_else(|e| e.into_inner());
    loop {
        match cache.by_url.get(key) {
            Some(Kept::Fetched(bytes)) => return Some(bytes.clone()),
            Some(Kept::Failed(at)) if at.elapsed() < RETRY_AFTER => return None,
            Some(Kept::Fetching) => {}
            _ if cache.running < MAX_PARALLEL => break,
            _ => {}
        }
        cache = ready.wait(cache).unwrap_or_else(|e| e.into_inner());
    }
    cache.by_url.insert(key.to_owned(), Kept::Fetching);
    cache.running += 1;
    drop(cache);
    let mut running = Running { key, done: false };
    let fetched = tls().and_then(|tls| fetch(url, tls)).ok().map(Arc::new);
    let mut cache = lock.lock().unwrap_or_else(|e| e.into_inner());
    match &fetched {
        Some(bytes) => cache.keep(key, bytes.clone()),
        None => cache.note_failure(key),
    }
    running.done = true;
    drop(cache);
    drop(running);
    fetched
}

/// Asked for and not yet fetched (`request`); more are answered with none.
const MAX_QUEUED: usize = 1024;

/// A photo asked for: its address, how to reach it, and where its bytes go.
type Request = (
    url::Url,
    Box<dyn FnOnce() -> Result<native_tls::TlsConnector> + Send>,
    futures::channel::oneshot::Sender<Option<Arc<Vec<u8>>>>,
);

#[derive(Default)]
struct Queue {
    waiting: VecDeque<Request>,
    workers: usize,
}

fn queue() -> &'static Mutex<Queue> {
    static QUEUE: std::sync::OnceLock<Mutex<Queue>> = std::sync::OnceLock::new();
    QUEUE.get_or_init(Default::default)
}

/// `fetch_kept` on threads of its own, at most `MAX_PARALLEL`, so a list
/// of photos waits there rather than holding a window's background
/// threads: the answer comes through the receiver (none where it can't be
/// fetched, or too many are waiting).
pub fn request(
    url: url::Url,
    tls: impl FnOnce() -> Result<native_tls::TlsConnector> + Send + 'static,
) -> futures::channel::oneshot::Receiver<Option<Arc<Vec<u8>>>> {
    let (sender, receiver) = futures::channel::oneshot::channel();
    {
        let (lock, _) = cache();
        let cache = lock.lock().unwrap_or_else(|e| e.into_inner());
        match cache.by_url.get(url.as_str()) {
            Some(Kept::Fetched(bytes)) => {
                let _ = sender.send(Some(bytes.clone()));
                return receiver;
            }
            Some(Kept::Failed(at)) if at.elapsed() < RETRY_AFTER => {
                let _ = sender.send(None);
                return receiver;
            }
            _ => {}
        }
    }
    let mut q = queue().lock().unwrap_or_else(|e| e.into_inner());
    if q.waiting.len() >= MAX_QUEUED {
        let _ = sender.send(None);
        return receiver;
    }
    q.waiting.push_back((url, Box::new(tls), sender));
    if q.workers < MAX_PARALLEL {
        let started = crate::sys::thread::Builder::new()
            .name("contact-photos".into())
            .spawn(work);
        match started {
            Ok(_) => q.workers += 1,
            // No thread to fetch it: none, rather than waiting forever.
            Err(_) if q.workers == 0 => {
                if let Some((_, _, sender)) = q.waiting.pop_back() {
                    let _ = sender.send(None);
                }
            }
            Err(_) => {}
        }
    }
    receiver
}

/// Fetches what's asked for until nothing is.
fn work() {
    loop {
        let next = {
            let mut q = queue().lock().unwrap_or_else(|e| e.into_inner());
            match q.waiting.pop_front() {
                Some(next) => next,
                None => {
                    q.workers -= 1;
                    return;
                }
            }
        };
        let (url, tls, sender) = next;
        // Asked for by a list no longer shown: not fetched.
        if sender.is_canceled() {
            continue;
        }
        let fetched =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| fetch_kept(&url, tls)))
                .unwrap_or(None);
        let _ = sender.send(fetched);
    }
}

#[cfg(test)]
#[path = "photo_tests.rs"]
mod tests;
