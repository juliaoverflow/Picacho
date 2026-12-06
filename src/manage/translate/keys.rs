//! The translation services' API keys and servers, from the environment. A
//! service that isn't set up (DeepL without its key, LibreTranslate with
//! neither a key nor a server of one's own) is turned off: it isn't
//! offered, and nothing is ever sent to it.
//!
//! Each is set in Settings → Developer, else read from the environment
//! when the app runs, so a person can use their own key, and else as it was
//! when the app was built (`option_env!`), so a build for phones, which have
//! no environment, can carry one (`sync::app_config`).
//!
//! - `PICACHO_DEEPL_API_KEY`: DeepL's API. A Free key (ending `:fx`) uses
//!   api-free.deepl.com, any other api.deepl.com.
//! - `PICACHO_LIBRETRANSLATE_API_KEY`: a LibreTranslate server's key, with
//!   `PICACHO_LIBRETRANSLATE_URL` naming the server (libretranslate.com
//!   when unset). A server named without a key is one's own that asks for
//!   none (self-hosted): it is used without one.

/// A variable's value: Developer Settings', else the environment's,
/// else the build's (`app_config`); `None` when it is unset or empty in all.
fn variable(name: &str) -> Option<String> {
    crate::sync::app_config::get(name)
}

/// Reads a variable: `variable`, or a test's own.
type Lookup<'a> = &'a dyn Fn(&str) -> Option<String>;

/// DeepL's key, and where it is used.
#[derive(Clone, Debug, PartialEq)]
pub struct DeepL {
    pub key: String,
}

impl DeepL {
    /// Free keys end with ":fx" and use the Free API's own host.
    pub fn base(&self) -> &'static str {
        if self.key.ends_with(":fx") {
            "https://api-free.deepl.com"
        } else {
            "https://api.deepl.com"
        }
    }

    pub fn host(&self) -> String {
        self.base().trim_start_matches("https://").to_owned()
    }
}

/// DeepL's key, when one is set and the organization's policy doesn't
/// keep mail from services off the device.
pub fn deepl() -> Option<DeepL> {
    deepl_under(&crate::manage::policy::current(), &variable)
}

pub(super) fn deepl_under(policy: &crate::manage::policy::Policy, get: Lookup) -> Option<DeepL> {
    if policy.disable_external_ai {
        return None;
    }
    deepl_from(get)
}

pub(super) fn deepl_from(get: Lookup) -> Option<DeepL> {
    get("PICACHO_DEEPL_API_KEY").map(|key| DeepL { key })
}

/// A LibreTranslate server, and its key where it takes one.
#[derive(Clone, Debug, PartialEq)]
pub struct LibreTranslate {
    /// The API key, sent with each request; `None` for a server of one's
    /// own that asks for none (LibreTranslate's `--api-keys` off).
    pub key: Option<String>,
    /// The server's address, without a trailing slash.
    pub url: String,
}

impl LibreTranslate {
    /// The server's host, as Settings and the reader name it.
    pub fn host(&self) -> String {
        url::Url::parse(&self.url)
            .ok()
            .and_then(|u| u.host_str().map(str::to_owned))
            .unwrap_or_else(|| self.url.clone())
    }

    /// The server's host with its port where that isn't the scheme's own
    /// ("lt.example", "localhost:5000"): what agreeing to send mail to it
    /// is bound to, so naming another server asks again.
    pub fn authority(&self) -> String {
        url::Url::parse(&self.url)
            .ok()
            .and_then(|u| {
                let host = u.host_str()?.to_owned();
                Some(match u.port() {
                    Some(port) => format!("{host}:{port}"),
                    None => host,
                })
            })
            .unwrap_or_else(|| self.url.clone())
    }

    /// The address of one of the server's endpoints (`path` starts with "/").
    pub fn endpoint(&self, path: &str) -> String {
        format!("{}{path}", self.url)
    }
}

/// The server LibreTranslate's key is for, when none is named.
pub const LIBRETRANSLATE_URL: &str = "https://libretranslate.com";

/// Why a LibreTranslate server's address isn't used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UrlProblem {
    /// Not an http or https address with a host.
    Invalid,
    /// Plain HTTP to another computer: mail would cross a network
    /// unencrypted.
    PlainHttp,
    /// A user name or password in the address (it would be shown, and kept,
    /// as plain text), or a query or fragment (the endpoints follow its path).
    Extra,
}

/// `url` checked as a LibreTranslate server's address: https, or plain
/// http only to this computer (a server run locally); with neither
/// credentials, a query nor a fragment. A path is kept (a server behind a
/// proxy at `/libretranslate`). The address, without a trailing slash.
pub fn libretranslate_url(url: &str) -> Result<String, UrlProblem> {
    let url = url.trim().trim_end_matches('/');
    let parsed = url::Url::parse(url).map_err(|_| UrlProblem::Invalid)?;
    let host = parsed.host().ok_or(UrlProblem::Invalid)?;
    // A comma would split the consent preference's list.
    if parsed.host_str().is_some_and(|h| h.contains(',')) {
        return Err(UrlProblem::Invalid);
    }
    match parsed.scheme() {
        "https" => {}
        "http" if is_loopback(&host) => {}
        "http" => return Err(UrlProblem::PlainHttp),
        _ => return Err(UrlProblem::Invalid),
    }
    if !parsed.username().is_empty()
        || parsed.password().is_some()
        || parsed.query().is_some()
        || parsed.fragment().is_some()
    {
        return Err(UrlProblem::Extra);
    }
    Ok(url.to_owned())
}

/// Whether `host` is this computer: "localhost" or a loopback address
/// (127.0.0.0/8, ::1).
fn is_loopback(host: &url::Host<&str>) -> bool {
    match host {
        url::Host::Domain(d) => d.eq_ignore_ascii_case("localhost"),
        url::Host::Ipv4(ip) => ip.is_loopback(),
        url::Host::Ipv6(ip) => ip.is_loopback(),
    }
}

/// Whether `host` is the public libretranslate.com, which always asks for
/// a key.
fn is_public_instance(host: &str) -> bool {
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    host == "libretranslate.com" || host.ends_with(".libretranslate.com")
}

/// LibreTranslate's server, and its key where one is set; `None` when
/// neither a key nor a server is set (or the server's address isn't one
/// to use, see `libretranslate_url`).
///
/// - A key alone uses libretranslate.com.
/// - A server alone is one's own that asks for no key (self-hosted,
///   LibreTranslate's default). libretranslate.com always asks for one, so
///   it isn't used without.
/// - Both: the server, with the key.
pub fn libretranslate() -> Option<LibreTranslate> {
    libretranslate_under(&crate::manage::policy::current(), &variable)
}

pub(super) fn libretranslate_under(
    policy: &crate::manage::policy::Policy,
    get: Lookup,
) -> Option<LibreTranslate> {
    // Not even a server of one's own: the organization keeps mail on the
    // device (`manage::policy`).
    if policy.disable_external_ai {
        return None;
    }
    libretranslate_from(get)
}

pub(super) fn libretranslate_from(get: Lookup) -> Option<LibreTranslate> {
    let key = get("PICACHO_LIBRETRANSLATE_API_KEY")
        .map(|k| k.trim().to_owned())
        .filter(|k| !k.is_empty());
    let named = get("PICACHO_LIBRETRANSLATE_URL").filter(|u| !u.trim().is_empty());
    if key.is_none() && named.is_none() {
        return None;
    }
    let url = libretranslate_url(named.as_deref().unwrap_or(LIBRETRANSLATE_URL)).ok()?;
    let server = LibreTranslate { key, url };
    if server.key.is_none() && is_public_instance(&server.host()) {
        return None;
    }
    Some(server)
}
