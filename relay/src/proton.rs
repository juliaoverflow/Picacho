//! Proton's pushes, for devices that can't keep an FCM connection of their
//! own (iPhones and iPads above all; Android and Linux devices that would
//! rather use their UnifiedPush distributor).
//!
//! Proton sends each push to an FCM token of its Firebase project,
//! encrypted (OpenPGP) to a key the device registered with it. The device
//! makes the FCM registration itself (its check-in gives an Android ID and
//! a security token, its registration the token) and registers its own
//! sessions with Proton, with that token and its own key: the relay never
//! talks to Proton, and can't read what Proton sends. The device gives the
//! relay the Android ID and security token, and how it's reached; the relay
//! logs in to FCM as that device (`mcs`), and passes each push on as it
//! came: its `UID` (the Proton session it's for) and `encryptedMessage`.
//!
//! The relay has to keep these connections open, and open them again
//! after a restart, so it keeps the registrations: in `proton.json` in
//! `RELAY_STATE_DIR`, each encrypted under a key derived from the seal key.
//! A registration lasts `LIFETIME` after the device last made it (the app
//! makes it again every few hours), and goes once FCM refuses its login or
//! the device's push service says it's gone.
use crate::deliver::{Deliver, Delivery, Outcome};
use crate::mcs::{self, Connection, Credentials};
use crate::seal::{Registration, Sealer, derive};
use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as B64;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// How long a registration is kept after the device last made it.
pub const LIFETIME: u64 = 30 * 24 * 3600;
/// How long a connection waits in silence before pinging, and then for an
/// answer.
const HEARTBEAT: Duration = Duration::from_secs(10 * 60);
const PING_WAIT: Duration = Duration::from_secs(60);
/// How long connecting may take.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(15);
/// Waits between attempts to connect, at first and at most.
const FIRST_RETRY: Duration = Duration::from_secs(5);
const LONGEST_RETRY: Duration = Duration::from_secs(15 * 60);
/// Logins FCM refuses in a row before the registration goes.
const MOST_REFUSALS: u32 = 3;
/// Messages kept to acknowledge at the next login, and handled ones
/// remembered to drop redeliveries.
const MOST_PENDING: usize = 200;
const MOST_RECENT: usize = 500;
/// The fields of Proton's pushes passed on (the rest are FCM's own).
const FIELDS: [&str; 3] = ["UID", "uid", "encryptedMessage"];

type Id = [u8; 16];

/// One device's registration.
struct Entry {
    credentials: Credentials,
    /// Its sealed endpoint token (how it's reached, as `seal` keeps it).
    token: String,
    expires: u64,
    stop: Arc<AtomicBool>,
    /// Its connection's task, ended at once by `halt` (not left waiting up
    /// to a heartbeat, `HEARTBEAT`, with its socket open, to see `stop`).
    task: Option<tokio::task::AbortHandle>,
}
impl Entry {
    /// Stops its connection now.
    fn halt(&self) {
        self.stop.store(true, Ordering::Release);
        if let Some(task) = &self.task {
            task.abort();
        }
    }
}

/// What's written of an entry (encrypted).
#[derive(serde::Serialize, serde::Deserialize)]
struct Kept {
    android_id: u64,
    security_token: u64,
    token: String,
    expires: u64,
}

/// What came of a registration (`Proton::add`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Added {
    /// Kept (or renewed).
    Kept,
    /// No room for another device.
    Full,
    /// The device is registered with other credentials, which these don't
    /// replace.
    Taken,
}

/// The relay's Proton connections.
pub struct Proton<D> {
    deliver: Arc<D>,
    tls: tokio_rustls::TlsConnector,
    /// Where FCM is reached (replaceable for tests).
    address: (String, u16),
    /// The keys entries are written under: the current seal key's first.
    keys: Vec<[u8; 32]>,
    entries: Mutex<HashMap<Id, Entry>>,
    path: PathBuf,
    most: usize,
    dirty: AtomicBool,
}

fn id_of(android_id: u64) -> Id {
    use sha2::Digest as _;
    let digest = sha2::Sha256::digest(format!("proton:{android_id}").as_bytes());
    let mut out = [0u8; 16];
    out.copy_from_slice(&digest[..16]);
    out
}

fn note(id: &Id, what: &str) {
    let name: String = id[..6].iter().map(|b| format!("{b:02x}")).collect();
    eprintln!("relay: Proton {name}: {what}");
}

/// The JSON a Proton push is passed on as: its session and its encrypted
/// message, nothing of FCM's; `None` without them.
pub fn passed_on(data: &[(String, String)]) -> Option<Vec<u8>> {
    let mut out = serde_json::Map::new();
    for (k, v) in data {
        if FIELDS.contains(&k.as_str()) {
            out.insert(k.clone(), v.clone().into());
        }
    }
    let has_uid = out.contains_key("UID") || out.contains_key("uid");
    (has_uid && out.contains_key("encryptedMessage"))
        .then(|| serde_json::to_vec(&out).expect("JSON of strings"))
}

/// What a connection ended with.
enum Ended {
    /// FCM refused the login: the credentials may be no good.
    Refused(String),
    /// The device can't be reached any more.
    Gone,
    /// Anything else: connected again later.
    Broken(String),
}

impl<D: Deliver> Proton<D> {
    /// A TLS connector for FCM trusting `roots`.
    pub fn connector(roots: rustls::RootCertStore) -> Result<tokio_rustls::TlsConnector, String> {
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let config = rustls::ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .map_err(|e| e.to_string())?
            .with_root_certificates(roots)
            .with_no_client_auth();
        Ok(tokio_rustls::TlsConnector::from(Arc::new(config)))
    }

    /// The connections kept in `state_dir`, opened again; at most `most`.
    /// FCM is reached at `address` (`mcs::HOST`, `mcs::PORT`) through `tls`.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        deliver: Arc<D>,
        sealer: &Sealer,
        seal_key: &[u8; 32],
        old_seal_keys: &[[u8; 32]],
        state_dir: PathBuf,
        most: usize,
        tls: tokio_rustls::TlsConnector,
        address: (String, u16),
        resolve: impl Fn(&Registration) -> Result<Option<String>, &'static str>,
    ) -> Result<Arc<Self>, String> {
        let keys = std::iter::once(seal_key)
            .chain(old_seal_keys)
            .map(|k| derive(k, b"picacho-push-relay proton state key"))
            .collect::<Vec<_>>();
        let proton = Arc::new(Self {
            deliver,
            tls,
            address,
            keys,
            entries: Mutex::new(HashMap::new()),
            path: state_dir.join("proton.json"),
            most,
            dirty: AtomicBool::new(false),
        });
        let kept = match std::fs::read(&proton.path) {
            Ok(bytes) => serde_json::from_slice::<Vec<String>>(&bytes)
                .map_err(|_| format!("{}: not the relay's Proton state", proton.path.display()))?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
            Err(e) => return Err(format!("{}: {e}", proton.path.display())),
        };
        let now = now_unix();
        for blob in kept {
            let Some(k) = proton.open(&blob) else {
                continue;
            };
            let Some(registration) = sealer.open(&k.token) else {
                continue;
            };
            let Ok(topic) = resolve(&registration) else {
                continue;
            };
            if k.expires > now {
                let credentials = Credentials {
                    android_id: k.android_id,
                    security_token: k.security_token,
                };
                let mut entries = proton.entries.lock().unwrap_or_else(|e| e.into_inner());
                proton.start(
                    &mut entries,
                    credentials,
                    k.token,
                    registration,
                    topic,
                    k.expires,
                );
            }
        }
        Ok(proton)
    }

    fn open(&self, blob: &str) -> Option<Kept> {
        let bytes = B64.decode(blob).ok()?;
        if bytes.len() < 12 + 16 {
            return None;
        }
        let nonce = Nonce::from(<[u8; 12]>::try_from(&bytes[..12]).ok()?);
        self.keys.iter().find_map(|key| {
            let plain = Aes256Gcm::new_from_slice(key)
                .ok()?
                .decrypt(&nonce, &bytes[12..])
                .ok()?;
            serde_json::from_slice(&plain).ok()
        })
    }

    fn seal(&self, kept: &Kept) -> Option<String> {
        let mut nonce = [0u8; 12];
        ring::rand::SecureRandom::fill(&ring::rand::SystemRandom::new(), &mut nonce).ok()?;
        let plain = serde_json::to_vec(kept).ok()?;
        let sealed = Aes256Gcm::new_from_slice(&self.keys[0])
            .ok()?
            .encrypt(&Nonce::from(nonce), plain.as_slice())
            .ok()?;
        let mut out = nonce.to_vec();
        out.extend_from_slice(&sealed);
        Some(B64.encode(out))
    }

    /// Keeps (or renews) a device's registration until `LIFETIME` from now,
    /// and connects for it. Only with the device's own credentials: another
    /// security token for its Android ID is refused, never let replace it.
    /// Checked and kept under one lock, so registrations at once can't pass
    /// the limit or leave a connection no entry stops.
    pub fn add(
        self: &Arc<Self>,
        credentials: Credentials,
        token: String,
        registration: Registration,
        topic: Option<String>,
    ) -> Added {
        let id = id_of(credentials.android_id);
        let expires = now_unix() + LIFETIME;
        let mut entries = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        let full = entries.len() >= self.most;
        match entries.get_mut(&id) {
            Some(e) if e.credentials != credentials => return Added::Taken,
            Some(e) if e.token == token => {
                e.expires = expires;
                self.dirty.store(true, Ordering::Release);
                return Added::Kept;
            }
            // Another way to the device: started afresh (`start` stops the
            // connection it replaces).
            Some(_) => {}
            None if full => return Added::Full,
            None => {}
        }
        self.start(
            &mut entries,
            credentials,
            token,
            registration,
            topic,
            expires,
        );
        self.dirty.store(true, Ordering::Release);
        Added::Kept
    }

    /// Drops a device's registration, if `credentials` are its own.
    pub fn remove(&self, credentials: Credentials) -> bool {
        let id = id_of(credentials.android_id);
        let mut entries = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        match entries.get(&id) {
            Some(e) if e.credentials == credentials => {
                e.halt();
                entries.remove(&id);
                self.dirty.store(true, Ordering::Release);
                true
            }
            _ => false,
        }
    }

    fn drop_entry(&self, id: &Id, stop: &Arc<AtomicBool>) {
        let mut entries = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        if entries.get(id).is_some_and(|e| Arc::ptr_eq(&e.stop, stop)) {
            entries.remove(id);
            self.dirty.store(true, Ordering::Release);
        }
    }

    /// How many devices it holds connections for.
    pub fn len(&self) -> usize {
        self.entries.lock().unwrap_or_else(|e| e.into_inner()).len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Keeps the entry in `entries` (held locked by the caller) and starts
    /// its connection; the one it replaces, if any, is stopped.
    fn start(
        self: &Arc<Self>,
        entries: &mut HashMap<Id, Entry>,
        credentials: Credentials,
        token: String,
        registration: Registration,
        topic: Option<String>,
        expires: u64,
    ) {
        let id = id_of(credentials.android_id);
        let stop = Arc::new(AtomicBool::new(false));
        let replaced = entries.insert(
            id,
            Entry {
                credentials,
                token,
                expires,
                stop: stop.clone(),
                task: None,
            },
        );
        if let Some(old) = replaced {
            old.halt();
        }
        let me = self.clone();
        let task =
            tokio::spawn(async move { me.run(id, credentials, registration, topic, stop).await });
        if let Some(e) = entries.get_mut(&id) {
            e.task = Some(task.abort_handle());
        }
    }

    async fn run(
        self: Arc<Self>,
        id: Id,
        credentials: Credentials,
        registration: Registration,
        topic: Option<String>,
        stop: Arc<AtomicBool>,
    ) {
        let mut pending: Vec<String> = Vec::new();
        let mut recent: Vec<String> = Vec::new();
        let mut wait = FIRST_RETRY;
        let mut refusals = 0;
        while !stop.load(Ordering::Acquire) {
            let started = tokio::time::Instant::now();
            let ended = self
                .session(
                    &id,
                    credentials,
                    &registration,
                    &topic,
                    &stop,
                    &mut pending,
                    &mut recent,
                )
                .await;
            match ended {
                Ended::Refused(why) => {
                    refusals += 1;
                    note(&id, &format!("FCM refused the login ({why})"));
                    if refusals >= MOST_REFUSALS {
                        note(&id, "dropped");
                        self.drop_entry(&id, &stop);
                        return;
                    }
                }
                Ended::Gone => {
                    note(&id, "the device no longer takes pushes; dropped");
                    self.drop_entry(&id, &stop);
                    return;
                }
                Ended::Broken(why) => {
                    refusals = 0;
                    if !stop.load(Ordering::Acquire) {
                        note(&id, &why);
                    }
                }
            }
            if started.elapsed() > Duration::from_secs(10 * 60) {
                wait = FIRST_RETRY;
            }
            let until = tokio::time::Instant::now() + wait;
            while tokio::time::Instant::now() < until {
                if stop.load(Ordering::Acquire) {
                    return;
                }
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
            wait = (wait * 2).min(LONGEST_RETRY);
        }
    }

    #[allow(clippy::too_many_arguments)]
    async fn session(
        &self,
        id: &Id,
        credentials: Credentials,
        registration: &Registration,
        topic: &Option<String>,
        stop: &AtomicBool,
        pending: &mut Vec<String>,
        recent: &mut Vec<String>,
    ) -> Ended {
        let broken = |e: std::io::Error| Ended::Broken(e.to_string());
        let connected = async {
            let tcp =
                tokio::net::TcpStream::connect((self.address.0.as_str(), self.address.1)).await?;
            tcp.set_nodelay(true)?;
            let name = rustls::pki_types::ServerName::try_from(self.address.0.clone())
                .map_err(std::io::Error::other)?;
            self.tls.connect(name, tcp).await
        };
        let stream = match tokio::time::timeout(CONNECT_TIMEOUT, connected).await {
            Ok(Ok(s)) => s,
            Ok(Err(e)) => return broken(e),
            Err(_) => return Ended::Broken("connecting timed out".into()),
        };
        let sent = pending.clone();
        let mut c = match Connection::login(stream, credentials, &sent).await {
            Ok(c) => c,
            Err(e) => return broken(e),
        };
        let mut pinged = false;
        loop {
            if stop.load(Ordering::Acquire) {
                return Ended::Broken("stopped".into());
            }
            let wait = if pinged { PING_WAIT } else { HEARTBEAT };
            let (tag, payload) = match c.next(wait).await {
                Err(e) => return broken(e),
                Ok(None) if pinged => return Ended::Broken("no answer to a heartbeat".into()),
                Ok(None) => {
                    let ping = mcs::heartbeat(mcs::TAG_HEARTBEAT_PING, c.received);
                    if let Err(e) = c.send(&ping).await {
                        return broken(e);
                    }
                    pinged = true;
                    continue;
                }
                Ok(Some(stanza)) => stanza,
            };
            pinged = false;
            match tag {
                mcs::TAG_LOGIN_RESPONSE => {
                    if let Some(why) = mcs::login_refusal(&payload) {
                        return Ended::Refused(why);
                    }
                    // The login named them: received, as far as FCM goes.
                    pending.retain(|p| !sent.contains(p));
                    if !sent.is_empty()
                        && let Err(e) = c.send(&mcs::selective_ack(&sent, c.received)).await
                    {
                        return broken(e);
                    }
                }
                mcs::TAG_DATA_MESSAGE => {
                    let message = mcs::data_message(&payload);
                    let mut handle = true;
                    if let Some(pid) = message.as_ref().and_then(|m| m.persistent_id.clone()) {
                        if recent.contains(&pid) {
                            handle = false;
                        } else {
                            recent.push(pid.clone());
                            if recent.len() > MOST_RECENT {
                                recent.remove(0);
                            }
                            pending.push(pid);
                            if pending.len() > MOST_PENDING {
                                pending.remove(0);
                            }
                        }
                    }
                    if handle && let Some(body) = message.as_ref().and_then(|m| passed_on(&m.data))
                    {
                        let delivery = Delivery {
                            target: registration.target.clone(),
                            topic: topic.clone(),
                            instance: registration.instance.clone(),
                            body,
                            urgent: true,
                            ttl: 24 * 3600,
                            collapse: None,
                        };
                        match self.deliver.deliver(delivery).await {
                            Outcome::Delivered(_) => {}
                            Outcome::Gone => return Ended::Gone,
                            Outcome::Throttled(_) => note(id, "a push was throttled"),
                            Outcome::Unavailable(why) => {
                                note(id, &format!("a push wasn't delivered: {why}"))
                            }
                        }
                    }
                    // Acknowledged, handled or not, so it isn't sent again.
                    if let Err(e) = c.send(&mcs::stream_ack(c.received)).await {
                        return broken(e);
                    }
                }
                mcs::TAG_CLOSE => return Ended::Broken("FCM closed the connection".into()),
                _ => {}
            }
        }
    }

    /// Writes the registrations, if they changed, with the expired ones
    /// dropped (and their connections stopped).
    pub fn save(&self, now: u64) -> Result<(), String> {
        let blobs = {
            let mut entries = self.entries.lock().unwrap_or_else(|e| e.into_inner());
            let before = entries.len();
            entries.retain(|_, e| {
                let live = e.expires > now;
                if !live {
                    e.halt();
                }
                live
            });
            if entries.len() != before {
                self.dirty.store(true, Ordering::Release);
            }
            if !self.dirty.swap(false, Ordering::AcqRel) {
                return Ok(());
            }
            // Copied under the lock, sealed without it: registrations
            // don't wait for the encryption.
            entries
                .values()
                .map(|e| Kept {
                    android_id: e.credentials.android_id,
                    security_token: e.credentials.security_token,
                    token: e.token.clone(),
                    expires: e.expires,
                })
                .collect::<Vec<_>>()
        };
        let blobs: Vec<String> = blobs.into_iter().filter_map(|k| self.seal(&k)).collect();
        let json = serde_json::to_string(&blobs).expect("JSON of strings");
        let temporary = self.path.with_extension("json.new");
        let written = (|| {
            use std::io::Write as _;
            let mut options = std::fs::OpenOptions::new();
            options.write(true).create(true).truncate(true);
            #[cfg(unix)]
            std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
            let mut file = options.open(&temporary)?;
            file.write_all(json.as_bytes())?;
            file.sync_all()?;
            std::fs::rename(&temporary, &self.path)
        })();
        written.map_err(|e| {
            self.dirty.store(true, Ordering::Release);
            format!("{}: {e}", self.path.display())
        })
    }
}

fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deliver::Outcome;
    use crate::seal::{Kind, Target, Transport};

    struct Fake {
        sent: Mutex<Vec<Delivery>>,
    }

    impl Deliver for Arc<Fake> {
        async fn deliver(&self, d: Delivery) -> Outcome {
            self.sent.lock().unwrap().push(d);
            Outcome::Delivered(String::new())
        }
        fn serves(&self, _: Transport) -> bool {
            true
        }
    }

    #[test]
    fn only_protons_fields_are_passed_on() {
        let data = vec![
            ("UID".to_owned(), "session".to_owned()),
            (
                "encryptedMessage".to_owned(),
                "-----BEGIN PGP MESSAGE-----".to_owned(),
            ),
            ("google.c.sender.id".to_owned(), "123".to_owned()),
        ];
        let v: serde_json::Value = serde_json::from_slice(&passed_on(&data).unwrap()).unwrap();
        assert_eq!(v["UID"], "session");
        assert!(v.get("google.c.sender.id").is_none());
        assert_eq!(passed_on(&data[2..]), None);
        assert_eq!(passed_on(&data[..1]), None);
    }

    fn registration() -> Registration {
        Registration {
            target: Target::Fcm {
                token: "device-fcm-token-123".into(),
            },
            instance: "proton-1".into(),
            vapid: None,
            kind: Kind::Proton,
        }
    }

    /// A TLS connector trusting a certificate made for the test, and a
    /// server config for it.
    fn tls() -> (tokio_rustls::TlsConnector, Arc<rustls::ServerConfig>) {
        let cert = rcgen::generate_simple_self_signed(vec!["localhost".into()]).unwrap();
        let der = rustls::pki_types::CertificateDer::from(cert.cert.der().to_vec());
        let key =
            rustls::pki_types::PrivateKeyDer::try_from(cert.key_pair.serialize_der()).unwrap();
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let server = rustls::ServerConfig::builder_with_provider(provider.clone())
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(vec![der.clone()], key)
            .unwrap();
        let mut roots = rustls::RootCertStore::empty();
        roots.add(der).unwrap();
        let client = rustls::ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_root_certificates(roots)
            .with_no_client_auth();
        (
            tokio_rustls::TlsConnector::from(Arc::new(client)),
            Arc::new(server),
        )
    }

    fn frame(tag: u8, payload: &[u8]) -> Vec<u8> {
        let mut out = vec![tag];
        let mut len = payload.len();
        loop {
            let b = (len & 0x7f) as u8;
            len >>= 7;
            if len == 0 {
                out.push(b);
                break;
            }
            out.push(b | 0x80);
        }
        out.extend_from_slice(payload);
        out
    }

    fn field(n: u8, bytes: &[u8]) -> Vec<u8> {
        let mut out = vec![(n << 3) | 2, bytes.len() as u8];
        out.extend_from_slice(bytes);
        out
    }

    /// Against a fake FCM: logs in as the device, passes Proton's push on
    /// to it, acknowledges it; kept registrations survive a restart.
    #[tokio::test]
    async fn pushes_from_fcm_reach_the_device() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let (connector, server) = tls();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let acceptor = tokio_rustls::TlsAcceptor::from(server);
        let served = tokio::spawn(async move {
            let (tcp, _) = listener.accept().await.unwrap();
            let mut s = acceptor.accept(tcp).await.unwrap();
            let mut login = vec![0u8; 512];
            let n = s.read(&mut login).await.unwrap();
            let login = login[..n].to_vec();
            let mut out = vec![41];
            out.extend_from_slice(&frame(mcs::TAG_LOGIN_RESPONSE, &field(1, b"ok")));
            let mut app = Vec::new();
            for (k, v) in [("UID", "session-1"), ("encryptedMessage", "PGP")] {
                let mut d = field(1, k.as_bytes());
                d.extend_from_slice(&field(2, v.as_bytes()));
                app.extend_from_slice(&field(7, &d));
            }
            app.extend_from_slice(&field(9, b"0:pid-1"));
            out.extend_from_slice(&frame(mcs::TAG_DATA_MESSAGE, &app));
            s.write_all(&out).await.unwrap();
            // The stream ack comes back.
            let mut ack = vec![0u8; 64];
            let n = s.read(&mut ack).await.unwrap();
            (login, ack[..n].to_vec())
        });
        let dir = std::env::temp_dir().join(format!("relay-proton-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let fake = Arc::new(Fake {
            sent: Mutex::new(Vec::new()),
        });
        let sealer = Sealer::new(&[3; 32], &[]);
        let proton = Proton::new(
            Arc::new(fake.clone()),
            &sealer,
            &[3; 32],
            &[],
            dir.clone(),
            10,
            connector.clone(),
            ("localhost".into(), port),
            |_| Ok(None),
        )
        .unwrap();
        let credentials = Credentials {
            android_id: 0xabc,
            security_token: 77,
        };
        let token = sealer.seal(&registration()).unwrap();
        assert_eq!(
            proton.add(credentials, token.clone(), registration(), None),
            Added::Kept
        );
        // Another security token for the device's Android ID replaces
        // nothing.
        assert_eq!(
            proton.add(
                Credentials {
                    android_id: 0xabc,
                    security_token: 1,
                },
                token.clone(),
                registration(),
                None
            ),
            Added::Taken
        );
        assert_eq!(proton.len(), 1);
        let (login, ack) = served.await.unwrap();
        assert!(String::from_utf8_lossy(&login).contains("android-abc"));
        assert_eq!(ack[0], 7, "an IQ stanza: the stream ack");
        let sent = loop {
            if let Some(d) = fake.sent.lock().unwrap().pop() {
                break d;
            }
            tokio::task::yield_now().await;
        };
        assert_eq!(sent.instance, "proton-1");
        let body: serde_json::Value = serde_json::from_slice(&sent.body).unwrap();
        assert_eq!(body["UID"], "session-1");
        assert_eq!(body["encryptedMessage"], "PGP");
        // Kept, encrypted, and opened again at the next start.
        proton.save(now_unix()).unwrap();
        let text = std::fs::read_to_string(dir.join("proton.json")).unwrap();
        assert!(!text.contains("77") || !text.contains("abc"));
        assert!(!proton.remove(Credentials {
            android_id: 0xabc,
            security_token: 1
        }));
        let again = Proton::new(
            Arc::new(fake.clone()),
            &sealer,
            &[3; 32],
            &[],
            dir.clone(),
            10,
            connector,
            // Nowhere: it tries, and is stopped.
            ("127.0.0.1".into(), 1),
            |_| Ok(None),
        )
        .unwrap();
        assert_eq!(again.len(), 1);
        assert!(again.remove(credentials));
        assert!(again.is_empty());
        assert!(proton.remove(credentials));
        let _ = std::fs::remove_dir_all(dir);
    }
}
