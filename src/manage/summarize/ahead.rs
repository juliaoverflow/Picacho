//! Summaries written ahead of time, as mail arrives: a new thread, or a
//! thread with a new message, is summarized before anyone opens it, and
//! the reader shows the kept summary at once.
//!
//! Who does it: the background monitor (on a desktop once the windows
//! close, Android's mail service), on a thread of its own; a phone's moment
//! of background work (`background::check_once`: iOS gives seconds), a
//! couple of threads at most after the inbox checks; and the window, after
//! each inbox check, off its thread and giving way to a summary the person
//! asks for. On with summaries, unless turned off
//! (`ARRIVALS_PREFERENCE`); never with a service that isn't ready: nothing
//! is downloaded for it.
//!
//! The work is small and resumable. Arriving mail is only noted (`note`):
//! its thread's messages, by store id, in the store's `summary_queue`
//! (bounded, newest first, kept across launches and passes; a thread
//! noted again with a new message waits as it is now). Writing (`work`)
//! takes the newest first, a few at a time (`Limit`), checking `cancel`
//! between threads and at every step of the model; a long thread's chunks
//! are kept as they are written (`summarize::resumable`), so a pass cut
//! short goes on from the next chunk the next time. A thread leaves the
//! queue once summarized (or found kept), too short to summarize, gone, a
//! week old, or failed `MAX_TRIES` times.
//!
//! Each thread is summarized on its own, as in the reader, and read the
//! reader's way (`sources`): the same messages (`conversation`, then
//! `sources::thread_reads`), the same text, so the summary is the one the
//! reader looks for. A thread of one message is summarized as a message.
//! Mail filed in Spam or Trash isn't summarized. Mail encrypted end to end
//! is summarized only where this process already decrypted it (otherwise
//! once opened); encrypted mail's summaries stay in memory
//! (`summarize::memory_only`), never on disk, so a desktop's background
//! process, which quits when a window opens, leaves encrypted mail to the
//! reader (`Limit::memory`).
use super::sources::{self, Reading};
use super::text::{self, Prepared};
use super::{Summary, cache::Subject};
use crate::manage::backend::Backend;
use crate::manage::conversation::conversation;
use crate::manage::model::{Account, Folder, Mail};
use crate::manage::store::{QueuedSummary, Store};
use anyhow::Result;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};

/// Preference: summaries are written as mail arrives (on, with summaries,
/// unless "false").
pub const ARRIVALS_PREFERENCE: &str = "summarize_arrivals";
/// Failures to summarize a thread before it is given up on (it is
/// summarized once opened).
pub const MAX_TRIES: u32 = 3;
/// A thread waiting longer than this is given up on, in milliseconds: a
/// week.
const STALE_MS: i64 = 7 * 86_400_000;
/// Threads noted from one check at most: the newest.
const NOTED: usize = 16;

/// Whether summaries are written as mail arrives: summaries on, and this
/// not turned off.
pub fn enabled(store: &Store) -> bool {
    super::enabled(store) && store.preference(ARRIVALS_PREFERENCE).as_deref() != Some("false")
}

/// Keeps `on` as whether summaries are written as mail arrives; turned
/// off, the threads waiting go.
pub fn set_enabled(store: &Store, on: bool) -> Result<()> {
    store.set_preference(ARRIVALS_PREFERENCE, if on { "true" } else { "false" })?;
    if !on {
        store.forget_summary_queue()?;
    }
    Ok(())
}

/// How much one pass writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limit {
    /// Summaries written (by a model, not found kept) at most.
    pub summaries: usize,
    /// Whether a message's text not here yet is downloaded, as opening it
    /// would.
    pub fetch: bool,
    /// Whether summaries kept in memory only (encrypted mail's) are worth
    /// writing: not where this process ends before anyone reads them (a
    /// desktop's background process, which quits when a window opens).
    pub memory: bool,
}

impl Limit {
    /// A phone's moment of background work (iOS gives seconds): two
    /// threads at most, after the inbox checks.
    pub const BRIEF: Limit = Limit {
        summaries: 2,
        fetch: true,
        memory: true,
    };
    /// The window's: a few threads a pass (it runs the next pass if more
    /// wait).
    pub const STEADY: Limit = Limit {
        summaries: 8,
        fetch: true,
        memory: true,
    };
    /// The background monitor's: `STEADY`'s, but on a desktop, whose
    /// background is a process of its own that quits when a window opens,
    /// encrypted mail is left to the reader.
    pub const MONITOR: Limit = Limit {
        memory: cfg!(any(target_os = "android", target_os = "ios")),
        ..Limit::STEADY
    };
}

/// What a pass came to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Worked {
    /// Summaries written (by a model) and kept.
    pub written: usize,
    /// Threads taken off the queue (written, found kept, too short, gone).
    pub settled: usize,
    /// The pass was stopped (`cancel`); the thread being written waits,
    /// its chunks written so far kept.
    pub stopped: bool,
    /// Threads still waiting that this pass didn't look at (the limit was
    /// reached).
    pub more: bool,
}

/// A thread's identity in the queue, from its messages: its account and
/// the server's thread id, else its first message's Message-ID (or store
/// id), as `cache::Subject::thread` names it.
pub fn thread_key(mails: &[&Mail]) -> Option<String> {
    let first = mails.iter().min_by_key(|m| m.date)?;
    let id = match mails.iter().map(|m| m.thread_id()).find(|t| !t.is_empty()) {
        Some(thread) => format!("t:{thread}"),
        None if !first.message_id.trim().is_empty() => format!("m:{}", first.message_id.trim()),
        None => format!("id:{}", first.id),
    };
    Some(format!("{}\n{id}", first.account))
}

/// Notes the threads of `arrived` (new mail of `account`'s inbox) as
/// waiting to be summarized, each as it is among `listed` (what the check
/// listed, `arrived` among it): its messages, oldest first, those a
/// summary reads (`sources::thread_reads`). The newest `NOTED` threads at
/// most. Only the store is written: no mail is read. How many were noted.
pub fn note(
    store: &Store,
    account: &Account,
    arrived: &[&Mail],
    listed: &[impl crate::manage::model::Listing],
) -> usize {
    if arrived.is_empty() || !enabled(store) {
        return 0;
    }
    let mut arrived: Vec<&Mail> = arrived
        .iter()
        .copied()
        .filter(|m| m.account == account.id && !m.pending)
        .collect();
    // Newest first, so the newest threads are the ones noted.
    arrived.sort_by_key(|m| std::cmp::Reverse(m.date));
    let mut threads: Vec<(String, Vec<String>)> = Vec::new();
    let mut taken: HashSet<&str> = HashSet::new();
    // Conversations split or merged by hand are summarized as shown.
    let overrides = crate::manage::threading::ThreadOverrides::load(store);
    for m in arrived {
        if threads.len() >= NOTED {
            break;
        }
        if taken.contains(m.id.as_str()) {
            continue;
        }
        let mut members: Vec<&Mail> = conversation(listed, m, &overrides)
            .into_iter()
            .map(|i| &*listed[i])
            .collect();
        if !members.iter().any(|x| x.id == m.id) {
            members.push(m);
            members.sort_by_key(|x| x.date);
        }
        taken.extend(members.iter().map(|x| x.id.as_str()));
        let Some(key) = thread_key(&members) else {
            continue;
        };
        if threads.iter().any(|(k, _)| *k == key) {
            continue;
        }
        let ids = sources::thread_reads(members.into_iter().map(|x| x.id.clone()).collect());
        threads.push((key, ids));
    }
    let now = chrono::Utc::now().timestamp_millis();
    let count = threads.len();
    // Oldest first, so the newest thread is noted last and taken first.
    for (n, (key, ids)) in threads.into_iter().rev().enumerate() {
        if let Err(e) = store.queue_summary(&key, &account.id, &ids, now + n as i64) {
            eprintln!("Picacho: couldn't note a thread to summarize: {e:#}");
        }
    }
    count
}

/// Whether any thread waits to be summarized (while summaries as mail
/// arrives are on).
pub fn waiting(store: &Store) -> bool {
    enabled(store) && store.queued_summaries().is_ok_and(|q| !q.is_empty())
}

/// Writes the summaries of threads waiting, newest first, up to `limit`,
/// with the first service ready in the reader's language. Stops between
/// threads, and the model at its next step, once `cancel` is raised; the
/// thread being written waits for the next pass. Does nothing while
/// summaries as mail arrives are off (forgetting what waited), or while
/// no service is ready (nothing is downloaded). Blocks for as long as the
/// model takes: off the window's thread.
pub fn work(b: &Backend, limit: Limit, cancel: &AtomicBool) -> Worked {
    let store = &b.store;
    if !enabled(store) {
        // Turned off where nothing forgot them (Local AI's switch).
        if store.queued_summaries().is_ok_and(|q| !q.is_empty())
            && let Err(e) = store.forget_summary_queue()
        {
            eprintln!("Picacho: couldn't forget the threads to summarize: {e:#}");
        }
        return Worked::default();
    }
    // Nothing waiting (most checks): the system isn't asked what it has.
    if store.queued_summaries().is_ok_and(|q| q.is_empty())
        || super::ready(store, &super::language(store)).is_empty()
    {
        return Worked::default();
    }
    drain(
        b,
        limit,
        cancel,
        |subject, prepared, memory_only, cancel| {
            super::summarize(store, subject, prepared, memory_only, cancel)
        },
    )
}

/// A thread waiting, as read to be summarized.
enum Read {
    /// Its subject and text, and whether its summary stays in memory.
    Ready(Subject, Prepared, bool),
    /// Not to be summarized: too short, gone, or all in Spam or Trash.
    Settled,
    /// A message's text isn't here (not downloaded, offline, or encrypted
    /// end to end and not opened yet): tried again later.
    Later,
}

/// `work`'s queue, with `write` writing each summary (`summarize`, or a
/// stand-in in tests).
pub(crate) fn drain(
    b: &Backend,
    limit: Limit,
    cancel: &AtomicBool,
    mut write: impl FnMut(&Subject, &Prepared, bool, &AtomicBool) -> Result<Summary>,
) -> Worked {
    let store = &b.store;
    let mut worked = Worked::default();
    let accounts = store.accounts().unwrap_or_default();
    let mut zero_access: HashMap<String, bool> = HashMap::new();
    let mut looked: HashSet<String> = HashSet::new();
    loop {
        if cancel.load(Ordering::Relaxed) {
            worked.stopped = true;
            return worked;
        }
        // Read again each time: the window or a check may have noted more.
        let queue = match store.queued_summaries() {
            Ok(queue) => queue,
            Err(e) => {
                eprintln!("Picacho: couldn't read the threads to summarize: {e:#}");
                return worked;
            }
        };
        let Some(next) = queue.into_iter().find(|q| !looked.contains(&q.key)) else {
            return worked;
        };
        if worked.written >= limit.summaries {
            worked.more = true;
            return worked;
        }
        looked.insert(next.key.clone());
        let settle = |worked: &mut Worked| {
            worked.settled += 1;
            if let Err(e) = store.unqueue_summary(&next.key, next.noted) {
                eprintln!("Picacho: couldn't settle a thread to summarize: {e:#}");
            }
        };
        let fail = || {
            if let Err(e) = store.summary_failed(&next.key, next.noted, MAX_TRIES) {
                eprintln!("Picacho: couldn't note a summary's failure: {e:#}");
            }
        };
        let stale = chrono::Utc::now().timestamp_millis() - next.noted > STALE_MS;
        let Some(account) = accounts.iter().find(|a| a.id == next.account) else {
            settle(&mut worked);
            continue;
        };
        if stale {
            settle(&mut worked);
            continue;
        }
        let zero = *zero_access
            .entry(account.id.clone())
            .or_insert_with(|| sources::zero_access(b, account));
        match read(b, account, &next, zero, limit.fetch, cancel) {
            Read::Settled => settle(&mut worked),
            Read::Later => {
                if cancel.load(Ordering::Relaxed) {
                    worked.stopped = true;
                    return worked;
                }
                fail();
            }
            // Encrypted mail, where this process ends before its summary
            // would be read: summarized when opened.
            Read::Ready(_, _, true) if !limit.memory => settle(&mut worked),
            Read::Ready(subject, prepared, memory_only) => {
                match write(&subject, &prepared, memory_only, cancel) {
                    Ok(summary) => {
                        if !summary.kept {
                            worked.written += 1;
                        }
                        settle(&mut worked);
                    }
                    Err(e) if super::stopped(&e) => {
                        worked.stopped = true;
                        return worked;
                    }
                    Err(e) => {
                        eprintln!("Picacho: couldn't summarize a thread ahead of time: {e:#}");
                        fail();
                    }
                }
            }
        }
    }
}

/// Thread `q` of `account` read to be summarized: its messages as saved
/// here (those in Spam or Trash left out), each with its text
/// (`sources::readable`, downloaded where `fetch`, never decrypted end to
/// end), then its subject and prepared text.
fn read(
    b: &Backend,
    account: &Account,
    q: &QueuedSummary,
    zero_access: bool,
    fetch: bool,
    cancel: &AtomicBool,
) -> Read {
    let mut mails: Vec<Mail> = Vec::with_capacity(q.ids.len());
    for id in &q.ids {
        match b.store.message(id) {
            Ok(Some(m)) if m.account == account.id => {
                if !matches!(m.folder, Folder::Junk | Folder::Trash) {
                    mails.push(m);
                }
            }
            Ok(_) => {}
            Err(_) => return Read::Later,
        }
    }
    if mails.is_empty() {
        return Read::Settled;
    }
    let mut memory_only = false;
    let mut readable = Vec::with_capacity(mails.len());
    for m in mails {
        if cancel.load(Ordering::Relaxed) {
            return Read::Later;
        }
        let m = sources::readable(b, m, Some(account), Reading::Ahead { fetch });
        if !sources::has_text(&m) {
            return Read::Later;
        }
        memory_only |= sources::keep_in_memory(b, &m, zero_access);
        readable.push(m);
    }
    let found = if let [only] = readable.as_slice() {
        text::message(only).map(|p| (Subject::message(only), p))
    } else {
        text::thread(&readable).and_then(|p| Some((Subject::thread(&readable)?, p)))
    };
    match found {
        Some((subject, prepared)) => Read::Ready(subject, prepared, memory_only),
        None => Read::Settled,
    }
}

#[cfg(test)]
#[path = "ahead_tests.rs"]
mod tests;
