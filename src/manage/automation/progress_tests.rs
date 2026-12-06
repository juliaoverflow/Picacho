use super::*;
use crate::manage::automation::SyncOutcome;
use std::sync::Mutex;

fn account(id: &str) -> AccountSync {
    AccountSync {
        id: id.into(),
        email: format!("{id}@example.com"),
        name: id.into(),
        outcome: SyncOutcome::Checked { new: 1 },
    }
}

/// Accounts are numbered as they come, never past the total.
#[test]
fn accounts_are_counted_as_steps() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let report: Report = {
        let seen = seen.clone();
        Arc::new(move |p| seen.lock().unwrap().push(p))
    };
    let each = counting(&report, 2);
    each(account("a"));
    each(account("b"));
    each(account("c"));
    let seen = seen.lock().unwrap();
    let steps: Vec<_> = seen.iter().map(|p| (p.stage, p.done, p.total)).collect();
    assert_eq!(
        steps,
        [
            (Stage::Account, Some(1), Some(2)),
            (Stage::Account, Some(2), Some(2)),
            (Stage::Account, Some(2), Some(2)),
        ]
    );
    assert_eq!(seen[0].account.as_ref().map(|a| a.id.as_str()), Some("a"));
}

/// A step is written without what it doesn't tell, and a stage a newer
/// Picacho tells is read rather than refused.
#[test]
fn steps_are_written_briefly_and_read_leniently() {
    let json = serde_json::to_string(&Progress::at(Stage::Started)).unwrap();
    assert_eq!(json, r#"{"stage":"started","elapsed_ms":0}"#);
    let read: Progress = serde_json::from_str(r#"{"stage":"indexing","elapsed_ms":5}"#).unwrap();
    assert_eq!(read.stage, Stage::Other);
    assert_eq!(read.elapsed_ms, 5);
    let step = Progress::account(1, 3, account("a"));
    let back: Progress = serde_json::from_str(&serde_json::to_string(&step).unwrap()).unwrap();
    assert_eq!(back, step);
    unreported()(step);
}

/// A cancel is seen by every copy of it, and a watch says so.
#[test]
fn cancelling_is_shared() {
    let cancel = Cancel::new();
    let watch = Watch::new(unreported(), cancel.clone());
    assert!(!watch.cancelled() && !cancel.is_cancelled());
    cancel.clone().cancel();
    assert!(watch.cancelled() && watch.cancel().is_cancelled());
    assert!(!Watch::unwatched().cancelled());
}
