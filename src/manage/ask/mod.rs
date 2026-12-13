//! Ask Your Inbox: questions answered from mail, attachments, calendars and
//! notes on this computer, with citations to what each answer comes from
//! ("Compare the three contractor quotes from last month", "When does my
//! car insurance renew?"). Off by default (Settings → Local AI → Ask Your
//! Inbox, under Local AI's own switch).
//!
//! - What answers is found first, without a model (`retrieve`): the
//!   question's words in the full-text index, its meaning among the
//!   messages' vectors where Search by meaning is on, the time it names
//!   ("last month") narrowing both; then the passages of those messages,
//!   their attachments (a PDF page by page), events and notes that match,
//!   ranked and cut to what the model can read (`Budget`).
//! - A model then answers from those passages alone (`prompt`): each one
//!   fenced off as untrusted content with the markers `picacho message get`
//!   prints (`<<<untrusted_content id="S1">>>`), lines of its own that
//!   look like them changed, citation marks of its own made harmless, and
//!   told again after them that they're data. Who answers, the first that
//!   can (`engines`): a model server of the person's own (`server`), the
//!   system's model (Apple's Foundation Models, Gemini Nano's Prompt API),
//!   or Qwen3 where it is downloaded. Nothing is downloaded for it.
//! - What comes back is display text (`cite`): links and markup taken out,
//!   and citations kept only where they name a passage it was given, each
//!   opening the message, page, event or note it names.
//!
//! A model server off this computer (another on the network) never gets
//! what Picacho keeps only in memory: mail of zero-access mailboxes
//! (Proton, encrypted Pinal), mail encrypted end to end, and zero-access
//! calendars' and notebooks' items are left out for it. The organization's
//! policy decides how far mail may go (`policy::model_server_reach`).
pub mod cite;
pub mod prompt;
pub mod retrieve;
pub mod server;

use crate::manage::backend::Backend;
use crate::manage::local_ai;
use crate::manage::store::Store;
use crate::manage::summarize::{self, Stopped, system};
use crate::manage::translate;
use anyhow::{Result, ensure};
use std::sync::atomic::{AtomicBool, Ordering};

pub use cite::Answer;
pub use retrieve::{Target, Within};

/// Preference: questions are offered ("true"; off when unset). Counts
/// only while Local AI is on.
pub const ENABLED_PREFERENCE: &str = "ask_inbox";

/// The longest question read, in characters.
pub const MAX_QUESTION_CHARS: usize = 500;

/// Whether questions are offered: Local AI on, and Ask Your Inbox on.
pub fn enabled(store: &Store) -> bool {
    local_ai::enabled(store) && store.preference(ENABLED_PREFERENCE).as_deref() == Some("true")
}

/// Who answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Engine {
    /// A model server of the person's own (`server`).
    Server,
    /// Apple's Foundation Models.
    Apple,
    /// Gemini Nano, through ML Kit's Prompt API.
    Nano,
    /// Qwen3, run by Picacho.
    Local,
}

/// How much of a model's context goes where, in tokens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Budget {
    /// The passages, all together.
    pub sources: usize,
    /// One passage at most.
    pub per_source: usize,
    /// The most passages.
    pub most_sources: usize,
    /// The answer.
    pub answer: usize,
}

/// What the instructions, the question and the fences take, with room.
const PROMPT_TOKENS: usize = 900;

impl Engine {
    /// Its name, as the answer credits it (a product name, or the
    /// server's model).
    pub fn label(self, store: &Store) -> String {
        match self {
            Engine::Server => server::settings(store).model,
            Engine::Apple => summarize::Service::Apple.label().to_owned(),
            Engine::Nano => summarize::Service::Nano.label().to_owned(),
            Engine::Local => summarize::Service::Local.label().to_owned(),
        }
    }

    /// What it reads and writes: a server as large as Settings says; the
    /// system's models and Qwen3 about 4,000 tokens (ML Kit's Prompt API
    /// takes about 3,000 in).
    pub fn budget(self, store: &Store) -> Budget {
        let (context, answer) = match self {
            Engine::Server => (server::settings(store).context(), 900),
            Engine::Apple | Engine::Local => (summarize::CONTEXT_TOKENS, 450),
            Engine::Nano => (
                crate::manage::compose_assist::NANO_PROMPT_TOKENS + 450,
                450.min(system::NANO_PROMPT_ANSWER),
            ),
        };
        let sources = context.saturating_sub(answer + PROMPT_TOKENS);
        let large = context >= 16_000;
        Budget {
            sources,
            per_source: if large { 1200 } else { 400 },
            most_sources: if large { 20 } else { 8 },
            answer,
        }
    }
}

/// Who answers questions in `language` now, in the order they're tried:
/// a model server of the person's own first, where one is set up; then
/// the system's model and Qwen3 (downloaded already), in the order
/// summaries try them. Asks the system; run off the window's thread.
pub fn engines(store: &Store, language: &str) -> Vec<Engine> {
    let language = translate::base(language);
    let mut out = Vec::new();
    if server::endpoint(store).is_some() {
        out.push(Engine::Server);
    }
    for service in summarize::services(store) {
        match service {
            summarize::Service::Apple if system::supports(service, &language) => {
                out.push(Engine::Apple)
            }
            summarize::Service::Nano
                if system::supports_writing_within(
                    service,
                    system::Writing::Prompt,
                    &language,
                    summarize::SYSTEM_WAIT,
                ) =>
            {
                out.push(Engine::Nano)
            }
            summarize::Service::Local
                if summarize::local_supports(&language)
                    && local_ai::SUMMARIES.is_installed(store) =>
            {
                out.push(Engine::Local)
            }
            _ => {}
        }
    }
    out
}

/// The language a question is answered in: the question's, where it can
/// be told, else the reader's (the one summaries are written in).
pub fn language(store: &Store, question: &str) -> String {
    translate::detect::language(question)
        .map(translate::base)
        .filter(|l| (2..=3).contains(&l.len()) && l.bytes().all(|b| b.is_ascii_lowercase()))
        .unwrap_or_else(|| translate::base(&summarize::language(store)))
}

/// The error asking ends with where no model can answer here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoModel;

impl std::fmt::Display for NoModel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(t!("ask-no-model"))
    }
}

impl std::error::Error for NoModel {}

/// Where asking has got to, for the window to say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// Looking through mail, attachments, events and notes.
    Searching,
    /// A model writes the answer.
    Writing(Engine),
}

/// `question` answered from what's on this computer, as the module's
/// notes say. `stage` is told where it has got to. Ends with `Stopped`
/// once `cancel` is raised. Blocks for seconds to minutes; run off the
/// window's thread.
pub fn ask(
    backend: &Backend,
    question: &str,
    within: &Within,
    cancel: &AtomicBool,
    stage: &dyn Fn(Stage),
) -> Result<Answer> {
    let store = &backend.store;
    ensure!(enabled(store), t!("ask-turn-on-first"));
    let question: String = question
        .chars()
        .filter(|c| !c.is_control() || *c == '\n')
        .take(MAX_QUESTION_CHARS)
        .collect();
    let question = question.trim();
    ensure!(!question.is_empty(), t!("ask-type-a-question"));
    let language = language(store, question);
    let engines = engines(store, &language);
    if engines.is_empty() {
        return Err(NoModel.into());
    }
    stage(Stage::Searching);
    let pool = retrieve::gather(backend, question, within, cancel)?;
    let mut failed = None;
    // Everything that matched is kept in memory only, and the server is on
    // another computer: the next model, on this one, may answer.
    let mut withheld_all = None;
    for engine in engines {
        if cancel.load(Ordering::Relaxed) {
            return Err(Stopped.into());
        }
        // A server off this computer gets nothing Picacho keeps in memory
        // only; one that can't be reached at all is passed over.
        let on_device = match engine {
            Engine::Server => match server::on_this_computer(store) {
                Ok(here) => here,
                Err(e) => {
                    failed = Some(e);
                    continue;
                }
            },
            _ => true,
        };
        let mut budget = engine.budget(store);
        // A model on this device is asked again with half as much to read
        // where it fails (its tokens may count more than estimated).
        let tries = if engine == Engine::Server { 1 } else { 2 };
        for _ in 0..tries {
            let sources = retrieve::select(&pool, &budget, on_device);
            if sources.is_empty() {
                let withheld = pool.withheld(on_device);
                if on_device || withheld == 0 {
                    return Ok(Answer::nothing_found(withheld));
                }
                withheld_all = Some(withheld);
                break;
            }
            let built = prompt::build(question, &sources, &language, &today());
            stage(Stage::Writing(engine));
            match write(store, engine, &built, &language, budget.answer, cancel) {
                Ok(raw) => {
                    let mut answer = cite::parse(&raw, sources, budget.answer);
                    if answer.text.trim().is_empty() {
                        failed = Some(anyhow::anyhow!(t!(
                            "ask-empty-answer",
                            model = engine.label(store)
                        )));
                        break;
                    }
                    answer.engine = engine.label(store);
                    answer.withheld = pool.withheld(on_device);
                    return Ok(answer);
                }
                Err(e) if summarize::stopped(&e) => return Err(e),
                Err(e) => failed = Some(e),
            }
            budget.sources /= 2;
            budget.most_sources = (budget.most_sources / 2).max(1);
        }
    }
    if let (Some(withheld), None) = (withheld_all, &failed) {
        return Ok(Answer::nothing_found(withheld));
    }
    Err(failed.unwrap_or_else(|| NoModel.into()))
}

/// Today, as the instructions name it ("Saturday, 12 December 2026").
fn today() -> String {
    chrono::Local::now().format("%A, %-d %B %Y").to_string()
}

/// `engine`'s answer to `built`, at most `max_tokens`.
fn write(
    store: &Store,
    engine: Engine,
    built: &prompt::Built,
    language: &str,
    max_tokens: usize,
    cancel: &AtomicBool,
) -> Result<String> {
    match engine {
        Engine::Server => server::chat(
            store,
            &built.instructions,
            &built.user(),
            max_tokens,
            cancel,
        ),
        Engine::Apple => system::write(
            summarize::Service::Apple,
            &built.instructions,
            &built.user(),
            language,
            max_tokens,
            cancel,
        ),
        Engine::Nano => system::nano_prompt(
            &built.instructions,
            &built.user(),
            max_tokens,
            TEMPERATURE,
            0,
            cancel,
        ),
        #[cfg(feature = "qwen3")]
        Engine::Local => {
            use local_ai::summarize::Part;
            let parts: Vec<Part> = built
                .parts
                .iter()
                .map(|p| match p {
                    prompt::Piece::Trusted(t) => Part::Trusted(t),
                    prompt::Piece::Untrusted(t) => Part::Untrusted(t),
                })
                .collect();
            local_ai::summarize::generate_turn(
                store,
                &built.instructions,
                &parts,
                max_tokens,
                0,
                TEMPERATURE,
                cancel,
            )
        }
        #[cfg(not(feature = "qwen3"))]
        Engine::Local => {
            let _ = store;
            Err(NoModel.into())
        }
    }
}

/// How freely a model picks its words: low, as an answer keeps to what the
/// sources say.
const TEMPERATURE: f32 = 0.3;

#[cfg(test)]
#[path = "ask_tests.rs"]
mod tests;
