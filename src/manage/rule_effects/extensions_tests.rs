//! Extensions: manifests read and checked, what an extension is given and
//! may answer, allowing them, and running real programs (on Unix) with
//! their input, environment, folder, time and output bounded.
use super::*;
use crate::manage::model::Provider;

fn temp_dir(name: &str) -> PathBuf {
    let dir = crate::sys::temp_dir().join(format!("{name}-{}", uuid::Uuid::new_v4()));
    crate::sys::fs::create_dir_all(&dir).unwrap();
    dir
}

/// An extension `id` in `root` with `manifest` (and, on Unix, `script` as
/// its executable `run.sh`).
fn install(root: &Path, id: &str, manifest: &str, script: Option<&str>) -> PathBuf {
    let dir = root.join(id);
    crate::sys::fs::create_dir_all(&dir).unwrap();
    crate::sys::fs::write(dir.join(MANIFEST), manifest).unwrap();
    if let Some(script) = script {
        let path = dir.join("run.sh");
        crate::sys::fs::write(&path, script).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            crate::sys::fs::set_permissions(&path, crate::sys::fs::Permissions::from_mode(0o755))
                .unwrap();
        }
    }
    dir
}

fn manifest(read: &str, write: &str) -> String {
    format!(
        r#"{{"protocol": 1, "name": "Logseq", "description": "Adds mail to the journal.",
            "command": ["./run.sh", "--journal"], "read": [{read}], "write": [{write}], "timeout": 5}}"#
    )
}

fn account() -> Account {
    Account {
        id: "acc".into(),
        email: "me@example.com".into(),
        ..Account::new(Provider::Imap)
    }
}

fn mail() -> Mail {
    Mail {
        id: "acc:inbox:7".into(),
        account: "acc".into(),
        from: "Ann <ann@example.net>".into(),
        to: "me@example.com".into(),
        subject: "Invoice 42".into(),
        message_id: "<42@example.net>".into(),
        date: 1_790_000_000,
        unread: true,
        ..Mail::default()
    }
}

#[test]
fn ids_are_plain_folder_names() {
    for ok in ["logseq", "jira-cloud", "crm_2"] {
        assert!(check_id(ok), "{ok}");
    }
    for bad in [
        "",
        "-x",
        "Logseq",
        "../x",
        "a/b",
        "a b",
        ".hidden",
        "é",
        &"x".repeat(MAX_ID + 1),
    ] {
        assert!(!check_id(bad), "{bad:?}");
    }
}

#[test]
fn manifests_are_read_strictly() {
    let root = temp_dir("extensions");
    install(
        &root,
        "logseq",
        &manifest(r#""text""#, r#""note", "label", "note""#),
        Some("#!/bin/sh\n"),
    );
    let e = find(&root, "logseq").unwrap();
    assert_eq!(e.name, "Logseq");
    assert_eq!(e.read, vec![Read::Text]);
    assert_eq!(
        e.write,
        vec![Write::Label, Write::Note],
        "sorted, once each"
    );
    assert_eq!(e.timeout, Duration::from_secs(5));
    assert_eq!(e.args, vec!["--journal".to_owned()]);
    assert!(e.program.ends_with("run.sh"));
    assert!(
        e.program
            .starts_with(crate::sys::fs::canonicalize(&root).unwrap())
    );

    // Fields it doesn't know, another protocol, no command, no name.
    for (id, text) in [
        (
            "unknown-field",
            r#"{"protocol":1,"name":"x","command":["true"],"clipboard":true}"#,
        ),
        (
            "protocol-two",
            r#"{"protocol":2,"name":"x","command":["true"]}"#,
        ),
        ("no-command", r#"{"protocol":1,"name":"x","command":[]}"#),
        (
            "empty-program",
            r#"{"protocol":1,"name":"x","command":[" "]}"#,
        ),
        (
            "no-name",
            r#"{"protocol":1,"name":"  ","command":["true"]}"#,
        ),
        (
            "bad-permission",
            r#"{"protocol":1,"name":"x","command":["true"],"write":["delete"]}"#,
        ),
        ("not-json", "{"),
        // An option's look: `sandbox-exec` would take it as its own.
        (
            "option-program",
            r#"{"protocol":1,"name":"x","command":["-p","(version 1)(allow default)","/bin/sh"]}"#,
        ),
    ] {
        install(&root, id, text, None);
        assert!(find(&root, id).is_err(), "{id}");
    }
    // A program outside its folder.
    install(
        &root,
        "escapes",
        r#"{"protocol":1,"name":"x","command":["../logseq/run.sh"]}"#,
        None,
    );
    assert!(find(&root, "escapes").is_err());
    // Too large a manifest.
    install(
        &root,
        "large",
        &format!(
            r#"{{"protocol":1,"name":"x","command":["true"],"description":"{}"}}"#,
            "x".repeat(MAX_MANIFEST as usize)
        ),
        None,
    );
    assert!(find(&root, "large").is_err());
    // A bare name is found on PATH when run; the time allowed is bounded.
    install(
        &root,
        "bare",
        r#"{"protocol":1,"name":"Bare","command":["python3","-c","pass"],"timeout":100000}"#,
        None,
    );
    let bare = find(&root, "bare").unwrap();
    assert_eq!(bare.program, PathBuf::from("python3"));
    assert_eq!(bare.timeout, Duration::from_secs(MAX_TIMEOUT));
    assert!(bare.read.is_empty() && bare.write.is_empty());
    // Names that aren't ids, and folders not there.
    assert!(find(&root, "../escapes").is_err());
    assert!(find(&root, "missing").is_err());

    let (found, problems) = installed(&root);
    let names: Vec<&str> = found.iter().map(|e| e.id.as_str()).collect();
    assert_eq!(names, vec!["bare", "logseq"], "by name");
    assert_eq!(problems.len(), 10);
    assert!(problems.iter().any(|(id, _)| id == "escapes"));
    let _ = crate::sys::fs::remove_dir_all(root);
}

#[cfg(unix)]
#[test]
fn linked_extensions_are_passed_over() {
    let root = temp_dir("extensions");
    let elsewhere = temp_dir("elsewhere");
    install(&elsewhere, "real", &manifest("", ""), Some("#!/bin/sh\n"));
    std::os::unix::fs::symlink(elsewhere.join("real"), root.join("linked")).unwrap();
    assert!(find(&root, "linked").is_err());
    assert!(installed(&root).0.is_empty());
    // Nor a manifest that is a link.
    crate::sys::fs::create_dir_all(root.join("manifest-link")).unwrap();
    std::os::unix::fs::symlink(
        elsewhere.join("real").join(MANIFEST),
        root.join("manifest-link").join(MANIFEST),
    )
    .unwrap();
    assert!(find(&root, "manifest-link").is_err());
    let _ = crate::sys::fs::remove_dir_all(root);
    let _ = crate::sys::fs::remove_dir_all(elsewhere);
}

#[test]
fn requests_carry_only_what_the_extension_may_read() {
    let root = temp_dir("extensions");
    install(&root, "envelope", &manifest("", ""), Some("#!/bin/sh\n"));
    install(
        &root,
        "everything",
        &manifest(r#""text", "source""#, r#""mark""#),
        Some("#!/bin/sh\n"),
    );
    let (a, m) = (account(), mail());
    let source = b"From: ann@example.net\r\nSubject: Invoice 42\r\n\r\nPay me\r\n";
    let envelope = find(&root, "envelope").unwrap();
    let r = request(
        &envelope,
        &a,
        &m,
        Trigger::Rule,
        "incoming",
        Some("Invoices"),
        Some("Pay me"),
        Some(source),
    );
    let json = serde_json::to_value(&r).unwrap();
    assert_eq!(json["protocol"], 1);
    assert_eq!(json["event"], "message");
    assert_eq!(json["trigger"], "rule");
    assert_eq!(json["direction"], "incoming");
    assert_eq!(json["rule"], "Invoices");
    assert_eq!(json["account"]["email"], "me@example.com");
    assert_eq!(json["message"]["subject"], "Invoice 42");
    assert_eq!(json["message"]["message_id"], "<42@example.net>");
    assert_eq!(json["message"]["unread"], true);
    assert!(
        json["message"]["date"]
            .as_str()
            .unwrap()
            .starts_with("2026-")
    );
    assert!(json.get("text").is_none() && json.get("source").is_none());
    assert_eq!(json["may"], serde_json::json!([]));

    let everything = find(&root, "everything").unwrap();
    let r = request(
        &everything,
        &a,
        &m,
        Trigger::Menu,
        "sent",
        None,
        Some("Pay me"),
        Some(source),
    );
    let json = serde_json::to_value(&r).unwrap();
    assert_eq!(json["trigger"], "menu");
    assert!(json.get("rule").is_none());
    assert_eq!(json["text"], "Pay me");
    use base64::Engine as _;
    assert_eq!(
        base64::engine::general_purpose::STANDARD
            .decode(json["source"].as_str().unwrap())
            .unwrap(),
        source
    );
    assert_eq!(json["may"], serde_json::json!(["mark"]));
    // Bounded: a long text is cut on a character, a large source left out.
    let long = "é".repeat(MAX_TEXT);
    let r = request(
        &everything,
        &a,
        &m,
        Trigger::Menu,
        "incoming",
        None,
        Some(&long),
        Some(&vec![b'x'; MAX_SOURCE + 1]),
    );
    assert!(r.text.as_ref().unwrap().len() <= MAX_TEXT);
    assert!(r.source.is_none());
    let _ = crate::sys::fs::remove_dir_all(root);
}

#[test]
fn answers_do_only_what_the_extension_may() {
    let root = temp_dir("extensions");
    install(
        &root,
        "crm",
        &manifest("", r#""label", "note""#),
        Some("#!/bin/sh\n"),
    );
    let e = find(&root, "crm").unwrap();
    let reply = parse_reply(
        &e,
        br#"{"protocol": 1, "log": "Filed as #42\nX-Injected: yes",
            "actions": [
              {"type": "label", "name": " Ticket 42 "},
              {"type": "label", "name": "Ticket 42"},
              {"type": "note", "text": "Filed: https://crm.example/42\r\n"},
              {"type": "mark_read"},
              {"type": "delete_forever"},
              {"type": "label", "name": ""},
              {"type": "label", "name": "two\nlines"},
              {"type": "label", "name": "x", "color": "red"},
              {"type": "note", "text": "   "}
            ]}"#,
    )
    .unwrap();
    assert_eq!(
        reply.actions,
        vec![
            ReplyAction::Label {
                name: "Ticket 42".into()
            },
            ReplyAction::Note {
                text: "Filed: https://crm.example/42".into()
            },
        ]
    );
    // Not allowed (mark), unknown (delete), empty, two lines, unknown
    // fields, an empty note.
    assert_eq!(reply.refused, 6);
    assert_eq!(reply.log.as_deref(), Some("Filed as #42 X-Injected: yes"));
    assert_eq!(
        reply.changes(),
        vec![Change::Label("Ticket 42".into(), true)]
    );
    assert_eq!(
        reply.notes(),
        vec!["Filed: https://crm.example/42".to_owned()]
    );

    // Nothing said is nothing asked.
    assert_eq!(parse_reply(&e, b"").unwrap(), Reply::default());
    assert_eq!(parse_reply(&e, b" \n").unwrap(), Reply::default());
    // Not JSON, not text, another protocol.
    assert!(parse_reply(&e, b"Filed!").is_err());
    assert!(parse_reply(&e, b"\xff\xfe").is_err());
    assert!(parse_reply(&e, br#"{"protocol": 2, "actions": []}"#).is_err());
    // At most `MAX_ACTIONS`.
    let many: Vec<String> = (0..MAX_ACTIONS + 5)
        .map(|i| format!(r#"{{"type":"label","name":"L{i}"}}"#))
        .collect();
    let reply = parse_reply(
        &e,
        format!(r#"{{"actions":[{}]}}"#, many.join(",")).as_bytes(),
    )
    .unwrap();
    assert_eq!(reply.actions.len(), MAX_ACTIONS);
    assert_eq!(reply.refused, 5);
    let _ = crate::sys::fs::remove_dir_all(root);
}

#[test]
fn notes_are_added_to_not_replaced() {
    assert_eq!(added_note(None, "Filed as #42"), "Filed as #42");
    assert_eq!(added_note(Some("  "), "Filed as #42"), "Filed as #42");
    assert_eq!(
        added_note(Some("Call Ann back"), "Filed as #42"),
        "Call Ann back\n\nFiled as #42"
    );
    assert_eq!(
        added_note(Some("Call Ann back\n\nFiled as #42"), "Filed as #42"),
        "Call Ann back\n\nFiled as #42",
        "once"
    );
}

#[test]
fn extensions_run_only_once_allowed_as_they_are() {
    let data = temp_dir("mail-test");
    let store = Store::open(&data).unwrap();
    let root = dir_for(&store);
    install(
        &root,
        "logseq",
        &manifest(r#""text""#, r#""note""#),
        Some("#!/bin/sh\n"),
    );
    let e = find(&root, "logseq").unwrap();
    assert!(!approved(&store, &e));
    approve(&store, ["logseq", "not-installed"]);
    assert!(approved(&store, &e));
    // A manifest changing what it reads asks again.
    install(
        &root,
        "logseq",
        &manifest(r#""text", "source""#, r#""note""#),
        None,
    );
    let changed = find(&root, "logseq").unwrap();
    assert!(!approved(&store, &changed));
    approve(&store, ["logseq"]);
    assert!(approved(&store, &changed));
    assert_eq!(load(&store).len(), 1, "the earlier allowance replaced");
    revoke(&store, "logseq");
    assert!(!approved(&store, &changed));
    // Kept to this computer: never shared, never backed up.
    assert_eq!(
        crate::manage::backend::settings_sync::Group::of(APPROVED_PREFERENCE),
        None
    );
    drop(store);
    let _ = crate::sys::fs::remove_dir_all(data);
}

#[test]
fn the_environment_holds_nothing_of_picachos() {
    let root = temp_dir("extensions");
    install(&root, "logseq", &manifest("", ""), Some("#!/bin/sh\n"));
    let e = find(&root, "logseq").unwrap();
    let data = root.join("logseq/data");
    let env = environment(&e, &data);
    for (k, _) in &env {
        assert!(
            KEPT_ENVIRONMENT.contains(&k.as_str())
                || [
                    "TMPDIR",
                    "TEMP",
                    "TMP",
                    "PICACHO_EXTENSION_DATA",
                    "PICACHO_EXTENSION_ID",
                    "PICACHO_EXTENSION_PROTOCOL"
                ]
                .contains(&k.as_str()),
            "{k}"
        );
    }
    assert!(
        env.iter()
            .any(|(k, v)| k == "PICACHO_EXTENSION_ID" && v == "logseq")
    );
    assert!(
        env.iter()
            .any(|(k, v)| k == "PICACHO_EXTENSION_PROTOCOL" && v == "1")
    );
    let _ = crate::sys::fs::remove_dir_all(root);
}

#[cfg(unix)]
mod running {
    use super::*;

    /// The script answers with a label naming its id, a note with its
    /// folder and what it read of the request, and its environment's
    /// size in the log.
    const ECHO: &str = r#"#!/bin/sh
request=$(cat)
case "$request" in
  *'"subject":"Invoice 42"'*) seen=yes ;;
  *) seen=no ;;
esac
printf '{"protocol":1,"log":"%s %s %s","actions":[{"type":"label","name":"%s"},{"type":"note","text":"%s"}]}' \
  "$seen" "${CARGO_PKG_NAME:-clean}" "$1" "$PICACHO_EXTENSION_ID" "$(pwd)"
"#;

    #[test]
    fn an_extension_gets_the_message_and_answers() {
        let root = temp_dir("extensions");
        install(
            &root,
            "echo",
            &manifest("", r#""label", "note""#),
            Some(ECHO),
        );
        let e = find(&root, "echo").unwrap();
        let r = request(
            &e,
            &account(),
            &mail(),
            Trigger::Rule,
            "incoming",
            None,
            None,
            None,
        );
        let reply = run(&e, r).unwrap();
        assert_eq!(reply.log.as_deref(), Some("yes clean --journal"));
        assert_eq!(
            reply.actions[0],
            ReplyAction::Label {
                name: "echo".into()
            }
        );
        // It ran in its own data folder, made private.
        let data = crate::sys::fs::canonicalize(root.join("echo/data")).unwrap();
        assert_eq!(
            reply.actions[1],
            ReplyAction::Note {
                text: data.to_string_lossy().into_owned()
            }
        );
        let _ = crate::sys::fs::remove_dir_all(root);
    }

    #[test]
    fn failures_say_why_and_runaways_are_stopped() {
        let root = temp_dir("extensions");
        let quick = |id: &str, script: &str, timeout: u64| {
            install(
                &root,
                id,
                &format!(
                    r#"{{"protocol":1,"name":"{id}","command":["./run.sh"],"write":["mark"],"timeout":{timeout}}}"#
                ),
                Some(script),
            );
            let e = find(&root, id).unwrap();
            let r = request(
                &e,
                &account(),
                &mail(),
                Trigger::Rule,
                "incoming",
                None,
                None,
                None,
            );
            run(&e, r)
        };
        // A status other than 0, with the first line of what it said.
        let failed = quick(
            "fails",
            "#!/bin/sh\ncat >/dev/null\necho '' >&2\necho 'No API token' >&2\nexit 3\n",
            5,
        )
        .unwrap_err();
        assert!(format!("{failed:#}").contains("No API token"), "{failed:#}");
        // Too long, with a program it started holding its output open:
        // the whole group is stopped.
        let started = web_time::Instant::now();
        let slow = quick("slow", "#!/bin/sh\nsleep 30 &\nsleep 30\n", 1).unwrap_err();
        assert!(format!("{slow:#}").contains("took too long"), "{slow:#}");
        assert!(started.elapsed() < Duration::from_secs(10));
        // Too much said: stopped at once.
        let started = web_time::Instant::now();
        assert!(quick("chatty", "#!/bin/sh\nyes '{}'\n", 30).is_err());
        assert!(started.elapsed() < Duration::from_secs(10));
        // Not reading its input at all is fine; neither is a huge answer
        // needed to say nothing.
        assert_eq!(
            quick("silent", "#!/bin/sh\nexit 0\n", 5).unwrap(),
            Reply::default()
        );
        // A program that isn't there didn't start: a rule tries again.
        install(
            &root,
            "missing",
            r#"{"protocol":1,"name":"Missing","command":["/nonexistent/picacho-extension"]}"#,
            None,
        );
        let e = find(&root, "missing").unwrap();
        let r = request(
            &e,
            &account(),
            &mail(),
            Trigger::Rule,
            "incoming",
            None,
            None,
            None,
        );
        let err = run(&e, r).unwrap_err();
        assert!(err.downcast_ref::<NotStarted>().is_some());
        let _ = crate::sys::fs::remove_dir_all(root);
    }
}

#[test]
fn writes_to_names_only_folders_outside_picachos_data() {
    let data = temp_dir("mail-test");
    let root = dir_in(&data);
    let notes = temp_dir("vault");
    let notes_text = notes.to_string_lossy().into_owned();
    let write = |id: &str, writes_to: &str, network: bool| {
        install(
            &root,
            id,
            &format!(
                r#"{{"protocol":1,"name":"{id}","command":["true"],"network":{network},"writes_to":[{writes_to}]}}"#
            ),
            None,
        );
        find(&root, id)
    };
    let ok = write("vault", &format!("{notes_text:?}"), true).unwrap();
    assert_eq!(
        ok.writes_to,
        vec![crate::sys::fs::canonicalize(&notes).unwrap()]
    );
    assert!(ok.network);
    for (id, bad) in [
        (
            "inside-data",
            format!("{:?}", data.join("extensions").to_string_lossy()),
        ),
        (
            "holding-data",
            format!("{:?}", data.parent().unwrap().to_string_lossy()),
        ),
        ("missing", r#""/nonexistent/picacho-vault""#.to_owned()),
        ("relative", r#""vault""#.to_owned()),
        ("dotdot", format!("{:?}", format!("{notes_text}/../x"))),
        ("disk", r#""/""#.to_owned()),
    ] {
        assert!(write(id, &bad, false).is_err(), "{id}");
    }
    // What it may reach is part of what's allowed: changing it asks again.
    let store = Store::open(&data).unwrap();
    approve(&store, ["vault"]);
    assert!(approved(&store, &find(&root, "vault").unwrap()));
    let offline = write("vault", &format!("{notes_text:?}"), false).unwrap();
    assert!(!approved(&store, &offline));
    drop(store);
    let _ = crate::sys::fs::remove_dir_all(data);
    let _ = crate::sys::fs::remove_dir_all(notes);
}

#[test]
fn the_seatbelt_profile_allows_only_its_folders() {
    let profile = confine::seatbelt::profile(
        &[
            PathBuf::from("/Users/ana/Library/Picacho/extensions/x/data"),
            PathBuf::from("/Users/ana/Notes \"vault\""),
        ],
        false,
    );
    assert!(profile.starts_with("(version 1)\n(allow default)\n(deny file-write*)\n"));
    assert!(profile.contains(r#"(subpath "/Users/ana/Library/Picacho/extensions/x/data")"#));
    assert!(
        profile.contains(r#"(subpath "/Users/ana/Notes \"vault\"")"#),
        "{profile}"
    );
    assert!(profile.contains("(deny network-outbound (remote ip))"));
    let online = confine::seatbelt::profile(&[PathBuf::from("/x\n(allow file-write*)")], true);
    assert!(!online.contains("network"));
    assert!(
        !online.contains("\n(allow file-write*)\""),
        "no line breaks: {online}"
    );
}

#[cfg(target_os = "linux")]
mod landlock {
    use super::*;

    /// Tries to write in its data folder, in `$1` (a folder it may write
    /// to or not) and in `$2` (one it never may), and to connect to the
    /// port in `$3`; answers with what worked.
    const PROBE: &str = r#"#!/bin/sh
cat >/dev/null
r=""
echo x > "$PICACHO_EXTENSION_DATA/mine" 2>/dev/null && r="${r}data "
echo x > "$1/allowed" 2>/dev/null && r="${r}writes_to "
echo x > "$2/elsewhere" 2>/dev/null && r="${r}elsewhere "
python3 -I -c "import socket,sys; socket.create_connection(('127.0.0.1', int(sys.argv[1])), 2)" "$3" 2>/dev/null && r="${r}network "
printf '{"log":"%s"}' "$r"
"#;

    #[test]
    fn landlock_keeps_an_extension_to_its_folders_and_off_the_network() {
        let abi = confine::landlock::abi();
        if abi < 1 {
            // No Landlock in this kernel: nothing to check here.
            return;
        }
        let data = temp_dir("mail-test");
        let root = dir_in(&data);
        let vault = temp_dir("vault");
        let elsewhere = temp_dir("elsewhere");
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        crate::sys::thread::spawn(move || {
            for c in listener.incoming() {
                drop(c);
            }
        });
        let run_with = |id: &str, network: bool, writes_to: Option<&Path>| {
            let writes = writes_to
                .map(|p| format!("{:?}", p.to_string_lossy()))
                .unwrap_or_default();
            install(
                &root,
                id,
                &format!(
                    r#"{{"protocol":1,"name":"{id}","command":["./run.sh",{:?},{:?},"{port}"],"network":{network},"writes_to":[{writes}]}}"#,
                    vault.to_string_lossy(),
                    elsewhere.to_string_lossy()
                ),
                Some(PROBE),
            );
            let e = find(&root, id).unwrap();
            let r = request(
                &e,
                &account(),
                &mail(),
                Trigger::Rule,
                "incoming",
                None,
                None,
                None,
            );
            run(&e, r).unwrap().log.unwrap_or_default()
        };
        let confined = run_with("confined", false, None);
        assert!(confined.contains("data"), "{confined}");
        assert!(!confined.contains("writes_to"), "{confined}");
        assert!(!confined.contains("elsewhere"), "{confined}");
        assert!(!elsewhere.join("elsewhere").exists());
        if abi >= 4 {
            assert!(!confined.contains("network"), "{confined}");
        }
        let allowed = run_with("allowed", true, Some(&vault));
        assert!(
            allowed.contains("data") && allowed.contains("writes_to"),
            "{allowed}"
        );
        assert!(!allowed.contains("elsewhere"), "{allowed}");
        assert!(allowed.contains("network"), "{allowed}");
        assert!(vault.join("allowed").exists());
        assert!(confine::available().files);
        for dir in [data, vault, elsewhere] {
            let _ = crate::sys::fs::remove_dir_all(dir);
        }
    }
}
