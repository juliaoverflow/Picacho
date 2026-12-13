//! How far a long request has got, told ahead of its answer on a session
//! (`display::instance`'s persistent connections): that it started, that
//! it is still being worked on, and for a check (`Request::Sync`) each
//! account as it is done.
//!
//! A `Report` is called from wherever the work happens, the window's
//! thread included, so it must never block: the socket's queues it, and
//! drops it when the connection is behind (progress is a hint; the answer
//! is never dropped).
//!
//! A request may also be cancelled (`Cancel`: the program asked to, or
//! went away). Cancelling is cooperative and never undoes anything: one
//! not started yet isn't done (`Failure::Cancelled`), a check stops
//! between accounts, and a change already under way finishes, its answer
//! sent as ever. A handler hears both through its `Watch`.
use super::AccountSync;
use serde::{Deserialize, Serialize};
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicU32, Ordering},
};

/// The longest a program may wait for an answer, in seconds (`picacho
/// sync --timeout`, a session request's `timeout`).
pub const MAX_TIMEOUT_SECS: u64 = 60 * 60;

/// What a progress frame tells.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    /// A worker took the request: it is being done now.
    Started,
    /// Still being done (sent every few seconds while it runs).
    Working,
    /// One more account of a check was done (`Progress::account`).
    Account,
    /// A stage a newer Picacho tells, read as such.
    #[serde(other)]
    Other,
}

/// A step of a request being answered.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Progress {
    pub stage: Stage,
    /// Since the request was taken, in milliseconds.
    #[serde(default)]
    pub elapsed_ms: u64,
    /// Steps done so far (accounts checked), with `total`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub done: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total: Option<u32>,
    /// The account just checked, and what came of it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<AccountSync>,
}

impl Progress {
    /// A step that tells only `stage`.
    pub fn at(stage: Stage) -> Self {
        Self {
            stage,
            elapsed_ms: 0,
            done: None,
            total: None,
            account: None,
        }
    }

    /// Account `done` of `total` checked, as `account` says.
    pub fn account(done: u32, total: u32, account: AccountSync) -> Self {
        Self {
            done: Some(done),
            total: Some(total),
            account: Some(account),
            ..Self::at(Stage::Account)
        }
    }
}

/// Where a request's steps go; never blocks.
pub type Report = Arc<dyn Fn(Progress) + Send + Sync>;

/// Where a check's accounts go as each is done; never blocks.
pub type OnAccount = Arc<dyn Fn(AccountSync) + Send + Sync>;

/// Whether a request was cancelled; shared by whoever cancels it and
/// whatever does it.
#[derive(Clone, Debug, Default)]
pub struct Cancel(Arc<AtomicBool>);

impl Cancel {
    pub fn new() -> Self {
        Self::default()
    }

    /// Asks for it to stop where it safely can.
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Release);
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }

    /// The flag itself, for work that stops when it's raised.
    pub fn flag(&self) -> &AtomicBool {
        &self.0
    }
}

/// What a request being answered is watched by: where its steps go, and
/// whether it was cancelled.
#[derive(Clone)]
pub struct Watch {
    report: Report,
    cancel: Cancel,
}

impl Watch {
    pub fn new(report: Report, cancel: Cancel) -> Self {
        Self { report, cancel }
    }

    /// Nobody hears its steps, and nothing cancels it (a request asked on
    /// a connection of its own).
    pub fn unwatched() -> Self {
        Self::new(unreported(), Cancel::new())
    }

    /// Where its steps go.
    pub fn report(&self) -> &Report {
        &self.report
    }

    /// Tells a step.
    pub fn tell(&self, progress: Progress) {
        (self.report)(progress);
    }

    pub fn cancel(&self) -> &Cancel {
        &self.cancel
    }

    pub fn cancelled(&self) -> bool {
        self.cancel.is_cancelled()
    }
}

/// A `Report` that tells nobody (a request asked on a connection of its
/// own, which reads only the answer).
pub fn unreported() -> Report {
    Arc::new(|_| {})
}

/// Each account `report` is told of as a step of `total`, counted as they
/// come (a count past `total`, an account the host added, says `total`).
pub fn counting(report: &Report, total: usize) -> OnAccount {
    let report = report.clone();
    let total = u32::try_from(total).unwrap_or(u32::MAX);
    let done = AtomicU32::new(0);
    Arc::new(move |account| {
        let n = done.fetch_add(1, Ordering::AcqRel).saturating_add(1);
        report(Progress::account(n.min(total), total, account));
    })
}

#[cfg(test)]
#[path = "progress_tests.rs"]
mod tests;
