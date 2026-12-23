// The CalDAV/CardDAV server end to end: settings off by default, apps and
// their passwords, collections served one by one, contacts and notes on
// this computer read and written by an app over loopback, sync tokens, a
// read-only app, revoking.
use super::*;
use crate::manage::vault::MemoryKeys;
use crate::sync::dav_server::http::Gate;
use std::io::{Read, Write};

fn backend() -> Result<(Arc<Backend>, std::path::PathBuf)> {
    let path = crate::sys::temp_dir().join(format!("picacho-dav-server-{}", uuid::Uuid::new_v4()));
    let store = Store::open_with_keys(&path, Arc::new(MemoryKeys::default()))?;
    Ok((Arc::new(Backend::new(Arc::new(store))), path))
}

/// One request over a connection of its own: status, headers, body.
fn http(
    port: u16,
    auth: &str,
    method: &str,
    path: &str,
    headers: &str,
    body: &str,
) -> (u16, String, String) {
    let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
    let request = format!(
        "{method} {path} HTTP/1.1\r\nHost: localhost:{port}\r\nAuthorization: Basic {auth}\r\n{headers}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    s.write_all(request.as_bytes()).unwrap();
    let mut out = String::new();
    s.read_to_string(&mut out).unwrap();
    let (head, body) = out.split_once("\r\n\r\n").unwrap_or((&out, ""));
    let status = head
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    (status, head.to_owned(), body.to_owned())
}

fn basic(user: &str, password: &str) -> String {
    base64::Engine::encode(
        &base64::engine::general_purpose::STANDARD,
        format!("{user}:{password}"),
    )
}

const CARD: &str = "BEGIN:VCARD\r\nVERSION:4.0\r\nUID:amy-1\r\nFN:Amy Adams\r\nEMAIL:amy@example.org\r\nX-OTHER-APP:kept\r\nEND:VCARD\r\n";
const NOTE: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Other//EN\r\nBEGIN:VJOURNAL\r\nUID:note-1\r\nSUMMARY:Ideas\r\nDESCRIPTION:A garden\r\nX-OTHER-APP:kept\r\nEND:VJOURNAL\r\nEND:VCALENDAR\r\n";

#[test]
fn everything_is_off_until_chosen() -> Result<()> {
    let (b, path) = backend()?;
    let s = b.dav_settings();
    assert!(!s.enabled && s.served.is_empty() && s.apps.is_empty());
    // No app without the server on.
    assert!(b.add_dav_app("Thunderbird", false, Vec::new()).is_err());
    b.set_dav_enabled(true)?;
    let port = b.dav_settings().port;
    assert!(PORTS.contains(&port));
    assert!(b.set_dav_port(80).is_err());
    let (app, password) = b.add_dav_app("Thunderbird 128", false, Vec::new())?;
    assert_eq!(app.user, "thunderbird128");
    assert_eq!(password.len(), 24);
    assert!(!b.store.preference(PREFERENCE).unwrap().contains(&password));
    let (second, _) = b.add_dav_app("Thunderbird 128", false, Vec::new())?;
    assert_eq!(second.user, "thunderbird1282");

    let doors = Doors::new(b.clone());
    assert!(doors.open(&app.user, "guess").is_none());
    let repo = doors
        .open(&app.user, &password)
        .expect("its password opens it");
    // Nothing is served until chosen.
    assert!(repo.collections()?.is_empty());
    assert!(b.set_dav_served("nope", true).is_err());

    // Off: every app is revoked; on again, none are back.
    b.set_dav_enabled(false)?;
    assert!(doors.open(&app.user, &password).is_none());
    b.set_dav_enabled(true)?;
    assert!(b.dav_settings().apps.is_empty());
    assert_eq!(b.dav_settings().port, port, "the port stays");
    assert!(doors.open(&app.user, &password).is_none());

    // A policy forbids it.
    {
        let _policy = crate::manage::policy::testing::set(crate::manage::policy::Policy {
            disable_dav_server: true,
            ..Default::default()
        });
        b.set_dav_enabled(false)?;
        assert!(b.set_dav_enabled(true).is_err());
    }

    // The database opening only with a security key: neither apps nor the
    // phone's own apps are offered, and an app with a password is refused.
    b.set_dav_enabled(true)?;
    let (app, password) = b.add_dav_app("Evolution", false, Vec::new())?;
    assert!(doors.open(&app.user, &password).is_some());
    let wrapped = path.join(crate::manage::vault_keys::FILE);
    crate::sys::fs::write(&wrapped, b"{}")?;
    assert!(b.store_on_security_keys());
    assert!(doors.open(&app.user, &password).is_none());
    b.set_dav_enabled(false)?;
    assert!(b.set_dav_enabled(true).is_err());
    assert!(b.set_android_bridge(true).is_err());
    assert!(!b.android_bridge().enabled);
    crate::sys::fs::remove_file(&wrapped)?;
    b.set_dav_enabled(true)?;
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}

#[test]
fn apps_read_and_write_contacts_and_notes_on_this_computer() -> Result<()> {
    let (b, path) = backend()?;
    b.set_dav_enabled(true)?;
    let offered = b.dav_offered();
    let book = offered
        .iter()
        .find(|o| o.holds == Holds::Contacts)
        .expect("contacts on this computer")
        .clone();
    let notes = offered
        .iter()
        .find(|o| o.holds == Holds::Notes)
        .expect("Notes on this computer")
        .clone();
    assert!(!book.sealed && book.writable);
    b.set_dav_served(&book.id, true)?;
    b.set_dav_served(&notes.id, true)?;
    let (app, password) = b.add_dav_app("DAVx5", false, Vec::new())?;
    let auth = basic(&app.user, &password);

    let server = crate::sync::dav_server::http::serve(0, Arc::new(Doors::new(b.clone())))?;
    let port = server.port();

    // Discovery, as an app walks it.
    let (status, head, _) = http(
        port,
        &auth,
        "PROPFIND",
        "/.well-known/carddav",
        "Depth: 0\r\n",
        "",
    );
    assert_eq!(status, 207, "{head}");
    let (status, _, body) = http(
        port,
        &auth,
        "PROPFIND",
        "/dav/addressbooks/",
        "Depth: 1\r\n",
        "",
    );
    assert_eq!(status, 207);
    assert!(body.contains(&format!("/dav/addressbooks/{}/", book.id)));
    let (_, _, body) = http(
        port,
        &auth,
        "PROPFIND",
        "/dav/calendars/",
        "Depth: 1\r\n",
        "",
    );
    assert!(body.contains(&format!("/dav/calendars/{}/", notes.id)));

    // A card written by the app: in Picacho's contacts, what its app put
    // in it kept; read back under the name it gave.
    let card_path = format!("/dav/addressbooks/{}/amy.vcf", book.id);
    let (status, head, _) = http(port, &auth, "PUT", &card_path, "If-None-Match: *\r\n", CARD);
    assert_eq!(status, 201, "{head}");
    assert!(b.contacts().iter().any(|c| c.name == "Amy Adams"));
    let (status, head, body) = http(port, &auth, "GET", &card_path, "", "");
    assert_eq!(status, 200);
    assert!(body.contains("FN:Amy Adams") && body.contains("X-OTHER-APP:kept"));
    let etag = head
        .lines()
        .find_map(|l| {
            l.strip_prefix("etag: ")
                .or_else(|| l.strip_prefix("ETag: "))
        })
        .unwrap()
        .trim()
        .to_owned();
    // Again: the same ETag.
    let (_, head2, _) = http(port, &auth, "GET", &card_path, "", "");
    assert!(head2.contains(&etag));

    // A sync token, nothing changed, then a change made in Picacho.
    let sync = |token: &str| {
        http(
            port,
            &auth,
            "REPORT",
            &format!("/dav/addressbooks/{}/", book.id),
            "Depth: 0\r\n",
            &format!(
                r#"<d:sync-collection xmlns:d="DAV:"><d:sync-token>{token}</d:sync-token><d:prop><d:getetag/></d:prop></d:sync-collection>"#
            ),
        )
    };
    let (_, _, first) = sync("");
    assert!(first.contains("amy.vcf"));
    let token = first
        .split("<d:sync-token>")
        .nth(1)
        .unwrap()
        .split('<')
        .next()
        .unwrap()
        .to_owned();
    let (_, _, same) = sync(&token);
    assert!(!same.contains("amy.vcf"));
    b.save_contact(crate::sync::carddav::Card {
        uid: "bo-1".into(),
        name: "Bo Brown".into(),
        emails: vec!["bo@example.org".into()],
        ..Default::default()
    })?;
    let (_, _, changed) = sync(&token);
    assert!(changed.contains(".vcf") && !changed.contains("amy.vcf"));

    // A stale version isn't written over.
    let (status, _, _) = http(
        port,
        &auth,
        "PUT",
        &card_path,
        "If-Match: \"stale\"\r\n",
        CARD,
    );
    assert_eq!(status, 412);
    let edited = CARD.replace("Amy Adams", "Amy Adams-Lee");
    let (status, _, _) = http(
        port,
        &auth,
        "PUT",
        &card_path,
        &format!("If-Match: {etag}\r\n"),
        &edited,
    );
    assert_eq!(status, 204);
    assert!(b.contacts().iter().any(|c| c.name == "Amy Adams-Lee"));
    // Its UID under another name is refused.
    let (status, _, _) = http(
        port,
        &auth,
        "PUT",
        &format!("/dav/addressbooks/{}/copy.vcf", book.id),
        "",
        &edited,
    );
    assert_eq!(status, 403);

    // A note.
    let note_path = format!("/dav/calendars/{}/note-1.ics", notes.id);
    let (status, _, _) = http(port, &auth, "PUT", &note_path, "", NOTE);
    assert_eq!(status, 201);
    let kept = b.user_note(&notes.href, "note-1").expect("in Notes");
    assert_eq!(kept.journal.summary, "Ideas");
    let (_, _, body) = http(port, &auth, "GET", &note_path, "", "");
    assert!(body.contains("X-OTHER-APP:kept") && body.contains("SUMMARY:Ideas"));
    let multiget = format!(
        r#"<c:calendar-multiget xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav"><d:prop><d:getetag/><c:calendar-data/></d:prop><d:href>{note_path}</d:href></c:calendar-multiget>"#
    );
    let (status, _, body) = http(
        port,
        &auth,
        "REPORT",
        &format!("/dav/calendars/{}/", notes.id),
        "Depth: 1\r\n",
        &multiget,
    );
    assert_eq!(status, 207);
    assert!(body.contains("SUMMARY:Ideas"));
    let (status, _, _) = http(port, &auth, "DELETE", &note_path, "", "");
    assert_eq!(status, 204);
    assert!(b.user_note(&notes.href, "note-1").is_none());

    // A read-only app limited to the address book.
    let (reader, reader_password) = b.add_dav_app("Reader", true, vec![book.id.clone()])?;
    let reader_auth = basic(&reader.user, &reader_password);
    let (_, _, body) = http(
        port,
        &reader_auth,
        "PROPFIND",
        "/dav/calendars/",
        "Depth: 1\r\n",
        "",
    );
    assert!(!body.contains(&notes.id));
    let (status, _, _) = http(port, &reader_auth, "GET", &card_path, "", "");
    assert_eq!(status, 200);
    let (status, _, _) = http(port, &reader_auth, "DELETE", &card_path, "", "");
    assert_eq!(status, 403);

    // A collection no longer served disappears; an app revoked is refused.
    b.set_dav_served(&book.id, false)?;
    let (status, _, _) = http(port, &auth, "GET", &card_path, "", "");
    assert_eq!(status, 404);
    b.remove_dav_app(&app.id)?;
    let (status, _, _) = http(port, &auth, "PROPFIND", "/dav/", "Depth: 0\r\n", "");
    assert_eq!(status, 401);

    // Not refused while locked unless chosen: no lock here anyway.
    let doors = Doors::new(b.clone());
    assert!(doors.refusal().is_none());
    b.set_dav_refuse_locked(true)?;
    assert!(b.dav_settings().refuse_locked);
    drop(server);
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}

#[test]
fn calendar_text_is_the_same_however_often_it_is_read() {
    let text = "BEGIN:VEVENT\r\nUID:a\r\nDTSTAMP:20261209T101010Z\r\nLAST-MODIFIED:20261201T000000Z\r\nEND:VEVENT\r\n";
    let stable = stable_stamps(text, text);
    assert!(stable.contains("DTSTAMP:20261201T000000Z"));
    assert_eq!(
        stable,
        stable_stamps(&text.replace("101010", "111111"), text)
    );
    // A task's text is written anew each time it's read, both stamps at
    // that moment: they're the kept item's, or a fixed time without one.
    let kept = "BEGIN:VTODO\r\nUID:t\r\nLAST-MODIFIED:20261205T080000Z\r\nEND:VTODO\r\n";
    let read = |at: &str| {
        format!("BEGIN:VTODO\r\nDTSTAMP:{at}\r\nLAST-MODIFIED:{at}\r\nUID:t\r\nEND:VTODO\r\n")
    };
    let once = stable_stamps(&read("20261210T142327Z"), kept);
    assert_eq!(once, stable_stamps(&read("20261210T142328Z"), kept));
    assert!(once.contains("LAST-MODIFIED:20261205T080000Z"), "{once}");
    assert_eq!(
        stable_stamps(&read("20261210T142327Z"), ""),
        stable_stamps(&read("20261210T142328Z"), "")
    );
    assert_eq!(
        default_name("uid-1", Kind::Calendar),
        default_name("uid-1", Kind::Calendar)
    );
    assert!(default_name("uid-1", Kind::AddressBook).ends_with(".vcf"));
    assert!(same("abc", "abc") && !same("abc", "abd") && !same("abc", "ab"));
}

#[test]
fn sync_tokens_hold_across_restarts_and_apps_make_notebooks() -> Result<()> {
    use crate::sync::dav_server as dav;
    let (b, path) = backend()?;
    b.set_dav_enabled(true)?;
    let notes = b
        .dav_offered()
        .into_iter()
        .find(|o| o.holds == Holds::Notes)
        .unwrap();
    b.set_dav_served(&notes.id, true)?;
    let (app, password) = b.add_dav_app("jtx", false, vec![notes.id.clone()])?;
    let token = {
        let repo = Doors::new(b.clone()).open(&app.user, &password).unwrap();
        repo.sync_token(&notes.id)?
    };
    // Picacho starts again (a new server); a note is added meanwhile.
    b.add_user_note(&crate::manage::backend::journal::NoteDraft {
        title: "Later".into(),
        body: "Written while the app was away".into(),
        notebook: notes.href.clone(),
        ..Default::default()
    })?;
    let repo = Doors::new(b.clone()).open(&app.user, &password).unwrap();
    let changes = repo
        .changes(&notes.id, &token)?
        .expect("the token is still known");
    assert_eq!(changes.changed.len(), 1);
    assert!(changes.removed.is_empty());
    assert_ne!(changes.token, token);
    // Nothing since.
    let again = repo.changes(&notes.id, &changes.token)?.unwrap();
    assert!(again.changed.is_empty() && again.removed.is_empty());
    assert!(
        repo.changes(&notes.id, "urn:picacho:sync:other:1")?
            .is_none()
    );

    // The app makes a notebook where it asks: one on this computer, served
    // there, and seen by this app though it sees chosen collections alone.
    let mk = r#"<c:mkcalendar xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav"><d:set><d:prop><d:displayname>Diary</d:displayname><c:supported-calendar-component-set><c:comp name="VJOURNAL"/></c:supported-calendar-component-set></d:prop></d:set></c:mkcalendar>"#;
    let made = dav::handle(
        &*repo,
        &dav::Request {
            method: "MKCALENDAR".into(),
            path: "/dav/calendars/diary-1/".into(),
            body: mk.as_bytes().to_vec(),
            ..Default::default()
        },
    );
    assert_eq!(made.status, 201, "{}", String::from_utf8_lossy(&made.body));
    let diary = b
        .notebooks()
        .into_iter()
        .find(|nb| nb.name == "Diary")
        .expect("made in Notes");
    assert!(diary.local());
    let repo = Doors::new(b.clone()).open(&app.user, &password).unwrap();
    let seen = repo.collections()?;
    assert!(
        seen.iter()
            .any(|c| c.id == "diary-1" && c.name.starts_with("Diary"))
    );
    let put = dav::handle(
        &*repo,
        &dav::Request {
            method: "PUT".into(),
            path: "/dav/calendars/diary-1/n1.ics".into(),
            body: NOTE.as_bytes().to_vec(),
            ..Default::default()
        },
    );
    assert_eq!(put.status, 201);
    assert!(b.user_note(&diary.id, "note-1").is_some());
    // A read-only app makes nothing.
    let (reader, reader_password) = b.add_dav_app("Reader", true, Vec::new())?;
    let reading = Doors::new(b.clone())
        .open(&reader.user, &reader_password)
        .unwrap();
    let refused = dav::handle(
        &*reading,
        &dav::Request {
            method: "MKCALENDAR".into(),
            path: "/dav/calendars/other/".into(),
            body: mk.as_bytes().to_vec(),
            ..Default::default()
        },
    );
    assert_eq!(refused.status, 403);

    // Which collections an app sees, chosen afterwards.
    b.set_dav_app_collections(&reader.id, vec![notes.id.clone()])?;
    let reading = Doors::new(b.clone())
        .open(&reader.user, &reader_password)
        .unwrap();
    assert_eq!(reading.collections()?.len(), 1);
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}

/// Picacho's own CalDAV and CardDAV clients (the ones it syncs Nextcloud,
/// iCloud, Fastmail and the rest with) against the server: discovery as
/// they walk it, reading whole and then only what changed, writing and
/// removing.
#[test]
fn picachos_own_dav_clients_sync_with_it() -> Result<()> {
    use crate::sync::{caldav, carddav};
    let (b, path) = backend()?;
    b.set_dav_enabled(true)?;
    for o in b.dav_offered() {
        b.set_dav_served(&o.id, true)?;
    }
    b.save_contact(carddav::Card {
        uid: "amy-1".into(),
        name: "Amy Adams".into(),
        emails: vec!["amy@example.org".into()],
        ..Default::default()
    })?;
    let (app, password) = b.add_dav_app("Client", false, Vec::new())?;
    let server = crate::sync::dav_server::http::serve(0, Arc::new(Doors::new(b.clone())))?;
    let url = format!("http://127.0.0.1:{}", server.port());
    let tls = || crate::sync::trust::Tls::new(native_tls::TlsConnector::new().unwrap());

    // Contacts: found from the server's address, read whole.
    let mut card_server = carddav::Server {
        url: url.clone(),
        user: app.user.clone(),
        ..Default::default()
    };
    let fetched = carddav::fetch_changes(&card_server, &password, tls(), &[])?;
    assert!(
        fetched.cards.iter().any(|c| c.name == "Amy Adams"),
        "{:?}",
        fetched.cards
    );
    assert!(!fetched.book.is_empty());
    card_server.book = fetched.book.clone();
    card_server.states = fetched.states.clone();
    // Written by the client: in Picacho.
    let saved = carddav::save(
        &card_server,
        &password,
        tls(),
        &carddav::Card {
            uid: "cy-1".into(),
            name: "Cy Chan".into(),
            emails: vec!["cy@example.net".into()],
            ..Default::default()
        },
    )?;
    assert!(!saved.href.is_empty() && !saved.etag.is_empty());
    assert!(b.contacts().iter().any(|c| c.name == "Cy Chan"));
    // Changed in Picacho: read again, only what changed.
    let mut known = fetched.cards.clone();
    known.push(saved.clone());
    let mut amy = b.contacts().into_iter().find(|c| c.uid == "amy-1").unwrap();
    amy.name = "Amy Adams-Lee".into();
    b.save_contact(amy)?;
    let again = carddav::fetch_changes(&card_server, &password, tls(), &known)?;
    assert!(again.cards.iter().any(|c| c.name == "Amy Adams-Lee"));
    assert!(again.cards.iter().any(|c| c.name == "Cy Chan"));
    // Removed by the client.
    carddav::delete(&card_server, &password, tls(), &saved)?;
    assert!(b.contacts().iter().all(|c| c.uid != "cy-1"));

    // Notes: the notebook found as a calendar of journal entries, read,
    // written and removed.
    let cal_server = caldav::Server {
        url,
        user: app.user.clone(),
        ..Default::default()
    };
    let books = caldav::journal_notebooks(&cal_server, &password, tls())?;
    let notes = books.first().expect("Notes is a notebook there");
    let read = caldav::read_journals(&cal_server, &password, tls(), notes, None, &[])?;
    assert!(read.fetched.is_empty());
    let j = caldav::parse_journal(NOTE).unwrap();
    let (href, etag, _) = caldav::save_journal(&cal_server, &password, tls(), notes, "", "", &j)?;
    assert!(!etag.is_empty());
    let kept = b.user_notes(None);
    assert!(kept.iter().any(|n| n.journal.summary == "Ideas"));
    let read = caldav::read_journals(&cal_server, &password, tls(), notes, None, &[])?;
    assert_eq!(read.fetched.len(), 1);
    caldav::delete_journal(
        &cal_server,
        &password,
        tls(),
        &notes.href,
        &href,
        &read.fetched[0].1,
    )?;
    assert!(
        b.user_notes(None)
            .iter()
            .all(|n| n.journal.summary != "Ideas")
    );
    drop(server);
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}

#[test]
fn an_overlay_keeps_what_says_nothing_of_when_and_adds_what_is_missing() {
    // The series, not an occurrence; core properties left out; a VALARM whole.
    let text = "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nUID:a\r\nRECURRENCE-ID:20270111T090000Z\r\nX-OCC:no\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nUID:a\r\nDTSTART:20270104T090000Z\r\nRRULE:FREQ=WEEKLY\r\nX-SERIES:yes\r\nBEGIN:VALARM\r\nACTION:AUDIO\r\nTRIGGER:-PT5M\r\nEND:VALARM\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
    let kept = overlay::kept_aside(text);
    let names: Vec<&str> = kept.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["X-SERIES", "VALARM"]);
    assert_eq!(kept[1].lines.len(), 4);

    // A vCard's grouped properties are known by their names.
    let card = "BEGIN:VCARD\r\nVERSION:4.0\r\nUID:c\r\nFN:Amy\r\nitem1.X-ABLABEL:Gym\r\nitem1.TEL:+1 555\r\nEND:VCARD\r\n";
    let kept = overlay::kept_aside(card);
    let names: Vec<&str> = kept.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["FN", "X-ABLABEL", "TEL"]);

    // An inline attachment too large is left out.
    let big = format!(
        "BEGIN:VCALENDAR\r\nBEGIN:VTODO\r\nUID:t\r\nATTACH;VALUE=BINARY:{}\r\nX-SMALL:1\r\nEND:VTODO\r\nEND:VCALENDAR\r\n",
        "A".repeat(20_000)
    );
    let kept = overlay::kept_aside(&big);
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].name, "X-SMALL");

    // Merged: what the copy lacks is added before its END; while it reads
    // as written, nothing leaves the overlay; once it doesn't, what it
    // holds does.
    let ov = overlay::Overlay {
        uid: "c".into(),
        written: "\"w\"".into(),
        props: overlay::kept_aside(card),
    };
    let account = "BEGIN:VCARD\r\nVERSION:3.0\r\nUID:c\r\nFN:Amy\r\nTEL:+1 555\r\nEND:VCARD\r\n";
    let (text, left) = overlay::merged(account, "\"w\"", &ov);
    assert!(
        text.ends_with("item1.X-ABLABEL:Gym\r\nEND:VCARD\r\n"),
        "{text}"
    );
    assert_eq!(left, ov);
    let (again, left) = overlay::merged(account, "\"other\"", &ov);
    assert_eq!(again, text);
    assert_eq!(left.props.len(), 1);
    // Nothing to add: the text is as it was.
    let (same, _) = overlay::merged(card, "\"other\"", &ov);
    assert_eq!(same, card);
}

#[test]
fn macs_get_a_profile_setting_up_calendar_and_contacts() {
    let app = App {
        id: "a1".into(),
        name: "Mail & <Calendar>".into(),
        user: "mail".into(),
        ..Default::default()
    };
    let profile = apple_profile(&app, "p&ss<word>", 41234);
    assert!(profile.starts_with("<?xml version=\"1.0\""), "{profile}");
    for wanted in [
        "<key>CalDAVPort</key><integer>41234</integer>",
        "<key>CardDAVUseSSL</key><false/>",
        "<string>http://127.0.0.1:41234/dav/principal/</string>",
        "<string>com.apple.carddav.account</string>",
        "<key>CalDAVPassword</key><string>p&amp;ss&lt;word&gt;</string>",
        "Mail &amp; &lt;Calendar&gt;",
    ] {
        assert!(profile.contains(wanted), "{wanted} in {profile}");
    }
    // Every element opened is closed, in order.
    let mut open = Vec::new();
    for tag in profile.split('<').skip(1) {
        let tag = tag.split('>').next().unwrap();
        if tag.starts_with('?') || tag.starts_with('!') || tag.ends_with('/') {
            continue;
        }
        if let Some(name) = tag.strip_prefix('/') {
            assert_eq!(open.pop().as_deref(), Some(name), "{profile}");
        } else {
            open.push(tag.split(' ').next().unwrap().to_owned());
        }
    }
    assert!(open.is_empty());
}

/// Serves a calendar and an address book for recording what a real app
/// asks (`scripts/dav/record.py` between the app and this): the calendar
/// of the CalDAV server at `PICACHO_RECORD_CALDAV` (one called "calendar",
/// signed in as `ana`), this computer's address book with a contact, on
/// port `PICACHO_RECORD_PORT`, for `PICACHO_RECORD_SECONDS`. The app's user
/// name and password, and the items served at the start, are written to
/// `PICACHO_RECORD_OUT` (JSON).
#[test]
#[ignore = "serves for recording an app: PICACHO_RECORD_*"]
fn serve_for_recording_an_app() -> Result<()> {
    let var = |k: &str| std::env::var(k).unwrap_or_else(|_| panic!("{k}"));
    let path = crate::sys::temp_dir().join(format!("picacho-record-{}", uuid::Uuid::new_v4()));
    let store = Store::open_with_keys(&path, Arc::new(MemoryKeys::default()))?;
    let mut b = Backend::new(Arc::new(store));
    b.test_secret = Some(crate::manage::model::Secret {
        password: "x".into(),
        ..Default::default()
    });
    let b = Arc::new(b);
    b.connect_calendar(
        crate::sync::caldav::Server {
            url: var("PICACHO_RECORD_CALDAV"),
            user: "ana".into(),
            ..Default::default()
        },
        "x",
    )?;
    let mut card = crate::sync::carddav::parse_vcards(CARD).remove(0);
    card.href.clear();
    b.save_contact(card)?;
    b.set_dav_enabled(true)?;
    b.set_dav_port(var("PICACHO_RECORD_PORT").parse()?)?;
    let mut items = serde_json::Map::new();
    for o in b.dav_offered() {
        if matches!(o.holds, Holds::Contacts) || o.name == "calendar" {
            b.set_dav_served(&o.id, true)?;
            let listed: Vec<serde_json::Value> = b
                .dav_items(&o)
                .into_iter()
                .map(|i| serde_json::json!({"name": i.name, "text": i.text}))
                .collect();
            items.insert(
                o.id.clone(),
                serde_json::json!({"holds": format!("{:?}", o.holds), "items": listed}),
            );
        }
    }
    let (app, password) = b.add_dav_app("Recorded", false, Vec::new())?;
    crate::sys::fs::write(
        var("PICACHO_RECORD_OUT"),
        serde_json::to_string_pretty(&serde_json::json!({
            "user": app.user, "password": password, "collections": items,
        }))?,
    )?;
    let server = crate::sync::dav_server::http::serve(
        b.dav_settings().port,
        Arc::new(Doors::new(b.clone())),
    )?;
    println!("serving on {}", server.port());
    crate::sys::thread::sleep(std::time::Duration::from_secs(
        var("PICACHO_RECORD_SECONDS").parse()?,
    ));
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}

/// One request of the protocol, as app `repo` asks it.
fn asked(
    repo: &dyn Repository,
    method: &str,
    path: &str,
    set: impl FnOnce(&mut dav::Request),
) -> dav::Response {
    let mut r = dav::Request {
        method: method.into(),
        path: path.into(),
        ..Default::default()
    };
    set(&mut r);
    dav::handle(repo, &r)
}

fn text_of(r: &dav::Response) -> String {
    String::from_utf8_lossy(&r.body).into_owned()
}

/// Two notebooks on this computer, served, and an app seeing both.
fn two_notebooks(b: &Arc<Backend>) -> Result<(Offered, Offered, App, String)> {
    b.set_dav_enabled(true)?;
    b.create_notebook(super::super::journal::LOCAL_SOURCE, "Second")?;
    let notebooks: Vec<Offered> = b
        .dav_offered()
        .into_iter()
        .filter(|o| o.holds == Holds::Notes)
        .collect();
    assert_eq!(notebooks.len(), 2);
    for o in &notebooks {
        b.set_dav_served(&o.id, true)?;
    }
    let (app, password) = b.add_dav_app("Notes app", false, Vec::new())?;
    Ok((notebooks[0].clone(), notebooks[1].clone(), app, password))
}

#[test]
fn apps_patch_copy_move_and_bind_items_on_this_computer() -> Result<()> {
    let (b, path) = backend()?;
    let (one, two, app, password) = two_notebooks(&b)?;
    let doors = Doors::new(b.clone());
    let repo = doors.open(&app.user, &password).unwrap();
    let at = |o: &Offered, name: &str| format!("/dav/calendars/{}/{name}", o.id);
    let put = asked(&*repo, "PUT", &at(&one, "n1.ics"), |r| {
        r.body = NOTE.as_bytes().to_vec()
    });
    assert_eq!(put.status, 201);

    // A notebook renamed; a property of the app's kept on the note, there
    // for the next request too.
    let rename = r#"<d:propertyupdate xmlns:d="DAV:" xmlns:x="urn:x"><d:set><d:prop><d:displayname>Ideas</d:displayname><x:pinned>yes</x:pinned></d:prop></d:set></d:propertyupdate>"#;
    let r = asked(
        &*repo,
        "PROPPATCH",
        &format!("/dav/calendars/{}/", two.id),
        |r| r.body = rename.as_bytes().to_vec(),
    );
    assert_eq!(r.status, 207, "{}", text_of(&r));
    assert!(!text_of(&r).contains("HTTP/1.1 424"), "{}", text_of(&r));
    assert!(b.notebooks().iter().any(|nb| nb.name == "Ideas"));
    let pin = r#"<d:propertyupdate xmlns:d="DAV:" xmlns:x="urn:x"><d:set><d:prop><x:pinned>note</x:pinned></d:prop></d:set></d:propertyupdate>"#;
    let r = asked(&*repo, "PROPPATCH", &at(&one, "n1.ics"), |r| {
        r.body = pin.as_bytes().to_vec()
    });
    assert_eq!(r.status, 207);
    let repo = doors.open(&app.user, &password).unwrap();
    let find =
        r#"<d:propfind xmlns:d="DAV:" xmlns:x="urn:x"><d:prop><x:pinned/></d:prop></d:propfind>"#;
    let props = |repo: &dyn Repository, path: &str| {
        text_of(&asked(repo, "PROPFIND", path, |r| {
            r.depth = Some(0);
            r.body = find.as_bytes().to_vec();
        }))
    };
    assert!(props(&*repo, &at(&one, "n1.ics")).contains(">note<"));
    assert!(props(&*repo, &format!("/dav/calendars/{}/", two.id)).contains(">yes<"));

    // Copied to the other notebook: a UID of its own there (one account).
    let r = asked(&*repo, "COPY", &at(&one, "n1.ics"), |r| {
        r.destination = Some(at(&two, "copy.ics"))
    });
    assert_eq!(r.status, 201, "{}", text_of(&r));
    let copies = b.user_notes(Some(&two.href));
    assert_eq!(copies.len(), 1);
    assert_ne!(copies[0].journal.uid, "note-1");
    assert!(props(&*repo, &at(&two, "copy.ics")).contains(">note<"));
    // Moved: out of one, into the other, with its property.
    let r = asked(&*repo, "MOVE", &at(&one, "n1.ics"), |r| {
        r.destination = Some(at(&two, "moved.ics"))
    });
    assert_eq!(r.status, 201, "{}", text_of(&r));
    assert!(b.user_note(&one.href, "note-1").is_none());
    assert!(b.user_note(&two.href, "note-1").is_some());
    assert!(props(&*repo, &at(&two, "moved.ics")).contains(">note<"));
    // Renamed in place.
    let r = asked(&*repo, "MOVE", &at(&two, "moved.ics"), |r| {
        r.destination = Some(at(&two, "ideas.ics"))
    });
    assert_eq!(r.status, 201);
    assert_eq!(
        asked(&*repo, "GET", &at(&two, "ideas.ics"), |_| {}).status,
        200
    );
    assert_eq!(
        asked(&*repo, "GET", &at(&two, "moved.ics"), |_| {}).status,
        404
    );

    // Bound into the first notebook too: the same note by either path.
    let bind = format!(
        r#"<D:bind xmlns:D="DAV:"><D:segment>bound.ics</D:segment><D:href>{}</D:href></D:bind>"#,
        at(&two, "ideas.ics")
    );
    let r = asked(
        &*repo,
        "BIND",
        &format!("/dav/calendars/{}/", one.id),
        |r| r.body = bind.as_bytes().to_vec(),
    );
    assert_eq!(r.status, 201, "{}", text_of(&r));
    let got = asked(&*repo, "GET", &at(&one, "bound.ics"), |_| {});
    assert!(text_of(&got).contains("UID:note-1"));
    let ids = r#"<d:propfind xmlns:d="DAV:"><d:prop><d:resource-id/><d:parent-set/></d:prop></d:propfind>"#;
    let id_of = |path: &str| {
        let t = text_of(&asked(&*repo, "PROPFIND", path, |r| {
            r.depth = Some(0);
            r.body = ids.as_bytes().to_vec();
        }));
        let id = t
            .split("<d:resource-id><d:href>")
            .nth(1)
            .unwrap()
            .split('<')
            .next()
            .unwrap()
            .to_owned();
        (id, t)
    };
    let (bound_id, bound) = id_of(&at(&one, "bound.ics"));
    let (own_id, _) = id_of(&at(&two, "ideas.ics"));
    assert_eq!(bound_id, own_id);
    assert!(
        bound.contains("<d:segment>bound.ics</d:segment>")
            && bound.contains("<d:segment>ideas.ics</d:segment>")
    );
    // Changed through the binding: changed where it's kept.
    let edited = NOTE.replace("A garden", "A pond");
    let r = asked(&*repo, "PUT", &at(&one, "bound.ics"), |r| {
        r.body = edited.as_bytes().to_vec()
    });
    assert_eq!(r.status, 204, "{}", text_of(&r));
    assert!(
        b.user_note(&two.href, "note-1")
            .unwrap()
            .journal
            .description
            .contains("pond")
    );
    assert!(b.user_note(&one.href, "note-1").is_none());
    // Its own name taken away, it stays for the binding; the binding gone
    // too, it goes.
    assert_eq!(
        asked(&*repo, "DELETE", &at(&two, "ideas.ics"), |_| {}).status,
        204
    );
    assert_eq!(
        asked(&*repo, "GET", &at(&two, "ideas.ics"), |_| {}).status,
        404
    );
    assert!(b.user_note(&two.href, "note-1").is_some());
    assert_eq!(
        asked(&*repo, "GET", &at(&one, "bound.ics"), |_| {}).status,
        200
    );
    assert_eq!(
        asked(&*repo, "DELETE", &at(&one, "bound.ics"), |_| {}).status,
        204
    );
    assert!(b.user_note(&two.href, "note-1").is_none());
    assert!(b.store.preference(BINDINGS).is_none(), "nothing left kept");
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}

#[test]
fn apps_share_collections_with_each_other_only_when_let() -> Result<()> {
    let (b, path) = backend()?;
    let (one, two, ana, ana_password) = two_notebooks(&b)?;
    let (bo, bo_password) = b.add_dav_app("Bo", false, vec![one.id.clone()])?;
    let (reader, _) = b.add_dav_app("Reader", true, Vec::new())?;
    let doors = Doors::new(b.clone());
    let as_ana = || doors.open(&ana.user, &ana_password).unwrap();
    let as_bo = || doors.open(&bo.user, &bo_password).unwrap();
    let collection = format!("/dav/calendars/{}/", two.id);
    let acl = |aces: &str| {
        asked(&*as_ana(), "ACL", &collection, |r| {
            r.body = format!(r#"<d:acl xmlns:d="DAV:">{aces}</d:acl>"#).into_bytes()
        })
    };
    let grant = |user: &str, privileges: &str| {
        format!(
            r#"<d:ace><d:principal><d:href>/dav/principals/{user}/</d:href></d:principal><d:grant>{privileges}</d:grant></d:ace>"#
        )
    };
    let read = "<d:privilege><d:read/></d:privilege>";
    let write = "<d:privilege><d:read/></d:privilege><d:privilege><d:write/></d:privilege>";

    // Off until Picacho lets them: no other app is even named.
    assert!(as_ana().principals()?.is_empty());
    assert_eq!(acl(&grant(&bo.user, read)).status, 403);
    b.set_dav_app_sharing(true)?;
    let names: Vec<String> = as_ana().principals()?.into_iter().map(|p| p.user).collect();
    assert_eq!(names, vec![bo.user.clone(), reader.user.clone()]);

    // Bo, who saw only the first notebook, may read the second.
    let r = acl(&grant(&bo.user, read));
    assert_eq!(r.status, 200, "{}", text_of(&r));
    let kept = b
        .dav_settings()
        .apps
        .into_iter()
        .find(|a| a.id == bo.id)
        .unwrap();
    assert!(kept.sees(&two.id) && kept.reads_only(&two.id) && !kept.reads_only(&one.id));
    let seen = as_bo().collections()?;
    let second = seen.iter().find(|c| c.id == two.id).expect("shared");
    assert!(!second.writable);
    assert_eq!(
        asked(&*as_bo(), "PUT", &format!("{collection}x.ics"), |r| r
            .body =
            NOTE.as_bytes().to_vec())
        .status,
        403
    );
    // Its ACL says so; an app that may only read can't be given writing.
    let acl_text = text_of(&asked(&*as_ana(), "PROPFIND", &collection, |r| {
        r.depth = Some(0);
        r.body = br#"<d:propfind xmlns:d="DAV:"><d:prop><d:acl/></d:prop></d:propfind>"#.to_vec();
    }));
    assert!(acl_text.contains(&format!("/dav/principals/{}/", bo.user)));
    // The ACL is the whole list: the reader, left out, sees it no more.
    assert!(!acl_text.contains(&format!("/dav/principals/{}/", reader.user)));
    let both = [grant(&bo.user, write), grant(&reader.user, write)].concat();
    assert!(text_of(&acl(&both)).contains("no-ace-conflict"));
    // Read and write, then nothing: Bo, and the reader left out, lose it.
    assert_eq!(acl(&grant(&bo.user, write)).status, 200);
    assert!(
        as_bo()
            .collections()?
            .iter()
            .any(|c| c.id == two.id && c.writable)
    );
    assert_eq!(acl("").status, 200);
    assert!(!as_bo().collections()?.iter().any(|c| c.id == two.id));
    let reader_kept = b
        .dav_settings()
        .apps
        .into_iter()
        .find(|a| a.id == reader.id)
        .unwrap();
    assert!(!reader_kept.sees(&two.id) && reader_kept.sees(&one.id));
    // Shared by share-resource, then the person chooses anew in Settings.
    let share = format!(
        r#"<D:share-resource xmlns:D="DAV:"><D:sharee><D:href>/dav/principals/{}/</D:href><D:share-access><D:read/></D:share-access></D:sharee></D:share-resource>"#,
        reader.user
    );
    let r = asked(&*as_ana(), "POST", &collection, |r| {
        r.body = share.into_bytes()
    });
    assert_eq!(r.status, 200, "{}", text_of(&r));
    assert!(
        b.dav_settings()
            .apps
            .iter()
            .any(|a| a.id == reader.id && a.sees(&two.id))
    );
    b.set_dav_app_collections(&reader.id, Vec::new())?;
    assert!(
        b.dav_settings()
            .apps
            .iter()
            .all(|a| a.id != reader.id || a.withheld.is_empty() && a.read_only_in.is_empty())
    );
    // Bo may change who sees only what it may change.
    assert_eq!(
        asked(
            &*as_bo(),
            "ACL",
            &format!("/dav/calendars/{}/", one.id),
            |r| {
                r.body = format!(
                    r#"<d:acl xmlns:d="DAV:">{}</d:acl>"#,
                    grant(&ana.user, read)
                )
                .into_bytes()
            }
        )
        .status,
        200
    );
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}

#[test]
fn locks_hold_across_requests_and_files_go_with_their_items() -> Result<()> {
    let (b, path) = backend()?;
    let (one, _, app, password) = two_notebooks(&b)?;
    let (other, other_password) = b.add_dav_app("Other", false, Vec::new())?;
    let doors = Doors::new(b.clone());
    let item = format!("/dav/calendars/{}/n1.ics", one.id);
    let repo = doors.open(&app.user, &password).unwrap();
    assert_eq!(
        asked(&*repo, "PUT", &item, |r| r.body = NOTE.as_bytes().to_vec()).status,
        201
    );
    let lock = r#"<d:lockinfo xmlns:d="DAV:"><d:lockscope><d:exclusive/></d:lockscope><d:locktype><d:write/></d:locktype></d:lockinfo>"#;
    let locked = asked(&*repo, "LOCK", &item, |r| r.body = lock.as_bytes().to_vec());
    assert_eq!(locked.status, 200);
    let token = locked
        .headers
        .iter()
        .find(|(n, _)| *n == "Lock-Token")
        .unwrap()
        .1
        .clone();
    let submitted = format!("({token})");
    // Another request, another app: the lock holds.
    let theirs = doors.open(&other.user, &other_password).unwrap();
    let put = |repo: &dyn Repository, header: Option<&str>| {
        asked(repo, "PUT", &item, |r| {
            r.body = NOTE.as_bytes().to_vec();
            r.if_header = header.map(str::to_owned);
        })
        .status
    };
    assert_eq!(put(&*theirs, Some(&submitted)), 423);
    let mine = doors.open(&app.user, &password).unwrap();
    assert_eq!(put(&*mine, None), 423);
    assert_eq!(put(&*mine, Some(&submitted)), 204);

    // A file kept for the note: served to apps that see its notebook,
    // gone with the note.
    let added = asked(&*mine, "POST", &item, |r| {
        r.query = "action=attachment-add".into();
        r.host = Some("localhost:1".into());
        r.if_header = Some(submitted.clone());
        r.content_type = Some("text/plain".into());
        r.content_disposition = Some("attachment; filename=list.txt".into());
        r.body = b"eggs".to_vec();
    });
    assert_eq!(added.status, 201, "{}", text_of(&added));
    let id = added
        .headers
        .iter()
        .find(|(n, _)| *n == "Cal-Managed-ID")
        .unwrap()
        .1
        .clone();
    let got = asked(
        &*theirs,
        "GET",
        &format!("/dav/attachments/{id}/list.txt"),
        |_| {},
    );
    assert_eq!(got.body, b"eggs");
    assert!(text_of(&asked(&*mine, "GET", &item, |_| {})).contains(&format!("MANAGED-ID={id}")));
    let gone = asked(&*mine, "DELETE", &item, |r| {
        r.if_header = Some(submitted.clone())
    });
    assert_eq!(gone.status, 204);
    assert!(mine.attachment(&id)?.is_none());
    assert!(mine.locks().on(&item).is_empty());
    let _ = crate::sys::fs::remove_dir_all(path);

    // A calendar item's file, through the repository as the server keeps
    // it: bounded, readable by apps seeing its collection, forgotten.
    let (b, path) = backend()?;
    let (one, _, app, password) = two_notebooks(&b)?;
    let repo = Doors::new(b.clone()).open(&app.user, &password).unwrap();
    assert_eq!(
        asked(
            &*repo,
            "PUT",
            &format!("/dav/calendars/{}/n1.ics", one.id),
            |r| r.body = NOTE.as_bytes().to_vec()
        )
        .status,
        201
    );
    let id = repo.put_attachment(&one.id, "n1.ics", "list.txt", "text/plain", b"eggs")?;
    let kept = repo.attachment(&id)?.expect("kept");
    assert_eq!(
        (kept.file.as_str(), kept.data.as_slice()),
        ("list.txt", b"eggs".as_slice())
    );
    let got = asked(
        &*repo,
        "GET",
        &format!("/dav/attachments/{id}/list.txt"),
        |_| {},
    );
    assert_eq!(got.body, b"eggs");
    let (stranger, stranger_password) = b.add_dav_app("Stranger", false, vec!["none".into()])?;
    let theirs = Doors::new(b.clone())
        .open(&stranger.user, &stranger_password)
        .unwrap();
    assert!(theirs.attachment(&id)?.is_none(), "not seeing its notebook");
    let note = NOTE.replace(
        "X-OTHER-APP:kept",
        &format!("X-OTHER-APP:kept\r\nATTACH;MANAGED-ID={id}:http://localhost:1/dav/attachments/{id}/list.txt"),
    );
    let item = format!("/dav/calendars/{}/n1.ics", one.id);
    assert_eq!(
        asked(&*repo, "PUT", &item, |r| r.body = note.as_bytes().to_vec()).status,
        204
    );
    assert!(repo.attachment(&id)?.is_some());
    assert_eq!(asked(&*repo, "DELETE", &item, |_| {}).status, 204);
    assert!(repo.attachment(&id)?.is_none());
    assert!(b.store.preference(&format!("{ATTACHMENT}{id}")).is_none());
    assert!(b.store.preference(ATTACHMENTS).is_none());
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}

#[test]
fn free_busy_needs_a_calendar_seen_and_your_addresses_are_said() -> Result<()> {
    let (b, path) = backend()?;
    let (_, _, app, password) = two_notebooks(&b)?;
    let mut a = crate::manage::model::Service::Exchange
        .account("ana@example.org")
        .unwrap();
    a.name = "Ana".into();
    b.store.save_account(&a)?;
    let repo = Doors::new(b.clone()).open(&app.user, &password).unwrap();
    assert_eq!(repo.addresses(), vec!["ana@example.org".to_owned()]);
    // An app seeing no calendar is told nothing of anyone's time.
    let refused = repo
        .free_busy(
            "ana@example.org",
            &["ANA@example.org".into(), "bo@example.org".into()],
            1_796_083_200,
            1_796_169_600,
        )
        .unwrap_err();
    assert!(refused.downcast_ref::<Forbidden>().is_some());
    let outbox = asked(&*repo, "POST", "/dav/outbox/", |r| {
        r.body = "BEGIN:VCALENDAR\r\nMETHOD:REQUEST\r\nBEGIN:VFREEBUSY\r\nORGANIZER:mailto:ana@example.org\r\nATTENDEE:mailto:bo@example.org\r\nDTSTART:20261201T000000Z\r\nDTEND:20261202T000000Z\r\nEND:VFREEBUSY\r\nEND:VCALENDAR\r\n".into();
    });
    assert_eq!(outbox.status, 403);
    let principal = text_of(&asked(&*repo, "PROPFIND", "/dav/principal/", |r| {
        r.depth = Some(0);
        r.body = br#"<d:propfind xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav"><d:prop><c:calendar-user-address-set/></d:prop></d:propfind>"#.to_vec();
    }));
    assert!(principal.contains("<d:href>mailto:ana@example.org</d:href>"));
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}

#[test]
fn collections_say_their_zone_and_room_and_only_writers_schedule() -> Result<()> {
    let (b, path) = backend()?;
    let (one, _, app, password) = two_notebooks(&b)?;
    assert_eq!(
        one.timezone,
        super::super::calendar::local_zone().unwrap_or_default()
    );
    let repo = Doors::new(b.clone()).open(&app.user, &password).unwrap();
    let put = asked(
        &*repo,
        "PUT",
        &format!("/dav/calendars/{}/n.ics", one.id),
        |r| {
            r.body = NOTE.into();
        },
    );
    assert_eq!(put.status, 201, "{}", text_of(&put));
    let quota = repo.quota(&one.id)?.unwrap();
    let (_, kept) = repo.read(&one.id, "n.ics")?.unwrap();
    assert_eq!(quota.used, kept.len() as u64);
    assert!(quota.available.is_some_and(|a| a > 0));
    assert!(repo.schedules());
    // Notebooks schedule nothing, and an address no account has sends
    // nothing.
    let message = dav::Outgoing {
        method: "REQUEST".into(),
        from: "nobody@example.org".into(),
        to: vec!["bo@example.org".into()],
        text: NOTE.into(),
    };
    assert!(repo.deliver(&one.id, &message).is_err());
    assert_eq!(
        b.dav_deliver(&message),
        vec![(
            "bo@example.org".to_owned(),
            dav::schedule::FAILED.to_owned()
        )]
    );
    // One with its items by name, as reading each would give them.
    let contents = repo.contents(&one.id)?;
    assert_eq!(contents.len(), 1);
    assert_eq!(contents[0].0.name, "n.ics");
    assert_eq!(contents[0].1, kept);

    let (reader, reader_password) = b.add_dav_app("Reader", true, Vec::new())?;
    let read_only = Doors::new(b.clone())
        .open(&reader.user, &reader_password)
        .unwrap();
    assert!(!read_only.schedules());
    assert_eq!(read_only.quota(&one.id)?.unwrap().available, Some(0));
    assert!(free_space(&path).is_some_and(|f| f > 0));
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}

#[test]
fn locks_hold_across_restarts_until_let_go() -> Result<()> {
    let (b, path) = backend()?;
    let (one, _, app, password) = two_notebooks(&b)?;
    let (other, other_password) = b.add_dav_app("Other", false, Vec::new())?;
    let item = format!("/dav/calendars/{}/n1.ics", one.id);
    let lock = r#"<d:lockinfo xmlns:d="DAV:"><d:lockscope><d:exclusive/></d:lockscope><d:locktype><d:write/></d:locktype></d:lockinfo>"#;
    let token = {
        let doors = Doors::new(b.clone());
        let repo = doors.open(&app.user, &password).unwrap();
        let locked = asked(&*repo, "LOCK", &item, |r| r.body = lock.as_bytes().to_vec());
        assert_eq!(locked.status, 200);
        locked
            .headers
            .iter()
            .find(|(n, _)| *n == "Lock-Token")
            .unwrap()
            .1
            .clone()
    };
    assert!(
        b.store
            .preference(LOCKS)
            .is_some_and(|j| j.contains(token.trim_matches(['<', '>'])))
    );
    // Served again (a restart, or the other process): the lock is there.
    let doors = Doors::new(b.clone());
    let theirs = doors.open(&other.user, &other_password).unwrap();
    let put = |repo: &dyn Repository, header: Option<String>| {
        asked(repo, "PUT", &item, |r| {
            r.body = NOTE.as_bytes().to_vec();
            r.if_header = header;
        })
        .status
    };
    assert_eq!(put(&*theirs, None), 423);
    let mine = doors.open(&app.user, &password).unwrap();
    assert_eq!(put(&*mine, Some(format!("({token})"))), 201);
    let unlocked = asked(&*mine, "UNLOCK", &item, |r| {
        r.lock_token = Some(token.clone())
    });
    assert_eq!(unlocked.status, 204);
    assert!(b.store.preference(LOCKS).is_none(), "nothing left kept");
    let theirs = doors.open(&other.user, &other_password).unwrap();
    assert_eq!(put(&*theirs, None), 204);
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}

#[test]
fn notebooks_take_the_colours_apps_give() -> Result<()> {
    let (b, path) = backend()?;
    let (one, _, app, password) = two_notebooks(&b)?;
    let repo = Doors::new(b.clone()).open(&app.user, &password).unwrap();
    let collection = format!("/dav/calendars/{}/", one.id);
    let set = r##"<d:propertyupdate xmlns:d="DAV:" xmlns:ic="http://apple.com/ns/ical/"><d:set><d:prop><ic:calendar-color>#ff8800</ic:calendar-color></d:prop></d:set></d:propertyupdate>"##;
    let r = asked(&*repo, "PROPPATCH", &collection, |r| {
        r.body = set.as_bytes().to_vec()
    });
    assert_eq!(r.status, 207);
    assert!(!text_of(&r).contains("HTTP/1.1 403"), "{}", text_of(&r));
    // On this computer, the notebook's own colour: Picacho shows it too.
    assert_eq!(b.notebook(&one.href).unwrap().color, "#FF8800");
    let repo = Doors::new(b.clone()).open(&app.user, &password).unwrap();
    let read = text_of(&asked(&*repo, "PROPFIND", &collection, |r| {
        r.depth = Some(0);
        r.body = br#"<d:propfind xmlns:d="DAV:" xmlns:ic="http://apple.com/ns/ical/"><d:prop><ic:calendar-color/></d:prop></d:propfind>"#.to_vec();
    }));
    assert!(read.contains(">#FF8800<"), "{read}");
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}

#[test]
fn a_note_moves_whole_on_its_caldav_server() -> Result<()> {
    // Picacho B serves two notebooks on its computer; Picacho A keeps them
    // as notebooks on a CalDAV server, B's, and serves them to an app of
    // its own.
    let (b, b_path) = backend()?;
    let (first, second, b_app, b_password) = two_notebooks(&b)?;
    let b_repo = Doors::new(b.clone())
        .open(&b_app.user, &b_password)
        .unwrap();
    let at = |o: &Offered, name: &str| format!("/dav/calendars/{}/{name}", o.id);
    assert_eq!(
        asked(&*b_repo, "PUT", &at(&first, "n1.ics"), |r| r.body =
            NOTE.as_bytes().to_vec())
        .status,
        201
    );
    let served = crate::sync::dav_server::http::serve(0, Arc::new(Doors::new(b.clone())))?;

    let a_path =
        crate::sys::temp_dir().join(format!("picacho-dav-server-{}", uuid::Uuid::new_v4()));
    let mut a = Backend::new(Arc::new(Store::open_with_keys(
        &a_path,
        Arc::new(MemoryKeys::default()),
    )?));
    a.test_secret = Some(crate::manage::backend::Secret {
        password: b_password.clone(),
        ..Default::default()
    });
    let a = Arc::new(a);
    a.in_calendar_source("", || {
        a.keep_calendar_server(&caldav::Server {
            url: format!("http://127.0.0.1:{}", served.port()),
            user: b_app.user.clone(),
            ..Default::default()
        })
    })?;
    a.sync_notes()?;
    let remote: Vec<_> = a.notebooks().into_iter().filter(|nb| !nb.local()).collect();
    assert_eq!(remote.len(), 2, "{remote:?}");
    let from = remote
        .iter()
        .find(|nb| !a.user_notes(Some(&nb.id)).is_empty())
        .expect("the note read")
        .clone();
    let to = remote.iter().find(|nb| nb.id != from.id).unwrap().clone();
    a.set_dav_enabled(true)?;
    let offered = a.dav_offered();
    let served_as = |nb: &crate::manage::backend::journal::Notebook| {
        offered.iter().find(|o| o.href == nb.id).unwrap().clone()
    };
    let (a_from, a_to) = (served_as(&from), served_as(&to));
    a.set_dav_served(&a_from.id, true)?;
    a.set_dav_served(&a_to.id, true)?;
    let (a_app, a_password) = a.add_dav_app("App", false, Vec::new())?;
    let a_repo = Doors::new(a.clone())
        .open(&a_app.user, &a_password)
        .unwrap();
    let name = a_repo.items(&a_from.id)?.first().unwrap().name.clone();

    let r = asked(&*a_repo, "MOVE", &at(&a_from, &name), |r| {
        r.destination = Some(at(&a_to, "moved.ics"))
    });
    assert_eq!(r.status, 201, "{}", text_of(&r));
    // Moved on B as one entry, every property of it kept; A knows it
    // there, as the server has it, with nothing left to write.
    assert!(b.user_note(&first.href, "note-1").is_none());
    let there = b
        .user_note(&second.href, "note-1")
        .expect("moved on the server");
    assert!(there.journal.source.contains("X-OTHER-APP:kept"));
    assert!(a.user_note(&from.id, "note-1").is_none());
    let moved = a.user_note(&to.id, "note-1").expect("moved here");
    assert!(
        !moved.waiting && moved.href.contains(&second.id),
        "{moved:?}"
    );

    // A colour for a notebook on the server: set there, so B shows it too.
    let set = r##"<d:propertyupdate xmlns:d="DAV:" xmlns:ic="http://apple.com/ns/ical/"><d:set><d:prop><ic:calendar-color>#336699</ic:calendar-color></d:prop></d:set></d:propertyupdate>"##;
    let r = asked(
        &*a_repo,
        "PROPPATCH",
        &format!("/dav/calendars/{}/", a_to.id),
        |r| r.body = set.as_bytes().to_vec(),
    );
    let said = text_of(&r);
    assert!(
        !said.contains("HTTP/1.1 403") && !said.contains("HTTP/1.1 424"),
        "{said}"
    );
    assert_eq!(b.notebook(&second.href).unwrap().color, "#336699");
    assert_eq!(a.notebook(&to.id).unwrap().color, "#336699");
    drop(served);
    let _ = crate::sys::fs::remove_dir_all(a_path);
    let _ = crate::sys::fs::remove_dir_all(b_path);
    Ok(())
}
