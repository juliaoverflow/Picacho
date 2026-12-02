//! Rate limits: a token bucket per key (a client's address for
//! registrations, an endpoint for pushes), in a map whose size is bounded
//! so that many keys can't grow it without end.
use std::collections::HashMap;
use std::hash::Hash;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// How many buckets are kept at most; past it, those that have filled up
/// again (no one used them lately) go, and if that isn't enough, all do.
const MAX_KEYS: usize = 100_000;

pub struct Limiter<K> {
    /// How many requests a key may make at once.
    burst: f64,
    /// How many it gets back each second.
    per_second: f64,
    buckets: Mutex<HashMap<K, (f64, Instant)>>,
}

impl<K: Hash + Eq + Clone> Limiter<K> {
    pub fn new(burst: u32, per_minute: u32) -> Self {
        Self {
            burst: f64::from(burst.max(1)),
            per_second: f64::from(per_minute.max(1)) / 60.0,
            buckets: Mutex::new(HashMap::new()),
        }
    }

    /// Takes one request from `key`'s bucket: `Ok` if it had one, else how
    /// long until it will.
    pub fn take(&self, key: &K, now: Instant) -> Result<(), Duration> {
        let mut buckets = self.buckets.lock().unwrap_or_else(|e| e.into_inner());
        if buckets.len() >= MAX_KEYS && !buckets.contains_key(key) {
            let full_after = Duration::from_secs_f64(self.burst / self.per_second);
            buckets.retain(|_, (_, at)| now.saturating_duration_since(*at) < full_after);
            if buckets.len() >= MAX_KEYS {
                buckets.clear();
            }
        }
        let (tokens, at) = buckets.entry(key.clone()).or_insert((self.burst, now));
        let elapsed = now.saturating_duration_since(*at).as_secs_f64();
        *tokens = (*tokens + elapsed * self.per_second).min(self.burst);
        *at = now;
        if *tokens >= 1.0 {
            *tokens -= 1.0;
            Ok(())
        } else {
            Err(Duration::from_secs_f64((1.0 - *tokens) / self.per_second))
        }
    }

    #[cfg(test)]
    fn len(&self) -> usize {
        self.buckets.lock().unwrap().len()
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
    }
}
