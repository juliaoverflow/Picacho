//! Step-up authentication (RFC 9470): a server may refuse a good access
//! token because the person signed in too long ago, or not strongly
//! enough, and say what it wants instead (`acr_values`, `max_age`, §3).
//! Renewing the token doesn't help, as a renewed one stands for the same
//! sign-in (§6.1). So the refusal asks the person to sign in again, as any
//! refused token does, and the next sign-in for that account or server
//! asks for what the server named (§4).
//!
//! What a server wants is kept in memory only: after a restart it says so
//! again. Nothing here opens the browser, so a server that keeps refusing
//! (§9) can't make it open: a sign-in that already asked for the same and
//! is still refused says so instead of asking for another.
use crate::manage::model::{Account, Service};
use crate::manage::status::AccessFailure;
use reqwest::header::{HeaderMap, WWW_AUTHENTICATE};
use std::sync::Mutex;
use std::time::Duration;
use web_time::Instant;

/// §3's error code.
const ERROR: &str = "insufficient_user_authentication";
/// The error an authorization server answers with when it can't meet the
/// request (§5, OpenID Connect Unmet Authentication Requirements).
const UNMET: &str = "unmet_authentication_requirements";
/// The most `acr_values` taken from a challenge, in the server's order,
/// and the longest. They're short names or URIs.
const MAX_ACR_VALUES: usize = 8;
const MAX_ACR_LEN: usize = 256;
/// The most `WWW-Authenticate` headers read.
const MAX_HEADERS: usize = 16;
/// The most sign-ins and wishes remembered; the oldest goes first.
const MAX_KNOWN: usize = 64;
/// A `max_age` shorter than this can't be expected to be met by the first
/// requests after a sign-in: refused within it, signing in again won't help.
const JUST_SIGNED_IN: Duration = Duration::from_secs(60);

/// What a server wants of the sign-in (§3); either may be missing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Requirements {
    /// Separated by spaces, the server's preferred first.
    acr_values: String,
    max_age: Option<(u32, String)>,
}

impl Requirements {
    /// The step-up challenge among a refusal's headers, for Bearer or DPoP
    /// tokens (§3). A value that can't be what it should is left out.
    fn read(headers: &HeaderMap) -> Option<Self> {
        headers
            .get_all(WWW_AUTHENTICATE)
            .iter()
            .take(MAX_HEADERS)
            .filter_map(|v| v.to_str().ok())
            .flat_map(|v| {
                ["bearer", "dpop"]
                    .into_iter()
                    .flat_map(|scheme| crate::sync::dav::challenges(v, scheme))
            })
            .find(|params| once(params, "error") == Some(ERROR))
            .map(|params| Self {
                acr_values: once(&params, "acr_values")
                    .map(acr_values)
                    .unwrap_or_default(),
                max_age: once(&params, "max_age").and_then(max_age),
            })
    }
    /// The authorization request's parameters for them (§4).
    pub(super) fn params(&self) -> impl Iterator<Item = (&'static str, &str)> {
        let acr = Some(("acr_values", self.acr_values.as_str())).filter(|(_, v)| !v.is_empty());
        let age = self.max_age.as_ref().map(|(_, v)| ("max_age", v.as_str()));
        acr.into_iter().chain(age)
    }
    /// Whether a sign-in `ago` that asked for these already did all that
    /// one asking for `wanted` would.
    fn cover(&self, wanted: &Self, ago: Duration) -> bool {
        let strong = wanted.acr_values.is_empty() || self.acr_values == wanted.acr_values;
        let recent = match (&wanted.max_age, &self.max_age) {
            (None, _) => true,
            (Some((wanted, _)), Some((asked, _))) => {
                asked <= wanted && ago <= Duration::from_secs((*wanted).into()).max(JUST_SIGNED_IN)
            }
            (Some(_), None) => false,
        };
        strong && recent
    }
}

/// The value of `name` where it's given once: a parameter mustn't be
/// repeated (RFC 9110 §11.2), and which one counts isn't guessed.
fn once<'a>(params: &'a [(String, String)], name: &str) -> Option<&'a str> {
    let mut found = params.iter().filter(|(k, _)| k.eq_ignore_ascii_case(name));
    let (_, value) = found.next()?;
    found.next().is_none().then_some(value)
}

fn acr_values(text: &str) -> String {
    text.split(' ')
        .filter(|v| {
            !v.is_empty()
                && v.len() <= MAX_ACR_LEN
                && v.bytes()
                    .all(|b| b.is_ascii_graphic() && b != b'"' && b != b'\\')
        })
        .take(MAX_ACR_VALUES)
        .collect::<Vec<_>>()
        .join(" ")
}

fn max_age(text: &str) -> Option<(u32, String)> {
    let digits = !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
    let seconds: u32 = text.parse().ok().filter(|_| digits)?;
    Some((seconds, seconds.to_string()))
}

/// Whose sign-in a token is: what stays the same between a sign-in and the
/// next one for the same account or server.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Holder(String);

impl Holder {
    pub fn account(account: &Account) -> Self {
        if account.service == Service::Pinal {
            return Self::pinal(&account.email);
        }
        Self(format!(
            "{:?} {} {} {}",
            account.provider,
            account.sso.as_ref().map_or("", |s| s.issuer.as_str()),
            account.incoming_host.to_ascii_lowercase(),
            account.email.to_lowercase()
        ))
    }
    pub(super) fn pinal(email: &str) -> Self {
        Self(format!("pinal {}", email.to_lowercase()))
    }
    /// A CalDAV or CardDAV server signed in to on its own.
    pub(super) fn dav(token_endpoint: &str) -> Self {
        Self(format!("dav {token_endpoint}"))
    }
}

type TokenHash = [u8; 32];

struct SignedIn {
    token: TokenHash,
    holder: Holder,
    /// What the sign-in asked for because a server wanted it, and when it
    /// was; `None` for one that asked for nothing, or from before a restart.
    asked: Option<(Requirements, Instant)>,
}

#[derive(Default)]
struct Known {
    signed_in: Vec<SignedIn>,
    wanted: Vec<(Holder, Requirements)>,
}

static KNOWN: Mutex<Known> = Mutex::new(Known {
    signed_in: Vec::new(),
    wanted: Vec::new(),
});

fn known() -> std::sync::MutexGuard<'static, Known> {
    KNOWN.lock().unwrap_or_else(|e| e.into_inner())
}

fn hash(token: &str) -> TokenHash {
    openssl::sha::sha256(token.as_bytes())
}

fn keep<T>(list: &mut Vec<T>, item: T) {
    if list.len() >= MAX_KNOWN {
        list.remove(0);
    }
    list.push(item);
}

/// What the next sign-in of `holder` is to ask for, where a server said.
pub fn wanted(holder: &Holder) -> Option<Requirements> {
    let known = known();
    let (_, wanted) = known.wanted.iter().find(|(h, _)| h == holder)?;
    Some(wanted.clone())
}

/// `token` was issued to `holder` by a sign-in that asked for `asked`.
pub(super) fn signed_in(token: &str, holder: Holder, asked: Option<Requirements>) {
    let token = hash(token);
    let mut known = known();
    known.wanted.retain(|(h, _)| *h != holder);
    known.signed_in.retain(|s| s.token != token);
    let asked = asked.map(|a| (a, Instant::now()));
    keep(
        &mut known.signed_in,
        SignedIn {
            token,
            holder,
            asked,
        },
    );
}

/// `token` is about to be used, and is `holder`'s.
pub fn used(token: &str, holder: Holder) {
    let token = hash(token);
    let mut known = known();
    match known.signed_in.iter_mut().find(|s| s.token == token) {
        Some(s) => s.holder = holder,
        None => keep(
            &mut known.signed_in,
            SignedIn {
                token,
                holder,
                asked: None,
            },
        ),
    }
}

/// `new` renews `old`: it stands for the same sign-in (§6.1).
pub(super) fn renewed(old: &str, new: &str) {
    let old = hash(old);
    if let Some(s) = known().signed_in.iter_mut().find(|s| s.token == old) {
        s.token = hash(new);
    }
}

/// The error for a refusal of `token` that asks for step-up
/// authentication, noting what the next sign-in is to ask for; `None` for
/// any other answer.
pub fn refused(token: &str, headers: &HeaderMap) -> Option<anyhow::Error> {
    let wanted = Requirements::read(headers)?;
    let token = hash(token);
    let mut known = known();
    let mut again = false;
    if let Some(s) = known.signed_in.iter().find(|s| s.token == token) {
        again = s
            .asked
            .as_ref()
            .is_some_and(|(asked, at)| asked.cover(&wanted, at.elapsed()));
        let holder = s.holder.clone();
        known.wanted.retain(|(h, _)| *h != holder);
        keep(&mut known.wanted, (holder, wanted));
    }
    let text = if again {
        t!("sync-oauth-step-up-still-refused")
    } else {
        t!("sync-oauth-step-up-sign-in-again")
    };
    Some(anyhow::Error::new(AccessFailure::Authentication).context(Refused(text)))
}

/// A token refused for its sign-in, as shown to the person.
#[derive(Debug)]
struct Refused(&'static str);
impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}

/// Whether `e` is `refused`'s: trying again with the same token won't help,
/// only signing in again.
pub fn needs_sign_in(e: &anyhow::Error) -> bool {
    e.downcast_ref::<Refused>().is_some()
}

/// The error for an answer that refuses the sign-in (401, 403), if
/// `response` is one: `refused` where it was an access token (`token`), else
/// `otherwise`.
pub fn refusal(
    token: Option<&str>,
    response: &reqwest::blocking::Response,
    otherwise: &'static str,
) -> Option<anyhow::Error> {
    matches!(response.status().as_u16(), 401 | 403).then(|| {
        token
            .and_then(|t| refused(t, response.headers()))
            .unwrap_or_else(|| anyhow::Error::new(AccessFailure::Authentication).context(otherwise))
    })
}

/// The authorization server can't meet what was asked for (§5).
#[derive(Debug)]
struct Unmet;
impl std::fmt::Display for Unmet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(t!("sync-oauth-step-up-unmet"))
    }
}
impl std::error::Error for Unmet {}

/// The error for the callback's `error`, where it's §5's.
pub(super) fn unmet(error: &str) -> Option<anyhow::Error> {
    (error == UNMET).then(|| anyhow::Error::new(Unmet))
}

/// `code`, what the browser came back with for `holder`. Where the
/// authorization server can't do what was asked, the next sign-in doesn't
/// ask for it (someone else may be signing in) unless the server still
/// wants it.
pub(super) fn answered(holder: &Holder, code: anyhow::Result<String>) -> anyhow::Result<String> {
    if let Err(e) = &code
        && e.downcast_ref::<Unmet>().is_some()
    {
        known().wanted.retain(|(h, _)| h != holder);
    }
    code
}

#[cfg(test)]
#[path = "step_up_tests.rs"]
mod tests;
