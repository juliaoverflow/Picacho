// The Notes view's backend: notebooks on this computer, and one on a
// loopback CalDAV server keeping journal entries (VJOURNAL), with notes
// written there after they're changed here, conflicts kept, and only the
// server's changes read.
use super::*;
use std::sync::Mutex as M;

fn backend() -> Result<(Backend, std::path::PathBuf)> {
    let path = std::env::temp_dir().join(format!("picacho-journal-{}", uuid::Uuid::new_v4()));
    let mut b = Backend::new(Arc::new(Store::open(&path)?));
    b.test_secret = Some(Secret {
        password: "secret".into(),
        ..Default::default()
    });
    Ok((b, path))
}

#[test]
fn notes_on_this_computer_are_written_moved_and_deleted() -> Result<()> {
    let (b, _path) = backend()?;
    // "Notes" is always there, and where new notes go.
    let books = b.notebooks();
    assert_eq!(books.len(), 1);
    assert_eq!(books[0].id, DEFAULT_LOCAL);
    assert_eq!(b.default_notebook(), DEFAULT_LOCAL);
    assert!(b.add_user_note(&NoteDraft::default()).is_err());
    let note = b.add_user_note(&NoteDraft {
        title: "  Ideas ".into(),
        body: "One\r\nTwo\u{7}".into(),
        tags: vec!["#Home".into(), "home".into(), " ".into(), "work".into()],
        ..Default::default()
    })?;
    assert_eq!(note.notebook, DEFAULT_LOCAL);
    assert_eq!(note.journal.summary, "Ideas");
    assert_eq!(note.journal.description, "One\nTwo");
    assert_eq!(note.journal.categories, ["Home", "work"]);
    assert!(!note.waiting, "nothing to write anywhere");
    // A second notebook; the note moved to it.
    let other = b.create_notebook(LOCAL_SOURCE, " Journal ")?;
    assert_eq!(other.name, "Journal");
    assert!(b.create_notebook(LOCAL_SOURCE, " ").is_err());
    assert!(b.create_notebook("nowhere", "X").is_err());
    let moved = b.edit_user_note(
        DEFAULT_LOCAL,
        note.uid(),
        &NoteDraft {
            title: "Ideas".into(),
            body: "Three".into(),
            notebook: other.id.clone(),
            ..Default::default()
        },
    )?;
    assert_eq!(moved.notebook, other.id);
    assert_eq!(moved.journal.sequence, 1);
    assert!(b.user_note(DEFAULT_LOCAL, note.uid()).is_none());
    assert_eq!(b.user_notes(Some(&other.id)).len(), 1);
    assert_eq!(b.user_notes(None).len(), 1);
    let text = b.user_notes(None)[0].search_text();
    assert!(has_words(&text, "three IDEAS"));
    assert!(!has_words(&text, "four"));
    // The default notebook, renamed and deleted ones.
    b.set_default_notebook(&other.id)?;
    assert_eq!(b.default_notebook(), other.id);
    b.rename_notebook(&other.id, "Diary")?;
    assert_eq!(b.notebook(&other.id).unwrap().name, "Diary");
    assert!(b.delete_notebook(DEFAULT_LOCAL).is_err());
    b.delete_notebook(&other.id)?;
    assert_eq!(b.default_notebook(), DEFAULT_LOCAL);
    assert!(b.user_notes(None).is_empty());
    // Deleted at once on this computer.
    let n = b.add_user_note(&NoteDraft {
        body: "Just text, no title\nsecond line".into(),
        ..Default::default()
    })?;
    assert_eq!(n.title(), "Just text, no title");
    b.delete_user_note(DEFAULT_LOCAL, n.uid())?;
    assert!(b.store.journal_note(DEFAULT_LOCAL, n.uid()).is_none());
    // Too long.
    assert!(
        b.add_user_note(&NoteDraft {
            body: "a".repeat(MAX_BODY + 1),
            ..Default::default()
        })
        .is_err()
    );
    Ok(())
}

#[test]
fn a_note_from_an_email_links_back_to_it() {
    let m = Mail {
        subject: "Invoice 42".into(),
        from: "Bo <bo@example.com>".into(),
        message_id: "<i42@example.com>".into(),
        date: 1_800_000_000,
        ..Default::default()
    };
    let d = NoteDraft::from_mail(&m, Some("  Pay by Friday "));
    assert_eq!(d.title, "Invoice 42");
    assert!(d.body.starts_with("Pay by Friday\n\n"));
    assert!(d.body.contains("Bo <bo@example.com>"));
    assert_eq!(d.url, "mid:i42@example.com");
}

/// A CalDAV server keeping one notebook's entries as they're written.
struct Journals {
    /// href → (etag, data).
    kept: Vec<(String, String, String)>,
    /// Requests answered, as the test server counts them (its ETags).
    count: usize,
}

#[test]
fn a_notebook_on_a_caldav_server_is_written_after_changes_here() -> Result<()> {
    let state = Arc::new(M::new(Journals {
        kept: vec![(
            "/cal/ana/journal/j1.ics".into(),
            "\"x1\"".into(),
            "BEGIN:VCALENDAR\nBEGIN:VJOURNAL\nUID:j1\nSUMMARY:Ideas\nDESCRIPTION:One\nX-OTHER:kept\nEND:VJOURNAL\nEND:VCALENDAR\n".into(),
        )],
        count: 0,
    }));
    let s = state.clone();
    let (port, server) = crate::sync::dav::test_server(25, move |method, path, body| {
        let mut st = s.lock().unwrap();
        let n = st.count;
        st.count += 1;
        match (method, path) {
            ("PROPFIND", "/") | ("PROPFIND", "/.well-known/caldav") => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\"><d:response><d:href>/p/ana/</d:href><d:propstat><d:prop><d:current-user-principal><d:href>/p/ana/</d:href></d:current-user-principal></d:prop></d:propstat></d:response></d:multistatus>".into()),
            ("PROPFIND", "/p/ana/") => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:response><d:href>/p/ana/</d:href><d:propstat><d:prop><c:calendar-home-set><d:href>/cal/ana/</d:href></c:calendar-home-set></d:prop></d:propstat></d:response></d:multistatus>".into()),
            ("PROPFIND", "/cal/ana/") => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:response><d:href>/cal/ana/journal/</d:href><d:propstat><d:prop><d:resourcetype><d:collection/><c:calendar/></d:resourcetype><d:displayname>Journal</d:displayname><c:supported-calendar-component-set><c:comp name=\"VJOURNAL\"/></c:supported-calendar-component-set><d:current-user-privilege-set><d:privilege><d:write/></d:privilege></d:current-user-privilege-set></d:prop></d:propstat></d:response></d:multistatus>".into()),
            ("REPORT", "/cal/ana/journal/") => {
                let mut out = String::from("<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\">");
                for (href, etag, data) in &st.kept {
                    out.push_str(&format!("<d:response><d:href>{href}</d:href><d:propstat><d:prop><d:getetag>{etag}</d:getetag><c:calendar-data>{}</c:calendar-data></d:prop></d:propstat></d:response>", data.replace('&', "&amp;").replace('<', "&lt;")));
                }
                out.push_str("</d:multistatus>");
                ("207 Multi-Status", out)
            }
            ("PUT", p) if p.starts_with("/cal/ana/journal/") => {
                // The note changed on another computer meanwhile.
                if body.contains("SUMMARY:Changed both places") && p.ends_with("j1.ics") {
                    return ("412 Precondition Failed", String::new());
                }
                let etag = format!("\"e-{n}\"");
                st.kept.retain(|(h, _, _)| h != p);
                st.kept.push((p.to_owned(), etag, body.to_owned()));
                ("204 No Content", String::new())
            }
            ("DELETE", p) => {
                st.kept.retain(|(h, _, _)| h != p);
                ("204 No Content", String::new())
            }
            _ => ("404 Not Found", String::new()),
        }
    });
    let (b, _path) = backend()?;
    b.in_calendar_source("", || {
        b.keep_calendar_server(&caldav::Server {
            url: format!("http://127.0.0.1:{port}"),
            user: "ana".into(),
            ..Default::default()
        })
    })?;
    assert_eq!(b.notebook_sources().len(), 2);
    // Read: the server's notebook and its note (4 + 1 requests).
    assert_eq!(b.sync_notes()?, 1);
    let journal = b
        .notebooks()
        .into_iter()
        .find(|nb| !nb.local())
        .expect("the server's notebook");
    assert_eq!(journal.name, "Journal");
    assert!(journal.writable);
    let notes = b.user_notes(Some(&journal.id));
    assert_eq!(notes[0].title(), "Ideas");
    // Changed here: waiting, then written (4 + PUT + REPORT), keeping
    // what another app put in it.
    let edited = b.edit_user_note(
        &journal.id,
        "j1",
        &NoteDraft {
            title: "Ideas, edited".into(),
            body: "Two".into(),
            ..Default::default()
        },
    )?;
    assert!(edited.waiting);
    let new = b.add_user_note(&NoteDraft {
        title: "New here".into(),
        notebook: journal.id.clone(),
        ..Default::default()
    })?;
    // 4 + PUT + PUT + REPORT.
    assert_eq!(b.sync_notes()?, 2);
    {
        let st = state.lock().unwrap();
        let j1 = &st
            .kept
            .iter()
            .find(|(h, _, _)| h.ends_with("j1.ics"))
            .unwrap()
            .2;
        assert!(j1.contains("X-OTHER:kept"), "{j1}");
        assert!(j1.contains("SUMMARY:Ideas\\, edited"), "{j1}");
        assert_eq!(st.kept.len(), 2);
    }
    let j1 = b.user_note(&journal.id, "j1").unwrap();
    assert!(!j1.waiting);
    assert!(j1.etag.starts_with("\"e-"), "{}", j1.etag);
    // A change refused for another made there meanwhile: the server's
    // stays, this one is kept as a note of its own (4 + PUT 412 + PUT copy
    // + REPORT).
    b.edit_user_note(
        &journal.id,
        "j1",
        &NoteDraft {
            title: "Changed both places".into(),
            ..Default::default()
        },
    )?;
    assert_eq!(b.sync_notes()?, 3);
    let titles: Vec<String> = b
        .user_notes(Some(&journal.id))
        .iter()
        .map(UserNote::title)
        .collect();
    assert!(titles.iter().any(|t| t == "Ideas, edited"), "{titles:?}");
    assert!(
        titles
            .iter()
            .any(|t| t.contains("Changed both places") && t != "Changed both places"),
        "{titles:?}"
    );
    assert!(b.user_notes(None).iter().all(|n| !n.waiting));
    // Deleted here, then there (4 + DELETE + REPORT).
    b.delete_user_note(&journal.id, new.uid())?;
    assert!(b.user_note(&journal.id, new.uid()).is_none());
    assert_eq!(b.sync_notes()?, 2);
    assert!(b.store.journal_note(&journal.id, new.uid()).is_none());
    let seen: Vec<String> = server
        .join()
        .unwrap()
        .iter()
        .map(|(m, p, _)| format!("{m} {p}"))
        .collect();
    assert_eq!(seen.iter().filter(|s| s.starts_with("PUT")).count(), 4);
    assert_eq!(seen.iter().filter(|s| s.starts_with("DELETE")).count(), 1);
    Ok(())
}

#[test]
fn notebooks_of_servers_no_longer_set_up_go() -> Result<()> {
    let (b, _path) = backend()?;
    b.store.save_journal_notebook(
        "https://gone.example/cal/j/",
        "old-source",
        &serde_json::to_string(&Notebook {
            id: "https://gone.example/cal/j/".into(),
            name: "Gone".into(),
            source: "old-source".into(),
            writable: true,
            ..Default::default()
        })?,
    )?;
    b.store.save_journal_note(
        "https://gone.example/cal/j/",
        "u",
        1,
        JournalState::Clean,
        "{}",
    )?;
    assert_eq!(b.notebooks().len(), 1, "not listed");
    assert!(b.user_notes(None).is_empty());
    assert_eq!(b.sync_notes()?, 0);
    assert!(
        b.store
            .journal_notes_all("https://gone.example/cal/j/")
            .is_empty()
    );
    Ok(())
}
