//! `picacho mcp`: typed as a command, and its tools asked over a session
//! with the Picacho on the profile, their progress told.
use super::*;
#[cfg(unix)]
use crate::manage::automation::{AccountSync, Client, Request as Asking, SyncOutcome};
use serde_json::Value;
#[cfg(unix)]
use serde_json::json;
use std::ffi::OsString;

fn parsed(words: &[&str]) -> Option<Result<Invocation, UsageError>> {
    parse(&words.iter().map(OsString::from).collect::<Vec<_>>())
}

#[test]
fn mcp_is_typed() {
    let mcp = |words: &[&str]| match parsed(words) {
        Some(Ok(Invocation {
            command:
                Command::Mcp {
                    read_only,
                    require_confirmation: false,
                },
            ensure_background,
            profile,
            ..
        })) => (read_only, ensure_background, profile),
        other => panic!("{words:?}: {other:?}"),
    };
    assert_eq!(mcp(&["mcp"]), (false, false, None));
    assert_eq!(mcp(&["mcp", "--read-only"]), (true, false, None));
    assert_eq!(
        mcp(&["--profile", "Work", "mcp", "--read-only"]),
        (true, false, Some("Work".to_owned()))
    );
    assert_eq!(
        mcp(&["mcp", "--profile=Work", "--ensure-background"]),
        (false, true, Some("Work".to_owned()))
    );
    assert_eq!(mcp(&["--ensure-background", "mcp"]), (false, true, None));
    for words in [
        &["mcp", "extra"][..],
        &["mcp", "--json"][..],
        &["mcp", "--format", "jsonl"][..],
        &["mcp", "--dry-run"][..],
        &["status", "--read-only"][..],
        &["session", "--read-only"][..],
    ] {
        assert!(matches!(parsed(words), Some(Err(_))), "{words:?}");
    }
    assert!(help_text(Some("mcp")).starts_with("Usage: picacho mcp"));
    assert!(help_text(Some("mcp")).contains("--read-only"));
    assert!(help_text(Some("mcp")).contains("--require-confirmation"));
    assert!(matches!(
        parsed(&["mcp", "--require-confirmation", "--read-only"]),
        Some(Ok(Invocation {
            command: Command::Mcp {
                read_only: true,
                require_confirmation: true,
            },
            ..
        }))
    ));
    assert!(matches!(
        parsed(&["status", "--require-confirmation"]),
        Some(Err(_))
    ));
    assert!(help_text(None).contains("mcp "));
}

/// What the server writes, kept for the test.
#[cfg(unix)]
#[derive(Clone, Default)]
struct Written(Arc<Mutex<Vec<u8>>>);

#[cfg(unix)]
impl std::io::Write for Written {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// A fresh folder for a test's socket, its name short (macOS's socket
/// paths hold 104 bytes at most).
fn test_dir(name: &str) -> PathBuf {
    let id = uuid::Uuid::new_v4().simple().to_string();
    let dir = crate::sys::temp_dir().join(format!("picacho-{name}-{}", &id[..12]));
    crate::sys::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Tool calls reach the Picacho running on the profile as an MCP
/// server's requests, and a check's accounts come as progress first.
#[cfg(unix)]
#[test]
fn tools_are_asked_of_the_running_picacho() {
    let dir = test_dir("mcp");
    let listener = instance::claim_resident(&dir).expect("a fresh folder is claimed");
    let clients: Arc<Mutex<Vec<Client>>> = Arc::default();
    let seen = clients.clone();
    let handler: instance::Handler = Arc::new(move |asked: Asked, watch| {
        seen.lock().unwrap().push(asked.client);
        match asked.request {
            Asking::Lock {} => Reply::Locked { was_locked: true },
            Asking::Sync { .. } => {
                let each = automation::counting(watch.report(), 2);
                let accounts: Vec<AccountSync> = ["a1", "a2"]
                    .into_iter()
                    .map(|id| AccountSync {
                        id: id.into(),
                        email: format!("{id}@example.com"),
                        name: id.into(),
                        outcome: SyncOutcome::Checked { new: 0 },
                    })
                    .collect();
                for a in &accounts {
                    each(a.clone());
                }
                Reply::Synced { accounts }
            }
            _ => Reply::failed(Failure::Internal, "unexpected"),
        }
    });
    let socket = listener.serve(|| true, Some(handler));
    let input = [
        json!({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {"protocolVersion": "2025-06-18"}}),
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
        json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "lock"}}),
        json!({"jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": {
            "name": "sync", "arguments": {}, "_meta": {"progressToken": "s"},
        }}),
    ]
    .map(|m| m.to_string())
    .join("\n");
    let written = Written::default();
    serve(
        &dir,
        false,
        false,
        mcp::Confirm::Ask,
        std::io::Cursor::new(input.into_bytes()),
        Box::new(written.clone()),
    );
    let text = String::from_utf8(written.0.lock().unwrap().clone()).unwrap();
    let messages: Vec<Value> = text
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    let answer = |id: i64| {
        messages
            .iter()
            .position(|m| m["id"] == id && m.get("method").is_none())
            .unwrap_or_else(|| panic!("{id}: {messages:?}"))
    };
    let locked = &messages[answer(1)]["result"];
    assert_eq!(locked["isError"], false, "{locked}");
    assert_eq!(locked["structuredContent"], json!({"was_locked": true}));
    let synced = answer(2);
    let steps: Vec<f64> = messages[..synced]
        .iter()
        .filter(|m| m["method"] == "notifications/progress")
        .map(|m| m["params"]["progress"].as_f64().unwrap())
        .collect();
    // Started, perhaps still working, then each account.
    assert_eq!(steps.first(), Some(&0.0));
    assert_eq!(&steps[steps.len() - 2..], [1.0, 2.0]);
    assert!(steps.windows(2).all(|w| w[0] < w[1]), "{steps:?}");
    assert_eq!(
        messages[synced]["result"]["structuredContent"]["accounts"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(*clients.lock().unwrap(), [Client::Mcp, Client::Mcp]);
    instance::release(&socket);
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

/// Where Picacho can't be reached, a call says so as its result.
#[test]
fn an_unreachable_picacho_is_a_tool_error() {
    let answered = session::answered_here(Reply::failed(Failure::Unavailable, "gone"), &[]);
    let result = crate::manage::mcp::tools::result(
        &answered,
        crate::manage::mcp::Version::LATEST,
        failure_message,
    );
    assert_eq!(result["isError"], true);
    let text: Value = serde_json::from_str(result["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(text["error"]["code"], "unavailable");
    assert!(text["error"]["message"].as_str().unwrap().contains("gone"));
}

/// A call stopped (cancelled) is no longer waited for on the session,
/// though the Picacho answering goes on with it; and what that Picacho can
/// do is what the tools keep to.
#[cfg(unix)]
#[test]
fn a_stopped_call_is_no_longer_waited_for() {
    use crate::manage::mcp::Picacho as _;
    let dir = test_dir("mcp-stop");
    let listener = instance::claim_resident(&dir).expect("a fresh folder is claimed");
    let release = Arc::new((Mutex::new(false), std::sync::Condvar::new()));
    let held = release.clone();
    let handler: instance::Handler = Arc::new(move |asked: Asked, _| match asked.request {
        Asking::Status {} => {
            let (open, opened) = &*held;
            let mut open = open.lock().unwrap();
            while !*open {
                open = opened.wait(open).unwrap();
            }
            Reply::failed(Failure::Paused, "")
        }
        _ => Reply::Locked { was_locked: true },
    });
    let socket = listener.serve(|| true, Some(handler));
    let reaching = Reaching::new(&dir, false);
    let asked = Asked {
        client: Client::Mcp,
        ..Asked::new(Asking::Status {})
    };
    let since = web_time::Instant::now();
    let stop_at = since + Duration::from_millis(300);
    let answered = reaching.ask_until(asked, &mut |_| {}, &|| web_time::Instant::now() >= stop_at);
    assert!(
        since.elapsed() < Duration::from_secs(5),
        "{:?}",
        since.elapsed()
    );
    assert!(matches!(
        answered.reply,
        Reply::Failed {
            error: Failure::Unavailable,
            ..
        }
    ));
    // The session still answers what comes next.
    let next = Asked {
        client: Client::Mcp,
        ..Asked::new(Asking::Lock {})
    };
    assert_eq!(
        reaching.ask(next, &mut |_| {}).reply,
        Reply::Locked { was_locked: true }
    );
    // Linked: the session's capabilities, with nothing to tell yet.
    let capabilities = reaching.capabilities().expect("the session says");
    assert!(capabilities.iter().any(|c| c == "protocol.client"));
    assert!(!reaching.changed());
    let (open, opened) = &*release;
    *open.lock().unwrap() = true;
    opened.notify_all();
    reaching.close();
    instance::release(&socket);
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

/// Reaching a Picacho that can do otherwise than the tools were listed
/// for is told once.
#[test]
fn reaching_another_picacho_is_told_once() {
    let reaching = Reaching::new(&test_dir("mcp-peer"), false);
    let all: Vec<String> = automation::CAPABILITIES
        .iter()
        .map(|c| (*c).to_owned())
        .collect();
    // Never listed: nothing to tell.
    reaching.reached(&all);
    assert!(!crate::manage::mcp::Picacho::changed(&reaching));
    // Listed for every capability (none running): the same is no change.
    *reaching.reported() = Some(None);
    reaching.reached(&all);
    assert!(!crate::manage::mcp::Picacho::changed(&reaching));
    // An older one: told, once.
    let baseline: Vec<String> = automation::BASELINE
        .iter()
        .map(|c| (*c).to_owned())
        .collect();
    reaching.reached(&baseline);
    assert!(crate::manage::mcp::Picacho::changed(&reaching));
    assert!(!crate::manage::mcp::Picacho::changed(&reaching));
}
