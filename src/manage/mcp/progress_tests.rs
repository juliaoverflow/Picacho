//! Progress frames as MCP notifications: the count only grows, accounts
//! counted whole.
use super::*;
use crate::manage::automation::AccountSync;

fn params(outgoing: Option<Outgoing>) -> Value {
    match outgoing {
        Some(Outgoing::Notification { method, params }) => {
            assert_eq!(method, "notifications/progress");
            params
        }
        other => panic!("{other:?}"),
    }
}

fn account(done: u32, total: u32, new: usize) -> Progress {
    Progress::account(
        done,
        total,
        AccountSync {
            id: format!("a{done}"),
            email: format!("a{done}@example.com\u{1b}[2J"),
            name: String::new(),
            outcome: SyncOutcome::Checked { new },
        },
    )
}

fn working(elapsed_ms: u64) -> Progress {
    Progress {
        elapsed_ms,
        ..Progress::at(Stage::Working)
    }
}

#[test]
fn the_count_only_grows() {
    let mut tracker = Tracker::new(json!("call-1"), true);
    let started = params(tracker.step(&Progress::at(Stage::Started)));
    assert_eq!(started["progressToken"], "call-1");
    assert_eq!(started["progress"], 0.0);
    assert_eq!(started["message"], "Started");
    assert!(started.get("total").is_none());
    let mut last = 0.0;
    for beat in 1..=50 {
        let p = params(tracker.step(&working(beat * 2000)));
        let progress = p["progress"].as_f64().unwrap();
        assert!(progress > last && progress < 1.0, "{progress}");
        last = progress;
    }
    let first = params(tracker.step(&account(1, 2, 3)));
    assert_eq!(first["progress"], 1.0);
    assert_eq!(first["total"], 2);
    // Cleaned of what a terminal would act on.
    assert_eq!(
        first["message"],
        "Checked a1@example.com [2J (3 new messages)"
    );
    let beat = params(tracker.step(&working(120_000)));
    assert_eq!(beat["progress"], 1.5);
    assert_eq!(beat["total"], 2);
    assert_eq!(beat["message"], "Working (120 s)");
    let second = params(tracker.step(&account(2, 2, 0)));
    assert_eq!(second["progress"], 2.0);
    assert!(
        second["message"]
            .as_str()
            .unwrap()
            .ends_with("(nothing new)")
    );
    // Past the last account, the total isn't said: the count would pass it.
    let after = params(tracker.step(&working(130_000)));
    assert_eq!(after["progress"], 2.5);
    assert!(after.get("total").is_none());
    // A step that wouldn't move the count on isn't told.
    assert!(tracker.step(&account(1, 2, 0)).is_none());
    assert!(tracker.step(&Progress::at(Stage::Started)).is_some());
}

#[test]
fn messages_and_tokens_keep_to_the_version() {
    let mut tracker = Tracker::new(json!(7), false);
    let p = params(tracker.step(&Progress::at(Stage::Started)));
    assert_eq!(p["progressToken"], 7);
    assert!(p.get("message").is_none());
    assert_eq!(token(&json!("t")), Some(json!("t")));
    assert_eq!(token(&json!(12)), Some(json!(12)));
    for bad in [
        json!(1.5),
        json!(null),
        json!({}),
        json!("x".repeat(MAX_TOKEN + 1)),
    ] {
        assert_eq!(token(&bad), None, "{bad}");
    }
}
