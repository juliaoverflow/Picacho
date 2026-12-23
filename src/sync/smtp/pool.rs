//! Outgoing connections kept open a short while after a send, so the next
//! message to the same server, signed in the same way (an outbox sending
//! several, a read receipt after a reply), skips the connection, the TLS
//! handshake and the sign-in. RFC 5321 §4.1.1.5 lets a session go on to
//! another transaction once one is done.
//!
//! Bounded: at most `MAX_IDLE` sessions kept (`MAX_IDLE_PER_SERVER` for any
//! one server and sign-in), each closed with QUIT after `IDLE_TIMEOUT`
//! unused or `MAX_AGE` open, and never kept once it has carried its
//! server's MAILMAX (RFC 9422) or `MAX_TRANSACTIONS` transactions. A kept
//! session must answer RSET within `PROBE_WAIT` before it is used again,
//! and is let go unused once the trust or network settings or the client
//! certificate change, since it was verified, routed and signed in under
//! the old ones.
use super::{Endpoint, Patience, ServerLimits, Session, open};
use crate::sync::wire::Wire;
use anyhow::Result;
use std::sync::{Condvar, Mutex, MutexGuard, OnceLock};
use std::time::Duration;
use web_time::Instant;

pub(super) type Tls = native_tls::TlsStream<Wire>;

/// The most sessions kept open at once, over every server.
pub(super) const MAX_IDLE: usize = 4;
/// The most kept for one server and sign-in (sends running side by side
/// each leave one).
pub(super) const MAX_IDLE_PER_SERVER: usize = 2;
/// How long a session is kept unused. Servers close idle clients after
/// minutes (RFC 5321 §4.5.3.2.7 suggests five), and a NAT or a phone's
/// network may forget the connection sooner.
pub(super) const IDLE_TIMEOUT: Duration = Duration::from_secs(45);
/// How long after it opened a session is let go, however busy.
pub(super) const MAX_AGE: Duration = Duration::from_secs(10 * 60);
/// The most transactions one session carries where the server names no
/// MAILMAX.
pub(super) const MAX_TRANSACTIONS: usize = 100;
/// How long a kept session has to answer RSET before a new one is opened:
/// one the network dropped silently would otherwise hold the send for the
/// wire's whole idle limit.
const PROBE_WAIT: Duration = Duration::from_secs(5);
/// How long a session being closed has for its QUIT's reply.
const QUIT_WAIT: Duration = Duration::from_secs(2);

/// What a session can be used again for: the same server, signed in the
/// same way with the same secret, under the same trust and network
/// settings, presenting the same client certificate.
#[derive(Clone, PartialEq, Eq)]
struct Key {
    host: String,
    port: u16,
    implicit_tls: bool,
    user: String,
    oauth: bool,
    kerberos: bool,
    client_certificate: Option<String>,
    route: String,
    act_as: String,
    /// SHA-256 of the secret, salted per process: never the secret itself.
    secret: [u8; 32],
    trust: u64,
    network: u64,
    /// Client certificates' turn (`client_tls::turn`): one replaced since
    /// isn't the one this session presented.
    certificates: u64,
}
impl Key {
    /// `None` for an endpoint whose connection takes the thread's network
    /// way (`Endpoint::route` unset), which a later thread may not share.
    fn of(endpoint: &Endpoint, secret: &str) -> Option<Self> {
        let route = endpoint.route.clone()?;
        static SALT: OnceLock<[u8; 32]> = OnceLock::new();
        let mut hash = openssl::sha::Sha256::new();
        hash.update(SALT.get_or_init(rand::random));
        hash.update(secret.as_bytes());
        Some(Self {
            host: endpoint.host.to_ascii_lowercase(),
            port: endpoint.port,
            implicit_tls: endpoint.implicit_tls,
            user: endpoint.user.clone(),
            oauth: endpoint.oauth,
            kerberos: endpoint.kerberos,
            client_certificate: endpoint.client_certificate.clone(),
            route,
            act_as: endpoint.act_as.clone(),
            secret: hash.finish(),
            trust: settings_turns().0,
            network: settings_turns().1,
            // Only where one is presented: other accounts' changes don't
            // matter to it.
            certificates: if endpoint.client_certificate.is_some() {
                crate::sync::client_tls::turn()
            } else {
                0
            },
        })
    }
    /// Made under the trust and network settings in effect now.
    fn current(&self) -> bool {
        (self.trust, self.network) == settings_turns()
            && (self.client_certificate.is_none()
                || self.certificates == crate::sync::client_tls::turn())
    }
}

/// A signed-in session to an outgoing server, for one send.
pub(super) struct Lease {
    key: Option<Key>,
    pub(super) session: Session<Tls>,
    /// What the server said it can do when the session opened.
    pub(super) limits: ServerLimits,
    opened: Instant,
    /// Transactions begun over it (each MAIL FROM), for MAILMAX.
    transactions: usize,
}
impl Lease {
    fn new(key: Option<Key>, session: Session<Tls>, limits: ServerLimits) -> Self {
        Self {
            key,
            session,
            limits,
            opened: Instant::now(),
            transactions: 0,
        }
    }
    /// Counts a transaction begun.
    pub(super) fn begun(&mut self) {
        self.transactions += 1;
    }
    /// The server takes no more transactions over this connection (its
    /// MAILMAX, RFC 9422).
    pub(super) fn spent(&self) -> bool {
        self.limits
            .mail_max
            .is_some_and(|most| self.transactions >= most)
    }
    /// Says goodbye and opens a new session in its place, for the
    /// transactions past MAILMAX.
    pub(super) fn reopen(
        &mut self,
        endpoint: &Endpoint,
        secret: &str,
        tls: &native_tls::TlsConnector,
    ) -> Result<()> {
        let _ = self.session.command("QUIT");
        let (session, limits) = crate::sync::sasl::signing_in(|| open(endpoint, secret, tls))?;
        self.session = session;
        self.limits = limits;
        self.opened = Instant::now();
        self.transactions = 0;
        Ok(())
    }
    /// Whether it may be kept for another send.
    fn reusable(&self) -> bool {
        self.key.as_ref().is_some_and(Key::current)
            && !self.spent()
            && self.transactions < MAX_TRANSACTIONS
            && self.opened.elapsed() < MAX_AGE
            && self.session.reader.buffer().is_empty()
    }
    /// Done with, the last transaction complete: kept for the next send
    /// where it may be, else closed with QUIT.
    pub(super) fn release(mut self) {
        if !self.reusable() || !reaper_running() {
            let _ = self.session.command("QUIT");
            return;
        }
        let mut pool = pool();
        let key = self.key.clone().expect("reusable sessions have a key");
        pool.idle.push(Idle {
            lease: self,
            since: Instant::now(),
        });
        // Over the bounds, the longest unused go first.
        while pool.idle.iter().filter(|i| i.key() == Some(&key)).count() > MAX_IDLE_PER_SERVER {
            let oldest = pool
                .idle
                .iter()
                .position(|i| i.key() == Some(&key))
                .expect("counted above");
            let gone = pool.idle.remove(oldest);
            pool.closing.push(gone.lease.session);
        }
        while pool.idle.len() > MAX_IDLE {
            let gone = pool.idle.remove(0);
            pool.closing.push(gone.lease.session);
        }
        drop(pool);
        WAKE.notify_all();
    }
}

/// A session waiting for its next send.
struct Idle {
    lease: Lease,
    since: Instant,
}
impl Idle {
    fn key(&self) -> Option<&Key> {
        self.lease.key.as_ref()
    }
    fn expired(&self, now: Instant) -> bool {
        now.duration_since(self.since) >= IDLE_TIMEOUT
            || now.duration_since(self.lease.opened) >= MAX_AGE
            || !self.key().is_some_and(Key::current)
    }
    /// When it expires, as far as time goes.
    fn due(&self) -> Instant {
        (self.since + IDLE_TIMEOUT).min(self.lease.opened + MAX_AGE)
    }
}

#[derive(Default)]
struct Pool {
    /// Oldest first.
    idle: Vec<Idle>,
    /// Let go, for the reaper to say goodbye to.
    closing: Vec<Session<Tls>>,
}
static POOL: Mutex<Pool> = Mutex::new(Pool {
    idle: Vec::new(),
    closing: Vec::new(),
});
static WAKE: Condvar = Condvar::new();

fn pool() -> MutexGuard<'static, Pool> {
    POOL.lock().unwrap_or_else(|e| e.into_inner())
}

/// Moves what has expired to `closing`.
fn sweep(pool: &mut Pool, now: Instant) {
    let mut i = 0;
    while i < pool.idle.len() {
        if pool.idle[i].expired(now) {
            let gone = pool.idle.remove(i);
            pool.closing.push(gone.lease.session);
        } else {
            i += 1;
        }
    }
}

/// A signed-in session to `endpoint`: the one it left unused most recently
/// where that still answers, else a new one (`open`).
pub(super) fn take(
    endpoint: &Endpoint,
    secret: &str,
    tls: &native_tls::TlsConnector,
) -> Result<Lease> {
    let key = if enabled() {
        Key::of(endpoint, secret)
    } else {
        None
    };
    if let Some(key) = &key {
        loop {
            let found = {
                let mut pool = pool();
                sweep(&mut pool, Instant::now());
                let at = pool.idle.iter().rposition(|i| i.key() == Some(key));
                let found = at.map(|at| pool.idle.remove(at).lease);
                if !pool.closing.is_empty() {
                    WAKE.notify_all();
                }
                found
            };
            let Some(mut lease) = found else { break };
            if answers(&mut lease.session) {
                return Ok(lease);
            }
        }
    }
    let (session, limits) = crate::sync::sasl::signing_in(|| open(endpoint, secret, tls))?;
    Ok(Lease::new(key, session, limits))
}

/// Whether a kept session is still there: nothing said unasked (such as a
/// 421 on the server's own idle timeout), and RSET answered in time.
fn answers(session: &mut Session<Tls>) -> bool {
    if !session.reader.buffer().is_empty() {
        return false;
    }
    if session.send("RSET").and_then(|_| session.flush()).is_err() {
        return false;
    }
    session.reader.get_mut().wait_for(Some(PROBE_WAIT));
    let reply = session.reply();
    session.reader.get_mut().wait_for(None);
    reply.is_ok_and(|r| r.positive())
}

/// QUIT, waiting a little for the reply (RFC 5321 §4.1.1.10).
fn goodbye(mut session: Session<Tls>) {
    if session.send("QUIT").and_then(|_| session.flush()).is_ok() {
        session.reader.get_mut().wait_for(Some(QUIT_WAIT));
        let _ = session.reply();
    }
}

/// Starts the thread closing sessions as they expire, once; false where it
/// couldn't be started (sessions aren't kept then).
fn reaper_running() -> bool {
    static STARTED: OnceLock<bool> = OnceLock::new();
    *STARTED.get_or_init(|| {
        crate::sys::thread::Builder::new()
            .name("smtp-pool".into())
            .spawn(reap)
            .is_ok()
    })
}

fn reap() {
    loop {
        let closing = {
            let mut pool = pool();
            loop {
                sweep(&mut pool, Instant::now());
                if !pool.closing.is_empty() {
                    break std::mem::take(&mut pool.closing);
                }
                pool = match pool.idle.iter().map(Idle::due).min() {
                    Some(due) => {
                        let wait = due.saturating_duration_since(Instant::now());
                        WAKE.wait_timeout(pool, wait.max(Duration::from_millis(10)))
                            .unwrap_or_else(|e| e.into_inner())
                            .0
                    }
                    None => WAKE.wait(pool).unwrap_or_else(|e| e.into_inner()),
                };
            }
        };
        for session in closing {
            goodbye(session);
        }
    }
}

/// The trust settings' generation and the network settings' turn.
#[cfg(not(test))]
fn settings_turns() -> (u64, u64) {
    (crate::sync::trust::generation(), crate::sync::proxy::turn())
}
/// Fixed while a test has pooling on: tests running beside it load
/// settings of their own all the while, which would let every kept
/// session go. `Key::current`'s certificate turn is tested apart.
#[cfg(test)]
static PINNED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
#[cfg(test)]
fn settings_turns() -> (u64, u64) {
    // Process-wide: the reaper thread checks keys too.
    if PINNED.load(std::sync::atomic::Ordering::Acquire) > 0 {
        (0, 0)
    } else {
        (crate::sync::trust::generation(), crate::sync::proxy::turn())
    }
}

#[cfg(not(test))]
fn enabled() -> bool {
    true
}
#[cfg(test)]
thread_local! {
    static ENABLED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
/// Off in tests unless one turns it on, so fixtures that expect a QUIT
/// after each send see one.
#[cfg(test)]
fn enabled() -> bool {
    ENABLED.with(std::cell::Cell::get)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A session that presented a client certificate isn't used once the
    /// account's certificate changes.
    #[test]
    fn a_changed_certificate_lets_kept_sessions_go() {
        let endpoint = Endpoint {
            host: "smtp.example.com".into(),
            port: 587,
            user: "ana".into(),
            oauth: false,
            implicit_tls: false,
            kerberos: false,
            client_certificate: Some("pool-cert-test".into()),
            route: Some("pool-cert-test".into()),
            act_as: String::new(),
            submitter: "ana@example.com".into(),
        };
        let key = Key::of(&endpoint, "secret").unwrap();
        crate::sync::client_tls::let_go("pool-cert-test");
        assert!(!key.current());
        // The secret is never kept as itself, and differs by secret.
        let other = Key::of(&endpoint, "other").unwrap();
        assert_ne!(key.secret, other.secret);
        assert!(!key.secret.windows(6).any(|w| w == b"secret"));
        // No account route: never kept.
        let unrouted = Endpoint {
            route: None,
            ..endpoint
        };
        assert!(Key::of(&unrouted, "secret").is_none());
    }
}

#[cfg(test)]
pub(crate) mod testing {
    use super::*;

    /// Keeps sessions this thread leaves while it lives.
    pub(crate) struct Pooling(());
    pub(crate) fn pooling() -> Pooling {
        ENABLED.with(|e| e.set(true));
        PINNED.fetch_add(1, std::sync::atomic::Ordering::AcqRel);
        Pooling(())
    }
    impl Drop for Pooling {
        fn drop(&mut self) {
            ENABLED.with(|e| e.set(false));
            PINNED.fetch_sub(1, std::sync::atomic::Ordering::AcqRel);
        }
    }
    /// How many sessions to `port` are kept.
    pub(crate) fn idle_to(port: u16) -> usize {
        pool()
            .idle
            .iter()
            .filter(|i| i.key().is_some_and(|k| k.port == port))
            .count()
    }
    /// Closes the sessions kept to `port`, waiting for their goodbyes.
    pub(crate) fn close_idle_to(port: u16) {
        let gone: Vec<Idle> = {
            let mut pool = pool();
            let (gone, kept) = std::mem::take(&mut pool.idle)
                .into_iter()
                .partition(|i| i.key().is_some_and(|k| k.port == port));
            pool.idle = kept;
            gone
        };
        for idle in gone {
            goodbye(idle.lease.session);
        }
    }
    /// Ages the sessions kept to `port` past `IDLE_TIMEOUT`.
    pub(crate) fn expire_idle_to(port: u16) {
        let mut pool = pool();
        for idle in pool
            .idle
            .iter_mut()
            .filter(|i| i.key().is_some_and(|k| k.port == port))
        {
            if let Some(then) = Instant::now().checked_sub(IDLE_TIMEOUT) {
                idle.since = then;
            }
        }
        drop(pool);
        WAKE.notify_all();
    }
}
