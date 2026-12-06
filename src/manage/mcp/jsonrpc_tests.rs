//! JSON-RPC messages read strictly, and written a line each.
use super::*;
use serde_json::json;

fn error_of(bytes: &[u8]) -> (Option<Id>, i64) {
    match *read(bytes).unwrap_err() {
        Outgoing::Error { id, code, .. } => (id, code),
        other => panic!("{other:?}"),
    }
}

#[test]
fn requests_and_notifications_are_told_apart() {
    let read_one = |text: serde_json::Value| read(text.to_string().as_bytes()).unwrap();
    assert_eq!(
        read_one(json!({"jsonrpc": "2.0", "id": 1, "method": "ping"})),
        Incoming::Request {
            id: Id::Number(1),
            method: "ping".into(),
            params: Map::new(),
        }
    );
    match read_one(
        json!({"jsonrpc": "2.0", "id": "a", "method": "tools/call", "params": {"name": "x"}}),
    ) {
        Incoming::Request { id, params, .. } => {
            assert_eq!(id, Id::Text("a".into()));
            assert_eq!(params["name"], "x");
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(
        read_one(json!({"jsonrpc": "2.0", "method": "notifications/initialized"})),
        Incoming::Notification {
            method: "notifications/initialized".into(),
            params: Map::new(),
        }
    );
    // Answers are told apart, never answered, even malformed.
    assert_eq!(
        read_one(json!({"jsonrpc": "2.0", "id": 4, "result": {"action": "accept"}})),
        Incoming::Response {
            id: Some(Id::Number(4)),
            result: Some(json!({"action": "accept"})),
        }
    );
    assert_eq!(
        read_one(json!({"jsonrpc": "2.0", "id": "c1", "error": {"code": -1, "message": "no"}})),
        Incoming::Response {
            id: Some(Id::Text("c1".into())),
            result: None,
        }
    );
    assert_eq!(
        read_one(json!({"jsonrpc": "2.0", "id": null, "result": {}, "error": {}})),
        Incoming::Response {
            id: None,
            result: None,
        }
    );
    // A byte order mark is passed over.
    let mut marked = b"\xEF\xBB\xBF".to_vec();
    marked.extend_from_slice(br#"{"jsonrpc":"2.0","id":2,"method":"ping"}"#);
    assert!(matches!(read(&marked), Ok(Incoming::Request { .. })));
}

#[test]
fn what_isnt_a_message_is_refused_under_its_id() {
    assert_eq!(error_of(b"{not json"), (None, PARSE_ERROR));
    assert_eq!(error_of(b"\xff\xfe"), (None, PARSE_ERROR));
    assert_eq!(error_of(b"[]"), (None, INVALID_REQUEST));
    assert_eq!(
        error_of(br#"[{"jsonrpc":"2.0","id":1,"method":"ping"}]"#),
        (None, INVALID_REQUEST)
    );
    assert_eq!(error_of(b"42"), (None, INVALID_REQUEST));
    // Under the id where it can be told.
    assert_eq!(
        error_of(br#"{"jsonrpc":"1.0","id":7,"method":"ping"}"#),
        (Some(Id::Number(7)), INVALID_REQUEST)
    );
    assert_eq!(
        error_of(br#"{"jsonrpc":"2.0","id":7}"#),
        (Some(Id::Number(7)), INVALID_REQUEST)
    );
    assert_eq!(
        error_of(br#"{"jsonrpc":"2.0","id":7,"method":5}"#),
        (Some(Id::Number(7)), INVALID_REQUEST)
    );
    assert_eq!(
        error_of(br#"{"jsonrpc":"2.0","id":7,"method":"ping","params":[1]}"#),
        (Some(Id::Number(7)), INVALID_PARAMS)
    );
    // Ids MCP doesn't have: null, fractions, too long.
    for id in [
        json!(null),
        json!(1.5),
        json!("x".repeat(MAX_ID + 1)),
        json!({}),
    ] {
        let text = json!({"jsonrpc": "2.0", "id": id, "method": "ping"}).to_string();
        assert_eq!(error_of(text.as_bytes()), (None, INVALID_REQUEST), "{id}");
    }
    let long = json!({"jsonrpc": "2.0", "id": 1, "method": "m".repeat(MAX_METHOD + 1)});
    assert_eq!(
        error_of(long.to_string().as_bytes()),
        (Some(Id::Number(1)), INVALID_REQUEST)
    );
}

#[test]
fn messages_are_written_a_line_each() {
    let result = Outgoing::Result {
        id: Id::Text("a".into()),
        result: json!({"text": "two\nlines"}),
    };
    let line = result.line();
    assert_eq!(line.iter().filter(|b| **b == b'\n').count(), 1);
    assert!(line.ends_with(b"\n"));
    let value: serde_json::Value = serde_json::from_slice(&line).unwrap();
    assert_eq!(
        value,
        json!({"jsonrpc": "2.0", "id": "a", "result": {"text": "two\nlines"}})
    );
    assert_eq!(
        Outgoing::error(None, PARSE_ERROR, "Parse error").value(),
        json!({"jsonrpc": "2.0", "id": null, "error": {"code": -32700, "message": "Parse error"}})
    );
    assert_eq!(
        Outgoing::Notification {
            method: "notifications/progress",
            params: json!({"progress": 1}),
        }
        .value(),
        json!({"jsonrpc": "2.0", "method": "notifications/progress", "params": {"progress": 1}})
    );
    assert_eq!(
        Outgoing::error_with(
            Some(Id::Number(3)),
            REFUSED,
            "Locked",
            json!({"code": "locked"})
        )
        .value(),
        json!({"jsonrpc": "2.0", "id": 3, "error": {
            "code": -32000, "message": "Locked", "data": {"code": "locked"},
        }})
    );
    assert_eq!(
        Outgoing::Request {
            id: Id::Text("picacho-1".into()),
            method: "elicitation/create",
            params: json!({"message": "?"}),
        }
        .value(),
        json!({"jsonrpc": "2.0", "id": "picacho-1", "method": "elicitation/create", "params": {"message": "?"}})
    );
}
