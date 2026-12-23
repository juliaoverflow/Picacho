//! Keeping Picacho's memory small while it runs in the background.
//!
//! On computers Rust's allocations go to mimalloc (the binary's global
//! allocator, `sync::proxy::LimitedAllocator`); C libraries (SQLite,
//! Fontconfig, the GPU drivers) still use the system's malloc. On Linux,
//! glibc's allocator gives each thread that allocates an arena of its own,
//! up to eight per core, and keeps memory freed in them rather than
//! returning it. Picacho has dozens of threads (GPUI's workers, one per core,
//! and D-Bus's), so after a while with the window open memory freed stays
//! with the process once the window closes. The background is a process of
//! its own for that reason (`display::resident`); fewer glibc arenas, and
//! handing what's free back to the system (from both allocators) after
//! background checks, keep both processes smaller.

/// Arenas glibc may make: enough for the few threads busy at once.
#[cfg(all(target_os = "linux", target_env = "gnu"))]
const ARENAS: i32 = 4;
/// The window's process: more, so that its thread doesn't wait on the
/// allocator's locks while background work (sorting mail into tabs, on
/// several threads, at launch) allocates at full speed. With four, the
/// window's own allocations took several times as long meanwhile.
#[cfg(all(target_os = "linux", target_env = "gnu"))]
const WINDOW_ARENAS: i32 = 8;

/// Called first thing in `main`, before other threads start. `window`:
/// this process shows the window (not the background one).
pub fn configure(window: bool) {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    {
        // Set by the person (or a packager): theirs wins.
        if std::env::var_os("MALLOC_ARENA_MAX").is_none() {
            let arenas = if window { WINDOW_ARENAS } else { ARENAS };
            // Safety: mallopt only changes the allocator's settings.
            unsafe { libc::mallopt(libc::M_ARENA_MAX, arenas) };
        }
    }
    #[cfg(not(all(target_os = "linux", target_env = "gnu")))]
    let _ = window;
    // Tokio runtimes made without a size (zbus's, for D-Bus) start a worker
    // per core; D-Bus needs a couple. Picacho's own runtimes set theirs.
    if std::env::var_os("TOKIO_WORKER_THREADS").is_none() {
        // Safety: no other threads are running yet to read the environment.
        unsafe { std::env::set_var("TOKIO_WORKER_THREADS", "2") };
    }
}

/// Lowers the calling thread's priority, for long background work (the
/// whole look at listed mail, the widgets' scans): the window's thread,
/// and a check's, go first when the cores are busy.
pub fn lower_priority() {
    #[cfg(any(target_os = "linux", target_os = "android"))]
    // Safety: setpriority with a thread id changes only that thread's
    // niceness; a failure leaves it as it was.
    unsafe {
        let _ = libc::setpriority(libc::PRIO_PROCESS, libc::gettid() as libc::id_t, 10);
    }
}

/// Hands memory the allocator holds but no longer uses back to the system.
/// It takes a few milliseconds; call it after a lot was freed, not often.
pub fn release_unused() {
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    mimalloc::collect(true);
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    // Safety: malloc_trim only returns free pages to the system.
    unsafe {
        libc::malloc_trim(0);
    }
}

/// Hands freed memory back to the system before long, off the calling
/// thread, at most every `EVERY`: for the window's process, after it lets go
/// of a lot (an email's document, a mailbox's list). Without it glibc kept
/// what an email or a long list had used, and the window stayed as large as
/// its largest moment. Throttled so that opening one message after another
/// costs no more than a trim every few seconds.
pub fn release_unused_soon() {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    {
        use std::sync::atomic::{AtomicU64, Ordering};
        use std::time::Duration;
        use web_time::Instant;
        const EVERY: Duration = Duration::from_secs(10);
        static START: std::sync::LazyLock<Instant> = std::sync::LazyLock::new(Instant::now);
        // Milliseconds after `START` of the last trim, plus one (0: none yet).
        static LAST: AtomicU64 = AtomicU64::new(0);
        let now = START.elapsed().as_millis() as u64 + 1;
        let last = LAST.load(Ordering::Relaxed);
        // `now` may be from before another thread's trim: saturating, not
        // underflowing (a panic in debug builds, a second trim in release).
        if last != 0 && now.saturating_sub(last) < EVERY.as_millis() as u64 {
            return;
        }
        if LAST
            .compare_exchange(last, now, Ordering::Relaxed, Ordering::Relaxed)
            .is_err()
        {
            return;
        }
        let _ = crate::sys::thread::Builder::new()
            .name("picacho-trim".into())
            .spawn(release_unused);
    }
}

/// A value made on first use and let go once unused for a while: for large
/// tables touched now and then (a code block's grammars, the regular
/// expressions that read trips and receipts out of mail), which as a
/// `LazyLock` would stay for the whole session once touched, with every
/// cache they grew. Made again when next asked for. One thread looks over
/// them all (`reap`), started with the first.
pub struct Expiring<T: 'static> {
    make: fn() -> T,
    idle: std::time::Duration,
    slot: std::sync::Mutex<ExpiringSlot<T>>,
}

struct ExpiringSlot<T> {
    value: Option<std::sync::Arc<T>>,
    used: Option<web_time::Instant>,
    /// Whether it's in `REAPED` (from its first use on).
    listed: bool,
}

/// What the reaper looks over.
trait Reap: Sync {
    /// Lets the value go if it has been idle long enough. Whether one was.
    fn reap(&self) -> bool;
    /// How long it may be idle.
    fn idle(&self) -> std::time::Duration;
}

static REAPED: std::sync::Mutex<Vec<&'static dyn Reap>> = std::sync::Mutex::new(Vec::new());
/// Wakes the reaper when a value is listed: it may be asleep for longer
/// than the new one may be idle.
static LISTED: std::sync::Condvar = std::sync::Condvar::new();

/// Lists `value` with the reaper, starting it with the first.
fn list_for_reaping(value: &'static dyn Reap) {
    let mut reaped = REAPED.lock().unwrap_or_else(|e| e.into_inner());
    let first = reaped.is_empty();
    reaped.push(value);
    if first {
        let _ = crate::sys::thread::Builder::new()
            .name("picacho-expire".into())
            .stack_size(256 * 1024)
            .spawn(reap);
    }
    LISTED.notify_all();
}

/// Looks over every `Expiring` as often as the soonest of them may expire,
/// letting go of those idle long enough.
fn reap() {
    let mut reaped = REAPED.lock().unwrap_or_else(|e| e.into_inner());
    loop {
        let every = reaped
            .iter()
            .map(|r| r.idle())
            .min()
            .unwrap_or(std::time::Duration::from_secs(60))
            .clamp(
                std::time::Duration::from_millis(10),
                std::time::Duration::from_secs(60),
            );
        let listed = reaped.len();
        reaped = LISTED
            .wait_timeout(reaped, every)
            .unwrap_or_else(|e| e.into_inner())
            .0;
        if reaped.len() != listed {
            // Woken for a new one: its idle time counts from now.
            continue;
        }
        let values = reaped.clone();
        drop(reaped);
        let mut any = false;
        for v in values {
            any |= v.reap();
        }
        if any {
            release_unused_soon();
        }
        reaped = REAPED.lock().unwrap_or_else(|e| e.into_inner());
    }
}

impl<T: Send + Sync + 'static> Expiring<T> {
    pub const fn new(make: fn() -> T, idle: std::time::Duration) -> Self {
        Self {
            make,
            idle,
            slot: std::sync::Mutex::new(ExpiringSlot {
                value: None,
                used: None,
                listed: false,
            }),
        }
    }

    /// The value, made now if it isn't kept. Holding the `Arc` keeps it,
    /// however long; it is let go `idle` after it was last asked for and
    /// no one holds it.
    pub fn get(&'static self) -> std::sync::Arc<T> {
        let mut slot = self.slot.lock().unwrap_or_else(|e| e.into_inner());
        slot.used = Some(web_time::Instant::now());
        if let Some(value) = &slot.value {
            return value.clone();
        }
        let value = std::sync::Arc::new((self.make)());
        slot.value = Some(value.clone());
        if !std::mem::replace(&mut slot.listed, true) {
            drop(slot);
            list_for_reaping(self);
        }
        value
    }

    /// Whether the value is kept now (tests).
    #[cfg(test)]
    pub fn is_kept(&self) -> bool {
        self.slot
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .value
            .is_some()
    }
}

impl<T: Send + Sync + 'static> Reap for Expiring<T> {
    fn reap(&self) -> bool {
        let mut slot = self.slot.lock().unwrap_or_else(|e| e.into_inner());
        if slot.value.is_some() && slot.used.is_none_or(|used| used.elapsed() >= self.idle) {
            let value = slot.value.take();
            drop(slot);
            drop(value);
            return true;
        }
        false
    }
    fn idle(&self) -> std::time::Duration {
        self.idle
    }
}

/// A regular expression compiled when first used and let go once unused for
/// `REGEX_IDLE`, with the caches it grew matching (see `Expiring`):
/// `idle_regex!(NAME, "pattern")`, then `NAME.get().is_match(…)`.
pub type IdleRegex = Expiring<regex::Regex>;

/// How long a regular expression of `IdleRegex` is kept unused.
pub const REGEX_IDLE: std::time::Duration = std::time::Duration::from_secs(120);

/// `static $name: IdleRegex` of `$pattern` (see `IdleRegex`).
#[macro_export]
macro_rules! idle_regex {
    ($(#[$meta:meta])* $vis:vis $name:ident, $pattern:expr) => {
        $(#[$meta])*
        $vis static $name: $crate::manage::memory::IdleRegex = $crate::manage::memory::IdleRegex::new(
            || regex::Regex::new($pattern).expect("a valid pattern"),
            $crate::manage::memory::REGEX_IDLE,
        );
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    static MADE: AtomicUsize = AtomicUsize::new(0);
    fn make() -> Vec<u8> {
        MADE.fetch_add(1, Ordering::Relaxed);
        vec![1; 1024]
    }
    static TABLE: Expiring<Vec<u8>> = Expiring::new(make, Duration::from_millis(50));

    /// Made once while in use, let go after it's idle, made again after.
    #[test]
    fn expiring_values_go_when_idle_and_come_back() {
        let first = TABLE.get();
        let again = TABLE.get();
        assert!(std::sync::Arc::ptr_eq(&first, &again));
        assert_eq!(MADE.load(Ordering::Relaxed), 1);
        drop((first, again));
        let deadline = web_time::Instant::now() + Duration::from_secs(5);
        while TABLE.is_kept() {
            assert!(web_time::Instant::now() < deadline, "let go");
            crate::sys::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(TABLE.get().len(), 1024);
        assert_eq!(MADE.load(Ordering::Relaxed), 2);
    }
}
