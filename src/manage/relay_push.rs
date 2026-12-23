//! Instant notifications through a self-hosted push relay
//! (`sync::push_relay`), for the accounts whose servers can't reach the
//! device themselves, on every platform.
//!
//! - **Registering** (`register_with`, shared with iOS's `apns_push`): the
//!   relay is asked for the account's endpoint, kept so it's asked again
//!   only when the way the device is reached, the relay or the server's
//!   VAPID key changes, and the account's server is subscribed to it: a JMAP
//!   push subscription, a Microsoft Graph change notification subscription
//!   (`graph_push`), or Gmail's watch on the relay's Pub/Sub topic
//!   (`gmail_push`). A Tuta account's push identifier is registered with
//!   Tuta first, and the relay given its notification stream to follow
//!   (`tuta_push`); that registration is made again each time, as the
//!   relay keeps it only 30 days after the last.
//! - **Reaching the device** away from iOS (`Route`): Microsoft 365 and
//!   Outlook (Graph), Gmail API and Tuta accounts go through the relay to the
//!   platform's UnifiedPush distributor where there is one (Android, a
//!   Linux desktop with one on its session bus: `Transport::WebPush`, the
//!   distributor's endpoint with this installation's Web Push keys), else
//!   to Picacho's own FCM connection to the relay's Firebase project
//!   (`sync::relay_fcm`, `Transport::Fcm`). On Windows and macOS, which
//!   have no distributor, the relay's FCM is JMAP push's distributor too
//!   (`FcmDistributor`). JMAP accounts elsewhere go straight to the
//!   distributor, as before (`jmap_push`).
//! - **Hearing pushes**: the distributor's callbacks come to the
//!   `push_*` methods below, which tell JMAP's tokens from the relayed
//!   accounts'; what the relay delivered (`push_relay::read_delivery`'s
//!   JSON, encrypted to this installation's keys through a distributor) names
//!   the account to check. An account whose pushes reach this process while
//!   it runs has its watcher wait for them (`relay_push_live`), asking
//!   itself only every few minutes.
//!
//! Settings → General → Instant notifications turns it all off (every
//! subscription, watch and registration goes), as it does JMAP's.
use super::Backend;
use super::jmap_push::{self, Distributor};
use crate::manage::model::{Account, Provider};
use crate::sync::push_relay::{self, Info, Kind, Transport};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, OnceLock, Weak, mpsc};
use std::time::Duration;
use web_time::Instant;

/// Settings → General: instant notifications ("false" turns them off).
pub const PREFERENCE: &str = "instant_notifications";
/// The relay's endpoints for this installation away from iOS, by instance.
const ENDPOINTS: &str = "relay_endpoints";
/// iOS's (`apns_push`), by instance too.
pub(crate) const APNS_ENDPOINTS: &str = "apns_endpoints";
/// How many endpoints are remembered (one per account).
const MOST_ENDPOINTS: usize = 64;
/// How often everything is registered again.
#[cfg_attr(any(target_os = "ios", test), allow(dead_code))]
const AGAIN: Duration = Duration::from_secs(6 * 3600);
/// How long what a relay serves is believed.
const INFO_LIFETIME: Duration = Duration::from_secs(3600);
/// How often an account whose pushes come anyway asks itself.
pub(crate) const PUSHED_WATCH: Duration = Duration::from_secs(10 * 60);

/// An endpoint the relay gave, and for what.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Cached {
    pub relay: String,
    /// A digest of how the device is reached (never the token itself).
    pub device: String,
    #[serde(default)]
    pub vapid: String,
    pub endpoint: String,
    /// Gmail: the topic the relay gave.
    #[serde(default)]
    pub topic: String,
    /// When it was given (Unix seconds), so the oldest go first.
    #[serde(default)]
    pub made: i64,
}

/// Whether instant notifications are on (Settings → General).
pub fn enabled(store: &crate::manage::store::Store) -> bool {
    store.preference(PREFERENCE).as_deref() != Some("false")
}

/// A short digest of `text` (how a device is reached), for keeping.
pub(crate) fn digest(text: &str) -> String {
    use sha2::Digest as _;
    sha2::Sha256::digest(text.as_bytes())
        .iter()
        .take(16)
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// The endpoints kept under `key`.
pub(crate) fn endpoints(
    store: &crate::manage::store::Store,
    key: &str,
) -> BTreeMap<String, Cached> {
    store
        .preference(key)
        .and_then(|v| serde_json::from_str(&v).ok())
        .unwrap_or_default()
}

/// Keeps `kept` under `key`, the oldest dropped past `MOST_ENDPOINTS`.
pub(crate) fn keep_endpoints(
    store: &crate::manage::store::Store,
    key: &str,
    mut kept: BTreeMap<String, Cached>,
) {
    while kept.len() > MOST_ENDPOINTS {
        let Some(oldest) = kept
            .iter()
            .min_by_key(|(_, c)| c.made)
            .map(|(k, _)| k.clone())
        else {
            break;
        };
        kept.remove(&oldest);
    }
    match serde_json::to_string(&kept) {
        Ok(json) => {
            if let Err(e) = store.set_preference(key, &json) {
                note(&format!("couldn't keep the endpoints: {e:#}"));
            }
        }
        Err(e) => note(&e.to_string()),
    }
}

/// The endpoint kept for `instance`, wherever it was registered from (the
/// relay's way away from iOS, or APNs).
pub(crate) fn endpoint_for(store: &crate::manage::store::Store, instance: &str) -> Option<Cached> {
    [ENDPOINTS, APNS_ENDPOINTS]
        .into_iter()
        .find_map(|key| endpoints(store, key).remove(instance))
}

/// Forgets the endpoints kept for `instance`, wherever they were.
pub(crate) fn forget_everywhere(store: &crate::manage::store::Store, instance: &str) {
    for key in [ENDPOINTS, APNS_ENDPOINTS] {
        forget(store, key, instance);
    }
}

/// Forgets the endpoint kept under `key` for `instance`.
pub(crate) fn forget(store: &crate::manage::store::Store, key: &str, instance: &str) {
    let mut kept = endpoints(store, key);
    if kept.remove(instance).is_some() {
        keep_endpoints(store, key, kept);
    }
}

pub(crate) fn note(message: &str) {
    #[cfg(any(target_os = "android", target_os = "ios"))]
    log::warn!("instant notifications: {message}");
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    eprintln!("Picacho: instant notifications: {message}");
}

/// Registers `instance` (of `kind`) with the relay at `relay`, the device
/// reached by `transport` (`device`, a digest of it, says whether a kept
/// endpoint is still for it), and subscribes the account's server to the
/// endpoint. Endpoints are kept under `key`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn register_with(
    backend: &Backend,
    key: &str,
    relay: &str,
    transport: &Transport<'_>,
    device: &str,
    instance: &str,
    vapid: Option<&str>,
    kind: Kind,
) -> Result<()> {
    let store = &backend.store;
    let account = match kind {
        Kind::Gmail => Some(backend.gmail_push_account(instance)?.email),
        _ => None,
    };
    let tuta = match kind {
        Kind::Tuta => Some(backend.tuta_push_sse(instance)?),
        _ => None,
    };
    let mut kept = endpoints(store, key);
    // Tuta's is made again each time: the relay keeps it 30 days after the
    // last, and the stream's request changes with Tuta's schema.
    let wanted = |c: &Cached| {
        c.relay == relay
            && c.device == device
            && c.vapid == vapid.unwrap_or_default()
            && (kind != Kind::Gmail || !c.topic.is_empty())
            && kind != Kind::Tuta
    };
    let cached = match kept.get(instance).filter(|c| wanted(c)) {
        Some(c) => c.clone(),
        None => {
            let registered = push_relay::register(
                relay,
                &push_relay::Registration {
                    transport: transport.clone(),
                    instance,
                    vapid,
                    kind,
                    account: account.as_deref(),
                    credentials: None,
                    tuta: tuta.as_ref(),
                },
            )?;
            let cached = Cached {
                relay: relay.to_owned(),
                device: device.to_owned(),
                vapid: vapid.unwrap_or_default().to_owned(),
                endpoint: registered.endpoint,
                topic: registered.topic.unwrap_or_default(),
                made: chrono::Utc::now().timestamp(),
            };
            // A Gmail registration replaced (the device is reached another
            // way now) is dropped from the relay, which keeps those.
            if let (Some(account), Some(old)) = (&account, kept.get(instance))
                && old.endpoint != cached.endpoint
            {
                let _ = push_relay::unregister(&old.relay, &old.endpoint, account);
            }
            // So is Tuta's, whose stream the relay would follow for the old
            // way to the device too.
            if let (Some(sse), Some(old)) = (&tuta, kept.get(instance))
                && (old.endpoint != cached.endpoint || old.relay != relay)
            {
                let _ = push_relay::unregister_tuta(&old.relay, &old.endpoint, &sse.identifier);
            }
            kept.insert(instance.to_owned(), cached.clone());
            keep_endpoints(store, key, kept);
            cached
        }
    };
    match kind {
        Kind::WebPush => backend.web_push_endpoint(instance, &cached.endpoint),
        Kind::Graph => backend.graph_push_subscribe(instance, &cached.endpoint),
        Kind::Gmail => {
            backend.gmail_push_subscribe(instance, relay, &cached.endpoint, &cached.topic)
        }
        // Registered apart (`proton_relay`): nothing subscribes to it.
        Kind::Proton => Ok(()),
        // The push identifier was registered with Tuta before.
        Kind::Tuta => Ok(()),
    }
}

/// What a relay serves, asked at most once an hour.
pub(crate) fn relay_info(relay: &str) -> Result<Info> {
    static KEPT: Mutex<Option<(String, Instant, Info)>> = Mutex::new(None);
    if let Some((r, when, info)) = &*KEPT.lock().unwrap_or_else(|e| e.into_inner())
        && r == relay
        && when.elapsed() < INFO_LIFETIME
    {
        return Ok(info.clone());
    }
    let info = push_relay::info(relay)?;
    *KEPT.lock().unwrap_or_else(|e| e.into_inner()) =
        Some((relay.to_owned(), Instant::now(), info.clone()));
    Ok(info)
}

/// How the relay reaches this device away from iOS.
#[cfg_attr(target_os = "ios", allow(dead_code))]
#[derive(Debug, PartialEq, Eq)]
enum Route {
    /// Through the platform's UnifiedPush distributor.
    Distributor,
    /// Through Picacho's own FCM connection, with its token.
    Fcm(String),
    /// Through FCM, once the connection has its token.
    Pending,
    /// No way the relay delivers reaches this device.
    None,
}

impl Backend {
    /// The accounts the relay pushes for away from iOS's own path: Graph,
    /// Gmail API and Tuta accounts, with their tokens and kinds.
    pub(crate) fn relayed(&self) -> Vec<(Account, Kind)> {
        let mut out: Vec<(Account, Kind)> = self
            .graph_push_accounts()
            .into_iter()
            .map(|a| (a, Kind::Graph))
            .collect();
        out.extend(
            self.gmail_push_accounts()
                .into_iter()
                .map(|a| (a, Kind::Gmail)),
        );
        out.extend(
            self.tuta_push_accounts()
                .into_iter()
                .map(|a| (a, Kind::Tuta)),
        );
        out
    }

    fn relayed_token(&self, account: &Account, kind: Kind) -> Result<String> {
        match kind {
            Kind::Gmail => self.gmail_push_token(&account.id),
            Kind::Tuta => self.tuta_push_token(&account.id),
            _ => self.graph_push_token(&account.id),
        }
    }

    /// The relayed account `token` names, and its kind.
    pub(crate) fn relayed_account(&self, token: &str) -> Result<(Account, Kind)> {
        if let Ok(a) = self.graph_push_account(token) {
            return Ok((a, Kind::Graph));
        }
        if let Ok(a) = self.tuta_push_account(token) {
            return Ok((a, Kind::Tuta));
        }
        Ok((self.gmail_push_account(token)?, Kind::Gmail))
    }

    /// How the relay reaches this device (starting the FCM connection
    /// where that's the way).
    fn relay_route(self: &Arc<Self>, info: &Info) -> Route {
        if let Some(d) = jmap_push::distributor()
            && d.native()
            && d.available()
            && info.delivers("webpush")
        {
            // A distributor came (or came back): FCM isn't needed.
            #[cfg(not(target_os = "ios"))]
            crate::sync::relay_fcm::stop();
            return Route::Distributor;
        }
        #[cfg(not(target_os = "ios"))]
        if let Some(firebase) = crate::sync::relay_fcm::firebase()
            && info.delivers("fcm")
        {
            start_fcm(self, firebase);
            return match crate::sync::relay_fcm::token() {
                Some(token) => Route::Fcm(token),
                None => Route::Pending,
            };
        }
        Route::None
    }

    /// Registers every relayed account (instant notifications on and a
    /// relay set), the way the relay reaches this device; renews their
    /// subscriptions and watches. Away from iOS, at start and every few
    /// hours (`start`), and when the platform's distributor asks.
    pub fn relay_push_register(self: &Arc<Self>) {
        if cfg!(target_os = "ios") || !enabled(&self.store) {
            return;
        }
        let Some(relay) = push_relay::configured() else {
            return;
        };
        let info = match relay_info(&relay) {
            Ok(info) => info,
            Err(e) => return note(&format!("{e:#}")),
        };
        // Proton's registration with the relay, made again (it lasts 30
        // days after the last), or moved between the relay and Picacho's
        // own connection as the distributor comes and goes.
        if info.takes(Kind::Proton) {
            self.reconcile_proton_push();
        }
        let accounts: Vec<(Account, Kind)> = self
            .relayed()
            .into_iter()
            .filter(|(_, kind)| info.takes(*kind))
            .collect();
        let fcm_jmap = jmap_push::distributor().is_some_and(|d| !d.native());
        if accounts.is_empty() && !fcm_jmap {
            // Nothing for the relay's FCM to carry.
            #[cfg(not(target_os = "ios"))]
            crate::sync::relay_fcm::stop();
            return;
        }
        match self.relay_route(&info) {
            Route::Distributor => {
                let Some(d) = jmap_push::distributor() else {
                    return;
                };
                for (a, kind) in &accounts {
                    match self.relayed_token(a, *kind) {
                        Ok(token) => d.register(&token, info.vapid.as_deref()),
                        Err(e) => note(&format!("{e:#}")),
                    }
                }
            }
            Route::Fcm(token) => {
                let device = digest(&format!("fcm:{token}"));
                for (a, kind) in &accounts {
                    let registered = self.relayed_token(a, *kind).and_then(|instance| {
                        register_with(
                            self,
                            ENDPOINTS,
                            &relay,
                            &Transport::Fcm { token: &token },
                            &device,
                            &instance,
                            None,
                            *kind,
                        )
                        .inspect_err(|_| {
                            forget(&self.store, ENDPOINTS, &instance);
                            let _ = self.relayed_registration_failed(&instance, *kind);
                        })
                    });
                    if let Err(e) = registered {
                        note(&format!("couldn't register an account: {e:#}"));
                    }
                }
                if fcm_jmap {
                    self.jmap_push_register();
                    self.dav_push_register();
                }
            }
            Route::Pending | Route::None => {}
        }
    }

    /// The distributor gave the relayed account `token` names an endpoint:
    /// it's registered with the relay, its server subscribed.
    #[cfg_attr(
        not(any(target_os = "android", target_os = "linux", target_os = "freebsd")),
        allow(dead_code)
    )]
    pub(crate) fn relay_push_endpoint(&self, token: &str, endpoint: &str) -> Result<()> {
        let relay = push_relay::configured().context("no push relay is set")?;
        self.relay_push_endpoint_at(&relay, token, endpoint)
    }

    /// `relay_push_endpoint`, with the relay at `relay`.
    pub(crate) fn relay_push_endpoint_at(
        &self,
        relay: &str,
        token: &str,
        endpoint: &str,
    ) -> Result<()> {
        let (_, kind) = self.relayed_account(token)?;
        let keys = self.push_keys()?;
        let (p256dh, auth) = (keys.p256dh()?, keys.auth());
        register_with(
            self,
            ENDPOINTS,
            relay,
            &Transport::WebPush {
                endpoint,
                p256dh: &p256dh,
                auth: &auth,
            },
            &digest(&format!("webpush:{endpoint}")),
            token,
            None,
            kind,
        )
        .inspect_err(|_| forget(&self.store, ENDPOINTS, token))
    }

    /// What the relay delivered for the relayed account `token` names,
    /// through the distributor (encrypted to this installation's keys):
    /// the account to check.
    pub(crate) fn relay_push_message(&self, token: &str, body: &[u8]) -> Result<Option<Account>> {
        anyhow::ensure!(
            body.len() <= jmap_push::MOST_PUSH,
            t!("sync-webpush-the-push-message-is-malformed")
        );
        let (account, _) = self.relayed_account(token)?;
        let plain = self.push_keys()?.decrypt(body)?;
        let (instance, _) = push_relay::read_delivery(&plain)?;
        anyhow::ensure!(instance == token, "the push names another account");
        Ok(Some(account))
    }

    /// What arrived over the relay's FCM: the account it names (to check),
    /// a JMAP message answered or read on the way.
    #[cfg_attr(target_os = "ios", allow(dead_code))]
    pub(crate) fn relay_fcm_message(&self, json: &[u8]) -> Result<Option<Account>> {
        let (instance, body) = push_relay::read_delivery(json)?;
        if let Ok((account, _)) = self.relayed_account(&instance) {
            return Ok(Some(account));
        }
        match body {
            Some(body) => self.web_push_message(&instance, &body),
            // Too large to carry: a calendar or contacts source is read
            // again; an account checked.
            None if self.dav_push_unread(&instance) => Ok(None),
            None => self.push_account(&instance).map(Some),
        }
    }

    pub(crate) fn relayed_registration_failed(&self, token: &str, kind: Kind) -> Result<()> {
        match kind {
            Kind::Gmail => self.gmail_push_registration_failed(token),
            Kind::Tuta => self.tuta_push_registration_failed(token),
            Kind::Graph => self.graph_push_registration_failed(token),
            Kind::WebPush => self.web_push_registration_failed(token),
            Kind::Proton => Ok(()),
        }
    }

    /// Whether `account`'s pushes stand in for its watcher's questions: the
    /// relay pushes for it, the way it does reaches this process while it
    /// runs, and its subscription (or watch) lasts a while yet.
    pub(crate) fn relay_push_live(&self, account: &Account) -> bool {
        if !enabled(&self.store) || push_relay::configured().is_none() {
            return false;
        }
        let subscribed = if account.graph() {
            self.graph_push_subscribed(account)
        } else if account.gmail_api() {
            self.gmail_push_watching(account)
        } else {
            false
        };
        #[cfg(not(target_os = "ios"))]
        let fcm = crate::sync::relay_fcm::connected();
        #[cfg(target_os = "ios")]
        let fcm = false;
        let distributed =
            jmap_push::distributor().is_some_and(|d| d.native() && d.replaces_watch());
        subscribed && (distributed || fcm)
    }

    /// Every relayed account's subscription and watch goes, with what was
    /// kept of them and their distributor registrations; the relay's FCM
    /// connection stops.
    pub fn relay_push_disable_all(&self) {
        if let Some(d) = jmap_push::distributor() {
            for (a, kind) in self.relayed() {
                if let Ok(token) = self.relayed_token(&a, kind) {
                    d.unregister(&token);
                }
            }
        }
        self.graph_push_disable_all();
        self.gmail_push_disable_all();
        self.tuta_push_disable_all();
        let _ = self.store.remove_preference(ENDPOINTS);
        #[cfg(not(target_os = "ios"))]
        crate::sync::relay_fcm::stop();
    }

    // The platform distributor's callbacks, for JMAP's tokens and the
    // relayed accounts' alike.

    /// Every account registered with the distributor (JMAP's and the
    /// relayed ones), subscriptions renewed.
    #[cfg_attr(
        not(any(target_os = "android", target_os = "linux", target_os = "freebsd")),
        allow(dead_code)
    )]
    pub fn push_register(self: &Arc<Self>) {
        self.jmap_push_register();
        self.dav_push_register();
        self.relay_push_register();
    }

    /// Whether `token` is one Picacho gave the distributor.
    #[cfg_attr(not(target_os = "android"), allow(dead_code))]
    pub fn push_known(&self, token: &str) -> bool {
        self.push_account(token).is_ok()
            || self.dav_push_known(token)
            || self.relayed_account(token).is_ok()
            || self.is_proton_relay(token)
    }

    /// Every token Picacho gave the distributor.
    #[cfg_attr(not(any(target_os = "linux", target_os = "freebsd")), allow(dead_code))]
    pub fn push_tokens(&self) -> Vec<String> {
        let mut tokens = self.jmap_push_tokens();
        tokens.extend(self.dav_push_tokens());
        for (a, kind) in self.relayed() {
            if let Ok(token) = self.relayed_token(&a, kind) {
                tokens.push(token);
            }
        }
        let proton = self.proton_relay_instance_if_any();
        tokens.extend(proton);
        tokens
    }

    /// The distributor gave the account `token` names an endpoint.
    #[cfg_attr(
        not(any(target_os = "android", target_os = "linux", target_os = "freebsd")),
        allow(dead_code)
    )]
    pub fn push_endpoint(self: &Arc<Self>, token: &str, endpoint: &str) -> Result<()> {
        if self.push_account(token).is_ok() {
            return self.jmap_push_endpoint(token, endpoint);
        }
        if self.dav_push_known(token) {
            return self.dav_push_endpoint(token, endpoint);
        }
        if self.is_proton_relay(token) {
            return self.proton_relay_endpoint(endpoint);
        }
        self.relay_push_endpoint(token, endpoint)
    }

    /// A push for the account `token` names: the account to check, if any.
    pub fn push_message(&self, token: &str, body: &[u8]) -> Result<Option<Account>> {
        if self.push_account(token).is_ok() {
            return self.jmap_push_message(token, body);
        }
        if self.dav_push_known(token) {
            return self.dav_push_message(token, body);
        }
        if self.is_proton_relay(token) {
            return self.proton_relay_message(body);
        }
        self.relay_push_message(token, body)
    }

    /// The distributor dropped the endpoint of the account `token` names.
    #[cfg_attr(
        not(any(target_os = "android", target_os = "linux", target_os = "freebsd")),
        allow(dead_code)
    )]
    pub fn push_unregistered(self: &Arc<Self>, token: &str) -> Result<()> {
        if self.push_account(token).is_ok() {
            return self.jmap_push_unregistered(token);
        }
        if self.dav_push_known(token) {
            return self.dav_push_unregistered(token);
        }
        if self.is_proton_relay(token) {
            self.proton_relay_lost();
            return Ok(());
        }
        let (_, kind) = self.relayed_account(token)?;
        forget(&self.store, ENDPOINTS, token);
        self.relayed_registration_failed(token, kind)
    }

    /// The distributor couldn't register the account `token` names.
    #[cfg_attr(
        not(any(target_os = "android", target_os = "linux", target_os = "freebsd")),
        allow(dead_code)
    )]
    pub fn push_registration_failed(self: &Arc<Self>, token: &str) -> Result<()> {
        if self.push_account(token).is_ok() {
            return self.jmap_push_registration_failed(token);
        }
        if self.dav_push_known(token) {
            return self.dav_push_registration_failed(token);
        }
        if self.is_proton_relay(token) {
            self.proton_relay_lost();
            return Ok(());
        }
        let (_, kind) = self.relayed_account(token)?;
        self.relayed_registration_failed(token, kind)
    }

    /// A push arrived for `account`: its subscription (or watch) is renewed
    /// if it expires soon.
    pub fn push_keep_alive(&self, account: &Account) {
        if account.provider == Provider::Jmap {
            self.jmap_push_keep_alive(account);
        } else if account.graph() {
            self.graph_push_keep_alive(account);
        } else if account.gmail_api() {
            self.gmail_push_keep_alive(account);
        }
    }

    /// Instant notifications were turned off: every subscription goes.
    #[cfg_attr(not(any(target_os = "linux", target_os = "freebsd")), allow(dead_code))]
    pub fn push_disable_all(&self) {
        self.jmap_push_disable_all();
        self.dav_push_disable_all();
        self.relay_push_disable_all();
    }
}

/// What the relay-push worker does.
#[cfg_attr(not(any(target_os = "windows", target_os = "macos")), allow(dead_code))]
enum Job {
    /// Everything registered again (or, turned off, removed).
    Reconcile,
    /// A JMAP account registered through the relay's FCM (Windows, macOS).
    Jmap {
        instance: String,
        vapid: Option<String>,
    },
}

#[cfg_attr(not(any(target_os = "windows", target_os = "macos")), allow(dead_code))]
struct Worker {
    backend: Weak<Backend>,
    jobs: mpsc::SyncSender<Job>,
}

#[cfg_attr(any(target_os = "ios", test), allow(dead_code))]
static WORKER: OnceLock<Worker> = OnceLock::new();

/// Starts the relay's pushes away from iOS, once per process (the window's
/// or the background one): everything is registered at once and every few
/// hours after (on Linux and the BSDs, `unified_push` does that once it
/// knows whether the desktop has a distributor). On Windows and macOS, the
/// relay's FCM becomes JMAP push's distributor.
#[cfg_attr(any(target_os = "ios", test), allow(dead_code))]
pub fn start(backend: &Arc<Backend>) {
    if cfg!(any(target_os = "ios", test)) {
        return;
    }
    let (jobs, receive) = mpsc::sync_channel::<Job>(64);
    let worker = Worker {
        backend: Arc::downgrade(backend),
        jobs: jobs.clone(),
    };
    if WORKER.set(worker).is_err() {
        return;
    }
    #[cfg(any(target_os = "windows", target_os = "macos"))]
    jmap_push::set_distributor(Box::new(FcmDistributor));
    // On Linux and the BSDs, the session bus's distributor decides the
    // route; `unified_push` registers once it knows (`push_register`).
    let periodic = !cfg!(any(target_os = "linux", target_os = "freebsd"));
    if periodic {
        let _ = jobs.try_send(Job::Reconcile);
    }
    let weak = Arc::downgrade(backend);
    let _ = crate::sys::thread::Builder::new()
        .name("relay-push".into())
        .spawn(move || {
            loop {
                let job = match receive.recv_timeout(AGAIN) {
                    Ok(job) => job,
                    Err(mpsc::RecvTimeoutError::Timeout) if periodic => Job::Reconcile,
                    Err(mpsc::RecvTimeoutError::Timeout) => continue,
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                };
                let Some(backend) = weak.upgrade() else { break };
                match job {
                    Job::Reconcile => reconcile(&backend),
                    Job::Jmap { instance, vapid } => {
                        register_jmap(&backend, &instance, vapid.as_deref())
                    }
                }
            }
        });
}

/// Turns instant notifications on or off (Settings → General, on Windows
/// and macOS): off, every subscription goes.
#[cfg_attr(not(any(target_os = "windows", target_os = "macos")), allow(dead_code))]
pub fn set_enabled(store: &crate::manage::store::Store, on: bool) {
    if let Err(e) = store.set_preference(PREFERENCE, if on { "true" } else { "false" }) {
        note(&format!("{e:#}"));
    }
    reconcile_soon();
}

/// Whether instant notifications can be had here through the relay: one is
/// set, and its Firebase project for Picacho's own FCM connection (where
/// the platform has no push service of its own).
#[cfg_attr(any(target_os = "ios", target_os = "android"), allow(dead_code))]
pub fn available_through_fcm() -> bool {
    #[cfg(not(target_os = "ios"))]
    return push_relay::configured().is_some() && crate::sync::relay_fcm::firebase().is_some();
    #[cfg(target_os = "ios")]
    false
}

/// Registers or removes everything again, soon (instant notifications or
/// the relay were changed, or FCM gave a new token).
pub fn reconcile_soon() {
    if let Some(w) = WORKER.get()
        && w.jobs.try_send(Job::Reconcile).is_err()
    {
        note("too much waiting");
    }
}

fn reconcile(backend: &Arc<Backend>) {
    let store = &backend.store;
    if enabled(store) && push_relay::configured().is_some() {
        backend.relay_push_register();
    } else if !enabled(store) {
        backend.relay_push_disable_all();
        if jmap_push::distributor().is_some_and(|d| !d.native()) {
            backend.jmap_push_disable_all();
            backend.dav_push_disable_all();
        }
    } else {
        // No relay: what the relay pushed for goes.
        backend.relay_push_disable_all();
    }
}

/// Starts the relay's FCM connection: a new token registers everything
/// again; what arrives has its account checked.
#[cfg(not(target_os = "ios"))]
fn start_fcm(backend: &Arc<Backend>, firebase: crate::sync::relay_fcm::Firebase) {
    let weak = Arc::downgrade(backend);
    let started = crate::sync::relay_fcm::start(
        firebase,
        Arc::new(|_token| reconcile_soon()),
        Arc::new(move |json| {
            let Some(backend) = weak.upgrade() else {
                return;
            };
            match backend.relay_fcm_message(&json) {
                Ok(Some(account)) => {
                    // Its watcher looks; one following the event source
                    // heard of it already.
                    if !jmap_push::ring(&account.id) {
                        pushed_away(&backend);
                    }
                    backend.push_keep_alive(&account);
                }
                Ok(None) => {}
                Err(e) => note(&format!("{e:#}")),
            }
        }),
    );
    if let Err(e) = started {
        note(&format!("{e:#}"));
    }
}

/// A push came with no watcher to hear it (Android's service without its
/// monitor): the accounts are checked, as the background monitor would.
#[cfg(not(target_os = "ios"))]
fn pushed_away(backend: &Arc<Backend>) {
    #[cfg(target_os = "android")]
    crate::android::check_after_push(backend.clone());
    #[cfg(not(target_os = "android"))]
    let _ = backend;
}

/// Registers the JMAP account `instance` names through the relay's FCM.
#[cfg_attr(any(target_os = "ios", test), allow(dead_code))]
fn register_jmap(backend: &Arc<Backend>, instance: &str, vapid: Option<&str>) {
    if !enabled(&backend.store) {
        return;
    }
    let Some(relay) = push_relay::configured() else {
        return;
    };
    let info = match relay_info(&relay) {
        Ok(info) => info,
        Err(e) => return note(&format!("{e:#}")),
    };
    let Route::Fcm(token) = backend.relay_route(&info) else {
        // Registered once the connection has its token.
        return;
    };
    let registered = register_with(
        backend,
        ENDPOINTS,
        &relay,
        &Transport::Fcm { token: &token },
        &digest(&format!("fcm:{token}")),
        instance,
        vapid,
        Kind::WebPush,
    );
    if let Err(e) = registered {
        note(&format!("couldn't register an account: {e:#}"));
        forget(&backend.store, ENDPOINTS, instance);
        let _ = backend.web_push_registration_failed(instance);
    }
}

/// The relay's FCM as JMAP push's distributor, where the platform has none
/// (Windows, macOS).
#[cfg_attr(not(any(target_os = "windows", target_os = "macos")), allow(dead_code))]
struct FcmDistributor;

impl Distributor for FcmDistributor {
    fn register(&self, instance: &str, vapid: Option<&str>) {
        if let Some(w) = WORKER.get()
            && w.jobs
                .try_send(Job::Jmap {
                    instance: instance.to_owned(),
                    vapid: vapid.map(str::to_owned),
                })
                .is_err()
        {
            note("too many registrations waiting");
        }
    }

    fn unregister(&self, instance: &str) {
        if let Some(backend) = WORKER.get().and_then(|w| w.backend.upgrade()) {
            forget(&backend.store, ENDPOINTS, instance);
        }
    }

    fn replaces_watch(&self) -> bool {
        #[cfg(not(target_os = "ios"))]
        return crate::sync::relay_fcm::connected();
        #[cfg(target_os = "ios")]
        false
    }

    fn native(&self) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn endpoints_are_kept_bounded() {
        let dir = crate::sys::temp_dir().join(format!("picacho-relay-{}", uuid::Uuid::new_v4()));
        let store = crate::manage::store::Store::open(&dir).unwrap();
        let mut kept = BTreeMap::new();
        for i in 0..(MOST_ENDPOINTS + 5) {
            kept.insert(
                format!("i{i}"),
                Cached {
                    relay: "https://push.example".into(),
                    device: "d".into(),
                    vapid: String::new(),
                    endpoint: format!("https://push.example/v1/push/{i}"),
                    topic: String::new(),
                    made: i as i64,
                },
            );
        }
        keep_endpoints(&store, ENDPOINTS, kept);
        let back = endpoints(&store, ENDPOINTS);
        assert_eq!(back.len(), MOST_ENDPOINTS);
        assert!(!back.contains_key("i0") && back.contains_key(&format!("i{}", MOST_ENDPOINTS + 4)));
        forget(&store, ENDPOINTS, &format!("i{}", MOST_ENDPOINTS + 4));
        assert_eq!(endpoints(&store, ENDPOINTS).len(), MOST_ENDPOINTS - 1);
        assert!(!digest("fcm:token").contains("token"));
        assert!(enabled(&store));
        store.set_preference(PREFERENCE, "false").unwrap();
        assert!(!enabled(&store));
        drop(store);
        let _ = crate::sys::fs::remove_dir_all(dir);
    }
}
