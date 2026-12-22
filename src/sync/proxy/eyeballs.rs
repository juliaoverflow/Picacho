//! Connecting straight to a server by Happy Eyeballs version 2 (RFC 8305):
//! its addresses are tried in RFC 6724's order with IPv6 and IPv4 taking
//! turns, each started a moment after the last without giving up on it, and
//! the first to connect wins. A family that is broken on this network costs
//! a quarter of a second instead of every address's whole time limit.
//!
//! Past RTTs and addresses used before (§4) aren't kept, so they don't
//! change the order.
mod nat64;
mod order;

use super::Failure;
use crate::sync::dns::{self, Answer};
use std::{
    collections::HashSet,
    future::Future,
    io,
    net::{SocketAddr, TcpStream},
    time::Duration,
};
use tokio::{sync::mpsc, task::JoinSet, time::Instant};

/// How long IPv4 addresses wait for the IPv6 ones when they come first (§3).
const RESOLUTION_DELAY: Duration = Duration::from_millis(50);
/// How long an attempt has before the next one starts beside it (§5).
const ATTEMPT_DELAY: Duration = Duration::from_millis(250);
/// The least time between two attempts, also after one that failed at once
/// (§5: "MUST NOT be started within 10 milliseconds").
const MIN_ATTEMPT_DELAY: Duration = Duration::from_millis(10);
/// How long the last attempt has before IPv4 addresses are tried through
/// NAT64 (§7.2).
const LAST_RESORT_DELAY: Duration = Duration::from_secs(2);
/// The most attempts for one connection, however many addresses the name has.
const MAX_ATTEMPTS: usize = 32;

/// What a race waits for. `T` is the connection, a stand-in in tests.
enum Event<T> {
    Answer(Answer),
    Attempt(io::Result<T>),
    Synthesized(Vec<SocketAddr>),
}

#[derive(Clone, Copy)]
struct Limits {
    deadline: Instant,
    each: Duration,
    public_only: bool,
}

/// A TCP connection to the first of `host`'s addresses that answers;
/// with `public_only`, to addresses on the internet only. Blocks; call from
/// outside Tokio, or from `spawn_blocking`.
pub(super) fn direct(
    host: &str,
    port: u16,
    deadline: std::time::Instant,
    each: Duration,
    public_only: bool,
) -> Result<TcpStream, Failure> {
    let limits = Limits {
        deadline: deadline.into(),
        each,
        public_only,
    };
    let host = host.to_owned();
    // Not stopped when the race ends: late answers still fill the
    // resolver's cache (§5).
    run(limits, move |answers| {
        dns::lookup_each(&host, port, move |answer| {
            let _ = answers.send(Event::Answer(answer));
        });
    })
}

/// `direct`, to the first of `addresses` that answers.
pub(super) fn direct_to(
    addresses: Vec<SocketAddr>,
    deadline: std::time::Instant,
    each: Duration,
) -> Result<TcpStream, Failure> {
    let limits = Limits {
        deadline: deadline.into(),
        each,
        public_only: false,
    };
    run(limits, move |answers| {
        let _ = answers.send(Event::Answer(Answer::Both(addresses)));
    })
}

/// The race over the answers `look_up` sends.
fn run(
    limits: Limits,
    look_up: impl FnOnce(mpsc::UnboundedSender<Event<tokio::net::TcpStream>>) + Send + 'static,
) -> Result<TcpStream, Failure> {
    let broken = || Failure::Unreachable(io::ErrorKind::Other.into());
    let runtime = crate::sync::shared_runtime().ok_or_else(broken)?;
    let (done, result) = std::sync::mpsc::channel();
    runtime.spawn(async move {
        let (events, inbox) = mpsc::unbounded_channel();
        look_up(events.clone());
        let won = race(
            limits,
            events,
            inbox,
            tokio::net::TcpStream::connect::<SocketAddr>,
            nat64::synthesize,
        )
        .await;
        let _ = done.send(won.and_then(|s| blocking(s).map_err(Failure::Unreachable)));
    });
    result.recv().unwrap_or_else(|_| Err(broken()))
}

fn blocking(stream: tokio::net::TcpStream) -> io::Result<TcpStream> {
    let stream = stream.into_std()?;
    stream.set_nonblocking(false)?;
    Ok(stream)
}

/// The addresses still to try, and those seen.
#[derive(Default)]
struct Candidates {
    left: Vec<SocketAddr>,
    seen: HashSet<SocketAddr>,
    last_was_ipv6: Option<bool>,
}
impl Candidates {
    fn add(&mut self, addrs: Vec<SocketAddr>) {
        for addr in addrs {
            if self.seen.insert(addr) {
                self.left.push(addr);
            }
        }
    }
    /// The next to try: the best of the family that wasn't tried last, so
    /// the two alternate also when one's addresses arrive late (§4, §6).
    fn next(&mut self) -> Option<SocketAddr> {
        let turn = self
            .last_was_ipv6
            .and_then(|last| self.left.iter().position(|a| a.is_ipv6() != last))
            .unwrap_or(0);
        let addr = (turn < self.left.len()).then(|| self.left.remove(turn))?;
        self.last_was_ipv6 = Some(addr.is_ipv6());
        Some(addr)
    }
}

/// Races `connect` over the addresses `inbox` brings. `synthesize` turns
/// IPv4 addresses into ones that reach them through NAT64, if there is any.
async fn race<T, C, CF, S, SF>(
    limits: Limits,
    events: mpsc::UnboundedSender<Event<T>>,
    mut inbox: mpsc::UnboundedReceiver<Event<T>>,
    connect: C,
    synthesize: S,
) -> Result<T, Failure>
where
    T: Send + 'static,
    C: Fn(SocketAddr) -> CF,
    CF: Future<Output = io::Result<T>> + Send + 'static,
    S: FnOnce(Vec<SocketAddr>) -> SF,
    SF: Future<Output = Vec<SocketAddr>> + Send + 'static,
{
    let timed_out = || io::Error::new(io::ErrorKind::TimedOut, t!("sync-proxy-timed-out"));
    let allowed =
        |a: &SocketAddr| !limits.public_only || crate::sync::public_net::public_ip(a.ip());
    // Dropped with the race, which cancels whatever still runs.
    let mut tasks = JoinSet::new();
    let mut candidates = Candidates::default();
    let mut synthesize = Some(synthesize);
    let mut synthesizing = false;
    let (mut ipv6_due, mut ipv4_due) = (true, true);
    let mut inside = false;
    let (mut started, mut running) = (0, 0);
    let mut last_start: Option<Instant> = None;
    let mut next_start = Instant::now();
    let mut error: Option<io::Error> = None;

    loop {
        let now = Instant::now();
        if now >= limits.deadline {
            break;
        }
        if started == MAX_ATTEMPTS {
            candidates.left.clear();
        }
        if now >= next_start
            && let Some(addr) = candidates.next()
        {
            let attempt = tokio::time::timeout(limits.each, connect(addr));
            let events = events.clone();
            let late = timed_out();
            tasks.spawn(async move {
                let result = attempt.await.unwrap_or(Err(late));
                let _ = events.send(Event::Attempt(result));
            });
            started += 1;
            running += 1;
            last_start = Some(now);
            next_start = now + ATTEMPT_DELAY;
            continue;
        }

        let mut wake = limits.deadline;
        if !candidates.left.is_empty() {
            wake = wake.min(next_start);
        } else if !ipv6_due && !ipv4_due && !synthesizing {
            let last_resort = match last_start {
                Some(at) if running > 0 => at + LAST_RESORT_DELAY,
                _ => now,
            };
            if synthesize.is_none() {
                if running == 0 {
                    break;
                }
            } else if now < last_resort {
                wake = wake.min(last_resort);
            } else if let Some(synthesize) = synthesize.take() {
                let ipv4: Vec<SocketAddr> = candidates
                    .seen
                    .iter()
                    .copied()
                    .filter(SocketAddr::is_ipv4)
                    .collect();
                if !ipv4.is_empty() {
                    let found = synthesize(ipv4);
                    let events = events.clone();
                    tasks.spawn(async move {
                        let _ = events.send(Event::Synthesized(found.await));
                    });
                    synthesizing = true;
                }
                continue;
            }
        }

        let Ok(event) = tokio::time::timeout_at(wake, inbox.recv()).await else {
            continue;
        };
        let now = Instant::now();
        match event {
            Some(Event::Attempt(Ok(connection))) => return Ok(connection),
            Some(Event::Attempt(Err(e))) => {
                running -= 1;
                // A family this network lacks says less than what the
                // server's other addresses answered.
                if error.is_none() || e.kind() != io::ErrorKind::NetworkUnreachable {
                    error = Some(e);
                }
                let soonest = last_start.map_or(now, |at| now.max(at + MIN_ATTEMPT_DELAY));
                next_start = next_start.min(soonest);
            }
            Some(Event::Answer(answer)) => {
                let (addrs, sorted) = match answer {
                    Answer::Both(addrs) => {
                        (ipv6_due, ipv4_due) = (false, false);
                        (addrs, true)
                    }
                    Answer::Ipv6(addrs) => {
                        ipv6_due = false;
                        (addrs, false)
                    }
                    Answer::Ipv4(addrs) => {
                        ipv4_due = false;
                        (addrs, false)
                    }
                };
                let count = addrs.len();
                let addrs: Vec<SocketAddr> = addrs.into_iter().filter(allowed).collect();
                inside |= addrs.len() < count;
                candidates.add(addrs);
                if !sorted {
                    order::sort(&mut candidates.left);
                }
                if last_start.is_none() {
                    next_start = if ipv6_due {
                        now + RESOLUTION_DELAY
                    } else {
                        now
                    };
                }
            }
            // Not checked against `public_only`: the IPv4 addresses they
            // stand for were, and a network's own prefix may look local.
            Some(Event::Synthesized(addrs)) => {
                synthesizing = false;
                candidates.add(addrs);
            }
            None => break,
        }
    }

    Err(if !candidates.seen.is_empty() || ipv6_due || ipv4_due {
        Failure::Unreachable(error.unwrap_or_else(timed_out))
    } else if inside {
        Failure::Inside
    } else {
        Failure::Unresolved
    })
}

#[cfg(test)]
mod tests;
