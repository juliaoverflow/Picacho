//! Booking pages at Cal.com (its API v2: event types) and Nextcloud
//! Appointments (the Calendar app's appointment configs). Proton's booking
//! pages go through the Proton account's session (`proton/booking.rs`).
//!
//! Both are asked with the person's own credentials: a Cal.com API key
//! (Bearer), a Nextcloud user and app password (Basic, with
//! `OCS-APIRequest` so Nextcloud takes it without a browser's CSRF token).
//! Either can be self-hosted, so the server is configurable; only HTTPS,
//! except on this computer.
//!
//! These helpers only talk to the service; Manage keeps the result.
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::time::Duration;

/// Cal.com's hosted API and site.
pub const CALCOM_API: &str = "https://api.cal.com";
pub const CALCOM_SITE: &str = "https://cal.com";
/// The API version event types are asked in (`cal-api-version`).
const CALCOM_VERSION: &str = "2024-06-14";
/// Most bytes of an answer read: lists of pages are kilobytes.
const MAX_ANSWER: u64 = 8 * 1024 * 1024;
/// Most pages listed from one service.
pub const MAX_PAGES: usize = 200;
/// Longest a page's title or slug kept, in characters.
const MAX_TEXT: usize = 200;
/// Most a page's id may be: numbers and the like, never a path.
const MAX_ID: usize = 64;

/// A booking page as the service lists it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Page {
    pub id: String,
    pub title: String,
    /// Cal.com's slug, Nextcloud's token: what its address ends in.
    pub slug: String,
    pub minutes: i64,
    /// Not offered to visitors (Cal.com's hidden).
    pub hidden: bool,
}

/// A page to make.
#[derive(Clone, Debug, Default)]
pub struct NewPage {
    pub title: String,
    pub minutes: i64,
    pub description: String,
    pub location: String,
}

/// When visitors may book a Nextcloud appointment: each weekday's hours,
/// in `zone`.
#[derive(Clone, Debug, Default)]
pub struct Weekly {
    pub zone: String,
    /// Monday first: (from, until) minutes after midnight, where open.
    pub days: [Option<(u32, u32)>; 7],
}

/// The server's address without a trailing slash; `default` when blank.
/// HTTPS only, except on this computer.
pub fn server_url(server: &str, default: &str) -> Result<String> {
    let server = server.trim().trim_end_matches('/');
    let server = if server.is_empty() { default } else { server };
    let url = url::Url::parse(server).with_context(|| t!("sync-booking-bad-server"))?;
    let local = matches!(
        url.host_str(),
        Some("localhost" | "127.0.0.1" | "[::1]" | "::1")
    );
    ensure!(
        url.scheme() == "https" || (url.scheme() == "http" && local),
        t!("sync-booking-https-only")
    );
    ensure!(
        url.query().is_none() && url.fragment().is_none(),
        t!("sync-booking-bad-server")
    );
    Ok(server.to_owned())
}

/// Whether `id` is safe in a request's path.
fn path_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= MAX_ID
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// A slug for a title: lowercase letters, digits and dashes.
pub fn slug_of(title: &str) -> String {
    let mut out = String::new();
    for c in title.trim().to_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    let out: String = out.trim_matches('-').chars().take(60).collect();
    if out.is_empty() {
        "meeting".into()
    } else {
        out.trim_end_matches('-').to_owned()
    }
}

fn text(v: &Value) -> String {
    match v {
        Value::String(s) => s.chars().take(MAX_TEXT).collect(),
        Value::Number(n) => n.to_string(),
        _ => String::new(),
    }
}

/// What a service says went wrong, from its JSON answer.
fn error_message(body: &str) -> Option<String> {
    let v: Value = serde_json::from_str(body).ok()?;
    [
        &v["error"]["message"],
        &v["error"],
        &v["message"],
        &v["data"]["message"],
    ]
    .into_iter()
    .map(text)
    .find(|m| !m.trim().is_empty())
}

struct Http {
    client: reqwest::blocking::Client,
    label: &'static str,
}

impl Http {
    fn new(tls: crate::sync::trust::Tls, label: &'static str) -> Result<Self> {
        Ok(Self {
            client: crate::sync::trust::http_client(tls)
                .timeout(Duration::from_secs(30))
                .connect_timeout(Duration::from_secs(15))
                // The credentials stay with the server they're for.
                .redirect(reqwest::redirect::Policy::none())
                .user_agent(concat!("Picacho/", env!("CARGO_PKG_VERSION")))
                .https_only(!cfg!(test))
                .build()?,
            label,
        })
    }

    fn send(&self, request: reqwest::blocking::RequestBuilder) -> Result<Value> {
        let response = request
            .header("Accept", "application/json")
            .send()
            .with_context(|| t!("sync-booking-unreachable", service = self.label))?;
        let status = response.status();
        let body = crate::sync::public_net::bounded_text(response, MAX_ANSWER).unwrap_or_default();
        if status == reqwest::StatusCode::UNAUTHORIZED || status == reqwest::StatusCode::FORBIDDEN {
            bail!(t!("sync-booking-refused-sign-in", service = self.label));
        }
        if !status.is_success() {
            bail!(t!(
                "sync-booking-answered",
                service = self.label,
                status = status.as_u16(),
                detail = error_message(&body)
                    .map(|m| format!(": {m}"))
                    .unwrap_or_default()
            ));
        }
        if body.trim().is_empty() {
            return Ok(Value::Null);
        }
        serde_json::from_str(&body)
            .with_context(|| t!("sync-booking-unreadable", service = self.label))
    }
}

/// A Cal.com account, by its API key.
pub struct CalCom {
    http: Http,
    api: String,
    key: String,
}

impl CalCom {
    pub fn new(api: &str, key: &str, tls: crate::sync::trust::Tls) -> Result<Self> {
        let key = key.trim();
        ensure!(!key.is_empty(), t!("sync-booking-needs-key"));
        ensure!(
            !key.contains(|c: char| c.is_control() || c.is_whitespace()),
            t!("sync-booking-needs-key")
        );
        Ok(Self {
            http: Http::new(tls, "Cal.com")?,
            api: server_url(api, CALCOM_API)?,
            key: key.to_owned(),
        })
    }

    fn request(&self, method: reqwest::Method, path: &str) -> reqwest::blocking::RequestBuilder {
        self.http
            .client
            .request(method, format!("{}{path}", self.api))
            .bearer_auth(&self.key)
            .header("cal-api-version", CALCOM_VERSION)
    }

    /// The key's user name: the first part of every page's address.
    pub fn username(&self) -> Result<String> {
        let v = self
            .http
            .send(self.request(reqwest::Method::GET, "/v2/me"))?;
        let name = text(&v["data"]["username"]);
        ensure!(
            !name.is_empty() && !name.contains(['/', '?', '#']),
            t!("sync-booking-unreadable", service = "Cal.com")
        );
        Ok(name)
    }

    pub fn pages(&self) -> Result<Vec<Page>> {
        let v = self
            .http
            .send(self.request(reqwest::Method::GET, "/v2/event-types"))?;
        Ok(calcom_pages(&v))
    }

    pub fn create(&self, new: &NewPage) -> Result<Page> {
        let mut body = json!({
            "title": new.title,
            "slug": slug_of(&new.title),
            "lengthInMinutes": new.minutes,
        });
        if !new.description.is_empty() {
            body["description"] = json!(new.description);
        }
        if !new.location.is_empty() {
            body["locations"] = json!([{
                "type": "address",
                "address": new.location,
                "public": true,
            }]);
        }
        let v = self.http.send(
            self.request(reqwest::Method::POST, "/v2/event-types")
                .json(&body),
        )?;
        calcom_page(&v["data"]).context(t!("sync-booking-unreadable", service = "Cal.com"))
    }

    pub fn set_hidden(&self, id: &str, hidden: bool) -> Result<()> {
        ensure!(path_id(id), t!("sync-booking-bad-page"));
        self.http.send(
            self.request(reqwest::Method::PATCH, &format!("/v2/event-types/{id}"))
                .json(&json!({ "hidden": hidden })),
        )?;
        Ok(())
    }

    pub fn delete(&self, id: &str) -> Result<()> {
        ensure!(path_id(id), t!("sync-booking-bad-page"));
        self.http
            .send(self.request(reqwest::Method::DELETE, &format!("/v2/event-types/{id}")))?;
        Ok(())
    }
}

fn calcom_page(v: &Value) -> Option<Page> {
    let id = text(&v["id"]);
    let slug = text(&v["slug"]);
    if !path_id(&id) || slug.is_empty() || slug.contains(['/', '?', '#']) {
        return None;
    }
    Some(Page {
        id,
        title: text(&v["title"]),
        slug,
        minutes: v["lengthInMinutes"]
            .as_i64()
            .or_else(|| v["length"].as_i64())
            .unwrap_or_default(),
        hidden: v["hidden"].as_bool().unwrap_or(false),
    })
}

/// Event types as Cal.com lists them: `data` an array, or (older answers)
/// grouped under `data.eventTypeGroups[].eventTypes`.
fn calcom_pages(v: &Value) -> Vec<Page> {
    let data = &v["data"];
    let listed: Vec<&Value> = match data {
        Value::Array(a) => a.iter().collect(),
        _ => data["eventTypeGroups"]
            .as_array()
            .into_iter()
            .flatten()
            .flat_map(|g| g["eventTypes"].as_array().into_iter().flatten())
            .collect(),
    };
    listed
        .into_iter()
        .filter_map(calcom_page)
        .take(MAX_PAGES)
        .collect()
}

/// A Nextcloud user's appointments, through its Calendar app.
pub struct Nextcloud {
    http: Http,
    server: String,
    user: String,
    password: String,
}

impl Nextcloud {
    pub fn new(
        server: &str,
        user: &str,
        password: &str,
        tls: crate::sync::trust::Tls,
    ) -> Result<Self> {
        ensure!(!server.trim().is_empty(), t!("sync-booking-bad-server"));
        ensure!(
            !user.trim().is_empty() && !password.is_empty(),
            t!("sync-booking-needs-password")
        );
        Ok(Self {
            http: Http::new(tls, "Nextcloud")?,
            server: server_url(server, "")?,
            user: user.trim().to_owned(),
            password: password.to_owned(),
        })
    }

    fn request(&self, method: reqwest::Method, path: &str) -> reqwest::blocking::RequestBuilder {
        self.http
            .client
            .request(
                method,
                format!(
                    "{}/index.php/apps/calendar/v1/appointment_configs{path}",
                    self.server
                ),
            )
            .basic_auth(&self.user, Some(&self.password))
            .header("OCS-APIRequest", "true")
    }

    /// The address visitors book appointment `token` at.
    pub fn page_url(server: &str, token: &str) -> String {
        format!(
            "{}/index.php/apps/calendar/appointment/{token}",
            server.trim_end_matches('/')
        )
    }

    pub fn pages(&self) -> Result<Vec<Page>> {
        let v = self.http.send(self.request(reqwest::Method::GET, ""))?;
        Ok(v["data"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(nextcloud_page)
            .take(MAX_PAGES)
            .collect())
    }

    /// Makes an appointment in calendar `calendar` (its URI), open as
    /// `weekly` says, its link shared but not listed on the profile.
    pub fn create(&self, new: &NewPage, calendar: &str, weekly: &Weekly) -> Result<Page> {
        let calendar = if calendar.trim().is_empty() {
            "personal"
        } else {
            calendar.trim()
        };
        let length = new.minutes.max(5) * 60;
        let body = json!({
            "name": new.title,
            "description": new.description,
            "location": new.location,
            "visibility": "PRIVATE",
            "targetCalendarUri": calendar,
            "calendarFreeBusyUris": [calendar],
            "availability": availability(weekly),
            "length": length,
            "increment": length,
            "preparationDuration": 0,
            "followupDuration": 0,
            "buffer": 0,
        });
        let v = self
            .http
            .send(self.request(reqwest::Method::POST, "").json(&body))?;
        nextcloud_page(&v["data"]).context(t!("sync-booking-unreadable", service = "Nextcloud"))
    }

    pub fn delete(&self, id: &str) -> Result<()> {
        ensure!(path_id(id), t!("sync-booking-bad-page"));
        self.http
            .send(self.request(reqwest::Method::DELETE, &format!("/{id}")))?;
        Ok(())
    }
}

fn nextcloud_page(v: &Value) -> Option<Page> {
    let id = text(&v["id"]);
    let token = text(&v["token"]);
    if !path_id(&id) || !path_id(&token) {
        return None;
    }
    Some(Page {
        id,
        title: text(&v["name"]),
        slug: token,
        minutes: v["length"].as_i64().unwrap_or_default() / 60,
        hidden: false,
    })
}

/// Nextcloud's availability: each weekday's open hours as times on a
/// Monday-first reference week in `zone` (Nextcloud reads their time of
/// day there).
fn availability(weekly: &Weekly) -> Value {
    use chrono::TimeZone;
    const DAYS: [&str; 7] = ["MO", "TU", "WE", "TH", "FR", "SA", "SU"];
    let zone: chrono_tz::Tz = weekly.zone.parse().unwrap_or(chrono_tz::UTC);
    // 1 January 2024 was a Monday.
    let monday = chrono::NaiveDate::from_ymd_opt(2024, 1, 1).expect("a date");
    let at = |day: usize, minutes: u32| {
        let t = (monday + chrono::Days::new(day as u64)).and_time(chrono::NaiveTime::MIN)
            + chrono::Duration::minutes(minutes as i64);
        zone.from_local_datetime(&t)
            .earliest()
            .map_or_else(|| t.and_utc().timestamp(), |d| d.timestamp())
    };
    let mut slots = serde_json::Map::new();
    for (i, name) in DAYS.iter().enumerate() {
        let open: Vec<Value> = weekly.days[i]
            .filter(|(from, until)| until > from)
            .map(|(from, until)| json!({"start": at(i, from), "end": at(i, until)}))
            .into_iter()
            .collect();
        slots.insert((*name).to_owned(), Value::Array(open));
    }
    json!({"timezoneId": zone.name(), "slots": slots})
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tls() -> crate::sync::trust::Tls {
        crate::sync::trust::Tls::new(native_tls::TlsConnector::new().unwrap())
    }

    #[test]
    fn servers_must_use_https_but_this_computer() {
        assert_eq!(server_url(" ", CALCOM_API).unwrap(), CALCOM_API);
        assert_eq!(
            server_url("https://cal.example.org/", "").unwrap(),
            "https://cal.example.org"
        );
        assert!(server_url("http://cal.example.org", "").is_err());
        assert!(server_url("http://127.0.0.1:8080", "").is_ok());
        assert!(server_url("https://cal.example.org/?x=1", "").is_err());
    }

    #[test]
    fn slugs_are_lowercase_words_and_dashes() {
        assert_eq!(slug_of("  Coffee chat (30 min)!"), "coffee-chat-30-min");
        assert_eq!(slug_of("日本"), "meeting");
    }

    #[test]
    fn calcom_lists_event_types_in_either_shape() {
        let flat = json!({"status": "success", "data": [
            {"id": 12, "title": "Intro", "slug": "intro", "lengthInMinutes": 15, "hidden": true},
            {"id": "../x", "title": "Bad", "slug": "bad"},
            {"id": 13, "title": "No slug"},
        ]});
        assert_eq!(
            calcom_pages(&flat),
            [Page {
                id: "12".into(),
                title: "Intro".into(),
                slug: "intro".into(),
                minutes: 15,
                hidden: true
            }]
        );
        let grouped = json!({"data": {"eventTypeGroups": [
            {"eventTypes": [{"id": 4, "title": "Call", "slug": "call", "length": 30}]}
        ]}});
        assert_eq!(calcom_pages(&grouped)[0].minutes, 30);
    }

    #[test]
    fn nextcloud_availability_is_each_days_hours_in_its_zone() {
        let mut weekly = Weekly {
            zone: "Europe/Berlin".into(),
            ..Default::default()
        };
        weekly.days[0] = Some((9 * 60, 17 * 60));
        let v = availability(&weekly);
        assert_eq!(v["timezoneId"], "Europe/Berlin");
        // 9:00 in Berlin on 1 January 2024 is 8:00 UTC.
        assert_eq!(v["slots"]["MO"][0]["start"], 1_704_096_000);
        assert_eq!(v["slots"]["MO"][0]["end"], 1_704_096_000 + 8 * 3600);
        assert_eq!(v["slots"]["TU"], json!([]));
    }

    #[test]
    fn calcom_is_asked_with_its_key_and_version() {
        let (server, seen) = crate::manage::outgoing::test_server(|method, path, _| {
            let body = match (method, path) {
                ("GET", "/v2/me") => r#"{"status":"success","data":{"username":"rae"}}"#,
                ("GET", "/v2/event-types") => {
                    r#"{"status":"success","data":[{"id":7,"title":"Chat","slug":"chat","lengthInMinutes":30}]}"#
                }
                ("POST", "/v2/event-types") => {
                    r#"{"status":"success","data":{"id":8,"title":"Intro","slug":"intro","lengthInMinutes":15}}"#
                }
                ("PATCH", "/v2/event-types/8") | ("DELETE", "/v2/event-types/8") => {
                    r#"{"status":"success"}"#
                }
                _ => return ("404 Not Found".into(), String::new(), "{}".into()),
            };
            ("200 OK".into(), String::new(), body.into())
        });
        let c = CalCom::new(&server, "cal_live_x", tls()).unwrap();
        assert_eq!(c.username().unwrap(), "rae");
        assert_eq!(c.pages().unwrap()[0].slug, "chat");
        let made = c
            .create(&NewPage {
                title: "Intro".into(),
                minutes: 15,
                ..Default::default()
            })
            .unwrap();
        assert_eq!(made.id, "8");
        c.set_hidden("8", true).unwrap();
        c.delete("8").unwrap();
        assert!(c.delete("../8").is_err());
        let seen = seen.lock().unwrap();
        assert!(seen.iter().all(|s| s.ends_with("bearer")), "{seen:?}");
        assert!(
            seen.iter()
                .any(|s| s.starts_with("PATCH /v2/event-types/8"))
        );
    }

    #[test]
    fn nextcloud_is_asked_with_basic_sign_in() {
        let (server, seen) = crate::manage::outgoing::test_server(|method, path, _| {
            let base = "/index.php/apps/calendar/v1/appointment_configs";
            let body = match (method, path.strip_prefix(base)) {
                ("GET", Some("")) => {
                    r#"{"status":"success","data":[{"id":3,"token":"abc123","name":"Office hours","length":1800}]}"#
                }
                ("POST", Some("")) => {
                    r#"{"status":"success","data":{"id":4,"token":"def456","name":"Intro","length":900}}"#
                }
                ("DELETE", Some("/4")) => r#"{"status":"success","data":null}"#,
                _ => return ("404 Not Found".into(), String::new(), "{}".into()),
            };
            ("200 OK".into(), String::new(), body.into())
        });
        let n = Nextcloud::new(&server, "rae", "app-password", tls()).unwrap();
        let pages = n.pages().unwrap();
        assert_eq!(pages[0].minutes, 30);
        assert_eq!(
            Nextcloud::page_url(&server, &pages[0].slug),
            format!("{server}/index.php/apps/calendar/appointment/abc123")
        );
        let made = n
            .create(
                &NewPage {
                    title: "Intro".into(),
                    minutes: 15,
                    ..Default::default()
                },
                "",
                &Weekly::default(),
            )
            .unwrap();
        assert_eq!(made.slug, "def456");
        n.delete("4").unwrap();
        let seen = seen.lock().unwrap();
        assert!(seen.iter().all(|s| s.ends_with("basic")), "{seen:?}");
    }

    #[test]
    fn a_refused_key_says_so() {
        let (server, _) = crate::manage::outgoing::test_server(|_, _, _| {
            ("401 Unauthorized".into(), String::new(), "{}".into())
        });
        let e = CalCom::new(&server, "bad", tls())
            .unwrap()
            .pages()
            .unwrap_err();
        assert!(format!("{e:#}").contains("Cal.com"));
    }
}
