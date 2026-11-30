//! The translation services' API keys, from the environment. A service
//! whose key isn't set is turned off: it isn't offered, and nothing is
//! ever sent to it.
//!
//! Each variable is read when the app runs, so a person can use their own
//! key, and else as it was when the app was built (`option_env!`), so a
//! build for phones, which have no environment, can carry one.
//!
//! - `PICACHO_DEEPL_API_KEY`: DeepL's API. A Free key (ending `:fx`) uses
//!   api-free.deepl.com, any other api.deepl.com.
//! - `PICACHO_LIBRETRANSLATE_API_KEY`: a LibreTranslate server's key, with
//!   `PICACHO_LIBRETRANSLATE_URL` naming the server (libretranslate.com
//!   when unset).

/// A variable's value: the environment's, else the build's; `None` when
/// it is unset or empty in both.
fn variable(name: &str) -> Option<String> {
    let built = match name {
        "PICACHO_DEEPL_API_KEY" => option_env!("PICACHO_DEEPL_API_KEY"),
        "PICACHO_LIBRETRANSLATE_API_KEY" => option_env!("PICACHO_LIBRETRANSLATE_API_KEY"),
        "PICACHO_LIBRETRANSLATE_URL" => option_env!("PICACHO_LIBRETRANSLATE_URL"),
        _ => None,
    };
    std::env::var(name)
        .ok()
        .map(|v| v.trim().to_owned())
        .filter(|v| !v.is_empty())
        .or_else(|| {
            built
                .map(str::trim)
                .filter(|v| !v.is_empty())
                .map(Into::into)
        })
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

/// DeepL's key, when one is set.
pub fn deepl() -> Option<DeepL> {
    deepl_from(&variable)
}

pub(super) fn deepl_from(get: Lookup) -> Option<DeepL> {
    get("PICACHO_DEEPL_API_KEY").map(|key| DeepL { key })
}

/// A LibreTranslate server and its key.
#[derive(Clone, Debug, PartialEq)]
pub struct LibreTranslate {
    pub key: String,
    /// The server's address, without a trailing slash.
    pub url: String,
}

impl LibreTranslate {
    pub fn host(&self) -> String {
        url::Url::parse(&self.url)
            .ok()
            .and_then(|u| u.host_str().map(str::to_owned))
            .unwrap_or_else(|| self.url.clone())
    }
}

/// The server LibreTranslate's key is for, when none is named.
pub const LIBRETRANSLATE_URL: &str = "https://libretranslate.com";

/// LibreTranslate's key and server, when a key is set. A server named over
/// plain HTTP is used only on this computer (a server run locally): mail
/// isn't sent across a network unencrypted.
pub fn libretranslate() -> Option<LibreTranslate> {
    libretranslate_from(&variable)
}

pub(super) fn libretranslate_from(get: Lookup) -> Option<LibreTranslate> {
    let key = get("PICACHO_LIBRETRANSLATE_API_KEY")?;
    let url = get("PICACHO_LIBRETRANSLATE_URL").unwrap_or_else(|| LIBRETRANSLATE_URL.into());
    let url = url.trim_end_matches('/').to_owned();
    let parsed = url::Url::parse(&url).ok()?;
    let local = matches!(parsed.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"));
    if parsed.scheme() != "https" && !(parsed.scheme() == "http" && local) {
        return None;
    }
    Some(LibreTranslate { key, url })
}
