//! What reading one signed file from a stranger may take. Everything that
//! reads it (PDF, XML, zip, CMS, certificates) spends from the one
//! `Budget`, inside its loops: a small file can name the same thing any
//! number of times. Once any of it is spent all of it is, so whoever
//! started only has to ask at the end whether the file was read through.
use std::cell::Cell;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use web_time::Instant;

/// Objects, elements and nodes visited.
const STEPS: usize = 20_000_000;
/// Bytes gone over: parsed, hashed or canonicalized.
const READ: usize = 3 << 30;
/// Bytes that stay in memory, or are inflated, or are parsed into more.
const HELD: usize = 256 << 20;
/// How long. Tests run unoptimized, beside others.
const TIME: Duration = Duration::from_secs(if cfg!(test) { 40 } else { 6 });
/// How many steps go between looks at the clock.
const TICKS: usize = 256;
/// What parsing a byte of a certificate or a revocation list takes.
const PARSED: usize = 10;

/// Whoever asked for a file to be read no longer wants to know.
#[derive(Clone, Debug, Default)]
pub struct Cancel(Arc<AtomicBool>);

impl Cancel {
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Relaxed);
    }
    pub fn cancelled(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
    /// Whether it is the same question's.
    pub fn is(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

pub(crate) struct Budget {
    steps: Cell<usize>,
    read: Cell<usize>,
    held: Cell<usize>,
    until: Instant,
    ticks: Cell<usize>,
    spent: Cell<bool>,
    cancel: Cancel,
}

impl Budget {
    pub fn new() -> Self {
        Self::until(Instant::now() + TIME)
    }
    /// One that ends once `cancel` says so, too.
    pub fn unless(self, cancel: &Cancel) -> Self {
        Self {
            cancel: cancel.clone(),
            ..self
        }
    }
    pub(in crate::manage) fn until(until: Instant) -> Self {
        Self {
            steps: Cell::new(STEPS),
            read: Cell::new(READ),
            held: Cell::new(HELD),
            until,
            ticks: Cell::new(0),
            spent: Cell::new(false),
            cancel: Cancel::default(),
        }
    }
    /// A larger one for as long as `time`: for the EU's lists, and where
    /// someone asked and waits.
    pub fn lasting(time: Duration) -> Self {
        Self {
            steps: Cell::new(4 * STEPS),
            held: Cell::new(4 * HELD),
            until: Instant::now() + time,
            ..Self::new()
        }
    }
    #[cfg(test)]
    pub fn of(steps: usize, read: usize) -> Self {
        Self {
            steps: Cell::new(steps),
            read: Cell::new(read),
            ..Self::new()
        }
    }
    /// The bytes that may still be gone over.
    #[cfg(test)]
    pub fn unread(&self) -> usize {
        self.read.get()
    }

    /// Whether some of it ran out: what was read since means nothing.
    pub fn spent(&self) -> bool {
        self.spent.get()
    }
    /// The bytes that may still be kept.
    pub fn room(&self) -> usize {
        self.held.get()
    }
    pub fn step(&self) -> Option<()> {
        self.take(&self.steps, 1)
    }
    pub fn read(&self, bytes: usize) -> Option<()> {
        self.take(&self.read, bytes)
    }
    pub fn hold(&self, bytes: usize) -> Option<()> {
        self.take(&self.held, bytes)
    }
    /// Gives back what was held and is dropped.
    pub fn release(&self, bytes: usize) {
        self.held
            .set(self.held.get().saturating_add(bytes).min(4 * HELD));
    }
    /// `hold`, for a certificate or a revocation list about to be parsed.
    pub fn parse(&self, bytes: usize) -> Option<()> {
        self.clock()?;
        self.hold(bytes.saturating_mul(PARSED))
    }
    /// Looks at the clock now, before something long.
    pub fn clock(&self) -> Option<()> {
        if self.cancel.cancelled() || Instant::now() >= self.until {
            self.spent.set(true);
        }
        (!self.spent.get()).then_some(())
    }
    /// `items`, a step for each, up to where the budget ends.
    pub fn each<T>(&self, items: impl IntoIterator<Item = T>) -> impl Iterator<Item = T> {
        items.into_iter().take_while(|_| self.step().is_some())
    }

    fn take(&self, from: &Cell<usize>, amount: usize) -> Option<()> {
        if self.spent.get() {
            return None;
        }
        match from.get().checked_sub(amount) {
            Some(left) => from.set(left),
            None => {
                self.spent.set(true);
                return None;
            }
        }
        // Long reads count for more, so the clock is seen in time.
        let ticks = self.ticks.get() + 1 + (amount >> 12);
        if ticks < TICKS {
            self.ticks.set(ticks);
            return Some(());
        }
        self.ticks.set(0);
        self.clock()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn once_spent_nothing_more_is_given() {
        let budget = Budget::of(10, 100);
        assert_eq!(budget.each(0..5).count(), 5);
        assert!(budget.read(100).is_some() && !budget.spent());
        assert!(budget.read(1).is_none() && budget.spent());
        assert!(budget.step().is_none() && budget.hold(0).is_none());
        assert_eq!(budget.each(0..5).count(), 0);
        let late = Budget::until(Instant::now());
        assert!(late.clock().is_none() && late.step().is_none());
        let cancel = Cancel::default();
        let unwanted = Budget::new().unless(&cancel);
        assert!(unwanted.clock().is_some());
        cancel.cancel();
        assert!(unwanted.each(0..10_000).count() < TICKS);
        // The clock is seen without being asked for.
        let late = Budget::until(Instant::now());
        assert!(late.each(0..10_000).count() < TICKS);
    }
}
