//! How Proton's servers are reached, beyond the proxy Settings → Network
//! gives them:
//!
//! - Certificate pinning: every connection to Proton's API (the bridge's
//!   client, and Picacho's own for contacts and calendars) must present one
//!   of Proton's keys, as Proton's apps require (`API_TLS_PINS`, the pins
//!   of Proton's own SDK for `*.proton.me`), on top of the system's
//!   certificate checks. A mismatch refuses the connection, is said so,
//!   and is reported to Proton through the account's own route.
//! - Alternative routing: where Proton can't be reached directly (blocked
//!   by a network or a country), its API is raced against Proton's relays,
//!   found by DNS-over-HTTPS (`d<base32 of the host>.protonpro.xyz`) and
//!   checked against the relays' own pins, as Proton's apps do. Only where
//!   the account's connections go straight to Proton: never around a proxy
//!   or Tor, and never where the account turned it off.
//! - Human verification mid-session (Proton's code 9001): Proton's check is
//!   shown as at sign-in, and the request repeated once it passes.
use super::super::proxy;
use protected_email_bridge::{
    api::{
        ApiClient, HumanVerificationChallenge, HumanVerifier, Route as ApiRoute, RouteRecovery,
        SolvedVerification,
        pinning::{self, PinFailure, PinFailureHook},
    },
    config::MobileConfig,
    mobile::transport::{self, AltRouting, DohResolver},
};
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use web_time::Instant;

/// Proton's keys for `*.proton.me` (current, hot and cold backups), as
/// Proton's SDK pins them (`muon`'s production environment; Proton Mail
/// Bridge's `TrustedAPIPins` has the same three).
pub(crate) const API_TLS_PINS: [&str; 3] = [
    "CT56BhOTmj5ZIPgb/xD5mH8rY3BLo/MlhP7oPyJUEDo=",
    "35Dx28/uzN3LeltkCBQ8RHK0tlNSa2kCpCRGNp34Gxc=",
    "qYIukVc63DEITct8sFT7ebIq5qsWmuscaIKeJx+5J5A=",
];
/// The keys of Proton's relays, used for alternative routing alone (never
/// for a direct host, nor the other way round).
pub(crate) const ALT_TLS_PINS: [&str; 4] = [
    "EU6TS9MO0L/GsDHvVc9D5fChYLNy5JdGYpJw0ccgetM=",
    "iKPIHPnDNqdkvOnTClQ8zQAIKG0XavaPkcEo0LBAABA=",
    "MSlVrBCdL0hKyczvgYVSRNm88RicyY04Q2y5qrBt0xA=",
    "C2UxW0T1Ckl9s+8cXfjXxlEqwAfPM4HiW2y3UdtBeCw=",
];
/// The domain of Proton's API hosts (`mail-api.proton.me`).
const API_DOMAIN: &str = "proton.me";
/// The domain of the relays' names.
pub(crate) const ALT_ROUTING_DOMAIN: &str = "protonpro.xyz";
/// Where pin mismatches are reported, as Proton's apps report them.
const TLS_REPORT_URL: &str = "https://reports.proton.me/reports/tls";
/// How long after a pin mismatch a failure to reach Proton names it.
const PIN_FAILURE_RECENT: Duration = Duration::from_secs(300);
/// The most often a host's mismatch is reported.
const REPORT_EVERY: Duration = Duration::from_secs(3600);
/// The most hosts whose last report is remembered.
const MAX_REPORTED: usize = 32;
/// A race this recent stands for concurrent failures (`transport::RECENT_RACE`).
const RECENT_RACE: Duration = transport::RECENT_RACE;
/// How long a relay's addresses found for Picacho's own requests are kept.
const ALT_ADDRESSES_FOR: Duration = Duration::from_secs(600);
/// The most hosts whose relay addresses are kept.
const MAX_ALT_HOSTS: usize = 8;
/// The most addresses taken for one relay name.
const MAX_ALT_ADDRESSES: usize = 16;
/// A human verification closed or failed isn't shown again for this long:
/// background work asking again at once would put it back on screen.
const DECLINED_FOR: Duration = Duration::from_secs(600);

pub(crate) fn pins() -> Vec<String> {
    API_TLS_PINS.iter().map(|p| (*p).to_owned()).collect()
}
pub(crate) fn alt_pins() -> Vec<String> {
    ALT_TLS_PINS.iter().map(|p| (*p).to_owned()).collect()
}

/// What alternative routing needs of the deployment.
fn mobile_config() -> Arc<MobileConfig> {
    static CONFIG: std::sync::OnceLock<Arc<MobileConfig>> = std::sync::OnceLock::new();
    CONFIG
        .get_or_init(|| {
            Arc::new(MobileConfig {
                api_domain: API_DOMAIN.into(),
                product: "mail".into(),
                alt_routing_domain: ALT_ROUTING_DOMAIN.into(),
                api_tls_pins_alt: alt_pins(),
                ..Default::default()
            })
        })
        .clone()
}

/// Accounts that turned alternative routing off (`SyncSettings::
/// proton_alt_routing`), by id.
static OFF: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Whether account `id` lets its Proton requests take Proton's relays.
pub(crate) fn allow(id: &str, on: bool) {
    let mut off = OFF.lock().unwrap_or_else(|e| e.into_inner());
    off.retain(|a| a != id);
    if !on {
        off.push(id.to_owned());
    }
}

/// Whether `route`'s requests may take Proton's relays: the account allows
/// it, and they go straight to Proton (not through a proxy or Tor, which
/// the relay race would leave: its lookups and handshakes are made
/// directly), and names may be looked up here.
pub(crate) fn may_reroute(route: &proxy::Route) -> bool {
    if let Some(id) = route.account_id()
        && OFF.lock().unwrap_or_else(|e| e.into_inner()).contains(&id)
    {
        return false;
    }
    let api = url::Url::parse(super::API_BASE_URL).expect("a valid URL");
    !proxy::tor_for(route)
        && !proxy::intercepts_for(route, &api)
        && proxy::local_dns_allowed_for(route)
}

/// The relay route a client of Picacho's was moved to, by its indirect
/// host: Picacho's own requests (`pim`) follow it.
static REROUTED: Mutex<Vec<(String, ApiRoute)>> = Mutex::new(Vec::new());

fn note_rerouted(route: &ApiRoute) {
    let Some(host) = host_of(&route.base_url) else {
        return;
    };
    let mut kept = REROUTED.lock().unwrap_or_else(|e| e.into_inner());
    kept.retain(|(h, _)| *h != host);
    if kept.len() >= MAX_ALT_HOSTS {
        kept.remove(0);
    }
    kept.push((host, route.clone()));
}

fn host_of(url: &str) -> Option<String> {
    url::Url::parse(url)
        .ok()?
        .host_str()
        .map(|h| h.to_ascii_lowercase())
}

/// Whether `base` (a client's base URL now) is one of Proton's relays.
pub(crate) fn is_relay(base: &str) -> bool {
    host_of(base).is_some_and(|h| h.ends_with(&format!(".{ALT_ROUTING_DOMAIN}")))
}

/// Re-races Proton's API host against its relays after a request found no
/// way through, and moves the client to the winner (§16.3.8 step 6).
pub(crate) struct Rerouting {
    route: proxy::Route,
    alt: AltRouting,
    last: tokio::sync::Mutex<Option<Instant>>,
}

impl Rerouting {
    pub(crate) fn new(route: proxy::Route) -> protected_email_bridge::Result<Self> {
        Ok(Self {
            route,
            alt: AltRouting::new(mobile_config())?,
            last: tokio::sync::Mutex::new(None),
        })
    }
}

impl RouteRecovery for Rerouting {
    fn recover<'a>(&'a self, api: &'a ApiClient) -> futures::future::BoxFuture<'a, bool> {
        Box::pin(async move {
            if !may_reroute(&self.route) {
                return false;
            }
            let mut last = self.last.lock().await;
            if last.is_some_and(|t| t.elapsed() < RECENT_RACE) {
                return true;
            }
            tokio::time::sleep(transport::RERACE_DELAY).await;
            match self.alt.select(api).await {
                Ok(route) => {
                    note_rerouted(&route);
                    *last = Some(Instant::now());
                    true
                }
                Err(_) => false,
            }
        })
    }
}

/// When a pin mismatch was last seen, and of which host.
static LAST_MISMATCH: Mutex<Option<(Instant, String)>> = Mutex::new(None);
/// When each host's mismatch was last reported.
static REPORTED: Mutex<Vec<(String, Instant)>> = Mutex::new(Vec::new());

/// The host whose certificate didn't match Proton's pins lately, if any.
pub(crate) fn recent_mismatch() -> Option<String> {
    LAST_MISMATCH
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .filter(|(at, _)| at.elapsed() < PIN_FAILURE_RECENT)
        .map(|(_, host)| host.clone())
}

/// What a pin mismatch does: noted (for the error said), and reported to
/// Proton by `route`'s way at most once an hour a host.
pub(crate) fn on_pin_failure(route: proxy::Route, app_version: String) -> PinFailureHook {
    Arc::new(move |failure: &PinFailure| {
        *LAST_MISMATCH.lock().unwrap_or_else(|e| e.into_inner()) =
            Some((Instant::now(), failure.host.clone()));
        if !due_report(&failure.host) {
            return;
        }
        let (route, failure, app_version) = (route.clone(), failure.clone(), app_version.clone());
        let _ = crate::sys::thread::Builder::new()
            .name("proton-pin-report".into())
            .spawn(move || report(&route, &failure, &app_version));
    })
}

fn due_report(host: &str) -> bool {
    let mut reported = REPORTED.lock().unwrap_or_else(|e| e.into_inner());
    reported.retain(|(_, at)| at.elapsed() < REPORT_EVERY);
    if reported.iter().any(|(h, _)| h == host) {
        return false;
    }
    if reported.len() >= MAX_REPORTED {
        reported.remove(0);
    }
    reported.push((host.to_owned(), Instant::now()));
    true
}

/// Sends the report (RFC 7469's form) the account's way: the bridge's own
/// sender ignores the proxy, which would take it around Tor.
fn report(route: &proxy::Route, failure: &PinFailure, app_version: &str) {
    let body = pinning::tls_report(
        failure,
        443,
        &pins(),
        app_version,
        chrono::Utc::now().timestamp(),
    );
    let client = proxy::http_client_for(route.clone())
        .timeout(Duration::from_secs(30))
        .redirect(reqwest::redirect::Policy::none())
        .https_only(true)
        .build();
    if let Ok(client) = client {
        let _ = client
            .post(TLS_REPORT_URL)
            .header("x-pm-appversion", app_version)
            .json(&body)
            .send();
    }
}

/// Shows Proton's check when a request mid-session needs it (code 9001),
/// on a thread of its own, one at a time; the request is repeated with the
/// result. A check closed or failed isn't shown again for `DECLINED_FOR`.
pub(crate) struct Verifier {
    pub(crate) route: proxy::Route,
}

static SHOWING: Mutex<()> = Mutex::new(());
static DECLINED: Mutex<Option<Instant>> = Mutex::new(None);
/// Whether this process has put Picacho's window up: only then is Proton's
/// check shown mid-session. The background process, the command line and
/// iOS's extensions have no window to show it over, so a request needing it
/// fails there at once, and the window shows it when it asks again.
static WINDOWED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// This process shows Picacho's window (`WINDOWED`).
pub(crate) fn shows_checks() {
    WINDOWED.store(true, std::sync::atomic::Ordering::Release);
}

impl HumanVerifier for Verifier {
    fn verify(
        &self,
        challenge: HumanVerificationChallenge,
    ) -> futures::future::BoxFuture<'static, Option<SolvedVerification>> {
        let route = self.route.clone();
        Box::pin(async move {
            tokio::task::spawn_blocking(move || solve(&challenge, &route))
                .await
                .ok()
                .flatten()
        })
    }
}

/// Whether a check may be shown now.
fn may_show() -> bool {
    !DECLINED
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .is_some_and(|at| at.elapsed() < DECLINED_FOR)
}

fn solve(
    challenge: &HumanVerificationChallenge,
    route: &proxy::Route,
) -> Option<SolvedVerification> {
    let token = challenge.token.trim();
    if token.is_empty()
        || token.len() > 4096
        || cfg!(test)
        || !WINDOWED.load(std::sync::atomic::Ordering::Acquire)
    {
        return None;
    }
    let _one = SHOWING.lock().unwrap_or_else(|e| e.into_inner());
    if !may_show() {
        return None;
    }
    static NEVER: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    match super::verify_human(&challenge.methods, token, &NEVER, route) {
        Ok(passed) => Some(SolvedVerification {
            token: passed.token,
            token_type: passed
                .methods
                .into_iter()
                .next()
                .unwrap_or_else(|| "captcha".into()),
        }),
        Err(_) => {
            *DECLINED.lock().unwrap_or_else(|e| e.into_inner()) = Some(Instant::now());
            None
        }
    }
}

/// Relay addresses found for Picacho's own requests, by direct host.
static RELAYS: Mutex<Vec<(String, Instant, Vec<SocketAddr>)>> = Mutex::new(Vec::new());

/// Where Picacho's own request to direct host `host` goes while its
/// session's client is on a relay (`is_relay`): the relay's name, its
/// addresses (DNS-over-HTTPS, kept `ALT_ADDRESSES_FOR`) and the header
/// naming `host` to it.
pub(crate) async fn relay_for(host: &str) -> anyhow::Result<(String, Vec<SocketAddr>)> {
    let indirect = transport::indirect_name(host, ALT_ROUTING_DOMAIN);
    if let Some((_, _, addrs)) = RELAYS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .find(|(h, at, _)| h == host && at.elapsed() < ALT_ADDRESSES_FOR)
    {
        return Ok((indirect, addrs.clone()));
    }
    // The client's own route, where it names this host.
    let kept = REROUTED
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .find(|(h, _)| h.eq_ignore_ascii_case(&indirect))
        .and_then(|(_, r)| {
            r.resolve
                .iter()
                .find(|(n, _)| n.eq_ignore_ascii_case(&indirect))
                .cloned()
        });
    let addrs = match kept {
        Some((_, addrs)) => addrs,
        None => {
            let doh = DohResolver::with_user_agent(
                transport::DOH_RESOLVERS,
                Some(crate::sync::USER_AGENT),
            )
            .map_err(|e| anyhow::anyhow!(e.to_string()))?;
            doh.resolve_indirect(&indirect)
                .await
                .map_err(|e| anyhow::anyhow!(e.to_string()))?
                .into_iter()
                .take(MAX_ALT_ADDRESSES)
                .map(|ip| SocketAddr::new(ip, 443))
                .collect()
        }
    };
    anyhow::ensure!(!addrs.is_empty(), "no relay address for {host}");
    let mut relays = RELAYS.lock().unwrap_or_else(|e| e.into_inner());
    relays.retain(|(h, at, _)| h != host && at.elapsed() < ALT_ADDRESSES_FOR);
    if relays.len() >= MAX_ALT_HOSTS {
        relays.remove(0);
    }
    relays.push((host.to_owned(), Instant::now(), addrs.clone()));
    Ok((indirect, addrs))
}

/// TLS for Picacho's own requests: the system's checks and `pins` (a
/// rustls configuration, as reqwest's `tls_backend_preconfigured` takes).
pub(crate) fn pinned_tls(pins: &[String]) -> anyhow::Result<impl std::any::Any + Send + 'static> {
    pinning::pinned_client_config(pins, None).map_err(|e| anyhow::anyhow!(e.to_string()))
}

/// Proton's failure said with the pin mismatch behind it, if one was seen
/// lately.
pub(crate) fn mismatch_said(why: &str) -> Option<String> {
    let host = recent_mismatch()?;
    Some(t!("sync-proton-pin-mismatch", host = host, why = why))
}

#[cfg(test)]
#[path = "routing_tests.rs"]
mod tests;
