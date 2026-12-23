use super::*;
use crate::manage::store::Store;
use std::sync::Arc;

fn backend() -> Result<(Backend, std::path::PathBuf)> {
    let path = crate::sys::temp_dir().join(format!("picacho-delegation-{}", uuid::Uuid::new_v4()));
    let mut b = Backend::new(Arc::new(Store::open(&path)?));
    b.test_secret = Some(crate::manage::model::Secret {
        password: "secret".into(),
        ..Default::default()
    });
    Ok((b, path))
}

/// Someone else's calendar the account is a delegate of is used, never
/// renamed or deleted from here; where it can't be read for now, it stays
/// as read before so its events aren't let go of.
#[test]
fn delegated_calendars_stay_their_owners() -> Result<()> {
    let (b, path) = backend()?;
    // Nothing listens there: reading fails at once.
    let server = caldav::Server {
        url: "http://127.0.0.1:9".into(),
        user: "ana".into(),
        ..Default::default()
    };
    b.store
        .set_preference("calendar_server", &serde_json::to_string(&server)?)?;
    let theirs = caldav::Calendar {
        href: "http://127.0.0.1:9/cal/dee/work/".into(),
        name: "Work (Dee)".into(),
        delegated_by: "/p/dee/".into(),
        no_sharing: true,
        ..Default::default()
    };
    let previous = vec![
        caldav::Calendar {
            href: "http://127.0.0.1:9/cal/ana/home/".into(),
            name: "Home".into(),
            writable: true,
            ..Default::default()
        },
        theirs.clone(),
    ];
    b.store
        .set_preference("calendars", &serde_json::to_string(&previous)?)?;
    for refused in [
        b.delete_calendar(&theirs.href).unwrap_err(),
        b.rename_calendar(&theirs.href, "Mine", "").unwrap_err(),
    ] {
        assert!(format!("{refused:#}").contains("delegate"), "{refused:#}");
    }
    assert!(!b.shares_calendar(&theirs.href));
    b.in_calendar_source("", || -> Result<()> {
        // None chosen: none read.
        assert!(
            b.delegated_calendars(&server, "secret", &previous)
                .is_empty()
        );
        b.set_cal_pref(DELEGATORS, &serde_json::to_string(&["/p/dee/"])?)?;
        assert_eq!(b.shown_delegators(), ["/p/dee/"]);
        assert_eq!(
            b.delegated_calendars(&server, "secret", &previous),
            std::slice::from_ref(&theirs)
        );
        // Someone no longer shown: theirs go.
        b.set_cal_pref(DELEGATORS, &serde_json::to_string(&["/p/eve/"])?)?;
        assert!(
            b.delegated_calendars(&server, "secret", &previous)
                .is_empty()
        );
        Ok(())
    })?;
    // Delegates are a CalDAV server's.
    b.store.set_preference(
        "calendar_server",
        &serde_json::to_string(&caldav::Server {
            jmap_account: "a1".into(),
            ..server
        })?,
    )?;
    assert!(b.calendar_delegates().is_err());
    assert!(b.set_calendar_delegate("", Some(true)).is_err());
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// A new event in a calendar the account is a delegate of is organized
/// by its owner, sent by the account; read back, the sender is found.
#[test]
fn delegates_organize_for_the_owner() -> Result<()> {
    let (b, path) = backend()?;
    b.store.set_preference(
        "calendar_server",
        &serde_json::to_string(&caldav::Server {
            url: "https://dav.example".into(),
            user: "ana".into(),
            ..Default::default()
        })?,
    )?;
    let theirs = "https://dav.example/cal/dee/work/";
    b.store.set_preference(
        "calendars",
        &serde_json::to_string(&[
            caldav::Calendar {
                href: theirs.into(),
                delegated_by: "/p/dee/".into(),
                delegated_address: "dee@example.se".into(),
                delegated_name: "Dee".into(),
                writable: true,
                ..Default::default()
            },
            caldav::Calendar {
                href: "https://dav.example/cal/ana/home/".into(),
                writable: true,
                ..Default::default()
            },
        ])?,
    )?;
    let own = b.organizer_for("https://dav.example/cal/ana/home/", "ana@example.se", "Ana");
    assert_eq!(
        (own.email.as_str(), own.extra.as_str()),
        ("ana@example.se", "")
    );
    let o = b.organizer_for(theirs, "ana@example.se", "Ana");
    assert_eq!(
        (o.email.as_str(), o.name.as_str()),
        ("dee@example.se", "Dee")
    );
    assert_eq!(sent_by(&o).as_deref(), Some("ana@example.se"));
    let event = Event {
        uid: "e@x".into(),
        summary: "Board".into(),
        start: 1_800_000_000,
        end: 1_800_003_600,
        organizer: Some(o),
        ..Default::default()
    };
    let text = ical::to_store(&event);
    let unfolded = text.replace("\r\n ", "");
    assert!(
        unfolded.contains("ORGANIZER;SENT-BY=\"mailto:ana@example.se\""),
        "{text}"
    );
    let back = ical::parse(&text).events.remove(0);
    assert_eq!(
        back.organizer.as_ref().and_then(sent_by).as_deref(),
        Some("ana@example.se")
    );
    // A SENT-BY that isn't an address names no one.
    let odd = ical::Attendee {
        extra: "SENT-BY=\"mailto:<x>\"".into(),
        ..Default::default()
    };
    assert_eq!(sent_by(&odd), None);
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}
