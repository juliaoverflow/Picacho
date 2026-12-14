//! Writing help in the composer (`manage::compose_assist`): replies
//! suggested for the message being answered, the draft written out from
//! notes, its tone changed, and its grammar and clarity proofread, on the
//! device. Offered only while Settings → Local AI → Writing help is on
//! (`Assist::on`, which the app keeps in step), from the footer's button
//! and the formatted editor's slash menu; replies are also suggested as a
//! reply opens where Settings says so (`suggest_replies_on_open`).
//!
//! A task works on the selection, else on what the person wrote (without
//! the quote and signature): `assist_target` takes that text and where it
//! is. The model runs off the window's thread, one task at a time per
//! composer; Stop, closing the panel, starting another or closing the
//! composer raises its flag (`AssistJob`'s `Drop`), which the model checks
//! at every step. What comes back waits in the panel: a proofreading as
//! its changes (struck through and written in, `diff`), a rewriting as
//! the text, replies as buttons. Nothing goes in the message until the
//! person chooses it, as one step to undo, and only while the text it
//! replaces is still there as it was taken (`apply_assist`).
//!
//! The message a reply answers is read as the reader has it (the list's
//! text, else the saved copy as this process decrypted it; nothing is
//! downloaded or decrypted for it), else the draft's quote. Nothing of it,
//! nor of the draft, is kept: the suggestion lives in the composer.
use super::*;
use crate::display::ui::rich_editor::{SlashCommand, SlashItem};
use crate::manage::compose_assist::{self as ca, Answer, Task, Tone, Written, diff};
use crate::manage::summarize::sources::{self, Reading};
use std::sync::atomic::AtomicBool;

/// The most of the draft's quote read for replies, in bytes, where the
/// message itself isn't here (`compose_assist` reads less of it still).
const QUOTE_BYTES: usize = 64 * 1024;

/// Where the text worked on is, to put the suggestion in its place.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::display::ui) enum Target {
    /// Stretches of the formatted editor's text (`Doc::text_stretches`):
    /// the pictures, rules and table cells between them stay as they are.
    Rich(Vec<(rt::Pos, rt::Pos)>),
    /// A byte range of the plain text.
    Plain(std::ops::Range<usize>),
    /// Nothing: a reply goes where the writer writes.
    Reply,
}

/// A task's state.
pub(in crate::display::ui) enum JobState {
    /// Being written; raising the flag stops it.
    Working(Arc<AtomicBool>),
    /// Written: the answer, and for a rewriting the text shown (for a
    /// proofreading, removals and additions together, `marks` saying which
    /// is which) and how many places it changes. Worked out once, not each
    /// frame.
    Done {
        written: Written,
        shown: SharedString,
        marks: Vec<(std::ops::Range<usize>, diff::Change)>,
        changes: usize,
    },
    /// Why there is nothing; `download`: Picacho's own model would, once
    /// downloaded (Settings offers it).
    Failed { error: String, download: bool },
}

/// The task in the panel.
pub(in crate::display::ui) struct AssistJob {
    id: u64,
    pub(in crate::display::ui) task: Task,
    target: Target,
    /// The text worked on, as it was taken: the suggestion replaces it
    /// only while it is still there.
    text: String,
    attempt: u32,
    pub(in crate::display::ui) state: JobState,
}

impl Drop for AssistJob {
    /// A task let go of stops.
    fn drop(&mut self) {
        if let JobState::Working(cancel) = &self.state {
            cancel.store(true, Ordering::Relaxed);
        }
    }
}

/// Writing help in one composer.
#[derive(Default)]
pub(in crate::display::ui) struct Assist {
    /// Settings → Local AI → Writing help (and Local AI) is on.
    pub(in crate::display::ui) on: bool,
    /// Replies are suggested as a reply opens.
    pub(in crate::display::ui) replies_on_open: bool,
    /// Its menu is open.
    pub(in crate::display::ui) menu_open: bool,
    pub(in crate::display::ui) job: Option<AssistJob>,
    scroll_boxes: crate::display::ui::ScrollBoxes,
    /// Numbers the tasks: an answer is for the task still shown.
    next: u64,
    /// Tests: tasks wait for the answer a test hands them, rather than
    /// running the model.
    #[cfg(test)]
    pub(in crate::display::ui) hold: bool,
}

/// A task's name, as the menu and the panel say it.
fn task_label(task: Task) -> &'static str {
    match task {
        Task::Replies => t!("composer-assist-replies"),
        Task::Expand => t!("composer-assist-expand"),
        Task::Tone(Tone::Professional) => t!("composer-assist-professional"),
        Task::Tone(Tone::Friendly) => t!("composer-assist-friendly"),
        Task::Tone(Tone::Concise) => t!("composer-assist-concise"),
        Task::Proofread => t!("composer-assist-proofread"),
    }
}

/// A task's icon.
fn task_icon(task: Task) -> &'static str {
    match task {
        Task::Replies => "reply",
        Task::Expand => "text",
        Task::Tone(_) => "sparkles",
        Task::Proofread => "check",
    }
}

/// The text of message `id` as the reader has it: the list's or the saved
/// copy (as this process decrypted it), never downloaded or decrypted for
/// this, nor ciphertext; what it adds, without its quote, after a line
/// naming its sender.
/// Whether a draft of `account` answering `original` (an id, or empty)
/// works with what's kept only in memory: the account's mailbox keeps its
/// mail encrypted, or the message answered was encrypted end to end.
/// Reads the keychain and the saved source: off the window's thread.
fn private_mail(b: &Backend, account: &str, original: &str) -> bool {
    let zero_access = b
        .store
        .accounts()
        .unwrap_or_default()
        .iter()
        .find(|a| a.id == account)
        .is_some_and(|a| sources::zero_access(b, a));
    if zero_access {
        return true;
    }
    if original.is_empty() {
        return false;
    }
    match b.store.message(original) {
        Ok(Some(m)) => sources::keep_in_memory(b, &m, false),
        Ok(None) => false,
        // Unknown: kept to this device.
        Err(_) => true,
    }
}

fn original_text(b: &Backend, id: &str) -> Option<String> {
    let m = b.store.message(id).ok().flatten()?;
    let m = sources::readable(b, m, None, Reading::Ahead { fetch: false });
    if !sources::has_text(&m) || sources::ciphertext(&m) {
        return None;
    }
    let text = crate::manage::summarize::text::message_text(&m);
    if text.trim().is_empty() {
        return None;
    }
    // Who sent it, so the model knows who writes to whom: one cleaned line.
    let sender = if m.sender.trim().is_empty() {
        &m.from
    } else {
        &m.sender
    };
    let sender: String = crate::manage::summarize::text::clean(sender)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(SENDER_CHARS)
        .collect();
    Some(if sender.is_empty() {
        text
    } else {
        format!("From: {sender}\n\n{text}")
    })
}

/// The longest sender's name put before the message, in characters.
const SENDER_CHARS: usize = 80;

/// What a proofreading changes in `taken`, for the panel (worked out off
/// the window's thread: the comparison is up to `diff::MAX_CELLS`).
fn changes_of(task: Task, taken: &str, written: &Written) -> Vec<diff::Piece> {
    match &written.answer {
        Answer::Rewritten(text) if task == Task::Proofread => diff::diff(taken, text),
        _ => Vec::new(),
    }
}

/// The text the panel shows for `written`, and where `pieces` (a
/// proofreading's) remove and add in it.
fn shown(
    written: &Written,
    pieces: &[diff::Piece],
) -> (SharedString, Vec<(std::ops::Range<usize>, diff::Change)>) {
    if pieces.is_empty() {
        let text = match &written.answer {
            Answer::Rewritten(text) => text.clone(),
            _ => String::new(),
        };
        return (text.into(), Vec::new());
    }
    let mut text = String::with_capacity(pieces.iter().map(|p| p.text.len()).sum());
    let mut marks = Vec::new();
    for p in pieces {
        let start = text.len();
        text.push_str(&p.text);
        if p.change != diff::Change::Same {
            marks.push((start..text.len(), p.change));
        }
    }
    (text.into(), marks)
}

/// The start of `text`, at most `bytes`, at a character's boundary.
fn head(text: &str, bytes: usize) -> &str {
    if text.len() <= bytes {
        return text;
    }
    let mut end = bytes;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

/// `range` of `text` without the white space at its ends.
fn trimmed(text: &str, range: std::ops::Range<usize>) -> std::ops::Range<usize> {
    let part = &text[range.clone()];
    let start = range.start + (part.len() - part.trim_start().len());
    let end = range.start + part.trim_end().len();
    start..end.max(start)
}

impl Composer {
    /// Turns writing help on or off here, as Settings says; off drops what
    /// it was doing.
    pub(in crate::display::ui) fn set_assist(
        &mut self,
        on: bool,
        replies_on_open: bool,
        cx: &mut Context<Self>,
    ) {
        self.assist.on = on;
        self.assist.replies_on_open = on && replies_on_open;
        if !on {
            self.assist.menu_open = false;
            self.assist.job = None;
        }
        cx.notify();
    }

    /// Whether writing help is offered now: on, and the message is edited
    /// as text (not hand-written HTML), and not being sent.
    pub(in crate::display::ui) fn assist_offered(&self) -> bool {
        self.assist.on && !self.editing_source() && !self.sending
    }

    /// Whether this draft answers a message (a reply, not a forward).
    fn answers_message(&self) -> bool {
        !self.draft.forwarding && !self.draft.original.is_empty()
    }

    /// The tasks offered here, in the menu's order.
    pub(in crate::display::ui) fn assist_tasks(&self) -> Vec<Task> {
        let mut tasks = Vec::with_capacity(6);
        if self.answers_message() {
            tasks.push(Task::Replies);
        }
        tasks.extend([Task::Proofread, Task::Expand]);
        tasks.extend(Tone::ALL.map(Task::Tone));
        tasks
    }

    /// The slash menu's writing help entries, while it is offered.
    pub(super) fn assist_slash_items(&self) -> Vec<SlashItem> {
        if !self.assist_offered() {
            return Vec::new();
        }
        self.assist_tasks()
            .into_iter()
            .map(|task| SlashItem {
                command: SlashCommand::Assist(task),
                label: task_label(task).to_owned(),
                detail: t!("composer-assist-slash-detail").to_owned(),
                icon: task_icon(task),
                words: match task {
                    Task::Replies => "replies suggest answer ai",
                    Task::Expand => "expand write out elaborate notes ai",
                    Task::Tone(Tone::Professional) => "tone professional formal polite ai",
                    Task::Tone(Tone::Friendly) => "tone friendly warm casual ai",
                    Task::Tone(Tone::Concise) => "tone concise shorter shorten brief ai",
                    Task::Proofread => "proofread grammar spelling clarity correct ai",
                }
                .to_owned(),
            })
            .collect()
    }

    /// The text `task` works on, and where it is: the selection, else what
    /// the person wrote (without the quote and signature, or the blank
    /// lines around it). Why not, where there is nothing to work on or it
    /// holds what text can't replace (pictures, tables, rules).
    fn assist_target(
        &self,
        task: Task,
        window: &mut Window,
        cx: &mut App,
    ) -> Result<(Target, String), String> {
        if !task.needs_draft() {
            return Ok((Target::Reply, String::new()));
        }
        if self.editing_source() {
            return Err(t!("composer-assist-not-in-html").into());
        }
        let nothing = || t!("manage-compose-assist-nothing-written").to_owned();
        if self.draft.formatted {
            let r = self.rich.read(cx);
            let doc = &r.doc;
            let (start, end) = if !r.sel.is_empty() {
                (r.sel.start(), r.sel.end())
            } else {
                let range = doc.written_range();
                let blocks: Vec<usize> = range
                    .clone()
                    .filter(|&i| !doc.block(i).text().trim().is_empty())
                    .collect();
                let (Some(&first), Some(&last)) = (blocks.first(), blocks.last()) else {
                    return Err(nothing());
                };
                (
                    rt::Pos::new(first, 0),
                    rt::Pos::new(last, doc.block(last).len()),
                )
            };
            let stretches = doc.text_stretches(start, end);
            if stretches.is_empty() {
                // Only pictures or rules: nothing to write about.
                let pictures = (start.block..=end.block)
                    .any(|i| doc.block(i).is_rule() || doc.block(i).images().next().is_some());
                return Err(if pictures {
                    t!("composer-assist-select-text").into()
                } else {
                    nothing()
                });
            }
            let text = r.stretches_text(&stretches);
            if !text.chars().any(char::is_alphanumeric) {
                return Err(nothing());
            }
            return Ok((Target::Rich(stretches), text));
        }
        let (body, selected) = self.selection(window, cx);
        let range = if selected.is_empty() {
            crate::manage::composing::written_range_signed(&body, &self.draft.signature)
        } else {
            selected
        };
        let range = trimmed(&body, range);
        let text = body[range.clone()].to_owned();
        if !text.chars().any(char::is_alphanumeric) {
            return Err(nothing());
        }
        Ok((Target::Plain(range), text))
    }

    /// The draft's quote of the message it answers, as text: where the
    /// message itself isn't here.
    fn quoted_message(&self, cx: &App) -> Option<String> {
        let text = if self.draft.formatted {
            let r = self.rich.read(cx);
            r.doc
                .blocks
                .iter()
                .filter(|b| b.quoted())
                .map(|b| b.text())
                .collect::<Vec<_>>()
                .join("\n")
        } else {
            self.body
                .read(cx)
                .value()
                .lines()
                .filter_map(|l| l.strip_prefix('>'))
                .map(|l| l.strip_prefix(' ').unwrap_or(l))
                .collect::<Vec<_>>()
                .join("\n")
        };
        let text = head(&text, QUOTE_BYTES).trim().to_owned();
        (!text.is_empty()).then_some(text)
    }

    /// Starts `task` on the selection or what was written (stopping one
    /// under way); the panel shows how it goes.
    pub(in crate::display::ui) fn start_assist(
        &mut self,
        task: Task,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.assist_offered() || (task == Task::Replies && !self.answers_message()) {
            return;
        }
        let taken = self.assist_target(task, window, cx);
        self.launch_assist(task, taken, cx);
    }

    /// Shows `task` in the panel, working on what `taken` says (or why it
    /// can't), and runs it.
    fn launch_assist(
        &mut self,
        task: Task,
        taken: Result<(Target, String), String>,
        cx: &mut Context<Self>,
    ) {
        self.assist.menu_open = false;
        self.assist.next += 1;
        let id = self.assist.next;
        let (target, text, state) = match taken {
            Ok((target, text)) => (
                target,
                text,
                JobState::Working(Arc::new(AtomicBool::new(false))),
            ),
            Err(error) => (
                Target::Reply,
                String::new(),
                JobState::Failed {
                    error,
                    download: false,
                },
            ),
        };
        let run = matches!(state, JobState::Working(_));
        self.assist.job = Some(AssistJob {
            id,
            task,
            target,
            text,
            attempt: 0,
            state,
        });
        if run {
            self.run_assist(cx);
        }
        cx.notify();
    }

    /// Runs the task in the panel off the window's thread (again, for Try
    /// Again).
    fn run_assist(&mut self, cx: &mut Context<Self>) {
        let reads_message = self.answers_message();
        let quoted = reads_message.then(|| self.quoted_message(cx)).flatten();
        let original = self.draft.original.clone();
        let encrypted = self.draft.encrypt;
        let account = self.draft.account.clone();
        let Some(job) = self.assist.job.as_mut() else {
            return;
        };
        let cancel = Arc::new(AtomicBool::new(false));
        if let JobState::Working(old) = &job.state {
            old.store(true, Ordering::Relaxed);
        }
        job.state = JobState::Working(cancel.clone());
        let id = job.id;
        let request = ca::Request {
            task: job.task,
            draft: job.text.clone(),
            message: None,
            attempt: job.attempt,
            private: encrypted,
        };
        #[cfg(test)]
        if self.assist.hold {
            cx.notify();
            return;
        }
        let backend = self.backend.clone();
        let flag = cancel.clone();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        let message = if reads_message && request.task.reads_message() {
                            original_text(&backend, &original).or(quoted)
                        } else {
                            None
                        };
                        let task = request.task;
                        let taken = request.draft.clone();
                        let private =
                            request.private || private_mail(&backend, &account, &original);
                        let request = ca::Request {
                            message,
                            private,
                            ..request
                        };
                        let scribe_on = crate::manage::backend::proton_extras::scribe_on(
                            &backend.store,
                            &account,
                        );
                        let scribe = |instructions: &str, text: &str, stop: &AtomicBool| {
                            backend.proton_scribe(&account, instructions, text, stop)
                        };
                        let scribe: Option<ca::Scribe<'_>> =
                            scribe_on.then_some(&scribe as ca::Scribe<'_>);
                        ca::write_with_scribe(&backend.store, &request, &flag, scribe).map(
                            |written| {
                                let pieces = changes_of(task, &taken, &written);
                                (written, pieces)
                            },
                        )
                    }))
                    .unwrap_or_else(|_| {
                        Err(anyhow::anyhow!(t!(
                            "ui-something-went-wrong-while-doing-this"
                        )))
                    })
                })
                .await;
            let _ = this.update(cx, |this, cx| this.assist_done(id, &cancel, result, cx));
        })
        .detach();
        cx.notify();
    }

    /// What task `id` came to, if it is still the one shown and wasn't
    /// stopped: its answer, or why there is none.
    pub(in crate::display::ui) fn assist_done(
        &mut self,
        id: u64,
        cancel: &Arc<AtomicBool>,
        result: anyhow::Result<(Written, Vec<diff::Piece>)>,
        cx: &mut Context<Self>,
    ) {
        let Some(job) = self.assist.job.as_mut().filter(|j| j.id == id) else {
            return;
        };
        match &job.state {
            JobState::Working(flag) if Arc::ptr_eq(flag, cancel) => {}
            _ => return,
        }
        let announce = match result {
            Ok((written, pieces)) => {
                let (shown, marks) = shown(&written, &pieces);
                let changes = diff::changes(&pieces);
                let said = match &written.answer {
                    Answer::Unchanged => t!("composer-assist-unchanged").to_owned(),
                    Answer::Replies(r) => t!("composer-assist-replies-ready", count = r.len()),
                    Answer::Rewritten(_) => t!("composer-assist-ready").to_owned(),
                };
                job.state = JobState::Done {
                    written,
                    shown,
                    marks,
                    changes,
                };
                (said, super::super::announce::Politeness::Polite)
            }
            Err(e) if crate::manage::summarize::stopped(&e) => {
                self.assist.job = None;
                cx.notify();
                return;
            }
            Err(e) => {
                let download = e.is::<ca::NeedsDownload>();
                let error = format!("{e:#}");
                job.state = JobState::Failed {
                    error: error.clone(),
                    download,
                };
                (error, super::super::announce::Politeness::Assertive)
            }
        };
        super::super::announce::announce(cx, announce.0, announce.1);
        cx.notify();
    }

    /// Stops the task under way, or lets go of what it wrote.
    pub(in crate::display::ui) fn close_assist(&mut self, cx: &mut Context<Self>) {
        self.assist.job = None;
        cx.notify();
    }

    /// Asks again, sampling another way.
    pub(in crate::display::ui) fn retry_assist(&mut self, cx: &mut Context<Self>) {
        let Some(job) = self.assist.job.as_mut() else {
            return;
        };
        if matches!(job.target, Target::Reply) && job.task.needs_draft() {
            // Taking the text failed: nothing to ask about.
            return;
        }
        job.attempt = job.attempt.saturating_add(1);
        self.run_assist(cx);
    }

    /// The text at `target` now, where the editor shows the same kind of
    /// text it was taken from.
    fn text_at(&self, target: &Target, cx: &App) -> Option<String> {
        match target {
            Target::Rich(stretches) if self.draft.formatted && !self.editing_source() => {
                Some(self.rich.read(cx).stretches_text(stretches))
            }
            Target::Plain(range) if !self.draft.formatted => self
                .body
                .read(cx)
                .value()
                .get(range.clone())
                .map(str::to_owned),
            _ => None,
        }
    }

    /// Puts the rewritten text in place of what it was written from, as
    /// one step to undo, where that is still there as it was taken
    /// (elsewhere in plain text, where it is there once); otherwise says
    /// the text changed.
    pub(in crate::display::ui) fn apply_assist(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(job) = self.assist.job.as_ref() else {
            return;
        };
        let JobState::Done {
            written:
                Written {
                    answer: Answer::Rewritten(with),
                    ..
                },
            ..
        } = &job.state
        else {
            return;
        };
        let with = with.clone();
        let mut target = job.target.clone();
        let taken = job.text.clone();
        if self.text_at(&target, cx).as_deref() != Some(taken.as_str()) {
            // Plain text that moved: found once elsewhere, it goes there.
            let body = self.body.read(cx).value().to_string();
            let moved = match target {
                Target::Plain(_) if !self.draft.formatted && !taken.is_empty() => {
                    let mut found = body.match_indices(&taken);
                    match (found.next(), found.next()) {
                        (Some((at, _)), None) => Some(Target::Plain(at..at + taken.len())),
                        _ => None,
                    }
                }
                _ => None,
            };
            match moved {
                Some(t) => target = t,
                None => {
                    if let Some(job) = self.assist.job.as_mut() {
                        job.state = JobState::Failed {
                            error: t!("composer-assist-changed").into(),
                            download: false,
                        };
                    }
                    cx.notify();
                    return;
                }
            }
        }
        self.assist.job = None;
        self.preview = false;
        match target {
            Target::Rich(stretches) => {
                self.rich.update(cx, |r, cx| {
                    r.replace_stretches(&stretches, &taken, &with, Some(window), cx);
                    r.focus(window, cx);
                });
            }
            Target::Plain(range) => {
                let cursor = range.start + with.len();
                self.edit(range, &with, cursor, window, cx);
                self.put_cursor(cursor, window, cx);
            }
            Target::Reply => {}
        }
        cx.notify();
    }

    /// Puts suggested reply `i` where the writer writes.
    pub(in crate::display::ui) fn use_suggested_reply(
        &mut self,
        i: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(job) = self.assist.job.as_ref() else {
            return;
        };
        let JobState::Done {
            written:
                Written {
                    answer: Answer::Replies(replies),
                    ..
                },
            ..
        } = &job.state
        else {
            return;
        };
        let Some(text) = replies.get(i).cloned() else {
            return;
        };
        self.assist.job = None;
        self.preview = false;
        self.insert_reply_text(&text, window, cx);
        cx.notify();
    }

    /// Whether the person has written anything yet (outside the quote and
    /// signature).
    fn written_nothing(&self, cx: &App) -> bool {
        if self.draft.formatted {
            let doc = &self.rich.read(cx).doc;
            return doc
                .written_range()
                .all(|i| !doc.block(i).text().chars().any(char::is_alphanumeric));
        }
        let body = self.body.read(cx).value().to_string();
        let range = crate::manage::composing::written_range_signed(&body, &self.draft.signature);
        !body[range].chars().any(char::is_alphanumeric)
    }

    /// Suggests replies as a reply opens, where Settings says so and
    /// nothing is written yet.
    pub(in crate::display::ui) fn suggest_replies_on_open(&mut self, cx: &mut Context<Self>) {
        if !self.assist.replies_on_open
            || !self.assist_offered()
            || !self.answers_message()
            || self.assist.job.is_some()
            || !self.written_nothing(cx)
        {
            return;
        }
        self.launch_assist(Task::Replies, Ok((Target::Reply, String::new())), cx);
    }

    // Drawing.

    /// The footer's writing help button, while it is offered.
    pub(super) fn assist_button(&self, cx: &Context<Self>) -> Option<Stateful<Div>> {
        if !self.assist_offered() {
            return None;
        }
        Some(self.icon_button(
            "assist",
            "sparkles",
            t!("composer-assist"),
            self.assist.menu_open || self.assist.job.is_some(),
            cx,
            |t, _, cx| {
                t.assist.menu_open = !t.assist.menu_open;
                cx.notify();
            },
        ))
    }

    /// The menu of tasks.
    pub(super) fn assist_menu(&self, cx: &Context<Self>) -> Option<Stateful<Div>> {
        if !self.assist.menu_open || !self.assist_offered() {
            return None;
        }
        let c = self.colors;
        let mobile = self.mobile;
        let mut menu = self
            .popup("assist-menu", 280., cx, |t, cx| {
                t.assist.menu_open = false;
                cx.notify();
            })
            .role(Role::Menu)
            .aria_label(t!("composer-assist"))
            .child(
                div()
                    .px_2()
                    .pt_1()
                    .text_size(px(11.))
                    .text_color(rgb(c.muted))
                    .child(t!("composer-assist-menu-caption")),
            );
        for task in self.assist_tasks() {
            let id = SharedString::from(format!("assist-{}", task.id()));
            let selector = format!("assist-{}", task.id());
            menu = menu.child(
                div()
                    .id(id)
                    .debug_selector(move || selector.clone())
                    .role(Role::MenuItem)
                    .aria_label(task_label(task))
                    .focusable()
                    .tab_stop(true)
                    .focus_visible(move |s| s.border_2().border_color(rgb(c.accent)))
                    .h(px(if mobile {
                        super::super::mobile::TOUCH
                    } else {
                        30.
                    }))
                    .px_2()
                    .flex()
                    .items_center()
                    .gap_2()
                    .rounded(px(radius_sm()))
                    .cursor_pointer()
                    .text_size(px(if mobile { 17. } else { 13. }))
                    .hover(move |s| s.bg(rgb(c.soft)))
                    .child(icon_el(
                        task_icon(task),
                        if mobile { 22. } else { 14. },
                        if mobile { c.accent } else { c.muted },
                    ))
                    .child(div().flex_1().min_w_0().truncate().child(task_label(task)))
                    .on_click(cx.listener(move |t, _, w, cx| t.start_assist(task, w, cx))),
            );
        }
        Some(menu)
    }

    /// A button of the panel's.
    fn assist_action(
        &self,
        id: &'static str,
        label: &str,
        primary: bool,
        cx: &Context<Self>,
        click: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> Stateful<Div> {
        let c = self.colors;
        div()
            .id(id)
            .debug_selector(move || id.to_owned())
            .role(Role::Button)
            .aria_label(label.to_owned())
            .focusable()
            .tab_stop(true)
            .focus_visible(move |s| s.border_2().border_color(rgb(c.accent)))
            .h(px(if self.mobile {
                super::super::mobile::TOUCH
            } else {
                30.
            }))
            .px_3()
            .flex()
            .items_center()
            .rounded(px(radius_sm()))
            .cursor_pointer()
            .text_size(px(13.))
            .font_weight(FontWeight::MEDIUM)
            .when(primary, |d| {
                d.bg(rgb(c.accent))
                    .text_color(rgb(c.on_accent))
                    .hover(move |s| s.bg(rgb(c.accent_hover)))
            })
            .when(!primary, |d| {
                d.border_1()
                    .border_color(rgb(c.border))
                    .hover(move |s| s.bg(rgb(c.soft)))
            })
            .child(label.to_owned())
            .on_click(cx.listener(move |t, _, w, cx| click(t, w, cx)))
    }

    /// The panel: the task, how it goes, and what came back with what can
    /// be done with it.
    pub(super) fn assist_panel(&self, cx: &Context<Self>) -> Option<Stateful<Div>> {
        let job = self.assist.job.as_ref()?;
        let c = self.colors;
        let task = job.task;
        let text_box = || {
            self.assist
                .scroll_boxes
                .column("assist-text")
                .debug_selector(|| "assist-text".into())
                .max_h(px(260.))
                .p_2()
                .rounded(px(radius_sm()))
                .bg(rgb(c.surface))
                .border_1()
                .border_color(rgb(c.border))
                .text_size(px(13.))
        };
        let note = |text: String| {
            div()
                .text_size(px(11.))
                .text_color(rgb(c.muted))
                .child(text)
        };
        let mut body = div().flex().flex_col().gap_2();
        let mut actions = div().flex().flex_wrap().justify_end().gap_2();
        match &job.state {
            JobState::Working(_) => {
                body = body.child(
                    div()
                        .id("assist-working")
                        .debug_selector(|| "assist-working".into())
                        .role(Role::Label)
                        .aria_live(Live::Polite)
                        .text_size(px(12.))
                        .text_color(rgb(c.muted))
                        .child(t!("composer-assist-working")),
                );
                actions = actions.child(self.assist_action(
                    "assist-stop",
                    t!("composer-assist-stop"),
                    false,
                    cx,
                    |t, _, cx| t.close_assist(cx),
                ));
            }
            JobState::Failed { error, download } => {
                body = body.child(
                    div()
                        .id("assist-error")
                        .debug_selector(|| "assist-error".into())
                        .text_size(px(12.))
                        .text_color(rgb(c.danger))
                        .child(error.clone()),
                );
                if *download {
                    actions = actions.child(self.assist_action(
                        "assist-settings",
                        t!("composer-assist-open-settings"),
                        true,
                        cx,
                        |t, _, cx| {
                            t.assist.job = None;
                            cx.emit(ComposerEvent::AssistSettings);
                            cx.notify();
                        },
                    ));
                } else if !job.text.is_empty() || task == Task::Replies {
                    actions = actions.child(self.assist_action(
                        "assist-retry",
                        t!("composer-assist-try-again"),
                        false,
                        cx,
                        |t, _, cx| t.retry_assist(cx),
                    ));
                }
            }
            JobState::Done {
                written,
                shown,
                marks,
                changes,
            } => {
                match &written.answer {
                    Answer::Unchanged => {
                        body = body.child(
                            div()
                                .id("assist-unchanged")
                                .debug_selector(|| "assist-unchanged".into())
                                .text_size(px(13.))
                                .child(t!("composer-assist-unchanged")),
                        );
                    }
                    Answer::Replies(replies) => {
                        let mut list = div()
                            .id("assist-replies")
                            .debug_selector(|| "assist-replies".into())
                            .role(Role::List)
                            .flex()
                            .flex_col()
                            .gap_1();
                        for (i, reply) in replies.iter().enumerate() {
                            let selector = format!("assist-reply-{i}");
                            list = list.child(
                                div()
                                    .id(SharedString::from(selector.clone()))
                                    .debug_selector(move || selector.clone())
                                    .role(Role::Button)
                                    .aria_label(reply.clone())
                                    .focusable()
                                    .tab_stop(true)
                                    .focus_visible(move |s| {
                                        s.border_2().border_color(rgb(c.accent))
                                    })
                                    .min_h(px(if self.mobile {
                                        super::super::mobile::TOUCH
                                    } else {
                                        30.
                                    }))
                                    .px_3()
                                    .py_1()
                                    .flex()
                                    .items_center()
                                    .rounded(px(radius_md()))
                                    .border_1()
                                    .border_color(rgb(c.border))
                                    .bg(rgb(c.surface))
                                    .cursor_pointer()
                                    .hover(move |s| s.bg(rgb(c.soft)))
                                    .text_size(px(13.))
                                    .child(reply.clone())
                                    .on_click(cx.listener(move |t, _, w, cx| {
                                        t.use_suggested_reply(i, w, cx)
                                    })),
                            );
                        }
                        body = body.child(list);
                    }
                    Answer::Rewritten(text) if !marks.is_empty() => {
                        let highlights = marks.iter().map(|(range, change)| {
                            let style = match change {
                                diff::Change::Added => HighlightStyle {
                                    color: Some(rgb(c.success).into()),
                                    underline: Some(UnderlineStyle {
                                        thickness: px(1.),
                                        ..Default::default()
                                    }),
                                    ..Default::default()
                                },
                                _ => HighlightStyle {
                                    color: Some(rgb(c.danger).into()),
                                    strikethrough: Some(StrikethroughStyle {
                                        thickness: px(1.),
                                        ..Default::default()
                                    }),
                                    ..Default::default()
                                },
                            };
                            (range.clone(), style)
                        });
                        body = body
                            .child(note(t!("composer-assist-changes", count = *changes)))
                            .child(
                                text_box()
                                    .role(Role::Label)
                                    // Read as the corrected text.
                                    .aria_label(text.clone())
                                    .child(
                                        StyledText::new(shown.clone()).with_highlights(highlights),
                                    ),
                            );
                    }
                    Answer::Rewritten(text) => {
                        body = body.child(
                            text_box()
                                .role(Role::Label)
                                .aria_label(text.clone())
                                .child(shown.clone()),
                        );
                    }
                }
                body = body.child(note(t!(
                    "composer-assist-written-by",
                    service = written.service.label()
                )));
                actions = actions.child(self.assist_action(
                    "assist-retry",
                    t!("composer-assist-try-again"),
                    false,
                    cx,
                    |t, _, cx| t.retry_assist(cx),
                ));
                if matches!(written.answer, Answer::Rewritten(_)) {
                    actions = actions.child(self.assist_action(
                        "assist-replace",
                        t!("composer-assist-replace"),
                        true,
                        cx,
                        |t, w, cx| t.apply_assist(w, cx),
                    ));
                }
            }
        }
        Some(
            self.popup("assist-panel", 460., cx, |t, cx| {
                // A press outside lets go of a suggestion, not of one
                // still being written.
                if !matches!(
                    t.assist.job.as_ref().map(|j| &j.state),
                    Some(JobState::Working(_))
                ) {
                    t.close_assist(cx);
                }
            })
            .role(Role::Dialog)
            .aria_label(task_label(task))
            .p_3()
            .gap_3()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(icon_el("sparkles", 15., c.accent))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(px(14.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(task_label(task)),
                    )
                    .child(self.icon_button(
                        "assist-close",
                        "close",
                        t!("composer-assist-close"),
                        false,
                        cx,
                        |t, _, cx| t.close_assist(cx),
                    )),
            )
            .child(body)
            .child(note(t!("composer-assist-on-device").to_owned()))
            .child(actions),
        )
    }
}

#[cfg(test)]
impl Composer {
    /// Delivers what the task shown came to, as the model would have.
    pub(in crate::display::ui) fn assist_answer(
        &mut self,
        result: anyhow::Result<Written>,
        cx: &mut Context<Self>,
    ) {
        let Some((id, cancel, pieces)) = self.assist.job.as_ref().and_then(|j| match &j.state {
            JobState::Working(c) => {
                let pieces = result
                    .as_ref()
                    .map(|w| changes_of(j.task, &j.text, w))
                    .unwrap_or_default();
                Some((j.id, c.clone(), pieces))
            }
            _ => None,
        }) else {
            return;
        };
        self.assist_done(id, &cancel, result.map(|w| (w, pieces)), cx);
    }
    /// The text the task shown works on, and whether it is still working.
    pub(in crate::display::ui) fn assist_state(&self) -> Option<(Task, String, bool)> {
        self.assist.job.as_ref().map(|j| {
            (
                j.task,
                j.text.clone(),
                matches!(j.state, JobState::Working(_)),
            )
        })
    }
    /// The flag the task shown would stop by.
    pub(in crate::display::ui) fn assist_flag(&self) -> Option<Arc<AtomicBool>> {
        match &self.assist.job.as_ref()?.state {
            JobState::Working(c) => Some(c.clone()),
            _ => None,
        }
    }
    /// How many places the answer shown changes, and the text it shows.
    pub(in crate::display::ui) fn assist_changes(&self) -> Option<(usize, String)> {
        match &self.assist.job.as_ref()?.state {
            JobState::Done { changes, shown, .. } => Some((*changes, shown.to_string())),
            _ => None,
        }
    }
    /// Why the task shown failed, if it did.
    pub(in crate::display::ui) fn assist_error(&self) -> Option<String> {
        match &self.assist.job.as_ref()?.state {
            JobState::Failed { error, .. } => Some(error.clone()),
            _ => None,
        }
    }
}
