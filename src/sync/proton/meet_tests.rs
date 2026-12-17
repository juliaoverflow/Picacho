use super::*;

const URL: &str = "https://meet.proton.me/join/id-Ab3dE5gH9k#pwd-Q7wErT9yUi0p";

fn meet() -> ProtonMeet {
    ProtonMeet {
        id: "Ab3dE5gH9k".into(),
        url: URL.into(),
        host: "ana@proton.me".into(),
    }
}

/// Written as Proton's apps write it, read back the same; the block in
/// the notes comes and goes with it, the rest of the notes as they were.
#[test]
fn an_events_meeting_is_written_and_read_as_protons_apps_do() {
    let mut e = Event {
        uid: "u1@proton.me".into(),
        start: 1_900_000_000,
        end: 1_900_003_600,
        summary: "Planning".into(),
        description: "Bring the numbers.".into(),
        kept: "X-OTHER:1\r\n".into(),
        ..Default::default()
    };
    set_event_meet(&mut e, Some(&meet()));
    assert!(
        e.kept
            .contains("X-PM-CONFERENCE-ID;X-PM-PROVIDER=2:Ab3dE5gH9k\r\n"),
        "{}",
        e.kept
    );
    assert!(
        e.kept.contains(&format!(
            "X-PM-CONFERENCE-URL;X-PM-HOST=\"ana@proton.me\":{URL}"
        )),
        "{}",
        e.kept
    );
    assert!(e.kept.contains("X-OTHER:1"));
    assert_eq!(
        e.description,
        format!(
            "Bring the numbers.\n{0}\nJoin Proton Meet: {URL}\n{0}",
            spec::SEPARATOR_PROTON_EVENTS
        )
    );
    assert_eq!(event_meet(&e), Some(meet()));
    // Set again: once.
    set_event_meet(&mut e, Some(&meet()));
    assert_eq!(e.kept.matches("X-PM-CONFERENCE-ID").count(), 1);
    assert_eq!(e.description.matches("Join Proton Meet").count(), 1);
    // Written and split as Proton keeps an event: the id signed in the
    // clear, the link encrypted.
    let written = crate::sync::ical::write_event(&e);
    let read = crate::sync::ical::parse(&format!("BEGIN:VCALENDAR\r\n{written}END:VCALENDAR\r\n"))
        .events
        .remove(0);
    assert_eq!(event_meet(&read), Some(meet()));
    assert_eq!(
        read.meeting().map(|m| m.url),
        Some(URL.to_owned()),
        "joined as any meeting"
    );
    // Taken off: the notes are the person's own again.
    set_event_meet(&mut e, None);
    assert_eq!(e.description, "Bring the numbers.");
    assert!(!e.kept.contains("X-PM-CONFERENCE"));
    assert_eq!(event_meet(&e), None);
}

/// Only Proton Meet's own links, matching their id, are taken.
#[test]
fn only_proton_meet_links_are_meetings_of_proton_meet() {
    let with = |kept: &str| Event {
        kept: kept.into(),
        ..Default::default()
    };
    assert!(
        event_meet(&with(&format!(
            "X-PM-CONFERENCE-ID;X-PM-PROVIDER=1:123\r\nX-PM-CONFERENCE-URL:{URL}\r\n"
        )))
        .is_none(),
        "Zoom's provider"
    );
    assert!(event_meet(&with(
        "X-PM-CONFERENCE-ID;X-PM-PROVIDER=2:Ab3dE5gH9k\r\nX-PM-CONFERENCE-URL:https://meet.proton.me.evil.example/join/id-Ab3dE5gH9k#pwd-Q7wErT9yUi0p\r\n"
    ))
    .is_none());
    assert!(event_meet(&with(
        "X-PM-CONFERENCE-ID;X-PM-PROVIDER=2:Other00000\r\nX-PM-CONFERENCE-URL:https://meet.proton.me/join/id-Ab3dE5gH9k#pwd-Q7wErT9yUi0p\r\n"
    ))
    .is_none(), "another meeting's id");
    assert!(event_meet(&with(
        "X-PM-CONFERENCE-ID;X-PM-PROVIDER=2:Ab3dE5gH9k\r\nX-PM-CONFERENCE-URL:https://meet.proton.me/join/id-Ab3dE5gH9k\r\n"
    ))
    .is_none(), "no password");
    assert!(
        event_meet(&with(&format!(
            "X-PM-CONFERENCE-ID;X-PM-PROVIDER=2:Ab3dE5gH9k\r\nX-PM-CONFERENCE-URL:{URL}\r\n"
        )))
        .is_some()
    );
}

#[test]
fn blocks_proton_wrote_are_taken_out_of_notes() {
    let sep = spec::SEPARATOR_PROTON_EVENTS;
    assert_eq!(
        without_meet_block(&format!("Agenda\n{sep}\nJoin Proton Meet: x\n{sep}\nAfter")),
        "Agenda\nAfter"
    );
    assert_eq!(
        without_meet_block(&format!("{sep}\nonly one")),
        format!("{sep}\nonly one")
    );
    assert_eq!(without_meet_block("plain"), "plain");
}

/// The password is never shown where a meeting is printed for debugging.
#[test]
fn the_password_stays_out_of_debug_output() {
    assert!(!format!("{:?}", meet()).contains("Q7wErT9yUi0p"));
}

#[test]
fn the_deployment_is_protons() {
    let c = meet_config();
    assert_eq!(c.meet_app_base_url, "https://meet.proton.me");
    assert_eq!(c.prop_hosted_calendar_flag, "ProtonCalendar");
    assert_eq!(c.sig_context_notation, "context@proton.ch");
}
