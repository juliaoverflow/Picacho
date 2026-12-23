//! A time limit on work: a flag raised once the time is up, by a thread
//! that waits for it and goes as soon as the work is done (`Deadline` is
//! dropped), rather than sleeping the whole time: a push handled in a
//! second left a thread asleep for the rest of its half minute, and pushes
//! arriving together each left one (in iOS's Notification Service
//! Extension, whose memory is a few megabytes).
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;
use web_time::Instant;

/// Raises its flag after its time unless dropped first.
pub struct Deadline {
    done: Arc<(Mutex<bool>, Condvar)>,
}

impl Deadline {
    /// Raises `flag` once `after` has passed, unless dropped before.
    pub fn start(name: &str, after: Duration, flag: Arc<AtomicBool>) -> Self {
        let done = Arc::new((Mutex::new(false), Condvar::new()));
        let waiting = done.clone();
        // Without a thread to keep time, nothing is cut short.
        let _ = crate::sys::thread::Builder::new()
            .name(name.to_owned())
            .stack_size(64 * 1024)
            .spawn(move || {
                let (lock, wake) = &*waiting;
                let until = Instant::now() + after;
                let mut ended = lock.lock().unwrap_or_else(|e| e.into_inner());
                while !*ended {
                    let left = until.saturating_duration_since(Instant::now());
                    if left.is_zero() {
                        flag.store(true, Ordering::SeqCst);
                        return;
                    }
                    ended = wake
                        .wait_timeout(ended, left)
                        .unwrap_or_else(|e| e.into_inner())
                        .0;
                }
            });
        Self { done }
    }
}

impl Drop for Deadline {
    fn drop(&mut self) {
        let (lock, wake) = &*self.done;
        *lock.lock().unwrap_or_else(|e| e.into_inner()) = true;
        wake.notify_all();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raises_its_flag_unless_dropped() {
        let flag = Arc::new(AtomicBool::new(false));
        let deadline = Deadline::start("test-deadline", Duration::from_millis(20), flag.clone());
        crate::sys::thread::sleep(Duration::from_millis(200));
        assert!(flag.load(Ordering::SeqCst));
        drop(deadline);
        let flag = Arc::new(AtomicBool::new(false));
        let deadline = Deadline::start("test-deadline", Duration::from_secs(60), flag.clone());
        let started = Instant::now();
        drop(deadline);
        crate::sys::thread::sleep(Duration::from_millis(50));
        assert!(!flag.load(Ordering::SeqCst));
        assert!(started.elapsed() < Duration::from_secs(5));
    }
}
