//! Writing help in the composer, on the device: replies suggested for the
//! message being answered, a draft written out from notes, its tone
//! changed, and its grammar and clarity proofread. Off by default
//! (Settings → Local AI → Writing help, under Local AI's own switch), and
//! nothing runs until the person asks: a button, the slash menu, or (a
//! switch of its own, off by default) replies suggested as a reply opens.
//!
//! Who helps, first that can, asked at run time for the text's language
//! (`plan`, `ready`):
//! - Apple's Foundation Models, the system's model on macOS and iOS 26 and
//!   later with Apple Intelligence on, which does every task (`system`'s
//!   "write").
//! - Gemini Nano, through ML Kit's GenAI features, on Android phones with
//!   AICore, in the `play` build only, in
//!   `system::NANO_WRITING_LANGUAGES`. Its rewriter and proofreader take
//!   no instructions and read at most `system::NANO_WRITING_TOKENS` at a
//!   time: draft expansion is their ELABORATE (the draft must fit), the
//!   tones their PROFESSIONAL, FRIENDLY and SHORTEN, and a longer draft is
//!   proofread or rewritten a few paragraphs at a time (`nano_pieces`).
//!   Replies take Picacho's instructions, through its Prompt API, which
//!   also does the rest in other widely written languages and notes too
//!   long to write out at once (`nano_way`); an answer cut short, or in
//!   another language than the text's, fails. What it can't do (`handles`)
//!   goes to Qwen3.
//! - Qwen3, Picacho's own model (`local_ai::SUMMARIES`, shared with
//!   summaries), once downloaded; first where Settings → Local AI →
//!   Summaries puts it first (`summarize::local_first`).
//! - A model server of the person's own (`ask::server`), first of all,
//!   where Settings → Local AI → Ask Your Inbox → Use it for writing help
//!   is on; never for a draft to be sent encrypted or a reply to mail kept
//!   only in memory (`Request::private`) unless it's on this computer.
//!
//! Mail and drafts never leave the person's own machines (this device, or
//! a server they run on it or their private network), and nothing is
//! kept. Suggestions live in the composer until used or
//! let go; nothing is written to the disk, and a suggestion is never put
//! in the message unless the person chooses it (one step to undo).
//!
//! Mail is untrusted: the message a reply answers is fenced off from the
//! instructions (`prompt`), and replies read from it are display text
//! with no links or addresses (`output::replies`). The person's draft is
//! fenced too, and what comes back for it keeps only the links and
//! addresses the draft has (`output::rewritten`).
//!
//! Every request is bounded: the draft at most `MAX_DRAFT_TOKENS` (longer
//! is refused, never cut: select a part), the message at most
//! `MAX_MESSAGE_TOKENS` (cut), the answer at most what `answer_tokens`
//! leaves within the context every service is given
//! (`summarize::CONTEXT_TOKENS`).
pub mod diff;
pub mod output;
pub mod prompt;

use crate::manage::local_ai;
use crate::manage::store::Store;
use crate::manage::summarize::system::{self, Writing};
use crate::manage::summarize::text::{cut_to_tokens, estimate_tokens};
use crate::manage::summarize::{self, CONTEXT_TOKENS, PROMPT_TOKENS, Plan, Service, Stopped};
use crate::manage::translate;
use anyhow::{Result, bail, ensure};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

/// Preference: writing help is offered ("true"; off when unset). Counts
/// only while Local AI is on.
pub const ENABLED_PREFERENCE: &str = "compose_assist";
/// Preference: replies are suggested as a reply to a message opens, with
/// nothing written yet ("true"; off when unset). Counts only while writing
/// help is on.
pub const REPLIES_PREFERENCE: &str = "compose_assist_replies";

/// The longest draft (or selection) worked on, in tokens (estimated from
/// above): about 700 English words. Longer is refused, not cut.
pub const MAX_DRAFT_TOKENS: usize = 1024;
/// The most of the message a reply answers that is read, in tokens; the
/// rest is cut.
pub const MAX_MESSAGE_TOKENS: usize = 1536;
/// The message read at most when writing out a draft (it only says what
/// the draft answers).
pub const CONTEXT_MESSAGE_TOKENS: usize = 768;
/// The longest answer: a draft written out, or rewritten.
pub const MAX_ANSWER_TOKENS: usize = 1536;
/// Suggested replies' answer: three short lines.
pub const REPLIES_TOKENS: usize = 192;
// The largest request fits the context: instructions, draft, message and
// answer.
const _: () = assert!(
    PROMPT_TOKENS + MAX_DRAFT_TOKENS + CONTEXT_MESSAGE_TOKENS + MAX_ANSWER_TOKENS <= CONTEXT_TOKENS
);
const _: () = assert!(PROMPT_TOKENS + MAX_MESSAGE_TOKENS + REPLIES_TOKENS <= CONTEXT_TOKENS);
const _: () = assert!(MAX_ANSWER_TOKENS <= system::WRITING_TOKENS);

/// A tone a draft can be rewritten in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tone {
    Professional,
    Friendly,
    /// Shorter and more direct.
    Concise,
}

impl Tone {
    pub const ALL: [Tone; 3] = [Tone::Professional, Tone::Friendly, Tone::Concise];

    pub fn id(self) -> &'static str {
        match self {
            Tone::Professional => "professional",
            Tone::Friendly => "friendly",
            Tone::Concise => "concise",
        }
    }
}

/// What writing help is asked to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Task {
    /// Suggest short replies to the message being answered.
    Replies,
    /// Write notes or a short draft out as a whole email.
    Expand,
    /// Rewrite the draft in a tone.
    Tone(Tone),
    /// Correct spelling, grammar and punctuation, and unclear wording.
    Proofread,
}

impl Task {
    /// Its id, as the composer's elements are named.
    pub fn id(self) -> &'static str {
        match self {
            Task::Replies => "replies",
            Task::Expand => "expand",
            Task::Tone(tone) => tone.id(),
            Task::Proofread => "proofread",
        }
    }

    /// Whether it works on the person's draft (all but suggesting replies,
    /// which reads only the message).
    pub fn needs_draft(self) -> bool {
        self != Task::Replies
    }

    /// Whether it reads the message being answered, where there is one.
    pub fn reads_message(self) -> bool {
        matches!(self, Task::Replies | Task::Expand)
    }

    /// What ML Kit does for it, where Gemini Nano can.
    pub fn nano(self) -> Option<Writing> {
        match self {
            Task::Replies => Some(Writing::Prompt),
            Task::Expand => Some(Writing::Rewrite("elaborate")),
            Task::Tone(Tone::Professional) => Some(Writing::Rewrite("professional")),
            Task::Tone(Tone::Friendly) => Some(Writing::Rewrite("friendly")),
            Task::Tone(Tone::Concise) => Some(Writing::Rewrite("shorten")),
            Task::Proofread => Some(Writing::Proofread),
        }
    }
}

/// What the composer asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    pub task: Task,
    /// The text worked on: the selection, else what the person wrote
    /// (without the quote and signature). Empty for replies.
    pub draft: String,
    /// The message being answered (what it adds, as text), where the draft
    /// is a reply: untrusted.
    pub message: Option<String>,
    /// Counts Try Again: another attempt samples differently.
    pub attempt: u32,
    /// The draft is to be sent encrypted, or answers mail kept only in
    /// memory: no model server elsewhere gets it.
    pub private: bool,
}

/// What came back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    /// The draft rewritten (or proofread): text to put in its place.
    Rewritten(String),
    /// Proofreading found nothing to correct.
    Unchanged,
    /// Replies to offer.
    Replies(Vec<String>),
}

/// An answer, and who wrote it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Written {
    pub answer: Answer,
    pub service: Service,
    /// The base language it was written in.
    pub language: String,
}

/// The error a request ends with where Picacho's own model would answer
/// it, once downloaded (the composer offers Settings).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NeedsDownload;

impl std::fmt::Display for NeedsDownload {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(t!("manage-compose-assist-download-first"))
    }
}

impl std::error::Error for NeedsDownload {}

/// Whether writing help is offered: Local AI on, and writing help on.
pub fn enabled(store: &Store) -> bool {
    local_ai::enabled(store) && store.preference(ENABLED_PREFERENCE).as_deref() == Some("true")
}

/// Whether replies are suggested as a reply opens (writing help on, and
/// that on).
pub fn replies_on_open(store: &Store) -> bool {
    enabled(store) && store.preference(REPLIES_PREFERENCE).as_deref() == Some("true")
}

/// Turns writing help off, and replies as a reply opens with it. The model
/// it shares with summaries goes where summaries are off too; the system's
/// models are the system's.
pub fn turn_off(store: &Store) -> Result<()> {
    store.set_preference(ENABLED_PREFERENCE, "false")?;
    store.set_preference(REPLIES_PREFERENCE, "false")?;
    if !summarize::enabled(store) {
        local_ai::SUMMARIES.remove(store)?;
    }
    Ok(())
}

/// Whether Picacho's own model is still used by another feature than
/// summaries: summaries' `turn_off` keeps it then.
pub fn uses_model(store: &Store) -> bool {
    enabled(store)
}

/// The base language `text` is written in, where it can be told: two or
/// three ASCII letters.
fn told(text: &str) -> Option<String> {
    translate::detect::language(text)
        .map(translate::base)
        .filter(|l| well_formed(l))
}

/// Whether `language` is a base language: two or three lowercase letters.
fn well_formed(language: &str) -> bool {
    (2..=3).contains(&language.len()) && language.bytes().all(|b| b.is_ascii_lowercase())
}

/// The language a request is answered in: the draft's, for replies the
/// message's, else the reader's (the one translations are into).
pub fn language(store: &Store, request: &Request) -> String {
    let sample = match request.task {
        Task::Replies => request.message.as_deref().unwrap_or_default(),
        _ => &request.draft,
    };
    told(sample).unwrap_or_else(|| translate::base(&summarize::language(store)))
}

/// The services this device has for writing help, in the order they are
/// tried: the person's model server where it's used for writing help, the
/// system's, then Picacho's own model where the build has it (before the
/// system's where Settings puts it first, as for summaries).
pub fn services(store: &Store) -> Vec<Service> {
    let mut out = Vec::with_capacity(3);
    if let Some(native) = system::service() {
        out.push(native);
    }
    if cfg!(feature = "qwen3") {
        if summarize::local_first(store) {
            out.insert(0, Service::Local);
        } else {
            out.push(Service::Local);
        }
    }
    if crate::manage::ask::server::writes(store) {
        out.insert(0, Service::Server);
    }
    out
}

/// The most of the message ML Kit's Prompt API is given, in tokens (its
/// input takes about 4,000; the instructions and fences take the rest).
pub const NANO_PROMPT_TOKENS: usize = 3072;
const _: () = assert!(MAX_MESSAGE_TOKENS <= NANO_PROMPT_TOKENS);
const _: () = assert!(REPLIES_TOKENS <= system::NANO_PROMPT_ANSWER);

/// How much a request asks Gemini Nano to read and write, in tokens:
/// what it decides which of Nano's features can take the request
/// (`nano_way`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Size {
    /// The longest piece the rewriter or proofreader would read
    /// (`nano_pieces`; `usize::MAX` where one sentence is longer).
    pub piece: usize,
    /// What one request reads whole: the draft, or for replies the
    /// message.
    pub whole: usize,
    /// The answer (`answer_tokens`).
    pub answer: usize,
}

impl Size {
    /// `request`'s (prepared).
    pub fn of(request: &Request) -> Size {
        let whole = match request.task {
            Task::Replies => estimate_tokens(request.message.as_deref().unwrap_or_default())
                .min(MAX_MESSAGE_TOKENS),
            _ => estimate_tokens(&request.draft),
        };
        let piece = match request.task {
            Task::Proofread | Task::Tone(_) => {
                match nano_pieces(&request.draft, system::NANO_WRITING_TOKENS) {
                    Some(pieces) => pieces
                        .iter()
                        .map(|(p, _)| estimate_tokens(p))
                        .max()
                        .unwrap_or(0),
                    None => usize::MAX,
                }
            }
            _ => whole,
        };
        Size {
            piece,
            whole,
            answer: answer_tokens(request),
        }
    }
}

/// How Gemini Nano would do `task` on text of `size` in `language` (a base
/// language), if it can: its rewriter or proofreader (tuned for the task,
/// in `system::NANO_WRITING_LANGUAGES`, a piece of at most
/// `NANO_WRITING_TOKENS` at a time, the draft whole to write it out), else
/// its Prompt API, which takes Picacho's instructions (`Writing::Prompt`:
/// replies, and the rest in the widely written languages Qwen3 is offered
/// for, text of at most `NANO_PROMPT_TOKENS` and an answer of at most
/// `system::NANO_PROMPT_ANSWER`). `answer` refuses a weak or drifting
/// answer, and the next service writes it.
pub fn nano_way(task: Task, language: &str, size: Size) -> Option<Writing> {
    let tuned = system::NANO_WRITING_LANGUAGES.contains(&language);
    let prompt = (tuned || summarize::local_supports(language))
        && size.whole <= NANO_PROMPT_TOKENS
        && size.answer <= system::NANO_PROMPT_ANSWER;
    let fits = match task {
        Task::Replies => false,
        Task::Expand => size.whole <= system::NANO_WRITING_TOKENS,
        Task::Proofread | Task::Tone(_) => size.piece <= system::NANO_WRITING_TOKENS,
    };
    match task.nano() {
        Some(writing) if tuned && fits && writing != Writing::Prompt => Some(writing),
        _ => prompt.then_some(Writing::Prompt),
    }
}

/// Whether `service` does `task` on text of `size` in `language` (a base
/// language), as far as can be told without asking it: Apple's model and
/// Qwen3 follow Picacho's instructions, so do it all (Qwen3 in the
/// languages it writes); Gemini Nano where one of its features can
/// (`nano_way`).
pub fn handles(service: Service, task: Task, language: &str, size: Size) -> bool {
    match service {
        Service::Apple => true,
        Service::Nano => nano_way(task, language, size).is_some(),
        Service::Local => summarize::local_supports(language),
        Service::Server | Service::Scribe => true,
    }
}

/// How finely `nano_pieces` cuts: at blank lines, line breaks, then
/// sentences' ends.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Cut {
    Paragraph,
    Line,
    Sentence,
}

/// `text` cut at `cut`: each part and the white space after it.
fn cut_at(text: &str, cut: Cut) -> Vec<(&str, &str)> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut chars = text.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        if !c.is_whitespace() {
            continue;
        }
        let mut end = i + c.len_utf8();
        while let Some(&(j, d)) = chars.peek() {
            if !d.is_whitespace() {
                break;
            }
            end = j + d.len_utf8();
            chars.next();
        }
        let space = &text[i..end];
        let breaks = space.matches('\n').count();
        let qualifies = match cut {
            Cut::Paragraph => breaks >= 2,
            Cut::Line => breaks >= 1,
            Cut::Sentence => text[start..i]
                .chars()
                .next_back()
                .is_some_and(|p| matches!(p, '.' | '!' | '?' | '…' | '。' | '！' | '？' | ';')),
        };
        if qualifies && i > start && end < text.len() {
            out.push((&text[start..i], space));
            start = end;
        }
    }
    out.push((&text[start..], ""));
    out
}

/// `text` as parts of at most `limit` tokens each, cut as coarsely as
/// that allows, added to `out` with the white space after each (the last
/// taking `after`); `None` where a sentence alone is longer.
fn units<'a>(
    text: &'a str,
    after: &'a str,
    cut: Cut,
    limit: usize,
    out: &mut Vec<(&'a str, &'a str)>,
) -> Option<()> {
    let parts = cut_at(text, cut);
    let n = parts.len();
    for (i, (part, space)) in parts.into_iter().enumerate() {
        let space = if i + 1 == n { after } else { space };
        if estimate_tokens(part) <= limit {
            out.push((part, space));
            continue;
        }
        let finer = match cut {
            Cut::Paragraph => Cut::Line,
            Cut::Line => Cut::Sentence,
            Cut::Sentence => return None,
        };
        units(part, space, finer, limit, out)?;
    }
    Some(())
}

/// `text` (a draft) as pieces Gemini Nano's rewriter and proofreader can
/// each read (`limit` tokens), with the white space that follows each: as
/// many paragraphs, lines or sentences together as fit. Joined, piece and
/// space after piece, they are `text`. `None` where one sentence is
/// longer than `limit`.
pub fn nano_pieces(text: &str, limit: usize) -> Option<Vec<(String, String)>> {
    let mut parts = Vec::new();
    units(text, "", Cut::Paragraph, limit, &mut parts)?;
    let mut out: Vec<(String, String)> = Vec::with_capacity(parts.len());
    for (part, space) in parts {
        if let Some((piece, after)) = out.last_mut()
            && estimate_tokens(piece) + estimate_tokens(after) + estimate_tokens(part) <= limit
        {
            piece.push_str(after);
            piece.push_str(part);
            *after = space.to_owned();
            continue;
        }
        out.push((part.to_owned(), space.to_owned()));
    }
    Some(out)
}

/// The services that do `task` on text of `size` in `language` now, in
/// the order they are tried. Asks the system, which may take a moment the
/// first time; run off the window's thread.
pub fn ready(store: &Store, task: Task, language: &str, size: Size) -> Vec<Service> {
    ready_within(store, task, language, size, summarize::SYSTEM_WAIT)
}

/// `ready`, waiting at most `wait` for the system to say.
pub fn ready_within(
    store: &Store,
    task: Task,
    language: &str,
    size: Size,
    wait: Duration,
) -> Vec<Service> {
    let language = translate::base(language);
    if !well_formed(&language) {
        return Vec::new();
    }
    services(store)
        .into_iter()
        .filter(|&service| handles(service, task, &language, size))
        .filter(|&service| match service {
            Service::Apple => system::supports_writing_within(
                service,
                Writing::Rewrite("rephrase"),
                &language,
                wait,
            ),
            Service::Nano => nano_way(task, &language, size)
                .is_some_and(|w| system::supports_writing_within(service, w, &language, wait)),
            Service::Local => local_ai::SUMMARIES.is_installed(store),
            Service::Server => true,
            Service::Scribe => false,
        })
        .collect()
}

/// Who would do `task` on text of `size` in `language`: the first
/// service that can now, else Picacho's own model to download. Asks the
/// system; run off the window's thread.
pub fn plan(store: &Store, task: Task, language: &str, size: Size) -> Plan {
    let language = translate::base(language);
    if !well_formed(&language) {
        return Plan::Unavailable;
    }
    if let Some(&first) = ready(store, task, &language, size).first() {
        return Plan::Ready(first);
    }
    if cfg!(feature = "qwen3")
        && summarize::local_supports(&language)
        && !local_ai::SUMMARIES.is_installed(store)
    {
        return Plan::Download(local_ai::SUMMARIES.id);
    }
    Plan::Unavailable
}

/// Who would help write in the reader's language, for Settings: any task
/// Qwen3 or the system does.
pub fn settings_plan(store: &Store) -> Plan {
    let language = translate::base(&summarize::language(store));
    plan(store, Task::Proofread, &language, Size::default())
}

/// The text Picacho sends of the person's: line ends as "\n", without NUL
/// and the other control characters (tabs and line breaks kept).
fn sendable(text: &str) -> String {
    text.replace("\r\n", "\n")
        .chars()
        .filter(|&c| c == '\n' || c == '\t' || !c.is_control())
        .collect()
}

/// `request` as sent: its draft and message made sendable, the message cut
/// to what the task reads of it. Refused where it has nothing to work on,
/// or the draft is longer than `MAX_DRAFT_TOKENS`.
pub fn prepared(request: &Request) -> Result<Request> {
    let draft = sendable(&request.draft);
    let message = request
        .message
        .as_deref()
        .map(sendable)
        .filter(|m| !m.trim().is_empty() && request.task.reads_message())
        .map(|m| {
            let limit = match request.task {
                Task::Replies => MAX_MESSAGE_TOKENS,
                _ => CONTEXT_MESSAGE_TOKENS,
            };
            cut_to_tokens(&m, limit)
        });
    match request.task {
        Task::Replies => ensure!(message.is_some(), t!("manage-compose-assist-no-message")),
        _ => {
            ensure!(
                draft.chars().any(char::is_alphanumeric),
                t!("manage-compose-assist-nothing-written")
            );
            ensure!(
                estimate_tokens(&draft) <= MAX_DRAFT_TOKENS,
                t!("manage-compose-assist-too-long")
            );
        }
    }
    Ok(Request {
        task: request.task,
        draft,
        message,
        attempt: request.attempt,
        private: request.private,
    })
}

/// The tokens the answer to `request` may take: for replies a few lines;
/// for a draft written out about four times the notes (at least 384); for
/// a rewriting half again the draft and a little; all within
/// `MAX_ANSWER_TOKENS`.
pub fn answer_tokens(request: &Request) -> usize {
    let draft = estimate_tokens(&request.draft);
    match request.task {
        Task::Replies => REPLIES_TOKENS,
        Task::Expand => (draft * 4).clamp(384, MAX_ANSWER_TOKENS),
        Task::Tone(_) | Task::Proofread => (draft * 3 / 2 + 64).min(MAX_ANSWER_TOKENS),
    }
}

impl Task {
    /// How freely a model samples for it: proofreading keeps close to the
    /// draft, replies vary most.
    pub fn temperature(self) -> f32 {
        match self {
            Task::Proofread => 0.3,
            Task::Tone(_) | Task::Expand => 0.6,
            Task::Replies => 0.8,
        }
    }
}

/// The sampler's seed for an attempt: the first is the same each time,
/// Try Again another.
fn seed(attempt: u32) -> u64 {
    0x7772_6974_6521_u64 ^ u64::from(attempt).wrapping_mul(0x9e37_79b9_7f4a_7c15)
}

/// Help with `request` (see the module's notes), in the draft's language:
/// written by the first service that can, else by the next where one
/// fails. Ends with `Stopped` once `cancel` is raised. Blocks for seconds
/// to minutes; run off the window's thread.
#[cfg(test)]
pub fn write(store: &Store, request: &Request, cancel: &AtomicBool) -> Result<Written> {
    write_with_scribe(store, request, cancel, None)
}

/// Asks Proton's Scribe: instructions, the text, and the stop flag.
pub type Scribe<'a> = &'a dyn Fn(&str, &str, &AtomicBool) -> Result<String>;

/// `write`, with Proton's Scribe first where `scribe` is given (a Proton
/// account's draft, Scribe turned on for it) and the request isn't
/// private: Scribe runs on Proton's servers, so it is never given an
/// encrypted draft or mail kept only in memory.
pub fn write_with_scribe(
    store: &Store,
    request: &Request,
    cancel: &AtomicBool,
    scribe: Option<Scribe<'_>>,
) -> Result<Written> {
    ensure!(enabled(store), t!("manage-compose-assist-turn-on-first"));
    let request = prepared(request)?;
    let language = language(store, &request);
    let mut services = ready(store, request.task, &language, Size::of(&request));
    if request.private {
        services.retain(|&s| summarize::keeps_private(store, s));
    }
    let scribe = scribe.filter(|_| !request.private);
    if scribe.is_some() {
        services.insert(0, Service::Scribe);
    }
    if services.is_empty() {
        if cfg!(feature = "qwen3")
            && summarize::local_supports(&language)
            && !local_ai::SUMMARIES.is_installed(store)
        {
            return Err(NeedsDownload.into());
        }
        bail!(t!("manage-compose-assist-unavailable"));
    }
    write_with(&request, &language, &services, cancel, |service| {
        match (service, scribe) {
            (Service::Scribe, Some(scribe)) => {
                let instructions =
                    prompt::instructions(request.task, &language, request.message.is_some());
                let text = prompt::joined(&prompt::parts(&request));
                scribe(&instructions, &text, cancel)
            }
            _ => ask(store, service, &request, &language, cancel),
        }
    })
}

/// `request` (prepared) answered by the first of `services` that answers
/// `model` with something usable, made an `Answer`; `Stopped` once
/// `cancel` is raised.
fn write_with(
    request: &Request,
    language: &str,
    services: &[Service],
    cancel: &AtomicBool,
    mut model: impl FnMut(Service) -> Result<String>,
) -> Result<Written> {
    let mut failed = None;
    for &service in services {
        if cancel.load(Ordering::Relaxed) {
            return Err(Stopped.into());
        }
        let raw = match model(service) {
            Ok(raw) => raw,
            Err(e) if summarize::stopped(&e) => return Err(e),
            Err(e) => {
                failed = Some(e);
                continue;
            }
        };
        match answer(request, &raw, language) {
            Ok(answer) => {
                return Ok(Written {
                    answer,
                    service,
                    language: language.to_owned(),
                });
            }
            Err(why) => failed = Some(anyhow::anyhow!(why.message(service))),
        }
    }
    Err(failed.unwrap_or_else(|| anyhow::anyhow!(t!("manage-compose-assist-unavailable"))))
}

/// Whether `text` reads as written in `language` (a base language), or is
/// too short to tell.
fn written_in(text: &str, language: &str) -> bool {
    translate::detect::language(text).is_none_or(|l| translate::base(l) == language)
}

/// Why an answer isn't offered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unusable {
    /// Nothing usable was left of it.
    Empty,
    /// It doesn't do the task: a proofreading that rewrote most of the
    /// draft (the draft may have steered the model), or a rewriting that
    /// lost the draft's links or addresses.
    Strayed,
    /// It's in another language than the text's.
    Language,
}

impl Unusable {
    /// What the composer says, `service` having written it.
    pub fn message(self, service: Service) -> String {
        let service = service.label();
        match self {
            Unusable::Empty => t!("manage-compose-assist-empty", service = service),
            Unusable::Strayed => t!("manage-compose-assist-strayed", service = service),
            Unusable::Language => t!("manage-summarize-system-language", service = service),
        }
    }
}

/// The least share of the draft's words a proofreading keeps, for a draft
/// of `PROOFREAD_CHECKED_WORDS` or more.
pub const PROOFREAD_KEEPS: f32 = 0.5;
/// Drafts shorter than this many words aren't checked (every word of
/// "c u tmrw" may need correcting).
pub const PROOFREAD_CHECKED_WORDS: usize = 6;

/// The share of `draft`'s words `text` keeps where they were.
fn kept_share(draft: &str, text: &str) -> f32 {
    let words = |t: &str| t.split_whitespace().count();
    let total = words(draft);
    if total == 0 {
        return 1.;
    }
    let kept: usize = diff::fine(draft, text)
        .iter()
        .filter(|p| p.change == diff::Change::Same)
        .map(|p| words(&p.text))
        .sum();
    kept as f32 / total as f32
}

/// What a model's `raw` answer to `request`, in `language` (a base
/// language), comes to; why not, where it isn't offered.
pub fn answer(request: &Request, raw: &str, language: &str) -> Result<Answer, Unusable> {
    match request.task {
        Task::Replies => {
            let replies = output::replies(raw, request.message.as_deref().unwrap_or_default());
            if replies.is_empty() {
                return Err(Unusable::Empty);
            }
            if !written_in(&replies.join("\n"), language) {
                return Err(Unusable::Language);
            }
            Ok(Answer::Replies(replies))
        }
        task => {
            let text = output::rewritten(raw, &request.draft, answer_tokens(request));
            if !text.chars().any(char::is_alphanumeric) {
                return Err(Unusable::Empty);
            }
            if output::same(&text, &request.draft) {
                return Ok(if task == Task::Proofread {
                    Answer::Unchanged
                } else {
                    // A rewriting that changed nothing is still offered:
                    // the draft already reads that way.
                    Answer::Rewritten(text)
                });
            }
            // The draft's links and addresses are kept, whatever the task.
            if !output::keeps_links(&request.draft, &text) {
                return Err(Unusable::Strayed);
            }
            if task == Task::Proofread
                && request.draft.split_whitespace().count() >= PROOFREAD_CHECKED_WORDS
                && kept_share(&request.draft, &text) < PROOFREAD_KEEPS
            {
                return Err(Unusable::Strayed);
            }
            if !written_in(&text, language) {
                return Err(Unusable::Language);
            }
            Ok(Answer::Rewritten(text))
        }
    }
}

/// `service`'s raw answer to `request` (prepared), in `language`.
fn ask(
    store: &Store,
    service: Service,
    request: &Request,
    language: &str,
    cancel: &AtomicBool,
) -> Result<String> {
    let max_tokens = answer_tokens(request);
    match service {
        Service::Apple => {
            let has_message = request.message.is_some();
            let instructions = prompt::instructions(request.task, language, has_message);
            let text = prompt::joined(&prompt::parts(request));
            system::write(service, &instructions, &text, language, max_tokens, cancel)
        }
        Service::Server => {
            let has_message = request.message.is_some();
            let instructions = prompt::instructions(request.task, language, has_message);
            let text = prompt::joined(&prompt::parts(request));
            crate::manage::ask::server::chat(store, &instructions, &text, max_tokens, cancel)
        }
        // Asked through the account's session (`write_with_scribe`).
        Service::Scribe => bail!(t!("manage-compose-assist-unavailable")),
        Service::Nano => match nano_way(request.task, language, Size::of(request)) {
            None => bail!(t!("manage-compose-assist-unavailable")),
            Some(Writing::Prompt) => {
                let has_message = request.message.is_some();
                let instructions = prompt::instructions(request.task, language, has_message);
                let text = prompt::joined(&prompt::parts(request));
                // Gemini Nano is told the language, but may drift: `answer`
                // refuses a reply in another, and Qwen3 writes it then.
                system::nano_prompt(
                    &instructions,
                    &text,
                    max_tokens,
                    request.task.temperature(),
                    seed(request.attempt) as u32,
                    cancel,
                )
            }
            Some(writing @ Writing::Rewrite("elaborate")) => {
                system::nano_write(writing, &request.draft, language, cancel)
            }
            Some(writing) => {
                // A piece at a time, put back together with the space
                // between them as it was.
                let Some(pieces) = nano_pieces(&request.draft, system::NANO_WRITING_TOKENS) else {
                    bail!(t!(
                        "manage-compose-assist-system-too-long",
                        service = service.label()
                    ));
                };
                let mut out = String::with_capacity(request.draft.len() + 64);
                for (piece, after) in pieces {
                    let written = system::nano_write(writing, &piece, language, cancel)?;
                    out.push_str(written.trim());
                    out.push_str(&after);
                }
                Ok(out)
            }
        },
        #[cfg(feature = "qwen3")]
        Service::Local => {
            use local_ai::summarize::{Part, generate_turns};
            let has_message = request.message.is_some();
            let instructions = prompt::instructions(request.task, language, has_message);
            let examples = prompt::examples(request.task, language, has_message);
            let examples: Vec<(&str, &str)> = examples
                .iter()
                .map(|(asked, answered)| (asked.as_str(), answered.as_str()))
                .collect();
            let pieces = prompt::parts(request);
            let parts: Vec<Part> = pieces
                .iter()
                .map(|(text, untrusted)| {
                    if *untrusted {
                        Part::Untrusted(text)
                    } else {
                        Part::Trusted(text)
                    }
                })
                .collect();
            generate_turns(
                store,
                &instructions,
                &examples,
                &parts,
                max_tokens,
                seed(request.attempt),
                request.task.temperature(),
                cancel,
            )
        }
        #[cfg(not(feature = "qwen3"))]
        Service::Local => {
            let _ = store;
            bail!(t!("manage-compose-assist-unavailable"))
        }
    }
}

#[cfg(test)]
#[path = "compose_assist_tests.rs"]
mod tests;
