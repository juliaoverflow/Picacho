//! Conformance: what other programs rely on, held to golden files kept
//! beside this one (`golden/`). The JSON Schema `picacho schema` prints,
//! the envelope of each command done and dry run, each failure's code as
//! the socket writes it, and the registry `picacho capabilities` lists.
//!
//! A change to any of them fails here until the golden file is written
//! again, so it is seen in review as the change to the contract it is:
//! `PICACHO_UPDATE_GOLDEN=1 cargo test --locked conformance` writes them
//! (and `SCHEMA_VERSION` or `PROTOCOL` is raised where a field's meaning
//! changed or one went away). `assert_golden` is the MCP server's
//! conformance tests' too (`mcp/conformance_tests.rs`).
use super::*;
use serde_json::{Map, Value, json};
use std::path::{Path, PathBuf};

/// The environment variable that writes golden files rather than
/// comparing with them.
pub(crate) const UPDATE: &str = "PICACHO_UPDATE_GOLDEN";
/// What this version's number is written as in golden files, so a
/// release doesn't change them.
pub(crate) const VERSION_MARK: &str = "<version>";
/// The largest golden file read, in bytes: anything bigger wasn't
/// written here.
const MAX_GOLDEN: u64 = 16 * 1024 * 1024;

/// `value` with every object's keys in order (whatever order serde_json's
/// features keep them in) and this version's number as `VERSION_MARK`.
pub(crate) fn canonical(value: &Value) -> Value {
    match value {
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            let mut sorted = Map::with_capacity(map.len());
            for key in keys {
                sorted.insert(key.clone(), canonical(&map[key]));
            }
            Value::Object(sorted)
        }
        Value::Array(items) => Value::Array(items.iter().map(canonical).collect()),
        Value::String(text) if text == env!("CARGO_PKG_VERSION") => VERSION_MARK.into(),
        other => other.clone(),
    }
}

/// The golden file `name` in `dir` (a folder under the crate's).
fn golden_path(dir: &str, name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(dir).join(name)
}

/// The first line where `want` and `got` differ, numbered from 1, with
/// both.
fn first_difference(want: &str, got: &str) -> String {
    let mut want_lines = want.lines();
    let mut got_lines = got.lines();
    let mut n = 1;
    loop {
        match (want_lines.next(), got_lines.next()) {
            (Some(w), Some(g)) if w == g => n += 1,
            (None, None) => return "no line differs (line endings?)".into(),
            (w, g) => {
                return format!(
                    "line {n}:\n  golden: {}\n  now:    {}",
                    w.unwrap_or("<end>"),
                    g.unwrap_or("<end>")
                );
            }
        }
    }
}

/// Holds `value` (canonical, indented) to golden file `name` in `dir`,
/// or writes it there where `PICACHO_UPDATE_GOLDEN` is set.
pub(crate) fn assert_golden(dir: &str, name: &str, value: &Value) {
    let mut text = serde_json::to_string_pretty(&canonical(value)).unwrap();
    text.push('\n');
    assert_golden_text(dir, name, &text);
}

/// Holds `text` to golden file `name` in `dir`, or writes it there where
/// `PICACHO_UPDATE_GOLDEN` is set.
pub(crate) fn assert_golden_text(dir: &str, name: &str, now: &str) {
    let path = golden_path(dir, name);
    if std::env::var_os(UPDATE).is_some_and(|v| !v.is_empty() && v != "0") {
        crate::sys::fs::create_dir_all(path.parent().unwrap()).unwrap();
        crate::sys::fs::write(&path, now).unwrap();
        return;
    }
    let size = crate::sys::fs::metadata(&path)
        .unwrap_or_else(|e| {
            panic!(
                "{}: {e}; write it with {UPDATE}=1 cargo test --locked conformance",
                path.display()
            )
        })
        .len();
    assert!(size <= MAX_GOLDEN, "{} is too large", path.display());
    // A checkout that turned line endings into CRLF still compares.
    let golden = crate::sys::fs::read_to_string(&path)
        .unwrap()
        .replace("\r\n", "\n");
    if golden != now {
        panic!(
            "{} no longer matches what Picacho writes ({}).\n\
             If the change is meant, write it again with {UPDATE}=1 cargo test --locked conformance, \
             review the difference, and raise SCHEMA_VERSION (or PROTOCOL) where a field's meaning \
             changed or one went away.",
            path.display(),
            first_difference(&golden, now)
        );
    }
}

/// The JSON Schema keywords holding schemas, as `shape` writes their
/// paths: a property `.name` (`!` where required), an array's items `[]`,
/// and the `n`th choice of `oneOf` (`|n`), `anyOf` (`&n`) or `allOf`
/// (`+n`).
const CHOICES: [(&str, char); 3] = [("oneOf", '|'), ("anyOf", '&'), ("allOf", '+')];

/// What `schema` holds programs to, a line for each schema in it: its
/// path from `at`, then its keywords as JSON (type, limits, patterns,
/// enums, consts, `additionalProperties`…) but its subschemas, which have
/// lines of their own, and its wording (`description`, `title`), which
/// isn't a contract. Keywords are in order, as are properties.
pub(crate) fn shape(schema: &Value, at: &str, lines: &mut Vec<String>) {
    let Some(map) = schema.as_object() else {
        lines.push(format!("{at} {schema}"));
        return;
    };
    let required: Vec<&str> = map
        .get("required")
        .and_then(Value::as_array)
        .map(|r| r.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    let own: Map<String, Value> = map
        .iter()
        .filter(|(k, _)| {
            !matches!(
                k.as_str(),
                "properties" | "items" | "required" | "description" | "title" | "$schema"
            ) && !CHOICES.iter().any(|(name, _)| name == k)
        })
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    lines.push(format!("{at} {}", canonical(&Value::Object(own))));
    if let Some(properties) = map.get("properties").and_then(Value::as_object) {
        let mut names: Vec<&String> = properties.keys().collect();
        names.sort();
        for name in names {
            let mark = if required.contains(&name.as_str()) {
                "!"
            } else {
                ""
            };
            shape(&properties[name], &format!("{at}.{name}{mark}"), lines);
        }
    }
    if let Some(items) = map.get("items") {
        shape(items, &format!("{at}[]"), lines);
    }
    for (keyword, mark) in CHOICES {
        if let Some(choices) = map.get(keyword).and_then(Value::as_array) {
            // The socket's requests or replies, each a command's: held in
            // the command's own file, named here.
            if let Some((tag, names)) = tagged_union(choices) {
                lines.push(format!("{at}{mark}* {}", json!({ tag: names })));
                continue;
            }
            for (n, choice) in choices.iter().enumerate() {
                shape(choice, &format!("{at}{mark}{n}"), lines);
            }
        }
    }
}

/// Where every one of `choices` is an object told apart by a constant
/// `command` or `reply` (the socket's requests and replies, each one
/// command's), that tag and each one's value.
fn tagged_union(choices: &[Value]) -> Option<(&'static str, Vec<Value>)> {
    if choices.len() < 2 {
        return None;
    }
    ["command", "reply"].into_iter().find_map(|tag| {
        choices
            .iter()
            .map(|c| c["properties"][tag]["const"].as_str().map(Value::from))
            .collect::<Option<Vec<Value>>>()
            .map(|names| (tag, names))
    })
}

/// `shape`'s lines for `schema`, as a golden file's text.
pub(crate) fn shape_text(parts: &[(&str, &Value)]) -> String {
    let mut lines = Vec::new();
    for (at, schema) in parts {
        shape(schema, at, &mut lines);
    }
    let mut text = lines.join("\n");
    text.push('\n');
    text
}

/// Where this module's golden files are.
const GOLDEN: &str = "src/manage/automation/golden";

/// The first sample request of each command (`operations_tests`).
fn first_samples() -> Vec<Request> {
    let mut samples = operations::tests::sample_requests();
    samples.extend(operations::tests::more_requests());
    let mut seen = HashSet::new();
    samples
        .into_iter()
        .filter(|r| seen.insert(r.operation().command))
        .collect()
}

/// The envelope the command line prints for `command`'s `data`.
fn envelope_of(command: &str, dry_run: bool, data: Value) -> Envelope {
    Envelope {
        schema_version: SCHEMA_VERSION,
        ok: true,
        command: command.into(),
        dry_run,
        record: None,
        data: Some(data),
        error: None,
    }
}

#[test]
fn the_schema_document_is_golden() {
    let document = schema::document();
    assert_eq!(document["schema_version"], SCHEMA_VERSION);
    assert_eq!(document["protocol"], PROTOCOL);
    // What every command shares: the envelope, the socket's request, and
    // which commands there are.
    let commands: Vec<&String> = document["commands"].as_object().unwrap().keys().collect();
    let about = json!({
        "title": document["title"],
        "protocol": document["protocol"],
        "schema_version": document["schema_version"],
        "capabilities": document["capabilities"],
        "commands": commands,
    });
    let mut text = format!("{}\n", canonical(&about));
    text.push_str(&shape_text(&[
        ("envelope", &document["envelope"]),
        ("socket.asked", &document["socket"]["asked"]),
    ]));
    assert_golden_text(GOLDEN, "schema/_document.txt", &text);
    // Each command's input, output, dry run and records, in a file of its
    // own so a change is seen where it is.
    let shared_envelope = canonical(&document["envelope"]);
    for o in OPERATIONS.iter().filter(|o| o.typed) {
        let document = schema::command_document(o);
        // The envelope is the shared one around this output.
        assert_eq!(
            document["envelope"]["properties"]["data"],
            o.output_schema(),
            "{}",
            o.command
        );
        let mut shared = document["envelope"].clone();
        shared["properties"]["data"] = json!({"type": ["object", "null"]});
        assert_eq!(canonical(&shared), shared_envelope);
        let about = json!({
            "command": document["command"],
            "tier": document["tier"],
            "scope": document["scope"],
            "transport": document["transport"],
            "limits": document["limits"],
        });
        let mut parts: Vec<(String, &Value)> = vec![
            ("input".into(), &document["input"]),
            ("output".into(), &document["output"]),
        ];
        if let Some(dry_run) = document.get("dry_run") {
            parts.push(("dry_run".into(), dry_run));
        }
        let records = document["records"].as_object().unwrap();
        let mut names: Vec<&String> = records.keys().collect();
        names.sort();
        for name in names {
            parts.push((format!("records.{name}"), &records[name]));
        }
        let parts: Vec<(&str, &Value)> = parts.iter().map(|(at, v)| (at.as_str(), *v)).collect();
        let text = format!("{}\n{}", canonical(&about), shape_text(&parts));
        assert_golden_text(GOLDEN, &format!("schema/{}.txt", o.command), &text);
    }
}

#[test]
fn envelopes_are_golden_and_what_their_schema_says() {
    let mut done = Map::new();
    let mut planned = Map::new();
    for o in OPERATIONS.iter().filter(|o| o.typed && o.asks()) {
        let document = schema::command_document(o);
        let reply = schema::tests::sample_reply(o.command);
        let data = reply.data().expect("a reply that isn't an error");
        let envelope = serde_json::to_value(envelope_of(o.command, false, data)).unwrap();
        if let Err(why) = schema::validate(&document["envelope"], &envelope) {
            panic!("{}: {why}", o.command);
        }
        done.insert(o.command.to_owned(), envelope);
    }
    for request in first_samples() {
        let o = request.operation();
        if !o.typed {
            continue;
        }
        let data = schema::tests::sample_dry_run(request.clone())
            .data()
            .unwrap();
        let mut envelope = serde_json::to_value(envelope_of(o.command, true, data)).unwrap();
        if let Some(schema) = schema::command_document(o).get("dry_run") {
            let data = &envelope["data"];
            if let Err(why) = schema::validate(schema, data) {
                panic!("{} (dry run): {why}", o.command);
            }
        }
        // A sample snoozes until a day from now: the golden file keeps a
        // time of its own.
        if let Some(until) = envelope
            .get_mut("data")
            .and_then(|d| d.get_mut("request"))
            .and_then(|r| r.get_mut("until"))
            .filter(|_| o.command == "message_snooze")
        {
            *until = json!(1_800_000_000);
        }
        planned.insert(o.command.to_owned(), envelope);
    }
    // Every command that asks Picacho has both.
    for o in OPERATIONS.iter().filter(|o| o.typed && o.asks()) {
        assert!(done.contains_key(o.command), "{}", o.command);
        assert!(
            planned.contains_key(o.command),
            "{} has no sample",
            o.command
        );
    }
    assert_golden(
        GOLDEN,
        "envelopes.json",
        &json!({"done": done, "dry_run": planned}),
    );
}

#[test]
fn failures_are_golden_as_the_socket_writes_them() {
    let failures: Vec<Value> = Failure::ALL
        .iter()
        .map(|f| {
            let written = serde_json::to_value(Answered {
                v: PROTOCOL,
                reply: Reply::failed(*f, "detail"),
                capabilities: Vec::new(),
            })
            .unwrap();
            // Read back as what it was.
            let back: Answered = serde_json::from_value(written.clone()).unwrap();
            assert_eq!(back.reply, Reply::failed(*f, "detail"));
            written
        })
        .collect();
    // Each code once, and matched as written.
    let codes: HashSet<String> = Failure::ALL.iter().map(|f| f.code()).collect();
    assert_eq!(codes.len(), Failure::ALL.len());
    assert!(codes.iter().all(|c| !c.is_empty()));
    assert_golden(GOLDEN, "failures.json", &Value::Array(failures));
}

#[test]
fn the_registry_is_golden() {
    // The command line's formats and exit statuses are its own
    // (`display::cli`), checked there.
    let capabilities = Capabilities::here(&[], &[], None);
    let value = serde_json::to_value(&capabilities).unwrap();
    if let Err(why) = schema::validate(&CAPABILITIES_COMMAND.output_schema(), &value) {
        panic!("{why}");
    }
    assert_golden(GOLDEN, "capabilities.json", &value);
}

#[test]
fn golden_files_are_canonical_and_versionless() {
    let messy = json!({"b": [{"z": 1, "a": env!("CARGO_PKG_VERSION")}], "a": "1.0"});
    let tidy = canonical(&messy);
    assert_eq!(
        serde_json::to_string(&tidy).unwrap(),
        format!(r#"{{"a":"1.0","b":[{{"a":"{VERSION_MARK}","z":1}}]}}"#)
    );
    assert_eq!(
        first_difference("a\nb\nc\n", "a\nx\nc\n"),
        "line 2:\n  golden: b\n  now:    x"
    );
    assert!(first_difference("a\n", "a\nb\n").contains("<end>"));
}
