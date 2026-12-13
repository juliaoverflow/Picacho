//! The model server Ask Your Inbox may use (Settings → Local AI → Ask Your
//! Inbox → Model Server): Ollama, llama.cpp's server, LM Studio, or
//! another server speaking OpenAI's chat completions API, on this
//! computer or the person's own network. The protocol is
//! `sync::model_server`'s; this keeps the settings (the `ask_model_server`
//! preference, its key in the keychain) and how far the organization's
//! policy and the proxy let mail go (`reach`).
use crate::manage::store::{self, Store};
use crate::manage::summarize::Stopped;
use crate::sync::model_server::{self, Endpoint, Place, Reach};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use std::sync::atomic::AtomicBool;

/// Preference: the server's settings, as JSON (`Settings`).
pub const PREFERENCE: &str = "ask_model_server";
/// The keychain entry keeping the server's key, where it asks for one.
const KEY_SECRET: &str = "ask_model_server_key";

/// The context a server is taken to have unless Settings says otherwise,
/// in tokens. Ollama's own default is smaller: a longer prompt is cut
/// there unless its context is raised (`OLLAMA_CONTEXT_LENGTH`).
pub const DEFAULT_CONTEXT: usize = 8192;
/// The contexts Settings offers.
pub const CONTEXTS: [usize; 4] = [4096, 8192, 16_384, 32_768];

/// Which kind of server: what its address is unless given.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    #[default]
    Ollama,
    LlamaCpp,
    LmStudio,
    /// Any other server speaking the same API (vLLM, LocalAI, Jan…).
    Other,
}

impl Kind {
    pub const ALL: [Kind; 4] = [Kind::Ollama, Kind::LlamaCpp, Kind::LmStudio, Kind::Other];

    /// Where it listens unless told otherwise, on this computer.
    pub fn default_url(self) -> &'static str {
        match self {
            Kind::Ollama => "http://127.0.0.1:11434/v1",
            Kind::LlamaCpp => "http://127.0.0.1:8080/v1",
            Kind::LmStudio => "http://127.0.0.1:1234/v1",
            Kind::Other => "",
        }
    }

    /// Its name, as Settings shows it (a product's name).
    pub fn label(self) -> &'static str {
        match self {
            Kind::Ollama => "Ollama",
            Kind::LlamaCpp => "llama.cpp",
            Kind::LmStudio => "LM Studio",
            Kind::Other => t!("ask-server-kind-other"),
        }
    }
}

/// The server as Settings keeps it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
    /// Used (off: kept, not asked).
    #[serde(default)]
    pub on: bool,
    #[serde(default)]
    pub kind: Kind,
    /// Its address; empty for `kind`'s.
    #[serde(default)]
    pub url: String,
    /// The model asked.
    #[serde(default)]
    pub model: String,
    /// Its context, in tokens (0: `DEFAULT_CONTEXT`).
    #[serde(default)]
    pub context: usize,
    /// It writes summaries and the daily digest's lines, before the
    /// system's model and Qwen3 (`summarize::services`). Off by default:
    /// summaries are written of new mail as it arrives, without asking.
    #[serde(default)]
    pub summaries: bool,
    /// It does writing help (`compose_assist::services`).
    #[serde(default)]
    pub writing: bool,
}

impl Settings {
    /// The address asked: the one given, else its kind's.
    pub fn address(&self) -> &str {
        let url = self.url.trim();
        if url.is_empty() {
            self.kind.default_url()
        } else {
            url
        }
    }

    /// Its context, in tokens, within what Settings offers.
    pub fn context(&self) -> usize {
        if self.context == 0 {
            DEFAULT_CONTEXT
        } else {
            self.context
                .clamp(CONTEXTS[0], CONTEXTS[CONTEXTS.len() - 1])
        }
    }
}

/// The server's settings (defaults where none are kept).
pub fn settings(store: &Store) -> Settings {
    store
        .preference(PREFERENCE)
        .and_then(|json| serde_json::from_str(&json).ok())
        .unwrap_or_default()
}

/// Keeps `settings`, checked: an address that reads as a server's, a model
/// named. Off, anything is kept.
pub fn save(store: &Store, settings: &Settings) -> Result<()> {
    let mut settings = settings.clone();
    settings.url = settings.url.trim().to_owned();
    settings.model = settings
        .model
        .chars()
        .filter(|c| !c.is_control())
        .take(model_server::MAX_MODEL_NAME)
        .collect::<String>()
        .trim()
        .to_owned();
    if settings.on {
        model_server::base_url(settings.address())?;
        ensure!(!settings.model.is_empty(), t!("ask-server-choose-a-model"));
    }
    store.set_preference(PREFERENCE, &serde_json::to_string(&settings)?)
}

/// Keeps `key` as the server's key (empty forgets it).
pub fn set_key(key: &str) -> Result<()> {
    let key = key.trim();
    if key.is_empty() {
        return store::delete_secret(KEY_SECRET);
    }
    ensure!(
        key.len() <= model_server::MAX_KEY && !key.chars().any(char::is_control),
        t!("ask-server-bad-key")
    );
    store::write_secret_text(KEY_SECRET, key)
}

/// Whether a key is kept.
pub fn has_key() -> bool {
    key().is_some()
}

fn key() -> Option<String> {
    store::read_secret_text(KEY_SECRET)
        .ok()
        .flatten()
        .filter(|k| !k.trim().is_empty())
}

/// How far mail may go to a model server now: as far as the
/// organization's policy lets it (`DisableExternalAI` keeps it to this
/// computer), and to this computer alone while connections go through Tor
/// (a server on the network would be reached around it).
pub fn reach() -> Reach {
    let reach = crate::manage::policy::current().model_server_reach();
    if crate::sync::proxy::tor_for(&crate::sync::proxy::Route::default()) {
        reach.min(Reach::Loopback)
    } else {
        reach
    }
}

/// The server set up and on, with its key; `None` where there's none,
/// or the policy lets mail go to none.
pub fn endpoint(store: &Store) -> Option<Endpoint> {
    let settings = settings(store);
    if !settings.on || settings.model.trim().is_empty() || reach() == Reach::Off {
        return None;
    }
    let base = model_server::base_url(settings.address()).ok()?;
    Some(Endpoint {
        base,
        model: settings.model,
        key: key(),
    })
}

/// Whether the server set up writes summaries now: on, used for them,
/// and allowed by the policy.
pub fn summarizes(store: &Store) -> bool {
    settings(store).summaries && endpoint(store).is_some()
}

/// Whether the server set up does writing help now.
pub fn writes(store: &Store) -> bool {
    settings(store).writing && endpoint(store).is_some()
}

/// What a summary written by the server is kept under (`summarize::
/// model_version`): its address and model, hashed, so another of either
/// writes them anew.
pub fn version(store: &Store) -> String {
    use sha2::{Digest, Sha256};
    let settings = settings(store);
    let digest = Sha256::digest(format!("{}\u{1f}{}", settings.address(), settings.model));
    let hex: String = digest[..8].iter().map(|b| format!("{b:02x}")).collect();
    format!("server:{hex}")
}

/// Whether the server set up is on this computer (every address loopback):
/// what's kept in memory only may go to it. Fails where it may not be
/// asked at all (the policy, an address on the internet).
pub fn on_this_computer(store: &Store) -> Result<bool> {
    let endpoint = endpoint(store).ok_or(model_server::Refused::Off)?;
    let addresses = model_server::resolve(&endpoint.base, reach())?;
    Ok(addresses
        .iter()
        .all(|a| model_server::place(a.ip()) == Some(Place::Loopback)))
}

/// The models the server at `settings`' address serves, with `key` (or
/// the one kept, where `None`): for Settings to offer.
pub fn models(settings: &Settings, key: Option<&str>) -> Result<Vec<String>> {
    let base = model_server::base_url(settings.address())?;
    let endpoint = Endpoint {
        base,
        model: String::new(),
        key: key
            .map(str::to_owned)
            .filter(|k| !k.trim().is_empty())
            .or_else(self::key),
    };
    model_server::models(&endpoint, reach())
}

/// The server's answer to `system` and `user`, at most `max_tokens`. Ends
/// with `Stopped` once `cancel` is raised.
pub fn chat(
    store: &Store,
    system: &str,
    user: &str,
    max_tokens: usize,
    cancel: &AtomicBool,
) -> Result<String> {
    let endpoint = endpoint(store).ok_or(model_server::Refused::Off)?;
    let chat = model_server::Chat {
        system,
        user,
        max_tokens,
        temperature: super::TEMPERATURE,
    };
    model_server::chat(&endpoint, reach(), &chat, cancel).map_err(|e| {
        if e.is::<model_server::Cancelled>() {
            Stopped.into()
        } else {
            e
        }
    })
}
