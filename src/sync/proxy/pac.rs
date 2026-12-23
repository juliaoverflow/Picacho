//! Proxy auto-configuration (PAC) files: the JavaScript function
//! `FindProxyForURL(url, host)` a network's administrator publishes, which
//! names the proxies (or none) for each address.
//!
//! A worker thread per file fetches it (straight, never through a proxy)
//! and keeps the answers, which callers read; only a server's first
//! connection waits for the file, a bounded time, going straight to the
//! server if it doesn't answer, as browsers do when a PAC file fails.
//! Later answers past their time are used while the file is asked again.
//!
//! The file runs in Boa, a JavaScript engine written in Rust, held to loop
//! and recursion limits and each run to a deadline. On computers it runs
//! in a process of its own (`child`), which the worker stops when an
//! answer is late (a builtin's callback can keep the engine past its
//! deadline) and which ends itself past a memory limit. Phones can't start
//! one, and run it on the worker's thread.
use super::tunnel::sendable_host;
use boa_engine::{Context, JsResult, JsString, JsValue, NativeFunction, Script, Source, js_string};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, SyncSender, TrySendError, sync_channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use web_time::Instant;

/// The largest PAC file read: real ones are a few kilobytes.
const MAX_SCRIPT: u64 = 1024 * 1024;
/// How long a caller waits for an answer before going direct.
const ANSWER_WAIT: Duration = Duration::from_secs(4);
/// How long the file's own top level may run as it loads.
const LOAD_BUDGET: Duration = Duration::from_secs(3);
/// How long one `FindProxyForURL` may run.
const CALL_BUDGET: Duration = Duration::from_secs(2);
/// How long an answer is kept for the same scheme, host and port.
const ANSWER_TTL: Duration = Duration::from_secs(5 * 60);
/// How long a failure (no answer) is kept, so a broken file isn't asked
/// again for every connection.
const FAILURE_TTL: Duration = Duration::from_secs(30);
/// At most this many answers kept; past it, the oldest are dropped.
const MAX_ANSWERS: usize = 512;
/// At most this many requests wait for the worker.
const QUEUE: usize = 32;
/// The file is fetched again after this long, as it may change.
const REFRESH: Duration = Duration::from_secs(60 * 60);
/// After the file failed to load, it isn't tried again for this long.
const RETRY_LOAD: Duration = Duration::from_secs(60);
/// How long a DNS lookup from the file (`dnsResolve`) may take.
const DNS_WAIT: Duration = Duration::from_secs(2);
/// Answers' entries past this many are ignored.
const MAX_ENTRIES: usize = 8;
/// At most this many DNS lookups per run of the file (`dnsResolve` and the
/// like): each blocks between the engine's deadline checks.
const MAX_LOOKUPS_PER_RUN: usize = 8;
/// At most this many lookups waited on, or left running past their wait,
/// at once: a resolver that hangs doesn't gather threads.
const MAX_LOOKUPS_IN_FLIGHT: usize = 4;

/// Lookups whose thread hasn't finished.
static LOOKUPS_IN_FLIGHT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// One way to the server a PAC file names, in its order of preference.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum PacHop {
    Direct,
    /// `PROXY host:port`: an HTTP proxy.
    Http(String, u16),
    /// `HTTPS host:port`: an HTTP proxy reached over TLS (web requests only).
    Https(String, u16),
    /// `SOCKS` or `SOCKS4 host:port`.
    Socks4(String, u16),
    /// `SOCKS5 host:port`, which looks names up itself.
    Socks5(String, u16),
}

/// Reads a PAC answer (`"PROXY a:3128; SOCKS5 b:1080; DIRECT"`). Entries
/// it can't read are skipped; an answer with none it can is `DIRECT`.
pub(crate) fn parse_answer(answer: &str) -> Vec<PacHop> {
    let mut hops = Vec::new();
    for entry in answer.split(';').map(str::trim).filter(|e| !e.is_empty()) {
        if hops.len() >= MAX_ENTRIES {
            break;
        }
        let mut words = entry.split_ascii_whitespace();
        let keyword = words.next().unwrap_or_default().to_ascii_uppercase();
        let target = words.next();
        let hop = match (keyword.as_str(), target) {
            ("DIRECT", _) => Some(PacHop::Direct),
            ("PROXY" | "HTTP", Some(t)) => host_port(t, 80).map(|(h, p)| PacHop::Http(h, p)),
            ("HTTPS", Some(t)) => host_port(t, 443).map(|(h, p)| PacHop::Https(h, p)),
            ("SOCKS" | "SOCKS4", Some(t)) => host_port(t, 1080).map(|(h, p)| PacHop::Socks4(h, p)),
            ("SOCKS5", Some(t)) => host_port(t, 1080).map(|(h, p)| PacHop::Socks5(h, p)),
            _ => None,
        };
        if let Some(hop) = hop
            && !hops.contains(&hop)
        {
            hops.push(hop);
        }
    }
    if hops.is_empty() {
        hops.push(PacHop::Direct);
    }
    hops
}

/// `host:port` or `[v6]:port` (or a host alone, at `default`), if the host
/// can be sent to a proxy.
fn host_port(text: &str, default: u16) -> Option<(String, u16)> {
    let (host, port) = if let Some(rest) = text.strip_prefix('[') {
        let (host, after) = rest.split_once(']')?;
        let port = match after.strip_prefix(':') {
            Some(p) => p.parse().ok()?,
            None if after.is_empty() => default,
            None => return None,
        };
        (host.to_owned(), port)
    } else {
        match text.rsplit_once(':') {
            Some((h, p)) if !h.contains(':') => (h.to_owned(), p.parse().ok()?),
            Some(_) => return None,
            None => (text.to_owned(), default),
        }
    };
    (port != 0 && sendable_host(&host)).then(|| (host.to_ascii_lowercase(), port))
}

/// What the worker is asked.
enum Request {
    /// Finds the ways for `key` (`scheme://host:port`), puts them in the
    /// shared answers, and hands them to `reply` if anyone still waits.
    /// `refresh`: a stale answer is in use meanwhile, and is kept if this
    /// fails.
    Find {
        key: String,
        host: String,
        reply: Option<SyncSender<Vec<PacHop>>>,
        refresh: bool,
    },
    /// Loads (or reloads) the file now and says whether it worked.
    Check {
        reply: SyncSender<Result<(), String>>,
    },
    /// Loads the file ahead of the first request, so that request waits
    /// only for the file's answer.
    Warm,
}

/// What callers and the worker share.
struct Shared {
    /// Answers by `scheme://host:port`, and when found; no ways: the file
    /// failed for it.
    answers: Mutex<HashMap<String, (Vec<PacHop>, Instant)>>,
    /// When the worker took its current request (ms since `epoch`), or 0
    /// when idle: a worker busy past the callers' wait is wedged.
    busy_since: AtomicU64,
    epoch: Instant,
    /// The last failure, for Settings.
    last_error: Mutex<Option<String>>,
}
impl Shared {
    fn note(&self, error: String) {
        *self.last_error.lock().unwrap_or_else(|e| e.into_inner()) = Some(error);
    }
    fn remember(&self, key: String, hops: Vec<PacHop>) {
        let mut answers = self.answers.lock().unwrap_or_else(|e| e.into_inner());
        if answers.len() >= MAX_ANSWERS && !answers.contains_key(&key) {
            // The oldest half goes.
            let mut ages: Vec<Instant> = answers.values().map(|(_, at)| *at).collect();
            ages.sort_unstable();
            let cut = ages[ages.len() / 2];
            answers.retain(|_, (_, at)| *at > cut);
        }
        answers.insert(key, (hops, Instant::now()));
    }
}

/// `[Direct]` for a failure (no ways).
fn or_direct(hops: Vec<PacHop>) -> Vec<PacHop> {
    if hops.is_empty() {
        vec![PacHop::Direct]
    } else {
        hops
    }
}

/// A PAC file and the thread that runs it.
pub(crate) struct Pac {
    tx: SyncSender<Request>,
    shared: Arc<Shared>,
}

impl Pac {
    /// Starts the worker for the file at `url` (http, https or file), which
    /// fetches it (straight, never through a proxy) and loads it at once.
    pub(crate) fn start(url: String) -> Arc<Self> {
        let (tx, rx) = sync_channel(QUEUE);
        let shared = Arc::new(Shared {
            answers: Mutex::new(HashMap::new()),
            busy_since: AtomicU64::new(0),
            epoch: Instant::now(),
            last_error: Mutex::new(None),
        });
        let worker = shared.clone();
        let spawned = crate::sys::thread::Builder::new()
            .name("picacho-pac".into())
            // Room for the engine's own recursion limit, where it runs here.
            .stack_size(8 * 1024 * 1024)
            .spawn(move || Worker::new(&url, &worker).serve(&rx));
        if let Err(e) = spawned {
            shared.note(e.to_string());
        }
        let _ = tx.try_send(Request::Warm);
        Arc::new(Self { tx, shared })
    }

    /// Whether the worker has been on one request longer than anyone waits
    /// (a file running on the worker's own thread that a builtin keeps
    /// busy; one in a process of its own is stopped before then).
    fn wedged(&self) -> bool {
        let since = self.shared.busy_since.load(Ordering::Acquire);
        since != 0
            && (self.shared.epoch.elapsed().as_millis() as u64).saturating_sub(since)
                > (super::FETCH_TIMEOUT + CHILD_WAIT + ANSWER_WAIT).as_millis() as u64
    }

    /// The last failure to load or run the file, if any.
    pub(crate) fn last_error(&self) -> Option<String> {
        self.shared
            .last_error
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    /// The ways to `scheme://host:port/`, in order; `[Direct]` when the
    /// file can't answer in time. An answer past its time is used while
    /// the file is asked again, so only a server's first connection waits.
    pub(crate) fn find(&self, scheme: &str, host: &str, port: u16) -> Vec<PacHop> {
        let key = format!("{scheme}://{host}:{port}");
        {
            let mut answers = self
                .shared
                .answers
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            if let Some((hops, at)) = answers.get_mut(&key) {
                let ttl = if hops.is_empty() {
                    FAILURE_TTL
                } else {
                    ANSWER_TTL
                };
                if at.elapsed() < ttl {
                    return or_direct(hops.clone());
                }
                if !hops.is_empty() {
                    // Not asked again meanwhile; kept if asking fails.
                    *at = Instant::now();
                    let stale = hops.clone();
                    drop(answers);
                    let _ = self.tx.try_send(Request::Find {
                        key,
                        host: host.to_owned(),
                        reply: None,
                        refresh: true,
                    });
                    return stale;
                }
            }
        }
        if self.wedged() {
            self.shared.note(t!("sync-proxy-pac-wedged").into());
            return vec![PacHop::Direct];
        }
        let (reply, answer) = sync_channel(1);
        let request = Request::Find {
            key,
            host: host.to_owned(),
            reply: Some(reply),
            refresh: false,
        };
        match self.tx.try_send(request) {
            Ok(()) => {}
            Err(TrySendError::Full(_)) => {
                self.shared.note(t!("sync-proxy-pac-busy").into());
                return vec![PacHop::Direct];
            }
            Err(TrySendError::Disconnected(_)) => {
                self.shared.note(t!("sync-proxy-pac-stopped").into());
                return vec![PacHop::Direct];
            }
        }
        // Not in time: straight there this once. The worker still puts
        // the answer in `answers` for the next connection.
        answer
            .recv_timeout(ANSWER_WAIT)
            .unwrap_or_else(|_| vec![PacHop::Direct])
    }

    /// Loads the file now (fetching it again), for Settings' test.
    pub(crate) fn check(&self) -> Result<(), String> {
        let (reply, answer) = sync_channel(1);
        self.tx
            .try_send(Request::Check { reply })
            .map_err(|_| t!("sync-proxy-pac-busy").to_string())?;
        // Behind a load already going, then fetching and loading again.
        answer
            .recv_timeout((super::FETCH_TIMEOUT + CHILD_WAIT) * 2 + ANSWER_WAIT)
            .map_err(|_| t!("sync-proxy-pac-timed-out").to_string())?
    }
}

/// Runs after which the file is given up on for `RETRY_LOAD`: one that is
/// stopped every time (too slow, too large) isn't started again for every
/// connection.
const MAX_RESTARTS: u32 = 3;

/// Where the file runs: in a process of its own on computers (`child`),
/// which is stopped when it runs too long or grows too large; on phones,
/// which can't start one, on the worker's thread, held to the engine's own
/// limits.
enum Runner {
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    Child(child::Child),
    #[cfg_attr(not(any(target_os = "android", target_os = "ios")), allow(dead_code))]
    Thread(Box<Engine>),
}
impl Runner {
    fn start(source: &str) -> Result<Self, String> {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        return child::Child::start(source).map(Runner::Child);
        #[cfg(any(target_os = "android", target_os = "ios"))]
        return Engine::new(source).map(|e| Runner::Thread(Box::new(e)));
    }
    fn find(&mut self, url: &str, host: &str) -> Result<String, RunError> {
        match self {
            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            Self::Child(child) => child.find(url, host),
            Self::Thread(engine) => engine.find(url, host),
        }
    }
}

/// The worker's state: the file as fetched, and where it runs.
struct Worker<'a> {
    url: &'a str,
    shared: &'a Shared,
    /// The file's text, and when it was fetched.
    source: Option<(String, Instant)>,
    runner: Option<Runner>,
    /// When fetching or loading last failed, and why.
    failed_at: Option<Instant>,
    failure: String,
    /// Runs stopped (too slow, too large) since the last answer.
    restarts: u32,
}

impl<'a> Worker<'a> {
    fn new(url: &'a str, shared: &'a Shared) -> Self {
        Self {
            url,
            shared,
            source: None,
            runner: None,
            failed_at: None,
            failure: String::new(),
            restarts: 0,
        }
    }

    /// Answers in turn until the `Pac` is dropped.
    fn serve(mut self, rx: &Receiver<Request>) {
        while let Ok(request) = rx.recv() {
            self.shared.busy_since.store(
                (self.shared.epoch.elapsed().as_millis() as u64).max(1),
                Ordering::Release,
            );
            match request {
                Request::Warm => {
                    self.ready(false);
                }
                Request::Check { reply } => {
                    let loaded = self.ready(true);
                    let _ = reply.send(if loaded {
                        Ok(())
                    } else {
                        Err(self.failure.clone())
                    });
                }
                Request::Find {
                    key,
                    host,
                    reply,
                    refresh,
                } => {
                    let hops = match self.find(&format!("{key}/"), &host) {
                        Ok(text) => parse_answer(&text),
                        Err(e) => {
                            self.shared.note(e);
                            Vec::new()
                        }
                    };
                    // A refresh that failed keeps the answer in use.
                    if !(refresh && hops.is_empty()) {
                        self.shared.remember(key, hops.clone());
                    }
                    if let Some(reply) = reply {
                        let _ = reply.send(or_direct(hops));
                    }
                }
            }
            self.shared.busy_since.store(0, Ordering::Release);
        }
    }

    /// Fetches the file where needed (`again`: whatever its age) and starts
    /// it running; whether it is running.
    fn ready(&mut self, again: bool) -> bool {
        if !again
            && self.runner.is_some()
            && self
                .source
                .as_ref()
                .is_some_and(|(_, at)| at.elapsed() < REFRESH)
        {
            return true;
        }
        if !again && self.failed_at.is_some_and(|at| at.elapsed() < RETRY_LOAD) {
            return false;
        }
        if again
            || self
                .source
                .as_ref()
                .is_none_or(|(_, at)| at.elapsed() >= REFRESH)
        {
            self.runner = None;
            match fetch(self.url) {
                Ok(text) => self.source = Some((text, Instant::now())),
                Err(e) => return self.fail(e),
            }
        }
        if again {
            self.restarts = 0;
        }
        if self.runner.is_none() {
            let source = self
                .source
                .as_ref()
                .map(|(s, _)| s.as_str())
                .unwrap_or_default();
            match Runner::start(source) {
                Ok(runner) => self.runner = Some(runner),
                Err(e) => return self.fail(e),
            }
        }
        self.failed_at = None;
        true
    }

    fn fail(&mut self, error: String) -> bool {
        self.runner = None;
        self.failed_at = Some(Instant::now());
        self.failure = error.clone();
        self.shared.note(error);
        false
    }

    /// `FindProxyForURL(url, host)`'s answer.
    fn find(&mut self, url: &str, host: &str) -> Result<String, String> {
        if !self.ready(false) {
            return Err(self.failure.clone());
        }
        let Some(runner) = self.runner.as_mut() else {
            return Err(self.failure.clone());
        };
        match runner.find(url, host) {
            Ok(answer) => {
                self.restarts = 0;
                Ok(answer)
            }
            // Stopped, or past its deadline: a fresh start next time (a
            // context left mid-run can't be reused).
            Err(stopped @ (RunError::Slow | RunError::Stopped)) => {
                self.runner = None;
                self.restarts += 1;
                let error = stopped.to_string();
                if self.restarts >= MAX_RESTARTS {
                    self.fail(error.clone());
                }
                Err(error)
            }
            Err(thrown) => Err(thrown.to_string()),
        }
    }
}

/// The PAC file's text, from the network (straight, never through a
/// proxy) or a file on this computer, at most `MAX_SCRIPT` bytes.
#[allow(
    clippy::disallowed_methods,
    reason = "the PAC file is fetched straight, before a proxy is chosen"
)]
fn fetch(url: &str) -> Result<String, String> {
    let parsed = url::Url::parse(url).map_err(|e| e.to_string())?;
    let bytes = match parsed.scheme() {
        "file" => {
            use std::io::Read as _;
            let path = parsed
                .to_file_path()
                .map_err(|()| t!("sync-proxy-pac-bad-url").to_string())?;
            let file = crate::sys::fs::File::open(&path).map_err(|e| e.to_string())?;
            let mut bytes = Vec::new();
            file.take(MAX_SCRIPT + 1)
                .read_to_end(&mut bytes)
                .map_err(|e| e.to_string())?;
            bytes
        }
        "http" | "https" => {
            use std::io::Read as _;
            // A company's PAC file may be served with its own authority's
            // certificate.
            let client = crate::sync::trust::add_web_roots(reqwest::blocking::Client::builder())
                .no_proxy()
                .timeout(super::FETCH_TIMEOUT)
                .connect_timeout(Duration::from_secs(5))
                .redirect(reqwest::redirect::Policy::limited(3))
                .user_agent(crate::sync::USER_AGENT)
                .build()
                .map_err(|e| e.to_string())?;
            let response = client
                .get(parsed)
                .send()
                .and_then(reqwest::blocking::Response::error_for_status)
                .map_err(|e| e.to_string())?;
            let mut bytes = Vec::new();
            response
                .take(MAX_SCRIPT + 1)
                .read_to_end(&mut bytes)
                .map_err(|e| e.to_string())?;
            bytes
        }
        _ => return Err(t!("sync-proxy-pac-bad-url").into()),
    };
    if bytes.len() as u64 > MAX_SCRIPT {
        return Err(t!("sync-proxy-pac-too-large").into());
    }
    let text = String::from_utf8_lossy(&bytes);
    Ok(text.strip_prefix('\u{feff}').unwrap_or(&text).to_owned())
}

/// A loaded PAC file in its own JavaScript context.
struct Engine {
    // Declared before the context, so it is dropped first.
    call: Script,
    context: Context,
}

/// The helpers PAC files may call (Netscape's, and Microsoft's IPv6 ones),
/// written here in JavaScript over the native `dnsResolve`,
/// `dnsResolveEx`, `myIpAddress`, `myIpAddressEx`, `isInNetEx` and
/// `sortIpAddressList` registered beside them.
const PRELUDE: &str = r#"
var __picachoDays = ['SUN', 'MON', 'TUE', 'WED', 'THU', 'FRI', 'SAT'];
var __picachoMonths = ['JAN', 'FEB', 'MAR', 'APR', 'MAY', 'JUN', 'JUL', 'AUG', 'SEP', 'OCT', 'NOV', 'DEC'];
function __picachoIp4(text) {
  var parts = String(text).split('.');
  if (parts.length !== 4) return null;
  var n = 0;
  for (var i = 0; i < 4; i++) {
    if (!/^[0-9]{1,3}$/.test(parts[i])) return null;
    var v = parseInt(parts[i], 10);
    if (v > 255) return null;
    n = n * 256 + v;
  }
  return n;
}
function __picachoNow(gmt) {
  var d = new Date();
  return gmt
    ? { day: d.getUTCDay(), date: d.getUTCDate(), month: d.getUTCMonth(), year: d.getUTCFullYear(),
        secs: d.getUTCHours() * 3600 + d.getUTCMinutes() * 60 + d.getUTCSeconds() }
    : { day: d.getDay(), date: d.getDate(), month: d.getMonth(), year: d.getFullYear(),
        secs: d.getHours() * 3600 + d.getMinutes() * 60 + d.getSeconds() };
}
function __picachoArgs(list) {
  var args = Array.prototype.slice.call(list);
  var gmt = args.length > 0 && String(args[args.length - 1]).toUpperCase() === 'GMT';
  if (gmt) args.pop();
  return { args: args, gmt: gmt };
}
function __picachoWithin(now, from, to) {
  return from <= to ? (now >= from && now <= to) : (now >= from || now <= to);
}
function isPlainHostName(host) {
  host = String(host);
  return host.indexOf('.') < 0 && host.indexOf(':') < 0;
}
function dnsDomainIs(host, domain) {
  host = String(host).toLowerCase();
  domain = String(domain).toLowerCase();
  return host.length >= domain.length && host.substring(host.length - domain.length) === domain;
}
function localHostOrDomainIs(host, hostdom) {
  host = String(host).toLowerCase();
  hostdom = String(hostdom).toLowerCase();
  if (host === hostdom) return true;
  return host.indexOf('.') < 0 && hostdom.indexOf(host + '.') === 0;
}
function isResolvable(host) { return dnsResolve(host) !== null; }
function isResolvableEx(host) { return dnsResolveEx(host) !== ''; }
function dnsDomainLevels(host) { return String(host).split('.').length - 1; }
function convert_addr(ipchars) {
  var n = __picachoIp4(ipchars);
  return n === null ? 0 : n;
}
function isInNet(host, pattern, mask) {
  var addr = __picachoIp4(host);
  if (addr === null) {
    var found = dnsResolve(host);
    if (found === null) return false;
    addr = __picachoIp4(found);
    if (addr === null) return false;
  }
  var p = __picachoIp4(pattern), m = __picachoIp4(mask);
  if (p === null || m === null) return false;
  return ((addr & m) >>> 0) === ((p & m) >>> 0);
}
function shExpMatch(str, shexp) {
  var re = '^' + String(shexp)
    .replace(/[.+^${}()|[\]\\]/g, '\\$&')
    .replace(/\*/g, '.*')
    .replace(/\?/g, '.') + '$';
  return new RegExp(re).test(String(str));
}
function weekdayRange() {
  var a = __picachoArgs(arguments);
  var now = __picachoNow(a.gmt).day;
  var from = __picachoDays.indexOf(String(a.args[0]).toUpperCase());
  if (from < 0) return false;
  if (a.args.length < 2) return now === from;
  var to = __picachoDays.indexOf(String(a.args[1]).toUpperCase());
  if (to < 0) return false;
  return __picachoWithin(now, from, to);
}
function dateRange() {
  var a = __picachoArgs(arguments);
  var now = __picachoNow(a.gmt);
  var kinds = [], values = [];
  for (var i = 0; i < a.args.length; i++) {
    var arg = a.args[i];
    var month = __picachoMonths.indexOf(String(arg).toUpperCase());
    if (month >= 0) { kinds.push('m'); values.push(month); continue; }
    var n = parseInt(arg, 10);
    if (isNaN(n)) return false;
    if (n > 31) { kinds.push('y'); values.push(n); } else { kinds.push('d'); values.push(n); }
  }
  var pattern = kinds.join('');
  var field = function (k) { return k === 'd' ? now.date : (k === 'm' ? now.month : now.year); };
  switch (pattern) {
    case 'd': case 'm': case 'y':
      return field(pattern) === values[0];
    case 'dd': case 'mm':
      return __picachoWithin(field(pattern[0]), values[0], values[1]);
    case 'yy':
      return now.year >= values[0] && now.year <= values[1];
    case 'dmdm':
      return __picachoWithin(now.month * 100 + now.date, values[1] * 100 + values[0], values[3] * 100 + values[2]);
    case 'mymy':
      var ym = now.year * 100 + now.month;
      return ym >= values[1] * 100 + values[0] && ym <= values[3] * 100 + values[2];
    case 'dmydmy':
      var ymd = now.year * 10000 + now.month * 100 + now.date;
      return ymd >= values[2] * 10000 + values[1] * 100 + values[0] &&
             ymd <= values[5] * 10000 + values[4] * 100 + values[3];
  }
  return false;
}
function timeRange() {
  var a = __picachoArgs(arguments);
  var now = __picachoNow(a.gmt).secs;
  var v = [];
  for (var i = 0; i < a.args.length; i++) {
    var n = parseInt(a.args[i], 10);
    if (isNaN(n)) return false;
    v.push(n);
  }
  switch (v.length) {
    case 1: return Math.floor(now / 3600) === v[0];
    case 2: return __picachoWithin(now, v[0] * 3600, v[1] * 3600);
    case 4: return __picachoWithin(now, v[0] * 3600 + v[1] * 60, v[2] * 3600 + v[3] * 60);
    case 6: return __picachoWithin(now, v[0] * 3600 + v[1] * 60 + v[2], v[3] * 3600 + v[4] * 60 + v[5]);
  }
  return false;
}
function getClientVersion() { return '1.0'; }
function alert(message) {}
"#;

impl Engine {
    fn new(source: &str) -> Result<Self, String> {
        let mut context = Context::builder()
            .host_hooks(std::rc::Rc::new(LocalTime))
            .build()
            .map_err(|e| e.to_string())?;
        let limits = context.runtime_limits_mut();
        limits.set_loop_iteration_limit(500_000);
        limits.set_recursion_limit(256);
        let natives: [(&str, usize, NativeFunction); 6] = [
            ("dnsResolve", 1, NativeFunction::from_fn_ptr(dns_resolve)),
            (
                "dnsResolveEx",
                1,
                NativeFunction::from_fn_ptr(dns_resolve_ex),
            ),
            ("myIpAddress", 0, NativeFunction::from_fn_ptr(my_ip_address)),
            (
                "myIpAddressEx",
                0,
                NativeFunction::from_fn_ptr(my_ip_address_ex),
            ),
            ("isInNetEx", 2, NativeFunction::from_fn_ptr(is_in_net_ex)),
            (
                "sortIpAddressList",
                1,
                NativeFunction::from_fn_ptr(sort_ip_address_list),
            ),
        ];
        for (name, length, function) in natives {
            context
                .register_global_builtin_callable(JsString::from(name), length, function)
                .map_err(|e| e.to_string())?;
        }
        let deadline = Instant::now() + LOAD_BUDGET;
        let prelude = Script::parse(Source::from_bytes(PRELUDE), None, &mut context)
            .map_err(|e| e.to_string())?;
        run(&prelude, &mut context, deadline).map_err(|e| e.to_string())?;
        let script = Script::parse(Source::from_bytes(source), None, &mut context)
            .map_err(|e| t!("sync-proxy-pac-unreadable", error = e.to_string()).to_string())?;
        run(&script, &mut context, deadline).map_err(|e| e.to_string())?;
        // FindProxyForURLEx (Microsoft's, for IPv6) when the file has only it.
        let global = context.global_object();
        let callable = |name: JsString, context: &mut Context| {
            global
                .get(name, context)
                .ok()
                .is_some_and(|v| v.as_callable().is_some())
        };
        let call = if callable(js_string!("FindProxyForURL"), &mut context) {
            "FindProxyForURL(__picachoUrl, __picachoHost)"
        } else if callable(js_string!("FindProxyForURLEx"), &mut context) {
            "FindProxyForURLEx(__picachoUrl, __picachoHost)"
        } else {
            return Err(t!("sync-proxy-pac-no-function").into());
        };
        let call = Script::parse(Source::from_bytes(call), None, &mut context)
            .map_err(|e| e.to_string())?;
        Ok(Self { call, context })
    }

    /// `FindProxyForURL(url, host)`'s answer, as text.
    fn find(&mut self, url: &str, host: &str) -> Result<String, RunError> {
        let global = self.context.global_object();
        for (name, value) in [("__picachoUrl", url), ("__picachoHost", host)] {
            global
                .set(
                    JsString::from(name),
                    JsString::from(value),
                    true,
                    &mut self.context,
                )
                .map_err(|e| RunError::Thrown(e.to_string()))?;
        }
        let value = run(&self.call, &mut self.context, Instant::now() + CALL_BUDGET)?;
        if value.is_null_or_undefined() {
            return Ok("DIRECT".into());
        }
        let text = value
            .to_string(&mut self.context)
            .map_err(|e| RunError::Thrown(e.to_string()))?
            .to_std_string_escaped();
        // An answer names a few proxies; more is nonsense.
        Ok(text.chars().take(4096).collect())
    }
}

/// Why a run of the file gave no answer.
#[derive(Debug)]
pub(crate) enum RunError {
    /// It ran past its deadline.
    Slow,
    /// Its process was stopped (it ran too long or grew too large) or
    /// ended. (Phones run PAC files in-process.)
    #[cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
    Stopped,
    /// It threw, or its answer couldn't be read.
    Thrown(String),
}
impl std::fmt::Display for RunError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Slow => f.write_str(t!("sync-proxy-pac-too-slow")),
            Self::Stopped => f.write_str(t!("sync-proxy-pac-stopped-running")),
            Self::Thrown(e) => f.write_str(e),
        }
    }
}

/// Runs `script` until it finishes or `deadline` passes, a budget of
/// instructions at a time (Boa yields between budgets).
fn run(script: &Script, context: &mut Context, deadline: Instant) -> Result<JsValue, RunError> {
    LOOKUPS_LEFT.with(|l| l.set(MAX_LOOKUPS_PER_RUN));
    use std::future::Future as _;
    use std::task::{Context as TaskContext, Poll, Waker};
    let mut future = std::pin::pin!(script.evaluate_async_with_budget(context, 4096));
    let mut task = TaskContext::from_waker(Waker::noop());
    loop {
        match future.as_mut().poll(&mut task) {
            Poll::Ready(result) => return result.map_err(|e| RunError::Thrown(e.to_string())),
            Poll::Pending if Instant::now() >= deadline => return Err(RunError::Slow),
            Poll::Pending => {}
        }
    }
}

/// How long a file's own process may take to start, beyond its budget.
const CHILD_WAIT: Duration = Duration::from_secs(3);

/// A PAC file in a process of its own (Picacho, started with
/// `child::FLAG`): what a file can do to that process (run forever inside
/// a builtin the engine can't interrupt, or allocate without end) stays
/// there. The worker stops the process when an answer is late, and the
/// process ends itself once it has allocated `MEMORY_LIMIT`.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub(crate) mod child {
    use super::{CALL_BUDGET, CHILD_WAIT, DNS_WAIT, Engine, LOAD_BUDGET, RunError};
    use serde::{Deserialize, Serialize};
    use std::io::{BufRead, BufReader, Read as _, Write};
    use std::process::{ChildStdin, Stdio};
    use std::sync::mpsc::{Receiver, RecvTimeoutError, sync_channel};
    use std::time::Duration;

    /// The argument that starts Picacho as a PAC file's process.
    pub(crate) const FLAG: &str = "--pac-worker";
    /// Its replies begin with this; other lines (a test harness's) are
    /// ignored.
    const PREFIX: &str = "PICACHO-PAC ";
    /// The most the process may allocate: a PAC file is a few kilobytes.
    const MEMORY_LIMIT: usize = 256 * 1024 * 1024;
    /// The longest request line: the file (at most 1 MB), as JSON.
    const MAX_REQUEST: u64 = 8 * 1024 * 1024;
    /// The longest reply line: answers are cut to 4096 characters.
    const MAX_REPLY: u64 = 64 * 1024;
    /// Tests: the test binary is the process, running only the test
    /// `pac_child_process` with this set.
    #[cfg(test)]
    pub(super) const TEST_CHILD: &str = "PICACHO_PAC_CHILD";

    #[derive(Serialize, Deserialize)]
    enum Ask {
        Load(String),
        Find { url: String, host: String },
    }
    #[derive(Debug, Serialize, Deserialize)]
    enum Answer {
        Ok(String),
        Slow,
        Thrown(String),
    }

    /// The process's side: limits its memory, then answers the worker on
    /// standard input and output until it closes them.
    pub(crate) fn main() {
        super::limit_memory(MEMORY_LIMIT);
        // Room for the engine's recursion limit (Windows' main thread has
        // 1 MB).
        let serving = crate::sys::thread::Builder::new()
            .name("picacho-pac".into())
            .stack_size(8 * 1024 * 1024)
            .spawn(|| serve(std::io::stdin().lock(), std::io::stdout().lock()));
        if let Ok(serving) = serving {
            let _ = serving.join();
        }
    }

    /// Answers requests from `input` on `output`, a line each.
    fn serve(mut input: impl BufRead, mut output: impl Write) {
        let mut engine: Option<Engine> = None;
        loop {
            let mut line = Vec::new();
            match input
                .by_ref()
                .take(MAX_REQUEST)
                .read_until(b'\n', &mut line)
            {
                Ok(0) | Err(_) => return,
                Ok(_) if !line.ends_with(b"\n") => return,
                Ok(_) => {}
            }
            let answer = match serde_json::from_slice::<Ask>(&line) {
                Err(e) => Answer::Thrown(e.to_string()),
                Ok(Ask::Load(source)) => {
                    engine = None;
                    match Engine::new(&source) {
                        Ok(e) => {
                            engine = Some(e);
                            Answer::Ok(String::new())
                        }
                        Err(e) => Answer::Thrown(e),
                    }
                }
                Ok(Ask::Find { url, host }) => match engine.as_mut().map(|e| e.find(&url, &host)) {
                    None => Answer::Thrown(t!("sync-proxy-pac-stopped-running").into()),
                    Some(Ok(text)) => Answer::Ok(text),
                    Some(Err(RunError::Thrown(e))) => Answer::Thrown(e),
                    Some(Err(_)) => {
                        engine = None;
                        Answer::Slow
                    }
                },
            };
            let Ok(json) = serde_json::to_string(&answer) else {
                return;
            };
            if writeln!(output, "{PREFIX}{json}")
                .and_then(|()| output.flush())
                .is_err()
            {
                return;
            }
        }
    }

    /// The command that starts the process.
    fn command() -> std::io::Result<std::process::Command> {
        let mut command = std::process::Command::new(std::env::current_exe()?);
        #[cfg(not(test))]
        command.arg(FLAG);
        #[cfg(test)]
        command
            .args([
                "--exact",
                "sync::proxy::pac::tests::pac_child_process",
                "--nocapture",
                "--test-threads=1",
            ])
            .env(TEST_CHILD, "1");
        // No console window (debug builds are console programs).
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt as _;
            command.creation_flags(0x0800_0000);
        }
        command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        Ok(command)
    }

    /// The worker's handle on a file's process, which ends with it.
    pub(crate) struct Child {
        process: std::process::Child,
        input: ChildStdin,
        replies: Receiver<String>,
    }

    impl Child {
        /// Starts a process and loads `source` in it.
        pub(crate) fn start(source: &str) -> Result<Self, String> {
            let no_process =
                |e: &dyn std::fmt::Display| t!("sync-proxy-pac-no-process", error = e.to_string());
            let mut process = command()
                .and_then(|mut c| c.spawn())
                .map_err(|e| no_process(&e))?;
            let (Some(input), Some(output)) = (process.stdin.take(), process.stdout.take()) else {
                let _ = process.kill();
                let _ = process.wait();
                return Err(no_process(&"no pipes"));
            };
            let (tx, replies) = sync_channel(4);
            let reading = crate::sys::thread::Builder::new()
                .name("picacho-pac-read".into())
                .spawn(move || {
                    let mut reader = BufReader::new(output);
                    loop {
                        let mut line = Vec::new();
                        match reader.by_ref().take(MAX_REPLY).read_until(b'\n', &mut line) {
                            Ok(0) | Err(_) => return,
                            Ok(_) if !line.ends_with(b"\n") => return,
                            Ok(_) => {}
                        }
                        // Anywhere in the line: a test harness writes its
                        // test's name before the first reply.
                        let text = String::from_utf8_lossy(&line);
                        if let Some(at) = text.find(PREFIX)
                            && tx
                                .send(text[at + PREFIX.len()..].trim_end().to_owned())
                                .is_err()
                        {
                            return;
                        }
                    }
                });
            let mut child = Self {
                process,
                input,
                replies,
            };
            if let Err(e) = reading {
                return Err(no_process(&e));
            }
            match child.ask(&Ask::Load(source.to_owned()), LOAD_BUDGET + CHILD_WAIT) {
                Ok(Answer::Ok(_)) => Ok(child),
                Ok(Answer::Thrown(e)) => Err(e),
                Ok(Answer::Slow) => Err(RunError::Slow.to_string()),
                Err(e) => Err(e.to_string()),
            }
        }

        /// `FindProxyForURL(url, host)`'s answer.
        pub(crate) fn find(&mut self, url: &str, host: &str) -> Result<String, RunError> {
            let ask = Ask::Find {
                url: url.to_owned(),
                host: host.to_owned(),
            };
            // The engine's deadline is checked between DNS lookups, each
            // up to `DNS_WAIT`.
            match self.ask(&ask, CALL_BUDGET + DNS_WAIT + Duration::from_secs(1))? {
                Answer::Ok(text) => Ok(text),
                Answer::Slow => Err(RunError::Slow),
                Answer::Thrown(e) => Err(RunError::Thrown(e)),
            }
        }

        /// Sends `ask` and waits up to `wait` for the reply; past that the
        /// process is stopped.
        fn ask(&mut self, ask: &Ask, wait: Duration) -> Result<Answer, RunError> {
            let mut line =
                serde_json::to_string(ask).map_err(|e| RunError::Thrown(e.to_string()))?;
            line.push('\n');
            if self
                .input
                .write_all(line.as_bytes())
                .and_then(|()| self.input.flush())
                .is_err()
            {
                self.stop();
                return Err(RunError::Stopped);
            }
            match self.replies.recv_timeout(wait) {
                Ok(reply) => serde_json::from_str(&reply).map_err(|_| {
                    self.stop();
                    RunError::Stopped
                }),
                Err(RecvTimeoutError::Timeout) => {
                    self.stop();
                    Err(RunError::Slow)
                }
                // It ended: allocated past its limit, or crashed.
                Err(RecvTimeoutError::Disconnected) => {
                    self.stop();
                    Err(RunError::Stopped)
                }
            }
        }

        fn stop(&mut self) {
            let _ = self.process.kill();
            let _ = self.process.wait();
        }
    }

    impl Drop for Child {
        fn drop(&mut self) {
            self.stop();
        }
    }

    #[cfg(test)]
    pub(super) fn serve_for_test(input: &[u8]) -> String {
        let mut out = Vec::new();
        serve(input, &mut out);
        String::from_utf8(out).unwrap()
    }
}

/// The process's allocator: mimalloc, counting what is allocated once
/// a limit is set (only in a PAC file's own process, `child::main`), and
/// ending the process past it: with an exit, not an allocation failure's
/// abort, which would leave a crash report (a core dump) each time.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub(crate) struct LimitedAllocator;

/// The limit, in bytes; 0: none.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
static MEMORY_LIMIT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
/// Allocated since the limit was set (less what was freed of what came
/// before, so it may go below zero).
#[cfg(not(any(target_os = "android", target_os = "ios")))]
static ALLOCATED: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);

/// How the process ends past its limit.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
const EXIT_OVER_MEMORY: i32 = 77;

/// Holds this process to `bytes` of allocations from now on: past them it
/// ends (`LimitedAllocator`). For processes started to read something
/// untrusted: a PAC file's, and the attachment preview's PDF renderer
/// (`manage::preview::pdf`).
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub(crate) fn limit_memory(bytes: usize) {
    MEMORY_LIMIT.store(bytes, Ordering::Relaxed);
}

/// Bytes allocated since `limit_memory` (less what was freed), as asked
/// for: a test sets a limit it won't reach to count what something costs.
#[cfg(all(test, not(any(target_os = "android", target_os = "ios"))))]
pub(crate) fn allocated_since_limit() -> isize {
    ALLOCATED.load(Ordering::Relaxed)
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
impl LimitedAllocator {
    /// Counts `n` more bytes; past the limit, ends the process. (Always
    /// true: false would be an allocation failure.)
    #[inline]
    fn take(n: usize) -> bool {
        let limit = MEMORY_LIMIT.load(Ordering::Relaxed);
        if limit == 0 {
            return true;
        }
        // A layout's size is at most isize::MAX; the sum saturates rather
        // than overflowing (a panic, in an allocator).
        let n = isize::try_from(n).unwrap_or(isize::MAX);
        let now = ALLOCATED.fetch_add(n, Ordering::Relaxed).saturating_add(n);
        if now > isize::try_from(limit).unwrap_or(isize::MAX) {
            MEMORY_LIMIT.store(0, Ordering::Relaxed);
            // Straight out, with no exit handlers or flushing: those take
            // locks (stdio's, the allocator's own) a thread may hold right
            // now, here inside an allocation, and would wait for ever.
            Self::exit_now();
        }
        true
    }
    #[cfg(unix)]
    fn exit_now() -> ! {
        // Safety: ends the process; touches nothing of it.
        unsafe { libc::_exit(EXIT_OVER_MEMORY) }
    }
    #[cfg(windows)]
    fn exit_now() -> ! {
        // The C runtime's, always linked.
        unsafe extern "C" {
            fn _exit(status: i32) -> !;
        }
        // Safety: as above.
        unsafe { _exit(EXIT_OVER_MEMORY) }
    }
    #[inline]
    fn give(n: usize) {
        if MEMORY_LIMIT.load(Ordering::Relaxed) != 0 {
            ALLOCATED.fetch_sub(isize::try_from(n).unwrap_or(isize::MAX), Ordering::Relaxed);
        }
    }
}

// Safety: every call goes to mimalloc with the same layout; refusing
// (null) is allowed of any allocator.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
unsafe impl std::alloc::GlobalAlloc for LimitedAllocator {
    unsafe fn alloc(&self, layout: std::alloc::Layout) -> *mut u8 {
        if !Self::take(layout.size()) {
            return std::ptr::null_mut();
        }
        let p = unsafe { mimalloc::MiMalloc.alloc(layout) };
        if p.is_null() {
            Self::give(layout.size());
        }
        p
    }
    unsafe fn alloc_zeroed(&self, layout: std::alloc::Layout) -> *mut u8 {
        if !Self::take(layout.size()) {
            return std::ptr::null_mut();
        }
        let p = unsafe { mimalloc::MiMalloc.alloc_zeroed(layout) };
        if p.is_null() {
            Self::give(layout.size());
        }
        p
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: std::alloc::Layout) {
        unsafe { mimalloc::MiMalloc.dealloc(ptr, layout) };
        Self::give(layout.size());
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: std::alloc::Layout, new_size: usize) -> *mut u8 {
        let old = layout.size();
        if new_size > old && !Self::take(new_size - old) {
            return std::ptr::null_mut();
        }
        let p = unsafe { mimalloc::MiMalloc.realloc(ptr, layout, new_size) };
        if p.is_null() {
            if new_size > old {
                Self::give(new_size - old);
            }
        } else if new_size < old {
            Self::give(old - new_size);
        }
        p
    }
}

/// The local time zone, by chrono: Boa's own asks the `time` crate, which
/// refuses in a process with several threads on Unix (and then says UTC).
struct LocalTime;
impl boa_engine::context::HostHooks for LocalTime {
    fn local_timezone_offset_seconds(&self, unix_time_seconds: i64) -> i32 {
        use chrono::{Offset as _, TimeZone as _};
        chrono::DateTime::from_timestamp(unix_time_seconds, 0)
            .map(|utc| {
                chrono::Local
                    .offset_from_utc_datetime(&utc.naive_utc())
                    .fix()
                    .local_minus_utc()
            })
            .unwrap_or(0)
    }
}

thread_local! {
    /// The worker's lookups, briefly: a PAC file often asks the same name
    /// several times per answer.
    static LOOKUPS: std::cell::RefCell<HashMap<String, (Vec<std::net::IpAddr>, Instant)>> =
        std::cell::RefCell::new(HashMap::new());
    /// Lookups left in this run of the file (`MAX_LOOKUPS_PER_RUN`).
    static LOOKUPS_LEFT: std::cell::Cell<usize> = const { std::cell::Cell::new(MAX_LOOKUPS_PER_RUN) };
}

/// `host`'s addresses through the system's resolver, waiting at most
/// `DNS_WAIT` (the lookup goes on in its own thread past that).
fn lookup(host: &str) -> Vec<std::net::IpAddr> {
    let host = host.trim().trim_matches(['[', ']']).to_ascii_lowercase();
    if host.is_empty() || host.len() > 253 {
        return Vec::new();
    }
    if let Ok(ip) = host.parse() {
        return vec![ip];
    }
    if let Some(found) = LOOKUPS.with(|cache| {
        cache
            .borrow()
            .get(&host)
            .filter(|(_, at)| at.elapsed() < Duration::from_secs(60))
            .map(|(found, _)| found.clone())
    }) {
        return found;
    }
    // Past this run's lookups, or with too many still running: not found.
    let left = LOOKUPS_LEFT.with(std::cell::Cell::get);
    if left == 0 || LOOKUPS_IN_FLIGHT.load(Ordering::Acquire) >= MAX_LOOKUPS_IN_FLIGHT {
        return Vec::new();
    }
    LOOKUPS_LEFT.with(|l| l.set(left - 1));
    let (tx, rx) = sync_channel(1);
    let name = host.clone();
    LOOKUPS_IN_FLIGHT.fetch_add(1, Ordering::AcqRel);
    let spawned = crate::sys::thread::Builder::new()
        .name("picacho-pac-dns".into())
        .spawn(move || {
            use std::net::ToSocketAddrs as _;
            let found: Vec<std::net::IpAddr> = (name.as_str(), 0)
                .to_socket_addrs()
                .map(|addrs| addrs.map(|a| a.ip()).collect())
                .unwrap_or_default();
            LOOKUPS_IN_FLIGHT.fetch_sub(1, Ordering::AcqRel);
            let _ = tx.send(found);
        });
    let found = match spawned {
        Ok(_) => rx.recv_timeout(DNS_WAIT).unwrap_or_default(),
        Err(_) => {
            LOOKUPS_IN_FLIGHT.fetch_sub(1, Ordering::AcqRel);
            Vec::new()
        }
    };
    LOOKUPS.with(|cache| {
        let mut cache = cache.borrow_mut();
        if cache.len() >= 256 {
            cache.clear();
        }
        cache.insert(host, (found.clone(), Instant::now()));
    });
    found
}

fn first_arg(args: &[JsValue], context: &mut Context) -> JsResult<String> {
    Ok(args
        .first()
        .map(|v| v.to_string(context))
        .transpose()?
        .map(|s| s.to_std_string_escaped())
        .unwrap_or_default())
}

fn text(value: &str) -> JsValue {
    JsString::from(value).into()
}

/// `dnsResolve(host)`: its first IPv4 address, or null.
fn dns_resolve(_: &JsValue, args: &[JsValue], context: &mut Context) -> JsResult<JsValue> {
    let host = first_arg(args, context)?;
    Ok(lookup(&host)
        .into_iter()
        .find(std::net::IpAddr::is_ipv4)
        .map_or(JsValue::null(), |ip| text(&ip.to_string())))
}

/// `dnsResolveEx(host)`: every address, separated by `;`, or "".
fn dns_resolve_ex(_: &JsValue, args: &[JsValue], context: &mut Context) -> JsResult<JsValue> {
    let host = first_arg(args, context)?;
    let all: Vec<String> = lookup(&host).iter().map(ToString::to_string).collect();
    Ok(text(&all.join(";")))
}

/// This computer's address on the network the default route leaves by:
/// a UDP socket "connected" to a documentation address sends nothing but
/// shows which local address the system would use.
fn local_address(v6: bool) -> Option<std::net::IpAddr> {
    let (bind, peer) = if v6 {
        ("[::]:0", "[2001:db8::1]:9")
    } else {
        ("0.0.0.0:0", "192.0.2.1:9")
    };
    let socket = std::net::UdpSocket::bind(bind).ok()?;
    socket.connect(peer).ok()?;
    let ip = socket.local_addr().ok()?.ip();
    (!ip.is_unspecified()).then_some(ip)
}

fn my_ip_address(_: &JsValue, _: &[JsValue], _: &mut Context) -> JsResult<JsValue> {
    let ip = local_address(false).map_or_else(|| "127.0.0.1".to_owned(), |ip| ip.to_string());
    Ok(text(&ip))
}

fn my_ip_address_ex(_: &JsValue, _: &[JsValue], _: &mut Context) -> JsResult<JsValue> {
    let all: Vec<String> = [local_address(false), local_address(true)]
        .into_iter()
        .flatten()
        .map(|ip| ip.to_string())
        .collect();
    Ok(text(&all.join(";")))
}

/// `isInNetEx(ip, "prefix/bits")`, for IPv4 and IPv6.
fn is_in_net_ex(_: &JsValue, args: &[JsValue], context: &mut Context) -> JsResult<JsValue> {
    let ip = first_arg(args, context)?;
    let prefix = args
        .get(1)
        .map(|v| v.to_string(context))
        .transpose()?
        .map(|s| s.to_std_string_escaped())
        .unwrap_or_default();
    Ok(JsValue::from(in_prefix(&ip, &prefix)))
}

/// Whether address `ip` is within `prefix` (`192.168.0.0/16`, `fd00::/8`).
fn in_prefix(ip: &str, prefix: &str) -> bool {
    let Some((net, bits)) = prefix.trim().split_once('/') else {
        return false;
    };
    let (Ok(ip), Ok(net), Ok(bits)) = (
        ip.trim().parse::<std::net::IpAddr>(),
        net.parse::<std::net::IpAddr>(),
        bits.parse::<u32>(),
    ) else {
        return false;
    };
    let (ip, net, width) = match (ip, net) {
        (std::net::IpAddr::V4(a), std::net::IpAddr::V4(b)) => {
            (u128::from(u32::from(a)), u128::from(u32::from(b)), 32)
        }
        (std::net::IpAddr::V6(a), std::net::IpAddr::V6(b)) => (u128::from(a), u128::from(b), 128),
        _ => return false,
    };
    if bits > width {
        return false;
    }
    let shift = width - bits;
    let mask = if shift >= 128 { 0 } else { u128::MAX << shift };
    let width_mask = if width == 128 {
        u128::MAX
    } else {
        (1u128 << width) - 1
    };
    (ip & mask & width_mask) == (net & mask & width_mask)
}

/// `sortIpAddressList("a;b;c")`: IPv6 addresses first, then IPv4, each in
/// order; "" when any isn't an address.
fn sort_ip_address_list(_: &JsValue, args: &[JsValue], context: &mut Context) -> JsResult<JsValue> {
    let list = first_arg(args, context)?;
    let parsed: Option<Vec<std::net::IpAddr>> = list
        .split(';')
        .take(64)
        .map(|a| a.trim().parse().ok())
        .collect();
    let Some(mut ips) = parsed else {
        return Ok(text(""));
    };
    ips.sort_by_key(|ip| (ip.is_ipv4(), *ip));
    let all: Vec<String> = ips.iter().map(ToString::to_string).collect();
    Ok(text(&all.join(";")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers_are_read_in_order_and_bad_entries_skipped() {
        assert_eq!(
            parse_answer(
                "PROXY proxy.corp:3128; socks5 [2001:db8::5]:1080 ;SOCKS s4:9; HTTPS tls.corp:443; DIRECT"
            ),
            vec![
                PacHop::Http("proxy.corp".into(), 3128),
                PacHop::Socks5("2001:db8::5".into(), 1080),
                PacHop::Socks4("s4".into(), 9),
                PacHop::Https("tls.corp".into(), 443),
                PacHop::Direct,
            ]
        );
        assert_eq!(parse_answer(""), vec![PacHop::Direct]);
        assert_eq!(
            // Whitespace of any kind separates words; the rest is skipped.
            parse_answer("PROXY ; BOGUS x:1; PROXY a\r\nb:1"),
            vec![PacHop::Http("a".into(), 80)]
        );
        assert_eq!(parse_answer("PROXY p"), vec![PacHop::Http("p".into(), 80)]);
        assert_eq!(
            parse_answer("PROXY p:0; PROXY p:99999"),
            vec![PacHop::Direct]
        );
        let many = "PROXY a:1;".repeat(50);
        assert_eq!(parse_answer(&many).len(), 1);
    }

    #[test]
    fn prefixes_match_both_families() {
        assert!(in_prefix("10.1.2.3", "10.0.0.0/8"));
        assert!(!in_prefix("11.1.2.3", "10.0.0.0/8"));
        assert!(in_prefix("fd00::1", "fd00::/8"));
        assert!(in_prefix("192.0.2.7", "0.0.0.0/0"));
        assert!(in_prefix("192.0.2.7", "192.0.2.7/32"));
        assert!(!in_prefix("192.0.2.7", "192.0.2.7/33"));
        assert!(!in_prefix("::1", "10.0.0.0/8"));
        assert!(!in_prefix("x", "10.0.0.0/8"));
    }

    /// The helpers behave as PAC files expect, and an answer comes back.
    #[test]
    fn a_pac_file_runs_with_its_helpers() {
        let script = r#"
            function FindProxyForURL(url, host) {
                if (isPlainHostName(host) || dnsDomainIs(host, ".corp.example")) return "DIRECT";
                if (shExpMatch(url, "imap://*")) return "SOCKS5 socks.corp.example:1080";
                if (isInNet(host, "10.0.0.0", "255.0.0.0")) return "DIRECT";
                if (localHostOrDomainIs("www", "www.example.com") && dnsDomainLevels("a.b.c") === 2
                    && convert_addr("1.2.3.4") === 16909060 && isInNetEx("10.1.1.1", "10.0.0.0/8")
                    && sortIpAddressList("10.0.0.1;::1") === "::1;10.0.0.1"
                    && typeof weekdayRange("MON", "SUN") === "boolean"
                    && typeof dateRange("JAN", "DEC") === "boolean" && timeRange(0, 0, 0, 23, 59, 59))
                    return "PROXY proxy.corp.example:3128; DIRECT";
                return "DIRECT";
            }"#;
        let mut engine = Engine::new(script).unwrap();
        assert_eq!(
            engine.find("https://intranet/", "intranet").unwrap(),
            "DIRECT"
        );
        assert_eq!(
            engine
                .find("https://wiki.corp.example/", "wiki.corp.example")
                .unwrap(),
            "DIRECT"
        );
        assert_eq!(
            engine
                .find("imap://mail.example.com:993/", "mail.example.com")
                .unwrap(),
            "SOCKS5 socks.corp.example:1080"
        );
        assert_eq!(
            engine.find("https://10.2.3.4:443/", "10.2.3.4").unwrap(),
            "DIRECT"
        );
        assert_eq!(
            engine
                .find("https://example.com:443/", "example.com")
                .unwrap(),
            "PROXY proxy.corp.example:3128; DIRECT"
        );
    }

    /// Files that never finish, or have no function, fail rather than hang.
    #[test]
    fn runaway_and_broken_files_fail() {
        let started = Instant::now();
        assert!(Engine::new("while (true) {}").is_err());
        let mut nested = Engine::new(
            "function FindProxyForURL(u, h) { for (var i = 0; i < 1e9; i++) { for (var j = 0; j < 1e9; j++) {} } }",
        )
        .unwrap();
        assert!(nested.find("https://a/", "a").is_err());
        let mut deep = Engine::new(
            "function f(n) { return f(n + 1); } function FindProxyForURL(u, h) { return f(0); }",
        )
        .unwrap();
        assert!(deep.find("https://a/", "a").is_err());
        // Lookups are capped per run: a file can't stall on a hundred.
        let mut lookups = Engine::new(
            "function FindProxyForURL(u, h) { var n = 0; for (var i = 0; i < 100; i++) { if (dnsResolve('n' + i + '.invalid') === null) n++; } return n === 100 ? 'DIRECT' : 'PROXY x:1'; }",
        )
        .unwrap();
        assert_eq!(lookups.find("https://a/", "a").unwrap(), "DIRECT");
        assert!(started.elapsed() < Duration::from_secs(40));
        assert!(Engine::new("var x = 1;").is_err());
        assert!(Engine::new("function FindProxyForURL(").is_err());
        // Microsoft's IPv6 variant alone is used too.
        let mut ex =
            Engine::new("function FindProxyForURLEx(u, h) { return 'PROXY ex:1'; }").unwrap();
        assert_eq!(ex.find("https://a/", "a").unwrap(), "PROXY ex:1");
    }

    /// The worker answers through the cache, from a file on disk, and an
    /// unreachable file means going direct.
    #[test]
    fn the_worker_answers_and_falls_back_to_direct() {
        let dir = crate::sys::temp_dir().join(format!("picacho-pac-{}", uuid::Uuid::new_v4()));
        crate::sys::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("proxy.pac");
        crate::sys::fs::write(&path, "\u{feff}function FindProxyForURL(u, h) { return h === 'a.example' ? 'PROXY p.example:8080' : 'DIRECT'; }").unwrap();
        let url = url::Url::from_file_path(&path).unwrap().to_string();
        let pac = Pac::start(url);
        assert_eq!(pac.check(), Ok(()));
        assert_eq!(
            pac.find("https", "a.example", 443),
            vec![PacHop::Http("p.example".into(), 8080)]
        );
        assert_eq!(pac.find("https", "b.example", 443), vec![PacHop::Direct]);
        // Cached: the file's removal doesn't change the answer.
        crate::sys::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(
            pac.find("https", "a.example", 443),
            vec![PacHop::Http("p.example".into(), 8080)]
        );
        let missing = Pac::start("file:///nonexistent/picacho/proxy.pac".into());
        assert_eq!(
            missing.find("imap", "mail.example", 993),
            vec![PacHop::Direct]
        );
        assert!(missing.last_error().is_some());
        let bad = Pac::start("ftp://example.com/proxy.pac".into());
        assert!(bad.check().is_err());
    }

    /// The PAC file's own process, when the tests start it (`child`'s
    /// `command`): the test binary running only this test.
    #[test]
    fn pac_child_process() {
        if std::env::var_os(child::TEST_CHILD).is_some() {
            child::main();
        }
    }

    /// A PAC file written to a fresh folder, as a `file:` address.
    fn pac_file(script: &str) -> (std::path::PathBuf, String) {
        let dir = crate::sys::temp_dir().join(format!("picacho-pac-{}", uuid::Uuid::new_v4()));
        crate::sys::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("proxy.pac");
        crate::sys::fs::write(&path, script).unwrap();
        let url = url::Url::from_file_path(&path).unwrap().to_string();
        (dir, url)
    }

    /// The process's side of the protocol: a reply line per request, the
    /// file's failures as answers rather than an end.
    #[test]
    fn the_process_answers_a_line_per_request() {
        let replies = child::serve_for_test(
            concat!(
                "{\"Find\":{\"url\":\"https://a/\",\"host\":\"a\"}}\n",
                "{\"Load\":\"function FindProxyForURL(u, h) { return 'PROXY ' + h + ':1'; }\"}\n",
                "{\"Find\":{\"url\":\"https://a/\",\"host\":\"a\"}}\n",
                "not json\n",
                "{\"Load\":\"function (\"}\n",
            )
            .as_bytes(),
        );
        let lines: Vec<&str> = replies.lines().collect();
        assert_eq!(lines.len(), 5, "{replies}");
        assert!(lines.iter().all(|l| l.starts_with("PICACHO-PAC ")));
        assert!(lines[0].contains("Thrown"));
        assert_eq!(lines[1], "PICACHO-PAC {\"Ok\":\"\"}");
        assert_eq!(lines[2], "PICACHO-PAC {\"Ok\":\"PROXY a:1\"}");
        assert!(lines[3].contains("Thrown") && lines[4].contains("Thrown"));
    }

    /// A file a builtin keeps busy past the engine's deadline, or that
    /// allocates without end, is stopped in its own process; the next file
    /// runs in a new one, and every connection meanwhile goes direct.
    #[test]
    fn runaway_files_are_stopped_in_their_own_process() {
        let started = Instant::now();
        // Each callback's loop is under the engine's limit; together they
        // would run for hours, inside forEach, where its deadline isn't checked.
        let (busy_dir, busy) = pac_file(
            "function FindProxyForURL(u, h) { if (h === 'spin') { new Array(100000).fill(0).forEach(function () { for (var i = 0; i < 400000; i++) {} }); } return 'PROXY p:1'; }",
        );
        let mut child = child::Child::start(&fetch(&busy).unwrap()).unwrap();
        assert_eq!(child.find("https://ok/", "ok").unwrap(), "PROXY p:1");
        assert!(matches!(
            child.find("https://spin/", "spin"),
            Err(RunError::Slow)
        ));
        // Stopped: it doesn't answer again.
        assert!(child.find("https://ok/", "ok").is_err());
        // Strings of 64 MB until past the process's limit.
        let mut hungry = child::Child::start(
            "function FindProxyForURL(u, h) { var all = []; for (var i = 0; i < 64; i++) { all.push('x'.repeat(64 * 1024 * 1024) + i); } return 'PROXY ' + all.length + ':1'; }",
        )
        .unwrap();
        assert!(matches!(
            hungry.find("https://a/", "a"),
            Err(RunError::Stopped)
        ));
        assert!(started.elapsed() < Duration::from_secs(60));
        // Through the worker: direct meanwhile, then the file is given up
        // on for a while; other hosts are answered until then.
        let pac = Pac::start(busy);
        assert_eq!(
            pac.find("https", "ok", 443),
            vec![PacHop::Http("p".into(), 1)]
        );
        assert_eq!(pac.find("https", "spin", 443), vec![PacHop::Direct]);
        assert_eq!(
            pac.find("https", "ok2", 443),
            vec![PacHop::Http("p".into(), 1)]
        );
        crate::sys::fs::remove_dir_all(&busy_dir).unwrap();
    }

    /// An answer past its time is used at once while the file is asked
    /// again, and replaced once it answers; a failed refresh keeps it.
    #[test]
    fn stale_answers_are_used_while_refreshed() {
        let (dir, url) = pac_file("function FindProxyForURL(u, h) { return 'PROXY old:1'; }");
        let pac = Pac::start(url);
        assert_eq!(
            pac.find("https", "a", 443),
            vec![PacHop::Http("old".into(), 1)]
        );
        let age = |pac: &Pac| {
            let mut answers = pac.shared.answers.lock().unwrap();
            let (_, at) = answers.get_mut("https://a:443").unwrap();
            *at = Instant::now() - ANSWER_TTL - Duration::from_secs(1);
        };
        // The file changes, and is fetched again with `check`.
        crate::sys::fs::write(
            dir.join("proxy.pac"),
            "function FindProxyForURL(u, h) { return 'PROXY new:1'; }",
        )
        .unwrap();
        assert_eq!(pac.check(), Ok(()));
        age(&pac);
        assert_eq!(
            pac.find("https", "a", 443),
            vec![PacHop::Http("old".into(), 1)]
        );
        let deadline = Instant::now() + Duration::from_secs(20);
        while pac.find("https", "a", 443) != vec![PacHop::Http("new".into(), 1)] {
            assert!(Instant::now() < deadline, "never refreshed");
            crate::sys::thread::sleep(Duration::from_millis(50));
        }
        // Now the file breaks: the answer in use stays.
        crate::sys::fs::write(
            dir.join("proxy.pac"),
            "function FindProxyForURL(u, h) { throw 'no'; }",
        )
        .unwrap();
        assert_eq!(pac.check(), Ok(()));
        age(&pac);
        assert_eq!(
            pac.find("https", "a", 443),
            vec![PacHop::Http("new".into(), 1)]
        );
        crate::sys::thread::sleep(Duration::from_millis(500));
        assert_eq!(
            pac.find("https", "a", 443),
            vec![PacHop::Http("new".into(), 1)]
        );
        crate::sys::fs::remove_dir_all(&dir).unwrap();
    }
}
