use super::super::{PartStat, parse_tasks, update_task};

/// RFC 10051 §7.2's delivery, which failed three times over.
const FAILED: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VTODO\r\n\
UID:delivery-1\r\nDTSTAMP:20220212T100000Z\r\nSUMMARY:Deliver the parcel\r\n\
DUE:20220212T170000Z\r\nSTATUS:FAILED\r\nESTIMATED-DURATION:PT1H30M\r\n\
TASK-MODE:AUTOMATIC-FAILURE\r\nCONCEPT:https://example.com/task/delivery\r\n\
BEGIN:VSTATUS\r\nSTATUS:FAILED\r\nSUBSTATE:ERROR\r\nDTSTAMP:20220212T104900Z\r\n\
COMMENT:Out of time\r\nEND:VSTATUS\r\n\
BEGIN:VSTATUS\r\nSTATUS:FAILED\r\nCOMMENT:Arrived after office hours\r\n\
REASON:https://example.com/reason/closed\r\nDTSTAMP:20220212T180451Z\r\nEND:VSTATUS\r\n\
BEGIN:VSTATUS\r\nSTATUS:FAILED\r\nCOMMENT:Traffic Accident on E44\r\n\
REASON:https://example.com/reason/traffic\r\nDTSTAMP:20220212T110451Z\r\nEND:VSTATUS\r\n\
END:VTODO\r\nEND:VCALENDAR\r\n";

#[test]
fn failed_tasks_keep_their_status_estimate_and_notes() {
    let task = parse_tasks(FAILED).pop().unwrap();
    assert_eq!(task.status, "FAILED");
    assert!(!task.completed && !task.cancelled);
    assert_eq!(task.estimated_duration(), Some(5400));
    let notes = task.status_notes();
    assert_eq!(notes.len(), 3);
    // By DTSTAMP, not as written: the newest says the most.
    assert_eq!(notes[2].reason, "https://example.com/reason/closed");
    assert_eq!(notes[0].substate, "ERROR");
    assert_eq!(
        task.status_note().unwrap().text(),
        "Arrived after office hours"
    );
    // Written back unchanged: still failed, its notes kept, none added.
    let same = update_task(&task);
    assert!(same.contains("STATUS:FAILED\r\n"), "{same}");
    assert!(same.contains("ESTIMATED-DURATION:PT1H30M"));
    assert!(same.contains("TASK-MODE:AUTOMATIC-FAILURE"));
    assert_eq!(same.matches("BEGIN:VSTATUS").count(), 3);
    // Done after all: a VSTATUS says so too (§7.3).
    let mut done = task.clone();
    done.completed = true;
    let written = update_task(&done);
    assert!(written.contains("STATUS:COMPLETED\r\n"));
    assert_eq!(written.matches("BEGIN:VSTATUS").count(), 4);
    assert!(written.contains("BEGIN:VSTATUS\r\nSTATUS:COMPLETED\r\nDTSTAMP:"));
}

#[test]
fn pending_tasks_stay_pending() {
    let text = "BEGIN:VCALENDAR\r\nBEGIN:VTODO\r\nUID:p\r\nSUMMARY:Paint\r\nSTATUS:PENDING\r\nEND:VTODO\r\nEND:VCALENDAR\r\n";
    let task = parse_tasks(text).pop().unwrap();
    assert_eq!(task.status, "PENDING");
    assert!(task.status_note().is_none() && task.estimated_duration().is_none());
    let mut renamed = task.clone();
    renamed.summary = "Paint the fence".into();
    let written = update_task(&renamed);
    assert!(written.contains("STATUS:PENDING\r\n"), "{written}");
    // Without VSTATUS components, none is added.
    assert!(!written.contains("VSTATUS"));
}

#[test]
fn a_start_and_duration_make_a_due_time() {
    let text = "BEGIN:VCALENDAR\r\nBEGIN:VTODO\r\nUID:d\r\nSUMMARY:Report\r\n\
DTSTART:20261201T090000Z\r\nDURATION:PT8H\r\nEND:VTODO\r\nEND:VCALENDAR\r\n";
    let task = parse_tasks(text).pop().unwrap();
    let due = chrono::DateTime::parse_from_rfc3339("2026-12-01T17:00:00Z")
        .unwrap()
        .timestamp();
    assert_eq!(task.start, due);
    // Written with DUE, never beside DURATION (RFC 5545 §3.6.2).
    let written = update_task(&task);
    assert!(written.contains("DUE:20261201T170000Z"), "{written}");
    assert!(!written.contains("DURATION:"), "{written}");
    // RFC 10051 §11.1: a DURATION alone, no due time.
    let alone = "BEGIN:VCALENDAR\r\nBEGIN:VTODO\r\nUID:a\r\nSUMMARY:Read\r\nDURATION:PT2H\r\nEND:VTODO\r\nEND:VCALENDAR\r\n";
    let task = parse_tasks(alone).pop().unwrap();
    assert_eq!(task.start, 0);
    assert!(update_task(&task).contains("DURATION:PT2H"));
}

#[test]
fn attendees_can_fail_a_task() {
    assert_eq!(PartStat::parse("failed"), PartStat::Failed);
    assert_eq!(PartStat::Failed.as_str(), "FAILED");
}

/// JMAP Tasks (RFC 8984): `failed` progress and `estimatedDuration` read
/// as RFC 10051's, and a failed task stays failed when edited.
#[test]
fn jscalendar_tasks_fail_and_estimate_too() {
    use crate::sync::jscal::{from_jstask, to_jstask};
    let v = serde_json::json!({ "@type": "Task", "uid": "t@x", "title": "Ship",
        "progress": "failed", "estimatedDuration": "PT45M" });
    let mut task = from_jstask(&v).unwrap();
    assert_eq!(task.status, "FAILED");
    assert_eq!(task.estimated_duration(), Some(45 * 60));
    task.summary = "Ship it".into();
    assert!(!to_jstask(&task, Some(&v)).contains_key("progress"));
    task.status = "IN-PROCESS".into();
    assert_eq!(to_jstask(&task, Some(&v))["progress"], "in-process");
}

#[test]
fn estimates_are_set_and_taken_off() {
    let mut task = parse_tasks(FAILED).pop().unwrap();
    task.set_estimated_duration(Some(2 * 3600));
    assert_eq!(task.estimated_duration(), Some(7200));
    let written = update_task(&task);
    assert_eq!(
        written.matches("ESTIMATED-DURATION").count(),
        1,
        "{written}"
    );
    assert!(written.contains("ESTIMATED-DURATION:PT2H\r\n"));
    // VSTATUS components' own lines are left alone.
    assert_eq!(written.matches("BEGIN:VSTATUS").count(), 3);
    task.set_estimated_duration(None);
    assert!(task.estimated_duration().is_none());
    assert!(!update_task(&task).contains("ESTIMATED-DURATION"));
    // A new task, written from its fields.
    let mut new = crate::sync::ical::Event {
        uid: "n".into(),
        summary: "New".into(),
        task: true,
        ..Default::default()
    };
    new.set_estimated_duration(Some(1800));
    assert!(crate::sync::ical::write_event(&new).contains("ESTIMATED-DURATION:PT30M"));
    // JMAP: sent only where it changed.
    use crate::sync::jscal::to_jstask;
    let v = serde_json::json!({ "@type": "Task", "uid": "n", "title": "New", "estimatedDuration": "PT30M" });
    assert!(!to_jstask(&new, Some(&v)).contains_key("estimatedDuration"));
    new.set_estimated_duration(Some(3600));
    assert_eq!(to_jstask(&new, Some(&v))["estimatedDuration"], "PT1H");
    new.set_estimated_duration(None);
    assert!(to_jstask(&new, Some(&v))["estimatedDuration"].is_null());
}

/// RFC 10051 §10.4: what the organizer's side does by itself.
#[test]
fn task_modes_complete_and_fail_tasks() {
    use super::{apply_task_mode, task_mode_outcome};
    let task = |mode: &str, due: &str, ana: &str, bo: &str| {
        let text = format!(
            "BEGIN:VCALENDAR\r\nBEGIN:VTODO\r\nUID:m\r\nSUMMARY:Move\r\n{due}{mode}\
ORGANIZER:mailto:me@example.org\r\nATTENDEE;PARTSTAT={ana}:mailto:ana@example.org\r\n\
ATTENDEE;PARTSTAT={bo}:mailto:bo@example.org\r\nEND:VTODO\r\nEND:VCALENDAR\r\n"
        );
        parse_tasks(&text).pop().unwrap()
    };
    let now = 1_900_000_000;
    let completion = "TASK-MODE:AUTOMATIC-COMPLETION\r\n";
    let failure = "TASK-MODE:AUTOMATIC-FAILURE\r\n";
    // Done once everyone's done; one alone isn't enough.
    assert_eq!(
        task_mode_outcome(&task(completion, "", "COMPLETED", "IN-PROCESS"), now),
        None
    );
    let mut all = task(completion, "", "COMPLETED", "COMPLETED");
    assert!(apply_task_mode(&mut all, now));
    assert!(all.completed && all.completed_at == now);
    // AUTOMATIC-COMPLETION doesn't fail it; AUTOMATIC-FAILURE does.
    assert_eq!(
        task_mode_outcome(&task(completion, "", "FAILED", "ACCEPTED"), now),
        None
    );
    let mut failed = task(failure, "", "FAILED", "ACCEPTED");
    assert!(apply_task_mode(&mut failed, now));
    assert_eq!(failed.status, "FAILED");
    assert!(!apply_task_mode(&mut failed, now), "failed once");
    // Past due, undone.
    let overdue = task(
        "TASK-MODE:AUTOMATIC\r\n",
        "DUE:20200101T000000Z\r\n",
        "ACCEPTED",
        "ACCEPTED",
    );
    assert_eq!(task_mode_outcome(&overdue, now), Some("FAILED"));
    // CLIENT, the default, leaves it to people.
    assert_eq!(
        task_mode_outcome(
            &task("", "DUE:20200101T000000Z\r\n", "FAILED", "COMPLETED"),
            now
        ),
        None
    );
    // Its status set by adding a VSTATUS (§10.4).
    assert!(update_task(&failed).contains("BEGIN:VSTATUS\r\nSTATUS:FAILED\r\n"));
}
