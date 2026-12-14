//! Summarizing mail in the reader, and Settings → Local AI → Summaries.
//!
//! Off by default. Once on, the reader offers to summarize the open
//! message (Summarize, where it's long enough to be worth it) and its
//! conversation (Catch Me Up, where it has more than one message), in a
//! banner beside the translation banner; a summary kept from before shows
//! at once. What comes back is shown labelled as a summary, with who wrote
//! it, as plain text: `manage::summarize` has already taken out links,
//! addresses and markup, and nothing here makes any of it act.
//!
//! Who summarizes, what the model reads and what is kept are
//! `manage::summarize`'s. Summaries are written off the window's thread,
//! one at a time, and can be stopped (`Working`'s flag, which the model
//! checks at every step); a summary started while another is written stops
//! that one. Encrypted mail (an encrypted Pinal or Proton mailbox, OpenPGP,
//! S/MIME) is summarized in memory only (`sources::keep_in_memory`).
//! Picacho's own model is downloaded only when asked for, from the banner
//! or Settings.
//!
//! Summaries are also written as mail arrives (`summarize::ahead`): each
//! inbox check notes its new threads and threads with a new message
//! (`summarize_arrivals`), and the window writes their summaries off its
//! thread, a few at a time (`run_ahead`), stopping for any summary the
//! person asks for and going on once it's written. The reader then finds
//! them kept: a message's, or its conversation's (`check`). After a pass,
//! the daily digest's lines of what's summarized are written ahead of its
//! time (`digest::warm`), stopped as the pass is.
//!
//! Settings → Local AI → Summaries also keeps the digest's schedules
//! (`summaries_group`): a time, an inbox and a period each
//! (`digest::Schedule`); the digest's page is `digest.rs`.
use super::*;
use crate::manage::local_ai;
use crate::manage::summarize::digest::{self, Period, Schedule};
use crate::manage::summarize::sources::{self, Reading, has_text, keep_in_memory};
use crate::manage::summarize::{self, Kind, Plan, Service, Stopped, ahead, cache::Subject, text};
use crate::manage::translate::detect;
use chrono::NaiveTime;
use std::sync::atomic::{AtomicBool, AtomicU64};

/// Messages whose summary state is kept; cleared past this many.
const KEPT: usize = 500;
/// The daily digest's times offered, minutes apart.
const DIGEST_STEP: u32 = 30;

/// What Settings → Local AI → Summaries and the reader do.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum SummaryAction {
    /// Summarizes this message.
    Message(String),
    /// Summarizes this message's conversation (Catch Me Up).
    Thread(String),
    /// Stops the summary of this message (or its conversation) being
    /// written.
    Stop(String),
    /// Hides this message's summary (it is kept, and shown again at once).
    Hide(String),
    /// Downloads Picacho's own model; then writes this message's summary
    /// where one waited for it.
    Download(Option<String>),
    /// Deletes Picacho's own model.
    Delete,
    /// Turns summaries on, or off (forgetting them and deleting the model).
    SetOn(bool),
    /// Puts Picacho's own model before the system's (or after).
    SetLocalFirst(bool),
    /// Writes summaries as mail arrives (or stops, forgetting the threads
    /// waiting).
    SetArrivals(bool),
    /// Opens the menu of times a digest's schedule (by its place among
    /// every inbox's) can be written at.
    DigestTimeMenu(usize),
    /// Writes a schedule's digest at this many minutes past midnight.
    SetDigestTime(usize, u32),
    /// Opens the menu of periods a schedule's digest can tell of.
    DigestPeriodMenu(usize),
    SetDigestPeriod(usize, Period),
    /// Adds a time a digest of this inbox (an account's id, or "" for
    /// every inbox) is written at: from its Summary.
    AddDigestTime(String),
    /// Stops writing digests at this time (its place among every inbox's).
    RemoveDigestTime(usize),
    /// Writes a schedule's digest on a day of the week (its bit in
    /// `Schedule::days`), or stops; it keeps one day at least.
    ToggleDigestDay(usize, u8),
}

/// A message's summary, as the reader shows it.
#[derive(Clone, Debug)]
pub(super) enum State {
    /// Whether it's long enough, and whether a summary was kept, is being
    /// found out.
    Checking,
    /// Nothing written: Summarize and Catch Me Up are offered.
    Offered,
    /// Being written; raising `cancel` stops it.
    Working {
        kind: Kind,
        cancel: Arc<AtomicBool>,
    },
    /// Written by `service` (now, or kept from before): display text.
    Done {
        kind: Kind,
        text: Rc<String>,
        service: Service,
    },
    /// Too short to be worth summarizing.
    Short {
        kind: Kind,
    },
    /// Picacho's own model would write it, once downloaded.
    Download {
        kind: Kind,
        language: String,
    },
    /// That model downloading; the summary is written once it's here.
    Downloading {
        kind: Kind,
    },
    Failed {
        kind: Kind,
        error: String,
    },
    /// Nothing here writes the reader's language.
    Unavailable {
        language: String,
    },
}

/// A message as the reader shows it: whether the message alone is long enough to
/// summarize, and its summary's state.
#[derive(Clone, Debug)]
pub(super) struct Shown {
    pub(super) long: bool,
    pub(super) state: State,
}

/// Who summarizes, as Settings shows it: the services tried, in order, and
/// the first that can now (or the download that would).
#[derive(Clone, Debug)]
pub(super) struct Planned {
    pub(super) services: Vec<Service>,
    pub(super) plan: Plan,
    pub(super) language: String,
}

/// Summaries' state in the app.
#[derive(Default)]
pub(super) struct Summarizing {
    /// Settings' switch (and Local AI's).
    pub(super) on: bool,
    /// Picacho's own model comes first.
    pub(super) local_first: bool,
    /// Summaries are written as mail arrives (`summarize::ahead`).
    pub(super) arrivals: bool,
    /// The pass writing them (`run_ahead`), while one runs: raising it
    /// stops it.
    pub(super) ahead: Option<Arc<AtomicBool>>,
    /// A daily digest is written for some inbox, and when
    /// (`digest::schedules`: every inbox's, each Summary showing its own).
    pub(super) digest: bool,
    pub(super) schedules: Vec<Schedule>,
    pub(super) messages: HashMap<String, Shown>,
    /// Bytes of Picacho's own model downloaded so far.
    pub(super) received: Arc<AtomicU64>,
    /// Picacho's own model is downloading.
    pub(super) downloading: bool,
    /// Why the last download or deletion from Settings failed.
    pub(super) error: Option<String>,
    /// Who summarizes, as last asked (off the window's thread).
    pub(super) planned: Option<Planned>,
    /// Who summarizes is being asked.
    planning: bool,
}

impl Summarizing {
    pub(super) fn new(store: &Store) -> Self {
        Self {
            on: summarize::enabled(store),
            local_first: summarize::local_first(store),
            arrivals: ahead::enabled(store),
            digest: summarize::digest_enabled(store),
            schedules: active_schedules(store),
            ..Default::default()
        }
    }

    /// Stops the pass writing summaries of arriving mail, if one runs (the
    /// thread it was writing waits for the next, its chunks kept).
    pub(super) fn pause_ahead(&mut self) {
        if let Some(cancel) = self.ahead.take() {
            cancel.store(true, Ordering::Relaxed);
        }
    }
}

/// When digests are written, while they are: none while the digest is off
/// (schedules kept from when it was turned off aren't shown or used).
fn active_schedules(store: &Store) -> Vec<Schedule> {
    if summarize::digest_enabled(store) {
        digest::schedules(store)
    } else {
        Vec::new()
    }
}

/// What a summary job came to.
enum Outcome {
    Done(summarize::Summary),
    Short,
    /// Picacho's own model would write it, once downloaded.
    Download(String),
    /// Nothing here writes this language.
    Unavailable(String),
}

/// A message a summary reads, as the window has it: its account (to
/// download its text where it isn't here yet) and whether its mailbox
/// keeps mail encrypted at the provider.
struct Source {
    mail: Mail,
    account: Option<Account>,
    zero_access: bool,
}

/// Whether Picacho's own model would write summaries in `language` once
/// downloaded.
fn needs_download(store: &Store, language: &str) -> bool {
    cfg!(feature = "qwen3")
        && summarize::local_supports(language)
        && !local_ai::SUMMARIES.is_installed(store)
}

/// A summary of `sources` (one message, or a conversation's), written off
/// the window's thread: who can, the mail's text, then `summarize`. Ends
/// with `Stopped` once `cancel` is raised.
fn run(b: &Backend, kind: Kind, sources: Vec<Source>, cancel: &AtomicBool) -> Result<Outcome> {
    let store = &b.store;
    let language = summarize::language(store);
    match summarize::plan(store, &language) {
        Plan::Ready(_) => {}
        Plan::Download(_) => return Ok(Outcome::Download(language)),
        Plan::Unavailable => return Ok(Outcome::Unavailable(language)),
    }
    let mut mails = Vec::with_capacity(sources.len());
    let mut memory_only = false;
    for source in sources {
        if cancel.load(Ordering::Relaxed) {
            return Err(Stopped.into());
        }
        let mail = sources::readable(b, source.mail, source.account.as_ref(), Reading::Asked);
        memory_only |= keep_in_memory(b, &mail, source.zero_access);
        mails.push(mail);
    }
    let found = match kind {
        Kind::Thread => Subject::thread(&mails).zip(text::thread(&mails)),
        Kind::Message | Kind::Digest => mails
            .first()
            .and_then(|m| Some(Subject::message(m)).zip(text::message(m))),
    };
    let Some((subject, prepared)) = found else {
        return Ok(Outcome::Short);
    };
    match summarize::summarize(store, &subject, &prepared, memory_only, cancel) {
        Ok(summary) => {
            // Turned off meanwhile: what it kept goes too.
            if !summarize::enabled(store) {
                let _ = summarize::cache::forget(store);
                return Err(Stopped.into());
            }
            Ok(Outcome::Done(summary))
        }
        // The system's model writes the language but not this mail (Gemini
        // Nano, mail in another language): Qwen3 would.
        Err(e) if !summarize::stopped(&e) && needs_download(store, &language) => {
            Ok(Outcome::Download(language))
        }
        Err(e) => Err(e),
    }
}

/// Whether `m`, open in the reader, is long enough to summarize, and the
/// summary kept of it if any: the message's, else that of its
/// conversation (`thread`, Catch Me Up's messages, where it has more than
/// one), as summaries written as mail arrives leave them. Off the window's
/// thread.
fn check(
    b: &Backend,
    m: &Mail,
    zero_access: bool,
    thread: Vec<Source>,
) -> (bool, Option<(Kind, summarize::Summary)>) {
    let long = match text::message(m) {
        Some(prepared) => {
            let memory_only = keep_in_memory(b, m, zero_access);
            let subject = Subject::message(m);
            if let Some(summary) = summarize::kept(&b.store, &subject, &prepared, memory_only) {
                return (true, Some((Kind::Message, summary)));
            }
            true
        }
        None => false,
    };
    let kept = (thread.len() > 1)
        .then(|| kept_thread(b, thread))
        .flatten()
        .map(|summary| (Kind::Thread, summary));
    (long, kept)
}

/// The summary kept of a conversation, read as Catch Me Up reads it but
/// with nothing downloaded or decrypted: none where a message's text isn't
/// here. Its messages are read only where one may be kept
/// (`summarize::may_be_kept`, by the keys alone).
fn kept_thread(b: &Backend, thread: Vec<Source>) -> Option<summarize::Summary> {
    let listed: Vec<&Mail> = thread.iter().map(|s| &s.mail).collect();
    if !summarize::may_be_kept(&b.store, &Subject::thread_of(&listed)?) {
        return None;
    }
    let mut mails = Vec::with_capacity(thread.len());
    let mut memory_only = false;
    for source in thread {
        let reading = Reading::Ahead { fetch: false };
        let m = sources::readable(b, source.mail, source.account.as_ref(), reading);
        if !has_text(&m) {
            return None;
        }
        memory_only |= keep_in_memory(b, &m, source.zero_access);
        mails.push(m);
    }
    let subject = Subject::thread(&mails)?;
    let prepared = text::thread(&mails)?;
    summarize::kept(&b.store, &subject, &prepared, memory_only)
}

/// `job` off the window's thread, then `done` with what it came to, as
/// `MailApp::task` does, without counting as the window being busy (a
/// summary takes minutes on a slow computer).
pub(super) fn off_thread<T: Send + 'static>(
    app: &MailApp,
    cx: &mut Context<MailApp>,
    job: impl FnOnce(Arc<Backend>) -> Result<T> + Send + 'static,
    done: impl FnOnce(&mut MailApp, Result<T>, &mut Context<MailApp>) + 'static,
) {
    let backend = app.backend.clone();
    cx.spawn(async move |this, cx| {
        let result = cx
            .background_executor()
            .spawn(async move {
                // A panic is reported as the job's error.
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| job(backend)))
                    .unwrap_or_else(|_| {
                        Err(anyhow::anyhow!(t!(
                            "ui-something-went-wrong-while-doing-this"
                        )))
                    })
            })
            .await;
        let _ = this.update(cx, |this, cx| {
            done(this, result, cx);
            cx.notify();
        });
    })
    .detach();
}

/// `time` as the language shown writes a time of day.
pub(super) fn time_label(time: NaiveTime) -> String {
    use crate::i18n::dates::Local as _;
    chrono::NaiveDate::default()
        .and_time(time)
        .local(t!("dates-time"))
}

impl MailApp {
    pub(super) fn summary_action(
        &mut self,
        action: SummaryAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            SummaryAction::Message(id) => self.start_summary(id, Kind::Message, w, cx),
            SummaryAction::Thread(id) => self.start_summary(id, Kind::Thread, w, cx),
            SummaryAction::Stop(id) => self.stop_summary(&id, cx),
            SummaryAction::Hide(id) => {
                if let Some(entry) = self.summarizing.messages.get_mut(&id) {
                    entry.state = State::Offered;
                }
            }
            SummaryAction::Download(id) => self.download_summary_model(id, cx),
            SummaryAction::Delete => self.delete_summary_model(cx),
            SummaryAction::SetOn(on) => self.set_summaries(on, cx),
            SummaryAction::SetLocalFirst(on) => {
                self.summarizing.local_first = on;
                self.backend.store.set_preference_soon(
                    summarize::LOCAL_FIRST_PREFERENCE,
                    if on { "true" } else { "false" },
                );
                self.replan_summaries(cx);
            }
            SummaryAction::SetArrivals(on) => self.set_arrivals(on, cx),
            SummaryAction::DigestTimeMenu(at) => self.digest_time_menu(at, w, cx),
            SummaryAction::SetDigestTime(at, minutes) => {
                if minutes >= 24 * 60 {
                    return;
                }
                self.edit_schedule(at, |s| s.minutes = minutes as u16);
            }
            SummaryAction::DigestPeriodMenu(at) => self.digest_period_menu(at, w, cx),
            SummaryAction::SetDigestPeriod(at, period) => {
                self.edit_schedule(at, |s| s.period = period)
            }
            SummaryAction::AddDigestTime(scope) => {
                if !self.summarizing.on
                    || (!scope.is_empty() && !self.accounts.iter().any(|a| a.id == scope))
                {
                    return;
                }
                let list = &self.summarizing.schedules;
                let its: Vec<&Schedule> = list.iter().filter(|s| s.scope == scope).collect();
                if its.len() >= digest::MAX_SCHEDULES || list.len() >= digest::MAX_ALL_SCHEDULES {
                    return;
                }
                let of = |minutes: u16| Schedule {
                    scope: scope.clone(),
                    ..Schedule::at(minutes)
                };
                // The first of 7:00 and 18:00 not set yet, else an hour
                // after the last.
                let next = [7 * 60, 18 * 60]
                    .into_iter()
                    .map(of)
                    .find(|s| !its.contains(&s))
                    .unwrap_or_else(|| {
                        let last = its.last().map_or(7 * 60, |s| s.minutes);
                        of((last + 60) % (24 * 60))
                    });
                let mut list = list.clone();
                list.push(next);
                self.save_schedules(list);
            }
            SummaryAction::ToggleDigestDay(at, bit) => {
                if bit & digest::EVERY_DAY == 0 || bit.count_ones() != 1 {
                    return;
                }
                self.edit_schedule(at, |s| {
                    let days = s.days ^ bit;
                    if days != 0 {
                        s.days = days;
                    }
                });
            }
            SummaryAction::RemoveDigestTime(at) => {
                let mut list = self.summarizing.schedules.clone();
                if at < list.len() {
                    list.remove(at);
                    self.save_schedules(list);
                }
            }
        }
        cx.notify();
    }

    fn set_summary(&mut self, id: &str, state: State) {
        let messages = &mut self.summarizing.messages;
        if messages.len() >= KEPT && !messages.contains_key(id) {
            stop_all(messages);
            messages.clear();
        }
        let long = messages.get(id).is_some_and(|e| e.long);
        messages.insert(id.to_owned(), Shown { long, state });
    }

    /// Finds out, off the window's thread, whether `m` is long enough to
    /// summarize and whether a summary of it was kept (shown at once), the
    /// first time it is shown with summaries on.
    fn check_summary(&mut self, m: &Mail, cx: &mut Context<Self>) {
        if !self.summarizing.on || self.summarizing.messages.contains_key(&m.id) || !has_text(m) {
            return;
        }
        self.set_summary(&m.id, State::Checking);
        let id = m.id.clone();
        let m = m.clone();
        let zero_access = self.keeps_encrypted(&m);
        let thread = self.summary_sources(&id, Kind::Thread).unwrap_or_default();
        off_thread(
            self,
            cx,
            move |b| Ok(check(&b, &m, zero_access, thread)),
            move |this, result, _| {
                let Some(entry) = this.summarizing.messages.get_mut(&id) else {
                    return;
                };
                if !matches!(entry.state, State::Checking) {
                    return;
                }
                let (long, kept) = result.unwrap_or((false, None));
                entry.long = long;
                entry.state = match kept {
                    Some((kind, summary)) => State::Done {
                        kind,
                        text: Rc::new(summary.text),
                        service: summary.service,
                    },
                    None => State::Offered,
                };
            },
        );
    }

    /// Whether `m`'s mailbox keeps its mail encrypted at the provider (an
    /// encrypted Pinal mailbox, Proton).
    pub(super) fn keeps_encrypted(&self, m: &Mail) -> bool {
        self.encrypted.contains(&*m.account)
            || self
                .account_of(m)
                .is_some_and(|a| a.provider == Provider::Proton)
    }

    /// The messages `kind` of summary of message `id` reads: the message,
    /// or its conversation (its first message and the newest).
    fn summary_sources(&self, id: &str, kind: Kind) -> Option<Vec<Source>> {
        let m = self.messages.find(id)?;
        let mails: Vec<&Mail> = match kind {
            Kind::Thread => {
                let rows = self.thread(m);
                sources::thread_reads(
                    self.messages
                        .rows_at(&rows)
                        .into_iter()
                        .flatten()
                        .map(|m| &**m)
                        .collect(),
                )
            }
            Kind::Message | Kind::Digest => vec![m],
        };
        Some(
            mails
                .into_iter()
                .map(|m| Source {
                    mail: m.clone(),
                    account: self.account_of(m),
                    zero_access: self.keeps_encrypted(m),
                })
                .collect(),
        )
    }

    /// Writes the summary of message `id` (or its conversation), opening
    /// the message where it isn't open: off the window's thread, stopping
    /// any other being written.
    fn start_summary(&mut self, id: String, kind: Kind, w: &mut Window, cx: &mut Context<Self>) {
        if !self.summarizing.on {
            return;
        }
        if self.selected.as_deref() != Some(id.as_str()) {
            self.handle(Action::Select(id.clone()), w, cx);
        }
        self.write_summary(id, kind, cx);
    }

    fn write_summary(&mut self, id: String, kind: Kind, cx: &mut Context<Self>) {
        let Some(sources) = self.summary_sources(&id, kind) else {
            return;
        };
        // One at a time: the model runs one anyway, and a summary nobody
        // waits for any more would hold the cores. Summaries of arriving
        // mail wait too, and go on once this one is written.
        stop_all(&mut self.summarizing.messages);
        self.summarizing.pause_ahead();
        let cancel = Arc::new(AtomicBool::new(false));
        self.set_summary(
            &id,
            State::Working {
                kind,
                cancel: cancel.clone(),
            },
        );
        cx.notify();
        let flag = cancel.clone();
        off_thread(
            self,
            cx,
            move |b| run(&b, kind, sources, &flag),
            move |this, result, cx| {
                this.summary_written(&id, kind, &cancel, result);
                // Summaries of arriving mail go on (unless another the
                // person asked for is being written).
                this.run_ahead(cx);
            },
        );
    }

    /// What the summary of message `id` (`kind`) came to, shown where it
    /// is still the one being written (`cancel` its flag).
    fn summary_written(
        &mut self,
        id: &str,
        kind: Kind,
        cancel: &Arc<AtomicBool>,
        result: Result<Outcome>,
    ) {
        let this = self;
        // Stopped, turned off, or another started, meanwhile.
        let current = match this.summarizing.messages.get(id) {
            Some(Shown {
                state: State::Working { cancel: c, .. },
                ..
            }) => Arc::ptr_eq(c, cancel),
            _ => false,
        };
        if !current {
            return;
        }
        let state = match result {
            Ok(Outcome::Done(summary)) => State::Done {
                kind,
                text: Rc::new(summary.text),
                service: summary.service,
            },
            Ok(Outcome::Short) => State::Short { kind },
            Ok(Outcome::Download(language)) => State::Download { kind, language },
            Ok(Outcome::Unavailable(language)) => State::Unavailable { language },
            Err(e) if summarize::stopped(&e) => State::Offered,
            Err(e) => State::Failed {
                kind,
                error: format!("{e:#}"),
            },
        };
        // What the message alone came to says whether it is long
        // enough to offer again (it may not have been looked at:
        // summarized from the list's menu).
        let long = match &state {
            State::Done {
                kind: Kind::Message,
                ..
            } => Some(true),
            State::Short {
                kind: Kind::Message,
            } => Some(false),
            _ => None,
        };
        this.set_summary(id, state);
        if let (Some(long), Some(entry)) = (long, this.summarizing.messages.get_mut(id)) {
            entry.long = long;
        }
    }

    /// Notes the threads of `arrived`, new mail of account `id`'s inbox
    /// as a check listed it (`listed`), to be summarized ahead of time, then
    /// writes what waits (`run_ahead`), all off the window's thread. The
    /// first check after launch notes nothing (its unread mail was there
    /// before), but goes on with what waited from before.
    pub(super) fn summarize_arrivals(
        &mut self,
        id: &str,
        first: bool,
        arrived: &[Mail],
        listed: Vec<Mail>,
        cx: &mut Context<Self>,
    ) {
        if !self.summarizing.on || !self.summarizing.arrivals {
            return;
        }
        let Some(account) = self.accounts.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        if first || arrived.is_empty() {
            self.run_ahead(cx);
            return;
        }
        let arrived: HashSet<String> = arrived.iter().map(|m| m.id.clone()).collect();
        off_thread(
            self,
            cx,
            move |b| {
                let fresh: Vec<&Mail> = listed.iter().filter(|m| arrived.contains(&m.id)).collect();
                ahead::note(&b.store, &account, &fresh, &refs(&listed));
                Ok(())
            },
            |this, _, cx| this.run_ahead(cx),
        );
    }

    /// Writes the summaries of arriving mail that wait (`summarize::ahead`),
    /// off the window's thread, a pass at a time, unless one runs already
    /// or a summary the person asked for is being written (it goes on once
    /// that's done). A summary written for a message shown since is shown
    /// once it's looked at again.
    pub(super) fn run_ahead(&mut self, cx: &mut Context<Self>) {
        let s = &self.summarizing;
        if !s.on
            || !s.arrivals
            || s.ahead.is_some()
            || self.retired
            || s.messages
                .values()
                .any(|e| matches!(e.state, State::Working { .. }))
        {
            return;
        }
        let cancel = Arc::new(AtomicBool::new(false));
        self.summarizing.ahead = Some(cancel.clone());
        let flag = cancel.clone();
        off_thread(
            self,
            cx,
            move |b| {
                let worked = ahead::work(&b, ahead::Limit::STEADY, &flag);
                // Then the digest's lines of what's summarized, ahead of
                // its time (`digest::warm`), once nothing else waits.
                if !worked.more && !flag.load(Ordering::Relaxed) {
                    digest::warm(&b, &flag, digest::WARM);
                }
                Ok(worked)
            },
            move |this, result, cx| {
                let current = this
                    .summarizing
                    .ahead
                    .as_ref()
                    .is_some_and(|c| Arc::ptr_eq(c, &cancel));
                if !current {
                    return;
                }
                this.summarizing.ahead = None;
                let Ok(worked) = result else {
                    return;
                };
                if worked.written > 0 {
                    // Looked at again where shown: a kept summary shows.
                    this.summarizing
                        .messages
                        .retain(|_, e| !matches!(e.state, State::Offered));
                }
                if worked.more && !worked.stopped {
                    this.run_ahead(cx);
                }
            },
        );
    }

    /// Writes summaries as mail arrives, or stops (forgetting the threads
    /// waiting, off the window's thread).
    fn set_arrivals(&mut self, on: bool, cx: &mut Context<Self>) {
        let on = on && self.summarizing.on;
        self.summarizing.arrivals = on;
        if !on {
            self.summarizing.pause_ahead();
        }
        self.task(
            cx,
            move |b| ahead::set_enabled(&b.store, on),
            move |this, result, cx| match result {
                Err(e) => this.notice(format!("{e:#}"), true, cx),
                Ok(()) if on => this.run_ahead(cx),
                Ok(()) => {}
            },
        );
    }

    /// Stops the summary of message `id` being written.
    fn stop_summary(&mut self, id: &str, cx: &mut Context<Self>) {
        if let Some(entry) = self.summarizing.messages.get_mut(id)
            && let State::Working { cancel, .. } = &entry.state
        {
            cancel.store(true, Ordering::Relaxed);
            entry.state = State::Offered;
        }
        cx.notify();
    }

    /// Downloads Picacho's own model (from message `id`'s banner, or
    /// Settings), then writes the summaries that waited for it.
    /// Downloads Picacho's own model, for summaries or writing help (both
    /// use it).
    pub(super) fn download_summary_model(&mut self, id: Option<String>, cx: &mut Context<Self>) {
        if !self.summarizing.on && !self.writing.on {
            return;
        }
        if let Some(id) = &id {
            let kind = match self.summarizing.messages.get(id).map(|e| &e.state) {
                Some(State::Download { kind, .. }) => *kind,
                _ => return,
            };
            self.set_summary(id, State::Downloading { kind });
        }
        if self.summarizing.downloading {
            return;
        }
        self.summarizing.downloading = true;
        self.summarizing.error = None;
        self.summarizing.received.store(0, Ordering::Relaxed);
        let received = self.summarizing.received.clone();
        cx.notify();
        self.task(
            cx,
            move |b| local_ai::SUMMARIES.install(&b.store, &received),
            |this, result, cx| {
                this.summarizing.downloading = false;
                let waiting: Vec<(String, Kind)> = this
                    .summarizing
                    .messages
                    .iter()
                    .filter_map(|(id, e)| match e.state {
                        State::Downloading { kind } => Some((id.clone(), kind)),
                        _ => None,
                    })
                    .collect();
                match result {
                    // Turned off while downloading: don't keep it.
                    Ok(()) if !this.summarizing.on && !this.writing.on => {
                        this.task(cx, |b| local_ai::SUMMARIES.remove(&b.store), |_, _, _| {});
                    }
                    Ok(()) => {
                        // The open message's first: the rest are the
                        // person's to ask for again.
                        let open = waiting
                            .iter()
                            .find(|(id, _)| this.selected.as_ref() == Some(id))
                            .cloned();
                        for (id, _) in &waiting {
                            this.set_summary(id, State::Offered);
                        }
                        match open {
                            Some((id, kind)) => this.write_summary(id, kind, cx),
                            // What arrived meanwhile can be summarized now.
                            None => this.run_ahead(cx),
                        }
                    }
                    Err(e) => {
                        let error = format!("{e:#}");
                        for (id, kind) in waiting {
                            this.set_summary(
                                &id,
                                State::Failed {
                                    kind,
                                    error: error.clone(),
                                },
                            );
                        }
                        this.summarizing.error = Some(error);
                    }
                }
                this.replan_summaries(cx);
                this.replan_writing(cx);
            },
        );
        self.follow_download(cx);
    }

    /// Deletes Picacho's own model, off the window's thread (letting go of
    /// it waits for one being loaded). Summaries stay on: the system's model
    /// writes them where there is one, and the banner offers the download
    /// otherwise. Summaries it is writing stop.
    pub(super) fn delete_summary_model(&mut self, cx: &mut Context<Self>) {
        if self.summarizing.downloading {
            return;
        }
        stop_all(&mut self.summarizing.messages);
        // Action items it reads stop with it.
        self.stop_extracting();
        self.summarizing.error = None;
        self.task(
            cx,
            |b| local_ai::SUMMARIES.remove(&b.store),
            |this, result, cx| {
                match result {
                    Ok(()) => this.notice(
                        t!("summarize-deleted-model", model = Service::Local.label()),
                        false,
                        cx,
                    ),
                    Err(e) => {
                        this.summarizing.error = Some(format!("{e:#}"));
                    }
                }
                this.replan_summaries(cx);
                this.replan_writing(cx);
            },
        );
    }

    /// Turns summaries on (with Local AI), or off: those being written
    /// stop, and those kept and Picacho's own model are deleted, off the
    /// window's thread.
    pub(super) fn set_summaries(&mut self, on: bool, cx: &mut Context<Self>) {
        let on = on && self.local_ai;
        let was = self.summarizing.on;
        self.summarizing.on = on;
        stop_all(&mut self.summarizing.messages);
        self.summarizing.pause_ahead();
        self.summarizing.messages.clear();
        self.summarizing.planned = None;
        self.summarizing.error = None;
        self.backend.store.set_preference_soon(
            summarize::ENABLED_PREFERENCE,
            if on { "true" } else { "false" },
        );
        if on {
            self.summarizing.digest = summarize::digest_enabled(&self.backend.store);
            self.summarizing.schedules = active_schedules(&self.backend.store);
            self.summarizing.arrivals = ahead::enabled(&self.backend.store);
            self.replan_summaries(cx);
        } else {
            self.summarizing.digest = false;
            self.summarizing.arrivals = false;
            self.digests.stop();
            self.digests.list.clear();
            self.digests.shown = None;
            // Nothing to forget where they were never on. Writing help
            // keeps the model it shares.
            if was || local_ai::SUMMARIES.is_installed(&self.backend.store) {
                self.task(
                    cx,
                    |b| {
                        summarize::cache::forget(&b.store)?;
                        if crate::manage::compose_assist::uses_model(&b.store) {
                            return Ok(());
                        }
                        local_ai::SUMMARIES.remove(&b.store)
                    },
                    |this, result, cx| {
                        if let Err(e) = result {
                            this.notice(format!("{e:#}"), true, cx);
                        }
                    },
                );
            }
        }
        cx.notify();
    }

    /// Asks again who summarizes (a model came or went, or the order
    /// changed), off the window's thread; messages that waited on the
    /// download, or for which nothing wrote, are offered again.
    pub(super) fn replan_summaries(&mut self, cx: &mut Context<Self>) {
        for entry in self.summarizing.messages.values_mut() {
            if matches!(
                entry.state,
                State::Download { .. } | State::Unavailable { .. } | State::Failed { .. }
            ) {
                entry.state = State::Offered;
            }
        }
        self.summarizing.planned = None;
        self.plan_summaries(cx);
    }

    /// Asks who summarizes, for Settings, off the window's thread (the
    /// system may take a moment the first time).
    pub(super) fn plan_summaries(&mut self, cx: &mut Context<Self>) {
        if !self.summarizing.on || self.summarizing.planning {
            return;
        }
        self.summarizing.planning = true;
        off_thread(
            self,
            cx,
            |b| {
                let store = &b.store;
                let language = summarize::language(store);
                Ok(Planned {
                    services: summarize::services(store),
                    plan: summarize::plan(store, &language),
                    language,
                })
            },
            |this, result, _| {
                this.summarizing.planning = false;
                if this.summarizing.on {
                    this.summarizing.planned = result.ok();
                }
            },
        );
    }

    /// Changes schedule `at` with `edit`, and keeps the schedules.
    fn edit_schedule(&mut self, at: usize, edit: impl FnOnce(&mut Schedule)) {
        let mut list = self.summarizing.schedules.clone();
        let Some(schedule) = list.get_mut(at) else {
            return;
        };
        edit(schedule);
        self.save_schedules(list);
    }

    /// Keeps `list` as when digests are written (each once): the digest
    /// is on while any inbox has a time. The digests kept stay, for their
    /// week, when an inbox's last time goes.
    fn save_schedules(&mut self, list: Vec<Schedule>) {
        let list = digest::tidy(list);
        let on = self.summarizing.on && !list.is_empty();
        if let Ok(json) = serde_json::to_string(&list) {
            let store = &self.backend.store;
            store.set_preference_soon(digest::SCHEDULE_PREFERENCE, &json);
            store.set_preference_soon(
                summarize::DIGEST_PREFERENCE,
                if on { "true" } else { "false" },
            );
        }
        self.summarizing.digest = on;
        self.summarizing.schedules = list;
    }

    /// The menu of times schedule `at`'s digest can be written at.
    fn digest_time_menu(&mut self, at: usize, w: &Window, cx: &mut Context<Self>) {
        let Some(chosen) = self
            .summarizing
            .schedules
            .get(at)
            .map(|s| u32::from(s.minutes))
        else {
            return;
        };
        let entries = (0..24 * 60)
            .step_by(DIGEST_STEP as usize)
            .filter_map(|minutes: u32| {
                let time = NaiveTime::from_hms_opt(minutes / 60, minutes % 60, 0)?;
                Some(Entry::Item {
                    label: time_label(time).into(),
                    icon: "",
                    action: Action::Summary(SummaryAction::SetDigestTime(at, minutes)),
                    checked: minutes == chosen,
                    danger: false,
                    swatch: None,
                })
            })
            .collect();
        self.open_menu_here(entries, w, cx);
    }

    /// The menu of periods schedule `at`'s digest can tell of.
    fn digest_period_menu(&mut self, at: usize, w: &Window, cx: &mut Context<Self>) {
        let Some(chosen) = self.summarizing.schedules.get(at).map(|s| s.period) else {
            return;
        };
        let entries = Period::ALL
            .into_iter()
            .map(|period| Entry::Item {
                label: period.label().into(),
                icon: "",
                action: Action::Summary(SummaryAction::SetDigestPeriod(at, period)),
                checked: period == chosen,
                danger: false,
                swatch: None,
            })
            .collect();
        self.open_menu_here(entries, w, cx);
    }

    /// Summarize and Catch Me Up in a message's menu, while summaries are on.
    pub(super) fn summary_entries(&self, m: &Mail) -> Vec<Entry> {
        if !self.summarizing.on {
            return Vec::new();
        }
        let mut entries = vec![entry(
            t!("summarize-summarize"),
            "sparkle",
            Action::Summary(SummaryAction::Message(m.id.clone())),
        )];
        if self.thread(m).len() > 1 {
            entries.push(entry(
                t!("summarize-catch-me-up"),
                "thread",
                Action::Summary(SummaryAction::Thread(m.id.clone())),
            ));
        }
        entries
    }

    /// The banner above an open message, beside the translation banner,
    /// while summaries are on: Summarize and Catch Me Up, the summary being
    /// written (with Stop), or the summary itself, labelled as one.
    pub(super) fn summary_banner(&self, m: &Mail, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.summarizing.on {
            return None;
        }
        let Some(entry) = self.summarizing.messages.get(&m.id) else {
            let m = m.clone();
            let view = cx.entity().downgrade();
            cx.defer(move |cx| {
                let _ = view.update(cx, |this, cx| this.check_summary(&m, cx));
            });
            return None;
        };
        let c = self.colors();
        let id = m.id.clone();
        let threaded = self.thread(m).len() > 1;
        let act = |a: SummaryAction| Action::Summary(a);
        let link = |sel: &str, label: &str, action: SummaryAction| {
            self.link(sel, label, act(action), cx).into_any_element()
        };
        let catch_up = |primary: bool| {
            self.button(
                "summarize-thread",
                t!("summarize-catch-me-up"),
                "thread",
                act(SummaryAction::Thread(id.clone())),
                primary,
                cx,
            )
            .into_any_element()
        };
        let model = Service::Local.label();
        let (icon, style, text, actions): (&'static str, BannerStyle, String, Vec<AnyElement>) =
            match &entry.state {
                State::Checking => return None,
                State::Offered => {
                    if !entry.long && !threaded {
                        return None;
                    }
                    let mut actions = Vec::with_capacity(2);
                    if entry.long {
                        actions.push(
                            self.button(
                                "summarize-message",
                                t!("summarize-summarize"),
                                "sparkle",
                                act(SummaryAction::Message(id.clone())),
                                false,
                                cx,
                            )
                            .into_any_element(),
                        );
                    }
                    if threaded {
                        actions.push(catch_up(false));
                    }
                    (
                        "sparkle",
                        BannerStyle::Outlined,
                        t!("summarize-offer").to_owned(),
                        actions,
                    )
                }
                State::Working { kind, .. } => (
                    "sparkle",
                    BannerStyle::Hued(Hue::Violet),
                    if *kind == Kind::Thread {
                        t!("summarize-working-thread")
                    } else {
                        t!("summarize-working-message")
                    }
                    .to_owned(),
                    vec![
                        spinner(14., c.muted).into_any_element(),
                        link(
                            "summarize-stop",
                            t!("summarize-stop"),
                            SummaryAction::Stop(id.clone()),
                        ),
                    ],
                ),
                State::Done {
                    kind,
                    text,
                    service,
                } => {
                    return Some(self.summary_card(&id, *kind, text, *service, threaded, cx));
                }
                State::Short { kind } => (
                    "sparkle",
                    BannerStyle::Outlined,
                    if *kind == Kind::Thread {
                        t!("summarize-short-thread")
                    } else {
                        t!("summarize-short-message")
                    }
                    .to_owned(),
                    vec![link(
                        "summarize-hide",
                        t!("summarize-hide"),
                        SummaryAction::Hide(id.clone()),
                    )],
                ),
                State::Download { language, .. } => (
                    "sparkle",
                    BannerStyle::Outlined,
                    t!(
                        "summarize-needs-download",
                        language = detect::name(language),
                        model = model,
                        size = super::ai::mb(local_ai::SUMMARIES.size)
                    ),
                    vec![
                        self.button(
                            "summarize-download",
                            t!("summarize-download"),
                            "download",
                            act(SummaryAction::Download(Some(id.clone()))),
                            false,
                            cx,
                        )
                        .into_any_element(),
                    ],
                ),
                State::Downloading { .. } => {
                    let received = self.summarizing.received.load(Ordering::Relaxed);
                    let percent = (received * 100)
                        .checked_div(local_ai::SUMMARIES.size)
                        .unwrap_or(0)
                        .min(100);
                    (
                        "sparkle",
                        BannerStyle::Hued(Hue::Violet),
                        t!("summarize-downloading", model = model, percent = percent),
                        vec![spinner(14., c.muted).into_any_element()],
                    )
                }
                State::Failed { kind, error } => (
                    "warning",
                    BannerStyle::Outlined,
                    t!("summarize-couldnt", error = error),
                    vec![link(
                        "summarize-retry",
                        t!("summarize-try-again"),
                        if *kind == Kind::Thread {
                            SummaryAction::Thread(id.clone())
                        } else {
                            SummaryAction::Message(id.clone())
                        },
                    )],
                ),
                State::Unavailable { language } => (
                    "sparkle",
                    BannerStyle::Outlined,
                    t!("summarize-unavailable", language = detect::name(language)),
                    vec![link(
                        "summarize-hide",
                        t!("summarize-hide"),
                        SummaryAction::Hide(id.clone()),
                    )],
                ),
            };
        Some(
            self.banner("summary-banner", icon, style, text, actions)
                .into_any_element(),
        )
    }

    /// A summary, labelled as one, with who wrote it: plain text, a line
    /// at a time, nothing in it a link or a control.
    fn summary_card(
        &self,
        id: &str,
        kind: Kind,
        text: &str,
        service: Service,
        threaded: bool,
        cx: &Context<Self>,
    ) -> AnyElement {
        let c = self.colors();
        let label = if kind == Kind::Thread {
            t!("summarize-label-thread")
        } else {
            t!("summarize-label-message")
        };
        div()
            .id("summary-banner")
            .debug_selector(|| "summary-banner".into())
            .mb_4()
            .px_3()
            .py_2()
            .rounded(px(radius_md()))
            .bg(rgb(c.soft))
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(icon_el("sparkle", 15., c.accent))
                    .child(
                        div()
                            .id("summary-label")
                            .debug_selector(|| "summary-label".into())
                            .flex_1()
                            .min_w(px(120.))
                            .text_size(c.ts(12.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(label),
                    )
                    .when(kind == Kind::Message && threaded, |d| {
                        d.child(self.link(
                            "summarize-thread",
                            t!("summarize-catch-me-up"),
                            Action::Summary(SummaryAction::Thread(id.to_owned())),
                            cx,
                        ))
                    })
                    .child(self.link(
                        "summarize-hide",
                        t!("summarize-hide"),
                        Action::Summary(SummaryAction::Hide(id.to_owned())),
                        cx,
                    )),
            )
            .child(
                div()
                    .id("summary-text")
                    .debug_selector(|| "summary-text".into())
                    .flex()
                    .flex_col()
                    .gap_1()
                    .text_size(c.ts(13.))
                    .line_height(relative(1.45))
                    .children(text.lines().filter(|l| !l.trim().is_empty()).map(|line| {
                        match line.strip_prefix("- ") {
                            Some(item) => div()
                                .flex()
                                .gap_2()
                                .child(div().flex_shrink_0().child("•"))
                                .child(div().flex_1().min_w_0().child(item.to_owned())),
                            None => div().child(line.to_owned()),
                        }
                    })),
            )
            .child(
                div()
                    .text_size(c.ts(11.))
                    .text_color(rgb(c.muted))
                    .child(t!("summarize-written-by", service = service.label())),
            )
            .into_any_element()
    }

    /// Settings → Local AI → Summaries: on or off, who summarizes,
    /// Picacho's own model (download, delete, first or last), summaries as
    /// mail arrives, and the daily digest's schedule.
    pub(super) fn summaries_group(&self, cx: &Context<Self>) -> Rows {
        let c = self.colors();
        let s = &self.summarizing;
        let rows = Rows::new().row(div().when(!self.local_ai, |d| d.opacity(0.5)).child(
            self.switch_setting(
                t!("summarize-summarize-mail"),
                t!("summarize-summarize-mail-caption"),
                "summarize".into(),
                s.on,
                // Needs Local AI on first.
                Action::Summary(SummaryAction::SetOn(self.local_ai && !s.on)),
                cx,
            ),
        ));
        self.shown_with(rows, s.on, t!("summarize-summarize-mail"), |mut rows| {
            // Who summarizes.
            let who = match &s.planned {
                None => t!("summarize-checking").to_owned(),
                Some(p) => {
                    let language = detect::name(&p.language);
                    let first = match p.plan {
                        Plan::Ready(service) => t!(
                            "summarize-ready",
                            service = service.label(),
                            language = language
                        ),
                        Plan::Download(_) => t!(
                            "summarize-plan-download",
                            model = Service::Local.label(),
                            language = language
                        ),
                        Plan::Unavailable => t!("summarize-unavailable", language = language),
                    };
                    let order: Vec<&str> = p.services.iter().map(|s| s.label()).collect();
                    if order.len() > 1 {
                        format!(
                            "{first} {}",
                            t!("summarize-order", services = order.join(", "))
                        )
                    } else {
                        first
                    }
                }
            };
            rows = rows.row(
                div()
                    .id("summarize-who")
                    .debug_selector(|| "summarize-who".into())
                    .child(self.setting_label(t!("summarize-who"), &who)),
            );
            // Picacho's own model, where the build has it.
            if cfg!(feature = "qwen3") {
                let store = &self.backend.store;
                let disk = local_ai::on_disk(store);
                let model = &local_ai::SUMMARIES;
                let installed = disk.has(model);
                let size = super::ai::mb(model.size);
                let status = if s.downloading {
                    let fraction = self.model_fraction(model);
                    t!(
                        "summarize-local-downloading",
                        percent = format!("{:.0}", fraction * 100.),
                        size = size
                    )
                } else if installed {
                    t!(
                        "summarize-local-downloaded",
                        size = super::ai::mb(disk.size(model))
                    )
                } else {
                    t!("summarize-local-not-downloaded", size = size)
                };
                let control: AnyElement = if s.downloading {
                    div()
                        .id("summarize-local-progress")
                        .debug_selector(|| "summarize-local-progress".into())
                        .relative()
                        .size(px(22.))
                        .child(
                            ring(self.model_fraction(model), c.border, c.accent)
                                .absolute()
                                .inset_0(),
                        )
                        .into_any_element()
                } else if installed {
                    self.button(
                        "summarize-local-delete",
                        t!("summarize-delete"),
                        "trash",
                        Action::Summary(SummaryAction::Delete),
                        false,
                        cx,
                    )
                    .into_any_element()
                } else {
                    self.button(
                        "summarize-local-download",
                        t!("summarize-download"),
                        "download",
                        Action::Summary(SummaryAction::Download(None)),
                        false,
                        cx,
                    )
                    .into_any_element()
                };
                let credit = Service::Local.credit().unwrap_or_default();
                rows = rows.row(
                    div()
                        .id("summarize-local")
                        .debug_selector(|| "summarize-local".into())
                        .child(self.setting_row(
                            Service::Local.label(),
                            &format!("{status} · {credit}"),
                            control,
                        )),
                );
                if let Some(error) = &s.error {
                    rows = rows.row(
                        div()
                            .id("summarize-error")
                            .debug_selector(|| "summarize-error".into())
                            .text_size(c.ts(12.))
                            .text_color(rgb(c.danger))
                            .child(error.clone()),
                    );
                }
                rows = rows.row(self.switch_setting(
                    &t!("summarize-local-first", model = Service::Local.label()),
                    t!("summarize-local-first-caption"),
                    "summarize-local-first".into(),
                    s.local_first,
                    Action::Summary(SummaryAction::SetLocalFirst(!s.local_first)),
                    cx,
                ));
            }
            // Summaries written as mail arrives.
            rows = rows.row(self.switch_setting(
                t!("summarize-arrivals"),
                t!("summarize-arrivals-caption"),
                "summarize-arrivals".into(),
                s.arrivals,
                Action::Summary(SummaryAction::SetArrivals(!s.arrivals)),
                cx,
            ));
            // Daily digests are set up in each inbox's Summary.
            rows = rows.row(
                div()
                    .id("summarize-digest-where")
                    .debug_selector(|| "summarize-digest-where".into())
                    .child(
                        self.setting_label(t!("summarize-digest"), t!("summarize-digest-where")),
                    ),
            );
            rows
        })
    }
}

/// Stops every summary being written, offering them again.
fn stop_all(messages: &mut HashMap<String, Shown>) {
    for entry in messages.values_mut() {
        if let State::Working { cancel, .. } = &entry.state {
            cancel.store(true, Ordering::Relaxed);
            entry.state = State::Offered;
        }
    }
}
