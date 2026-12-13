//! Running a plugin's module with wasmi, an interpreter: nothing is
//! compiled to machine code, so it runs the same on phones (where nothing
//! may be compiled at run time) as on computers.
//!
//! The module gets no system interface (no WASI): no files, clock,
//! randomness or sockets. It imports only `picacho`'s four functions:
//!
//! - `respond(ptr, len)`: its answer, JSON.
//! - `call(ptr, len) -> len`: asks Picacho for something (JSON `{"op": …}`:
//!   `http`, `get`, `set`, `setting`); the answer's length, or -1.
//! - `result(ptr)`: copies the last `call`'s answer to `ptr`.
//! - `log(ptr, len)`: a line for the developer, on Picacho's error output.
//!
//! and exports `memory`, `picacho_alloc(len) -> ptr` and
//! `picacho_handle(ptr, len) -> status`. Each event instantiates the module
//! afresh in its own store, bounded in memory (`MAX_MEMORY`) and work
//! (fuel: a budget of instructions), so nothing carries over but what it
//! keeps (`get`/`set`).
use anyhow::Result;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::{LazyLock, Mutex};
use std::time::Instant;
use wasmi::{Caller, Config, EnforcedLimits, Engine, Extern, Linker, Module, Store, StoreLimits};

use crate::sync::plugin_http;

/// The most memory a plugin's instance may grow to.
const MAX_MEMORY: usize = 64 << 20;
/// The largest answer, and request to `call`, read from a plugin.
pub const MAX_OUTPUT: usize = 1 << 20;
const MAX_CALL: usize = plugin_http::MAX_REQUEST_BODY + (64 << 10);
/// The most web requests one event may make.
pub const MAX_REQUESTS: usize = 8;
/// What a plugin keeps: at most this many entries, each key and value
/// bounded, and all of it.
pub const MAX_STORED: usize = 256;
const MAX_STORED_KEY: usize = 128;
const MAX_STORED_VALUE: usize = 64 << 10;
pub const MAX_STORED_TOTAL: usize = 512 << 10;
const MAX_LOG_LINES: usize = 50;
/// Modules kept compiled, by digest.
const KEPT_MODULES: usize = 8;

/// How a run ended other than with an answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stopped {
    /// The module isn't valid WebAssembly, or not a plugin's.
    Invalid(String),
    /// It ran out of fuel or time.
    TooMuchWork,
    /// It trapped, or answered with a status other than 0.
    Failed(String),
}

impl std::fmt::Display for Stopped {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Invalid(why) => write!(f, "invalid: {why}"),
            Self::TooMuchWork => f.write_str("out of fuel"),
            Self::Failed(why) => write!(f, "failed: {why}"),
        }
    }
}
impl std::error::Error for Stopped {}

/// Reads a secret setting by key (the keychain, in the app).
pub type SecretReader = Box<dyn Fn(&str) -> Option<String> + Send + Sync>;
/// Makes a web request (`plugin_http::send`, in the app).
pub type Sender = Box<
    dyn Fn(plugin_http::Request, &[String]) -> Result<plugin_http::Response, plugin_http::Refused>
        + Send
        + Sync,
>;

/// What a run may reach, and what it leaves.
pub struct HostState {
    limits: StoreLimits,
    /// The plugin's id, for its log lines.
    pub id: String,
    pub network: Vec<String>,
    pub storage: BTreeMap<String, String>,
    pub storage_changed: bool,
    pub settings: BTreeMap<String, String>,
    pub secret_keys: Vec<String>,
    pub secrets: SecretReader,
    pub send: Sender,
    pub deadline: Instant,
    requests: usize,
    logged: usize,
    pending: Option<Vec<u8>>,
    pub output: Option<Vec<u8>>,
}

impl HostState {
    pub fn new(id: &str, network: Vec<String>, deadline: Instant) -> Self {
        Self {
            limits: wasmi::StoreLimitsBuilder::new()
                .memory_size(MAX_MEMORY)
                .instances(1)
                .memories(1)
                .tables(8)
                .table_elements(100_000)
                .build(),
            id: id.to_owned(),
            network,
            storage: BTreeMap::new(),
            storage_changed: false,
            settings: BTreeMap::new(),
            secret_keys: Vec::new(),
            secrets: Box::new(|_| None),
            send: Box::new(|_, _| Err(plugin_http::Refused::HostNotAllowed)),
            deadline,
            requests: 0,
            logged: 0,
            pending: None,
            output: None,
        }
    }

    fn stored_total(&self) -> usize {
        self.storage.iter().map(|(k, v)| k.len() + v.len()).sum()
    }

    /// Answers a `call`: JSON in, JSON out.
    fn answer(&mut self, request: &[u8]) -> serde_json::Value {
        use serde_json::json;
        #[derive(Deserialize)]
        #[serde(tag = "op", rename_all = "snake_case")]
        enum Op {
            Http { request: plugin_http::Request },
            Get { key: String },
            Set { key: String, value: Option<String> },
            Setting { key: String },
        }
        let error = |code: &str| json!({ "error": code });
        let Ok(op) = serde_json::from_slice::<Op>(request) else {
            return error("bad-request");
        };
        match op {
            Op::Http { request } => {
                if self.network.is_empty() {
                    return error(plugin_http::Refused::HostNotAllowed.code());
                }
                if self.requests >= MAX_REQUESTS || Instant::now() >= self.deadline {
                    return error("too-many-requests");
                }
                self.requests += 1;
                match (self.send)(request, &self.network) {
                    Ok(response) => json!({ "ok": response }),
                    Err(refused) => error(refused.code()),
                }
            }
            Op::Get { key } => json!({ "ok": self.storage.get(&key) }),
            Op::Set { key, value } => {
                if key.is_empty() || key.len() > MAX_STORED_KEY {
                    return error("bad-key");
                }
                match value {
                    None => {
                        self.storage_changed |= self.storage.remove(&key).is_some();
                    }
                    Some(value) => {
                        let before = self.storage.get(&key).map_or(0, |v| key.len() + v.len());
                        let total = self.stored_total() - before + key.len() + value.len();
                        let entries = self.storage.len() + usize::from(before == 0);
                        if value.len() > MAX_STORED_VALUE
                            || total > MAX_STORED_TOTAL
                            || entries > MAX_STORED
                        {
                            return error("storage-full");
                        }
                        self.storage_changed = true;
                        self.storage.insert(key, value);
                    }
                }
                json!({ "ok": null })
            }
            Op::Setting { key } => {
                if self.secret_keys.contains(&key) {
                    json!({ "ok": (self.secrets)(&key) })
                } else {
                    json!({ "ok": self.settings.get(&key) })
                }
            }
        }
    }
}

static ENGINE: LazyLock<Engine> = LazyLock::new(|| {
    let mut config = Config::default();
    config
        .consume_fuel(true)
        .enforced_limits(EnforcedLimits::strict())
        .wasm_multi_memory(false);
    Engine::new(&config)
});

static MODULES: Mutex<Vec<(String, Module)>> = Mutex::new(Vec::new());

/// `wasm` compiled (validated and translated), kept by its `digest` for
/// the next event.
pub fn compile(digest: &str, wasm: &[u8]) -> Result<Module, Stopped> {
    {
        let kept = MODULES.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((_, m)) = kept.iter().find(|(d, _)| d == digest) {
            return Ok(m.clone());
        }
    }
    let module = Module::new(&ENGINE, wasm).map_err(|e| Stopped::Invalid(e.to_string()))?;
    check_shape(&module)?;
    let mut kept = MODULES.lock().unwrap_or_else(|e| e.into_inner());
    kept.retain(|(d, _)| d != digest);
    if kept.len() >= KEPT_MODULES {
        kept.remove(0);
    }
    kept.push((digest.to_owned(), module.clone()));
    Ok(module)
}

/// Forgets the modules compiled (a plugin removed or updated).
pub fn forget_compiled() {
    MODULES.lock().unwrap_or_else(|e| e.into_inner()).clear();
}

/// Whether `module` imports only `picacho`'s functions and exports what
/// a plugin must.
fn check_shape(module: &Module) -> Result<(), Stopped> {
    for import in module.imports() {
        if import.module() != "picacho"
            || !matches!(import.name(), "respond" | "call" | "result" | "log")
        {
            return Err(Stopped::Invalid(format!(
                "imports {}.{}",
                import.module(),
                import.name()
            )));
        }
    }
    for needed in ["memory", "picacho_alloc", "picacho_handle"] {
        if !module.exports().any(|e| e.name() == needed) {
            return Err(Stopped::Invalid(format!("doesn't export {needed}")));
        }
    }
    Ok(())
}

fn memory_of(caller: &Caller<'_, HostState>) -> Result<wasmi::Memory, wasmi::Error> {
    caller
        .get_export("memory")
        .and_then(Extern::into_memory)
        .ok_or_else(|| wasmi::Error::new("no memory"))
}

/// `len` bytes at `ptr` of the caller's memory, at most `max`.
fn read(
    caller: &Caller<'_, HostState>,
    ptr: i32,
    len: i32,
    max: usize,
) -> Result<Vec<u8>, wasmi::Error> {
    let len = usize::try_from(len).map_err(|_| wasmi::Error::new("bad length"))?;
    if len > max {
        return Err(wasmi::Error::new("too large"));
    }
    let mut buf = vec![0; len];
    memory_of(caller)?
        .read(caller, ptr as u32 as usize, &mut buf)
        .map_err(|e| wasmi::Error::new(e.to_string()))?;
    Ok(buf)
}

fn linker() -> Result<Linker<HostState>> {
    let mut linker = Linker::new(&ENGINE);
    linker.func_wrap(
        "picacho",
        "respond",
        |caller: Caller<'_, HostState>, ptr: i32, len: i32| -> Result<(), wasmi::Error> {
            let out = read(&caller, ptr, len, MAX_OUTPUT)?;
            let mut caller = caller;
            caller.data_mut().output = Some(out);
            Ok(())
        },
    )?;
    linker.func_wrap(
        "picacho",
        "call",
        |caller: Caller<'_, HostState>, ptr: i32, len: i32| -> Result<i32, wasmi::Error> {
            let request = read(&caller, ptr, len, MAX_CALL)?;
            let mut caller = caller;
            let state = caller.data_mut();
            let answer = serde_json::to_vec(&state.answer(&request))
                .map_err(|e| wasmi::Error::new(e.to_string()))?;
            let len = i32::try_from(answer.len()).map_err(|_| wasmi::Error::new("too large"))?;
            state.pending = Some(answer);
            Ok(len)
        },
    )?;
    linker.func_wrap(
        "picacho",
        "result",
        |mut caller: Caller<'_, HostState>, ptr: i32| -> Result<(), wasmi::Error> {
            let Some(pending) = caller.data_mut().pending.take() else {
                return Err(wasmi::Error::new("no result"));
            };
            memory_of(&caller)?
                .write(&mut caller, ptr as u32 as usize, &pending)
                .map_err(|e| wasmi::Error::new(e.to_string()))
        },
    )?;
    linker.func_wrap(
        "picacho",
        "log",
        |caller: Caller<'_, HostState>, ptr: i32, len: i32| -> Result<(), wasmi::Error> {
            let line = read(&caller, ptr, len, 4096)?;
            let mut caller = caller;
            let state = caller.data_mut();
            if state.logged < MAX_LOG_LINES {
                state.logged += 1;
                let line = String::from_utf8_lossy(&line);
                let line: String = line
                    .chars()
                    .map(|c| if c.is_control() { ' ' } else { c })
                    .collect();
                eprintln!("Picacho: plugin {}: {line}", state.id);
            }
            Ok(())
        },
    )?;
    Ok(linker)
}

fn stopped(e: wasmi::Error) -> Stopped {
    let text = e.to_string();
    if e.as_trap_code() == Some(wasmi::TrapCode::OutOfFuel) || text.contains("fuel") {
        Stopped::TooMuchWork
    } else {
        Stopped::Failed(text)
    }
}

/// Runs `module`'s `picacho_handle` with `input`, at most `fuel`'s work;
/// its answer, and the state as it left it (what it keeps).
pub fn run(
    module: &Module,
    state: HostState,
    input: &[u8],
    fuel: u64,
) -> Result<(Vec<u8>, HostState), Stopped> {
    let linker = linker().map_err(|e| Stopped::Invalid(e.to_string()))?;
    let mut store = Store::new(&ENGINE, state);
    store.limiter(|s| &mut s.limits);
    store
        .set_fuel(fuel)
        .map_err(|e| Stopped::Failed(e.to_string()))?;
    let instance = linker
        .instantiate_and_start(&mut store, module)
        .map_err(stopped)?;
    let memory = instance
        .get_memory(&store, "memory")
        .ok_or_else(|| Stopped::Invalid("doesn't export memory".into()))?;
    let alloc = instance
        .get_typed_func::<i32, i32>(&store, "picacho_alloc")
        .map_err(|e| Stopped::Invalid(e.to_string()))?;
    let handle = instance
        .get_typed_func::<(i32, i32), i32>(&store, "picacho_handle")
        .map_err(|e| Stopped::Invalid(e.to_string()))?;
    let len = i32::try_from(input.len()).map_err(|_| Stopped::Failed("input".into()))?;
    let ptr = alloc.call(&mut store, len).map_err(stopped)?;
    memory
        .write(&mut store, ptr as u32 as usize, input)
        .map_err(|e| Stopped::Failed(e.to_string()))?;
    let status = handle.call(&mut store, (ptr, len)).map_err(stopped)?;
    if status != 0 {
        return Err(Stopped::Failed(format!("status {status}")));
    }
    let mut state = store.into_data();
    let output = state.output.take().unwrap_or_default();
    Ok((output, state))
}
