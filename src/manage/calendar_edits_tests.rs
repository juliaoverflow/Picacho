use super::*;
use crate::sync::caldav::Calendar;
use crate::sync::ical::Event;

/// A backend with a CalDAV server at `base`, its calendars Home and
/// Work, and event "a" in Home.
fn backend(base: &str) -> Result<(Backend, std::path::PathBuf)> {
    let path = crate::sys::temp_dir().join(format!("picacho-edits-{}", uuid::Uuid::new_v4()));
    let mut b = Backend::new(Arc::new(Store::open(&path)?));
    b.test_secret = Some(Secret {
        password: "secret".into(),
        ..Default::default()
    });
    b.store.set_preference(
        "calendar_server",
        &serde_json::to_string(&caldav::Server {
            url: base.to_owned(),
            user: "ana".into(),
            ..Default::default()
        })?,
    )?;
    let calendar = |name: &str| Calendar {
        href: format!("{base}/{}/", name.to_lowercase()),
        name: name.into(),
        writable: true,
        ..Default::default()
    };
    b.store.set_preference(
        "calendars",
        &serde_json::to_string(&[calendar("Home"), calendar("Work")])?,
    )?;
    b.save_events(vec![Stored {
        event: Event {
            uid: "a".into(),
            summary: "Lunch".into(),
            start: 1_800_000_000,
            end: 1_800_003_600,
            utc: true,
            ..Default::default()
        },
        calendar: format!("{base}/home/"),
        href: format!("{base}/home/a.ics"),
        etag: "\"1\"".into(),
        ..Default::default()
    }])?;
    Ok((b, path))
}

fn lock_answer(token: &str, seconds: u32) -> String {
    format!(
        "<d:prop xmlns:d=\"DAV:\"><d:lockdiscovery><d:activelock><d:locktype><d:write/></d:locktype><d:lockscope><d:exclusive/></d:lockscope><d:timeout>Second-{seconds}</d:timeout><d:locktoken><d:href>{token}</d:href></d:locktoken></d:activelock></d:lockdiscovery></d:prop>"
    )
}

/// RFC 4918 §9.10: an event opened in the editor is locked, the lock
/// submitted with its save and refreshed; one the server lost is no
/// longer submitted, and someone else's is said.
#[test]
fn an_event_being_edited_is_locked_on_its_server() -> Result<()> {
    let puts = std::sync::atomic::AtomicUsize::new(0);
    let (port, server) = crate::sync::dav::test_server(8, move |method, path, body| {
        let lower = body.to_ascii_lowercase();
        match (method, path) {
            ("OPTIONS", "/home/") => ("200 OK", "DAV: 1, 2, 3, bind, calendar-access".into()),
            ("LOCK", "/home/a.ics") if lower.contains("if: (<urn:uuid:t1>)") => {
                assert!(lower.contains("timeout: second-300"), "{body}");
                ("200 OK", lock_answer("urn:uuid:t1", 300))
            }
            ("LOCK", "/home/a.ics") => {
                assert!(body.contains("<d:owner>Picacho (ana)</d:owner>"), "{body}");
                assert!(body.contains("<d:exclusive/>"), "{body}");
                ("200 OK", lock_answer("urn:uuid:t1", 120))
            }
            ("PUT", "/home/a.ics") => {
                let n = puts.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let submitted = lower.contains("if: <http://127.0.0.1:")
                    && lower.contains("/home/a.ics> (<urn:uuid:t1>)");
                match n {
                    0 => {
                        assert!(submitted, "the lock goes with the save: {body}");
                        ("204 No Content", String::new())
                    }
                    // The server lost the lock: its token fails the save…
                    1 => {
                        assert!(submitted, "{body}");
                        ("412 Precondition Failed", String::new())
                    }
                    // …which goes again without it.
                    _ => {
                        assert!(!submitted, "{body}");
                        ("204 No Content", String::new())
                    }
                }
            }
            ("UNLOCK", "/home/a.ics") => {
                assert!(lower.contains("lock-token: <urn:uuid:t1>"), "{body}");
                ("409 Conflict", String::new())
            }
            ("LOCK", "/home/b.ics") => ("423 Locked", String::new()),
            _ => ("404 Not Found", String::new()),
        }
    });
    let base = format!("http://127.0.0.1:{port}");
    let (b, path) = backend(&base)?;
    let opened = b.begin_event_edit("a")?;
    assert_eq!(
        opened,
        EditSession {
            lock: EditLock::Held { seconds: 120 },
            binds: true,
            copies: true,
        }
    );
    let event = b.stored_event("a").unwrap().event;
    b.save_event(event.clone(), None)?;
    assert_eq!(b.refresh_event_lock("a")?, EditLock::Held { seconds: 300 });
    b.save_event(event, None)?;
    let href = url::Url::parse(&format!("{base}/home/a.ics"))?;
    assert!(
        crate::sync::dav::locks::held(&href).is_none(),
        "a lost lock is no longer submitted"
    );
    // Released (the server had let it go already).
    b.end_event_edit("a")?;
    assert!(b.held_lock(&EditItem::Event("a".into())).is_none());
    b.end_event_edit("a")?;
    // Someone else's lock.
    let mut events = b.calendar_events();
    let mut other = events[0].clone();
    other.event.uid = "b".into();
    other.href = format!("{base}/home/b.ics");
    events.push(other);
    b.save_events(events)?;
    assert_eq!(b.begin_event_edit("b")?.lock, EditLock::Taken);
    // Nothing to lock for an event not on the server yet.
    assert_eq!(b.begin_event_edit("")?, EditSession::NONE);
    let seen: Vec<String> = server
        .join()
        .unwrap()
        .iter()
        .map(|(m, p, _)| format!("{m} {p}"))
        .collect();
    assert_eq!(
        seen,
        [
            "OPTIONS /home/",
            "LOCK /home/a.ics",
            "PUT /home/a.ics",
            "LOCK /home/a.ics",
            "PUT /home/a.ics",
            "PUT /home/a.ics",
            "UNLOCK /home/a.ics",
            "LOCK /home/b.ics",
        ]
    );
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// RFC 5842: an event shown in a second calendar is the same resource
/// there, listed (and shown) once per calendar, taken out of one alone,
/// and deleted from both.
#[test]
fn an_event_is_shown_in_a_second_calendar_and_taken_out_of_it() -> Result<()> {
    let found = |path: &str, rid: &str| {
        format!(
            "<d:multistatus xmlns:d=\"DAV:\"><d:response><d:href>{path}</d:href><d:propstat><d:prop><d:getetag>\"1\"</d:getetag><d:resource-id><d:href>{rid}</d:href></d:resource-id></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>"
        )
    };
    let (port, server) = crate::sync::dav::test_server(15, move |method, path, body| {
        match (method, path) {
            ("OPTIONS", _) => ("200 OK", "DAV: 1, 2, 3, bind, calendar-access".into()),
            ("PROPFIND", "/home/a.ics") | ("PROPFIND", "/work/a.ics") => {
                ("207 Multi-Status", found(path, "urn:uuid:res-a"))
            }
            // A copy of its own in each, by the same UID.
            ("PROPFIND", "/home/c.ics") => ("207 Multi-Status", found(path, "urn:uuid:res-c1")),
            ("PROPFIND", "/work/c.ics") => ("207 Multi-Status", found(path, "urn:uuid:res-c2")),
            ("DELETE", "/home/c.ics") => ("204 No Content", String::new()),
            ("BIND", "/work/") => {
                assert!(body.contains("<d:segment>a.ics</d:segment>"), "{body}");
                assert!(body.contains("/home/a.ics</d:href>"), "{body}");
                ("201 Created", String::new())
            }
            ("UNBIND", "/work/") => {
                assert!(body.contains("<d:segment>a.ics</d:segment>"), "{body}");
                ("200 OK", String::new())
            }
            ("DELETE", "/home/a.ics") | ("DELETE", "/work/a.ics") => {
                ("204 No Content", String::new())
            }
            _ => ("404 Not Found", String::new()),
        }
    });
    let base = format!("http://127.0.0.1:{port}");
    let (b, path) = backend(&base)?;
    let work = format!("{base}/work/");
    let choices = b.event_bind_choices("a");
    assert_eq!(
        choices
            .iter()
            .map(|c| (c.name.as_str(), c.bound))
            .collect::<Vec<_>>(),
        [("Work", false)]
    );
    let bound = b.bind_event("a", &work)?;
    assert_eq!(bound.href, format!("{work}a.ics"));
    assert_eq!(bound.etag, "\"1\"");
    assert!(b.event_bind_choices("a")[0].bound);
    assert_eq!(b.calendar_events().len(), 2);
    // Shown once, though in both calendars.
    assert_eq!(b.agenda(1_799_990_000, 1_800_010_000).len(), 1);
    // Already there: nothing asked.
    b.bind_event("a", &work)?;
    // Another server's calendar can't hold it.
    assert!(b.bind_event("a", "https://elsewhere.example/cal/").is_err());
    b.unbind_event("a", &work)?;
    assert_eq!(b.calendar_events().len(), 1);
    assert!(
        b.unbind_event("a", &format!("{base}/home/")).is_err(),
        "its last calendar is left to deleting it"
    );
    b.bind_event("a", &work)?;
    b.delete_event("a")?;
    assert!(b.calendar_events().is_empty());
    // Separate copies: deleting one leaves the other, and neither is
    // taken out of its calendar as a binding.
    let copy = |calendar: &str| Stored {
        event: Event {
            uid: "c".into(),
            summary: "Copy".into(),
            start: 1_800_000_000,
            end: 1_800_003_600,
            ..Default::default()
        },
        calendar: format!("{base}/{calendar}/"),
        href: format!("{base}/{calendar}/c.ics"),
        etag: format!("\"{calendar}\""),
        ..Default::default()
    };
    b.save_events(vec![copy("home"), copy("work")])?;
    b.delete_event("c")?;
    let left: Vec<String> = b.calendar_events().into_iter().map(|s| s.href).collect();
    assert_eq!(left, [format!("{base}/work/c.ics")]);
    let seen: Vec<String> = server
        .join()
        .unwrap()
        .iter()
        .map(|(m, p, _)| format!("{m} {p}"))
        .collect();
    assert_eq!(
        seen,
        [
            "BIND /work/",
            "PROPFIND /work/a.ics",
            // Taken out of Work: a binding, by resource-id.
            "OPTIONS /work/a.ics",
            "PROPFIND /work/a.ics",
            "PROPFIND /home/a.ics",
            "UNBIND /work/",
            "BIND /work/",
            "PROPFIND /work/a.ics",
            // Deleted: both bindings.
            "PROPFIND /home/a.ics",
            "PROPFIND /work/a.ics",
            "DELETE /home/a.ics",
            "DELETE /work/a.ics",
            "PROPFIND /home/c.ics",
            "PROPFIND /work/c.ics",
            "DELETE /home/c.ics",
        ]
    );
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// Locks are released when Picacho quits, and those a Picacho that
/// ended without releasing them left are released at the next launch.
#[test]
fn locks_left_behind_are_released() -> Result<()> {
    let (port, server) = crate::sync::dav::test_server(4, |method, path, body| {
        let lower = body.to_ascii_lowercase();
        match (method, path) {
            ("UNLOCK", "/home/a.ics") if lower.contains("lock-token: <urn:uuid:old>") => {
                ("204 No Content", String::new())
            }
            ("OPTIONS", "/home/") => ("200 OK", "DAV: 1, 2, calendar-access".into()),
            ("LOCK", "/home/a.ics") => ("200 OK", lock_answer("urn:uuid:new", 300)),
            ("UNLOCK", "/home/a.ics") if lower.contains("lock-token: <urn:uuid:new>") => {
                ("204 No Content", String::new())
            }
            _ => ("404 Not Found", String::new()),
        }
    });
    let base = format!("http://127.0.0.1:{port}");
    let (b, path) = backend(&base)?;
    let left = HeldLock {
        source: String::new(),
        contacts: false,
        href: format!("{base}/home/a.ics"),
        token: "urn:uuid:old".into(),
    };
    // A token unsafe in a header, kept by mistake, is never sent.
    let unsafe_token = HeldLock {
        token: "urn:a>b".into(),
        ..left.clone()
    };
    b.store
        .set_preference(HELD_LOCKS, &serde_json::to_string(&[left, unsafe_token])?)?;
    b.release_leftover_event_locks();
    assert!(b.kept_locks().is_empty());
    assert_eq!(
        b.begin_event_edit("a")?.lock,
        EditLock::Held { seconds: 300 }
    );
    assert_eq!(b.kept_locks().len(), 1, "kept in case Picacho ends");
    let b = Arc::new(b);
    b.release_event_locks();
    assert!(b.kept_locks().is_empty());
    assert!(b.held_lock(&EditItem::Event("a".into())).is_none());
    let seen: Vec<String> = server
        .join()
        .unwrap()
        .iter()
        .map(|(m, p, _)| format!("{m} {p}"))
        .collect();
    assert_eq!(
        seen,
        [
            "UNLOCK /home/a.ics",
            "OPTIONS /home/",
            "LOCK /home/a.ics",
            "UNLOCK /home/a.ics"
        ]
    );
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

#[test]
fn the_lock_owner_names_the_account() {
    assert_eq!(lock_owner("ana@example.org"), "Picacho (ana@example.org)");
    assert_eq!(lock_owner(""), "Picacho");
}

/// What a test server says of a resource's `resource-id` (RFC 5842 §3.1).
fn resource_id(path: &str, id: &str) -> String {
    format!(
        "<d:multistatus xmlns:d=\"DAV:\"><d:response><d:href>{path}</d:href><d:propstat><d:prop><d:getetag>\"1\"</d:getetag><d:resource-id><d:href>{id}</d:href></d:resource-id></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>"
    )
}

/// A task is locked while it's edited, shown in a second task list
/// (BIND), and copied to another (COPY) as an item of its own there.
#[test]
fn tasks_are_locked_bound_and_copied() -> Result<()> {
    let (port, server) = crate::sync::dav::test_server(6, |method, path, body| {
        match (method, path) {
            ("OPTIONS", _) => ("200 OK", "DAV: 1, 2, 3, bind, calendar-access".into()),
            ("LOCK", "/home/t.ics") => {
                assert!(body.contains("<d:owner>Picacho (ana)</d:owner>"), "{body}");
                ("200 OK", lock_answer("urn:uuid:task", 300))
            }
            ("BIND", "/work/") => ("201 Created", String::new()),
            ("PROPFIND", "/work/t.ics") => ("207 Multi-Status", resource_id(path, "urn:uuid:t")),
            ("COPY", "/home/t.ics") => {
                assert!(body.to_ascii_lowercase().contains("/later/t.ics"), "{body}");
                // The lock goes with requests to the task.
                assert!(body.contains("(<urn:uuid:task>)"), "{body}");
                ("201 Created", String::new())
            }
            ("UNLOCK", "/home/t.ics") => ("204 No Content", String::new()),
            _ => ("404 Not Found", String::new()),
        }
    });
    let base = format!("http://127.0.0.1:{port}");
    let (b, path) = backend(&base)?;
    let list = |name: &str| Calendar {
        href: format!("{base}/{name}/"),
        name: name.into(),
        writable: true,
        components: vec!["VTODO".into()],
        ..Default::default()
    };
    b.store.set_preference(
        "calendars",
        &serde_json::to_string(&[
            list("home"),
            list("work"),
            list("later"),
            // Events only: not offered.
            Calendar {
                components: vec!["VEVENT".into()],
                ..list("events")
            },
        ])?,
    )?;
    b.keep_tasks(vec![Stored {
        event: Event {
            uid: "t".into(),
            summary: "Taxes".into(),
            task: true,
            ..Default::default()
        },
        calendar: format!("{base}/home/"),
        href: format!("{base}/home/t.ics"),
        etag: "\"1\"".into(),
        ..Default::default()
    }])?;
    let task = EditItem::Task("t".into());
    assert_eq!(
        b.begin_item_edit(&task)?,
        EditSession {
            lock: EditLock::Held { seconds: 300 },
            binds: true,
            copies: true,
        }
    );
    let names = |b: &Backend| -> Vec<(String, bool)> {
        b.item_bind_choices(&task)
            .into_iter()
            .map(|c| (c.name, c.bound))
            .collect()
    };
    assert_eq!(
        names(&b),
        [("work".to_owned(), false), ("later".to_owned(), false)]
    );
    b.bind_item(&task, &format!("{base}/work/"))?;
    assert_eq!(
        names(&b),
        [("work".to_owned(), true), ("later".to_owned(), false)]
    );
    b.copy_item(&task, &format!("{base}/later/"))?;
    let listed: Vec<String> = b.calendar_tasks().into_iter().map(|t| t.href).collect();
    assert_eq!(listed.len(), 3, "{listed:?}");
    assert!(listed.contains(&format!("{base}/later/t.ics")));
    // In there already: not copied again.
    assert!(b.copy_item(&task, &format!("{base}/later/")).is_err());
    // A list that takes no tasks isn't one it can go to.
    assert!(b.bind_item(&task, &format!("{base}/events/")).is_err());
    b.end_item_edit(&task)?;
    assert!(b.held_lock(&task).is_none());
    let seen: Vec<String> = server
        .join()
        .unwrap()
        .iter()
        .map(|(m, p, _)| format!("{m} {p}"))
        .collect();
    assert_eq!(
        seen,
        [
            "OPTIONS /home/",
            "LOCK /home/t.ics",
            "BIND /work/",
            "PROPFIND /work/t.ics",
            "COPY /home/t.ics",
            "UNLOCK /home/t.ics",
        ]
    );
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// A note (journal entry) on a server notebook is locked while it's
/// edited and copied to another notebook of the same server; one not yet
/// written there isn't.
#[test]
fn notes_are_locked_and_copied_between_notebooks() -> Result<()> {
    use crate::manage::backend::journal::{Notebook, UserNote};
    use crate::manage::store::JournalState;
    let (port, server) = crate::sync::dav::test_server(4, |method, path, _| match (method, path) {
        ("OPTIONS", _) => ("200 OK", "DAV: 1, 2, calendar-access".into()),
        ("LOCK", "/diary/n.ics") => ("200 OK", lock_answer("urn:uuid:note", 300)),
        ("COPY", "/diary/n.ics") => ("201 Created", String::new()),
        ("UNLOCK", "/diary/n.ics") => ("204 No Content", String::new()),
        _ => ("404 Not Found", String::new()),
    });
    let base = format!("http://127.0.0.1:{port}");
    let (b, path) = backend(&base)?;
    let notebook = |name: &str| Notebook {
        id: format!("{base}/{name}/"),
        name: name.into(),
        writable: true,
        calendar: Some(Calendar {
            href: format!("{base}/{name}/"),
            name: name.into(),
            writable: true,
            components: vec!["VJOURNAL".into()],
            ..Default::default()
        }),
        ..Default::default()
    };
    for nb in [notebook("diary"), notebook("ideas")] {
        b.store
            .save_journal_notebook(&nb.id, "", &serde_json::to_string(&nb)?)?;
    }
    let diary = format!("{base}/diary/");
    let note = UserNote {
        notebook: diary.clone(),
        journal: crate::sync::caldav::Journal {
            uid: "n".into(),
            summary: "Trip".into(),
            ..Default::default()
        },
        href: format!("{base}/diary/n.ics"),
        etag: "\"1\"".into(),
        waiting: false,
    };
    b.store.save_journal_note(
        &diary,
        "n",
        1,
        JournalState::Clean,
        &serde_json::to_string(&note)?,
    )?;
    let item = EditItem::Note {
        notebook: diary.clone(),
        uid: "n".into(),
    };
    let session = b.begin_item_edit(&item)?;
    assert_eq!(session.lock, EditLock::Held { seconds: 300 });
    assert!(!session.binds && session.copies);
    let ideas = format!("{base}/ideas/");
    b.copy_item(&item, &ideas)?;
    let copied = b.user_note(&ideas, "n").unwrap();
    assert_eq!(copied.href, format!("{base}/ideas/n.ics"));
    assert_eq!(copied.journal.summary, "Trip");
    b.end_item_edit(&item)?;
    // Changed here and not yet written: nothing to lock or copy.
    b.store.save_journal_note(
        &diary,
        "w",
        1,
        JournalState::Dirty,
        &serde_json::to_string(&UserNote {
            journal: crate::sync::caldav::Journal {
                uid: "w".into(),
                ..Default::default()
            },
            ..note
        })?,
    )?;
    let waiting = EditItem::Note {
        notebook: diary,
        uid: "w".into(),
    };
    assert_eq!(b.begin_item_edit(&waiting)?, EditSession::NONE);
    assert!(b.copy_item(&waiting, &ideas).is_err());
    let seen = server.join().unwrap();
    assert_eq!(seen.len(), 4);
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// A contact is locked while it's edited, shown in a second address book
/// (BIND) and taken out of it again (UNBIND); a separate copy isn't a
/// binding, and isn't unbound.
#[test]
fn contacts_are_locked_bound_and_unbound() -> Result<()> {
    use crate::sync::carddav::{BookLimits, Card, Server as CardServer};
    let (port, server) =
        crate::sync::dav::test_server(10, |method, path, body| match (method, path) {
            ("OPTIONS", _) => ("200 OK", "DAV: 1, 2, 3, bind, addressbook".into()),
            ("LOCK", "/ab/home/bo.vcf") => ("200 OK", lock_answer("urn:uuid:card", 300)),
            ("BIND", "/ab/work/") => {
                assert!(body.contains("<d:segment>bo.vcf</d:segment>"), "{body}");
                ("201 Created", String::new())
            }
            ("PROPFIND", "/ab/work/bo.vcf") | ("PROPFIND", "/ab/home/bo.vcf") => {
                ("207 Multi-Status", resource_id(path, "urn:uuid:bo"))
            }
            ("PROPFIND", "/ab/work/cy.vcf") => {
                ("207 Multi-Status", resource_id(path, "urn:uuid:c2"))
            }
            ("PROPFIND", "/ab/home/cy.vcf") => {
                ("207 Multi-Status", resource_id(path, "urn:uuid:c1"))
            }
            ("UNBIND", "/ab/work/") => ("200 OK", String::new()),
            ("UNLOCK", "/ab/home/bo.vcf") => ("204 No Content", String::new()),
            _ => ("404 Not Found", String::new()),
        });
    let base = format!("http://127.0.0.1:{port}");
    let (b, path) = backend(&base)?;
    let book = |name: &str| {
        (
            format!("{base}/ab/{name}/"),
            BookLimits {
                name: name.into(),
                writable: true,
                ..Default::default()
            },
        )
    };
    b.keep_contacts_server(&CardServer {
        url: base.clone(),
        user: "ana".into(),
        book: format!("{base}/ab/home/"),
        books: [book("home"), book("work")].into_iter().collect(),
        ..Default::default()
    })?;
    let card = |uid: &str, book: &str| Card {
        uid: uid.into(),
        name: uid.into(),
        href: format!("{base}/ab/{book}/{uid}.vcf"),
        etag: format!("\"{book}\""),
        ..Default::default()
    };
    b.keep_contacts(&[card("bo", "home"), card("cy", "home"), card("cy", "work")])?;
    let bo = EditItem::Card("bo".into());
    assert_eq!(
        b.begin_item_edit(&bo)?,
        EditSession {
            lock: EditLock::Held { seconds: 300 },
            binds: true,
            copies: true,
        }
    );
    let work = format!("{base}/ab/work/");
    b.bind_item(&bo, &work)?;
    assert!(b.item_bind_choices(&bo)[0].bound);
    assert_eq!(b.contacts().iter().filter(|c| c.uid == "bo").count(), 2);
    b.unbind_item(&bo, &work)?;
    assert_eq!(b.contacts().iter().filter(|c| c.uid == "bo").count(), 1);
    // Cy's two are copies, each its own: neither is unbound.
    let err = b
        .unbind_item(&EditItem::Card("cy".into()), &work)
        .unwrap_err();
    assert!(err.to_string().contains("only place"), "{err}");
    b.end_item_edit(&bo)?;
    let seen: Vec<String> = server
        .join()
        .unwrap()
        .iter()
        .map(|(m, p, _)| format!("{m} {p}"))
        .collect();
    assert_eq!(
        seen,
        [
            "OPTIONS /ab/home/",
            "LOCK /ab/home/bo.vcf",
            "BIND /ab/work/",
            "PROPFIND /ab/work/bo.vcf",
            "PROPFIND /ab/work/bo.vcf",
            "PROPFIND /ab/home/bo.vcf",
            "UNBIND /ab/work/",
            "PROPFIND /ab/work/cy.vcf",
            "PROPFIND /ab/home/cy.vcf",
            "UNLOCK /ab/home/bo.vcf",
        ]
    );
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}
