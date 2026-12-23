use super::*;
use std::sync::{Arc, Mutex};

const V6: &str = "[2606:4700::1]:993";
const V6_B: &str = "[2606:4700::2]:993";
const V6_C: &str = "[2606:4700::3]:993";
const V4: &str = "1.1.1.1:993";
const V4_B: &str = "1.0.0.1:993";

/// What an address does when connected to.
#[derive(Clone, Copy)]
enum Server {
    Answers(u64),
    Refuses,
    Silent,
}
use Server::*;

fn at(addrs: &[&str]) -> Vec<SocketAddr> {
    addrs.iter().map(|a| a.parse().unwrap()).collect()
}

struct Outcome {
    result: Result<SocketAddr, Failure>,
    /// The addresses tried, and when.
    tried: Vec<(SocketAddr, Duration)>,
    took: Duration,
}
impl Outcome {
    fn order(&self) -> Vec<SocketAddr> {
        self.tried.iter().map(|(a, _)| *a).collect()
    }
}

/// Races over `answers` (each after so many milliseconds) and `servers`.
fn run(
    answers: Vec<(u64, Answer)>,
    servers: &[(&str, Server)],
    synthesized: &[&str],
    total: Duration,
    public_only: bool,
) -> Outcome {
    let servers: Vec<(SocketAddr, Server)> = servers
        .iter()
        .map(|(a, s)| (a.parse().unwrap(), *s))
        .collect();
    let synthesized = at(synthesized);
    let tried = Arc::new(Mutex::new(Vec::new()));
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
        .unwrap();
    let begun = Instant::now();
    let result = runtime.block_on(async {
        let (events, inbox) = mpsc::unbounded_channel();
        for (after, answer) in answers {
            let events = events.clone();
            tokio::spawn(async move {
                tokio::time::sleep(Duration::from_millis(after)).await;
                let _ = events.send(Event::Answer(answer));
            });
        }
        let limits = Limits {
            deadline: begun + total,
            each: Duration::from_secs(5),
            public_only,
        };
        let log = tried.clone();
        let connect = move |addr: SocketAddr| {
            log.lock().unwrap().push((addr, begun.elapsed()));
            let server = servers.iter().find(|(a, _)| *a == addr).unwrap().1;
            async move {
                match server {
                    Answers(after) => {
                        tokio::time::sleep(Duration::from_millis(after)).await;
                        Ok(addr)
                    }
                    Refuses => Err(io::ErrorKind::ConnectionRefused.into()),
                    Silent => std::future::pending().await,
                }
            }
        };
        race(limits, events, inbox, connect, |_| async { synthesized }).await
    });
    Outcome {
        result,
        tried: Arc::try_unwrap(tried).unwrap().into_inner().unwrap(),
        took: begun.elapsed(),
    }
}

const LONG: Duration = Duration::from_secs(10);

#[test]
fn silent_ipv6_gives_way_to_ipv4() {
    let both = Answer::Both(at(&[V6, V6_B, V4]));
    let servers = [(V6, Silent), (V6_B, Silent), (V4, Answers(0))];
    let out = run(vec![(0, both)], &servers, &[], LONG, false);
    assert_eq!(out.result.unwrap(), V4.parse().unwrap());
    assert!(out.took >= ATTEMPT_DELAY, "{:?}", out.took);
    assert!(out.took < Duration::from_secs(2), "{:?}", out.took);
}

#[test]
fn a_slower_first_attempt_still_wins() {
    let both = Answer::Both(at(&[V6, V4]));
    let servers = [(V6, Answers(400)), (V4, Silent)];
    let out = run(vec![(0, both)], &servers, &[], LONG, false);
    assert_eq!(out.order(), at(&[V6, V4]));
    assert_eq!(out.result.unwrap(), V6.parse().unwrap());
}

#[test]
fn families_alternate_and_attempts_keep_their_distance() {
    let both = Answer::Both(at(&[V6, V6_B, V6_C, V4, V4_B]));
    let servers = [V6, V6_B, V6_C, V4, V4_B].map(|a| (a, Refuses));
    let out = run(vec![(0, both)], &servers, &[], LONG, false);
    assert_eq!(out.order(), at(&[V6, V4, V6_B, V4_B, V6_C]));
    for pair in out.tried.windows(2) {
        assert!(pair[1].1 - pair[0].1 >= MIN_ATTEMPT_DELAY);
    }
    // A refusal starts the next one without the whole delay.
    assert!(out.took < Duration::from_millis(900), "{:?}", out.took);
    let Err(Failure::Unreachable(e)) = out.result else {
        panic!("connected");
    };
    assert_eq!(e.kind(), io::ErrorKind::ConnectionRefused);
}

#[test]
fn ipv4_waits_only_briefly_for_ipv6s_answer() {
    let answers = vec![
        (0, Answer::Ipv4(at(&[V4]))),
        (5_000, Answer::Ipv6(at(&[V6]))),
    ];
    let out = run(answers, &[(V4, Answers(0))], &[], LONG, false);
    assert_eq!(out.result.unwrap(), V4.parse().unwrap());
    assert!(out.took >= RESOLUTION_DELAY, "{:?}", out.took);
    assert!(out.took < Duration::from_secs(2), "{:?}", out.took);
}

#[test]
fn no_ipv6_addresses_end_the_wait() {
    let answers = vec![(0, Answer::Ipv4(at(&[V4]))), (0, Answer::Ipv6(Vec::new()))];
    let out = run(answers, &[(V4, Answers(0))], &[], LONG, false);
    assert!(out.tried[0].1 < RESOLUTION_DELAY, "{:?}", out.tried);
}

#[test]
fn addresses_that_arrive_late_join_the_race() {
    let answers = vec![
        (0, Answer::Ipv4(at(&[V4, V4_B]))),
        (120, Answer::Ipv6(at(&[V6]))),
    ];
    let servers = [(V4, Silent), (V4_B, Silent), (V6, Answers(0))];
    let out = run(answers, &servers, &[], LONG, false);
    assert_eq!(out.tried.len(), 2);
    assert_eq!(out.result.unwrap(), V6.parse().unwrap());
}

#[test]
fn nat64_is_the_last_resort() {
    let through = "[64:ff9b::101:101]:993";
    let servers = [(V4, Refuses), (through, Answers(0))];
    let literal = vec![(0, Answer::Both(at(&[V4])))];
    let out = run(literal, &servers, &[through], LONG, true);
    assert_eq!(out.order(), at(&[V4, through]));
    assert_eq!(out.result.unwrap(), through.parse().unwrap());
    assert!(out.took < LAST_RESORT_DELAY, "{:?}", out.took);

    let servers = [(V6, Silent), (V4, Refuses), (through, Answers(0))];
    let dead_ipv6 = vec![(0, Answer::Both(at(&[V6, V4])))];
    let out = run(dead_ipv6, &servers, &[through], LONG, false);
    assert_eq!(out.result.unwrap(), through.parse().unwrap());
    assert!(out.took >= LAST_RESORT_DELAY, "{:?}", out.took);
}

#[test]
fn failures_say_what_happened() {
    let of = |answers, public_only| {
        let servers = [(V6, Silent), ("10.0.0.1:993", Silent)];
        let total = Duration::from_millis(100);
        run(answers, &servers, &[], total, public_only).result
    };
    let none = || vec![(0, Answer::Ipv6(Vec::new())), (0, Answer::Ipv4(Vec::new()))];
    assert!(matches!(of(none(), false), Err(Failure::Unresolved)));
    let private = vec![(0, Answer::Both(at(&["10.0.0.1:993"])))];
    assert!(matches!(of(private, true), Err(Failure::Inside)));
    for answers in [vec![], vec![(0, Answer::Both(at(&[V6])))]] {
        let Err(Failure::Unreachable(e)) = of(answers, false) else {
            panic!("not a timeout");
        };
        assert_eq!(e.kind(), io::ErrorKind::TimedOut);
    }
}

#[test]
fn attempts_are_bounded() {
    let many: Vec<String> = (0..MAX_ATTEMPTS + 8)
        .map(|i| format!("1.1.1.{i}:993"))
        .collect();
    let servers: Vec<(&str, Server)> = many.iter().map(|a| (a.as_str(), Refuses)).collect();
    let addrs: Vec<&str> = many.iter().map(String::as_str).collect();
    let answers = vec![(0, Answer::Both(at(&addrs)))];
    let out = run(answers, &servers, &[], LONG, false);
    assert_eq!(out.tried.len(), MAX_ATTEMPTS);
}

#[test]
fn a_connection_is_handed_over_blocking() {
    use std::io::{Read, Write};
    let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    let server = crate::sys::thread::spawn(move || {
        let (mut peer, _) = listener.accept().unwrap();
        crate::sys::thread::sleep(Duration::from_millis(100));
        peer.write_all(b"ok").unwrap();
    });
    let deadline = web_time::Instant::now() + LONG;
    let mut stream = direct("localhost", port, deadline, LONG, false).unwrap();
    let mut said = String::new();
    stream.read_to_string(&mut said).unwrap();
    assert_eq!(said, "ok");
    server.join().unwrap();
}
