use super::*;
use crate::manage::backend::extension_tests::Peer;
use crate::manage::backend::protocol_tests::{backend, tls_fixture};
use std::net::{TcpListener, TcpStream};

fn mail(id: &str, date: i64, labels: &[&str]) -> Mail {
    let mut m = Mail {
        id: id.into(),
        account: "a".into(),
        folder: Folder::Inbox,
        remote_folder: "INBOX".into(),
        uid: date as u32,
        message_id: format!("<{id}@example.com>"),
        date,
        ..Default::default()
    };
    m.set_labels(labels.iter().map(|l| l.to_string()).collect());
    m
}

#[test]
fn addresses_go_into_labels_and_back() {
    let label = encode_address(" Alex.Kim+support@Example.com ").unwrap();
    assert_eq!(label, "alex.kim+support@example.com");
    assert_eq!(
        decode_address(&label).as_deref(),
        Some("alex.kim+support@example.com")
    );
    // What an atom can't hold, escaped; JMAP's lowercase read too.
    let odd = encode_address("jö=x@example.com").unwrap();
    assert_eq!(odd, "j=C3=B6=3Dx@example.com");
    assert!(crate::sync::transport::keyword(&format!("{ASSIGNEE}{odd}")).is_ok());
    assert_eq!(
        decode_address(&odd.to_lowercase()).as_deref(),
        Some("jö=x@example.com")
    );
    assert_eq!(encode_address("no address"), None);
    assert_eq!(encode_address(&format!("{}@x.com", "a".repeat(300))), None);
    assert_eq!(decode_address("broken=Z@x"), None);
    assert_eq!(decode_address("nobody"), None);
}

#[test]
fn team_labels_are_told_from_a_persons() {
    for l in [
        "$TeamWaiting",
        "$teamresolved",
        "$TeamAssignee=a@b.c",
        "$teamreplying=a@b.c",
    ] {
        assert!(is_team_label(l), "{l}");
    }
    for l in ["Work", "$Team", "$TeamAssignee", "$Forwarded", "Ü"] {
        assert!(!is_team_label(l), "{l}");
    }
    let m = mail("x", 1, &["Work", "$TeamWaiting", "$TeamAssignee=a@b.c"]);
    let shown: Vec<&str> = m.shown_labels().map(|l| &**l).collect();
    assert_eq!(shown, ["Work"]);
}

#[test]
fn labels_say_a_conversations_state() {
    let state = ThreadState::new(Status::Waiting, Some("Alex@Example.com".into()));
    let labels = labels_for(&state);
    assert_eq!(labels, ["$TeamAssignee=alex@example.com", "$TeamWaiting"]);
    assert_eq!(state_of_labels(&labels), Some(state));
    // As JMAP spells them.
    let lower: Vec<String> = labels.iter().map(|l| l.to_lowercase()).collect();
    assert_eq!(state_of_labels(&lower).unwrap().status, Status::Waiting);
    assert_eq!(state_of_labels(&["Work"]), None);
    // Assigned without anyone is unassigned; unassigned keeps no one.
    assert_eq!(
        ThreadState::new(Status::Assigned, None).status,
        Status::Unassigned
    );
    assert_eq!(
        ThreadState::new(Status::Unassigned, Some("a@b.c".into())).assignee,
        None
    );
    assert!(labels_for(&ThreadState::default()).is_empty());
    // Two teammates' labels at once: resolved wins.
    let both = state_of_labels(&["$TeamWaiting", "$TeamResolved"]).unwrap();
    assert_eq!(both.status, Status::Resolved);
}

#[test]
fn a_newer_message_reopens_a_waiting_conversation() {
    let first = mail("1", 10, &["$TeamAssignee=a@b.c", "$TeamWaiting"]);
    let second = mail("2", 20, &["$TeamAssignee=a@b.c", "$TeamWaiting"]);
    let state = thread_state(&[&first, &second]);
    assert_eq!(state.status, Status::Waiting);
    assert!(!state.reopened);
    // The customer wrote back.
    let third = mail("3", 30, &[]);
    let state = thread_state(&[&third, &first, &second]);
    assert_eq!(state.status, Status::Assigned);
    assert_eq!(state.assignee.as_deref(), Some("a@b.c"));
    assert!(state.reopened);
    // Resolved and unassigned: open and unassigned again.
    let done = mail("1", 10, &["$TeamResolved"]);
    let state = thread_state(&[&done, &third]);
    assert_eq!(state.status, Status::Unassigned);
    assert!(state.reopened);
    // An older message without labels changes nothing.
    let old = mail("0", 5, &[]);
    assert_eq!(thread_state(&[&old, &done]).status, Status::Resolved);
    assert_eq!(thread_state(&[&old]), ThreadState::default());
}

#[test]
fn conversations_are_keyed_by_their_first_message() {
    let mut reply = mail("r", 2, &[]);
    reply.set_references("<root@example.com> <mid@example.com>");
    assert_eq!(thread_key(&reply), "<root@example.com>");
    let root = mail("root", 1, &[]);
    assert_eq!(thread_key(&root), "<root@example.com>");
    let bare = Mail {
        message_id: String::new(),
        ..mail("z", 1, &[])
    };
    assert_eq!(thread_key(&bare), "id:z");
    assert!(shareable("<root@example.com>"));
    assert!(!shareable("id:z"));
    assert_eq!(thread_hash("<root@example.com>").len(), 32);
    assert_eq!(
        mailbox_key_of(&root),
        Mailbox::Standard(Folder::Inbox).key()
    );
    let other = Mail {
        folder: Folder::Other,
        remote_folder: "Shared/support".into(),
        ..root
    };
    assert_eq!(mailbox_key_of(&other), "remote:Shared/support");
}

#[test]
fn members_and_notes_are_cleaned() {
    let m = parse_member(" \"Alex Kim\" <Alex@Example.com> ").unwrap();
    assert_eq!(m.name, "Alex Kim");
    assert_eq!(m.address, "alex@example.com");
    assert_eq!(parse_member("alex@example.com").unwrap().name, "");
    assert_eq!(parse_member("Alex"), None);
    assert_eq!(clean_note(" \r\n ").unwrap(), None);
    assert_eq!(
        clean_note(" Refund sent\r\nby Bo\u{7} ")
            .unwrap()
            .as_deref(),
        Some("Refund sent\nby Bo")
    );
    assert!(clean_note(&"a".repeat(MAX_NOTE_BYTES + 1)).is_err());
}

#[test]
fn team_folders_and_notes_are_kept_here() -> Result<()> {
    let dir = crate::sys::temp_dir().join(format!("picacho-team-{}", uuid::Uuid::new_v4()));
    let keys: Arc<crate::manage::vault::MemoryKeys> = Default::default();
    let b = Backend::new(Arc::new(Store::open_with_keys(&dir, keys)?));
    let inbox = mail("1", 1, &[]);
    assert!(b.team_folders().is_empty());
    b.set_team_folder("a", &Mailbox::Standard(Folder::Inbox), true)?;
    assert_eq!(
        b.team_folders(),
        [TeamFolder {
            account: "a".into(),
            mailbox: mailbox_key_of(&inbox),
        }]
    );
    b.set_team_folder("a", &Mailbox::Standard(Folder::Inbox), false)?;
    assert!(b.team_folders().is_empty());

    let mut a = Account::new(Provider::Pop3);
    a.id = "a".into();
    a.name = "Support".into();
    a.email = "Support@Example.com".into();
    assert_eq!(b.team_member(&a).address, "support@example.com");
    assert!(b.set_team_member("not one").is_err());
    b.set_team_member("Alex <alex@example.com>")?;
    assert_eq!(b.team_member(&a).name, "Alex");

    // POP3 shares nothing: kept here alone.
    let thread = thread_key(&inbox);
    let notes = b.add_team_note(&a, &inbox, &thread, " Called them back ")?;
    assert_eq!(notes.len(), 1);
    assert_eq!(notes[0].text, "Called them back");
    assert_eq!(notes[0].author, "alex@example.com");
    assert!(notes[0].id.starts_with(&thread_hash(&thread)));
    b.add_team_note(&a, &inbox, "<other@example.com>", "Elsewhere")?;
    assert_eq!(b.team_notes_here("a", &thread).len(), 1);
    let left = b.remove_team_note(&a, &inbox, &thread, &notes[0].id)?;
    assert!(left.is_empty());
    // The removal belongs to its conversation's part of the list.
    let list = load_list(&b, "a");
    assert_eq!(of_thread(&list, &thread).gone.len(), 1);
    assert!(of_thread(&list, "<other@example.com>").gone.is_empty());
    assert_eq!(of_thread(&list, "<other@example.com>").entries.len(), 1);
    drop(b);
    crate::sys::fs::remove_dir_all(dir)?;
    Ok(())
}

/// On a server with METADATA, a conversation's notes are a shared
/// annotation on its folder: another teammate's note is read, ours goes
/// back with it; and who is replying is an annotation too, others' read
/// (the stale one left out) and ours written beside them.
#[test]
fn notes_and_replying_are_shared_on_the_folder() -> Result<()> {
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let root = mail("root", 1, &[]);
    let thread = thread_key(&root);
    let hash = thread_hash(&thread);
    let ms = now_ms();
    let theirs = serde_json::json!({
        "entries": [{
            "id": format!("{hash}.theirs"),
            "thread": thread,
            "author": "bo@example.com",
            "name": "Bo",
            "text": "Waiting on the warehouse",
            "at": ms - 5000,
            "changed": ms - 5000,
        }],
        "gone": [],
    })
    .to_string();
    let replying = serde_json::json!([
        { "who": "bo@example.com", "name": "Bo", "until": ms + 120_000 },
        { "who": "cy@example.com", "name": "Cy", "until": ms - 1 },
    ])
    .to_string();
    let notes_entry = format!("{NOTES_ENTRY}{hash}");
    let replying_entry = format!("{REPLYING_ENTRY}{hash}");
    let server = crate::sys::thread::spawn(move || {
        let mut store: HashMap<String, String> = HashMap::new();
        store.insert(notes_entry.clone(), theirs);
        store.insert(replying_entry.clone(), replying);
        let mut sets = Vec::new();
        while let Some(mut p) = Peer::accept(&listener, &acceptor) {
            while let Some((tag, command, literal)) = p.command() {
                let upper = command.to_ascii_uppercase();
                if upper == "CAPABILITY" {
                    p.send("* CAPABILITY IMAP4rev1 METADATA\r\n");
                } else if upper.starts_with("GETMETADATA") {
                    let entry = [&notes_entry, &replying_entry]
                        .into_iter()
                        .find(|e| command.contains(e.as_str()))
                        .cloned()
                        .unwrap_or_default();
                    match store.get(&entry) {
                        Some(v) => p.send(&format!(
                            "* METADATA \"INBOX\" ({entry} {{{}}}\r\n{v})\r\n",
                            v.len()
                        )),
                        None => p.send(&format!("* METADATA \"INBOX\" ({entry} NIL)\r\n")),
                    }
                } else if upper.starts_with("SETMETADATA") {
                    sets.push(command.clone());
                    let entry = [&notes_entry, &replying_entry]
                        .into_iter()
                        .find(|e| command.contains(e.as_str()))
                        .cloned()
                        .unwrap_or_default();
                    let value = if !literal.is_empty() {
                        Some(String::from_utf8_lossy(&literal).into_owned())
                    } else if command.trim_end().ends_with("NIL)") {
                        None
                    } else {
                        let start = command.find(&format!("{entry} \"")).unwrap() + entry.len() + 2;
                        let end = command.rfind("\")").unwrap();
                        Some(
                            command[start..end]
                                .replace("\\\"", "\"")
                                .replace("\\\\", "\\"),
                        )
                    };
                    match value {
                        Some(v) => store.insert(entry, v),
                        None => store.remove(&entry),
                    };
                } else if upper == "LOGOUT" {
                    p.send(&format!("* BYE\r\n{tag} OK done\r\n"));
                    break;
                }
                p.ok(&tag);
            }
        }
        (store, sets)
    });
    let (b, mut a, path) = backend(&cert)?;
    a.incoming_port = port;
    a.id = "a".into();
    b.store.save_account(&a)?;
    b.set_team_member("Alex <alex@example.com>")?;

    let notes = b.read_team_notes(&a, &root, &thread, true)?;
    assert_eq!(notes.len(), 1);
    assert_eq!(notes[0].name, "Bo");
    let notes = b.add_team_note(&a, &root, &thread, "Refund approved")?;
    assert_eq!(notes.len(), 2);
    assert_eq!(notes[1].author, "alex@example.com");

    let others = b.replying_now(&a, std::slice::from_ref(&root), &thread)?;
    assert_eq!(others.len(), 1);
    assert_eq!(others[0].who, "bo@example.com");
    b.set_replying(&a, std::slice::from_ref(&root), &thread, true)?;

    b.disconnect(&a.id);
    drop(TcpStream::connect(("127.0.0.1", port)));
    let (store, sets) = server.join().unwrap();
    assert!(
        sets.iter()
            .all(|s| s.starts_with("SETMETADATA \"INBOX\" (/shared/vendor/tech.pinal.picacho/")),
        "{sets:?}"
    );
    let shared: Stamped<TeamNote> = serde_json::from_str(&store[&format!("{NOTES_ENTRY}{hash}")])?;
    let texts: HashSet<&str> = shared.entries.iter().map(|n| n.text.as_str()).collect();
    assert_eq!(
        texts,
        HashSet::from(["Waiting on the warehouse", "Refund approved"])
    );
    let now_replying: Vec<Replying> =
        serde_json::from_str(&store[&format!("{REPLYING_ENTRY}{hash}")])?;
    let who: Vec<&str> = now_replying.iter().map(|r| r.who.as_str()).collect();
    // Bo's still holds, Cy's ran out, Alex's is new.
    assert_eq!(who, ["bo@example.com", "alex@example.com"]);
    assert!(now_replying[1].until > ms);
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// On an IMAP server without METADATA: status and assignee go on every
/// message of the conversation as keywords (the old ones taken off first),
/// and who is replying is a keyword on its newest message, taken off as
/// the reply closes.
#[test]
fn status_and_replying_are_keywords_without_metadata() -> Result<()> {
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let server = crate::sys::thread::spawn(move || {
        let mut stores = Vec::new();
        while let Some(mut p) = Peer::accept(&listener, &acceptor) {
            while let Some((tag, command, _)) = p.command() {
                let upper = command.to_ascii_uppercase();
                if upper == "CAPABILITY" {
                    p.send("* CAPABILITY IMAP4rev1 MOVE\r\n");
                } else if upper.starts_with("LIST") {
                    p.send("* LIST () \"/\" INBOX\r\n");
                } else if upper.starts_with("SELECT") || upper.starts_with("EXAMINE") {
                    p.send(
                        "* 2 EXISTS\r\n* OK [UIDVALIDITY 42] stable\r\n* OK [UIDNEXT 9] next\r\n",
                    );
                    p.send("* OK [PERMANENTFLAGS (\\Seen \\Flagged \\*)] kept\r\n");
                } else if upper.starts_with("UID SEARCH") {
                    p.send("* SEARCH 7 8\r\n");
                } else if upper.starts_with("UID FETCH") {
                    for (n, uid, head, flags) in [
                        (
                            1,
                            7,
                            "From: Ana <ana@example.org>\r\nSubject: Refund\r\nDate: Mon, 1 Jun 2026 10:00:00 +0000\r\nMessage-ID: <q@example.org>\r\n\r\n",
                            "$TeamAssignee=cy@example.com",
                        ),
                        (
                            2,
                            8,
                            "From: Ana <ana@example.org>\r\nSubject: Re: Refund\r\nDate: Tue, 2 Jun 2026 10:00:00 +0000\r\nMessage-ID: <r@example.org>\r\nReferences: <q@example.org>\r\n\r\n",
                            "",
                        ),
                    ] {
                        if upper.contains("HEADER") {
                            p.send(&format!(
                                "* {n} FETCH (UID {uid} FLAGS ({flags}) RFC822.SIZE 100 BODY[HEADER] {{{}}}\r\n{head})\r\n",
                                head.len()
                            ));
                        } else {
                            p.send(&format!("* {n} FETCH (UID {uid} FLAGS ({flags}))\r\n"));
                        }
                    }
                } else if upper.starts_with("UID STORE") {
                    stores.push(command);
                } else if upper == "LOGOUT" {
                    p.send(&format!("* BYE\r\n{tag} OK done\r\n"));
                    break;
                }
                p.ok(&tag);
            }
        }
        stores
    });
    let (b, mut a, path) = backend(&cert)?;
    a.incoming_port = port;
    b.store.save_account(&a)?;
    b.set_team_member("Alex <alex@example.com>")?;
    let mut thread = b.sync(&a, Folder::Inbox, 300)?;
    thread.sort_by_key(|m| m.date);
    assert_eq!(thread.len(), 2);
    assert_eq!(thread_key(&thread[0]), thread_key(&thread[1]));
    // Cy had it; the customer's reply came after, without the label: the
    // folder's look now and then gives it the label.
    let refs: Vec<&Mail> = thread.iter().collect();
    assert_eq!(thread_state(&refs).status, Status::Assigned);
    assert!(b.carry_team_folder(&a, &Mailbox::Standard(Folder::Inbox).key())?);
    let thread: Vec<Mail> = thread
        .iter()
        .map(|m| b.store.message(&m.id).unwrap().unwrap())
        .collect();
    assert!(!b.carry_team_folder(&a, &Mailbox::Standard(Folder::Inbox).key())?);

    b.set_thread_state(
        &a,
        &thread,
        &ThreadState::new(Status::Waiting, Some("bo@example.com".into())),
    )?;
    let fresh: Vec<Mail> = thread
        .iter()
        .map(|m| b.store.message(&m.id).unwrap().unwrap())
        .collect();
    let refs: Vec<&Mail> = fresh.iter().collect();
    let state = thread_state(&refs);
    assert_eq!(state.status, Status::Waiting);
    assert_eq!(state.assignee.as_deref(), Some("bo@example.com"));
    // Nothing left to carry.
    assert!(!b.carry_thread_state(&a, &fresh)?);

    let key = thread_key(&fresh[0]);
    b.set_replying(&a, &fresh, &key, true)?;
    let marked = b.store.message(&fresh[1].id)?.unwrap();
    assert_eq!(replying_in_labels(marked.labels()), ["alex@example.com"]);
    // Not shown as someone else replying to the person themselves.
    let now: Vec<Mail> = vec![b.store.message(&fresh[0].id)?.unwrap(), marked];
    assert!(b.replying_now(&a, &now, &key)?.is_empty());
    b.set_replying(&a, &now, &key, false)?;
    assert!(b.replying_marks().is_empty());
    // Left behind by a Picacho that quit: a teammate takes it off.
    b.set_replying(&a, &now, &key, true)?;
    b.clear_replying(&a, &now)?;
    let cleared = b.store.message(&fresh[1].id)?.unwrap();
    assert!(replying_in_labels(cleared.labels()).is_empty());

    b.disconnect(&a.id);
    drop(TcpStream::connect(("127.0.0.1", port)));
    let stores = server.join().unwrap();
    assert_eq!(
        stores,
        [
            "UID STORE 8 +FLAGS.SILENT ($TeamAssignee=cy@example.com)",
            "UID STORE 7,8 -FLAGS.SILENT ($TeamAssignee=cy@example.com)",
            "UID STORE 7,8 +FLAGS.SILENT ($TeamAssignee=bo@example.com)",
            "UID STORE 7,8 +FLAGS.SILENT ($TeamWaiting)",
            "UID STORE 8 +FLAGS.SILENT ($TeamReplying=alex@example.com)",
            "UID STORE 8 -FLAGS.SILENT ($TeamReplying=alex@example.com)",
            "UID STORE 8 +FLAGS.SILENT ($TeamReplying=alex@example.com)",
            "UID STORE 8 -FLAGS.SILENT ($TeamReplying=alex@example.com)",
        ]
    );
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// On an IMAP server without METADATA, a shared folder keeps its team's
/// notes itself: the notes message another teammate left there is read,
/// and a new one (read, marked `$TeamNotes`) replaces it with both notes.
#[test]
fn notes_are_kept_in_the_team_folder_without_metadata() -> Result<()> {
    let (cert, acceptor) = tls_fixture()?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let mut root = mail("root", 1, &[]);
    root.folder = Folder::Other;
    root.remote_folder = "Shared/support".into();
    let thread = thread_key(&root);
    let key = mailbox_key_of(&root);
    let ms = now_ms();
    let theirs = serde_json::json!({
        "entries": [{
            "id": format!("{}.theirs", thread_hash(&thread)),
            "thread": thread,
            "author": "bo@example.com",
            "name": "Bo",
            "text": "Sent the label",
            "at": ms - 5000,
            "changed": ms - 5000,
        }],
        "gone": [],
    })
    .to_string();
    let left = super::super::notes::note_message(NOTES_KIND, "bo@example.com", &theirs);
    let server = crate::sys::thread::spawn(move || {
        let mut appended: Vec<(String, Vec<u8>)> = Vec::new();
        let mut erased = Vec::new();
        while let Some(mut p) = Peer::accept(&listener, &acceptor) {
            while let Some((tag, command, literal)) = p.command() {
                let upper = command.to_ascii_uppercase();
                if upper == "CAPABILITY" {
                    p.send("* CAPABILITY IMAP4rev1 UIDPLUS\r\n");
                } else if upper.starts_with("LIST") {
                    p.send("* LIST () \"/\" INBOX\r\n* LIST () \"/\" \"Shared/support\"\r\n");
                } else if upper.starts_with("SELECT") || upper.starts_with("EXAMINE") {
                    p.send("* 1 EXISTS\r\n* OK [UIDVALIDITY 9] ok\r\n* OK [UIDNEXT 4] ok\r\n");
                    p.send("* OK [PERMANENTFLAGS (\\Seen \\Deleted \\*)] kept\r\n");
                } else if upper.starts_with("UID SEARCH") {
                    p.send("* SEARCH 3\r\n");
                } else if upper.starts_with("UID FETCH") && upper.contains("RFC822.SIZE") {
                    p.send(&format!("* 1 FETCH (UID 3 RFC822.SIZE {})\r\n", left.len()));
                } else if upper.starts_with("UID FETCH") {
                    p.send(&format!("* 1 FETCH (UID 3 BODY[] {{{}}}\r\n", left.len()));
                    p.send_bytes(&left);
                    p.send(")\r\n");
                } else if upper.starts_with("APPEND") {
                    appended.push((command.clone(), literal));
                } else if upper.starts_with("UID STORE") || upper.starts_with("UID EXPUNGE") {
                    erased.push(command.clone());
                } else if upper == "LOGOUT" {
                    p.send(&format!("* BYE\r\n{tag} OK done\r\n"));
                    break;
                }
                p.ok(&tag);
            }
        }
        (appended, erased)
    });
    let (b, mut a, path) = backend(&cert)?;
    a.incoming_port = port;
    a.id = "a".into();
    b.store.save_account(&a)?;
    b.set_team_member("Alex <alex@example.com>")?;
    let notes = b.add_team_note(&a, &root, &thread, "Refund approved")?;
    let texts: Vec<&str> = notes.iter().map(|n| n.text.as_str()).collect();
    assert_eq!(texts, ["Sent the label", "Refund approved"]);
    assert!(notes.iter().all(|n| n.folder == key));
    b.disconnect(&a.id);
    drop(TcpStream::connect(("127.0.0.1", port)));
    let (appended, erased) = server.join().unwrap();
    assert_eq!(appended.len(), 1, "{appended:?}");
    assert!(
        appended[0].0.contains("\"Shared/support\"")
            && appended[0].0.contains("\\Seen")
            && appended[0].0.contains("$TeamNotes"),
        "{}",
        appended[0].0
    );
    let data = super::super::notes::note_data(&appended[0].1, NOTES_KIND).unwrap();
    let kept: Stamped<TeamNote> = serde_json::from_str(&data)?;
    assert_eq!(kept.entries.len(), 2);
    // The one read is replaced.
    assert!(
        erased
            .iter()
            .any(|c| c.contains("UID STORE 3 +FLAGS.SILENT (\\Deleted)")),
        "{erased:?}"
    );
    assert!(is_notes_message(&["$teamnotes"]));
    assert_eq!(
        mailbox_of_key(&key),
        Some(Mailbox::Remote("Shared/support".into()))
    );
    assert_eq!(
        mailbox_of_key("inbox"),
        Some(Mailbox::Standard(Folder::Inbox))
    );
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}
