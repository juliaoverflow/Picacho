//! JSON-RPC 2.0 as MCP's stdio transport carries it: a message a line,
//! read strictly and bounded (`read`), and written a whole line at a time
//! (`Outgoing::line`).
//!
//! MCP dropped batches (an array of messages) in 2025-06-18; one is
//! refused as an invalid request rather than half-read.
//!
//! The server asks the client too (`Outgoing::Request`: a confirmation,
//! `elicitation/create`); the client's answer is read as
//! `Incoming::Response`, and one that names no request of the server's is
//! passed by.
use serde::Serialize;
use serde_json::{Map, Value};

/// The message isn't JSON.
pub const PARSE_ERROR: i64 = -32700;
/// JSON, but not a JSON-RPC 2.0 message this server reads.
pub const INVALID_REQUEST: i64 = -32600;
pub const METHOD_NOT_FOUND: i64 = -32601;
/// The method's parameters aren't what it takes (an unknown tool too, as
/// MCP says).
pub const INVALID_PARAMS: i64 = -32602;
pub const INTERNAL_ERROR: i64 = -32603;
/// MCP's: no resource has the URI asked for.
pub const RESOURCE_NOT_FOUND: i64 = -32002;
/// The server's own (JSON-RPC leaves -32000 to -32099 to servers): Picacho
/// refused what was asked (locked, the tier for programs, the policy…);
/// the error's `data` says why (`{"code", "detail"}`).
pub const REFUSED: i64 = -32000;

/// The longest method name read, in bytes.
pub const MAX_METHOD: usize = 128;
/// The longest request id read, in bytes, as text.
pub const MAX_ID: usize = 256;

/// A request's id: MCP's are strings or whole numbers, never null.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(untagged)]
pub enum Id {
    Number(i64),
    Text(String),
}

impl Id {
    /// The id `value` is, if it can be one (`None` for null, fractions,
    /// numbers beyond `i64`, and text longer than `MAX_ID`).
    pub fn of(value: &Value) -> Option<Self> {
        match value {
            Value::Number(n) => n.as_i64().map(Id::Number),
            Value::String(s) if s.len() <= MAX_ID => Some(Id::Text(s.clone())),
            _ => None,
        }
    }
}

/// A message read.
#[derive(Debug, PartialEq)]
pub enum Incoming {
    /// Answered under `id`.
    Request {
        id: Id,
        method: String,
        params: Map<String, Value>,
    },
    /// Never answered.
    Notification {
        method: String,
        params: Map<String, Value>,
    },
    /// An answer to a request of the server's: `result` where the client
    /// gave one, `None` for an error. `id` is `None` where it can't be
    /// read (such an answer is passed by).
    Response {
        id: Option<Id>,
        result: Option<Value>,
    },
}

/// Reads message `bytes` (a line, without its line break): `Err` with the
/// error to answer, under the message's id where it could be told.
pub fn read(bytes: &[u8]) -> Result<Incoming, Box<Outgoing>> {
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    let value: Value = serde_json::from_slice(bytes)
        .map_err(|_| Box::new(Outgoing::error(None, PARSE_ERROR, "Parse error")))?;
    let invalid = |id: Option<Id>, why: &str| Box::new(Outgoing::error(id, INVALID_REQUEST, why));
    let mut message = match value {
        Value::Object(message) => message,
        Value::Array(_) => return Err(invalid(None, "Batches are not supported")),
        _ => return Err(invalid(None, "Not a JSON-RPC message")),
    };
    // An answer is never answered, even a malformed one.
    if !message.contains_key("method")
        && (message.contains_key("result") || message.contains_key("error"))
    {
        let id = message.get("id").and_then(Id::of);
        let result = match message.remove("result") {
            Some(result) if !message.contains_key("error") => Some(result),
            _ => None,
        };
        return Ok(Incoming::Response { id, result });
    }
    // Where an id can be told, the error goes under it.
    let id = match message.get("id") {
        None => None,
        Some(value) => Some(Id::of(value).ok_or_else(|| invalid(None, "id"))?),
    };
    if message.get("jsonrpc").and_then(Value::as_str) != Some("2.0") {
        return Err(invalid(id, "jsonrpc must be \"2.0\""));
    }
    let method = match message.remove("method") {
        Some(Value::String(method)) if !method.is_empty() && method.len() <= MAX_METHOD => method,
        _ => return Err(invalid(id, "method")),
    };
    let params = match message.remove("params") {
        None | Some(Value::Null) => Map::new(),
        Some(Value::Object(params)) => params,
        Some(_) => {
            return Err(Box::new(Outgoing::error(
                id,
                INVALID_PARAMS,
                "params must be an object",
            )));
        }
    };
    Ok(match id {
        Some(id) => Incoming::Request { id, method, params },
        None => Incoming::Notification { method, params },
    })
}

/// A message written.
#[derive(Clone, Debug, PartialEq)]
pub enum Outgoing {
    Result {
        id: Id,
        result: Value,
    },
    Error {
        /// `None` (null) where the message's id couldn't be read.
        id: Option<Id>,
        code: i64,
        message: String,
        /// More about it, for programs (`REFUSED`'s `{"code", "detail"}`).
        data: Option<Value>,
    },
    /// A request of the server's, answered by the client under `id`.
    Request {
        id: Id,
        method: &'static str,
        params: Value,
    },
    Notification {
        method: &'static str,
        params: Value,
    },
}

impl Outgoing {
    pub fn error(id: Option<Id>, code: i64, message: impl Into<String>) -> Self {
        Self::Error {
            id,
            code,
            message: message.into(),
            data: None,
        }
    }

    /// An error with `data` for programs.
    pub fn error_with(id: Option<Id>, code: i64, message: impl Into<String>, data: Value) -> Self {
        Self::Error {
            id,
            code,
            message: message.into(),
            data: Some(data),
        }
    }

    /// As JSON.
    pub fn value(&self) -> Value {
        match self {
            Outgoing::Result { id, result } => {
                serde_json::json!({"jsonrpc": "2.0", "id": id, "result": result})
            }
            Outgoing::Error {
                id,
                code,
                message,
                data,
            } => {
                let mut error = serde_json::json!({"code": code, "message": message});
                if let Some(data) = data {
                    error["data"] = data.clone();
                }
                serde_json::json!({"jsonrpc": "2.0", "id": id, "error": error})
            }
            Outgoing::Request { id, method, params } => {
                serde_json::json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params})
            }
            Outgoing::Notification { method, params } => {
                serde_json::json!({"jsonrpc": "2.0", "method": method, "params": params})
            }
        }
    }

    /// One line of JSON and its line break: serde never writes a line
    /// break inside one (strings' are escaped).
    pub fn line(&self) -> Vec<u8> {
        let mut line = serde_json::to_vec(&self.value()).unwrap_or_default();
        line.push(b'\n');
        line
    }
}

#[cfg(test)]
#[path = "jsonrpc_tests.rs"]
mod tests;
