//! Time zone data from a time zone distribution service (TZDIST, RFC
//! 7808): a calendar server that leaves standard time zones out of what it
//! sends (CalDAV time zones by reference, RFC 7809) names a service where
//! their definitions are (`timezone-service-set`); a time zone Picacho
//! doesn't know itself (one outside the IANA database chrono-tz carries)
//! is asked of it, and its VTIMEZONE put back into the calendar data
//! before it is read.
//!
//! The service's actions are found from its `capabilities` (§5.1); their
//! URI templates are expanded (RFC 6570). What was fetched is kept for the
//! life of the process, by service and zone.
use anyhow::{Context, Result, bail, ensure};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};
use std::time::Duration;

/// The largest answer read: a capabilities document or one zone is a few
/// kilobytes, the whole list some hundred.
const MOST: u64 = 4 * 1024 * 1024;

/// One zone the service found (RFC 7808 §6.2): its name and other names.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Deserialize)]
pub struct ZoneInfo {
    pub tzid: String,
    #[serde(default)]
    pub aliases: Vec<String>,
}

/// A TZDIST service.
pub struct Service {
    http: reqwest::blocking::Client,
    /// The context path the well-known address led to (RFC 7808 §4.2.1.3).
    base: url::Url,
    /// Action name → URI template, from `capabilities`.
    actions: HashMap<String, String>,
}

/// Zones already fetched: (service, tzid) → VTIMEZONE text.
/// The most zones kept (`FETCHED`), and their text in all.
const MAX_KEPT_ZONES: usize = 512;
const MAX_KEPT_BYTES: usize = 8 * 1024 * 1024;
static FETCHED: LazyLock<Mutex<HashMap<(String, String), String>>> =
    LazyLock::new(Default::default);

fn read_body(response: reqwest::blocking::Response) -> Result<String> {
    use std::io::Read;
    let mut data = Vec::new();
    response.take(MOST + 1).read_to_end(&mut data)?;
    ensure!(
        data.len() as u64 <= MOST,
        t!("sync-tzdist-the-answer-is-too-large")
    );
    Ok(String::from_utf8_lossy(&data).into_owned())
}

/// A TZDIST error document's code (RFC 7808 §5: `urn:ietf:params:tzdist:error:…`).
fn error_code(body: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(body).ok()?;
    v["error"].as_str().map(str::to_owned)
}

impl Service {
    /// The service at `url`: a context path, or a host whose
    /// `/.well-known/timezone` leads to one (RFC 7808 §4.2.1.3). Reads its
    /// capabilities.
    pub fn open(url: &str, tls: impl Into<crate::sync::trust::Tls>) -> Result<Self> {
        Self::open_with(url, tls.into(), false)
    }

    /// `open`, for a service another server named (a CalDAV server's
    /// `timezone-service-set` on another host): never on this computer or
    /// its network, nor redirected there (`public_net`).
    pub fn open_public(url: &str, tls: impl Into<crate::sync::trust::Tls>) -> Result<Self> {
        Self::open_with(url, tls.into(), true)
    }

    fn open_with(url: &str, tls: crate::sync::trust::Tls, public: bool) -> Result<Self> {
        let mut base = url::Url::parse(url.trim())
            .or_else(|_| url::Url::parse(&format!("https://{}", url.trim())))
            .context(t!("sync-tzdist-the-address-isnt-valid"))?;
        ensure!(
            base.scheme() == "https" || cfg!(test),
            t!("sync-tzdist-the-address-must-start-with-https")
        );
        if base.path() == "/" || base.path().is_empty() {
            base.set_path("/.well-known/timezone/");
        } else if !base.path().ends_with('/') {
            base.set_path(&format!("{}/", base.path()));
        }
        if public {
            ensure!(
                !crate::sync::public_net::reaches_inside(&base),
                t!("sync-tzdist-the-service-pointed-elsewhere")
            );
        }
        // Presenting a client certificate, redirects stay on the server; a
        // service another server named is kept off the local network.
        let redirects = if tls.presents() {
            crate::sync::trust::same_server_redirects(10)
        } else if public {
            crate::sync::public_net::public_redirects(10)
        } else {
            reqwest::redirect::Policy::default()
        };
        let mut http = crate::sync::trust::http_client(tls);
        if public {
            http = http.dns_resolver(std::sync::Arc::new(crate::sync::public_net::PublicOnly));
        }
        let http = http
            .redirect(redirects)
            .timeout(Duration::from_secs(30))
            .connect_timeout(Duration::from_secs(10))
            .user_agent(concat!("Picacho/", env!("CARGO_PKG_VERSION")))
            .https_only(!cfg!(test))
            .build()?;
        let mut service = Self {
            http,
            base,
            actions: HashMap::new(),
        };
        service.read_capabilities()?;
        Ok(service)
    }

    fn get(&self, url: &str, accept: &str) -> Result<reqwest::blocking::Response> {
        let url = self.base.join(url)?;
        ensure!(
            crate::sync::dav::same_site(&url, &self.base),
            t!("sync-tzdist-the-service-pointed-elsewhere")
        );
        let response = self
            .http
            .get(url)
            .header(reqwest::header::ACCEPT, accept)
            .send()
            .context(t!("sync-tzdist-couldnt-reach-the-time-zone-service"))?;
        let status = response.status();
        if !status.is_success() {
            let body = read_body(response).unwrap_or_default();
            match error_code(&body).as_deref() {
                Some("urn:ietf:params:tzdist:error:tzid-not-found") => {
                    bail!(t!("sync-tzdist-the-service-doesnt-have-that-zone"))
                }
                _ => bail!(t!(
                    "sync-tzdist-the-service-answered",
                    status = status.as_u16()
                )),
            }
        }
        Ok(response)
    }

    /// RFC 7808 §5.1: the service's actions and their templates.
    fn read_capabilities(&mut self) -> Result<()> {
        // The well-known address redirects to the context path (§4.2.1.3),
        // which reqwest follows; capabilities are asked of the context.
        let response = self.get("capabilities", "application/json");
        let response = match response {
            Ok(r) => r,
            // A well-known address that is the context itself answers
            // `/.well-known/timezone/capabilities`; one that redirects
            // only for itself: ask it, then its context's capabilities.
            Err(_) => {
                let r = self.get(self.base.clone().as_str(), "application/json")?;
                self.base = r.url().clone();
                if !self.base.path().ends_with('/') {
                    self.base.set_path(&format!("{}/", self.base.path()));
                }
                self.get("capabilities", "application/json")?
            }
        };
        let at = response.url().clone();
        let v: serde_json::Value = serde_json::from_str(&read_body(response)?)
            .context(t!("sync-tzdist-the-services-answer-couldnt-be-read"))?;
        self.actions = v["actions"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|a| {
                Some((
                    a["name"].as_str()?.to_owned(),
                    a["uri-template"].as_str()?.to_owned(),
                ))
            })
            .collect();
        ensure!(
            self.actions.contains_key("get"),
            t!("sync-tzdist-the-service-doesnt-offer-time-zones")
        );
        self.base = at;
        Ok(())
    }

    fn action(&self, name: &str, vars: &[(&str, &str)]) -> Result<String> {
        let template = self
            .actions
            .get(name)
            .with_context(|| t!("sync-tzdist-the-service-doesnt-offer-time-zones"))?;
        Ok(crate::sync::jmap::expand_template(template, vars))
    }

    /// Zones whose name or alias matches `pattern` (§5.5), where the
    /// service can find them.
    pub fn find(&self, pattern: &str) -> Result<Vec<ZoneInfo>> {
        let url = self.action("find", &[("pattern", pattern)])?;
        #[derive(serde::Deserialize)]
        struct Found {
            #[serde(default)]
            timezones: Vec<ZoneInfo>,
        }
        let found: Found = serde_json::from_str(&read_body(self.get(&url, "application/json")?)?)
            .context(t!("sync-tzdist-the-services-answer-couldnt-be-read"))?;
        Ok(found.timezones)
    }

    /// A zone's VTIMEZONE (§5.3: the `get` action, as iCalendar), kept
    /// once fetched.
    pub fn vtimezone(&self, tzid: &str) -> Result<String> {
        let key = (self.base.to_string(), tzid.to_owned());
        if let Some(kept) = FETCHED.lock().unwrap_or_else(|e| e.into_inner()).get(&key) {
            return Ok(kept.clone());
        }
        let url = self.action("get", &[("tzid", tzid)])?;
        let text = read_body(self.get(&url, "text/calendar")?)?;
        let zone = vtimezone_of(&text)
            .with_context(|| t!("sync-tzdist-the-service-doesnt-have-that-zone"))?;
        let mut kept = FETCHED.lock().unwrap_or_else(|e| e.into_inner());
        // Bounded (each zone may be up to `MOST`): past it, fetched again.
        let held: usize = kept.values().map(String::len).sum();
        if kept.len() >= MAX_KEPT_ZONES || held + zone.len() > MAX_KEPT_BYTES {
            kept.clear();
        }
        kept.insert(key, zone.clone());
        Ok(zone)
    }
}

/// The first VTIMEZONE block in iCalendar text, BEGIN to END, CRLF lines.
fn vtimezone_of(text: &str) -> Option<String> {
    let lines: Vec<&str> = text.lines().map(|l| l.trim_end_matches('\r')).collect();
    let start = lines
        .iter()
        .position(|l| l.eq_ignore_ascii_case("BEGIN:VTIMEZONE"))?;
    let end = start
        + lines[start..]
            .iter()
            .position(|l| l.eq_ignore_ascii_case("END:VTIMEZONE"))?;
    Some(lines[start..=end].join("\r\n") + "\r\n")
}

/// The TZIDs a calendar object names that it doesn't define and chrono-tz
/// doesn't know: the ones a time zone service has to supply.
pub fn missing_zones(text: &str) -> Vec<String> {
    let mut defined = Vec::new();
    let mut named = Vec::new();
    let mut in_zone = false;
    let mut line_buf = String::new();
    let mut lines = Vec::new();
    for raw in text.split('\n') {
        let raw = raw.trim_end_matches('\r');
        if let Some(cont) = raw.strip_prefix([' ', '\t']) {
            line_buf.push_str(cont);
            continue;
        }
        if !line_buf.is_empty() {
            lines.push(std::mem::take(&mut line_buf));
        }
        line_buf = raw.to_owned();
    }
    if !line_buf.is_empty() {
        lines.push(line_buf);
    }
    for line in &lines {
        let upper = line.to_ascii_uppercase();
        if upper == "BEGIN:VTIMEZONE" {
            in_zone = true;
        } else if upper == "END:VTIMEZONE" {
            in_zone = false;
        } else if in_zone && upper.starts_with("TZID:") {
            defined.push(line[5..].trim().to_owned());
        } else if let Some(i) = upper.find(";TZID=") {
            let rest = &line[i + 6..];
            let tzid = if let Some(q) = rest.strip_prefix('"') {
                q.split('"').next().unwrap_or_default()
            } else {
                rest.split([';', ':']).next().unwrap_or_default()
            };
            named.push(tzid.trim().to_owned());
        }
    }
    let mut out: Vec<String> = named
        .into_iter()
        .filter(|t| !t.is_empty() && !defined.contains(t))
        .filter(|t| crate::sync::ical::iana_zone(t.trim_start_matches('/')).is_none())
        .collect();
    out.sort();
    out.dedup();
    out
}

/// The VTIMEZONE for `tzid`: the service's zone by that name, else the one
/// it knows by that name among its aliases (`find`, §5.5; a Windows or
/// older name), renamed `tzid` so the times naming it find it.
fn zone_or_alias(service: &Service, tzid: &str) -> Option<String> {
    if let Ok(zone) = service.vtimezone(tzid) {
        return Some(zone);
    }
    let wanted = tzid.trim_start_matches('/');
    let found = service.find(wanted).ok()?;
    let zone = found.iter().find(|z| {
        z.tzid.eq_ignore_ascii_case(wanted)
            || z.aliases.iter().any(|a| a.eq_ignore_ascii_case(wanted))
    })?;
    let text = service.vtimezone(&zone.tzid).ok()?;
    Some(
        text.lines()
            .map(|l| {
                if l.to_ascii_uppercase().starts_with("TZID:") {
                    format!("TZID:{tzid}\r\n")
                } else {
                    format!("{l}\r\n")
                }
            })
            .collect(),
    )
}

/// `text` with the VTIMEZONEs it lacks (`missing_zones`) fetched from
/// `service` and put in, before its first component. Zones the service
/// doesn't have are left out: the times are then read as floating.
pub fn with_missing_zones(service: &Service, text: &str) -> String {
    let missing = missing_zones(text);
    if missing.is_empty() {
        return text.to_owned();
    }
    let zones: String = missing
        .iter()
        .filter_map(|tzid| zone_or_alias(service, tzid))
        .collect();
    if zones.is_empty() {
        return text.to_owned();
    }
    // After the VCALENDAR's own properties: before its first BEGIN.
    let upper = text.to_ascii_uppercase();
    let first = upper
        .match_indices("\nBEGIN:")
        .map(|(i, _)| i + 1)
        .find(|&i| !upper[i..].starts_with("BEGIN:VCALENDAR"));
    match first {
        Some(i) => format!("{}{zones}{}", &text[..i], &text[i..]),
        None => text.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_zones_are_fetched_and_put_in() -> Result<()> {
        let (port, server) = crate::sync::dav::test_server_open(5, |_method, path, _body| {
            match path {
            "/.well-known/timezone/capabilities" => ("301 Moved Permanently", "/tz/capabilities".into()),
            "/tz/capabilities" => ("200 OK", "{\"version\":1,\"actions\":[{\"name\":\"capabilities\",\"uri-template\":\"/tz/capabilities\"},{\"name\":\"find\",\"uri-template\":\"/tz/zones{?pattern}\"},{\"name\":\"get\",\"uri-template\":\"/tz/zones{/tzid}{?start,end}\"}]}".into()),
            "/tz/zones/Custom%2FZone" => ("200 OK", "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VTIMEZONE\r\nTZID:Custom/Zone\r\nBEGIN:STANDARD\r\nDTSTART:19700101T000000\r\nTZOFFSETFROM:+0300\r\nTZOFFSETTO:+0300\r\nEND:STANDARD\r\nEND:VTIMEZONE\r\nEND:VCALENDAR\r\n".into()),
            p if p.starts_with("/tz/zones?pattern=Old") => ("200 OK", "{\"synctoken\":\"t2\",\"timezones\":[{\"tzid\":\"Custom/Zone\",\"etag\":\"1\",\"aliases\":[\"Old/Zone\"]}]}".into()),
            _ => ("404 Not Found", "{\"error\":\"urn:ietf:params:tzdist:error:tzid-not-found\"}".into()),
        }
        });
        let service = Service::open(
            &format!("http://127.0.0.1:{port}"),
            native_tls::TlsConnector::new()?,
        )?;
        let event = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:e\r\nDTSTART;TZID=Custom/Zone:20261124T090000\r\nDTEND;TZID=Europe/Berlin:20261124T100000\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
        assert_eq!(missing_zones(event), vec!["Custom/Zone".to_owned()]);
        let filled = with_missing_zones(&service, event);
        assert!(
            filled.contains("BEGIN:VTIMEZONE\r\nTZID:Custom/Zone"),
            "{filled}"
        );
        assert!(missing_zones(&filled).is_empty());
        // Read by its own rules: 09:00 at +03:00 is 06:00 UTC.
        let e = &crate::sync::ical::parse(&filled).events[0];
        assert_eq!(
            e.start,
            chrono::DateTime::parse_from_rfc3339("2026-11-24T06:00:00Z")?.timestamp()
        );
        // A zone the service knows by another name: found by its alias,
        // and named as the event names it.
        let old = event.replace("Custom/Zone", "Old/Zone");
        let filled = with_missing_zones(&service, &old);
        assert!(
            filled.contains("BEGIN:VTIMEZONE\r\nTZID:Old/Zone\r\n"),
            "{filled}"
        );
        let e = &crate::sync::ical::parse(&filled).events[0];
        assert_eq!(
            e.start,
            chrono::DateTime::parse_from_rfc3339("2026-11-24T06:00:00Z")?.timestamp()
        );
        server.join().unwrap();
        Ok(())
    }
}
