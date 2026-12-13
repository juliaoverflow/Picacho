//! GitHub Issues, an example Picacho plugin (see docs/PLUGINS.md).
//!
//! - Badges: GitHub's notifications get the issue or pull request they're
//!   about ("PR #12"), read from the subject alone, without the network.
//! - Panel: for a notification, the issue's title, state and author from
//!   GitHub's API; for any other message, a form to file it as an issue
//!   in the repository set in Settings → Plugins.
//! - Filing labels the message "GitHub #N" and notes the issue's address.
//! - Rules: "File as a GitHub issue" files arriving mail without a press.
//! - Composer button: writes the address of the last issue filed. Writing
//!   into the draft is optional (`draft.write`): without it, the button
//!   asks for it.
use serde::Deserialize;
use serde_json::{Value, json};

mod picacho {
    //! The plugin interface: memory handed back and forth as JSON.
    #[link(wasm_import_module = "picacho")]
    unsafe extern "C" {
        fn respond(ptr: *const u8, len: usize);
        fn call(ptr: *const u8, len: usize) -> i32;
        fn result(ptr: *mut u8);
        fn log(ptr: *const u8, len: usize);
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn picacho_alloc(len: usize) -> *mut u8 {
        let mut buf = Vec::<u8>::with_capacity(len);
        let ptr = buf.as_mut_ptr();
        std::mem::forget(buf);
        ptr
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn picacho_handle(ptr: *mut u8, len: usize) -> i32 {
        // SAFETY: Picacho wrote `len` bytes where `picacho_alloc(len)` said.
        let input = unsafe { Vec::from_raw_parts(ptr, len, len) };
        let answer = match serde_json::from_slice(&input) {
            Ok(request) => super::handle(request),
            Err(_) => return 1,
        };
        let out = answer.to_string();
        // SAFETY: Picacho copies the answer before this returns.
        unsafe { respond(out.as_ptr(), out.len()) };
        0
    }

    /// Asks Picacho for something (`{"op": …}`), and its answer.
    pub fn ask(request: &serde_json::Value) -> serde_json::Value {
        let text = request.to_string();
        // SAFETY: Picacho reads `text` and keeps its answer for `result`,
        // which copies it into a buffer of the length it gave.
        unsafe {
            let n = call(text.as_ptr(), text.len());
            if n < 0 {
                return serde_json::Value::Null;
            }
            let mut buf = vec![0u8; n as usize];
            result(buf.as_mut_ptr());
            serde_json::from_slice(&buf).unwrap_or_default()
        }
    }

    pub fn debug(line: &str) {
        // SAFETY: Picacho only reads the line.
        unsafe { log(line.as_ptr(), line.len()) }
    }
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Message {
    id: String,
    from: String,
    subject: String,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Listed {
    message: Message,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Request {
    event: String,
    message: Option<Message>,
    text: Option<String>,
    messages: Vec<Listed>,
    granted: Vec<String>,
    action: Option<String>,
    values: serde_json::Map<String, Value>,
    button: Option<String>,
}

/// What a GitHub notification is about: (repository, number, pull request).
fn reference(m: &Message) -> Option<(String, u64, bool)> {
    if !m.from.contains("notifications@github.com") {
        return None;
    }
    // "Re: [owner/name] Title (PR #12)", "[owner/name] Title (Issue #3)".
    let repo = m.subject.split('[').nth(1)?.split(']').next()?.to_owned();
    let tail = m.subject.rsplit('(').next()?;
    let pull = tail.starts_with("PR #");
    let number = tail
        .trim_start_matches("PR #")
        .trim_start_matches("Issue #")
        .trim_end_matches(')')
        .parse()
        .ok()?;
    repo.contains('/').then_some((repo, number, pull))
}

fn setting(key: &str) -> Option<String> {
    picacho::ask(&json!({"op": "setting", "key": key}))["ok"]
        .as_str()
        .map(str::to_owned)
        .filter(|s| !s.is_empty())
}

fn github(method: &str, path: &str, body: Option<Value>) -> Result<Value, String> {
    let mut headers = json!({
        "accept": "application/vnd.github+json",
        "x-github-api-version": "2022-11-28",
    });
    if let Some(token) = setting("token") {
        headers["authorization"] = json!(format!("Bearer {token}"));
    }
    let mut request = json!({
        "method": method,
        "url": format!("https://api.github.com{path}"),
        "headers": headers,
    });
    if let Some(body) = body {
        request["headers"]["content-type"] = json!("application/json");
        request["body"] = json!(body.to_string());
    }
    let answer = picacho::ask(&json!({"op": "http", "request": request}));
    if let Some(error) = answer["error"].as_str() {
        return Err(error.to_owned());
    }
    let status = answer["ok"]["status"].as_u64().unwrap_or(0);
    let body: Value = answer["ok"]["body"]
        .as_str()
        .and_then(|b| serde_json::from_str(b).ok())
        .unwrap_or_default();
    if (200..300).contains(&status) {
        Ok(body)
    } else {
        Err(body["message"]
            .as_str()
            .map_or_else(|| format!("GitHub answered {status}"), str::to_owned))
    }
}

fn handle(request: Request) -> Value {
    match request.event.as_str() {
        "badges" => badges(&request),
        "panel" => panel(&request),
        "action" => action(&request),
        "compose" => compose(&request),
        "rule" => rule(&request),
        _ => json!({}),
    }
}

fn badges(request: &Request) -> Value {
    let mut out = serde_json::Map::new();
    for listed in &request.messages {
        if let Some((_, number, pull)) = reference(&listed.message) {
            let text = if pull {
                format!("PR #{number}")
            } else {
                format!("#{number}")
            };
            out.insert(
                listed.message.id.clone(),
                json!([{"text": text, "tone": "info"}]),
            );
        }
    }
    json!({ "badges": out })
}

fn panel(request: &Request) -> Value {
    let Some(m) = &request.message else {
        return json!({});
    };
    if let Some((repo, number, pull)) = reference(m) {
        let kind = if pull { "pulls" } else { "issues" };
        let link = format!(
            "https://github.com/{repo}/{}/{number}",
            if pull { "pull" } else { "issues" }
        );
        let nodes = match github("GET", &format!("/repos/{repo}/{kind}/{number}"), None) {
            Ok(issue) => {
                let state = issue["state"].as_str().unwrap_or("unknown");
                let merged = issue["merged"].as_bool() == Some(true);
                let (shown, tone) = match (state, merged) {
                    (_, true) => ("Merged", "info"),
                    ("open", _) => ("Open", "success"),
                    ("closed", _) => ("Closed", "neutral"),
                    _ => (state, "neutral"),
                };
                json!([
                    {"type": "heading", "text": issue["title"].as_str().unwrap_or("")},
                    {"type": "badge", "text": shown, "tone": tone},
                    {"type": "field", "label": "Repository", "value": repo},
                    {"type": "field", "label": "Opened by", "value": issue["user"]["login"].as_str().unwrap_or("")},
                    {"type": "field", "label": "Comments", "value": issue["comments"].as_u64().unwrap_or(0).to_string()},
                    {"type": "link", "text": "Open on GitHub", "url": link},
                ])
            }
            Err(why) => json!([
                {"type": "heading", "text": format!("{repo} #{number}")},
                {"type": "text", "text": format!("Couldn't read it: {why}"), "style": "muted"},
                {"type": "link", "text": "Open on GitHub", "url": link},
            ]),
        };
        return json!({ "panel": nodes });
    }
    json!({ "panel": issue_form(m, request.text.as_deref()) })
}

fn issue_form(m: &Message, text: Option<&str>) -> Value {
    let Some(repo) = setting("repo") else {
        return json!([
            {"type": "text", "text": "Set the repository and an access token in Settings → Plugins to file messages as issues.", "style": "muted"},
        ]);
    };
    let excerpt: String = text.unwrap_or("").chars().take(1500).collect();
    let body = format!("From: {}\n\n{}", m.from, excerpt.trim());
    json!([
        {"type": "heading", "text": format!("File in {repo}")},
        {"type": "input", "id": "title", "label": "Title", "value": m.subject},
        {"type": "input", "id": "body", "label": "Description", "value": body, "multiline": true},
        {"type": "button", "text": "File Issue", "action": "file", "primary": true},
    ])
}

fn action(request: &Request) -> Value {
    if request.action.as_deref() != Some("file") {
        return json!({});
    }
    let (Some(repo), Some(m)) = (setting("repo"), &request.message) else {
        return json!({ "notice": "Set the repository in Settings → Plugins first." });
    };
    let value = |key: &str| {
        request
            .values
            .get(key)
            .and_then(Value::as_str)
            .unwrap_or("")
    };
    let title = value("title").trim();
    if title.is_empty() {
        return json!({ "notice": "An issue needs a title." });
    }
    match file(&repo, m, title, value("body")) {
        Ok((number, url, mut answer)) => {
            answer["panel"] = json!([
                {"type": "heading", "text": format!("Filed #{number}")},
                {"type": "text", "text": title},
                {"type": "link", "text": "Open on GitHub", "url": url},
            ]);
            answer["notice"] = json!(format!("Filed as #{number}."));
            answer
        }
        Err(why) => json!({ "notice": format!("Couldn't file it: {why}") }),
    }
}

/// Files `m` as an issue in `repo`: its number, address, and an answer
/// labelling the message and noting the address.
fn file(repo: &str, m: &Message, title: &str, body: &str) -> Result<(u64, String, Value), String> {
    let issue = github(
        "POST",
        &format!("/repos/{repo}/issues"),
        Some(json!({"title": title, "body": body})),
    )?;
    let number = issue["number"].as_u64().unwrap_or(0);
    let url = issue["html_url"].as_str().unwrap_or("").to_owned();
    picacho::ask(&json!({"op": "set", "key": "last_issue", "value": url}));
    picacho::debug(&format!("filed {repo}#{number} for {}", m.id));
    let answer = json!({
        "actions": [
            {"type": "label", "name": format!("GitHub #{number}")},
            {"type": "note", "text": format!("Filed as {url}")},
        ],
    });
    Ok((number, url, answer))
}

/// A rule's message, filed as it is: its subject the title, its sender
/// and text the description.
fn rule(request: &Request) -> Value {
    let (Some(repo), Some(m)) = (setting("repo"), &request.message) else {
        return json!({});
    };
    if request.action.as_deref() != Some("file") {
        return json!({});
    }
    let excerpt: String = request
        .text
        .as_deref()
        .unwrap_or("")
        .chars()
        .take(4000)
        .collect();
    let body = format!("From: {}\n\n{}", m.from, excerpt.trim());
    let subject = m.subject.trim();
    let title = if subject.is_empty() {
        "(no subject)"
    } else {
        subject
    };
    match file(&repo, m, title, &body) {
        Ok((_, _, answer)) => answer,
        Err(why) => {
            picacho::debug(&format!("couldn't file {}: {why}", m.id));
            json!({})
        }
    }
}

fn compose(request: &Request) -> Value {
    if request.button.as_deref() != Some("insert-issue") {
        return json!({});
    }
    if !request.granted.iter().any(|g| g == "draft.write") {
        return json!({
            "ask": {"permissions": ["draft.write"]},
            "notice": "Allow writing into your message, then press again.",
        });
    }
    match picacho::ask(&json!({"op": "get", "key": "last_issue"}))["ok"].as_str() {
        Some(url) if !url.is_empty() => json!({ "compose": [{"type": "insert", "text": url}] }),
        _ => json!({ "notice": "No issue filed yet." }),
    }
}
