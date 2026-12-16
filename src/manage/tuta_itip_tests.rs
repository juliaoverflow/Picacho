use super::*;

fn organized_by(email: &str) -> Event {
    Event {
        uid: "e1".into(),
        summary: "Planning".into(),
        start: 1000,
        end: 2000,
        sequence: 1,
        organizer: Some(ical::Attendee {
            email: email.into(),
            ..Default::default()
        }),
        ..Default::default()
    }
}

fn kept(event: Event, calendar: &str) -> Stored {
    Stored {
        event,
        overrides: Vec::new(),
        calendar: calendar.into(),
        href: "tuta:list/e1".into(),
        etag: String::new(),
        schedule_tag: String::new(),
    }
}

/// Answers count on your own events, cancellations and new versions on
/// other people's, and only for events already in a Tuta calendar.
#[test]
fn only_what_a_scheduling_server_would_apply() {
    let mine = ["ana@tuta.com".to_owned()];
    let own = kept(organized_by("mailto:ANA@tuta.com"), "tuta:cal");
    let theirs = kept(organized_by("bo@example.org"), "tuta:cal");
    let incoming = organized_by("bo@example.org");
    assert_eq!(
        what_to_apply("reply", &incoming, Some(&own), &mine),
        Some(Applied::Reply)
    );
    assert_eq!(
        what_to_apply("REPLY", &incoming, Some(&theirs), &mine),
        None
    );
    assert_eq!(
        what_to_apply("CANCEL", &incoming, Some(&theirs), &mine),
        Some(Applied::Cancel)
    );
    assert_eq!(what_to_apply("CANCEL", &incoming, Some(&own), &mine), None);
    // Not here: a new invitation waits for an answer.
    assert_eq!(what_to_apply("REQUEST", &incoming, None, &mine), None);
    assert_eq!(what_to_apply("REPLY", &incoming, None, &mine), None);
    // Another source's calendar isn't Tuta's to apply.
    let elsewhere = kept(organized_by("bo@example.org"), "https://dav.example/cal/");
    assert_eq!(
        what_to_apply("CANCEL", &incoming, Some(&elsewhere), &mine),
        None
    );
    assert_eq!(what_to_apply("COUNTER", &incoming, Some(&own), &mine), None);
    assert_eq!(
        what_to_apply("PUBLISH", &incoming, Some(&theirs), &mine),
        None
    );
}

/// An organizer's REQUEST replaces the event only where it changed.
#[test]
fn only_changed_versions_are_taken() {
    let mine = ["ana@tuta.com".to_owned()];
    let theirs = kept(organized_by("bo@example.org"), "tuta:cal");
    let same = organized_by("bo@example.org");
    assert_eq!(what_to_apply("REQUEST", &same, Some(&theirs), &mine), None);
    let mut moved = same.clone();
    moved.start = 3000;
    moved.end = 4000;
    assert_eq!(
        what_to_apply("REQUEST", &moved, Some(&theirs), &mine),
        Some(Applied::Update)
    );
    let mut newer = same.clone();
    newer.sequence = 2;
    assert_eq!(
        what_to_apply("REQUEST", &newer, Some(&theirs), &mine),
        Some(Applied::Update)
    );
    // An occurrence is compared with that occurrence as it is here.
    let mut series = theirs.clone();
    let mut changed = organized_by("bo@example.org");
    changed.recurrence_id = Some(5000);
    changed.start = 5000;
    changed.end = 6000;
    series.overrides.push(changed.clone());
    assert_eq!(
        what_to_apply("REQUEST", &changed, Some(&series), &mine),
        None
    );
}

/// Mail with attachments from the last month, not looked at, newest first.
#[test]
fn recent_mail_with_attachments_is_read_once() {
    let now = 10_000_000;
    let row = |id: &str, date: i64, files: bool| Mail {
        id: id.into(),
        folder: Folder::Inbox,
        date,
        has_attachments: files,
        ..Mail::default()
    };
    let rows = vec![
        row("old", now - 31 * 86_400, true),
        row("plain", now - 10, false),
        row("a", now - 20, true),
        row("b", now - 5, true),
        row("seen", now - 1, true),
    ];
    let picked: Vec<&str> = candidates(&rows, &["seen".into()], now)
        .iter()
        .map(|m| m.id.as_str())
        .collect();
    assert_eq!(picked, ["b", "a"]);
    let many: Vec<Mail> = (0..20)
        .map(|i| row(&format!("m{i}"), now - i, true))
        .collect();
    assert_eq!(candidates(&many, &[], now).len(), MOST_PER_CHECK);
}
