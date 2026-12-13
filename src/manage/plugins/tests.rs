//! Plugins: manifests read strictly, modules run confined (memory, work,
//! imports), answers checked against what a plugin may do, and packages
//! installed, allowed and removed. Modules are written in WebAssembly's
//! text format.
use super::*;
use crate::manage::model::Provider;
use crate::manage::vault::MemoryKeys;
use std::sync::Arc;

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("{name}-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn backend() -> (PathBuf, Arc<Backend>) {
    let path = temp_dir("picacho-plugins");
    let store = Store::open_with_keys(&path, Arc::new(MemoryKeys::default())).unwrap();
    (path, Arc::new(Backend::new(Arc::new(store))))
}

/// `text` as a WebAssembly text string's contents.
fn wat_string(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'"' | b'\\' => format!("\\{b:02x}"),
            0x20..=0x7e => (b as char).to_string(),
            _ => format!("\\{b:02x}"),
        })
        .collect()
}

/// A plugin module whose `picacho_handle` runs `body` (with `answer`, the
/// JSON it may respond with, at offset 0, and `$len` its length).
fn module(answer: &str, body: &str) -> String {
    format!(
        r#"(module
  (import "picacho" "respond" (func $respond (param i32 i32)))
  (import "picacho" "call" (func $call (param i32 i32) (result i32)))
  (import "picacho" "result" (func $result (param i32)))
  (memory (export "memory") 1)
  (global $heap (mut i32) (i32.const 16384))
  (global $len i32 (i32.const {len}))
  (data (i32.const 0) "{data}")
  (func (export "picacho_alloc") (param $n i32) (result i32)
    (local $p i32)
    (local.set $p (global.get $heap))
    (global.set $heap (i32.add (global.get $heap) (local.get $n)))
    (local.get $p))
  (func (export "picacho_handle") (param $in i32) (param $inlen i32) (result i32)
    (local $n i32)
    {body}
    (i32.const 0)))"#,
        len = answer.len(),
        data = wat_string(answer),
    )
}

/// A module that answers every event with `answer`.
fn responder(answer: &str) -> String {
    module(answer, "(call $respond (i32.const 0) (global.get $len))")
}

fn manifest(extra: &str) -> String {
    manifest_slots("", extra)
}

/// A manifest with a panel, badges and `slots` besides, and `extra`
/// fields.
fn manifest_slots(slots: &str, extra: &str) -> String {
    format!(
        r#"{{"manifest_version": 1, "id": "tracker", "name": "Tracker", "version": "1.0",
            "description": "Files issues.",
            "slots": {{"panel": {{"title": "Issues"}}, "badges": true{slots}}}{extra}}}"#
    )
}

/// `p`'s access with the grant it gets when first allowed.
fn first_access(p: &Plugin) -> Access {
    Grant {
        digest: p.digest(),
        ..Grant::default()
    }
    .access(p)
}

/// Installs plugin `id` in `root` with `manifest` and `wat` as its module.
fn install(root: &Path, id: &str, manifest: &str, wat: &str) {
    let dir = root.join(id);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(MANIFEST), manifest).unwrap();
    std::fs::write(dir.join(MODULE), wat).unwrap();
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
        subject: "Order 42 is late".into(),
        message_id: "<42@example.net>".into(),
        date: 1_790_000_000,
        unread: true,
        ..Mail::default()
    }
}

fn parse_manifest(text: &str) -> Result<Plugin> {
    manifest::parse(text.as_bytes(), Path::new("/tmp/tracker"), "00".into())
}

#[test]
fn a_manifest_is_read_strictly() {
    let p = parse_manifest(&manifest(
        r#", "permissions": ["message.text", "message.label"], "optional_permissions": ["message.note"],
           "host_permissions": ["api.example.com", "*.example.net"],
           "optional_host_permissions": ["uploads.example.com"],
           "settings": [{"key": "token", "label": "Token", "secret": true}]"#,
    ))
    .unwrap();
    assert_eq!(p.id, "tracker");
    assert_eq!(p.panel_title(), "Issues");
    assert!(p.sees_envelopes());
    assert_eq!(p.hosts, ["*.example.net", "api.example.com"]);
    assert_eq!(
        p.asks(),
        [
            (Ask::Permission(Permission::MessageText), false),
            (Ask::Permission(Permission::MessageLabel), false),
            (Ask::Host("*.example.net".into()), false),
            (Ask::Host("api.example.com".into()), false),
            (Ask::Permission(Permission::MessageNote), true),
            (Ask::Host("uploads.example.com".into()), true),
        ]
    );
    for bad in [
        // Unknown fields, a bad id, an unknown permission.
        manifest(r#", "exec": "rm -rf /""#),
        manifest("").replace(r#""id": "tracker""#, r#""id": "../up""#),
        manifest(r#", "permissions": ["files.read"]"#),
        // Required and optional at once.
        manifest(r#", "permissions": ["message.note"], "optional_permissions": ["message.note"]"#),
        // An address, a port or a bare name isn't a host it may reach.
        manifest(r#", "host_permissions": ["10.0.0.1"]"#),
        manifest(r#", "host_permissions": ["example.com:8443"]"#),
        manifest(r#", "optional_host_permissions": ["localhost"]"#),
        manifest(r#", "host_permissions": ["*.*.example.com"]"#),
        // Drafts without composer buttons; an icon not offered.
        manifest(r#", "optional_permissions": ["draft.read"]"#),
        manifest_slots(
            r#", "composer": [{"id": "a", "label": "A", "icon": "skull"}]"#,
            "",
        ),
        // Slots outside `slots`.
        manifest(r#", "panel": {}"#),
        // Nothing added at all.
        r#"{"manifest_version": 1, "id": "tracker", "name": "Tracker"}"#.to_owned(),
    ] {
        assert!(parse_manifest(&bad).is_err(), "{bad}");
    }
}

#[test]
fn the_manifest_version_and_picacho_version_are_checked_first() {
    let newer = manifest(r#", "something_new": true"#)
        .replace(r#""manifest_version": 1"#, r#""manifest_version": 2"#);
    assert_eq!(
        parse_manifest(&newer).unwrap_err().to_string(),
        t!("plugins-newer-manifest", version = 2)
    );
    let old = manifest("").replace(r#""manifest_version": 1, "#, "");
    assert!(parse_manifest(&old).is_err());
    assert!(parse_manifest(&manifest(r#", "min_picacho_version": "0.1""#)).is_ok());
    assert_eq!(
        parse_manifest(&manifest(r#", "min_picacho_version": "99.0.0""#))
            .unwrap_err()
            .to_string(),
        t!("plugins-needs-newer-picacho", version = "99.0.0")
    );
    assert!(parse_manifest(&manifest(r#", "min_picacho_version": "soon""#)).is_err());
    assert_eq!(manifest::version_numbers("1.2"), Some([1, 2, 0]));
    assert_eq!(manifest::version_numbers("1.2.3-beta.1"), Some([1, 2, 3]));
    assert_eq!(manifest::version_numbers("1.2.3.4"), None);
}

#[test]
fn allowing_holds_until_the_code_or_permissions_change() {
    let p = parse_manifest(&manifest("")).unwrap();
    let mut described = p.clone();
    described.description = "Other words.".into();
    assert_eq!(p.digest(), described.digest());
    let mut updated = p.clone();
    updated.module_digest = "01".into();
    assert_ne!(p.digest(), updated.digest());
    let mut more = p.clone();
    more.permissions.push(Permission::MessageNote);
    assert_ne!(p.digest(), more.digest());
    let mut optional = p.clone();
    optional.optional_permissions.push(Permission::MessageNote);
    assert_ne!(p.digest(), optional.digest());
    let mut wider = p.clone();
    wider.hosts.push("api.example.com".into());
    assert_ne!(p.digest(), wider.digest());
}

#[test]
fn required_permissions_start_on_optional_ones_off_and_each_can_change() -> Result<()> {
    let (path, b) = backend();
    let root = dir_for(&b.store);
    install(
        &root,
        "tracker",
        &manifest(
            r#", "permissions": ["message.label"], "optional_permissions": ["message.note"],
               "host_permissions": ["api.example.com"], "optional_host_permissions": ["uploads.example.com"]"#,
        ),
        &responder("{}"),
    );
    let p = find(&root, "tracker")?;
    let label = Ask::Permission(Permission::MessageLabel);
    let note = Ask::Permission(Permission::MessageNote);
    let uploads = Ask::Host("uploads.example.com".into());
    // Not allowed: nothing to choose.
    assert!(set_choice(&b.store, &p, &note, true).is_err());
    allow(&b.store, &p)?;
    let access = grant_for(&b.store, &p).unwrap().access(&p);
    assert_eq!(access.permissions, [Permission::MessageLabel].into());
    assert_eq!(access.hosts, ["api.example.com"]);
    // Each turned on or off on its own.
    set_choice(&b.store, &p, &note, true)?;
    set_choice(&b.store, &p, &label, false)?;
    set_choice(&b.store, &p, &uploads, true)?;
    let access = grant_for(&b.store, &p).unwrap().access(&p);
    assert_eq!(access.permissions, [Permission::MessageNote].into());
    assert_eq!(access.hosts, ["api.example.com", "uploads.example.com"]);
    // Kept while it isn't allowed, and when it's allowed again.
    revoke(&b.store, "tracker")?;
    assert!(grant_for(&b.store, &p).is_none());
    allow(&b.store, &p)?;
    let access = grant_for(&b.store, &p).unwrap().access(&p);
    assert_eq!(access.permissions, [Permission::MessageNote].into());
    // Something it doesn't ask for is never granted.
    let star = Ask::Permission(Permission::MessageStar);
    set_choice(&b.store, &p, &star, true)?;
    assert!(!grant_for(&b.store, &p).unwrap().allows(&p, &star));
    let _ = std::fs::remove_dir_all(path);
    Ok(())
}

fn run_module(
    wat: &str,
    input: &str,
    fuel: u64,
) -> Result<(Vec<u8>, host::HostState), host::Stopped> {
    let module = host::compile(&format!("test-{}", uuid::Uuid::new_v4()), wat.as_bytes())?;
    let state = host::HostState::new("tracker", Vec::new(), Instant::now() + DEADLINE);
    host::run(&module, state, input.as_bytes(), fuel)
}

#[test]
fn a_module_answers_through_respond() {
    let (out, _) = run_module(&responder(r#"{"notice":"hi"}"#), "{}", FUEL).unwrap();
    assert_eq!(out, br#"{"notice":"hi"}"#);
}

#[test]
fn a_module_keeps_what_it_sets() {
    let set = r#"{"op":"set","key":"seen","value":"42"}"#;
    let get = r#"{"op":"get","key":"seen"}"#;
    let wat = module(
        &format!("{set}{get}"),
        &format!(
            "(drop (call $call (i32.const 0) (i32.const {set_len})))
             (call $result (i32.const 8192))
             (local.set $n (call $call (i32.const {set_len}) (i32.const {get_len})))
             (call $result (i32.const 8192))
             (call $respond (i32.const 8192) (local.get $n))",
            set_len = set.len(),
            get_len = get.len(),
        ),
    );
    let (out, state) = run_module(&wat, "{}", FUEL).unwrap();
    assert_eq!(out, br#"{"ok":"42"}"#);
    assert!(state.storage_changed);
    assert_eq!(state.storage.get("seen").map(String::as_str), Some("42"));
}

#[test]
fn a_module_without_hosts_reaches_nothing() {
    let request = r#"{"op":"http","request":{"url":"https://api.example.com/"}}"#;
    let wat = module(
        request,
        "(local.set $n (call $call (i32.const 0) (global.get $len)))
         (call $result (i32.const 8192))
         (call $respond (i32.const 8192) (local.get $n))",
    );
    let (out, _) = run_module(&wat, "{}", FUEL).unwrap();
    assert_eq!(out, br#"{"error":"host-not-allowed"}"#);
}

#[test]
fn work_and_memory_are_bounded() {
    let spin = module("", "(loop $forever (br $forever))");
    assert!(matches!(
        run_module(&spin, "{}", 1_000_000),
        Err(host::Stopped::TooMuchWork)
    ));
    // Growing past the bound fails (-1) rather than taking the memory.
    let greedy = module(
        "{}",
        "(if (i32.ne (memory.grow (i32.const 2000)) (i32.const -1)) (then unreachable))
         (call $respond (i32.const 0) (global.get $len))",
    );
    assert_eq!(run_module(&greedy, "{}", FUEL).unwrap().0, b"{}");
}

#[test]
fn a_module_reaching_for_more_than_picacho_is_refused() {
    let wasi = r#"(module
      (import "wasi_snapshot_preview1" "fd_write" (func (param i32 i32 i32 i32) (result i32)))
      (memory (export "memory") 1)
      (func (export "picacho_alloc") (param i32) (result i32) (i32.const 0))
      (func (export "picacho_handle") (param i32 i32) (result i32) (i32.const 0)))"#;
    assert!(matches!(
        host::compile("wasi", wasi.as_bytes()),
        Err(host::Stopped::Invalid(_))
    ));
    let bare = r#"(module (memory (export "memory") 1))"#;
    assert!(matches!(
        host::compile("bare", bare.as_bytes()),
        Err(host::Stopped::Invalid(_))
    ));
    assert!(matches!(
        host::compile("junk", b"not wasm"),
        Err(host::Stopped::Invalid(_))
    ));
}

#[test]
fn answers_are_checked_against_what_the_plugin_may_do() {
    let p = parse_manifest(&manifest(
        r#", "permissions": ["message.label"], "optional_permissions": ["message.star"],
           "optional_host_permissions": ["uploads.example.com"]"#,
    ))
    .unwrap();
    let access = first_access(&p);
    let asked: BTreeSet<String> = ["m1".to_owned()].into();
    let answer = br#"{
        "panel": [{"type": "heading", "text": "ENG-42"}, {"type": "frobnicate"},
                  {"type": "link", "text": "x", "url": "javascript:alert(1)"},
                  {"type": "button", "text": "File", "action": "file"}],
        "badges": {"m1": [{"text": "Open", "tone": "info"}], "m2": [{"text": "Not asked"}]},
        "actions": [{"type": "label", "name": "Filed"}, {"type": "star"}],
        "compose": [{"type": "insert", "text": "hi"}],
        "notice": "Filed\nas ENG-42",
        "open": "https://tracker.example.com/ENG-42",
        "ask": {"permissions": ["message.star", "message.label", "files.read"],
                "hosts": ["uploads.example.com", "evil.example"]}
    }"#;
    // Asked to draw: the panel, but no changes to the message.
    let drawn = parse_response(&p, &access, "panel", &asked, answer).unwrap();
    let panel = drawn.panel.unwrap();
    assert_eq!(panel.nodes.len(), 2);
    assert_eq!(panel.dropped, 2);
    assert!(panel.has_action("file"));
    assert!(drawn.actions.is_empty());
    assert!(drawn.compose.is_empty());
    assert!(drawn.open.is_none());
    assert!(drawn.ask.is_empty(), "asked only after a press");
    assert_eq!(drawn.notice.as_deref(), Some("Filed as ENG-42"));
    // A press: the label it may add, not the star it may not.
    let pressed = parse_response(&p, &access, "action", &asked, answer).unwrap();
    assert_eq!(
        pressed.actions,
        [ReplyAction::Label {
            name: "Filed".into()
        }]
    );
    assert_eq!(
        pressed.open.as_deref(),
        Some("https://tracker.example.com/ENG-42")
    );
    // What it may ask for: optional, declared, not had yet.
    assert_eq!(
        pressed.ask,
        [
            Ask::Permission(Permission::MessageStar),
            Ask::Host("uploads.example.com".into())
        ]
    );
    // Rules may change the message too, as granted.
    let ruled = parse_response(&p, &access, "rule", &asked, answer).unwrap();
    assert_eq!(ruled.actions.len(), 1);
    assert!(ruled.panel.is_none() && ruled.open.is_none() && ruled.ask.is_empty());
    // Badges only for the messages asked about.
    let badges = parse_response(&p, &access, "badges", &asked, answer).unwrap();
    assert_eq!(badges.badges.len(), 1);
    assert_eq!(badges.badges["m1"][0].text, "Open");
    assert!(badges.panel.is_none());
    assert!(parse_response(&p, &access, "panel", &asked, b"not json").is_err());
    assert_eq!(
        parse_response(&p, &access, "panel", &asked, b"  ").unwrap(),
        Response::default()
    );
}

#[test]
fn a_composer_answer_writes_only_with_draft_write() {
    let with = |extra: &str| {
        parse_manifest(&manifest_slots(
            r#", "composer": [{"id": "link", "label": "Insert link", "icon": "link"}]"#,
            extra,
        ))
        .unwrap()
    };
    let answer = br#"{"compose": [{"type": "insert", "text": "See ENG-42"},
        {"type": "add_cc", "address": "pm@example.com"}, {"type": "add_to", "address": "no address"},
        {"type": "set_subject", "subject": "two\nlines"}]}"#;
    let none = BTreeSet::new();
    let without = with("");
    let refused =
        parse_response(&without, &first_access(&without), "compose", &none, answer).unwrap();
    assert!(refused.compose.is_empty());
    assert_eq!(refused.refused, 4);
    // Optional, and not turned on yet: refused too.
    let optional = with(r#", "optional_permissions": ["draft.write"]"#);
    let refused = parse_response(
        &optional,
        &first_access(&optional),
        "compose",
        &none,
        answer,
    )
    .unwrap();
    assert!(refused.compose.is_empty());
    let required = with(r#", "permissions": ["draft.write"]"#);
    let allowed = parse_response(
        &required,
        &first_access(&required),
        "compose",
        &none,
        answer,
    )
    .unwrap();
    assert_eq!(
        allowed.compose,
        [
            ComposeEdit::Insert {
                text: "See ENG-42".into()
            },
            ComposeEdit::AddCc {
                address: "pm@example.com".into()
            },
        ]
    );
}

#[test]
fn panels_are_bounded() {
    let deep = serde_json::json!([{"type": "section", "children": [
        {"type": "section", "children": [
            {"type": "row", "children": [
                {"type": "section", "children": [{"type": "text", "text": "too deep"}]}]}]}]}]);
    let panel = ui::panel(serde_json::from_value(deep).unwrap());
    // The section too deep, and its text.
    assert_eq!(panel.dropped, 2);
    let many: Vec<serde_json::Value> = (0..500)
        .map(|i| serde_json::json!({"type": "text", "text": format!("line {i}")}))
        .collect();
    let panel = ui::panel(many);
    assert_eq!(panel.nodes.len(), 200);
    assert_eq!(panel.dropped, 300);
}

fn write_zip(path: &Path, files: &[(&str, &[u8])]) {
    use std::io::Write as _;
    let mut zip = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
    let options =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for (name, content) in files {
        zip.start_file(*name, options).unwrap();
        zip.write_all(content).unwrap();
    }
    zip.finish().unwrap();
}

#[test]
fn a_package_installs_runs_once_allowed_and_is_removed() -> Result<()> {
    let (path, b) = backend();
    let package = path.join("tracker.zip");
    let answer = r#"{"panel": [{"type": "heading", "text": "No issue yet"}]}"#;
    write_zip(
        &package,
        &[
            ("tracker/plugin.json", manifest("").as_bytes()),
            ("tracker/plugin.wasm", responder(answer).as_bytes()),
            ("tracker/README.md", b"kept out"),
        ],
    );
    let p = install_package(&b.store, &package)?;
    assert_eq!(p.id, "tracker");
    assert!(!dir_for(&b.store).join("tracker/README.md").exists());
    let event = || Event::Panel {
        account: account(),
        mail: mail(),
        text: None,
    };
    // Installed isn't allowed.
    assert!(run(&b, "tracker", event()).is_err());
    allow(&b.store, &p)?;
    let drawn = run(&b, "tracker", event())?;
    assert_eq!(
        drawn.panel.unwrap().nodes,
        [ui::Node::Heading("No issue yet".into())]
    );
    // Kept to another account, it isn't given this one's mail.
    set_accounts(&b.store, "tracker", Some(["other".to_owned()].into()))?;
    assert!(run(&b, "tracker", event()).is_err());
    set_accounts(&b.store, "tracker", None)?;
    // Its code changed: allowed no longer.
    std::fs::write(
        dir_for(&b.store).join("tracker").join(MODULE),
        responder("{}"),
    )?;
    assert!(run(&b, "tracker", event()).is_err());
    let changed = find(&dir_for(&b.store), "tracker")?;
    assert!(grant_for(&b.store, &changed).is_none());
    remove(&b.store, "tracker")?;
    assert!(!dir_for(&b.store).join("tracker").exists());
    assert!(grants(&b.store).is_empty());
    let _ = std::fs::remove_dir_all(path);
    Ok(())
}

#[test]
fn badges_go_only_for_the_accounts_allowed() -> Result<()> {
    let (path, b) = backend();
    let root = dir_for(&b.store);
    let m = mail();
    let answer = format!(
        r#"{{"badges": {{"{}": [{{"text": "Late", "tone": "warning"}}]}}}}"#,
        m.id
    );
    install(&root, "tracker", &manifest(""), &responder(&answer));
    allow(&b.store, &find(&root, "tracker")?)?;
    let badges = run(
        &b,
        "tracker",
        Event::Badges {
            mail: vec![(account(), m.clone())],
        },
    )?;
    assert_eq!(badges.badges[&m.id][0].tone, ui::Tone::Warning);
    set_accounts(&b.store, "tracker", Some(BTreeSet::new()))?;
    let none = run(
        &b,
        "tracker",
        Event::Badges {
            mail: vec![(account(), m)],
        },
    )?;
    assert!(none.badges.is_empty());
    let _ = std::fs::remove_dir_all(path);
    Ok(())
}

#[test]
fn what_a_plugin_keeps_stays_between_events() -> Result<()> {
    let (path, b) = backend();
    let root = dir_for(&b.store);
    let set = r#"{"op":"set","key":"count","value":"1"}"#;
    install(
        &root,
        "tracker",
        &manifest(""),
        &module(
            set,
            "(drop (call $call (i32.const 0) (global.get $len)))
             (call $result (i32.const 8192))",
        ),
    );
    allow(&b.store, &find(&root, "tracker")?)?;
    run(
        &b,
        "tracker",
        Event::Panel {
            account: account(),
            mail: mail(),
            text: None,
        },
    )?;
    assert_eq!(
        storage(&b.store, "tracker")
            .get("count")
            .map(String::as_str),
        Some("1")
    );
    remove(&b.store, "tracker")?;
    assert!(storage(&b.store, "tracker").is_empty());
    let _ = std::fs::remove_dir_all(path);
    Ok(())
}

/// The example plugin's manifest (plugins/github-issues) is one Picacho
/// takes.
#[test]
fn the_example_plugins_manifest_is_valid() {
    let text = include_str!("../../../plugins/github-issues/plugin.json");
    let p = parse_manifest(&text.replace("github-issues", "tracker")).unwrap();
    assert_eq!(p.hosts, ["api.github.com"]);
    assert!(p.panel.is_some() && p.badges && p.composer.len() == 1 && p.rules.len() == 1);
}

#[test]
fn an_organizations_policy_turns_plugins_off() -> Result<()> {
    let (path, b) = backend();
    let root = dir_for(&b.store);
    install(&root, "tracker", &manifest(""), &responder("{}"));
    allow(&b.store, &find(&root, "tracker")?)?;
    let _policy = crate::manage::policy::testing::set(crate::manage::policy::Policy {
        disable_plugins: true,
        ..Default::default()
    });
    let refused = run(
        &b,
        "tracker",
        Event::Panel {
            account: account(),
            mail: mail(),
            text: None,
        },
    )
    .unwrap_err();
    assert_eq!(refused.to_string(), t!("plugins-turned-off"));
    let package = path.join("tracker.zip");
    write_zip(&package, &[("plugin.json", manifest("").as_bytes())]);
    assert_eq!(
        install_package(&b.store, &package).unwrap_err().to_string(),
        t!("plugins-turned-off")
    );
    let _ = std::fs::remove_dir_all(path);
    Ok(())
}
