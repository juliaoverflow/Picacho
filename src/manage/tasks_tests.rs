// The Tasks workspace's backend: a Google Tasks account added as a source
// of tasks alone (against a loopback Google Tasks, as Google documents
// it), tasks made from email, subtasks, lists, the Completed history, and
// where tasks stand for Today, Upcoming and Overdue.
use super::*;
use crate::sync::rest::test_server::{self, json as answer};
use serde_json::{Value, json};
use std::sync::Mutex as M;

fn backend() -> Result<(Backend, std::path::PathBuf)> {
    let path = crate::sys::temp_dir().join(format!("picacho-tasks-{}", uuid::Uuid::new_v4()));
    let mut b = Backend::new(Arc::new(Store::open(&path)?));
    b.test_secret = Some(Secret {
        password: "secret".into(),
        access_token: "token".into(),
        expires_at: chrono::Utc::now().timestamp() + 3600,
        ..Default::default()
    });
    Ok((b, path))
}

/// Google Tasks keeping tasks (each with its `list`) as they're made,
/// changed and deleted.
fn google_tasks(tasks: Arc<M<Vec<Value>>>) -> test_server::Server {
    test_server::start(move |r| {
        let path = r.path.split('?').next().unwrap_or_default().to_owned();
        let query = r
            .path
            .split_once('?')
            .map(|(_, q)| q.to_owned())
            .unwrap_or_default();
        let mut kept = tasks.lock().unwrap();
        let parts: Vec<&str> = path.trim_start_matches("/tasks/v1/").split('/').collect();
        match (r.method.as_str(), parts.as_slice()) {
            ("POST", ["users", "@me", "lists"]) => {
                let mut l = r.json();
                l["id"] = "L3".into();
                answer(200, l)
            }
            ("PATCH", ["users", "@me", "lists", _]) => answer(200, r.json()),
            ("DELETE", ["users", "@me", "lists", list]) => {
                kept.retain(|t| t["list"] != *list);
                (204, "application/json".into(), Vec::new())
            }
            ("GET", ["users", "@me", "lists"]) => answer(
                200,
                json!({"items": [{"id": "L1", "title": "My Tasks"}, {"id": "L2", "title": "Errands"}]}),
            ),
            ("GET", ["lists", list, "tasks"]) => {
                let open: Vec<Value> = kept
                    .iter()
                    .filter(|t| {
                        t["list"] == *list
                            && (t["status"] != "completed"
                                || !query.contains("showCompleted=false"))
                    })
                    .cloned()
                    .collect();
                answer(200, json!({ "items": open }))
            }
            ("POST", ["lists", list, "tasks"]) => {
                let mut t = r.json();
                t["id"] = format!("g{}", kept.len() + 1).into();
                t["etag"] = "\"1\"".into();
                t["list"] = (*list).into();
                if let Some(parent) = query.strip_prefix("parent=") {
                    t["parent"] = parent.into();
                }
                kept.push(t.clone());
                answer(200, t)
            }
            ("PATCH", ["lists", list, "tasks", id]) => {
                let Some(t) = kept
                    .iter_mut()
                    .find(|t| t["id"] == *id && t["list"] == *list)
                else {
                    return answer(404, json!({"error": {"message": "gone"}}));
                };
                for (k, v) in r.json().as_object().cloned().unwrap_or_default() {
                    t[k] = v;
                }
                t["etag"] = "\"2\"".into();
                answer(200, t.clone())
            }
            ("DELETE", ["lists", list, "tasks", id]) => {
                kept.retain(|t| !(t["id"] == *id && t["list"] == *list));
                (204, "application/json".into(), Vec::new())
            }
            _ => answer(404, json!({"error": {"message": "no such thing"}})),
        }
    })
}

#[test]
fn google_tasks_are_a_source_of_tasks_alone() -> Result<()> {
    let (b, path) = backend()?;
    let tasks = Arc::new(M::new(vec![
        json!({"id": "g0", "list": "L1", "title": "Taxes", "status": "needsAction", "etag": "\"1\""}),
    ]));
    let google = google_tasks(tasks.clone());
    let mut a = Account::new(Provider::Gmail);
    a.email = "ana@example.org".into();
    a.oauth = true;
    a.incoming_host = "127.0.0.1".into();
    a.incoming_port = google.port;
    b.store.save_account(&a)?;
    // Tasks access given already: nothing is asked in the browser.
    b.store.set_preference(
        &format!("google_granted:{}", a.id),
        &json!([crate::sync::oauth::GOOGLE_TASKS]).to_string(),
    )?;
    assert_eq!(b.task_service_accounts().len(), 1);
    assert_eq!(
        b.connect_task_service(&a, Arc::new(AtomicBool::new(false)))?,
        1
    );
    let (source, server, _) = b.calendar_sources().remove(0);
    assert!(server.tasks_only && server.google_account == a.id);
    assert!(server.label.contains("Google Tasks"));
    assert!(b.task_service_accounts().is_empty(), "added once");
    // New events don't go to it.
    assert_eq!(b.default_calendar_source(), "");
    assert!(b.default_calendar().is_none());
    let lists: Vec<String> = b.task_list_choices().into_iter().map(|l| l.href).collect();
    assert_eq!(lists, ["gtasks:L1", "gtasks:L2"]);
    assert_eq!(b.calendar_tasks()[0].event.uid, "g0");

    // A task made from an email: named after it, with a link back to it.
    let m = Mail {
        id: "m1".into(),
        subject: "Invoice 42".into(),
        from: "Bo <bo@example.se>".into(),
        message_id: "<inv/42@example.se>".into(),
        date: 1_795_000_000,
        ..Default::default()
    };
    let draft = TaskDraft::from_mail(&m, Some("Pay by Friday"));
    assert_eq!(draft.summary, "Invoice 42");
    assert_eq!(draft.url, "mid:inv%2F42@example.se");
    assert!(
        draft.notes.starts_with("Pay by Friday") && draft.notes.contains("Bo <bo@example.se>"),
        "{}",
        draft.notes
    );
    let invoice = b.add_task_draft(&draft)?;
    assert_eq!(
        (invoice.calendar.as_str(), invoice.href.as_str()),
        ("gtasks:L1", "gtasks:g2")
    );
    assert_eq!(invoice.event.uid, "g2", "its id at Google");
    assert_eq!(invoice.event.url, draft.url);
    let at_google = tasks
        .lock()
        .unwrap()
        .iter()
        .find(|t| t["id"] == "g2")
        .cloned()
        .unwrap();
    assert!(
        at_google["notes"]
            .as_str()
            .unwrap()
            .ends_with("\n\nmid:inv%2F42@example.se")
    );

    // A subtask: under it, in its list.
    let sub = b.add_task_draft(&TaskDraft {
        summary: "Find the account".into(),
        parent: invoice.event.uid.clone(),
        ..Default::default()
    })?;
    assert_eq!(
        (sub.calendar.as_str(), sub.event.parent.as_str()),
        ("gtasks:L1", "g2")
    );
    assert_eq!(
        tasks
            .lock()
            .unwrap()
            .iter()
            .find(|t| t["id"] == sub.event.uid.as_str())
            .unwrap()["parent"],
        "g2"
    );
    // In the list chosen; and once it's the default, there unasked.
    let milk = b.add_task_draft(&TaskDraft {
        summary: "Milk".into(),
        list: "gtasks:L2".into(),
        ..Default::default()
    })?;
    assert_eq!(milk.calendar, "gtasks:L2");
    b.set_default_task_list("gtasks:L2")?;
    assert_eq!(b.default_task_list().as_deref(), Some("gtasks:L2"));
    let bread = b.add_task_draft(&TaskDraft {
        summary: "Bread".into(),
        ..Default::default()
    })?;
    assert_eq!(bread.calendar, "gtasks:L2");
    assert_eq!(b.calendar_tasks().len(), 5);

    // Done: off the list, into the history; to do again: back.
    b.complete_task(&invoice.event.uid, true)?;
    assert!(
        !b.calendar_tasks()
            .iter()
            .any(|t| t.event.uid == invoice.event.uid)
    );
    let done = b.completed_tasks();
    assert_eq!(done.len(), 1);
    assert!(done[0].event.completed && done[0].event.completed_at > 0);
    assert_eq!(
        tasks
            .lock()
            .unwrap()
            .iter()
            .find(|t| t["id"] == "g2")
            .unwrap()["status"],
        "completed"
    );
    // Read again, Google lists only what's to do.
    assert_eq!(b.sync_tasks()?, 4);
    let again = b.reopen_task(&invoice.event.uid)?;
    assert!(!again.event.completed);
    assert!(b.completed_tasks().is_empty());
    assert!(
        b.calendar_tasks()
            .iter()
            .any(|t| t.event.uid == invoice.event.uid)
    );
    assert_eq!(
        tasks
            .lock()
            .unwrap()
            .iter()
            .find(|t| t["id"] == "g2")
            .unwrap()["status"],
        "needsAction"
    );

    // Edited: priority and tags (Google keeps neither, Picacho does until
    // read again); moved to another list: made there, gone from the first.
    let edited = b.edit_task_draft(
        &milk.event.uid,
        &TaskDraft {
            summary: "Oat milk".into(),
            list: "gtasks:L2".into(),
            ..Default::default()
        },
    )?;
    assert_eq!(edited.event.summary, "Oat milk");
    let moved = b.edit_task_draft(
        &bread.event.uid,
        &TaskDraft {
            summary: "Bread".into(),
            list: "gtasks:L1".into(),
            ..Default::default()
        },
    )?;
    assert_eq!(moved.calendar, "gtasks:L1");
    assert_ne!(moved.event.uid, bread.event.uid);
    assert!(
        !tasks
            .lock()
            .unwrap()
            .iter()
            .any(|t| t["id"] == bread.event.uid.as_str())
    );
    assert_eq!(b.calendar_tasks().len(), 5);

    // Done again, then the history cleared; removed, the source's tasks go.
    b.complete_task(&moved.event.uid, true)?;
    assert_eq!(b.completed_tasks().len(), 1);
    b.clear_completed_tasks()?;
    assert!(b.completed_tasks().is_empty());
    b.remove_calendar_source(&source)?;
    assert!(b.calendar_tasks().is_empty() && b.task_list_choices().is_empty());
    assert!(b.default_task_list().is_none(), "its list is gone");
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

fn task(uid: &str, start: i64, all_day: bool, priority: u8, parent: &str) -> Stored {
    Stored {
        event: Event {
            uid: uid.into(),
            summary: uid.into(),
            start,
            end: start,
            all_day,
            priority,
            parent: parent.into(),
            task: true,
            ..Default::default()
        },
        ..Default::default()
    }
}

#[test]
fn tasks_stand_by_their_due_day_and_order_with_their_subtasks() {
    let today = chrono::NaiveDate::from_ymd_opt(2026, 11, 24).unwrap();
    let day = |d: u32| {
        chrono::NaiveDate::from_ymd_opt(2026, 11, d)
            .unwrap()
            .and_hms_opt(0, 0, 0)
            .unwrap()
            .and_utc()
            .timestamp()
    };
    // All-day ones by their date, wherever the reader is.
    assert_eq!(
        Due::of(&task("a", day(23), true, 0, "").event, today),
        Due::Overdue
    );
    assert_eq!(
        Due::of(&task("b", day(24), true, 0, "").event, today),
        Due::Today
    );
    assert_eq!(
        Due::of(&task("c", day(25), true, 0, "").event, today),
        Due::Upcoming
    );
    assert_eq!(
        Due::of(&task("d", 0, false, 0, "").event, today),
        Due::Someday
    );
    // Timed ones by their local date.
    use chrono::TimeZone;
    let noon = chrono::Local
        .from_local_datetime(&today.and_hms_opt(12, 0, 0).unwrap())
        .earliest()
        .unwrap()
        .timestamp();
    assert_eq!(
        Due::of(&task("e", noon, false, 0, "").event, today),
        Due::Today
    );

    // Soonest first, then the most important, subtasks under their task.
    let order = ordered(vec![
        task("later", day(26), true, 0, ""),
        task("sub-b", day(30), true, 0, "first"),
        task("first", day(25), true, 5, ""),
        task("urgent", day(25), true, 1, ""),
        task("someday", 0, false, 0, ""),
        task("sub-a", day(28), true, 0, "first"),
        task("orphan", day(27), true, 0, "gone"),
    ]);
    let got: Vec<(&str, usize)> = order
        .iter()
        .map(|(t, d)| (t.event.uid.as_str(), *d))
        .collect();
    assert_eq!(
        got,
        [
            ("urgent", 0),
            ("first", 0),
            ("sub-a", 1),
            ("sub-b", 1),
            ("later", 0),
            ("orphan", 0),
            ("someday", 0)
        ]
    );
}

#[test]
fn tasks_from_email_and_tags_as_typed() {
    assert_eq!(
        TaskDraft::tags_from_each([" #home", "Work", "home ", "", "#"].map(String::from)),
        ["home", "Work"]
    );
    assert_eq!(mail_link("<a b/c@x>"), "mid:a%20b%2Fc@x");
    assert_eq!(mail_link(""), "");
    // Without a subject, the first line chosen names it.
    let m = Mail {
        subject: " ".into(),
        message_id: "<m@x>".into(),
        ..Default::default()
    };
    let d = TaskDraft::from_mail(&m, Some("\n  Call the bank tomorrow\nabout the card"));
    assert_eq!(d.summary, "Call the bank tomorrow");
    assert_eq!(d.url, "mid:m@x");
    let none = TaskDraft::from_mail(&m, None);
    assert_eq!(none.summary, t!("manage-tasks-no-subject"));
    assert!(none.notes.is_empty());
}

/// A conversation's action items become tasks where new tasks go, each
/// linking back to its message, due when the mail said; extracting again
/// adds nothing twice.
#[test]
fn action_items_become_tasks_once() -> Result<()> {
    use crate::manage::action_items::{Due, Item, Source, extract};
    let (b, path) = backend()?;
    let tasks = Arc::new(M::new(Vec::new()));
    let (_google, _source) = google_source(&b, tasks.clone())?;
    let sent = chrono::DateTime::parse_from_rfc3339("2026-12-01T10:00:00Z")
        .unwrap()
        .timestamp();
    let text = "Could you send the signed contract by Friday? ASAP: please call the notary.";
    let items = extract(
        &[Source {
            message_id: "<deal/7@example.se>",
            from: "Bo <bo@example.se>",
            date: sent,
            text,
            mine: false,
        }],
        &chrono::Utc,
    );
    assert_eq!(items.len(), 2);
    let draft = TaskDraft::from_action_item(&items[0]);
    assert_eq!(draft.summary, "Send the signed contract by Friday");
    assert_eq!(draft.url, "mid:deal%2F7@example.se");
    assert!(draft.all_day && draft.due > sent);
    assert!(
        draft
            .notes
            .starts_with("Could you send the signed contract by Friday?")
            && draft.notes.contains("Bo <bo@example.se>"),
        "{}",
        draft.notes
    );
    assert_eq!(TaskDraft::from_action_item(&items[1]).priority, 1);
    let added = b.add_action_items(&items)?;
    assert_eq!((added.added.len(), added.already), (2, 0));
    assert!(added.failed.is_none());
    assert_eq!(added.added[0].event.url, draft.url);
    assert_eq!(tasks.lock().unwrap().len(), 2);
    // Again: both are tasks already.
    let again = b.add_action_items(&items)?;
    assert_eq!((again.added.len(), again.already), (0, 2));
    assert_eq!(tasks.lock().unwrap().len(), 2);
    // Without a due date, none is set.
    let undated = Item {
        summary: "Water the plants".into(),
        sentence: "Please water the plants.".into(),
        due: None,
        urgent: false,
        message_id: "<p@x>".into(),
        from: String::new(),
        date: sent,
    };
    let d = TaskDraft::from_action_item(&undated);
    assert_eq!(
        (d.due, d.all_day, d.notes.as_str()),
        (0, false, "Please water the plants.")
    );
    let timed = Item {
        due: Some(Due {
            at: sent + 3600,
            all_day: false,
        }),
        ..undated
    };
    assert_eq!(TaskDraft::from_action_item(&timed).due, sent + 3600);
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// A Google account with Google Tasks added, against `tasks`.
fn google_source(b: &Backend, tasks: Arc<M<Vec<Value>>>) -> Result<(test_server::Server, String)> {
    let google = google_tasks(tasks);
    let mut a = Account::new(Provider::Gmail);
    a.email = "ana@example.org".into();
    a.oauth = true;
    a.incoming_host = "127.0.0.1".into();
    a.incoming_port = google.port;
    b.store.save_account(&a)?;
    b.store.set_preference(
        &format!("google_granted:{}", a.id),
        &json!([crate::sync::oauth::GOOGLE_TASKS]).to_string(),
    )?;
    b.connect_task_service(&a, Arc::new(AtomicBool::new(false)))?;
    let source = b.calendar_sources().remove(0).0;
    Ok((google, source))
}

/// What Google doesn't keep (priority, tags, the time it's due) is kept
/// here and stays through syncs, a due time only while Google has it due
/// that day; a task moved to another list takes all it has and its
/// subtasks; what was done at Google lately is in the history.
#[test]
fn what_google_doesnt_keep_is_kept_here_and_moves_with_the_task() -> Result<()> {
    let (b, path) = backend()?;
    let tasks = Arc::new(M::new(Vec::new()));
    let (_google, _source) = google_source(&b, tasks.clone())?;
    use chrono::TimeZone;
    let tomorrow = chrono::Local::now().date_naive() + chrono::Duration::days(1);
    let five = chrono::Local
        .from_local_datetime(&tomorrow.and_hms_opt(17, 0, 0).unwrap())
        .earliest()
        .unwrap()
        .timestamp();
    let draft = TaskDraft {
        summary: "Report".into(),
        priority: 2,
        tags: vec!["work".into()],
        due: five,
        list: "gtasks:L1".into(),
        ..Default::default()
    };
    let report = b.add_task_draft(&draft)?;
    // Google has the day.
    let day = tasks.lock().unwrap()[0]["due"].as_str().unwrap().to_owned();
    assert_eq!(
        day,
        format!("{}T00:00:00.000Z", tomorrow.format("%Y-%m-%d"))
    );
    let sub = b.add_task_draft(&TaskDraft {
        summary: "Charts".into(),
        parent: report.event.uid.clone(),
        tags: vec!["work".into()],
        ..Default::default()
    })?;
    b.sync_tasks()?;
    let read = b
        .calendar_tasks()
        .into_iter()
        .find(|t| t.event.uid == report.event.uid)
        .unwrap();
    assert_eq!(
        (
            read.event.priority,
            read.event.categories.clone(),
            read.event.start,
            read.event.all_day
        ),
        (2, vec!["work".to_owned()], five, false)
    );
    // Moved: in the other list with all it has, its subtask under it.
    let moved = b.edit_task_draft(
        &report.event.uid,
        &TaskDraft {
            list: "gtasks:L2".into(),
            ..draft.clone()
        },
    )?;
    assert_eq!(
        (moved.calendar.as_str(), moved.event.priority),
        ("gtasks:L2", 2)
    );
    let now = b.calendar_tasks();
    assert_eq!(now.len(), 2);
    let charts = now.iter().find(|t| t.event.summary == "Charts").unwrap();
    assert_eq!(
        (charts.calendar.as_str(), charts.event.parent.as_str()),
        ("gtasks:L2", moved.event.uid.as_str())
    );
    assert_ne!(charts.event.uid, sub.event.uid);
    assert_eq!(charts.event.categories, ["work"]);
    {
        let kept = tasks.lock().unwrap();
        assert_eq!(kept.len(), 2, "the first ones gone from Google: {kept:?}");
        assert!(kept.iter().all(|t| t["list"] == "L2"));
    }
    b.sync_tasks()?;
    let read = b
        .calendar_tasks()
        .into_iter()
        .find(|t| t.event.uid == moved.event.uid)
        .unwrap();
    assert_eq!((read.event.priority, read.event.start), (2, five));
    // Due another day at Google: that day, without the time kept here.
    {
        let mut kept = tasks.lock().unwrap();
        let t = kept
            .iter_mut()
            .find(|t| t["id"] == moved.event.uid.as_str())
            .unwrap();
        t["due"] = "2030-01-15T00:00:00.000Z".into();
    }
    b.sync_tasks()?;
    let read = b
        .calendar_tasks()
        .into_iter()
        .find(|t| t.event.uid == moved.event.uid)
        .unwrap();
    assert!(read.event.all_day);
    assert_eq!(read.event.priority, 2, "its priority stays");
    // Done at Google: into the history when it's read.
    {
        let mut kept = tasks.lock().unwrap();
        let t = kept
            .iter_mut()
            .find(|t| t["id"] == charts.event.uid.as_str())
            .unwrap();
        t["status"] = "completed".into();
        t["completed"] = chrono::Utc::now().to_rfc3339().into();
    }
    assert!(b.completed_tasks().is_empty());
    assert_eq!(b.sync_completed_tasks()?, 1);
    let done = b.completed_tasks();
    assert_eq!(done[0].event.summary, "Charts");
    assert_eq!(done[0].event.categories, ["work"], "with what's kept here");
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// Microsoft To Do, a list's tasks and their steps as stored by To Do.
fn to_do(tasks: Arc<M<Vec<Value>>>) -> test_server::Server {
    test_server::start(move |r| {
        let path = r.path.split('?').next().unwrap_or_default().to_owned();
        let query = percent_encoding::percent_decode_str(
            r.path.split_once('?').map(|(_, q)| q).unwrap_or_default(),
        )
        .decode_utf8_lossy()
        .into_owned();
        let mut kept = tasks.lock().unwrap();
        let parts: Vec<&str> = path
            .trim_start_matches("/v1.0/me/todo/")
            .split('/')
            .collect();
        let next = kept.len()
            + kept
                .iter()
                .map(|t| t["checklistItems"].as_array().map_or(0, Vec::len))
                .sum::<usize>()
            + 1;
        match (r.method.as_str(), parts.as_slice()) {
            ("GET", ["lists"]) => answer(
                200,
                json!({"value": [{"id": "main", "displayName": "Tasks", "wellknownListName": "defaultList"}]}),
            ),
            ("GET", ["lists", "main", "tasks"]) => {
                let done = query.contains("status eq 'completed'");
                let listed: Vec<Value> = kept
                    .iter()
                    .filter(|t| (t["status"] == "completed") == done)
                    .cloned()
                    .collect();
                answer(200, json!({ "value": listed }))
            }
            ("POST", ["lists", "main", "tasks"]) => {
                let mut t = r.json();
                t["id"] = format!("t{next}").into();
                t["checklistItems"] = json!([]);
                kept.push(t.clone());
                answer(201, t)
            }
            ("PATCH", ["lists", "main", "tasks", id]) => {
                let Some(t) = kept.iter_mut().find(|t| t["id"] == *id) else {
                    return answer(404, json!({}));
                };
                for (k, v) in r.json().as_object().cloned().unwrap_or_default() {
                    t[k] = v;
                }
                answer(200, t.clone())
            }
            ("POST", ["lists", "main", "tasks", id, "checklistItems"]) => {
                let Some(t) = kept.iter_mut().find(|t| t["id"] == *id) else {
                    return answer(404, json!({}));
                };
                let mut step = r.json();
                step["id"] = format!("s{next}").into();
                t["checklistItems"]
                    .as_array_mut()
                    .unwrap()
                    .push(step.clone());
                answer(201, step)
            }
            ("PATCH", ["lists", "main", "tasks", id, "checklistItems", step]) => {
                let Some(t) = kept.iter_mut().find(|t| t["id"] == *id) else {
                    return answer(404, json!({}));
                };
                let Some(s) = t["checklistItems"]
                    .as_array_mut()
                    .unwrap()
                    .iter_mut()
                    .find(|s| s["id"] == *step)
                else {
                    return answer(404, json!({}));
                };
                for (k, v) in r.json().as_object().cloned().unwrap_or_default() {
                    s[k] = v;
                }
                if s["isChecked"] == true {
                    s["checkedDateTime"] = chrono::Utc::now().to_rfc3339().into();
                }
                answer(200, s.clone())
            }
            _ => answer(404, json!({"error": {"message": "no such thing"}})),
        }
    })
}

/// To Do's steps are subtasks: listed under their task, made, checked and
/// in the history; what a step doesn't keep (notes, a due date) and the
/// time a task is due are kept here.
#[test]
fn to_do_steps_are_subtasks() -> Result<()> {
    let path = crate::sys::temp_dir().join(format!("picacho-todo-{}", uuid::Uuid::new_v4()));
    let tasks = Arc::new(M::new(vec![json!({
        "id": "t1", "title": "Report", "status": "notStarted", "importance": "normal",
        "checklistItems": [{"id": "s1", "displayName": "Draft", "isChecked": false}, {"id": "s0", "displayName": "Outline", "isChecked": true}],
    })]));
    let server = to_do(tasks.clone());
    let mut b = Backend::new(Arc::new(Store::open(&path)?));
    b.test_secret = Some(Secret {
        access_token: "token".into(),
        expires_at: chrono::Utc::now().timestamp() + 3600,
        // To Do access given already: nothing is asked in the browser.
        extra_scopes: crate::sync::oauth::GRAPH_TASKS.into(),
        ..Default::default()
    });
    let mut a = Account::new(Provider::Outlook);
    a.api = true;
    a.oauth = true;
    a.client_id = "client".into();
    a.email = "qa@example.com".into();
    a.incoming_host = "127.0.0.1".into();
    a.incoming_port = server.port;
    b.store.save_account(&a)?;
    assert_eq!(b.task_service_accounts().len(), 1);
    assert_eq!(
        b.connect_task_service(&a, Arc::new(AtomicBool::new(false)))?,
        2,
        "the task and its step to do"
    );
    let step = b
        .calendar_tasks()
        .into_iter()
        .find(|t| t.event.summary == "Draft")
        .unwrap();
    assert_eq!(
        (
            step.event.uid.as_str(),
            step.event.parent.as_str(),
            step.calendar.as_str()
        ),
        ("t1#s1", "t1", "todo:main")
    );
    // A subtask made here is a step; its notes and due date are kept here.
    let due = chrono::NaiveDate::from_ymd_opt(2030, 3, 1)
        .unwrap()
        .and_hms_opt(0, 0, 0)
        .unwrap()
        .and_utc()
        .timestamp();
    let figures = b.add_task_draft(&TaskDraft {
        summary: "Figures".into(),
        notes: "Q1 and Q2".into(),
        due,
        all_day: true,
        parent: "t1".into(),
        ..Default::default()
    })?;
    assert!(
        figures.event.uid.starts_with("t1#"),
        "{}",
        figures.event.uid
    );
    assert_eq!(
        tasks.lock().unwrap()[0]["checklistItems"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
    b.sync_tasks()?;
    let read = b
        .calendar_tasks()
        .into_iter()
        .find(|t| t.event.uid == figures.event.uid)
        .unwrap();
    assert_eq!(
        (
            read.event.description.as_str(),
            read.event.start,
            read.event.all_day
        ),
        ("Q1 and Q2", due, true)
    );
    // A priority To Do has only in steps (3: high) and a time it doesn't keep.
    let at = due + 17 * 3600;
    let call = b.add_task_draft(&TaskDraft {
        summary: "Call".into(),
        priority: 3,
        due: at,
        ..Default::default()
    })?;
    assert_eq!(tasks.lock().unwrap().last().unwrap()["importance"], "high");
    b.sync_tasks()?;
    let read = b
        .calendar_tasks()
        .into_iter()
        .find(|t| t.event.uid == call.event.uid)
        .unwrap();
    assert_eq!(
        (read.event.priority, read.event.start, read.event.all_day),
        (3, at, false)
    );
    // A step checked: done there, and in the history.
    b.complete_task("t1#s1", true)?;
    assert_eq!(
        tasks.lock().unwrap()[0]["checklistItems"][0]["isChecked"],
        true
    );
    assert!(!b.calendar_tasks().iter().any(|t| t.event.uid == "t1#s1"));
    assert_eq!(
        b.sync_completed_tasks()?,
        1,
        "checked here (and To Do says when); the old step has no time"
    );
    // The task done: its steps go with it.
    b.complete_task("t1", true)?;
    assert!(!b.calendar_tasks().iter().any(|t| t.event.parent == "t1"));
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// Google Tasks' lists made, renamed and deleted; its first list stays.
#[test]
fn google_task_lists_are_made_renamed_and_deleted() -> Result<()> {
    let (b, path) = backend()?;
    let tasks = Arc::new(M::new(Vec::new()));
    let google = google_tasks(tasks.clone());
    let mut a = Account::new(Provider::Gmail);
    a.email = "ana@example.org".into();
    a.oauth = true;
    a.incoming_host = "127.0.0.1".into();
    a.incoming_port = google.port;
    b.store.save_account(&a)?;
    b.store.set_preference(
        &format!("google_granted:{}", a.id),
        &json!([crate::sync::oauth::GOOGLE_TASKS]).to_string(),
    )?;
    b.connect_task_service(&a, Arc::new(AtomicBool::new(false)))?;
    assert!(!b.task_list_changeable("gtasks:L1"), "Google's first list");
    assert!(b.task_list_changeable("gtasks:L2"));
    assert!(!b.task_list_repeats("gtasks:L2"));
    let sources = b.task_list_sources();
    assert_eq!(sources.len(), 1);
    // A name is one line.
    assert!(b.create_task_list(&sources[0], "Two\nlines").is_err());
    let made = b.create_task_list(&sources[0], " Trips ")?;
    assert_eq!(
        (made.href.as_str(), made.name.as_str()),
        ("gtasks:L3", "Trips")
    );
    let t = b.add_task_draft(&TaskDraft {
        summary: "Book".into(),
        list: made.href.clone(),
        ..Default::default()
    })?;
    b.set_default_task_list(&made.href)?;
    b.rename_task_list(&made.href, "Travel")?;
    assert!(
        b.task_lists()
            .iter()
            .any(|l| l.href == made.href && l.name == "Travel")
    );
    b.complete_task(&t.event.uid, true)?;
    assert_eq!(b.completed_tasks().len(), 1);
    b.delete_task_list(&made.href)?;
    assert!(!b.task_lists().iter().any(|l| l.href == made.href));
    // Its tasks go, from the history too, and new tasks go elsewhere.
    assert!(b.completed_tasks().is_empty());
    assert!(tasks.lock().unwrap().is_empty());
    assert_eq!(b.default_task_list(), None);
    drop(b);
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}

/// Where tasks stand (`TaskStatus`) from what services say, and the bands
/// of priority the Board groups by.
#[test]
fn tasks_stand_by_status_and_priority_band() {
    let with = |status: &str, completed: bool| Event {
        status: status.into(),
        completed,
        task: true,
        ..Default::default()
    };
    assert_eq!(TaskStatus::of(&with("", false)), TaskStatus::NotStarted);
    assert_eq!(
        TaskStatus::of(&with("NEEDS-ACTION", false)),
        TaskStatus::NotStarted
    );
    // Exchange's and To Do's deferred isn't offered: not started.
    assert_eq!(
        TaskStatus::of(&with("DEFERRED", false)),
        TaskStatus::NotStarted
    );
    assert_eq!(
        TaskStatus::of(&with("IN-PROCESS", false)),
        TaskStatus::InProgress
    );
    assert_eq!(
        TaskStatus::of(&with(crate::sync::ical::WAITING, false)),
        TaskStatus::Waiting
    );
    // Done is done, whatever its status said before.
    assert_eq!(
        TaskStatus::of(&with("IN-PROCESS", true)),
        TaskStatus::Completed
    );

    assert_eq!(
        (0..=9).map(PriorityBand::of).collect::<Vec<_>>(),
        [
            PriorityBand::None,
            PriorityBand::High,
            PriorityBand::High,
            PriorityBand::High,
            PriorityBand::High,
            PriorityBand::Medium,
            PriorityBand::Low,
            PriorityBand::Low,
            PriorityBand::Low,
            PriorityBand::Low,
        ]
    );
    // A task keeps its own priority within the band it's put in.
    assert_eq!(PriorityBand::High.priority_for(3), 3);
    assert_eq!(PriorityBand::High.priority_for(7), 1);
    assert_eq!(PriorityBand::Medium.priority_for(0), 5);
    assert_eq!(PriorityBand::Low.priority_for(5), 9);
    assert_eq!(PriorityBand::None.priority_for(2), 0);
}

/// The Board's columns: by status (done ones last, newest first, as the
/// history has them) or by priority (without them), each column in the
/// lists' order with subtasks after their task.
#[test]
fn the_board_groups_tasks_into_columns() {
    let status = |mut t: Stored, s: &str| {
        t.event.status = s.into();
        t
    };
    let open = vec![
        task("write", 300, true, 0, ""),
        status(task("review", 200, true, 1, ""), "IN-PROCESS"),
        status(task("outline", 100, true, 0, "write"), "IN-PROCESS"),
        status(task("call", 0, false, 9, ""), crate::sync::ical::WAITING),
        task("draft", 250, true, 5, "write"),
        // Read as done but still listed (as a server may have it): to do.
        Stored {
            event: Event {
                completed: true,
                ..task("odd", 50, true, 0, "").event
            },
            ..Default::default()
        },
    ];
    let mut newer = task("filed", 0, false, 0, "");
    newer.event.completed = true;
    newer.event.completed_at = 2_000;
    let mut older = task("paid", 0, false, 0, "");
    older.event.completed = true;
    older.event.completed_at = 1_000;
    let done = vec![newer, older];
    let names = |rows: &[(Stored, usize)]| -> Vec<(String, usize)> {
        rows.iter()
            .map(|(t, d)| (t.event.uid.clone(), *d))
            .collect()
    };

    let columns = board(open.clone(), done.clone(), BoardGrouping::Status);
    let got: Vec<(BoardColumn, Vec<(String, usize)>)> =
        columns.iter().map(|(c, rows)| (*c, names(rows))).collect();
    let s = |n: &str, d: usize| (n.to_owned(), d);
    assert_eq!(
        got,
        [
            (
                BoardColumn::Status(TaskStatus::NotStarted),
                vec![s("odd", 0), s("write", 0), s("draft", 1)]
            ),
            (
                BoardColumn::Status(TaskStatus::InProgress),
                vec![s("outline", 0), s("review", 0)]
            ),
            (BoardColumn::Status(TaskStatus::Waiting), vec![s("call", 0)]),
            (BoardColumn::Status(TaskStatus::Failed), vec![]),
            (
                BoardColumn::Status(TaskStatus::Completed),
                vec![s("filed", 0), s("paid", 0)]
            ),
        ]
    );

    let columns = board(open, done, BoardGrouping::Priority);
    let got: Vec<(BoardColumn, Vec<(String, usize)>)> =
        columns.iter().map(|(c, rows)| (*c, names(rows))).collect();
    assert_eq!(
        got,
        [
            (
                BoardColumn::Priority(PriorityBand::High),
                vec![s("review", 0)]
            ),
            (
                BoardColumn::Priority(PriorityBand::Medium),
                vec![s("draft", 0)]
            ),
            (BoardColumn::Priority(PriorityBand::Low), vec![s("call", 0)]),
            // A subtask after its task where both are in the column.
            (
                BoardColumn::Priority(PriorityBand::None),
                vec![s("odd", 0), s("write", 0), s("outline", 1)]
            ),
        ],
        "done ones aren't grouped by priority"
    );
    assert_eq!(
        BoardColumn::all(BoardGrouping::Priority)
            .iter()
            .map(|c| c.grouping())
            .collect::<Vec<_>>(),
        [BoardGrouping::Priority; 4]
    );
}

/// Subtasks of subtasks come after the rest, one deep, in order; a
/// task's subtasks are found however many tasks there are.
#[test]
fn ordering_many_tasks_keeps_each_subtask_under_its_task() {
    let mut tasks: Vec<Stored> = (0..2_000)
        .map(|i| task(&format!("t{i:04}"), 1_000 + i, true, 0, ""))
        .collect();
    for i in 0..2_000 {
        tasks.push(task(
            &format!("s{i:04}"),
            5_000 + i,
            true,
            0,
            &format!("t{i:04}"),
        ));
    }
    tasks.push(task("deep", 1, true, 0, "s0001"));
    let started = web_time::Instant::now();
    let order = ordered(tasks);
    assert!(
        started.elapsed() < std::time::Duration::from_secs(2),
        "{:?}",
        started.elapsed()
    );
    assert_eq!(order.len(), 4_001);
    for pair in order[..4_000].chunks(2) {
        assert_eq!(pair[0].1, 0);
        assert_eq!(pair[1].1, 1);
        assert_eq!(pair[1].0.event.parent, pair[0].0.event.uid);
    }
    assert_eq!(
        (order[4_000].0.event.uid.as_str(), order[4_000].1),
        ("deep", 1)
    );
}

/// Moved on the Board, at Google (which keeps only whether it's done):
/// under way and waiting are kept here through syncs, until it's done
/// there; done into the history, opened again from it under way, and
/// given a band's priority, its own kept within the band.
#[test]
fn board_moves_change_a_tasks_status_and_priority() -> Result<()> {
    let (b, path) = backend()?;
    let tasks = Arc::new(M::new(Vec::new()));
    let (_google, _source) = google_source(&b, tasks.clone())?;
    let report = b.add_task_draft(&TaskDraft {
        summary: "Report".into(),
        priority: 3,
        list: "gtasks:L1".into(),
        ..Default::default()
    })?;
    let uid = report.event.uid.clone();
    let now = |b: &Backend| b.calendar_tasks().into_iter().find(|t| t.event.uid == uid);
    // Under way: Google doesn't say so, so it's kept here.
    assert!(b.move_on_board(&uid, BoardColumn::Status(TaskStatus::InProgress))?);
    assert_eq!(
        TaskStatus::of(&now(&b).unwrap().event),
        TaskStatus::InProgress
    );
    assert_eq!(tasks.lock().unwrap()[0]["status"], "needsAction");
    b.sync_tasks()?;
    assert_eq!(
        TaskStatus::of(&now(&b).unwrap().event),
        TaskStatus::InProgress,
        "kept through a sync"
    );
    // Where it is already: nothing sent.
    let etag = tasks.lock().unwrap()[0]["etag"].clone();
    assert!(!b.move_on_board(&uid, BoardColumn::Status(TaskStatus::InProgress))?);
    assert_eq!(tasks.lock().unwrap()[0]["etag"], etag);
    // Waiting.
    assert!(b.set_task_status(&uid, TaskStatus::Waiting)?);
    b.sync_tasks()?;
    assert_eq!(TaskStatus::of(&now(&b).unwrap().event), TaskStatus::Waiting);
    // By priority: a high one stays the high it was; another band's
    // priority otherwise.
    assert!(!b.move_on_board(&uid, BoardColumn::Priority(PriorityBand::High))?);
    assert!(b.move_on_board(&uid, BoardColumn::Priority(PriorityBand::Low))?);
    b.sync_tasks()?;
    let read = now(&b).unwrap();
    assert_eq!(read.event.priority, 9);
    assert_eq!(TaskStatus::of(&read.event), TaskStatus::Waiting);
    // Done: into the history, done at Google.
    assert!(b.move_on_board(&uid, BoardColumn::Status(TaskStatus::Completed))?);
    assert!(now(&b).is_none());
    assert_eq!(b.completed_tasks()[0].event.uid, uid);
    assert_eq!(tasks.lock().unwrap()[0]["status"], "completed");
    assert!(!b.set_task_status(&uid, TaskStatus::Completed)?);
    // A done task has no priority column.
    assert!(
        b.move_on_board(&uid, BoardColumn::Priority(PriorityBand::High))
            .is_err()
    );
    // Opened again under way, in one save.
    assert!(b.move_on_board(&uid, BoardColumn::Status(TaskStatus::InProgress))?);
    assert!(b.completed_tasks().is_empty());
    assert_eq!(tasks.lock().unwrap()[0]["status"], "needsAction");
    b.sync_tasks()?;
    assert_eq!(
        TaskStatus::of(&now(&b).unwrap().event),
        TaskStatus::InProgress
    );
    // Done at Google: done, whatever was kept here.
    {
        let mut kept = tasks.lock().unwrap();
        kept[0]["status"] = "completed".into();
    }
    b.sync_tasks()?;
    assert!(now(&b).is_none());
    // One that isn't there can't be moved.
    assert!(
        b.move_on_board("no-such-task", BoardColumn::Status(TaskStatus::Waiting))
            .is_err()
    );
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// The editor's status: written when chosen, left as it was otherwise.
#[test]
fn the_editors_status_is_written_only_when_chosen() -> Result<()> {
    let (b, path) = backend()?;
    let tasks = Arc::new(M::new(Vec::new()));
    let (_google, _source) = google_source(&b, tasks.clone())?;
    let draft = TaskDraft {
        summary: "Plan".into(),
        list: "gtasks:L1".into(),
        status: Some(TaskStatus::Waiting),
        ..Default::default()
    };
    let made = b.add_task_draft(&draft)?;
    assert_eq!(TaskStatus::of(&made.event), TaskStatus::Waiting);
    // Renamed without choosing a status: still waiting.
    let edited = b.edit_task_draft(
        &made.event.uid,
        &TaskDraft {
            summary: "Plan Q1".into(),
            status: None,
            ..draft.clone()
        },
    )?;
    assert_eq!(TaskStatus::of(&edited.event), TaskStatus::Waiting);
    // Done isn't the editor's to choose.
    let edited = b.edit_task_draft(
        &made.event.uid,
        &TaskDraft {
            status: Some(TaskStatus::Completed),
            ..draft
        },
    )?;
    assert_eq!(TaskStatus::of(&edited.event), TaskStatus::Waiting);
    assert!(!edited.event.completed);
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// An action item is a task already where one links to its message with
/// the same name (case and runs of spaces aside), still to do or done
/// lately, or where an item before it is the same: nothing is planned
/// twice, and what's planned goes to the list asked for.
#[test]
fn action_items_planned_once_against_open_and_done_tasks() -> Result<()> {
    use crate::manage::action_items::{Item, task_key};
    let (b, path) = backend()?;
    let item = |summary: &str, message: &str| Item {
        summary: summary.into(),
        sentence: format!("Please {summary}."),
        due: None,
        urgent: false,
        message_id: message.into(),
        from: "Bo <bo@example.org>".into(),
        date: 1_800_000_000,
    };
    let stored = |uid: &str, summary: &str, url: &str, done: bool| Stored {
        event: Event {
            uid: uid.into(),
            summary: summary.into(),
            url: url.into(),
            task: true,
            completed: done,
            completed_at: if done { 1_800_000_100 } else { 0 },
            ..Default::default()
        },
        calendar: "http://127.0.0.1:1/tasks/".into(),
        ..Default::default()
    };
    b.store.set_preference(
        "calendar_server",
        &json!({"url": "http://127.0.0.1:1", "user": "ana"}).to_string(),
    )?;
    b.store.set_preference(
        "calendar_tasks",
        &serde_json::to_string(&[stored("o@x", "Send  the Contract ", "mid:a@x", false)])?,
    )?;
    b.store.set_preference(
        "calendar_tasks_done",
        &serde_json::to_string(&[stored("d@x", "call the notary", "mid:a@x", true)])?,
    )?;
    let items = [
        item("send the contract", "<a@x>"),
        item("Call the notary", "<a@x>"),
        item("Book the room", "<a@x>"),
        item("book  the ROOM", "<a@x>"),
        // Another message's is another task.
        item("Send the contract", "<b@x>"),
    ];
    let planned = b.plan_action_items(&items, "http://127.0.0.1:1/tasks/");
    assert_eq!(planned.already, 3);
    let made: Vec<(usize, &str, &str)> = planned
        .drafts
        .iter()
        .map(|(i, d)| (*i, d.summary.as_str(), d.url.as_str()))
        .collect();
    assert_eq!(
        made,
        [
            (2, "Book the room", "mid:a@x"),
            (4, "Send the contract", "mid:b@x")
        ]
    );
    assert!(
        planned
            .drafts
            .iter()
            .all(|(_, d)| d.list == "http://127.0.0.1:1/tasks/")
    );
    // Nothing planned, nothing added (and nothing asked of a server).
    let none = b.add_planned_items(PlannedItems {
        drafts: Vec::new(),
        already: 2,
    })?;
    assert_eq!((none.added.len(), none.already), (0, 2));
    assert_eq!(task_key("  Send\tthe   CONTRACT "), "send the contract");
    assert_eq!(task_key(&"x".repeat(500)).chars().count(), 121);
    // A draft's task as a program's dry run shows it.
    let e = TaskDraft::from_action_item(&items[2]).to_event();
    assert!(e.task && e.uid.is_empty());
    assert_eq!(e.summary, "Book the room");
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// Lists kept as iCalendar (CalDAV, Pinal's sealed calendars, Proton's or
/// Tuta's Drive) take a repeat rule as Exchange's do; one needs a due
/// date there, as an iCalendar task repeats from its start.
#[test]
fn icalendar_task_lists_take_a_repeat_rule() -> Result<()> {
    let (b, path) = backend()?;
    for href in [
        "https://dav.example.org/cal/tasks/",
        "za:c1",
        "pdrive:abc",
        "ewstasks:folder",
    ] {
        assert!(b.task_list_repeats(href), "{href}");
    }
    for href in ["gtasks:L1", "todo:l1", "jmap:T1", "ewstasks:"] {
        assert!(!b.task_list_repeats(href), "{href}");
    }
    let weekly = |due| TaskDraft {
        summary: "Bins".into(),
        due,
        repeat: Some("FREQ=WEEKLY".into()),
        ..Default::default()
    };
    let list = "https://dav.example.org/cal/tasks/";
    assert!(b.check_repeat(list, &weekly(1_800_000_000), "").is_ok());
    assert!(b.check_repeat(list, &weekly(0), "").is_err());
    assert!(
        b.check_repeat("gtasks:L1", &weekly(1_800_000_000), "")
            .is_err()
    );
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// A task shown in two lists (bound, RFC 5842) is listed once; separate
/// copies with the same UID that differ stay apart.
#[test]
fn bound_tasks_are_listed_once() {
    let task = |list: &str, due: i64| Stored {
        event: Event {
            uid: "t".into(),
            summary: "Taxes".into(),
            start: due,
            end: due,
            task: true,
            ..Default::default()
        },
        calendar: format!("https://dav.example/{list}/"),
        href: format!("https://dav.example/{list}/t.ics"),
        ..Default::default()
    };
    let listed = listed_once([task("home", 10), task("work", 10), task("later", 20)]);
    let lists: Vec<&str> = listed.iter().map(|t| t.calendar.as_str()).collect();
    assert_eq!(
        lists,
        ["https://dav.example/home/", "https://dav.example/later/"]
    );
}
