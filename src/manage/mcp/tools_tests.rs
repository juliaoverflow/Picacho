//! The tools: one per operation the command line asks Picacho for, their
//! schemas and hints from the registry, calls made requests and answers
//! made results.
use super::*;
use crate::manage::automation::{OPERATIONS, Request, schema::validate};

fn described(error: Failure, detail: &str) -> String {
    format!("{} {detail}", error.code())
}

fn tool_named(tools: &[Value], name: &str) -> Value {
    tools
        .iter()
        .find(|t| t["name"] == name)
        .cloned()
        .unwrap_or_else(|| panic!("{name} is a tool"))
}

fn op(name: &str) -> &'static Operation {
    automation::operation(name).unwrap()
}

#[test]
fn every_operation_asked_for_is_a_tool() {
    let tools = list(Offer::all(false), Version::LATEST);
    let names: Vec<&str> = tools.iter().filter_map(|t| t["name"].as_str()).collect();
    let expected: Vec<&str> = OPERATIONS
        .iter()
        .filter(|o| o.typed && o.asks())
        .map(|o| o.command)
        .collect();
    assert_eq!(names, expected);
    // What the command line does itself, and the socket's hello, aren't.
    for local in [
        "session",
        "mcp",
        "schema",
        "capabilities",
        "version",
        "hello",
    ] {
        assert!(!names.contains(&local), "{local}");
    }
    let name_ok = regex::Regex::new("^[A-Za-z0-9_-]{1,64}$").unwrap();
    for tool in &tools {
        let name = tool["name"].as_str().unwrap();
        assert!(name_ok.is_match(name), "{name}");
        let o = op(name);
        assert!(tool["description"].as_str().unwrap().starts_with(o.summary));
        assert!(!tool["title"].as_str().unwrap().is_empty());
        let input = &tool["inputSchema"];
        assert_eq!(input["type"], "object", "{name}");
        assert_eq!(input["additionalProperties"], false, "{name}");
        assert!(input["properties"].get("command").is_none(), "{name}");
        assert_eq!(tool["outputSchema"]["type"], "object", "{name}");
        // The options never stand for one of the request's own fields.
        let own = o.input_schema();
        for option in [DRY_RUN, IDEMPOTENCY_KEY, NON_INTERACTIVE] {
            assert!(own["properties"].get(option).is_none(), "{name}: {option}");
        }
        let changes = o.changes_something() || name == "action_items_extract";
        assert_eq!(
            input["properties"].get(DRY_RUN).is_some(),
            changes,
            "{name}"
        );
        assert_eq!(
            input["properties"].get(IDEMPOTENCY_KEY).is_some(),
            changes,
            "{name}"
        );
        assert_eq!(
            input["properties"].get(NON_INTERACTIVE).is_some(),
            o.tier == Tier::Interactive,
            "{name}"
        );
        // What may be a dry run gives either.
        if changes {
            assert_eq!(tool["outputSchema"]["anyOf"][0], o.output_schema());
        } else {
            assert_eq!(tool["outputSchema"], o.output_schema());
        }
    }
}

#[test]
fn every_change_says_what_it_does() {
    for o in OPERATIONS.iter().filter(|o| offered(o, Offer::all(false))) {
        // Each change is described, none falls back to the worst.
        assert_eq!(
            change(o.command).is_some(),
            o.changes_something() || o.command == "action_items_extract",
            "{}",
            o.command
        );
        let hints = hints(o, Offer::all(false));
        assert_eq!(
            hints.read_only,
            !may_change(o, Offer::all(false)),
            "{}",
            o.command
        );
        if hints.read_only {
            assert!(!hints.destructive && hints.idempotent, "{}", o.command);
        }
    }
    let of = |name: &str| hints(op(name), Offer::all(false));
    assert_eq!(
        of("search"),
        Hints {
            read_only: true,
            destructive: false,
            idempotent: true,
            open_world: false,
        }
    );
    assert!(of("calendar_freebusy").open_world);
    assert!(of("draft_delete").destructive && of("draft_delete").open_world);
    assert!(!of("draft_create").destructive && !of("draft_create").idempotent);
    assert!(of("message_trash").destructive && of("message_trash").idempotent);
    assert!(!of("message_snooze").idempotent);
    assert!(!of("compose").open_world && !of("compose").idempotent);
    assert!(of("sync").open_world && !of("sync").destructive);
    assert!(!of("action_items_extract").read_only);
    // Read-only, it reads alone.
    assert!(hints(op("action_items_extract"), Offer::all(true)).read_only);
}

#[test]
fn read_only_offers_only_what_changes_nothing() {
    let tools = list(Offer::all(true), Version::LATEST);
    assert!(!tools.is_empty());
    for tool in &tools {
        let name = tool["name"].as_str().unwrap();
        assert!(!op(name).changes_something(), "{name}");
        assert_eq!(tool["annotations"]["readOnlyHint"], true, "{name}");
        assert_eq!(tool["annotations"]["destructiveHint"], false, "{name}");
        assert!(tool["inputSchema"]["properties"].get(DRY_RUN).is_none());
    }
    for name in [
        "sync",
        "lock",
        "compose",
        "draft_create",
        "message_trash",
        "tasks_add",
    ] {
        assert!(named(name, Offer::all(true)).is_none(), "{name}");
        assert!(named(name, Offer::all(false)).is_some(), "{name}");
    }
    let extract = tool_named(&tools, "action_items_extract");
    let properties = &extract["inputSchema"]["properties"];
    assert!(properties.get("id").is_some());
    for field in ADDS_TASKS {
        assert!(properties.get(field).is_none(), "{field}");
    }
    // Asked all the same, refused.
    let asked = |arguments: Value| asked_for(op("action_items_extract"), Some(arguments), true);
    assert_eq!(
        asked(json!({"id": "m1", "add_tasks": true})),
        Err(Unasked::ReadOnly)
    );
    assert_eq!(
        asked(json!({"id": "m1", "list": "Work"})),
        Err(Unasked::ReadOnly)
    );
    assert!(asked(json!({"id": "m1", "add_tasks": false})).is_ok());
    let refused = unasked_result(&Unasked::ReadOnly, described);
    assert_eq!(refused["isError"], true);
    let text: Value =
        serde_json::from_str(refused["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(text["error"]["code"], "read_only");
}

#[test]
fn what_a_tool_says_follows_the_version_agreed() {
    let oldest = tool(op("search"), Offer::all(false), Version::OLDEST);
    for absent in ["annotations", "outputSchema", "title"] {
        assert!(oldest.get(absent).is_none(), "{absent}");
    }
    let annotated = tool(
        op("search"),
        Offer::all(false),
        Version::negotiate(Some("2025-03-26")),
    );
    assert_eq!(annotated["annotations"]["readOnlyHint"], true);
    assert!(annotated.get("outputSchema").is_none());
    let latest = tool(op("draft_delete"), Offer::all(false), Version::LATEST);
    assert_eq!(
        latest["annotations"],
        json!({
            "title": "Draft delete",
            "readOnlyHint": false,
            "destructiveHint": true,
            "idempotentHint": true,
            "openWorldHint": true,
        })
    );
}

#[test]
fn calls_become_requests_from_an_mcp_server() {
    let asked = asked_for(
        op("draft_delete"),
        Some(json!({"id": "d1", "dry_run": true, "idempotency_key": "job-1"})),
        false,
    )
    .unwrap();
    assert_eq!(asked.client, Client::Mcp);
    assert!(asked.dry_run);
    assert_eq!(asked.idempotency_key.as_deref(), Some("job-1"));
    assert!(matches!(asked.request, Request::DraftDelete(_)));
    // The client is said on the socket, and required of the Picacho.
    assert!(asked.requirements().iter().any(|c| c == "protocol.client"));
    assert_eq!(
        asked_for(op("status"), None, false).unwrap().request,
        Request::Status {}
    );
    assert_eq!(
        asked_for(op("lock"), Some(Value::Null), false)
            .unwrap()
            .request,
        Request::Lock {}
    );
    let refused = |name: &str, arguments: Value| match asked_for(op(name), Some(arguments), false) {
        Err(Unasked::Refused(reply)) => match *reply {
            Reply::Failed {
                error: Failure::BadRequest,
                detail,
            } => detail,
            other => panic!("{name}: {other:?}"),
        },
        other => panic!("{name}: {other:?}"),
    };
    assert_eq!(refused("status", json!([1])), "arguments must be an object");
    assert_eq!(refused("status", json!({"command": "lock"})), "command");
    // Fields it doesn't take, options a read doesn't take among them.
    refused("status", json!({"nope": 1}));
    refused("search", json!({"query": "x", "dry_run": true}));
    refused("lock", json!({"dry_run": "yes"}));
    refused("lock", json!({"idempotency_key": 5}));
    // Checked as the socket checks it.
    assert_eq!(
        refused("lock", json!({"idempotency_key": "no spaces"})),
        "idempotency_key"
    );
    let query = "x".repeat(automation::MAX_QUERY + 1);
    refused("search", json!({ "query": query }));
    // What serde says is cut short and cleaned.
    let mut long = Map::new();
    long.insert("x\u{1b}[31m".repeat(200), 1.into());
    let detail = refused("status", Value::Object(long));
    assert!(detail.chars().count() <= MAX_ERROR_CHARS + 1);
    assert!(!detail.contains('\u{1b}'));
}

#[test]
fn answers_become_results() {
    let answered = Answered::new(Reply::Locked { was_locked: true });
    let result = result(&answered, Version::LATEST, described);
    assert_eq!(result["isError"], false);
    assert_eq!(result["structuredContent"], json!({"was_locked": true}));
    validate(&op("lock").output_schema(), &result["structuredContent"]).unwrap();
    let text: Value = serde_json::from_str(result["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(text, result["structuredContent"]);
    assert_eq!(result["content"][0]["type"], "text");
    // Before structured content, the text alone.
    let old = super::result(&answered, Version::OLDEST, described);
    assert!(old.get("structuredContent").is_none());
    // A failure is an error result, saying its code, message and detail.
    let failed = super::result(
        &Answered::new(Reply::failed(Failure::Scope, "read_body")),
        Version::LATEST,
        described,
    );
    assert_eq!(failed["isError"], true);
    assert!(failed.get("structuredContent").is_none());
    let text: Value = serde_json::from_str(failed["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(
        text,
        json!({"error": {"code": "scope", "message": "scope read_body", "detail": "read_body"}})
    );
    // A dry run's data is what the tool's output schema allows besides.
    let dry = super::result(
        &Answered::new(Reply::dry_run(Request::Lock {})),
        Version::LATEST,
        described,
    );
    validate(
        &automation::schema::dry_run_output(op("lock")),
        &dry["structuredContent"],
    )
    .unwrap();
}

#[test]
fn what_is_offered_keeps_to_the_picacho_answering() {
    let peer = |lacking: &[&str]| -> Vec<String> {
        automation::CAPABILITIES
            .iter()
            .filter(|c| !lacking.contains(c))
            .map(|c| (*c).to_owned())
            .collect()
    };
    // Everything it has, as when nothing is known.
    let full = peer(&[]);
    let offer = Offer {
        read_only: false,
        peer: Some(&full),
        bound: None,
    };
    assert_eq!(
        list(offer, Version::LATEST),
        list(Offer::all(false), Version::LATEST)
    );
    // An operation it lacks isn't a tool.
    let older = peer(&["operation.tasks_add", "action_items_extract.add_tasks"]);
    let offer = Offer {
        read_only: false,
        peer: Some(&older),
        bound: None,
    };
    assert!(!offered(op("tasks_add"), offer));
    assert!(offered(op("tasks_list"), offer));
    // Nor a field: action items can't become tasks, so it changes nothing.
    let extract = input_schema(op("action_items_extract"), offer);
    assert!(extract["properties"].get("add_tasks").is_none());
    assert!(extract["properties"].get(DRY_RUN).is_none());
    assert!(hints(op("action_items_extract"), offer).read_only);
    // One from before capabilities: what a Picacho of then answered.
    let baseline: Vec<String> = automation::BASELINE
        .iter()
        .map(|c| (*c).to_owned())
        .collect();
    let mut with_client = baseline.clone();
    with_client.push("protocol.client".into());
    let offer = Offer {
        read_only: false,
        peer: Some(&with_client),
        bound: None,
    };
    let names: Vec<String> = list(offer, Version::LATEST)
        .iter()
        .map(|t| t["name"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(names, ["unread", "search", "sync", "lock", "compose"]);
    let search = input_schema(op("search"), offer);
    for field in ["cursor", "offset", "body", "max_body_chars"] {
        assert!(search["properties"].get(field).is_none(), "{field}");
    }
    // Without `protocol.client` every call would be refused: nothing.
    let offer = Offer {
        read_only: false,
        peer: Some(&baseline),
        bound: None,
    };
    assert!(list(offer, Version::LATEST).is_empty());
}

#[test]
fn every_field_capability_is_withheld_where_lacking() {
    let mut named: Vec<&str> = FIELDS.iter().map(|(_, _, c)| *c).collect();
    named.sort_unstable();
    named.dedup();
    let mut registry = automation::FIELD_CAPABILITIES.to_vec();
    registry.sort_unstable();
    assert_eq!(named, registry);
    for (command, fields, _) in FIELDS {
        let own = op(command).input_schema();
        for field in *fields {
            assert!(own["properties"].get(*field).is_some(), "{command}.{field}");
        }
    }
}

#[test]
fn what_the_policy_keeps_from_mcp_servers_isnt_a_tool() {
    use crate::manage::automation::Scope;
    let bound = Bound {
        cap: Scope::ReadMetadata,
        key: "AllowedAutomationScopes",
    };
    let offer = Offer {
        bound: Some(bound),
        ..Offer::all(false)
    };
    for o in OPERATIONS.iter().filter(|o| offered(o, Offer::all(false))) {
        assert_eq!(
            offered(o, offer),
            o.scope <= Scope::ReadMetadata,
            "{}",
            o.command
        );
    }
    assert!(named("search", offer).is_some());
    assert!(named("message_get", offer).is_none());
    assert!(within(None, Scope::PimWrite));
    assert!(!within(Some(bound), Scope::ReadBody));
    assert_eq!(
        bound.refusal(),
        Reply::failed(Failure::Policy, "AllowedAutomationScopes")
    );
}
