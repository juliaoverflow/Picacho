//! Web requests made by plugins (`manage::plugins::host`): HTTPS only, to
//! hosts the plugin's manifest names, on the internet only (never this
//! computer or its network), without cookies or redirects followed, each
//! bounded in size and time. Errors are short codes the plugin is handed
//! (`Refused`), not interface text: the plugin decides what to show.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::time::Duration;

/// The largest body a plugin may send.
pub const MAX_REQUEST_BODY: usize = 1 << 20;
/// The largest answer read for a plugin.
pub const MAX_RESPONSE_BODY: u64 = 4 << 20;
/// The most headers a request may carry, and an answer is handed back with.
const MAX_HEADERS: usize = 32;
const MAX_HEADER_VALUE: usize = 8 << 10;
const MAX_URL: usize = 8 << 10;
const TIMEOUT: Duration = Duration::from_secs(20);

/// Headers a plugin can't set: the connection's own, and what would let
/// it pass for the browser or a proxy.
const FORBIDDEN_HEADERS: &[&str] = &[
    "host",
    "content-length",
    "transfer-encoding",
    "connection",
    "keep-alive",
    "upgrade",
    "te",
    "trailer",
    "expect",
    "cookie",
    "proxy-authorization",
    "proxy-connection",
];

/// A request as a plugin writes it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    #[serde(default = "get")]
    pub method: String,
    pub url: String,
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
    #[serde(default)]
    pub body: Option<String>,
}

fn get() -> String {
    "GET".into()
}

/// The answer a plugin is handed: its status, headers (lowercase names,
/// never `set-cookie`) and body as text.
#[derive(Debug, Serialize)]
pub struct Response {
    pub status: u16,
    pub headers: BTreeMap<String, String>,
    pub body: String,
}

/// Why a request wasn't made or didn't finish, as the plugin is told.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refused {
    /// Not a URL, not HTTPS, or names its host by address or with a password.
    BadUrl,
    /// A host the manifest doesn't name.
    HostNotAllowed,
    /// The host leads to this computer or its network.
    LocalNetwork,
    BadMethod,
    BadHeader,
    TooLarge,
    /// No answer: the connection failed or timed out.
    Failed,
}

impl Refused {
    pub fn code(self) -> &'static str {
        match self {
            Self::BadUrl => "bad-url",
            Self::HostNotAllowed => "host-not-allowed",
            Self::LocalNetwork => "local-network",
            Self::BadMethod => "bad-method",
            Self::BadHeader => "bad-header",
            Self::TooLarge => "too-large",
            Self::Failed => "failed",
        }
    }
}

/// Whether `host` (a name, lowercase) is one `allowed` names: the same
/// name, or under a `*.` pattern's domain (`*.atlassian.net` takes
/// `acme.atlassian.net`, not `atlassian.net` itself).
pub fn host_allowed(host: &str, allowed: &[String]) -> bool {
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    allowed
        .iter()
        .any(|pattern| match pattern.strip_prefix("*.") {
            Some(domain) => host
                .strip_suffix(domain)
                .is_some_and(|sub| sub.len() > 1 && sub.ends_with('.')),
            None => host == *pattern,
        })
}

/// The URL `request` may go to, checked: HTTPS, a host by name that
/// `allowed` names, no user or password in it.
pub fn checked_url(url: &str, allowed: &[String]) -> Result<url::Url, Refused> {
    if url.len() > MAX_URL {
        return Err(Refused::BadUrl);
    }
    let parsed = url::Url::parse(url).map_err(|_| Refused::BadUrl)?;
    if parsed.scheme() != "https" || !parsed.username().is_empty() || parsed.password().is_some() {
        return Err(Refused::BadUrl);
    }
    let Some(url::Host::Domain(host)) = parsed.host() else {
        return Err(Refused::BadUrl);
    };
    if !host_allowed(host, allowed) {
        return Err(Refused::HostNotAllowed);
    }
    Ok(parsed)
}

/// Sends `request` for a plugin allowed `allowed`'s hosts, and reads its
/// answer: redirects aren't followed (a plugin follows one itself, checked
/// again), and nothing is kept between requests.
pub fn send(request: Request, allowed: &[String]) -> Result<Response, Refused> {
    let url = checked_url(&request.url, allowed)?;
    if crate::sync::public_net::reaches_inside(&url) {
        return Err(Refused::LocalNetwork);
    }
    let method = match request.method.to_ascii_uppercase().as_str() {
        "GET" => reqwest::Method::GET,
        "POST" => reqwest::Method::POST,
        "PUT" => reqwest::Method::PUT,
        "PATCH" => reqwest::Method::PATCH,
        "DELETE" => reqwest::Method::DELETE,
        "HEAD" => reqwest::Method::HEAD,
        _ => return Err(Refused::BadMethod),
    };
    if request.headers.len() > MAX_HEADERS {
        return Err(Refused::BadHeader);
    }
    let mut headers = reqwest::header::HeaderMap::new();
    for (name, value) in &request.headers {
        let lower = name.to_ascii_lowercase();
        if FORBIDDEN_HEADERS.contains(&lower.as_str())
            || lower.starts_with("proxy-")
            || lower.starts_with("sec-")
            || value.len() > MAX_HEADER_VALUE
        {
            return Err(Refused::BadHeader);
        }
        let name = reqwest::header::HeaderName::from_bytes(lower.as_bytes())
            .map_err(|_| Refused::BadHeader)?;
        let value =
            reqwest::header::HeaderValue::from_str(value).map_err(|_| Refused::BadHeader)?;
        headers.insert(name, value);
    }
    let body = request.body.unwrap_or_default();
    if body.len() > MAX_REQUEST_BODY {
        return Err(Refused::TooLarge);
    }
    static CLIENT: crate::sync::proxy::KeptClients = crate::sync::proxy::KeptClients::new();
    let client = crate::sync::proxy::kept_client(&CLIENT, || {
        Ok(crate::sync::proxy::http_client()
            .min_tls_version(reqwest::tls::Version::TLS_1_2)
            .timeout(TIMEOUT)
            .connect_timeout(Duration::from_secs(8))
            .user_agent(concat!("Picacho/", env!("CARGO_PKG_VERSION"), " plugin"))
            .dns_resolver(std::sync::Arc::new(crate::sync::public_net::PublicOnly))
            .redirect(reqwest::redirect::Policy::none())
            .build()?)
    })
    .map_err(|_| Refused::Failed)?;
    let mut builder = client.request(method, url).headers(headers);
    if !body.is_empty() {
        builder = builder.body(body);
    }
    let response = builder.send().map_err(|_| Refused::Failed)?;
    let status = response.status().as_u16();
    let mut kept = BTreeMap::new();
    for (name, value) in response.headers() {
        if kept.len() >= MAX_HEADERS || name == reqwest::header::SET_COOKIE {
            continue;
        }
        if let Ok(value) = value.to_str()
            && value.len() <= MAX_HEADER_VALUE
        {
            kept.insert(name.as_str().to_owned(), value.to_owned());
        }
    }
    let body = crate::sync::public_net::bounded_text(response, MAX_RESPONSE_BODY).map_err(|e| {
        if e.kind() == std::io::ErrorKind::Other {
            Refused::TooLarge
        } else {
            Refused::Failed
        }
    })?;
    Ok(Response {
        status,
        headers: kept,
        body,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hosts(list: &[&str]) -> Vec<String> {
        list.iter().map(|h| (*h).to_owned()).collect()
    }

    #[test]
    fn hosts_are_matched_by_name_or_under_a_wildcard() {
        let allowed = hosts(&["api.github.com", "*.atlassian.net"]);
        assert!(host_allowed("api.github.com", &allowed));
        assert!(host_allowed("API.GitHub.com.", &allowed));
        assert!(host_allowed("acme.atlassian.net", &allowed));
        assert!(host_allowed("a.b.atlassian.net", &allowed));
        assert!(!host_allowed("atlassian.net", &allowed));
        assert!(!host_allowed("evilatlassian.net", &allowed));
        assert!(!host_allowed("github.com", &allowed));
        assert!(!host_allowed("api.github.com.evil.example", &allowed));
    }

    #[test]
    fn only_https_urls_to_allowed_names_go() {
        let allowed = hosts(&["api.example.com"]);
        assert!(checked_url("https://api.example.com/v1/issues", &allowed).is_ok());
        assert_eq!(
            checked_url("http://api.example.com/", &allowed).unwrap_err(),
            Refused::BadUrl
        );
        assert_eq!(
            checked_url("https://user:pw@api.example.com/", &allowed).unwrap_err(),
            Refused::BadUrl
        );
        assert_eq!(
            checked_url("https://93.184.216.34/", &allowed).unwrap_err(),
            Refused::BadUrl
        );
        assert_eq!(
            checked_url("https://other.example.com/", &allowed).unwrap_err(),
            Refused::HostNotAllowed
        );
        assert_eq!(
            checked_url("not a url", &allowed).unwrap_err(),
            Refused::BadUrl
        );
    }

    #[test]
    fn connection_headers_are_refused_before_anything_is_sent() {
        let allowed = hosts(&["api.example.com"]);
        for name in ["Host", "Cookie", "Proxy-Authorization", "Sec-Fetch-Mode"] {
            let request = Request {
                method: "GET".into(),
                url: "https://api.example.com/".into(),
                headers: [(name.to_owned(), "x".to_owned())].into(),
                body: None,
            };
            assert_eq!(send(request, &allowed).unwrap_err(), Refused::BadHeader);
        }
        let request = Request {
            method: "CONNECT".into(),
            url: "https://api.example.com/".into(),
            headers: BTreeMap::new(),
            body: None,
        };
        assert_eq!(send(request, &allowed).unwrap_err(), Refused::BadMethod);
    }
}
