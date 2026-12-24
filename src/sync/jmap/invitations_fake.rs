//! A small JMAP server with share invitations over loopback HTTP, as Picacho
//! Server's docs/JMAP-INVITATIONS.md has them: accepted calendars join the
//! session, answers and refusals included.
use super::invitations::SHARE_INVITATIONS;
use super::{CALENDARS, CONTACTS, CORE, PRINCIPALS};
use serde_json::{Map, Value, json};
use std::io::{Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub(crate) struct Server {
    pub offered: bool,
    pub state: u64,
    /// By type: each object, and each change (state, id, removed).
    pub objects: Map<String, Value>,
    pub log: Vec<(u64, String, String, bool)>,
    /// States before this can't be told changes from.
    pub oldest: u64,
    /// The most ids a /query gives.
    pub query_limit: usize,
    /// Accounts shared by accepting, with the calendars in each.
    pub accepted: Vec<(String, String)>,
    /// Each method call as sent.
    pub calls: Vec<(String, Value)>,
    /// Answers refused with this SetError type.
    pub refuse: Option<&'static str>,
}

impl Default for Server {
    fn default() -> Self {
        Self {
            offered: true,
            state: 1,
            objects: Map::new(),
            log: Vec::new(),
            oldest: 0,
            query_limit: 500,
            accepted: Vec::new(),
            calls: Vec::new(),
            refuse: None,
        }
    }
}

pub(crate) fn invitation(id: &str, name: &str, created: &str) -> Value {
    json!({
        "id": id, "created": created, "name": name, "comment": null,
        "owner": { "name": "Bo", "email": "bo@example.com", "principalId": "P3" },
        "objectType": "Calendar", "objectAccountId": "a3", "objectId": format!("c-{id}"),
        "rights": { "mayReadFreeBusy": true, "mayReadItems": true, "mayWriteAll": true },
    })
}
pub(crate) fn answer(id: &str, name: &str, accepted: bool, comment: &str) -> Value {
    json!({
        "id": id, "created": "2026-12-20T10:00:00Z", "name": name, "comment": comment,
        "answeredBy": { "name": "Cy", "email": "cy@example.com", "principalId": null },
        "objectType": "Calendar", "objectId": "c1", "accepted": accepted,
    })
}

impl Server {
    pub fn put(&mut self, kind: &str, object: Value) {
        self.state += 1;
        let id = object["id"].as_str().unwrap().to_owned();
        self.log.push((self.state, kind.into(), id.clone(), false));
        self.of(kind).insert(id, object);
    }
    pub fn remove(&mut self, kind: &str, id: &str) -> bool {
        let there = self.of(kind).remove(id).is_some();
        if there {
            self.state += 1;
            self.log.push((self.state, kind.into(), id.into(), true));
        }
        there
    }
    fn of(&mut self, kind: &str) -> &mut Map<String, Value> {
        let all = self.objects.entry(kind).or_insert_with(|| json!({}));
        all.as_object_mut().unwrap()
    }
    pub fn called(&self, method: &str) -> Vec<Value> {
        let calls = self.calls.iter().filter(|(m, _)| m == method);
        calls.map(|(_, args)| args.clone()).collect()
    }
    fn session(&self, base: &str) -> Value {
        let mut v = json!({
            "capabilities": { CORE: {}, CALENDARS: {}, CONTACTS: {}, PRINCIPALS: {} },
            "accounts": { "a2": { "name": "ana@example.com", "isPersonal": true, "accountCapabilities":
                { CALENDARS: {}, CONTACTS: {}, PRINCIPALS: { "currentUserPrincipalId": "P2" } } } },
            "primaryAccounts": { CALENDARS: "a2", CONTACTS: "a2", PRINCIPALS: "a2" },
            "username": "ana@example.com",
            "apiUrl": format!("{base}/api"),
            "state": self.accepted.len().to_string(),
        });
        for (account, _) in &self.accepted {
            v["accounts"][account] = json!({ "name": "Bo", "isPersonal": false,
                "accountCapabilities": { CALENDARS: {}, CONTACTS: {} } });
        }
        if self.offered {
            v["capabilities"][SHARE_INVITATIONS] = json!({});
            v["accounts"]["a2"]["accountCapabilities"][SHARE_INVITATIONS] =
                json!({ "maxCommentLength": 20 });
            v["primaryAccounts"][SHARE_INVITATIONS] = json!("a2");
        }
        v
    }
    fn call(&mut self, name: &str, args: &Value, using: &Value) -> Result<Value, Value> {
        self.calls.push((name.into(), args.clone()));
        let (kind, verb) = name.split_once('/').unwrap();
        let ours = kind.starts_with("ShareInvitation");
        let named = using
            .as_array()
            .unwrap()
            .contains(&json!(SHARE_INVITATIONS));
        if ours && !(self.offered && named) {
            return Err(json!({ "type": "unknownMethod" }));
        }
        let state = self.state.to_string();
        let account = args["accountId"].as_str().unwrap_or_default().to_owned();
        if ours {
            assert_eq!(account, "a2", "the sign-in's own account alone");
        }
        Ok(match verb {
            "get" if kind == "Calendar" => {
                let shared = self.accepted.iter().filter(|(a, _)| *a == account);
                let mut list: Vec<Value> = shared
                    .map(|(_, c)| json!({ "id": c, "name": "Work", "isSubscribed": true }))
                    .collect();
                if account == "a2" {
                    list.push(json!({ "id": "c1", "name": "Home" }));
                }
                json!({ "state": state, "list": list, "notFound": [] })
            }
            "get" => {
                let all = self.of(kind).clone();
                let list: Vec<Value> = match args["ids"].as_array() {
                    Some(ids) => ids
                        .iter()
                        .filter_map(|id| all.get(id.as_str()?).cloned())
                        .collect(),
                    None => all.values().cloned().collect(),
                };
                json!({ "state": state, "list": list, "notFound": [] })
            }
            "query" => {
                let mut all: Vec<Value> = self.of(kind).values().cloned().collect();
                all.sort_by_key(|o| std::cmp::Reverse(o["created"].as_str().unwrap().to_owned()));
                let limit = args["limit"].as_u64().unwrap_or(500) as usize;
                let ids: Vec<&Value> = all.iter().map(|o| &o["id"]).collect();
                let ids = &ids[..ids.len().min(limit).min(self.query_limit)];
                json!({ "queryState": state, "canCalculateChanges": false, "position": 0, "ids": ids })
            }
            "changes" => {
                let since: u64 = args["sinceState"].as_str().unwrap().parse().unwrap();
                if since < self.oldest {
                    return Err(json!({ "type": "cannotCalculateChanges" }));
                }
                let mut last: std::collections::BTreeMap<String, bool> = Default::default();
                for (_, _, id, gone) in self.log.iter().filter(|(s, k, ..)| *s > since && k == kind)
                {
                    last.insert(id.clone(), *gone);
                }
                let of = |gone: bool| -> Vec<&String> {
                    last.iter()
                        .filter(|(_, g)| **g == gone)
                        .map(|(i, _)| i)
                        .collect()
                };
                json!({ "oldState": args["sinceState"], "newState": state, "hasMoreChanges": false,
                    "created": of(false), "updated": [], "destroyed": of(true) })
            }
            "respond" => {
                let (mut yes, mut no) = (Map::new(), Map::new());
                for (id, r) in args["responses"].as_object().unwrap() {
                    let Some(i) = self.of(kind).get(id).cloned() else {
                        no.insert(id.clone(), json!({ "type": "notFound" }));
                        continue;
                    };
                    if let Some(why) = self.refuse {
                        no.insert(
                            id.clone(),
                            json!({ "type": why, "description": "Not\u{7} you" }),
                        );
                        continue;
                    }
                    self.remove(kind, id);
                    if r["accept"] != true {
                        yes.insert(id.clone(), Value::Null);
                        continue;
                    }
                    let object = i["objectId"].as_str().unwrap();
                    self.accepted.push(("a3".into(), object.into()));
                    self.put(
                        "ShareNotification",
                        json!({ "id": format!("n-{id}"), "name": i["name"],
                        "created": "2026-12-23T10:00:00Z", "changedBy": { "name": "Bo" },
                        "objectType": "Calendar", "objectAccountId": "a3", "objectId": object,
                        "oldRights": null, "newRights": { "mayReadItems": true } }),
                    );
                    yes.insert(
                        id.clone(),
                        json!({ "objectAccountId": "a3", "objectId": object }),
                    );
                }
                json!({ "oldState": state, "newState": self.state.to_string(),
                    "responded": yes, "notResponded": no })
            }
            "set" => {
                let (mut gone, mut not) = (vec![], Map::new());
                for id in args["destroy"].as_array().into_iter().flatten() {
                    let id = id.as_str().unwrap();
                    if self.remove(kind, id) {
                        gone.push(id.to_owned());
                    } else {
                        not.insert(id.into(), json!({ "type": "notFound" }));
                    }
                }
                json!({ "newState": self.state.to_string(), "destroyed": gone, "notDestroyed": not })
            }
            _ => return Err(json!({ "type": "unknownMethod" })),
        })
    }
    fn answer(&mut self, base: &str, method: &str, body: &str) -> Value {
        if method == "GET" {
            return self.session(base);
        }
        let request: Value = serde_json::from_str(body).unwrap();
        let mut done: Vec<Value> = Vec::new();
        for call in request["methodCalls"].as_array().unwrap() {
            let mut args = call[1].clone();
            if let Some(from) = args.as_object_mut().unwrap().remove("#ids") {
                let earlier = done.iter().find(|r| r[2] == from["resultOf"]).unwrap();
                args["ids"] = earlier[1]["ids"].clone();
            }
            done.push(
                match self.call(call[0].as_str().unwrap(), &args, &request["using"]) {
                    Ok(v) => json!([call[0], v, call[2]]),
                    Err(e) => json!(["error", e, call[2]]),
                },
            );
        }
        json!({ "methodResponses": done, "sessionState": self.accepted.len().to_string() })
    }
}

/// Serves until dropped.
pub(crate) struct Running {
    pub origin: String,
    pub server: Arc<Mutex<Server>>,
    stop: Arc<AtomicBool>,
    thread: Option<crate::sys::thread::JoinHandle<()>>,
}
impl Running {
    pub fn lock(&self) -> std::sync::MutexGuard<'_, Server> {
        self.server.lock().unwrap()
    }
}
impl Drop for Running {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

pub(crate) fn start(server: Server) -> Running {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let origin = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
    listener.set_nonblocking(true).unwrap();
    let (server, stop) = (
        Arc::new(Mutex::new(server)),
        Arc::new(AtomicBool::new(false)),
    );
    let (shared, stopped, base) = (server.clone(), stop.clone(), origin.clone());
    let thread = crate::sys::thread::spawn(move || {
        while !stopped.load(Ordering::Acquire) {
            let Ok((mut stream, _)) = listener.accept() else {
                crate::sys::thread::sleep(Duration::from_millis(5));
                continue;
            };
            stream.set_nonblocking(false).unwrap();
            let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
            let (mut data, mut buf) = (Vec::new(), [0u8; 8192]);
            let (head, length) = loop {
                let n = stream.read(&mut buf).unwrap_or(0);
                data.extend_from_slice(&buf[..n]);
                if let Some(at) = data.windows(4).position(|w| w == b"\r\n\r\n") {
                    let head = String::from_utf8_lossy(&data[..at]).to_ascii_lowercase();
                    let length = head.lines().find_map(|l| l.strip_prefix("content-length:"));
                    break (at + 4, length.map_or(0, |l| l.trim().parse().unwrap()));
                }
                if n == 0 {
                    break (0, 0);
                }
            };
            while data.len() < head + length {
                let n = stream.read(&mut buf).unwrap();
                assert!(n > 0, "a whole request");
                data.extend_from_slice(&buf[..n]);
            }
            let text = String::from_utf8_lossy(&data);
            let method = text.split(' ').next().unwrap_or_default().to_owned();
            let body = String::from_utf8_lossy(&data[head..]).into_owned();
            let out = shared
                .lock()
                .unwrap()
                .answer(&base, &method, &body)
                .to_string();
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{out}",
                out.len()
            );
        }
    });
    Running {
        origin,
        server,
        stop,
        thread: Some(thread),
    }
}
