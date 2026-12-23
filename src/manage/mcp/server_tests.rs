//! The server end to end over a pipe, asking a Picacho of the test's: the
//! protocol's methods, calls answered with their progress, at once and
//! bounded, cancellation, `--read-only`, resources and prompts read
//! through it, and risky changes confirmed with the person.
use super::*;
use crate::manage::automation::{
    AccountSync, ReadMessage, Request, Stage, SyncOutcome, ThreadInfo,
};
use crate::manage::mcp::jsonrpc::PARSE_ERROR;
use std::io::Read as _;
use std::sync::mpsc;

/// What the server writes, kept for the test.
#[derive(Clone, Default)]
struct Written(Arc<Mutex<Vec<u8>>>);

impl Write for Written {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Written {
    fn messages(&self) -> Vec<Value> {
        let bytes = self.0.lock().unwrap().clone();
        String::from_utf8(bytes)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap_or_else(|e| panic!("{line}: {e}")))
            .collect()
    }

    /// The answer to request `id`, if it came.
    fn answer(&self, id: Value) -> Option<Value> {
        self.messages()
            .into_iter()
            .find(|m| m.get("id") == Some(&id) && m.get("method").is_none())
    }

    /// Waits up to five seconds for the answer to `id`.
    fn wait_for(&self, id: Value) -> Value {
        for _ in 0..500 {
            if let Some(answer) = self.answer(id.clone()) {
                return answer;
            }
            crate::sys::thread::sleep(Duration::from_millis(10));
        }
        panic!("no answer to {id}: {:?}", self.messages());
    }
}

/// A Picacho of the test's: a check tells two accounts; `status` waits
/// for the test to let it go (`release`), saying it started (`started`).
struct Fake {
    asked: Mutex<Vec<Asked>>,
    /// What the accounts' fingerprint is made of: changed by the test.
    accounts: std::sync::atomic::AtomicU32,
    started: Mutex<mpsc::Sender<()>>,
    gate: Mutex<bool>,
    opened: Condvar,
}

impl Fake {
    fn new() -> (Arc<Self>, mpsc::Receiver<()>) {
        let (started, waits) = mpsc::channel();
        (
            Arc::new(Self {
                asked: Mutex::new(Vec::new()),
                accounts: std::sync::atomic::AtomicU32::new(0),
                started: Mutex::new(started),
                gate: Mutex::new(false),
                opened: Condvar::new(),
            }),
            waits,
        )
    }

    fn release(&self) {
        *self.gate.lock().unwrap() = true;
        self.opened.notify_all();
    }
}

impl Picacho for Fake {
    fn ask(&self, asked: Asked, progress: &mut dyn FnMut(&Progress)) -> Answered {
        self.asked.lock().unwrap().push(asked.clone());
        if asked.fingerprint {
            let reply = match &asked.request {
                Request::Accounts(_) => Reply::Fingerprint {
                    fingerprint: format!("accounts-{}", self.accounts.load(Ordering::SeqCst)),
                },
                // A Picacho from before fingerprints.
                Request::MessageGet(read) if read.id == "old" => {
                    Reply::failed(Failure::Unsupported, "protocol.fingerprint")
                }
                request => Reply::Fingerprint {
                    fingerprint: format!("{:?}", request.operation().command),
                },
            };
            return Answered::new(reply);
        }
        if let Some(why) = asked.unconfirmed {
            return Answered::new(Reply::failed(
                match why {
                    automation::Unconfirmed::Declined => Failure::Declined,
                    automation::Unconfirmed::Required => Failure::ConfirmationRequired,
                },
                "",
            ));
        }
        let reply = match asked.request {
            Request::Lock {} => Reply::Locked { was_locked: false },
            Request::Sync { .. } => {
                progress(&Progress::at(Stage::Started));
                let accounts: Vec<AccountSync> = (1..=2)
                    .map(|n| AccountSync {
                        id: format!("a{n}"),
                        email: format!("a{n}@example.com"),
                        name: String::new(),
                        outcome: SyncOutcome::Checked { new: 1 },
                    })
                    .collect();
                for (n, account) in accounts.iter().enumerate() {
                    progress(&Progress::account(n as u32 + 1, 2, account.clone()));
                }
                Reply::Synced { accounts }
            }
            Request::Accounts(_) => Reply::Accounts {
                accounts: Vec::new(),
                total: 0,
                next_cursor: None,
                has_more: false,
            },
            Request::MessageGet(ref read) if read.id == "m1" => Reply::Message {
                message: Box::new(ReadMessage {
                    id: "m1".into(),
                    account: "a1".into(),
                    account_email: "ana@example.com".into(),
                    ..ReadMessage::default()
                }),
            },
            Request::MessageGet(_) => Reply::failed(Failure::NoSuchMessage, ""),
            Request::ThreadGet(ref read) if read.id == "m1" => Reply::Thread {
                thread: ThreadInfo {
                    id: "m1".into(),
                    ..ThreadInfo::default()
                },
                messages: vec![ReadMessage {
                    id: "m1".into(),
                    account: "a1".into(),
                    ..ReadMessage::default()
                }],
                untrusted_content: true,
            },
            Request::ThreadGet(_) => Reply::failed(Failure::Locked, ""),
            Request::DraftDelete(ref draft) if draft.id == "gone" => {
                Reply::failed(Failure::NoSuchMessage, "")
            }
            Request::DraftDelete(ref draft) if asked.dry_run => serde_json::from_value(json!({
                "reply": "dry_run",
                "request": {"command": "draft_delete", "id": draft.id},
            }))
            .unwrap(),
            Request::DraftDelete(ref draft) => Reply::DraftDeleted {
                id: draft.id.clone(),
                account: "a1".into(),
            },
            Request::Status {} => {
                let _ = self.started.lock().unwrap().send(());
                let mut open = self.gate.lock().unwrap();
                while !*open {
                    open = self.opened.wait(open).unwrap();
                }
                Reply::failed(Failure::Paused, "")
            }
            _ => panic!("unexpected {:?}", asked.request),
        };
        Answered::new(reply)
    }
}

fn describe(error: Failure, detail: &str) -> String {
    format!("{} {detail}", error.code())
}

/// A server on a pipe: what's written to `input` it reads.
struct Running {
    input: Option<std::io::PipeWriter>,
    written: Written,
    serving: crate::sys::thread::JoinHandle<()>,
}

impl Running {
    fn start(picacho: Arc<dyn Picacho>, read_only: bool) -> Self {
        Self::confirming(picacho, read_only, Confirm::Ask)
    }

    fn confirming(picacho: Arc<dyn Picacho>, read_only: bool, confirm: Confirm) -> Self {
        Self::bounded(picacho, read_only, confirm, None)
    }

    fn bounded(
        picacho: Arc<dyn Picacho>,
        read_only: bool,
        confirm: Confirm,
        bound: Option<Bound>,
    ) -> Self {
        let (reader, writer) = std::io::pipe().unwrap();
        let written = Written::default();
        let out = written.clone();
        let serving = crate::sys::thread::spawn(move || {
            serve(
                std::io::BufReader::new(reader),
                Box::new(out),
                picacho,
                Config {
                    read_only,
                    describe,
                    confirm,
                    bound,
                },
            );
        });
        Self {
            input: Some(writer),
            written,
            serving,
        }
    }

    fn send(&mut self, message: Value) {
        self.send_raw(message.to_string().as_bytes());
    }

    fn send_raw(&mut self, bytes: &[u8]) {
        let input = self.input.as_mut().unwrap();
        input.write_all(bytes).unwrap();
        input.write_all(b"\n").unwrap();
    }

    fn initialize(&mut self) {
        self.initialize_with("2025-06-18", json!({}));
    }

    fn initialize_with(&mut self, version: &str, capabilities: Value) {
        self.send(
            json!({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {
                "protocolVersion": version,
                "capabilities": capabilities,
                "clientInfo": {"name": "test", "version": "1"},
            }}),
        );
        self.send(json!({"jsonrpc": "2.0", "method": "notifications/initialized"}));
        self.written.wait_for(json!(0));
    }

    /// Ends input and waits for the server to end: every call answered.
    fn finish(mut self) -> Written {
        drop(self.input.take());
        self.serving.join().unwrap();
        self.written
    }
}

fn call(id: i64, name: &str, arguments: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "method": "tools/call", "params": {
        "name": name, "arguments": arguments,
    }})
}

fn error_code(answer: &Value) -> i64 {
    answer["error"]["code"]
        .as_i64()
        .unwrap_or_else(|| panic!("{answer}"))
}

#[test]
fn the_protocol_is_spoken() {
    let (fake, _) = Fake::new();
    let mut server = Running::start(fake.clone(), false);
    // Before initialize, a ping alone.
    server.send(json!({"jsonrpc": "2.0", "id": "early", "method": "tools/list"}));
    server.send(json!({"jsonrpc": "2.0", "id": "p0", "method": "ping"}));
    server.initialize();
    server.send(json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}));
    server.send(
        json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {"cursor": "x"}}),
    );
    server.send(json!({"jsonrpc": "2.0", "id": 3, "method": "sampling/createMessage"}));
    server.send(json!({"jsonrpc": "2.0", "id": 4, "method": "initialize", "params": {}}));
    server.send(call(5, "format_disk", json!({})));
    server.send(call(6, "lock", json!({})));
    server.send(call(7, "lock", json!({"nope": true})));
    server.send(
        json!({"jsonrpc": "2.0", "id": 8, "method": "tools/call", "params": {"arguments": {}}}),
    );
    server.send_raw(b"not json");
    server.send_raw(b"");
    server.send_raw(&vec![b'x'; MAX_MESSAGE + 1]);
    server.send(json!({"jsonrpc": "2.0", "id": 9, "method": "ping"}));
    let written = server.finish();
    let answer = |id: Value| written.answer(id.clone()).unwrap_or_else(|| panic!("{id}"));
    assert_eq!(error_code(&answer(json!("early"))), INVALID_REQUEST);
    assert_eq!(answer(json!("p0"))["result"], json!({}));
    let init = answer(json!(0));
    assert_eq!(init["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(
        init["result"]["capabilities"]["tools"],
        json!({"listChanged": true})
    );
    assert_eq!(
        init["result"]["capabilities"]["resources"],
        json!({"subscribe": true, "listChanged": false})
    );
    assert_eq!(
        init["result"]["capabilities"]["prompts"],
        json!({"listChanged": false})
    );
    assert_eq!(init["result"]["serverInfo"]["name"], "picacho");
    assert!(
        init["result"]["instructions"]
            .as_str()
            .unwrap()
            .contains("untrusted_content")
    );
    let tools = answer(json!(1))["result"]["tools"]
        .as_array()
        .unwrap()
        .clone();
    assert!(tools.iter().any(|t| t["name"] == "search"));
    assert!(tools.iter().all(|t| t.get("outputSchema").is_some()));
    assert_eq!(error_code(&answer(json!(2))), INVALID_PARAMS);
    assert_eq!(error_code(&answer(json!(3))), METHOD_NOT_FOUND);
    assert_eq!(error_code(&answer(json!(4))), INVALID_REQUEST);
    assert_eq!(error_code(&answer(json!(5))), INVALID_PARAMS);
    let locked = answer(json!(6));
    assert_eq!(locked["result"]["isError"], false);
    assert_eq!(
        locked["result"]["structuredContent"],
        json!({"was_locked": false})
    );
    assert_eq!(answer(json!(7))["result"]["isError"], true);
    assert_eq!(error_code(&answer(json!(8))), INVALID_PARAMS);
    // Unreadable and too long messages are said under no id.
    let unnamed: Vec<i64> = written
        .messages()
        .iter()
        .filter(|m| m["id"].is_null())
        .map(error_code)
        .collect();
    assert_eq!(unnamed, [PARSE_ERROR, INVALID_REQUEST]);
    assert_eq!(answer(json!(9))["result"], json!({}));
    // Notifications are never answered; every message is a line of
    // JSON-RPC 2.0.
    assert!(written.messages().iter().all(|m| m["jsonrpc"] == "2.0"));
    // Asked as an MCP server, once: the refused call never reached it.
    let asked = fake.asked.lock().unwrap();
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].client, automation::Client::Mcp);
}

#[test]
fn progress_comes_ahead_of_the_answer() {
    let (fake, _) = Fake::new();
    let mut server = Running::start(fake, false);
    server.initialize();
    server.send(
        json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {
            "name": "sync", "arguments": {}, "_meta": {"progressToken": "sync-1"},
        }}),
    );
    // Without a token, nothing is told.
    server.send(call(2, "sync", json!({})));
    server.send(
        json!({"jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": {
            "name": "sync", "_meta": {"progressToken": 1.5},
        }}),
    );
    let written = server.finish();
    let messages = written.messages();
    let answered = messages
        .iter()
        .position(|m| m["id"] == 1)
        .expect("sync answered");
    let steps: Vec<(f64, Option<u64>)> = messages[..answered]
        .iter()
        .filter(|m| m["method"] == "notifications/progress")
        .map(|m| {
            assert_eq!(m["params"]["progressToken"], "sync-1");
            (
                m["params"]["progress"].as_f64().unwrap(),
                m["params"]["total"].as_u64(),
            )
        })
        .collect();
    assert_eq!(steps, [(0.0, None), (1.0, Some(2)), (2.0, Some(2))]);
    let notified = messages
        .iter()
        .filter(|m| m["method"] == "notifications/progress")
        .count();
    assert_eq!(notified, 3);
    let synced = &messages[answered]["result"];
    assert_eq!(synced["isError"], false);
    assert_eq!(
        synced["structuredContent"]["accounts"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    validate_output("sync", &synced["structuredContent"]);
    assert_eq!(
        error_code(&written.answer(json!(3)).unwrap()),
        INVALID_PARAMS
    );
}

fn validate_output(name: &str, data: &Value) {
    let operation = automation::operation(name).unwrap();
    automation::schema::validate(&operation.output_schema(), data).unwrap();
}

#[test]
fn calls_are_answered_at_once_and_cancelled_ones_never() {
    let (fake, started) = Fake::new();
    let mut server = Running::start(fake.clone(), false);
    server.initialize();
    server.send(call(1, "status", json!({})));
    started.recv_timeout(Duration::from_secs(5)).unwrap();
    // Another call goes on meanwhile; the same id twice is refused.
    server.send(call(2, "lock", json!({})));
    assert_eq!(
        server.written.wait_for(json!(2))["result"]["isError"],
        false
    );
    server.send(call(1, "lock", json!({})));
    assert_eq!(
        error_code(&server.written.wait_for(json!(1))),
        INVALID_REQUEST
    );
    server.written.0.lock().unwrap().clear();
    // Cancelled, then a ping: once it's answered, the cancellation was
    // read.
    server.send(
        json!({"jsonrpc": "2.0", "method": "notifications/cancelled", "params": {"requestId": 1}}),
    );
    server.send(json!({"jsonrpc": "2.0", "id": "after", "method": "ping"}));
    server.written.wait_for(json!("after"));
    fake.release();
    let written = server.finish();
    // Nothing is said of the cancelled call.
    assert!(
        written.answer(json!(1)).is_none(),
        "{:?}",
        written.messages()
    );
}

#[test]
fn calls_beyond_the_bound_are_answered_busy() {
    let (fake, started) = Fake::new();
    let mut server = Running::start(fake.clone(), false);
    server.initialize();
    for id in 1..=MAX_PENDING as i64 {
        server.send(call(id, "status", json!({})));
    }
    // As many as are asked at once start; the rest wait.
    for _ in 0..MAX_CALLS {
        started.recv_timeout(Duration::from_secs(5)).unwrap();
    }
    assert!(started.recv_timeout(Duration::from_millis(200)).is_err());
    let over = MAX_PENDING as i64 + 1;
    server.send(call(over, "status", json!({})));
    let busy = server.written.wait_for(json!(over));
    assert_eq!(busy["result"]["isError"], true);
    let text: Value =
        serde_json::from_str(busy["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(text["error"]["code"], "busy");
    fake.release();
    let written = server.finish();
    for id in 1..=MAX_PENDING as i64 {
        let answer = written.answer(json!(id)).unwrap();
        assert_eq!(answer["result"]["isError"], true, "{answer}");
    }
    assert_eq!(fake.asked.lock().unwrap().len(), MAX_PENDING);
}

#[test]
fn read_only_changes_nothing() {
    let (fake, _) = Fake::new();
    let mut server = Running::start(fake.clone(), true);
    server.initialize();
    server.send(json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}));
    server.send(call(2, "lock", json!({})));
    server.send(call(
        3,
        "action_items_extract",
        json!({"id": "m1", "add_tasks": true}),
    ));
    let written = server.finish();
    let tools = written.answer(json!(1)).unwrap()["result"]["tools"]
        .as_array()
        .unwrap()
        .clone();
    assert!(
        tools
            .iter()
            .all(|t| t["annotations"]["readOnlyHint"] == true)
    );
    assert!(!tools.iter().any(|t| t["name"] == "lock"));
    assert_eq!(
        error_code(&written.answer(json!(2)).unwrap()),
        INVALID_PARAMS
    );
    let refused = written.answer(json!(3)).unwrap();
    assert_eq!(refused["result"]["isError"], true);
    assert!(fake.asked.lock().unwrap().is_empty());
    assert!(
        written.answer(json!(0)).unwrap()["result"]["instructions"]
            .as_str()
            .unwrap()
            .contains("read-only")
    );
}

#[test]
fn lines_are_bounded() {
    let mut input = std::io::Cursor::new(b"short\nxxxxxxxxxx\n\ntail".to_vec());
    let mut lines = Vec::new();
    while let Some(line) = next_line(&mut input, 5).unwrap() {
        lines.push(match line {
            Line::Message(bytes) => String::from_utf8(bytes).unwrap(),
            Line::TooLong => "<too long>".to_owned(),
        });
    }
    assert_eq!(lines, ["short", "<too long>", "", "tail"]);
    let mut rest = String::new();
    input.read_to_string(&mut rest).unwrap();
    assert!(rest.is_empty());
}

fn request(id: Value, method: &str, params: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params})
}

#[test]
fn resources_are_listed_and_read_through_picacho() {
    let (fake, _) = Fake::new();
    let mut server = Running::start(fake.clone(), true);
    server.send(request(json!("early"), "resources/list", json!({})));
    server.initialize();
    server.send(request(json!(1), "resources/list", json!({})));
    server.send(request(json!(2), "resources/templates/list", json!({})));
    server.send(request(json!(3), "resources/list", json!({"cursor": "x"})));
    server.send(request(
        json!(4),
        "resources/read",
        json!({"uri": "picacho://accounts"}),
    ));
    server.send(request(
        json!(5),
        "resources/read",
        json!({"uri": "picacho://mail/ana@example.com/m1"}),
    ));
    // Another account's address names no message.
    server.send(request(
        json!(6),
        "resources/read",
        json!({"uri": "picacho://mail/a2/m1"}),
    ));
    server.send(request(
        json!(7),
        "resources/read",
        json!({"uri": "picacho://mail/a1/m9"}),
    ));
    server.send(request(
        json!(8),
        "resources/read",
        json!({"uri": "picacho://thread/a1/m2"}),
    ));
    server.send(request(
        json!(9),
        "resources/read",
        json!({"uri": "picacho://nothing"}),
    ));
    server.send(request(
        json!(10),
        "resources/read",
        json!({"uri": "picacho://mail/a1/%zz"}),
    ));
    server.send(request(json!(11), "resources/read", json!({})));
    let written = server.finish();
    let answer = |id: Value| written.answer(id.clone()).unwrap_or_else(|| panic!("{id}"));
    assert_eq!(error_code(&answer(json!("early"))), INVALID_REQUEST);
    let listed = answer(json!(1));
    assert_eq!(listed["result"]["resources"].as_array().unwrap().len(), 3);
    let templates = answer(json!(2));
    assert_eq!(
        templates["result"]["resourceTemplates"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(error_code(&answer(json!(3))), INVALID_PARAMS);
    let accounts = &answer(json!(4))["result"]["contents"][0];
    assert_eq!(accounts["uri"], "picacho://accounts");
    let data: Value = serde_json::from_str(accounts["text"].as_str().unwrap()).unwrap();
    validate_output("accounts", &data);
    let mail = &answer(json!(5))["result"]["contents"][0];
    assert_eq!(mail["uri"], "picacho://mail/ana@example.com/m1");
    assert_eq!(error_code(&answer(json!(6))), jsonrpc::RESOURCE_NOT_FOUND);
    assert_eq!(error_code(&answer(json!(7))), jsonrpc::RESOURCE_NOT_FOUND);
    let locked = answer(json!(8));
    assert_eq!(error_code(&locked), REFUSED);
    assert_eq!(locked["error"]["data"]["code"], "locked");
    assert_eq!(error_code(&answer(json!(9))), jsonrpc::RESOURCE_NOT_FOUND);
    assert_eq!(error_code(&answer(json!(10))), INVALID_PARAMS);
    assert_eq!(error_code(&answer(json!(11))), INVALID_PARAMS);
    // Asked as an MCP server, each read once: the malformed never.
    let asked = fake.asked.lock().unwrap();
    assert_eq!(asked.len(), 5);
    assert!(asked.iter().all(|a| a.client == automation::Client::Mcp));
}

#[test]
fn prompts_embed_what_they_concern() {
    let (fake, _) = Fake::new();
    let mut server = Running::start(fake.clone(), false);
    server.initialize();
    server.send(request(json!(1), "prompts/list", json!({})));
    server.send(request(
        json!(2),
        "prompts/get",
        json!({"name": "summarize-thread", "arguments": {"account": "a1", "id": "m1"}}),
    ));
    server.send(request(
        json!(3),
        "prompts/get",
        json!({"name": "draft-reply", "arguments": {"account": "a1", "id": "m2"}}),
    ));
    server.send(request(
        json!(4),
        "prompts/get",
        json!({"name": "triage-inbox"}),
    ));
    server.send(request(
        json!(5),
        "prompts/get",
        json!({"name": "summarize-thread", "arguments": {"id": "m1"}}),
    ));
    server.send(request(json!(6), "prompts/get", json!({"name": "nope"})));
    server.send(request(json!(7), "prompts/get", json!({})));
    let written = server.finish();
    let answer = |id: i64| written.answer(json!(id)).unwrap_or_else(|| panic!("{id}"));
    let names: Vec<String> = answer(1)["result"]["prompts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["name"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(
        names,
        [
            "triage-inbox",
            "summarize-thread",
            "draft-reply",
            "meeting-prep"
        ]
    );
    let summary = &answer(2)["result"]["messages"];
    assert_eq!(summary[1]["content"]["type"], "resource");
    assert_eq!(
        summary[1]["content"]["resource"]["uri"],
        "picacho://thread/a1/m1"
    );
    // Not readable: said, so the model asks the tools.
    let reply = &answer(3)["result"]["messages"];
    assert_eq!(reply[1]["content"]["type"], "text");
    assert!(
        reply[1]["content"]["text"]
            .as_str()
            .unwrap()
            .contains("locked")
    );
    assert_eq!(answer(4)["result"]["messages"].as_array().unwrap().len(), 1);
    for id in [5, 6, 7] {
        assert_eq!(error_code(&answer(id)), INVALID_PARAMS, "{id}");
    }
    // The triage prompt reads nothing.
    assert_eq!(fake.asked.lock().unwrap().len(), 2);
}

/// Waits up to five seconds for the server's `n`th question.
fn question(written: &Written, n: usize) -> Value {
    for _ in 0..500 {
        let asked: Vec<Value> = written
            .messages()
            .into_iter()
            .filter(|m| m["method"] == "elicitation/create")
            .collect();
        if asked.len() > n {
            return asked[n].clone();
        }
        crate::sys::thread::sleep(Duration::from_millis(10));
    }
    panic!("no question {n}: {:?}", written.messages());
}

fn error_text(answer: &Value) -> Value {
    assert_eq!(answer["result"]["isError"], true, "{answer}");
    serde_json::from_str(answer["result"]["content"][0]["text"].as_str().unwrap()).unwrap()
}

#[test]
fn risky_changes_wait_for_the_person() {
    let (fake, _) = Fake::new();
    let mut server = Running::start(fake.clone(), false);
    server.initialize_with("2025-11-25", json!({"elicitation": {}}));
    // Allowed.
    server.send(call(
        1,
        "draft_delete",
        json!({"id": "d1", "idempotency_key": "k1"}),
    ));
    let asked = question(&server.written, 0);
    assert_eq!(asked["params"]["mode"], "form");
    assert!(
        asked["params"]["message"]
            .as_str()
            .unwrap()
            .contains("delete a draft")
    );
    // Nothing done yet but the check.
    assert!(server.written.answer(json!(1)).is_none());
    server.send(json!({"jsonrpc": "2.0", "id": asked["id"], "result": {
        "action": "accept", "content": {"confirm": true},
    }}));
    let deleted = server.written.wait_for(json!(1));
    assert_eq!(deleted["result"]["isError"], false, "{deleted}");
    assert_eq!(deleted["result"]["structuredContent"]["id"], "d1");
    // Declined.
    server.send(call(2, "draft_delete", json!({"id": "d2"})));
    let asked = question(&server.written, 1);
    server.send(json!({"jsonrpc": "2.0", "id": asked["id"], "result": {"action": "decline"}}));
    let declined = server.written.wait_for(json!(2));
    assert_eq!(error_text(&declined)["error"]["code"], confirm::DECLINED);
    // A client's error is no answer.
    server.send(call(3, "draft_delete", json!({"id": "d3"})));
    let asked = question(&server.written, 2);
    server.send(
        json!({"jsonrpc": "2.0", "id": asked["id"], "error": {"code": -32601, "message": "no"}}),
    );
    assert_eq!(
        error_text(&server.written.wait_for(json!(3)))["error"]["code"],
        confirm::DECLINED
    );
    // What the check refuses is answered without asking.
    server.send(call(4, "draft_delete", json!({"id": "gone"})));
    assert_eq!(
        error_text(&server.written.wait_for(json!(4)))["error"]["code"],
        "no_such_message"
    );
    // A dry run isn't asked about.
    server.send(call(
        5,
        "draft_delete",
        json!({"id": "d5", "dry_run": true}),
    ));
    assert_eq!(
        server.written.wait_for(json!(5))["result"]["isError"],
        false
    );
    // A stray answer is passed by.
    server.send(json!({"jsonrpc": "2.0", "id": "picacho-confirm-99", "result": {}}));
    let written = server.finish();
    let questions = written
        .messages()
        .iter()
        .filter(|m| m["method"] == "elicitation/create")
        .count();
    assert_eq!(questions, 3);
    let asked = fake.asked.lock().unwrap();
    type Done = (
        String,
        bool,
        Option<String>,
        Option<automation::Unconfirmed>,
    );
    let done: Vec<Done> = asked
        .iter()
        .map(|a| {
            let id = match &a.request {
                Request::DraftDelete(d) => d.id.clone(),
                other => panic!("{other:?}"),
            };
            (id, a.dry_run, a.idempotency_key.clone(), a.unconfirmed)
        })
        .collect();
    // Each checked first, under no key; only the allowed one done; those
    // not allowed told, to be recorded.
    let declined = Some(automation::Unconfirmed::Declined);
    assert_eq!(
        done,
        [
            ("d1".to_owned(), true, None, None),
            ("d1".to_owned(), false, Some("k1".to_owned()), None),
            ("d2".to_owned(), true, None, None),
            ("d2".to_owned(), false, None, declined),
            ("d3".to_owned(), true, None, None),
            ("d3".to_owned(), false, None, declined),
            ("gone".to_owned(), true, None, None),
            ("d5".to_owned(), true, None, None),
        ]
    );
}

#[test]
fn a_question_is_taken_back_when_its_call_is_cancelled_or_input_ends() {
    let (fake, _) = Fake::new();
    let mut server = Running::start(fake.clone(), false);
    server.initialize_with("2025-06-18", json!({"elicitation": {}}));
    server.send(call(1, "draft_delete", json!({"id": "d1"})));
    let asked = question(&server.written, 0);
    assert!(asked["params"].get("mode").is_none());
    server.send(
        json!({"jsonrpc": "2.0", "method": "notifications/cancelled", "params": {"requestId": 1}}),
    );
    // The question is withdrawn, the call never answered.
    for _ in 0..500 {
        if server
            .written
            .messages()
            .iter()
            .any(|m| m["method"] == "notifications/cancelled")
        {
            break;
        }
        crate::sys::thread::sleep(Duration::from_millis(10));
    }
    server.send(call(2, "draft_delete", json!({"id": "d2"})));
    question(&server.written, 1);
    // Input ends with a question unanswered: left undone, and the server
    // ends.
    let written = server.finish();
    let withdrawn: Vec<Value> = written
        .messages()
        .into_iter()
        .filter(|m| m["method"] == "notifications/cancelled")
        .collect();
    assert_eq!(withdrawn.len(), 1);
    assert_eq!(withdrawn[0]["params"]["requestId"], asked["id"]);
    assert!(written.answer(json!(1)).is_none());
    assert_eq!(
        error_text(&written.answer(json!(2)).unwrap())["error"]["code"],
        confirm::DECLINED
    );
    // Checked, then (cancelled or left unanswered) recorded as declined;
    // never done.
    let asked = fake.asked.lock().unwrap();
    assert_eq!(asked.len(), 4);
    assert!(
        asked
            .iter()
            .all(|a| a.dry_run || a.unconfirmed == Some(automation::Unconfirmed::Declined))
    );
}

#[test]
fn clients_that_cant_be_asked_are_left_to_themselves_unless_required() {
    // Without elicitation: through, as before.
    let (fake, _) = Fake::new();
    let mut server = Running::start(fake.clone(), false);
    server.initialize();
    server.send(call(1, "draft_delete", json!({"id": "d1"})));
    let written = server.finish();
    assert_eq!(
        written.answer(json!(1)).unwrap()["result"]["isError"],
        false
    );
    assert_eq!(fake.asked.lock().unwrap().len(), 1);
    // `--require-confirmation`: refused, and an older MCP can't be asked.
    for (version, capabilities) in [
        ("2025-06-18", json!({})),
        ("2025-03-26", json!({"elicitation": {}})),
    ] {
        let (fake, _) = Fake::new();
        let mut server = Running::confirming(fake.clone(), false, Confirm::Require);
        server.initialize_with(version, capabilities);
        server.send(call(1, "draft_delete", json!({"id": "d1"})));
        server.send(call(2, "lock", json!({})));
        let written = server.finish();
        assert_eq!(
            error_text(&written.answer(json!(1)).unwrap())["error"]["code"],
            confirm::REQUIRED
        );
        assert_eq!(
            written.answer(json!(2)).unwrap()["result"]["isError"],
            false
        );
        let asked = fake.asked.lock().unwrap();
        assert_eq!(asked.len(), 2, "{version}");
        // Told, to be recorded, and never done. The two are asked on
        // threads of their own, in either order.
        let deleted = asked
            .iter()
            .find(|a| matches!(a.request, Request::DraftDelete(_)))
            .expect("draft_delete told");
        assert_eq!(deleted.unconfirmed, Some(automation::Unconfirmed::Required));
        assert!(asked.iter().any(|a| matches!(a.request, Request::Lock {})));
    }
}

/// Waits up to five seconds for `count` notifications that `uri` changed.
fn updates(written: &Written, uri: &str, count: usize) -> usize {
    let seen = || {
        written
            .messages()
            .iter()
            .filter(|m| {
                m["method"] == "notifications/resources/updated" && m["params"]["uri"] == uri
            })
            .count()
    };
    for _ in 0..500 {
        if seen() >= count {
            break;
        }
        crate::sys::thread::sleep(Duration::from_millis(10));
    }
    seen()
}

#[test]
fn resources_subscribed_to_are_watched_by_their_fingerprint() {
    let (fake, _) = Fake::new();
    let mut server = Running::start(fake.clone(), false);
    server.initialize();
    let subscribe = |server: &mut Running, id: i64, uri: &str| {
        server.send(request(
            json!(id),
            "resources/subscribe",
            json!({"uri": uri}),
        ));
        server.written.wait_for(json!(id))
    };
    assert_eq!(
        subscribe(&mut server, 1, "PICACHO://accounts")["result"],
        json!({})
    );
    assert_eq!(
        subscribe(&mut server, 2, "picacho://thread/a1/m1")["result"],
        json!({})
    );
    // Its first look is its baseline: nothing told.
    let looked = |fake: &Fake, n: usize| {
        for _ in 0..500 {
            if fake.asked.lock().unwrap().len() >= n {
                return;
            }
            crate::sys::thread::sleep(Duration::from_millis(10));
        }
        panic!("not looked at");
    };
    looked(&fake, 2);
    fake.accounts.store(1, Ordering::SeqCst);
    assert_eq!(updates(&server.written, "picacho://accounts", 1), 1);
    // Told once a change, not at every look.
    crate::sys::thread::sleep(POLL * 3);
    assert_eq!(updates(&server.written, "picacho://accounts", 1), 1);
    assert_eq!(updates(&server.written, "picacho://thread/a1/m1", 0), 0);
    // Unsubscribed: no more.
    server.send(request(
        json!(3),
        "resources/unsubscribe",
        json!({"uri": "picacho://accounts"}),
    ));
    assert_eq!(server.written.wait_for(json!(3))["result"], json!({}));
    fake.accounts.store(2, Ordering::SeqCst);
    crate::sys::thread::sleep(POLL * 3);
    assert_eq!(updates(&server.written, "picacho://accounts", 2), 1);
    // What can't be watched, and too many.
    server.send(request(
        json!(4),
        "resources/subscribe",
        json!({"uri": "picacho://nope"}),
    ));
    server.send(request(
        json!(5),
        "resources/subscribe",
        json!({"uri": "picacho://mail/a/%zz"}),
    ));
    server.send(request(json!(6), "resources/unsubscribe", json!({})));
    assert_eq!(
        error_code(&server.written.wait_for(json!(4))),
        jsonrpc::RESOURCE_NOT_FOUND
    );
    assert_eq!(
        error_code(&server.written.wait_for(json!(5))),
        INVALID_PARAMS
    );
    assert_eq!(
        error_code(&server.written.wait_for(json!(6))),
        INVALID_PARAMS
    );
    for n in 0..MAX_SUBSCRIPTIONS as i64 {
        subscribe(&mut server, 100 + n, &format!("picacho://mail/a1/x{n}"));
    }
    let over = subscribe(&mut server, 200, "picacho://mail/a1/over");
    assert_eq!(error_code(&over), REFUSED);
    assert_eq!(over["error"]["data"]["code"], "too_many_subscriptions");
    // The same again is no new one.
    assert_eq!(
        subscribe(&mut server, 201, "picacho://mail/a1/x0")["result"],
        json!({})
    );
    let written = server.finish();
    // Watched by fingerprint alone, as an MCP server.
    let asked = fake.asked.lock().unwrap();
    assert!(
        asked
            .iter()
            .all(|a| a.fingerprint && a.client == automation::Client::Mcp)
    );
    drop(asked);
    // Every notification is one the schema has.
    let schema = automation::operation("mcp").unwrap().output_schema();
    for message in written.messages() {
        automation::schema::validate(&schema, &message)
            .unwrap_or_else(|e| panic!("{message}: {e}"));
    }
}

#[test]
fn a_picacho_that_cant_fingerprint_ends_the_watch() {
    let (fake, _) = Fake::new();
    let mut server = Running::start(fake.clone(), false);
    server.initialize();
    server.send(request(
        json!(1),
        "resources/subscribe",
        json!({"uri": "picacho://mail/a1/old"}),
    ));
    assert_eq!(server.written.wait_for(json!(1))["result"], json!({}));
    crate::sys::thread::sleep(POLL * 4);
    let written = server.finish();
    // Looked at once, then dropped.
    assert_eq!(fake.asked.lock().unwrap().len(), 1);
    assert_eq!(updates(&written, "picacho://mail/a1/old", 0), 0);
}

/// A Picacho of the test's that says what it can do (`capabilities`, and
/// `changed` once the test changes it), and whose `status` waits until the
/// call is stopped (`ask_until`).
struct Peer {
    capabilities: Mutex<Option<Vec<String>>>,
    changed: AtomicBool,
    /// `status` calls being asked, and those stopped.
    entered: std::sync::atomic::AtomicUsize,
    stopped: std::sync::atomic::AtomicUsize,
}

impl Peer {
    fn new(capabilities: Option<Vec<String>>) -> Arc<Self> {
        Arc::new(Self {
            capabilities: Mutex::new(capabilities),
            changed: AtomicBool::new(false),
            entered: std::sync::atomic::AtomicUsize::new(0),
            stopped: std::sync::atomic::AtomicUsize::new(0),
        })
    }

    /// Calls now go to one that can do `capabilities`.
    fn becomes(&self, capabilities: Option<Vec<String>>) {
        *self.capabilities.lock().unwrap() = capabilities;
        self.changed.store(true, Ordering::Release);
    }
}

impl Picacho for Peer {
    fn ask(&self, asked: Asked, progress: &mut dyn FnMut(&Progress)) -> Answered {
        self.ask_until(asked, progress, &|| false)
    }

    fn ask_until(
        &self,
        asked: Asked,
        _: &mut dyn FnMut(&Progress),
        stopped: &dyn Fn() -> bool,
    ) -> Answered {
        match asked.request {
            Request::Status {} => {
                self.entered.fetch_add(1, Ordering::AcqRel);
                while !stopped() {
                    crate::sys::thread::sleep(Duration::from_millis(5));
                }
                self.stopped.fetch_add(1, Ordering::AcqRel);
                Answered::new(Reply::failed(Failure::Unavailable, "stopped"))
            }
            _ => Answered::new(Reply::Locked { was_locked: false }),
        }
    }

    fn capabilities(&self) -> Option<Vec<String>> {
        self.changed.store(false, Ordering::Release);
        self.capabilities.lock().unwrap().clone()
    }

    fn changed(&self) -> bool {
        self.changed.swap(false, Ordering::AcqRel)
    }
}

/// Every capability this Picacho has but `lacking`.
fn all_but(lacking: &[&str]) -> Vec<String> {
    automation::CAPABILITIES
        .iter()
        .filter(|c| !lacking.contains(c))
        .map(|c| (*c).to_owned())
        .collect()
}

fn tool_names(answer: &Value) -> Vec<String> {
    answer["result"]["tools"]
        .as_array()
        .unwrap_or_else(|| panic!("{answer}"))
        .iter()
        .map(|t| t["name"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn tools_keep_to_the_picacho_answering() {
    let peer = Peer::new(Some(all_but(&["operation.tasks_add", "search.body"])));
    let mut server = Running::start(peer.clone(), false);
    server.initialize();
    server.send(json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}));
    let first = server.written.wait_for(json!(1));
    let names = tool_names(&first);
    assert!(!names.iter().any(|n| n == "tasks_add"));
    assert!(names.iter().any(|n| n == "tasks_list"));
    let search = first["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["name"] == "search")
        .unwrap()
        .clone();
    let properties = &search["inputSchema"]["properties"];
    assert!(properties.get("query").is_some() && properties.get("cursor").is_some());
    assert!(properties.get("body").is_none() && properties.get("max_body_chars").is_none());
    // Calls go to another, newer one: the client is told, and the list
    // follows.
    peer.becomes(None);
    for _ in 0..500 {
        if server
            .written
            .messages()
            .iter()
            .any(|m| m["method"] == "notifications/tools/list_changed")
        {
            break;
        }
        crate::sys::thread::sleep(Duration::from_millis(10));
    }
    server.send(json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}));
    let all = tool_names(&server.written.wait_for(json!(2)));
    assert!(all.iter().any(|n| n == "tasks_add"));
    // One that can't be told an MCP server asks would refuse every call.
    peer.becomes(Some(all_but(&["protocol.client"])));
    server.send(json!({"jsonrpc": "2.0", "id": 3, "method": "tools/list"}));
    assert!(tool_names(&server.written.wait_for(json!(3))).is_empty());
    let written = server.finish();
    let told = written
        .messages()
        .iter()
        .filter(|m| m["method"] == "notifications/tools/list_changed")
        .count();
    assert!(told >= 1, "{:?}", written.messages());
}

#[test]
fn a_cancelled_call_is_no_longer_waited_for() {
    let peer = Peer::new(None);
    let mut server = Running::start(peer.clone(), false);
    server.initialize();
    // Every slot taken by a call that never ends by itself.
    for id in 1..=MAX_CALLS as i64 {
        server.send(call(id, "status", json!({})));
    }
    for _ in 0..500 {
        if peer.entered.load(Ordering::Acquire) == MAX_CALLS {
            break;
        }
        crate::sys::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(peer.entered.load(Ordering::Acquire), MAX_CALLS);
    server.send(call(100, "lock", json!({})));
    crate::sys::thread::sleep(Duration::from_millis(100));
    assert!(server.written.answer(json!(100)).is_none());
    for id in 1..=MAX_CALLS as i64 {
        server.send(json!({"jsonrpc": "2.0", "method": "notifications/cancelled", "params": {"requestId": id}}));
    }
    // Their slots are free at once: the waiting call is answered.
    let locked = server.written.wait_for(json!(100));
    assert_eq!(locked["result"]["isError"], false);
    let written = server.finish();
    assert_eq!(peer.stopped.load(Ordering::Acquire), MAX_CALLS);
    for id in 1..=MAX_CALLS as i64 {
        assert!(written.answer(json!(id)).is_none(), "{id}");
    }
}

/// The organization's policy, as the server starts with it: what it keeps
/// from MCP servers isn't listed, and is refused without asking Picacho.
#[test]
fn the_policy_bounds_what_is_offered_and_asked() {
    use crate::manage::automation::Scope;
    use crate::manage::policy::Policy;
    let names = |answer: &Value, list: &str, key: &str| -> Vec<String> {
        answer["result"][list]
            .as_array()
            .unwrap_or_else(|| panic!("{answer}"))
            .iter()
            .map(|t| t[key].as_str().unwrap().to_owned())
            .collect()
    };
    // DisableMcp: what needs no tier alone.
    let off = Bound::of(&Policy {
        disable_mcp: true,
        ..Policy::default()
    });
    assert_eq!(
        off,
        Some(Bound {
            cap: Scope::Off,
            key: "DisableMcp"
        })
    );
    let (fake, _) = Fake::new();
    let mut server = Running::bounded(fake.clone(), false, Confirm::Ask, off);
    server.initialize();
    server.send(json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}));
    server.send(json!({"jsonrpc": "2.0", "id": 2, "method": "resources/list"}));
    server.send(json!({"jsonrpc": "2.0", "id": 3, "method": "resources/templates/list"}));
    server.send(json!({"jsonrpc": "2.0", "id": 4, "method": "prompts/list"}));
    server.send(call(5, "search", json!({"query": "from:ana"})));
    server.send(call(6, "lock", json!({})));
    server.send(
        json!({"jsonrpc": "2.0", "id": 7, "method": "resources/read",
        "params": {"uri": "picacho://accounts"}}),
    );
    server.send(
        json!({"jsonrpc": "2.0", "id": 8, "method": "resources/subscribe",
        "params": {"uri": "picacho://accounts"}}),
    );
    let written = server.finish();
    let answer = |id: i64| written.answer(json!(id)).unwrap();
    let tools = names(&answer(1), "tools", "name");
    assert!(tools.contains(&"lock".to_owned()), "{tools:?}");
    for tool in &tools {
        assert_eq!(
            automation::operation(tool).unwrap().scope,
            Scope::Off,
            "{tool}"
        );
    }
    assert!(names(&answer(2), "resources", "uri").is_empty());
    assert!(names(&answer(3), "resourceTemplates", "uriTemplate").is_empty());
    assert!(names(&answer(4), "prompts", "name").is_empty());
    let refused = answer(5);
    assert_eq!(refused["result"]["isError"], true);
    let text = refused["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        text.contains("policy") && text.contains("DisableMcp"),
        "{text}"
    );
    assert_eq!(answer(6)["result"]["isError"], false);
    assert!(answer(7).get("error").is_some(), "{}", answer(7));
    assert!(answer(8).get("error").is_some(), "{}", answer(8));
    // Only the lock reached Picacho.
    let asked = fake.asked.lock().unwrap();
    assert_eq!(asked.len(), 1);
    assert!(matches!(asked[0].request, Request::Lock {}));
    drop(asked);

    // AllowedAutomationScopes: up to its highest tier.
    let metadata = Bound::of(&Policy {
        allowed_automation_scopes: Some(vec![Scope::ReadMetadata]),
        ..Policy::default()
    });
    let (fake, _) = Fake::new();
    let mut server = Running::bounded(fake.clone(), false, Confirm::Ask, metadata);
    server.initialize();
    server.send(json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}));
    server.send(json!({"jsonrpc": "2.0", "id": 2, "method": "resources/list"}));
    server.send(call(3, "message_get", json!({"id": "m1"})));
    let written = server.finish();
    let tools = names(&written.answer(json!(1)).unwrap(), "tools", "name");
    assert!(tools.contains(&"search".to_owned()), "{tools:?}");
    assert!(!tools.contains(&"message_get".to_owned()), "{tools:?}");
    assert!(!tools.contains(&"draft_create".to_owned()), "{tools:?}");
    assert_eq!(
        names(&written.answer(json!(2)).unwrap(), "resources", "uri"),
        ["picacho://accounts"]
    );
    let text = written.answer(json!(3)).unwrap()["result"]["content"][0]["text"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(text.contains("AllowedAutomationScopes"), "{text}");
    assert!(fake.asked.lock().unwrap().is_empty());
    // Nothing kept: no bound.
    assert_eq!(Bound::of(&Policy::default()), None);
}
