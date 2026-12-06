//! The real `picacho` binary, as an agent and a script run it: `picacho
//! mcp` on its standard input and output, and `picacho … --json`, each
//! against a data folder of the test's with its home and XDG folders apart
//! (no keychain, settings or running Picacho of the person's is reached).
//!
//! What it says is held to the golden files the unit tests keep
//! (`src/manage/mcp/golden/offered.json`,
//! `src/manage/automation/golden/capabilities.json`), so the binary and
//! the in-process tests can't drift apart: those files are written again
//! with `PICACHO_UPDATE_GOLDEN=1 cargo test --locked conformance`.
//!
//! Unix only: elsewhere a cleared environment can't start a program.
#![cfg(unix)]

use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::{Duration, Instant};

/// How long an answer is waited for: a debug build opens its store slowly.
const WAIT: Duration = Duration::from_secs(60);

/// A folder of the test's, removed when dropped.
struct Sandbox(PathBuf);

impl Sandbox {
    fn new(name: &str) -> Self {
        static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "picacho-stdio-{name}-{}-{n}-{nanos}",
            std::process::id()
        ));
        for sub in ["home", "data", "run"] {
            std::fs::create_dir_all(dir.join(sub)).unwrap();
        }
        // The runtime folder must be the user's alone.
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(dir.join("run"), std::fs::Permissions::from_mode(0o700)).unwrap();
        Self(dir)
    }

    /// `picacho` with `args`, its environment only what's needed and its
    /// own.
    fn command(&self, args: &[&str]) -> Command {
        let home = self.0.join("home");
        let mut command = Command::new(env!("CARGO_BIN_EXE_picacho"));
        command
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("HOME", &home)
            .env("XDG_CONFIG_HOME", home.join(".config"))
            .env("XDG_DATA_HOME", home.join(".local/share"))
            .env("XDG_STATE_HOME", home.join(".local/state"))
            .env("XDG_CACHE_HOME", home.join(".cache"))
            .env("XDG_RUNTIME_DIR", self.0.join("run"))
            .env("TMPDIR", std::env::temp_dir())
            .arg("--data-dir")
            .arg(self.0.join("data"))
            .args(args);
        command
    }

    /// Lets programs read and draft in its profile, as Settings →
    /// Privacy → Programs on This Computer saves it, while no Picacho runs
    /// on it.
    fn let_programs_draft(&self) {
        let db = rusqlite::Connection::open(self.0.join("data").join("mail.sqlite3")).unwrap();
        db.execute(
            "INSERT OR REPLACE INTO preferences (key, value) VALUES ('automation', ?1)",
            [r#"{"scope":"triage_and_drafts"}"#],
        )
        .unwrap();
    }

    /// What `picacho args` prints on standard output, as JSON, and its
    /// exit status.
    fn json(&self, args: &[&str]) -> (Value, i32) {
        let out = self.command(args).stdin(Stdio::null()).output().unwrap();
        let text = String::from_utf8(out.stdout).unwrap();
        let value = serde_json::from_str(&text).unwrap_or_else(|e| {
            panic!(
                "{args:?}: {e}\n{text}\n{}",
                String::from_utf8_lossy(&out.stderr)
            )
        });
        (value, out.status.code().unwrap_or(-1))
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// `picacho mcp` running, its standard output read a line at a time.
struct Server {
    child: Child,
    input: Option<ChildStdin>,
    lines: Receiver<String>,
    seen: Vec<Value>,
    next: i64,
}

impl Server {
    fn start(sandbox: &Sandbox, args: &[&str]) -> Self {
        let mut all = vec!["mcp"];
        all.extend_from_slice(args);
        let mut child = sandbox
            .command(&all)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let input = child.stdin.take();
        let out = child.stdout.take().unwrap();
        let (send, lines) = channel();
        std::thread::spawn(move || {
            let mut out = BufReader::new(out);
            loop {
                let mut line = String::new();
                match out.read_line(&mut line) {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {
                        if send.send(line).is_err() {
                            break;
                        }
                    }
                }
            }
        });
        Self {
            child,
            input,
            lines,
            seen: Vec::new(),
            next: 1,
        }
    }

    fn send_raw(&mut self, bytes: &[u8]) {
        let input = self.input.as_mut().unwrap();
        input.write_all(bytes).unwrap();
        input.write_all(b"\n").unwrap();
        input.flush().unwrap();
    }

    fn send(&mut self, message: &Value) {
        self.send_raw(message.to_string().as_bytes());
    }

    /// Takes a line written: one JSON-RPC 2.0 message ending its line.
    fn take(&mut self, line: String) {
        assert!(line.ends_with('\n'), "{line:?}");
        let message: Value = serde_json::from_str(line.trim_end_matches('\n'))
            .unwrap_or_else(|e| panic!("not a message on standard output ({e}): {line:?}"));
        assert_eq!(message["jsonrpc"], "2.0", "{line}");
        self.seen.push(message);
    }

    /// Waits for the answer to `id`.
    fn answer(&mut self, id: &Value) -> Value {
        let until = Instant::now() + WAIT;
        loop {
            if let Some(found) = self
                .seen
                .iter()
                .find(|m| m.get("id") == Some(id) && m.get("method").is_none())
            {
                return found.clone();
            }
            let left = until.saturating_duration_since(Instant::now());
            match self.lines.recv_timeout(left) {
                Ok(line) => self.take(line),
                Err(RecvTimeoutError::Timeout) => panic!("no answer to {id}: {:?}", self.seen),
                Err(RecvTimeoutError::Disconnected) => {
                    panic!("the server ended before answering {id}: {:?}", self.seen)
                }
            }
        }
    }

    fn request(&mut self, method: &str, params: Value) -> Value {
        let id = json!(self.next);
        self.next += 1;
        self.send(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}));
        self.answer(&id)
    }

    fn initialize(&mut self, version: &str) -> Value {
        let answer = self.request(
            "initialize",
            json!({
                "protocolVersion": version,
                "capabilities": {},
                "clientInfo": {"name": "stdio-test", "version": "1"},
            }),
        );
        self.send(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}));
        answer
    }

    fn call(&mut self, name: &str, arguments: Value) -> Value {
        let answer = self.request("tools/call", json!({"name": name, "arguments": arguments}));
        answer
            .get("result")
            .cloned()
            .unwrap_or_else(|| panic!("{name}: {answer}"))
    }

    /// Ends standard input: the server ends once all is answered. Its exit
    /// status, what else it wrote, and its standard error.
    fn finish(mut self) -> (i32, Vec<Value>, String) {
        drop(self.input.take());
        let until = Instant::now() + WAIT;
        let status = loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                break status;
            }
            assert!(
                Instant::now() < until,
                "the server didn't end when its input did"
            );
            std::thread::sleep(Duration::from_millis(20));
        };
        while let Ok(line) = self.lines.recv_timeout(Duration::from_secs(5)) {
            self.take(line);
        }
        let mut err = String::new();
        if let Some(mut stderr) = self.child.stderr.take() {
            let _ = stderr.read_to_string(&mut err);
        }
        (
            status.code().unwrap_or(-1),
            std::mem::take(&mut self.seen),
            err,
        )
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        if self.child.try_wait().ok().flatten().is_none() {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

/// A golden file the unit tests keep, as JSON.
fn golden(path: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_str(&text).unwrap()
}

/// A tool result's data, checked to be what its text says.
fn data(result: &Value) -> Value {
    assert_eq!(result["isError"], false, "{result}");
    let text = result["content"][0]["text"].as_str().unwrap();
    let structured = result["structuredContent"].clone();
    assert_eq!(serde_json::from_str::<Value>(text).unwrap(), structured);
    structured
}

/// A tool error's code.
fn error_code(result: &Value) -> String {
    assert_eq!(result["isError"], true, "{result}");
    let text = result["content"][0]["text"].as_str().unwrap();
    let error: Value = serde_json::from_str(text).unwrap();
    error["error"]["code"].as_str().unwrap().to_owned()
}

#[test]
fn picacho_mcp_speaks_mcp_on_its_pipes_alone() {
    let sandbox = Sandbox::new("mcp");
    let offered = golden("src/manage/mcp/golden/offered.json");
    let mut server = Server::start(&sandbox, &[]);
    let init = server.initialize("2025-11-25");
    let mut result = init["result"].clone();
    result["serverInfo"]["version"] = json!("<version>");
    assert_eq!(result, offered["2025-11-25"]["initialize"]);
    // The tools the in-process tests hold to, in the same order.
    let tools = server.request("tools/list", json!({}));
    let names: Vec<&Value> = tools["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| &t["name"])
        .collect();
    let golden_names: Vec<&Value> = offered["2025-11-25"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| &t["name"])
        .collect();
    assert_eq!(names, golden_names);
    assert_eq!(
        server.request("resources/list", json!({}))["result"],
        offered["2025-11-25"]["resources"]
    );
    assert_eq!(
        server.request("prompts/list", json!({}))["result"],
        offered["2025-11-25"]["prompts"]
    );
    // Asked of a Picacho the server becomes, in its data folder.
    let status = data(&server.call("status", json!({})));
    assert_eq!(status["answered_by"], "command_line");
    assert_eq!(status["database_encrypted"], false);
    assert_eq!(status["app_lock"], false);
    // Nothing about mail until the person chooses a tier.
    assert_eq!(status["scope"], "off");
    assert_eq!(error_code(&server.call("accounts", json!({}))), "scope");
    let refused = server.request("resources/read", json!({"uri": "picacho://accounts"}));
    assert_eq!(refused["error"]["data"]["code"], "scope", "{refused}");
    let (status, _, stderr) = server.finish();
    assert_eq!(status, 0, "{stderr}");
    // The person lets programs read and draft (Settings → Privacy →
    // Programs on This Computer), with no Picacho running.
    sandbox.let_programs_draft();
    let mut server = Server::start(&sandbox, &[]);
    server.initialize("2025-11-25");
    assert_eq!(
        data(&server.call("status", json!({})))["scope"],
        "triage_and_drafts"
    );
    let accounts = data(&server.call("accounts", json!({})));
    assert_eq!(accounts["accounts"], json!([]));
    let resource = server.request("resources/read", json!({"uri": "picacho://accounts"}));
    assert_eq!(
        resource["result"]["contents"][0]["mimeType"],
        "application/json"
    );
    let missing = server.call("message_get", json!({"id": "nowhere"}));
    assert_eq!(error_code(&missing), "no_such_message");
    let bad = server.call("search", json!({"query": "x", "nope": 1}));
    assert_eq!(error_code(&bad), "bad_request");
    // Input that isn't a message is refused, and the session goes on.
    server.send_raw(b"not json");
    server.send_raw(br#"[{"jsonrpc":"2.0","id":"b","method":"ping"}]"#);
    assert_eq!(server.request("ping", json!({}))["result"], json!({}));
    let (status, messages, stderr) = server.finish();
    assert_eq!(status, 0, "{stderr}");
    // Every line was a message (checked as read); none were requests of
    // the server's, as nothing risky was asked.
    assert!(messages.iter().all(|m| m.get("method").is_none()));
    // Picacho's own messages, if any, went to standard error, never as
    // something that reads as a message.
    assert!(
        stderr.lines().all(|l| !l.trim_start().starts_with('{')),
        "{stderr}"
    );
}

#[test]
fn picacho_mcp_read_only_offers_and_does_no_change() {
    let sandbox = Sandbox::new("read-only");
    let offered = golden("src/manage/mcp/golden/offered.json");
    let mut server = Server::start(&sandbox, &["--read-only"]);
    server.initialize("2025-11-25");
    let tools = server.request("tools/list", json!({}));
    let tools = tools["result"]["tools"].as_array().unwrap();
    assert_eq!(
        tools.len(),
        offered["2025-11-25 --read-only"]["tools"]
            .as_array()
            .unwrap()
            .len()
    );
    assert!(
        tools
            .iter()
            .all(|t| t["annotations"]["readOnlyHint"] == true)
    );
    let trash = server.request(
        "tools/call",
        json!({"name": "message_trash", "arguments": {"ids": ["m1"]}}),
    );
    assert!(trash.get("error").is_some(), "{trash}");
    let (status, _, stderr) = server.finish();
    assert_eq!(status, 0, "{stderr}");
}

#[test]
fn json_envelopes_of_the_binary_are_as_documented() {
    let sandbox = Sandbox::new("json");
    let (status, exit) = sandbox.json(&["status", "--json"]);
    assert_eq!(exit, 0, "{status}");
    assert_eq!(status["schema_version"], 1);
    assert_eq!(status["ok"], true);
    assert_eq!(status["command"], "status");
    assert_eq!(status["data"]["answered_by"], "command_line");
    // A mistake in the command is an envelope too, with its exit status.
    let (wrong, exit) = sandbox.json(&["search", "--nope", "--json"]);
    assert_eq!(wrong["ok"], false);
    assert_eq!(wrong["error"]["exit_status"], exit);
    assert_eq!(exit, 2);
    assert!(wrong["error"]["code"].as_str().unwrap().len() > 1);
    // The registry the binary lists is the one held to its golden file
    // (formats, exit statuses and the running Picacho are the binary's
    // own).
    let (capabilities, exit) = sandbox.json(&["capabilities", "--json"]);
    assert_eq!(exit, 0);
    let listed = &capabilities["data"];
    let kept = golden("src/manage/automation/golden/capabilities.json");
    for field in [
        "operations",
        "options",
        "limits",
        "failures",
        "capabilities",
        "baseline",
        "protocol",
        "schema_version",
    ] {
        assert_eq!(listed[field], kept[field], "{field}");
    }
    assert_eq!(listed["instance"], Value::Null);
    // Each command's schema document comes in the envelope.
    let (schema, exit) = sandbox.json(&["schema", "search", "--json"]);
    assert_eq!(exit, 0);
    assert_eq!(schema["data"]["command"], "search");
    assert_eq!(
        schema["data"]["input"]["$schema"],
        "https://json-schema.org/draft/2020-12/schema"
    );
}
