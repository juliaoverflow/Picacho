//! Conformance end to end: the server on operating-system pipes, as an
//! agent runs `picacho mcp` with its standard input and output, asking a
//! real Picacho (`automation::answer` on a store of the test's, through
//! the gate, the lock, the policy and Agent Activity). What it says first
//! (`initialize`), the tools, resources and prompts it offers, and a whole
//! session's transcript are held to golden files beside this one
//! (`golden/`), written again with `PICACHO_UPDATE_GOLDEN=1 cargo test
//! --locked conformance` when a change is meant (`automation::conformance`).
//!
//! The harness (`Pipes`, `Live`, `Agent`) is `security_tests.rs`'s too.
use super::*;
use crate::manage::automation::conformance::{assert_golden, canonical};
use crate::manage::automation::{
    self, Answered, Answerer, Asked, AutomationSettings, Failure, Host, Progress, Reply, Scope,
};
use crate::manage::model::{Account, Folder, Mail, Provider};
use crate::manage::store::Store;
use serde_json::{Value, json};
use std::io::{BufRead, Write};
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;
use web_time::Instant;

/// Where this module's golden files are.
const GOLDEN: &str = "src/manage/mcp/golden";
/// How long an answer is waited for.
const WAIT: Duration = Duration::from_secs(20);

/// How failures are said in these tests: their code and detail, so what's
/// written doesn't depend on the interface's language.
pub(super) fn describe(error: Failure, detail: &str) -> String {
    if detail.is_empty() {
        error.code()
    } else {
        format!("{}: {detail}", error.code())
    }
}

/// The server's configuration in these tests.
pub(super) fn config(read_only: bool) -> Config {
    Config {
        read_only,
        describe,
        confirm: Confirm::Ask,
        bound: None,
    }
}

/// Where a Picacho answers in these tests: a store of the test's, with no
/// window and no backend (what needs one is answered as unavailable).
pub(super) struct Agent {
    pub store: Store,
    pub dir: PathBuf,
    pub opened: Mutex<Vec<String>>,
}

impl Host for Agent {
    fn store(&self) -> &Store {
        &self.store
    }
    fn answerer(&self) -> Answerer {
        Answerer::CommandLine
    }
    fn lock(&self) -> Reply {
        Reply::Locked { was_locked: false }
    }
    fn sync(&self, _ids: Option<Vec<String>>) -> Reply {
        Reply::Synced {
            accounts: Vec::new(),
        }
    }
    fn open(&self, request: String) -> bool {
        self.opened.lock().unwrap().push(request);
        true
    }
}

impl Drop for Agent {
    fn drop(&mut self) {
        let _ = crate::sys::fs::remove_dir_all(&self.dir);
    }
}

/// The Picacho the server asks: `automation::answer` where `agent` is,
/// under `policy`. The organization's policy is the process's, read once;
/// tests set theirs for the thread that answers (`policy::testing`), as
/// each call is answered on a thread of its own.
pub(super) struct Live {
    pub agent: Agent,
    pub policy: Mutex<crate::manage::policy::Policy>,
    /// The window as locked (or not) where a test sets it, rather than the
    /// process's lock, which the window's tests unlock
    /// (`applock::testing`).
    pub window_locked: Mutex<Option<bool>>,
}

impl Picacho for Live {
    fn ask(&self, asked: Asked, progress: &mut dyn FnMut(&Progress)) -> Answered {
        let policy = self.policy.lock().unwrap().clone();
        let _policy = crate::manage::policy::testing::set(policy);
        let window_locked = *self.window_locked.lock().unwrap();
        let _lock = window_locked.map(crate::manage::applock::testing::set);
        let steps: Arc<Mutex<Vec<Progress>>> = Arc::default();
        let told = steps.clone();
        let report: automation::Report = Arc::new(move |p| told.lock().unwrap().push(p));
        let watch = automation::Watch::new(report, automation::Cancel::new());
        let reply = automation::answer_reporting(&self.agent, asked, &watch);
        for step in steps.lock().unwrap().drain(..) {
            progress(&step);
        }
        Answered::new(reply)
    }
}

/// A store of the test's (`name` in its folder's name), its keys in
/// memory.
pub(super) fn open_store(name: &str) -> (Store, PathBuf, Arc<crate::manage::vault::MemoryKeys>) {
    let dir = crate::sys::temp_dir().join(format!("picacho-mcp-{name}-{}", uuid::Uuid::new_v4()));
    let keys: Arc<crate::manage::vault::MemoryKeys> = Default::default();
    (
        crate::manage::automation::letting_programs(
            Store::open_with_keys(&dir, keys.clone()).unwrap(),
        ),
        dir,
        keys,
    )
}

/// A Picacho answering from `store`, under no policy.
pub(super) fn live(store: Store, dir: PathBuf) -> Arc<Live> {
    Arc::new(Live {
        agent: Agent {
            store,
            dir,
            opened: Mutex::new(Vec::new()),
        },
        policy: Mutex::new(Default::default()),
        window_locked: Mutex::new(None),
    })
}

/// Account `id`, as `email`, reached by `provider`.
pub(super) fn account(id: &str, provider: Provider, email: &str) -> Account {
    let mut a = Account::new(provider);
    a.id = id.into();
    a.email = email.into();
    a.name = email.into();
    a
}

/// Message `id` of `account`'s inbox as sync reads it from `source`.
pub(super) fn parsed(account: &Account, id: &str, source: &str) -> Mail {
    let mut m =
        crate::sync::mime::parse_message(source.as_bytes(), account, id, Folder::Inbox, "INBOX", 1)
            .unwrap();
    m.unread = true;
    m
}

/// Chooses `scope` for programs.
pub(super) fn choose(store: &Store, scope: Scope) {
    AutomationSettings {
        scope: Some(scope),
        ..Default::default()
    }
    .save(store)
    .unwrap();
}

/// What a server wrote on its standard output, a line at a time.
#[derive(Default)]
struct Lines {
    lines: Mutex<Vec<String>>,
    ended: Mutex<bool>,
    came: Condvar,
}

/// A server on pipes, as an agent runs it: what's written to `input` is
/// its standard input, and its standard output is read line by line on a
/// thread of its own.
pub(super) struct Pipes {
    input: Option<std::io::PipeWriter>,
    lines: Arc<Lines>,
    serving: Option<crate::sys::thread::JoinHandle<()>>,
    reading: Option<crate::sys::thread::JoinHandle<()>>,
    next: i64,
}

impl Pipes {
    pub fn start(picacho: Arc<dyn Picacho>, config: Config) -> Self {
        let (stdin_reader, stdin_writer) = std::io::pipe().unwrap();
        let (stdout_reader, stdout_writer) = std::io::pipe().unwrap();
        let serving = crate::sys::thread::spawn(move || {
            serve(
                std::io::BufReader::new(stdin_reader),
                Box::new(stdout_writer),
                picacho,
                config,
            );
        });
        let lines = Arc::new(Lines::default());
        let into = lines.clone();
        let reading = crate::sys::thread::spawn(move || {
            let mut out = std::io::BufReader::new(stdout_reader);
            loop {
                let mut line = Vec::new();
                match out.read_until(b'\n', &mut line) {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {
                        // Every message ends its line; nothing is written
                        // but messages.
                        assert_eq!(line.pop(), Some(b'\n'), "a message without its line's end");
                        let text = String::from_utf8(line).expect("UTF-8");
                        into.lines.lock().unwrap().push(text);
                        into.came.notify_all();
                    }
                }
            }
            *into.ended.lock().unwrap() = true;
            into.came.notify_all();
        });
        Self {
            input: Some(stdin_writer),
            lines,
            serving: Some(serving),
            reading: Some(reading),
            next: 1,
        }
    }

    /// Writes `message` as a line.
    pub fn send(&mut self, message: &Value) {
        self.send_raw(message.to_string().as_bytes());
    }

    pub fn send_raw(&mut self, bytes: &[u8]) {
        let input = self.input.as_mut().expect("input open");
        input.write_all(bytes).unwrap();
        input.write_all(b"\n").unwrap();
        input.flush().unwrap();
    }

    /// Every message written so far, each checked to be one JSON-RPC 2.0
    /// message on a line of its own.
    pub fn messages(&self) -> Vec<Value> {
        self.lines
            .lines
            .lock()
            .unwrap()
            .iter()
            .map(|line| {
                assert!(!line.contains('\n') && !line.contains('\r'), "{line}");
                let message: Value =
                    serde_json::from_str(line).unwrap_or_else(|e| panic!("{line}: {e}"));
                assert_eq!(message["jsonrpc"], "2.0", "{line}");
                message
            })
            .collect()
    }

    /// Waits for the answer to request `id`.
    pub fn answer(&self, id: &Value) -> Value {
        let until = Instant::now() + WAIT;
        let mut lines = self.lines.lines.lock().unwrap();
        loop {
            if let Some(found) = lines
                .iter()
                .filter_map(|l| serde_json::from_str::<Value>(l).ok())
                .find(|m| m.get("id") == Some(id) && m.get("method").is_none())
            {
                return found;
            }
            let left = until.saturating_duration_since(Instant::now());
            assert!(!left.is_zero(), "no answer to {id}: {lines:?}");
            lines = self.lines.came.wait_timeout(lines, left).unwrap().0;
        }
    }

    /// Asks `method` with `params`, and waits for its answer.
    pub fn request(&mut self, method: &str, params: Value) -> Value {
        let id = json!(self.next);
        self.next += 1;
        self.send(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}));
        self.answer(&id)
    }

    /// Begins the session in protocol `version`, as a client that can't
    /// be asked to confirm; what `initialize` answered.
    pub fn initialize(&mut self, version: &str) -> Value {
        let answer = self.request(
            "initialize",
            json!({
                "protocolVersion": version,
                "capabilities": {},
                "clientInfo": {"name": "conformance", "version": "1"},
            }),
        );
        self.send(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}));
        answer
    }

    /// Calls tool `name` with `arguments`: its result.
    pub fn call(&mut self, name: &str, arguments: Value) -> Value {
        let answer = self.request("tools/call", json!({"name": name, "arguments": arguments}));
        answer
            .get("result")
            .cloned()
            .unwrap_or_else(|| panic!("{name}: {answer}"))
    }

    /// Reads resource `uri`: its answer (a result or an error).
    pub fn read(&mut self, uri: &str) -> Value {
        self.request("resources/read", json!({"uri": uri}))
    }

    /// Ends standard input, and waits for the server to end and its
    /// standard output to close: every message it wrote.
    pub fn finish(mut self) -> Vec<Value> {
        drop(self.input.take());
        self.serving.take().unwrap().join().unwrap();
        self.reading.take().unwrap().join().unwrap();
        assert!(*self.lines.ended.lock().unwrap());
        self.messages()
    }
}

impl Drop for Pipes {
    fn drop(&mut self) {
        // A test that failed still ends its server.
        drop(self.input.take());
    }
}

/// A tool result's data: its `structuredContent`, checked to be the JSON
/// its text says too.
pub(super) fn data(result: &Value) -> Value {
    assert_eq!(result["isError"], false, "{result}");
    let structured = result["structuredContent"].clone();
    let text = result["content"][0]["text"].as_str().unwrap();
    assert_eq!(serde_json::from_str::<Value>(text).unwrap(), structured);
    structured
}

/// A tool error's `code` and `detail`, read from its text as an agent
/// reads it.
pub(super) fn error(result: &Value) -> (String, String) {
    assert_eq!(result["isError"], true, "{result}");
    let text = result["content"][0]["text"].as_str().unwrap();
    let error: Value = serde_json::from_str(text).unwrap();
    (
        error["error"]["code"].as_str().unwrap().to_owned(),
        error["error"]["detail"].as_str().unwrap_or("").to_owned(),
    )
}

/// What a tool lists, held to the golden file: what its schemas are is
/// each command's own golden file's (`automation/golden/schema`), so the
/// tool keeps only what it adds (its options) and drops (`command`).
fn tool_summary(tool: &Value, read_only: bool) -> Value {
    let name = tool["name"].as_str().unwrap();
    let operation = tools::named(name, tools::Offer::all(read_only)).unwrap();
    let input = &tool["inputSchema"];
    assert_eq!(
        *input,
        tools::input_schema(operation, tools::Offer::all(read_only))
    );
    let own = operation.input_schema();
    let own: Vec<&String> = own["properties"].as_object().unwrap().keys().collect();
    let mut added: Vec<&String> = input["properties"]
        .as_object()
        .unwrap()
        .keys()
        .filter(|k| !own.contains(k))
        .collect();
    added.sort();
    let mut dropped: Vec<&String> = own
        .into_iter()
        .filter(|k| input["properties"].get(k.as_str()).is_none())
        .collect();
    dropped.sort();
    let mut summary = tool.clone();
    let summary = summary.as_object_mut().unwrap();
    summary.remove("inputSchema");
    if let Some(output) = summary.remove("outputSchema") {
        assert_eq!(
            output,
            tools::output_schema(operation, tools::Offer::all(read_only))
        );
        summary.insert(
            "outputSchema".into(),
            json!(if output.get("anyOf").is_some() {
                "output or dry_run"
            } else {
                "output"
            }),
        );
    }
    summary.insert("inputAdded".into(), json!(added));
    summary.insert("inputDropped".into(), json!(dropped));
    Value::Object(summary.clone())
}

#[test]
fn what_the_server_offers_is_golden_in_every_version() {
    let mut offered = serde_json::Map::new();
    for (version, read_only) in VERSIONS
        .iter()
        .map(|v| (*v, false))
        .chain([(VERSIONS[0], true)])
    {
        let (store, dir, _) = open_store("offers");
        let mut pipes = Pipes::start(live(store, dir), config(read_only));
        let init = pipes.initialize(version);
        assert_eq!(init["result"]["protocolVersion"], version);
        let tools = pipes.request("tools/list", json!({}));
        let tools: Vec<Value> = tools["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| tool_summary(t, read_only))
            .collect();
        let resources = pipes.request("resources/list", json!({}))["result"].clone();
        let templates = pipes.request("resources/templates/list", json!({}))["result"].clone();
        let prompts = pipes.request("prompts/list", json!({}))["result"].clone();
        let messages = pipes.finish();
        // Answers alone: nothing was asked of the person or told.
        assert!(messages.iter().all(|m| m.get("method").is_none()));
        let key = if read_only {
            format!("{version} --read-only")
        } else {
            version.to_owned()
        };
        offered.insert(
            key,
            json!({
                "initialize": init["result"],
                "tools": tools,
                "resources": resources,
                "resource_templates": templates,
                "prompts": prompts,
            }),
        );
    }
    assert_golden(GOLDEN, "offered.json", &Value::Object(offered));
}

/// A message an agent may read: plain HTML, a few words.
const PLAIN: &str = "From: Bo <bo@example.org>\r\nTo: ana@work.example\r\nSubject: Lunch on Friday\r\nDate: Tue, 14 Nov 2023 22:13:20 +0000\r\nMessage-ID: <lunch@example.org>\r\nContent-Type: text/html; charset=utf-8\r\n\r\n<p>Shall we have lunch on Friday?</p>\r\n";

#[test]
fn a_whole_session_is_golden() {
    let (store, dir, _) = open_store("transcript");
    let work = account("acct-work", Provider::Imap, "ana@work.example");
    store.save_account(&work).unwrap();
    store
        .save_messages(&[parsed(&work, "msg-lunch", PLAIN)])
        .unwrap();
    choose(&store, Scope::TriageAndDrafts);
    let live = live(store, dir);
    let mut pipes = Pipes::start(live.clone(), config(false));
    pipes.initialize(Version::LATEST.name());
    pipes.call("accounts", json!({}));
    pipes.call("search", json!({"query": "lunch", "limit": 5}));
    pipes.call("message_get", json!({"id": "msg-lunch"}));
    pipes.read("picacho://mail/acct-work/msg-lunch");
    pipes.call("message_get", json!({"id": "nowhere"}));
    pipes.call(
        "compose",
        json!({"to": ["bo@example.org"], "subject": "Lunch", "dry_run": true}),
    );
    pipes.call("message_get", json!({"id": "msg-lunch", "extra": 1}));
    pipes.request("tools/call", json!({"name": "format_disk"}));
    pipes.read("picacho://mail/acct-work/..%2F..%2Fetc");
    pipes.read("file:///etc/passwd");
    pipes.send_raw(b"{\"jsonrpc\":\"2.0\",\"id\":");
    pipes.request("ping", json!({}));
    let transcript = pipes.finish();
    let transcript: Vec<Value> = transcript.iter().map(steady).collect();
    // Each call was recorded as asked by an MCP server, never with what
    // was searched for.
    let log = automation::audit_log(&live.agent.store, 100).unwrap();
    assert!(!log.is_empty());
    assert!(log.iter().all(|e| e.client == automation::Client::Mcp));
    assert!(log.iter().all(|e| !e.command.contains("lunch")));
    let commands: Vec<(&str, &str)> = log
        .iter()
        .rev()
        .map(|e| (e.command.as_str(), e.status.as_str()))
        .collect();
    assert_eq!(
        commands,
        [
            ("accounts", "ok"),
            ("search", "ok"),
            ("message_get", "ok"),
            ("message_get", "ok"),
            ("message_get", "no_such_message"),
            ("compose", "dry_run"),
            // A resource's id is an id, never a path: not found.
            ("message_get", "no_such_message"),
        ]
    );
    assert_golden(GOLDEN, "transcript.json", &Value::Array(transcript));
}

/// `message` in order, with each text that is JSON read as the JSON it
/// is (so the golden file shows it as such). The server's version is
/// `canonical`'s mark.
fn steady(message: &Value) -> Value {
    let mut message = canonical(message);
    let result = message.get_mut("result").and_then(Value::as_object_mut);
    for parts in result.into_iter().flat_map(|r| {
        r.iter_mut()
            .filter(|(k, _)| *k == "content" || *k == "contents")
            .filter_map(|(_, v)| v.as_array_mut())
    }) {
        for part in parts {
            if let Some(text) = part.get("text").and_then(Value::as_str)
                && let Ok(parsed) = serde_json::from_str::<Value>(text)
            {
                part["text"] = canonical(&parsed);
            }
        }
    }
    message
}

#[test]
fn input_that_breaks_framing_is_refused_and_the_session_goes_on() {
    let (store, dir, _) = open_store("framing");
    choose(&store, Scope::ReadBody);
    let mut pipes = Pipes::start(live(store, dir), config(false));
    pipes.initialize(Version::LATEST.name());
    // Bytes that aren't UTF-8, a NUL, a batch, a message too large, and
    // an id that isn't one: each refused, none of it echoed.
    pipes.send_raw(b"\xff\xfe{\"jsonrpc\":\"2.0\",\"id\":1}");
    pipes.send_raw(b"{\"jsonrpc\":\"2.0\",\"id\":\"n\",\"method\":\"ping\x00\"}");
    pipes.send_raw(br#"[{"jsonrpc":"2.0","id":"b","method":"ping"}]"#);
    let mut huge = br#"{"jsonrpc":"2.0","id":"h","method":"tools/call","params":{"name":"search","arguments":{"query":""#.to_vec();
    huge.extend(std::iter::repeat_n(b'a', server::MAX_MESSAGE));
    huge.extend_from_slice(br#""}}}"#);
    pipes.send_raw(&huge);
    pipes.send_raw(br#"{"jsonrpc":"2.0","id":{"x":1},"method":"ping"}"#);
    pipes.send_raw(br#"{"jsonrpc":"1.0","id":"old","method":"ping"}"#);
    // A tool name with a terminal's escape and a line break is never
    // written back as it came.
    let unknown = pipes.request(
        "tools/call",
        json!({"name": "x\u{1b}[2J\ny", "arguments": {}}),
    );
    assert!(
        !unknown.to_string().contains("\\u001b") && !unknown.to_string().contains("\\n"),
        "{unknown}"
    );
    // Still answering.
    let ping = pipes.request("ping", json!({}));
    assert_eq!(ping["result"], json!({}));
    let messages = pipes.finish();
    // The huge message's text was never kept, nor its id answered.
    assert!(messages.iter().all(|m| m.to_string().len() < 4096));
    assert!(messages.iter().all(|m| m.get("id") != Some(&json!("h"))));
    // Nothing unreadable was answered as though it were a request.
    assert!(
        messages
            .iter()
            .filter(|m| m["id"] == json!("b") || m["id"] == json!("old"))
            .all(|m| m.get("error").is_some())
    );
}
