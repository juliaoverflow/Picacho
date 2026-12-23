//! Picacho's own Firebase Cloud Messaging connection to a self-hosted push
//! relay's Firebase project: how the relay reaches a device that has no
//! other push service (Windows, macOS, a Linux desktop without a
//! UnifiedPush distributor, an Android phone without one). One connection
//! serves every account the relay pushes for, in place of a connection (or
//! a question every half minute) for each.
//!
//! The connection registers this installation with the project once (its
//! FCM token, Android ID and keys are kept in the keychain, so later runs
//! reuse them), hands the token to `on_token`, and then waits for the
//! relay's data messages: their `picacho` field (`push_relay::read_delivery`'s
//! JSON) goes to `on_push`. It reconnects, waiting longer each time, until
//! `stop`.
//!
//! The project comes from Settings → Developer → Config or the build
//! (`PICACHO_RELAY_FCM_*`, see `firebase`); without its API key, app id and
//! project id, there's no connection.
use anyhow::{Context, Result};
use fcm_receiver_rs::client::{AndroidApp, FcmClient};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use zeroize::Zeroizing;

/// The keychain entry holding the connection's credentials.
const CREDENTIALS: &str = "relay-fcm-credentials";
/// How long to wait before connecting again, at first and at most.
const FIRST_RETRY: Duration = Duration::from_secs(5);
const LONGEST_RETRY: Duration = Duration::from_secs(15 * 60);

/// The relay's Firebase project.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Firebase {
    pub api_key: String,
    pub app_id: String,
    pub project_id: String,
    /// The Android package and its signing certificate, for projects whose
    /// key is restricted to an Android app.
    pub android: Option<(String, String, String)>,
}

macro_rules! setting {
    ($name:literal) => {
        crate::sync::app_config::get($name)
    };
}

/// The relay's Firebase project, from Settings → Developer → Config or the
/// build: `PICACHO_RELAY_FCM_API_KEY`, `_APP_ID` and `_PROJECT_ID` (all
/// three needed), and for a key restricted to an Android app `_PACKAGE`
/// and `_CERT_SHA1` (`_SENDER_ID` defaults to the project number in the
/// app id).
pub fn firebase() -> Option<Firebase> {
    let api_key = setting!("PICACHO_RELAY_FCM_API_KEY")?;
    let app_id = setting!("PICACHO_RELAY_FCM_APP_ID")?;
    let project_id = setting!("PICACHO_RELAY_FCM_PROJECT_ID")?;
    let sender = setting!("PICACHO_RELAY_FCM_SENDER_ID").or_else(|| {
        let number = app_id.split(':').nth(1)?;
        (!number.is_empty() && number.bytes().all(|b| b.is_ascii_digit()))
            .then(|| number.to_owned())
    });
    let package = setting!("PICACHO_RELAY_FCM_PACKAGE");
    let cert = setting!("PICACHO_RELAY_FCM_CERT_SHA1").map(|c| {
        c.chars()
            .filter(char::is_ascii_hexdigit)
            .collect::<String>()
            .to_ascii_uppercase()
    });
    let android = match (sender, package, cert) {
        (Some(s), Some(p), Some(c)) => Some((s, p, c)),
        _ => None,
    };
    Some(Firebase {
        api_key,
        app_id,
        project_id,
        android,
    })
}

/// What's kept of the registration, in the keychain.
#[derive(serde::Serialize, serde::Deserialize)]
struct Credentials {
    /// The project registered with (registered again for another).
    project: String,
    android_id: u64,
    security_token: u64,
    fcm_token: String,
    gcm_token: String,
    private_key: String,
    auth_secret: String,
}

impl Drop for Credentials {
    fn drop(&mut self) {
        use zeroize::Zeroize;
        self.private_key.zeroize();
        self.auth_secret.zeroize();
        self.security_token.zeroize();
    }
}

/// Who hears the token, and the relay's pushes (their `picacho` JSON).
pub type OnToken = Arc<dyn Fn(String) + Send + Sync>;
pub type OnPush = Arc<dyn Fn(Vec<u8>) + Send + Sync>;

struct Running {
    stop: Arc<AtomicBool>,
    project: String,
}

static RUNNING: Mutex<Option<Running>> = Mutex::new(None);
static TOKEN: Mutex<Option<String>> = Mutex::new(None);
static CONNECTED: AtomicBool = AtomicBool::new(false);

/// The FCM token, once registered.
pub fn token() -> Option<String> {
    TOKEN.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// Whether the connection is up (the relay's pushes reach this process).
pub fn connected() -> bool {
    CONNECTED.load(Ordering::Acquire)
}

/// Starts the connection for `firebase`, if it isn't running for it
/// already (one for another project stops first).
pub fn start(firebase: Firebase, on_token: OnToken, on_push: OnPush) -> Result<()> {
    let mut running = RUNNING.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(r) = running.as_ref() {
        if r.project == firebase.project_id {
            return Ok(());
        }
        r.stop.store(true, Ordering::SeqCst);
    }
    let stop = Arc::new(AtomicBool::new(false));
    let flag = stop.clone();
    let project = firebase.project_id.clone();
    crate::sys::thread::Builder::new()
        .name("relay-fcm".into())
        .spawn(move || run(firebase, on_token, on_push, flag))
        .context("couldn't start the FCM connection")?;
    *running = Some(Running { stop, project });
    Ok(())
}

/// Stops the connection (once its current read ends: the socket's read
/// can't be interrupted; nothing is handed on after this).
pub fn stop() {
    if let Some(r) = RUNNING.lock().unwrap_or_else(|e| e.into_inner()).take() {
        r.stop.store(true, Ordering::SeqCst);
    }
    CONNECTED.store(false, Ordering::Release);
}

fn note(message: &str) {
    #[cfg(any(target_os = "android", target_os = "ios"))]
    log::warn!("push relay FCM: {message}");
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    eprintln!("Picacho: push relay FCM: {message}");
}

fn run(firebase: Firebase, on_token: OnToken, on_push: OnPush, stop: Arc<AtomicBool>) {
    let mut wait = FIRST_RETRY;
    while !stop.load(Ordering::SeqCst) {
        let started = web_time::Instant::now();
        if let Err(e) = connect(&firebase, &on_token, &on_push, &stop) {
            note(&format!("{e:#}"));
        }
        CONNECTED.store(false, Ordering::Release);
        // A connection that lasted a while starts over with a short wait.
        if started.elapsed() > Duration::from_secs(10 * 60) {
            wait = FIRST_RETRY;
        }
        let until = web_time::Instant::now() + wait;
        while web_time::Instant::now() < until {
            if stop.load(Ordering::SeqCst) {
                return;
            }
            crate::sys::thread::sleep(Duration::from_millis(500));
        }
        wait = (wait * 2).min(LONGEST_RETRY);
    }
}

/// The `picacho` field of a data message, as its fields carry it.
fn field<'a>(fields: impl Iterator<Item = (&'a str, &'a str)>) -> Option<Vec<u8>> {
    fields
        .into_iter()
        .find(|(k, _)| *k == "picacho")
        .map(|(_, v)| v.as_bytes().to_vec())
}

/// The `picacho` field of a message decrypted from a web registration's
/// push (`{"data": {"picacho": …}, …}`).
fn field_of_json(json: &[u8]) -> Option<Vec<u8>> {
    let v: serde_json::Value = serde_json::from_slice(json).ok()?;
    v["data"]["picacho"]
        .as_str()
        .or_else(|| v["picacho"].as_str())
        .map(|s| s.as_bytes().to_vec())
}

fn connect(
    firebase: &Firebase,
    on_token: &OnToken,
    on_push: &OnPush,
    stop: &Arc<AtomicBool>,
) -> Result<()> {
    let fcm = |e: fcm_receiver_rs::Error| anyhow::anyhow!("{e}");
    let mut client = FcmClient::new(
        firebase.api_key.clone(),
        firebase.app_id.clone(),
        firebase.project_id.clone(),
    )
    .map_err(fcm)?;
    client.android_app = firebase
        .android
        .as_ref()
        .map(|(sender, package, cert)| AndroidApp {
            gcm_sender_id: sender.clone(),
            android_package: package.clone(),
            android_package_cert: cert.clone(),
        });
    let (raw, stopped) = (on_push.clone(), stop.clone());
    client.on_raw_message = Some(Arc::new(move |message| {
        if stopped.load(Ordering::SeqCst) {
            return;
        }
        let fields = message
            .app_data
            .iter()
            .map(|d| (d.key.as_str(), d.value.as_str()));
        if let Some(json) = field(fields) {
            raw(json);
        }
    }));
    let (decrypted, stopped) = (on_push.clone(), stop.clone());
    client.on_data_message = Some(Arc::new(move |payload| {
        let payload = Zeroizing::new(payload);
        if !stopped.load(Ordering::SeqCst)
            && let Some(json) = field_of_json(&payload)
        {
            decrypted(json);
        }
    }));
    let kept: Option<Credentials> = crate::manage::store::read_secret_text(CREDENTIALS)?
        .and_then(|text| serde_json::from_str(&text).ok())
        .filter(|c: &Credentials| c.project == firebase.project_id);
    let token = match kept {
        Some(c) => {
            client.android_id = c.android_id;
            client.security_token = c.security_token;
            client.gcm_token = (!c.gcm_token.is_empty()).then(|| c.gcm_token.clone());
            client.fcm_token = Some(c.fcm_token.clone());
            client
                .load_keys(&c.private_key, &c.auth_secret)
                .map_err(fcm)?;
            c.fcm_token.clone()
        }
        None => {
            let (private_key, auth_secret) = client.create_new_keys().map_err(fcm)?;
            let (fcm_token, gcm_token, android_id, security_token) =
                client.register().map_err(fcm)?;
            let made = Credentials {
                project: firebase.project_id.clone(),
                android_id,
                security_token,
                fcm_token: fcm_token.clone(),
                gcm_token,
                private_key,
                auth_secret,
            };
            let json = Zeroizing::new(serde_json::to_string(&made)?);
            crate::manage::store::write_secret_text(CREDENTIALS, &json)?;
            fcm_token
        }
    };
    let changed = {
        let mut kept = TOKEN.lock().unwrap_or_else(|e| e.into_inner());
        let changed = kept.as_deref() != Some(token.as_str());
        *kept = Some(token.clone());
        changed
    };
    CONNECTED.store(true, Ordering::Release);
    if changed {
        on_token(token);
    }
    // Blocks until the connection ends.
    let listened = client.start_listening().map_err(fcm);
    client.close();
    listened
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_relays_field_is_found() {
        assert_eq!(
            field([("from", "x"), ("picacho", r#"{"i":"a"}"#)].into_iter()),
            Some(br#"{"i":"a"}"#.to_vec())
        );
        assert_eq!(field([("other", "x")].into_iter()), None);
        assert_eq!(
            field_of_json(br#"{"data":{"picacho":"{\"i\":\"a\"}"},"from":"1"}"#),
            Some(br#"{"i":"a"}"#.to_vec())
        );
        assert_eq!(field_of_json(b"{}"), None);
    }
}
