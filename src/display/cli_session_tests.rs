//! `picacho session`: request lines read, bounded, and answered over one
//! connection with their progress, tagged with the program's ids.
use super::*;
use crate::manage::automation::Request as Asking;
#[cfg(unix)]
use crate::manage::automation::{AccountSync, Stage, SyncOutcome};
use serde_json::json;

/// A fresh folder for a test's socket, its name short (macOS's socket
/// paths hold 104 bytes at most).
#[cfg(unix)]
fn test_dir(name: &str) -> PathBuf {
    let id = uuid::Uuid::new_v4().simple().to_string();
    let dir = crate::sys::temp_dir().join(format!("picacho-{name}-{}", &id[..12]));
    crate::sys::fs::create_dir_all(&dir).unwrap();
    dir
}

/// What the session writes, kept for the test.
#[cfg(unix)]
#[derive(Clone, Default)]
struct Written(Arc<Mutex<Vec<u8>>>);

#[cfg(unix)]
impl Write for Written {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[cfg(unix)]
impl Written {
    fn frames(&self) -> Vec<Frame> {
        let bytes = self.0.lock().unwrap().clone();
        String::from_utf8(bytes)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap_or_else(|e| panic!("{line}: {e}")))
            .collect()
    }
}

/// Why request line `bytes` isn't asked.
fn refusal(bytes: &[u8]) -> Unasked {
    *read_request(bytes).unwrap_err()
}

fn line(id: u64, request: serde_json::Value) -> String {
    json!({"id": id, "asked": {"v": automation::PROTOCOL, "request": request}}).to_string()
}

#[test]
fn request_lines_are_read_strictly() {
    let read = read_request(line(7, json!({"command": "sync"})).as_bytes()).unwrap();
    assert_eq!(read.id, 7);
    assert_eq!(read.asked.request, Asking::Sync { account: None });
    assert_eq!(read.wait, SYNC_WAIT);
    let read = read_request(
        json!({"id": 1, "timeout": 5, "asked": {"v": 1, "request": {"command": "lock"}}})
            .to_string()
            .as_bytes(),
    )
    .unwrap();
    assert_eq!(read.wait, Duration::from_secs(5));
    // A request Picacho wouldn't take: answered under its id at once.
    assert!(matches!(
        refusal(line(2, json!({"command": "nope"})).as_bytes()),
        Unasked::Answer(
            2,
            Reply::Failed {
                error: Failure::BadRequest,
                ..
            }
        )
    ));
    for timeout in [0, MAX_TIMEOUT + 1] {
        let text =
            json!({"id": 3, "timeout": timeout, "asked": {"v": 1, "request": {"command": "lock"}}});
        assert_eq!(
            refusal(text.to_string().as_bytes()),
            Unasked::Answer(3, Reply::failed(Failure::BadRequest, "timeout"))
        );
    }
    // Fields it doesn't know: under the id it gave.
    assert!(matches!(
        refusal(br#"{"id": 4, "asked": {}, "extra": true}"#),
        Unasked::Answer(4, _)
    ));
    // No id to answer under.
    assert!(matches!(refusal(b"not json"), Unasked::Refused(_)));
    assert!(matches!(
        refusal(br#"{"id": -1, "asked": {}}"#),
        Unasked::Refused(_)
    ));
}

#[test]
fn lines_are_bounded() {
    let text = format!("{}\nshort\n{}", "x".repeat(50), "last");
    let mut input = std::io::Cursor::new(text.into_bytes());
    assert!(matches!(
        next_line(&mut input, 10),
        Ok(Some(Input::TooLong))
    ));
    assert!(matches!(next_line(&mut input, 10), Ok(Some(Input::Line(l))) if l == b"short"));
    assert!(matches!(next_line(&mut input, 10), Ok(Some(Input::Line(l))) if l == b"last"));
    assert!(matches!(next_line(&mut input, 10), Ok(None)));
}

/// Requests are asked over one session with the Picacho running, answered
/// under the program's ids with a check's progress first; lines that
/// aren't requests are refused without ending it.
#[cfg(unix)]
#[test]
fn requests_are_answered_with_their_progress() {
    let dir = test_dir("session");
    let listener = instance::claim_resident(&dir).expect("a fresh folder is claimed");
    let handler: instance::Handler = Arc::new(|asked: Asked, watch| match asked.request {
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
    });
    let socket = listener.serve(|| true, Some(handler));
    let input = [
        line(1, json!({"command": "lock"})),
        "garbage".to_owned(),
        String::new(),
        line(2, json!({"command": "sync"})),
    ]
    .join("\n");
    let written = Written::default();
    let status = serve(
        &dir,
        false,
        std::io::Cursor::new(input.into_bytes()),
        Out::new(Box::new(written.clone())),
    );
    assert_eq!(status, OK);
    let frames = written.frames();
    match &frames[0] {
        Frame::Ready {
            v, capabilities, ..
        } => {
            assert_eq!(*v, automation::PROTOCOL);
            assert!(capabilities.iter().any(|c| c == "protocol.session"));
        }
        other => panic!("{other:?}"),
    }
    let answer = |id: u64| {
        frames
            .iter()
            .position(|f| matches!(f, Frame::Answer { id: answered, .. } if *answered == id))
    };
    let locked = answer(1).expect("lock answered");
    assert!(matches!(
        &frames[locked],
        Frame::Answer { answered, .. } if answered.reply == Reply::Locked { was_locked: true }
    ));
    assert!(frames.iter().any(|f| matches!(f, Frame::Refused { .. })));
    let synced = answer(2).expect("sync answered");
    let steps: Vec<(Stage, Option<u32>)> = frames[..synced]
        .iter()
        .filter_map(|f| match f {
            Frame::Progress { id: 2, progress } => Some((progress.stage, progress.done)),
            _ => None,
        })
        .collect();
    assert_eq!(
        steps,
        [
            (Stage::Started, None),
            (Stage::Account, Some(1)),
            (Stage::Account, Some(2)),
        ]
    );
    assert!(matches!(
        &frames[synced],
        Frame::Answer { answered, .. } if matches!(&answered.reply, Reply::Synced { accounts } if accounts.len() == 2)
    ));
    socket.stop();
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

fn parsed(words: &[&str]) -> Option<Result<Invocation, UsageError>> {
    parse(&words.iter().map(OsString::from).collect::<Vec<_>>())
}

/// `session` and `--ensure-background` as typed: the option before the
/// command or among its own, only where Picacho is asked.
#[test]
fn session_and_ensure_background_are_typed() {
    let ensured = |words: &[&str]| match parsed(words) {
        Some(Ok(invocation)) => invocation.ensure_background,
        other => panic!("{words:?}: {other:?}"),
    };
    assert!(ensured(&["--ensure-background", "unread"]));
    assert!(ensured(&["unread", "--ensure-background"]));
    assert!(ensured(&[
        "--profile",
        "Work",
        "--ensure-background",
        "sync"
    ]));
    assert!(!ensured(&["unread"]));
    assert!(matches!(
        parsed(&["session", "--ensure-background"]),
        Some(Ok(Invocation {
            ensure_background: true,
            command: Command::Session,
            ..
        }))
    ));
    assert!(matches!(
        parsed(&["session", "--format", "jsonl"]),
        Some(Ok(Invocation {
            command: Command::Session,
            ..
        }))
    ));
    for words in [
        &["--ensure-background", "version"][..],
        &["capabilities", "--ensure-background"][..],
        &["session", "--format", "json"][..],
        &["session", "extra"][..],
        &["session", "--dry-run"][..],
    ] {
        assert!(matches!(parsed(words), Some(Err(_))), "{words:?}");
    }
    assert!(help_text(Some("session")).starts_with("Usage: picacho session"));
    assert!(help_text(None).contains("--ensure-background"));
}

#[test]
fn cancelling_lines_are_told_apart() {
    assert_eq!(cancel_of(br#"{"cancel": 3}"#), Some(3));
    assert_eq!(cancel_of(b"\xEF\xBB\xBF{\"cancel\": 4}"), Some(4));
    assert_eq!(cancel_of(br#"{"cancel": 3, "id": 1}"#), None);
    assert_eq!(cancel_of(br#"{"cancel": -3}"#), None);
    assert_eq!(
        cancel_of(line(1, json!({"command": "lock"})).as_bytes()),
        None
    );
}

/// A request is cancelled by a `{"cancel": ID}` line, and answered so;
/// cancelling one not asked changes nothing.
#[cfg(unix)]
#[test]
fn requests_can_be_cancelled_from_standard_input() {
    let dir = test_dir("sesscancel");
    let listener = instance::claim_resident(&dir).expect("a fresh folder is claimed");
    let handler: instance::Handler = Arc::new(|asked: Asked, watch| match asked.request {
        Asking::Lock {} => Reply::Locked { was_locked: true },
        Asking::Sync { .. } => {
            let start = web_time::Instant::now();
            while start.elapsed() < Duration::from_secs(10) {
                if watch.cancelled() {
                    return Reply::failed(Failure::Cancelled, "");
                }
                crate::sys::thread::sleep(Duration::from_millis(10));
            }
            Reply::Synced { accounts: vec![] }
        }
        _ => Reply::failed(Failure::Internal, "unexpected"),
    });
    let socket = listener.serve(|| true, Some(handler));
    let input = [
        line(1, json!({"command": "sync"})),
        json!({"cancel": 42}).to_string(),
        json!({"cancel": 1}).to_string(),
        line(2, json!({"command": "lock"})),
    ]
    .join("\n");
    let written = Written::default();
    let start = web_time::Instant::now();
    let status = serve(
        &dir,
        false,
        std::io::Cursor::new(input.into_bytes()),
        Out::new(Box::new(written.clone())),
    );
    assert_eq!(status, OK);
    assert!(start.elapsed() < Duration::from_secs(8), "not left to run");
    let answers: HashMap<u64, Reply> = written
        .frames()
        .into_iter()
        .filter_map(|f| match f {
            Frame::Answer { id, answered } => Some((id, answered.reply)),
            _ => None,
        })
        .collect();
    assert_eq!(answers.len(), 2, "{answers:?}");
    assert!(matches!(
        &answers[&1],
        Reply::Failed {
            error: Failure::Cancelled,
            ..
        }
    ));
    assert_eq!(answers[&2], Reply::Locked { was_locked: true });
    socket.stop();
    let _ = crate::sys::fs::remove_dir_all(&dir);
}
