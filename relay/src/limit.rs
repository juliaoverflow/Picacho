//! Rate limits: a token bucket per key (a client's network for
//! registrations, an endpoint or a device for pushes), in a map whose size
//! is bounded so that many keys can't grow it without end.
//!
//! Past the bound, the least recently used bucket goes (amortized O(1)):
//! never all of them at once, so flooding the map with new keys can't give
//! every other key a fresh bucket, and never a scan of the whole map under
//! the lock.
use std::collections::{HashMap, VecDeque};
use std::hash::Hash;
use std::net::IpAddr;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// How many buckets are kept at most.
const MAX_KEYS: usize = 100_000;

struct Bucket {
    tokens: f64,
    at: Instant,
    /// When it was last used, in `Buckets::clock` ticks: matches its
    /// newest entry in `Buckets::order`.
    used: u64,
}

struct Buckets<K> {
    map: HashMap<K, Bucket>,
    /// Keys in the order they were used, oldest first. A key used again is
    /// pushed again; its older entries are stale (their tick isn't its
    /// bucket's `used`) and skipped, and dropped when the queue is
    /// compacted.
    order: VecDeque<(K, u64)>,
    clock: u64,
}

pub struct Limiter<K> {
    /// How many requests a key may make at once.
    burst: f64,
    /// How many it gets back each second.
    per_second: f64,
    max_keys: usize,
    buckets: Mutex<Buckets<K>>,
}

impl<K: Hash + Eq + Clone> Limiter<K> {
    pub fn new(burst: u32, per_minute: u32) -> Self {
        Self::with_capacity(burst, per_minute, MAX_KEYS)
    }

    fn with_capacity(burst: u32, per_minute: u32, max_keys: usize) -> Self {
        Self {
            burst: f64::from(burst.max(1)),
            per_second: f64::from(per_minute.max(1)) / 60.0,
            max_keys: max_keys.max(1),
            buckets: Mutex::new(Buckets {
                map: HashMap::new(),
                order: VecDeque::new(),
                clock: 0,
            }),
        }
    }

    /// Takes one request from `key`'s bucket: `Ok` if it had one, else how
    /// long until it will.
    pub fn take(&self, key: &K, now: Instant) -> Result<(), Duration> {
        let mut guard = self.buckets.lock().unwrap_or_else(|e| e.into_inner());
        let b = &mut *guard;
        b.clock += 1;
        let tick = b.clock;
        if !b.map.contains_key(key) {
            // Room for one more: the least recently used goes.
            while b.map.len() >= self.max_keys {
                let Some((old, used)) = b.order.pop_front() else {
                    break;
                };
                if b.map.get(&old).is_some_and(|bucket| bucket.used == used) {
                    b.map.remove(&old);
                }
            }
        }
        let bucket = b.map.entry(key.clone()).or_insert(Bucket {
            tokens: self.burst,
            at: now,
            used: tick,
        });
        let elapsed = now.saturating_duration_since(bucket.at).as_secs_f64();
        bucket.tokens = (bucket.tokens + elapsed * self.per_second).min(self.burst);
        bucket.at = now;
        bucket.used = tick;
        let answer = if bucket.tokens >= 1.0 {
            bucket.tokens -= 1.0;
            Ok(())
        } else {
            Err(Duration::from_secs_f64(
                (1.0 - bucket.tokens) / self.per_second,
            ))
        };
        b.order.push_back((key.clone(), tick));
        // Stale entries are dropped once they outnumber the live ones: each
        // compaction is paid for by as many uses as it scans.
        if b.order.len() > 2 * self.max_keys.max(b.map.len()) {
            let map = &b.map;
            b.order
                .retain(|(k, used)| map.get(k).is_some_and(|bucket| bucket.used == *used));
        }
        answer
    }

    #[cfg(test)]
    fn len(&self) -> usize {
        self.buckets.lock().unwrap().map.len()
    }
}

/// The key a client's address is limited by: IPv6 addresses by their /64
/// (one subscriber's network, whose host bits it picks freely), IPv4 (and
/// IPv4-mapped IPv6) addresses whole.
pub fn network_of(ip: IpAddr) -> IpAddr {
    match ip {
        IpAddr::V4(_) => ip,
        IpAddr::V6(v6) => {
            if let Some(v4) = v6.to_ipv4_mapped() {
                return IpAddr::V4(v4);
            }
            let mut octets = v6.octets();
            octets[8..].fill(0);
            IpAddr::V6(octets.into())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bursts_then_refills() {
        let limiter = Limiter::new(3, 60);
        let now = Instant::now();
        for _ in 0..3 {
            assert!(limiter.take(&"a", now).is_ok());
        }
        let wait = limiter.take(&"a", now).unwrap_err();
        assert!(wait <= Duration::from_secs(1));
        // Others have their own.
        assert!(limiter.take(&"b", now).is_ok());
        // A second later, one more.
        let later = now + Duration::from_secs(1);
        assert!(limiter.take(&"a", later).is_ok());
        assert!(limiter.take(&"a", later).is_err());
    }

    #[test]
    fn stays_bounded() {
        let limiter = Limiter::new(1, 60);
        let now = Instant::now();
        for i in 0..(MAX_KEYS + 10) {
            let _ = limiter.take(&i, now);
        }
        assert!(limiter.len() <= MAX_KEYS);
        let order = limiter.buckets.lock().unwrap().order.len();
        assert!(order <= 2 * MAX_KEYS + 1);
    }

    #[test]
    fn floods_evict_the_least_recently_used_only() {
        let limiter = Limiter::with_capacity(1, 1, 10);
        let now = Instant::now();
        // An active key, spent.
        assert!(limiter.take(&0u32, now).is_ok());
        for i in 1..1000u32 {
            let _ = limiter.take(&i, now);
            // Kept in use: it stays, still spent.
            assert!(limiter.take(&0, now).is_err(), "reset after {i}");
        }
        assert!(limiter.len() <= 10);
        let order = limiter.buckets.lock().unwrap().order.len();
        assert!(order <= 21);
    }

    #[test]
    fn networks_group_ipv6_by_64() {
        let a: IpAddr = "2001:db8:1:2:aaaa::1".parse().unwrap();
        let b: IpAddr = "2001:db8:1:2:ffff::9".parse().unwrap();
        let c: IpAddr = "2001:db8:1:3::1".parse().unwrap();
        assert_eq!(network_of(a), network_of(b));
        assert_ne!(network_of(a), network_of(c));
        let v4: IpAddr = "192.0.2.7".parse().unwrap();
        assert_eq!(network_of(v4), v4);
        let mapped: IpAddr = "::ffff:192.0.2.7".parse().unwrap();
        assert_eq!(network_of(mapped), v4);
    }
}
