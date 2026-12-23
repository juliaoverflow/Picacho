//! Proton's pushes through a self-hosted push relay that takes them
//! (`sync::proton_push::start_relayed`): the relay holds the FCM connection
//! Proton pushes to, and passes each push on, still encrypted to this
//! installation's device key, the way the device registered:
//!
//! - **iPhone and iPad**: through APNs. iOS doesn't let Picacho keep the
//!   connection itself; the push wakes the Notification Service Extension,
//!   which checks the account it's for (`relayed_account`), as for any other
//!   pushed account.
//! - **Android and Linux with a UnifiedPush distributor**: through the
//!   distributor (the relay's message encrypted to this installation's Web
//!   Push keys), so Picacho keeps no connection of its own. The push is
//!   opened and shown as one from Picacho's own connection would be
//!   (`relay_message`).
//! - Elsewhere (Windows, macOS, and without a distributor), Picacho keeps
//!   its own connection to Proton's project, as without a relay.
//!
//! The registration the relay logs in with is this installation's own
//! (`proton_push::relay_credentials`), apart from the one its own
//! connection uses. One per installation serves every Proton account: the
//! push names the session it's for.
use super::Backend;
use super::jmap_push;
use super::relay_push::{self, digest};
use crate::manage::model::{Account, Provider};
use crate::sync::proton_push;
use crate::sync::push_relay::{self, Kind, Transport};
use anyhow::{Context, Result};
use std::collections::BTreeMap;
use std::sync::Arc;

/// What's kept of the relay's registration (`State`'s JSON).
const STATE: &str = "proton_relay";
/// Each Proton session's account, by the session's id (`UID`), for pushes
/// handled where the sessions aren't open (iOS's extension).
const SESSIONS: &str = "proton_push_sessions";

/// The relay's registration.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct State {
    /// The registration's name with the relay and the distributor.
    instance: String,
    /// The relay it's registered with, and a digest of how the device is
    /// reached there (empty: not registered).
    #[serde(default)]
    relay: String,
    #[serde(default)]
    device: String,
    /// The distributor's endpoint, where it goes through one.
    #[serde(default)]
    endpoint: String,
    /// When it was registered (Unix seconds): made again every few hours,
    /// as the relay keeps it 30 days after the last.
    #[serde(default)]
    made: i64,
}

/// How often the registration is made again.
const AGAIN: i64 = 6 * 3600;

/// How the relay reaches this device with Proton's pushes.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Route {
    /// Through APNs (iOS): the device token, sandbox, bundle ID.
    #[cfg_attr(not(target_os = "ios"), allow(dead_code))]
    Apns(String, bool, String),
    /// Through the platform's UnifiedPush distributor, with the relay's
    /// VAPID key.
    Distributor(Option<String>),
}

impl Backend {
    fn proton_relay_state(&self) -> State {
        self.store
            .preference(STATE)
            .and_then(|v| serde_json::from_str(&v).ok())
            .unwrap_or_default()
    }

    fn keep_proton_relay_state(&self, state: &State) {
        match serde_json::to_string(state) {
            Ok(json) => {
                if let Err(e) = self.store.set_preference(STATE, &json) {
                    relay_push::note(&format!("{e:#}"));
                }
            }
            Err(e) => relay_push::note(&e.to_string()),
        }
    }

    /// The registration's name, made the first time.
    fn proton_relay_instance(&self) -> String {
        let mut state = self.proton_relay_state();
        if state.instance.is_empty() {
            state.instance = uuid::Uuid::new_v4().to_string();
            self.keep_proton_relay_state(&state);
        }
        state.instance
    }

    /// The registration's name, where it's registered with the distributor.
    pub(crate) fn proton_relay_instance_if_any(&self) -> Option<String> {
        let state = self.proton_relay_state();
        (!state.instance.is_empty() && !state.endpoint.is_empty()).then_some(state.instance)
    }

    /// Whether `token` names the relay's Proton registration.
    pub(crate) fn is_proton_relay(&self, token: &str) -> bool {
        !token.is_empty() && self.proton_relay_state().instance == token
    }

    /// How the relay would reach this device with Proton's pushes, if it
    /// takes them and can: instant notifications on, a relay set that takes
    /// Proton's pushes and delivers the way this platform is reached.
    pub(crate) fn proton_relay_route(&self) -> Option<Route> {
        if !relay_push::enabled(&self.store) || !proton_push::available() {
            return None;
        }
        let relay = push_relay::configured()?;
        let info = relay_push::relay_info(&relay).ok()?;
        if !info.takes(Kind::Proton) {
            return None;
        }
        #[cfg(target_os = "ios")]
        {
            if !info.delivers("apns") || !crate::manage::apns_push::available(&self.store) {
                return None;
            }
            let (token, sandbox, topic) = crate::manage::apns_push::apns_target(&self.store)?;
            Some(Route::Apns(token, sandbox, topic))
        }
        #[cfg(not(target_os = "ios"))]
        {
            let d = jmap_push::distributor()?;
            (d.native() && d.available() && info.delivers("webpush"))
                .then(|| Route::Distributor(info.vapid.clone()))
        }
    }

    /// Registers this installation's Proton registration with the relay for
    /// `route`. `Ok(Some(token))`, the FCM token the relay receives for, once
    /// it's registered; `Ok(None)` while the distributor's endpoint is awaited
    /// (it comes to `proton_relay_endpoint`). Blocks on the network.
    pub(crate) fn proton_relay_register(&self, route: &Route) -> Result<Option<String>> {
        let relay = push_relay::configured().context("no push relay is set")?;
        let credentials = proton_push::relay_credentials()?;
        let instance = self.proton_relay_instance();
        let state = self.proton_relay_state();
        let fresh = |device: &str| {
            state.relay == relay
                && state.device == device
                && chrono::Utc::now().timestamp() - state.made < AGAIN
        };
        match route {
            Route::Apns(token, sandbox, topic) => {
                let device = digest(&format!("apns:{token}:{sandbox}"));
                if !fresh(&device) {
                    let transport = Transport::Apns {
                        device_token: token,
                        topic,
                        sandbox: *sandbox,
                    };
                    self.proton_relay_send(&relay, &transport, &instance, &credentials, &device)?;
                }
                Ok(Some(credentials.token))
            }
            Route::Distributor(vapid) => {
                // Registered with the distributor every time: it says the
                // endpoint again (UnifiedPush asks apps to).
                if let Some(d) = jmap_push::distributor() {
                    d.register(&instance, vapid.as_deref());
                }
                if state.endpoint.is_empty() {
                    return Ok(None);
                }
                let device = digest(&format!("webpush:{}", state.endpoint));
                if !fresh(&device) {
                    self.proton_relay_webpush(&relay, &state.endpoint, &instance, &credentials)?;
                }
                Ok(Some(credentials.token))
            }
        }
    }

    fn proton_relay_webpush(
        &self,
        relay: &str,
        endpoint: &str,
        instance: &str,
        credentials: &proton_push::RelayCredentials,
    ) -> Result<()> {
        let keys = self.push_keys()?;
        let (p256dh, auth) = (keys.p256dh()?, keys.auth());
        let transport = Transport::WebPush {
            endpoint,
            p256dh: &p256dh,
            auth: &auth,
        };
        let device = digest(&format!("webpush:{endpoint}"));
        self.proton_relay_send(relay, &transport, instance, credentials, &device)
    }

    fn proton_relay_send(
        &self,
        relay: &str,
        transport: &Transport<'_>,
        instance: &str,
        credentials: &proton_push::RelayCredentials,
        device: &str,
    ) -> Result<()> {
        push_relay::register(
            relay,
            &push_relay::Registration {
                transport: transport.clone(),
                instance,
                vapid: None,
                kind: Kind::Proton,
                account: None,
                credentials: Some((credentials.android_id, credentials.security_token)),
                tuta: None,
            },
        )?;
        let mut state = self.proton_relay_state();
        state.relay = relay.to_owned();
        state.device = device.to_owned();
        state.made = chrono::Utc::now().timestamp();
        self.keep_proton_relay_state(&state);
        Ok(())
    }

    /// The distributor gave the relay's Proton registration an endpoint: it
    /// goes to the relay, and Proton's pushes start coming that way.
    pub(crate) fn proton_relay_endpoint(self: &Arc<Self>, endpoint: &str) -> Result<()> {
        let mut state = self.proton_relay_state();
        if state.endpoint != endpoint {
            state.endpoint = endpoint.to_owned();
            state.made = 0;
            self.keep_proton_relay_state(&state);
        }
        self.reconcile_proton_push();
        Ok(())
    }

    /// The distributor dropped the relay's Proton registration (or
    /// couldn't make it): Picacho's own connection, until it gives another.
    pub(crate) fn proton_relay_lost(self: &Arc<Self>) {
        let mut state = self.proton_relay_state();
        state.endpoint.clear();
        state.made = 0;
        self.keep_proton_relay_state(&state);
        self.reconcile_proton_push();
    }

    /// What the relay passed on through the distributor (encrypted to this
    /// installation's Web Push keys): handed to the running client, which
    /// shows it (`Ok(None)`); where none runs (a push that started the
    /// app), the account it's for, to check.
    pub(crate) fn proton_relay_message(&self, body: &[u8]) -> Result<Option<Account>> {
        anyhow::ensure!(
            body.len() <= jmap_push::MOST_PUSH,
            t!("sync-webpush-the-push-message-is-malformed")
        );
        let plain = self.push_keys()?.decrypt(body)?;
        let (instance, message) = push_relay::read_delivery(&plain)?;
        anyhow::ensure!(
            self.is_proton_relay(&instance),
            "the push names another registration"
        );
        if let Some(message) = &message
            && proton_push::relayed(message)?
        {
            return Ok(None);
        }
        self.proton_relayed_account(message.as_deref()).map(Some)
    }

    /// The Proton account a relayed push is for (its session's), where the
    /// push can't be opened here: iOS's extension, which checks it. Without
    /// one (a push too large to carry, a session not seen yet), the first
    /// account that wants pushes.
    pub(crate) fn proton_relayed_account(&self, message: Option<&[u8]>) -> Result<Account> {
        let sessions: BTreeMap<String, String> = self
            .store
            .preference(SESSIONS)
            .and_then(|v| serde_json::from_str(&v).ok())
            .unwrap_or_default();
        let wanted: Vec<Account> = self
            .store
            .accounts()?
            .into_iter()
            .filter(|a| a.provider == Provider::Proton && a.sync.proton_push)
            .collect();
        let named = message
            .and_then(proton_push::relayed_session)
            .and_then(|uid| sessions.get(&uid).cloned());
        named
            .and_then(|id| wanted.iter().find(|a| a.id == id).cloned())
            .or_else(|| wanted.into_iter().next())
            .with_context(|| t!("manage-jmap-push-no-such-account"))
    }

    /// Keeps which account each Proton session is (`SESSIONS`).
    pub(crate) fn keep_proton_sessions(&self, sessions: &[(String, String)]) {
        let map: BTreeMap<&str, &str> = sessions
            .iter()
            .map(|(uid, account)| (uid.as_str(), account.as_str()))
            .collect();
        if let Ok(json) = serde_json::to_string(&map)
            && self.store.preference(SESSIONS).as_deref() != Some(json.as_str())
        {
            self.store.set_preference_soon(SESSIONS, &json);
        }
    }

    /// The relay's Proton registration goes (from the relay, the
    /// distributor and here), where there was one.
    pub(crate) fn proton_relay_stop(&self) {
        let state = self.proton_relay_state();
        if state.relay.is_empty() && state.endpoint.is_empty() {
            return;
        }
        if !state.relay.is_empty()
            && let Ok(c) = proton_push::relay_credentials()
            && let Err(e) =
                push_relay::unregister_proton(&state.relay, c.android_id, c.security_token)
        {
            relay_push::note(&format!("{e:#}"));
        }
        if !state.endpoint.is_empty()
            && let Some(d) = jmap_push::distributor()
        {
            d.unregister(&state.instance);
        }
        self.keep_proton_relay_state(&State {
            instance: state.instance,
            ..State::default()
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_registration_has_a_name_of_its_own() {
        let dir =
            crate::sys::temp_dir().join(format!("picacho-proton-relay-{}", uuid::Uuid::new_v4()));
        let b = Backend::new(Arc::new(crate::manage::store::Store::open(&dir).unwrap()));
        let name = b.proton_relay_instance();
        assert_eq!(b.proton_relay_instance(), name);
        assert!(b.is_proton_relay(&name));
        assert!(!b.is_proton_relay(""));
        assert!(!b.is_proton_relay("other"));
        // No relay set: no route.
        assert_eq!(b.proton_relay_route(), None);
        // Sessions are kept by id; an unknown one (or none) falls to no
        // account here, as there are none.
        b.keep_proton_sessions(&[("uid-1".into(), "acct-1".into())]);
        assert!(
            b.proton_relayed_account(Some(br#"{"UID":"uid-1","encryptedMessage":"x"}"#))
                .is_err()
        );
        drop(b);
        let _ = crate::sys::fs::remove_dir_all(dir);
    }

    /// Through the distributor: what the relay passes on (Proton's fields,
    /// encrypted to this installation's Web Push keys) names the account by
    /// its session, which is checked where no client runs to show it; the
    /// distributor's callbacks tell the registration from the accounts'.
    #[test]
    fn relayed_proton_pushes_name_their_account() {
        use base64::Engine as _;
        let dir =
            crate::sys::temp_dir().join(format!("picacho-proton-relay-{}", uuid::Uuid::new_v4()));
        let b = Backend::new(Arc::new(crate::manage::store::Store::open(&dir).unwrap()));
        let mut first = crate::manage::model::Service::Proton
            .account("first@proton.me")
            .unwrap();
        first.sync.proton_push = true;
        let mut second = crate::manage::model::Service::Proton
            .account("second@proton.me")
            .unwrap();
        second.sync.proton_push = true;
        b.store.save_account(&first).unwrap();
        b.store.save_account(&second).unwrap();
        b.keep_proton_sessions(&[
            ("uid-1".into(), first.id.clone()),
            ("uid-2".into(), second.id.clone()),
        ]);
        b.store.flush();
        let instance = b.proton_relay_instance();
        assert!(b.push_known(&instance));
        let keys = b.push_keys().unwrap();
        let deliver = |instance: &str, uid: &str| {
            let message =
                format!(r#"{{"UID":"{uid}","encryptedMessage":"-----BEGIN PGP MESSAGE-----"}}"#);
            let b64 = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(message);
            crate::sync::webpush::encrypt_for_test(
                &keys.p256dh().unwrap(),
                &keys.auth(),
                format!(r#"{{"v":1,"i":"{instance}","b":"{b64}"}}"#).as_bytes(),
            )
            .unwrap()
        };
        let named = |body: &[u8]| b.push_message(&instance, body).unwrap().map(|a| a.id);
        assert_eq!(named(&deliver(&instance, "uid-2")), Some(second.id.clone()));
        assert_eq!(named(&deliver(&instance, "uid-1")), Some(first.id.clone()));
        // A session not seen yet: the first account that wants pushes.
        assert!(named(&deliver(&instance, "uid-unknown")).is_some());
        // For another registration: refused.
        assert!(
            b.push_message(&instance, &deliver("someone-else", "uid-1"))
                .is_err()
        );
        // As APNs carries it (the extension): the same account.
        let message = br#"{"UID":"uid-2","encryptedMessage":"x"}"#;
        assert_eq!(
            b.proton_relayed_account(Some(message)).unwrap().id,
            second.id
        );
        drop(b);
        let _ = crate::sys::fs::remove_dir_all(dir);
    }
}
