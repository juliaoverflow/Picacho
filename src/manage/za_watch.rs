//! Watching a zero-access Pinal account: its event stream
//! (`sync::za::events`) stands in for IDLE and says of every mailbox,
//! calendar and address book at once. Where the platform's push
//! distributor brings the account's pushes, they stand in for the stream,
//! as for JMAP. The mailboxes are asked about every half minute only where
//! the server has no stream, or something on the way holds it back, and
//! the stream is tried again now and then.
use super::*;
use crate::manage::backend::zero_access::push::Seen;

#[cfg(not(test))]
const POLL: Duration = Duration::from_secs(30);
#[cfg(test)]
const POLL: Duration = Duration::from_millis(50);
/// How long the mailboxes are polled before the stream is tried again:
/// where it's held back, and where the server doesn't have it.
#[cfg(not(test))]
const HELD_BACK: Duration = Duration::from_secs(15 * 60);
#[cfg(test)]
const HELD_BACK: Duration = Duration::from_millis(300);
const NO_STREAM: Duration = Duration::from_secs(6 * 3600);
/// Streams in a row that brought nothing before polling.
const FRUITLESS: u32 = 3;
#[cfg(not(test))]
const FIRST_WAIT: Duration = Duration::from_secs(5);
#[cfg(test)]
const FIRST_WAIT: Duration = Duration::from_millis(20);
/// A stream that ends sooner than this isn't opened again at once.
const SHORT: Duration = Duration::from_secs(10);

impl Backend {
    pub(super) fn spawn_za_watch(
        self: &Arc<Self>,
        a: &Account,
        changed: Changed,
    ) -> Option<Watcher> {
        let watcher = Watcher {
            stop: Arc::new(AtomicBool::new(false)),
            socket: Arc::new(Mutex::new(None)),
            mailbox: Mailbox::Standard(Folder::Inbox),
            notifying: Arc::new(AtomicBool::new(true)),
            thread: None,
        };
        let stop = watcher.stop.clone();
        let backend = self.clone();
        let a = a.clone();
        let spawned = crate::sys::thread::Builder::new()
            .name(format!("za-events-{}", a.id))
            .spawn(move || backend.follow_za(&a, &stop, &*changed));
        spawned.ok().map(|handle| watcher.on(&handle))
    }

    fn follow_za(&self, a: &Account, stop: &AtomicBool, changed: &(dyn Fn(Mailbox) + Send + Sync)) {
        let _route = crate::sync::proxy::scope(&a.id);
        let last = Mutex::new(String::new());
        let mut seen = Seen::default();
        let mut fruitless = 0;
        let mut retry = FIRST_WAIT;
        while !stop.load(Ordering::Acquire) {
            if self.za_push_live(a) {
                self.za_await_pushes(a, stop, changed, &mut seen);
                continue;
            }
            // A browser's requests here answer only once they end.
            if cfg!(target_family = "wasm") {
                self.za_poll(a, stop, changed, &mut seen, NO_STREAM);
                continue;
            }
            let started = web_time::Instant::now();
            let followed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                self.za_stream(a, stop, changed, &last, &mut seen)
            }))
            .unwrap_or_else(|_| Err(anyhow::anyhow!("Pinal Mail's events failed")));
            let wait = match followed {
                Ok(true) => {
                    fruitless = 0;
                    retry = FIRST_WAIT;
                    if started.elapsed() < SHORT {
                        POLL
                    } else {
                        Duration::ZERO
                    }
                }
                Ok(false) => {
                    fruitless += 1;
                    Duration::ZERO
                }
                Err(e) if crate::sync::rest::not_found(&e) => {
                    self.za_poll(a, stop, changed, &mut seen, NO_STREAM);
                    continue;
                }
                Err(e) if e.downcast_ref::<AccessFailure>().is_some() => LONGEST_RETRY,
                Err(_) => {
                    fruitless += 1;
                    let wait = retry;
                    retry = (retry * 2).min(LONGEST_RETRY);
                    wait
                }
            };
            if fruitless >= FRUITLESS {
                self.za_poll(a, stop, changed, &mut seen, HELD_BACK);
                // One more try decides.
                fruitless = FRUITLESS - 1;
            } else {
                pause(stop, wait);
            }
        }
    }

    /// Follows one stream to its end. Whether anything came through it.
    fn za_stream(
        &self,
        a: &Account,
        stop: &AtomicBool,
        changed: &(dyn Fn(Mailbox) + Send + Sync),
        last: &Mutex<String>,
        seen: &mut Seen,
    ) -> Result<bool> {
        let types = self.za_types(a)?;
        let session = self.za_session(a)?;
        let followed = session.api.follow(types, last, stop, &mut |change| {
            self.za_note_pim(a, &change);
            if change.mail() {
                self.za_tell(a, stop, changed, seen)?;
            }
            Ok(())
        });
        if followed.is_err() {
            // What the last change was about may not have been told: the
            // next stream says where everything stands.
            last.lock().unwrap_or_else(|e| e.into_inner()).clear();
        }
        followed
    }
    /// Says which mailboxes moved on; whether any did.
    fn za_tell(
        &self,
        a: &Account,
        stop: &AtomicBool,
        changed: &(dyn Fn(Mailbox) + Send + Sync),
        seen: &mut Seen,
    ) -> Result<bool> {
        let boxes = self.za_news(a, seen)?;
        let any = !boxes.is_empty();
        if !stop.load(Ordering::Acquire) {
            boxes.into_iter().for_each(changed);
        }
        Ok(any)
    }

    /// Asks which mailboxes changed every `POLL`, less often while that
    /// fails, for `time` or until `stop`.
    fn za_poll(
        &self,
        a: &Account,
        stop: &AtomicBool,
        changed: &(dyn Fn(Mailbox) + Send + Sync),
        seen: &mut Seen,
        time: Duration,
    ) {
        let started = web_time::Instant::now();
        let mut wait = POLL;
        loop {
            wait = match self.za_tell(a, stop, changed, seen) {
                Ok(_) => POLL,
                Err(e) if e.downcast_ref::<AccessFailure>().is_some() => LONGEST_RETRY,
                Err(_) => (wait * 2).min(LONGEST_RETRY),
            };
            if pause(stop, wait) || started.elapsed() >= time {
                return;
            }
        }
    }

    /// Waits for the distributor's pushes while they stand in for the
    /// stream, looking every `PUSH_FALLBACK` regardless: changes that keep
    /// coming without a push have it subscribed again.
    fn za_await_pushes(
        &self,
        a: &Account,
        stop: &AtomicBool,
        changed: &(dyn Fn(Mailbox) + Send + Sync),
        seen: &mut Seen,
    ) {
        let listening = jmap_push::Listening::new(&a.id);
        let _ = self.za_tell(a, stop, changed, seen);
        let mut unannounced = 0u8;
        while self.za_push_live(a) {
            let pushed = listening.wait(stop, PUSH_FALLBACK);
            if stop.load(Ordering::Acquire) {
                return;
            }
            let any = self.za_tell(a, stop, changed, seen).unwrap_or(false);
            if pushed {
                unannounced = 0;
            } else if any {
                unannounced += 1;
                if unannounced >= UNANNOUNCED_CHANGES {
                    self.za_push_distrust(a);
                    return;
                }
            }
        }
    }
}
