// The Notes view's backend: notebooks on this computer, and one on a
// loopback CalDAV server keeping journal entries (VJOURNAL), with notes
// written there after they're changed here, conflicts kept, and only the
// server's changes read.
use super::*;
use std::sync::Mutex as M;

fn backend() -> Result<(Backend, std::path::PathBuf)> {
    let path = crate::sys::temp_dir().join(format!("picacho-journal-{}", uuid::Uuid::new_v4()));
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

/// Two computers' notebooks on this computer, exchanged as Settings Sync
/// does (`share`): merged both ways, changes and removals following, a
/// notebook removed on one while a note was added to it on the other
/// kept with that note, and nothing removed here since brought back.
#[test]
fn notebooks_on_this_computer_are_shared_between_computers() -> Result<()> {
    use crate::manage::backend::shared::now_ms;
    let (a, _pa) = backend()?;
    let (b, _pb) = backend()?;
    // Until both hold the list merged, nothing more to share: at most a
    // round more, for a notebook kept for a note added to it.
    let exchange = || -> Result<()> {
        for _ in 0..3 {
            let merged = a.shared_notebooks().merge(b.shared_notebooks(), now_ms());
            a.take_shared_notebooks(&merged)?;
            b.take_shared_notebooks(&merged)?;
            if a.shared_notebooks() == merged && b.shared_notebooks() == merged {
                return Ok(());
            }
        }
        anyhow::bail!("never the same on both")
    };
    let titles = |x: &Backend, nb: Option<&str>| {
        let mut t: Vec<String> = x.user_notes(nb).iter().map(|n| n.title()).collect();
        t.sort();
        t
    };
    let diary = a.create_notebook(LOCAL_SOURCE, "Diary")?;
    let monday = a.add_user_note(&NoteDraft {
        title: "Monday".into(),
        notebook: diary.id.clone(),
        ..Default::default()
    })?;
    let ideas = a.add_user_note(&NoteDraft {
        title: "Ideas".into(),
        ..Default::default()
    })?;
    b.add_user_note(&NoteDraft {
        title: "Shopping".into(),
        ..Default::default()
    })?;
    // Shared sealed, never merged when unreadable.
    let mut bad = a.shared_notebooks();
    bad.entries[0].name = Some("Two\nlines".into());
    assert!(a.take_shared_notebooks(&bad).is_err());
    exchange()?;
    assert_eq!(titles(&b, None), ["Ideas", "Monday", "Shopping"]);
    assert_eq!(b.notebook(&diary.id).unwrap().name, "Diary");
    assert_eq!(titles(&a, Some(DEFAULT_LOCAL)), ["Ideas", "Shopping"]);

    // Changed on one, deleted and renamed on the other.
    crate::sys::thread::sleep(std::time::Duration::from_millis(1100));
    b.edit_user_note(
        &diary.id,
        monday.uid(),
        &NoteDraft {
            title: "Monday".into(),
            body: "Rain".into(),
            ..Default::default()
        },
    )?;
    a.delete_user_note(DEFAULT_LOCAL, ideas.uid())?;
    a.rename_notebook(&diary.id, "Journal")?;
    exchange()?;
    assert_eq!(titles(&b, None), ["Monday", "Shopping"]);
    assert_eq!(
        a.user_note(&diary.id, monday.uid())
            .unwrap()
            .journal
            .description,
        "Rain"
    );
    assert_eq!(b.notebook(&diary.id).unwrap().name, "Journal");

    // Removed on one while a note was added on the other: kept, with it.
    b.delete_notebook(&diary.id)?;
    a.add_user_note(&NoteDraft {
        title: "Tuesday".into(),
        notebook: diary.id.clone(),
        ..Default::default()
    })?;
    exchange()?;
    assert_eq!(titles(&a, Some(&diary.id)), ["Tuesday"]);
    assert_eq!(titles(&b, Some(&diary.id)), ["Tuesday"]);
    assert_eq!(b.notebook(&diary.id).unwrap().name, "Journal");
    // Removed with no note left: gone on both.
    let tuesday = a.user_notes(Some(&diary.id)).remove(0);
    b.delete_notebook(&diary.id)?;
    exchange()?;
    assert!(a.notebook(&diary.id).is_none());
    assert!(a.user_note(&diary.id, tuesday.uid()).is_none());

    // Deleted here after the list was read: not brought back.
    let list = a.shared_notebooks();
    let shopping = a.user_notes(None).remove(0);
    a.delete_user_note(DEFAULT_LOCAL, shopping.uid())?;
    a.take_shared_notebooks(&list.merge(b.shared_notebooks(), now_ms()))?;
    assert!(a.user_notes(None).is_empty());
    exchange()?;
    assert!(b.user_notes(None).is_empty());
    Ok(())
}

/// One note changed on two computers within the same second (as LAST-
/// MODIFIED counts): each keeps the same one, whichever shares first.
#[test]
fn a_note_changed_on_two_computers_in_one_second_ends_the_same_on_both() -> Result<()> {
    use crate::manage::backend::shared::now_ms;
    let (a, _pa) = backend()?;
    let (b, _pb) = backend()?;
    let note = a.add_user_note(&NoteDraft {
        title: "Plan".into(),
        ..Default::default()
    })?;
    b.take_shared_notebooks(&a.shared_notebooks())?;
    // Each changes it, stamped with the same second.
    let at = note.journal.modified + 5;
    for (x, text) in [(&a, "From A"), (&b, "From B")] {
        let mut n = x.user_note(DEFAULT_LOCAL, note.uid()).unwrap();
        n.journal.description = text.into();
        n.journal.modified = at;
        x.store.save_journal_note(
            DEFAULT_LOCAL,
            note.uid(),
            at,
            JournalState::Clean,
            &serde_json::to_string(&n)?,
        )?;
    }
    // Through a server, as `shared` does: A writes its list there, B
    // merges into its own and writes that, then A merges again.
    let server = a.shared_notebooks();
    let server = b.shared_notebooks().merge(server, now_ms());
    b.take_shared_notebooks(&server)?;
    let server = a.shared_notebooks().merge(server, now_ms());
    a.take_shared_notebooks(&server)?;
    let text = |x: &Backend| {
        x.user_note(DEFAULT_LOCAL, note.uid())
            .unwrap()
            .journal
            .description
    };
    assert_eq!(text(&a), text(&b));
    assert_eq!(a.shared_notebooks(), b.shared_notebooks());
    Ok(())
}

/// Notes past what fits deflated stay on this computer, the oldest ones,
/// and are counted for Settings.
#[test]
fn notes_past_what_fits_stay_here_and_are_counted() -> Result<()> {
    use flate2::{Compression, write::DeflateEncoder};
    use std::io::Write as _;
    let (b, _p) = backend()?;
    let small = b.add_user_note(&NoteDraft {
        title: "Small".into(),
        ..Default::default()
    })?;
    assert_eq!(b.shared_notebooks_left_out(), 0);
    // Older than the rest (all made within a second or so).
    let mut older = small.clone();
    older.journal.created -= 100;
    older.journal.modified -= 100;
    b.store.save_journal_note(
        DEFAULT_LOCAL,
        small.uid(),
        older.changed(),
        JournalState::Clean,
        &serde_json::to_string(&older)?,
    )?;
    // Text that hardly compresses: 24 notes of 240 KB.
    let mut x: u64 = 0x2545_f491_4f6c_dd1d;
    let alphabet = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 ,.";
    for i in 0..24 {
        let body: String = (0..240 * 1024)
            .map(|_| {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                alphabet[(x % alphabet.len() as u64) as usize] as char
            })
            .collect();
        b.add_user_note(&NoteDraft {
            title: format!("Big {i}"),
            body,
            ..Default::default()
        })?;
    }
    let left_out = b.shared_notebooks_left_out();
    let list = b.shared_notebooks();
    let shared = list.entries.len();
    assert!(
        left_out > 0 && shared > 1,
        "{left_out} left out, {shared} shared"
    );
    assert_eq!(shared + left_out, 25);
    // The oldest go first: the first note made is left out.
    assert!(!list.entries.iter().any(|e| e.key.ends_with(small.uid())));
    // As sealed: deflated, inside the bound.
    let mut deflate = DeflateEncoder::new(Vec::new(), Compression::default());
    deflate.write_all(serde_json::to_string(&list)?.as_bytes())?;
    let packed = deflate.finish()?.len() as u64;
    assert!(packed <= share::MOST_PACKED, "{packed}");
    Ok(())
}

/// A repeating entry (another journal app's): its entries are listed,
/// and one is given text of its own, the rest of the note as it was.
#[test]
fn a_repeating_notes_entries_are_written_one_at_a_time() -> Result<()> {
    let (b, path) = backend()?;
    let text = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VJOURNAL\r\nUID:standup\r\nDTSTART;VALUE=DATE:20261102\r\nRRULE:FREQ=DAILY;COUNT=5\r\nSUMMARY:Standup\r\nDESCRIPTION:Notes\r\nEND:VJOURNAL\r\nEND:VCALENDAR\r\n";
    let j = caldav::parse_journal(text).unwrap();
    let note = b.put_note_entry(DEFAULT_LOCAL, j)?;
    let now = chrono::NaiveDate::from_ymd_opt(2026, 11, 20)
        .unwrap()
        .and_hms_opt(0, 0, 0)
        .unwrap()
        .and_utc()
        .timestamp();
    let (rule, entries) = Backend::note_entries(&note, now).unwrap();
    assert_eq!(rule, "FREQ=DAILY;COUNT=5");
    assert_eq!(entries.len(), 5);
    let third = entries[2].at;
    let written = b.edit_note_entry(
        DEFAULT_LOCAL,
        "standup",
        third,
        &NoteDraft {
            title: "Wednesday".into(),
            body: "Release".into(),
            ..Default::default()
        },
    )?;
    let (_, entries) = Backend::note_entries(&written, now).unwrap();
    assert_eq!(entries[2].summary, "Wednesday");
    assert_eq!(entries[2].description, "Release");
    assert!(entries[2].changed);
    assert_eq!(entries[1].summary, "Standup");
    let kept = b.user_note(DEFAULT_LOCAL, "standup").unwrap();
    assert_eq!(kept.journal.summary, "Standup");
    // An entry the note doesn't have is refused; so is one of a note
    // that doesn't repeat.
    let plain = b.add_user_note(&NoteDraft {
        title: "Plain".into(),
        ..Default::default()
    })?;
    assert!(Backend::note_entries(&plain, now).is_none());
    assert!(
        b.edit_note_entry(
            DEFAULT_LOCAL,
            plain.uid(),
            third,
            &NoteDraft {
                title: "x".into(),
                ..Default::default()
            }
        )
        .is_err()
    );
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// A series of entries (draft-ietf-calext-icalendar-series) gets its
/// next members as notes of their own, and its master's LAST-SERIES-ID
/// moves on; done again, nothing is made twice.
#[test]
fn a_series_of_entries_gets_its_next_members() -> Result<()> {
    use crate::sync::ical::series;
    let (b, path) = backend()?;
    let day = chrono::Utc::now().date_naive();
    let text = format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VJOURNAL\r\nUID:diary\r\nSERIES-UID:s-diary\r\nDTSTART;VALUE=DATE:{}\r\nSRULE;LOOKAHEAD-COUNT=3:FREQ=DAILY\r\nSUMMARY:Diary\r\nEND:VJOURNAL\r\nEND:VCALENDAR\r\n",
        (day - chrono::Days::new(1)).format("%Y%m%d")
    );
    b.put_note_entry(DEFAULT_LOCAL, caldav::parse_journal(&text).unwrap())?;
    let nb = b.notebook(DEFAULT_LOCAL).unwrap();
    b.extend_journal_series(&nb)?;
    let notes = b.user_notes(Some(DEFAULT_LOCAL));
    let members: Vec<&UserNote> = notes
        .iter()
        .filter(|n| {
            series::first_component(&n.journal.source)
                .and_then(|c| series::member_in(&c))
                .is_some_and(|m| m.master == "diary")
        })
        .collect();
    // Today's (begun already) and three ahead.
    assert_eq!(members.len(), 4);
    assert!(members.iter().all(|m| m.journal.summary == "Diary"));
    let master = notes.iter().find(|n| n.uid() == "diary").unwrap();
    let last = series::first_component(&master.journal.source)
        .and_then(|c| series::master_in(&c))
        .and_then(|s| s.last);
    assert!(last.is_some());
    b.extend_journal_series(&nb)?;
    assert_eq!(b.user_notes(Some(DEFAULT_LOCAL)).len(), notes.len());
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}
