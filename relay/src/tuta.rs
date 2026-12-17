//! Tuta's pushes, for devices that can't follow Tuta's notification stream
//! themselves while Picacho isn't running (iPhones and iPads above all;
//! Android and Linux devices whose UnifiedPush distributor can start it).
//!
//! Tuta pushes to its own apps through Google's and Apple's services with
//! its own keys, which Picacho can't use. Its third way is a server-sent
//! event stream (SSE): the device registers a random identifier with Tuta
//! as a push identifier of the account's user, and whoever holds
//! `GET <Tuta>/sse?_body=…` open for that identifier and user hears
//! `data: notification` whenever Tuta would push. The device makes that
//! registration itself, and gives the relay the stream's request (its
//! `_body`, the schema version `v`, client version `cv` and platform `cp`);
//! the relay never signs in to Tuta. It follows the stream and passes each
//! notification on as a bare "check the account". It doesn't fetch what the
//! notification was (Tuta's missed notification, which names the address
//! and the mail): the device checks the account itself.
//!
//! The relay has to keep these streams open, and open them again after a
//! restart, so it keeps the registrations: in `tuta.json` in
//! `RELAY_STATE_DIR`, each encrypted (`kept`). A registration lasts
//! `LIFETIME` after the device last made it (the app makes it again every
//! few hours), and goes once Tuta refuses the stream (401 or 403: the push
//! identifier or the user is gone) or the device's push service says it's
//! gone. Who knows the identifier can register it, as who knows it can
//! open the stream at Tuta: it is the device's secret.
use crate::deliver::{Deliver, Delivery, Outcome};
use crate::kept::Keeper;
use crate::seal::{Registration, Sealer};
use bytes::Bytes;
use http_body_util::{BodyExt, Full};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::time::Instant;

/// How long a registration is kept after the device last made it.
pub const LIFETIME: u64 = 30 * 24 * 3600;
/// The longest identifier taken (Picacho's are 64 hexadecimal digits).
pub const MOST_IDENTIFIER: usize = 128;
/// The longest `_body` taken (one user's is about 150 bytes).
pub const MOST_BODY: usize = 2048;
/// The longest client version taken.
const MOST_CLIENT: usize = 32;
/// The longest line of the stream read; a longer one ends the connection.
const MOST_LINE: usize = 8 * 1024;
/// Silence before a stream counts as dead, until Tuta says its heartbeat;
/// what it says is believed up to an hour.
const DEFAULT_HEARTBEAT: Duration = Duration::from_secs(5 * 60);
const MOST_HEARTBEAT: u64 = 3600;
/// Added to Tuta's heartbeat timeout, for the network's delays.
const HEARTBEAT_SLACK: Duration = Duration::from_secs(30);
/// How long connecting and Tuta's answer may take.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(30);
/// Waits between attempts to connect, at first and at most (Tuta's own
/// clients': a minute, doubling to 40 minutes, §17.3).
const FIRST_RETRY: Duration = Duration::from_secs(60);
const LONGEST_RETRY: Duration = Duration::from_secs(2400);
/// The least time between two pushes for one account: notifications that
/// come sooner make one push, at the end of it.
#[cfg(not(test))]
const GAP: Duration = Duration::from_secs(10);
#[cfg(test)]
const GAP: Duration = Duration::from_millis(300);

type Id = [u8; 16];

/// The HTTPS client streams are opened with.
pub type Client = hyper_util::client::legacy::Client<
    hyper_rustls::HttpsConnector<hyper_util::client::legacy::connect::HttpConnector>,
    Full<Bytes>,
>;

/// What the device gives for the account's stream.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Stream {
    /// The push identifier the device registered with Tuta.
    pub identifier: String,
    /// The request's `_body` (JSON naming the identifier and the user).
    pub body: String,
    /// The `v`, `cv` and `cp` headers.
    pub version: u64,
    pub client: String,
    #[serde(default)]
    pub platform: Option<u8>,
}

impl Stream {
    /// Checks what a device may register.
    pub fn check(&self) -> Result<(), &'static str> {
        let id = &self.identifier;
        if id.is_empty()
            || id.len() > MOST_IDENTIFIER
            || !id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        {
            return Err("the Tuta identifier must be 1 to 128 letters, digits, '-' or '_'");
        }
        if self.body.len() > MOST_BODY
            || !serde_json::from_str::<serde_json::Value>(&self.body).is_ok_and(|v| v.is_object())
        {
            return Err("the Tuta stream's body must be a JSON object of at most 2048 bytes");
        }
        if !self.body.contains(id.as_str()) {
            return Err("the Tuta stream's body must name its identifier");
        }
        if self.client.is_empty()
            || self.client.len() > MOST_CLIENT
            || !self.client.bytes().all(|b| b.is_ascii_digit() || b == b'.')
        {
            return Err("the Tuta client version must be digits and dots");
        }
        Ok(())
    }

    /// The stream's address at `origin`.
    fn url(&self, origin: &str) -> String {
        let mut url = format!("{origin}/sse?_body=");
        for b in self.body.bytes() {
            if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
                url.push(char::from(b));
            } else {
                url.push_str(&format!("%{b:02X}"));
            }
        }
        url
    }
}

/// One account's registration.
struct Entry {
    stream: Stream,
    /// Its sealed endpoint token (how the device is reached).
    token: String,
    expires: u64,
    stop: Arc<AtomicBool>,
    task: Option<tokio::task::AbortHandle>,
}

impl Entry {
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
    stream: Stream,
    token: String,
    expires: u64,
}

/// What came of a registration (`Tuta::add`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Added {
    /// Kept (or renewed).
    Kept,
    /// No room for another account.
    Full,
}

/// What a connection ended with.
enum Ended {
    /// Tuta refused the stream: the identifier or the user is gone.
    Refused(u16),
    /// The device can't be reached any more.
    Gone,
    /// Anything else: connected again later.
    Broken(String),
}

/// The relay's Tuta streams.
pub struct Tuta<D> {
    deliver: Arc<D>,
    client: Client,
    /// Tuta's origin (`https://app.tuta.com`).
    origin: String,
    kept: Keeper,
    entries: Mutex<HashMap<Id, Entry>>,
    most: usize,
    dirty: AtomicBool,
}

fn id_of(identifier: &str) -> Id {
    use sha2::Digest as _;
    let digest = sha2::Sha256::digest(format!("tuta:{identifier}").as_bytes());
    let mut out = [0u8; 16];
    out.copy_from_slice(&digest[..16]);
    out
}

fn note(id: &Id, what: &str) {
    let name: String = id[..6].iter().map(|b| format!("{b:02x}")).collect();
    eprintln!("relay: Tuta {name}: {what}");
}

impl<D: Deliver> Tuta<D> {
    /// The streams kept in `state_dir`, opened again; at most `most`. Tuta
    /// is reached at `origin` with `client`.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        deliver: Arc<D>,
        sealer: &Sealer,
        seal_key: &[u8; 32],
        old_seal_keys: &[[u8; 32]],
        state_dir: PathBuf,
        most: usize,
        client: Client,
        origin: String,
        resolve: impl Fn(&Registration) -> Result<Option<String>, &'static str>,
    ) -> Result<Arc<Self>, String> {
        let tuta = Arc::new(Self {
            deliver,
            client,
            origin: origin.trim_end_matches('/').to_owned(),
            kept: Keeper::new(
                &state_dir,
                "tuta.json",
                b"picacho-push-relay tuta state key",
                seal_key,
                old_seal_keys,
            ),
            entries: Mutex::new(HashMap::new()),
            most,
            dirty: AtomicBool::new(false),
        });
        let now = now_unix();
        for blob in tuta.kept.read()? {
            let Some(k) = tuta.kept.open::<Kept>(&blob) else {
                continue;
            };
            let Some(registration) = sealer.open(&k.token) else {
                continue;
            };
            let Ok(topic) = resolve(&registration) else {
                continue;
            };
            if k.expires > now && k.stream.check().is_ok() {
                let mut entries = tuta.entries.lock().unwrap_or_else(|e| e.into_inner());
                tuta.start(
                    &mut entries,
                    k.stream,
                    k.token,
                    registration,
                    topic,
                    k.expires,
                );
            }
        }
        Ok(tuta)
    }

    /// The origin streams are opened at, as `/v1/info` names it.
    pub fn origin(&self) -> &str {
        &self.origin
    }

    /// Keeps (or renews) an account's registration until `LIFETIME` from
    /// now, and follows its stream. A registration with another stream or
    /// another way to the device replaces the one for its identifier.
    pub fn add(
        self: &Arc<Self>,
        stream: Stream,
        token: String,
        registration: Registration,
        topic: Option<String>,
    ) -> Added {
        let id = id_of(&stream.identifier);
        let expires = now_unix() + LIFETIME;
        let mut entries = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        let full = entries.len() >= self.most;
        match entries.get_mut(&id) {
            Some(e) if e.token == token && e.stream == stream => {
                e.expires = expires;
                self.dirty.store(true, Ordering::Release);
                return Added::Kept;
            }
            Some(_) => {}
            None if full => return Added::Full,
            None => {}
        }
        self.start(&mut entries, stream, token, registration, topic, expires);
        self.dirty.store(true, Ordering::Release);
        Added::Kept
    }

    /// Drops the registration for `identifier`, if it leads where `token`
    /// does.
    pub fn remove(&self, identifier: &str, token: &str) -> bool {
        let id = id_of(identifier);
        let mut entries = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        match entries.get(&id) {
            Some(e) if e.token == token => {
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

    /// How many accounts it follows streams for.
    pub fn len(&self) -> usize {
        self.entries.lock().unwrap_or_else(|e| e.into_inner()).len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn start(
        self: &Arc<Self>,
        entries: &mut HashMap<Id, Entry>,
        stream: Stream,
        token: String,
        registration: Registration,
        topic: Option<String>,
        expires: u64,
    ) {
        let id = id_of(&stream.identifier);
        let stop = Arc::new(AtomicBool::new(false));
        let replaced = entries.insert(
            id,
            Entry {
                stream: stream.clone(),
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
        let task = tokio::spawn(async move { me.run(id, stream, registration, topic, stop).await });
        if let Some(e) = entries.get_mut(&id) {
            e.task = Some(task.abort_handle());
        }
    }

    async fn run(
        self: Arc<Self>,
        id: Id,
        stream: Stream,
        registration: Registration,
        topic: Option<String>,
        stop: Arc<AtomicBool>,
    ) {
        let mut wait = FIRST_RETRY;
        let mut last_push: Option<Instant> = None;
        while !stop.load(Ordering::Acquire) {
            let started = Instant::now();
            match self
                .session(&id, &stream, &registration, &topic, &mut last_push)
                .await
            {
                Ended::Refused(status) => {
                    note(&id, &format!("Tuta refused the stream ({status}); dropped"));
                    self.drop_entry(&id, &stop);
                    return;
                }
                Ended::Gone => {
                    note(&id, "the device no longer takes pushes; dropped");
                    self.drop_entry(&id, &stop);
                    return;
                }
                Ended::Broken(why) => {
                    if !stop.load(Ordering::Acquire) {
                        note(&id, &why);
                    }
                }
            }
            if started.elapsed() > Duration::from_secs(10 * 60) {
                wait = FIRST_RETRY;
            }
            tokio::time::sleep(wait).await;
            wait = (wait * 2).min(LONGEST_RETRY);
        }
    }

    async fn session(
        &self,
        id: &Id,
        stream: &Stream,
        registration: &Registration,
        topic: &Option<String>,
        last_push: &mut Option<Instant>,
    ) -> Ended {
        let mut request = hyper::Request::get(stream.url(&self.origin))
            .header("v", stream.version.to_string())
            .header("cv", stream.client.as_str())
            .header("user-agent", crate::USER_AGENT);
        if let Some(cp) = stream.platform {
            request = request.header("cp", cp.to_string());
        }
        let request = match request.body(Full::new(Bytes::new())) {
            Ok(r) => r,
            Err(e) => return Ended::Broken(e.to_string()),
        };
        let response =
            match tokio::time::timeout(CONNECT_TIMEOUT, self.client.request(request)).await {
                Ok(Ok(r)) => r,
                Ok(Err(e)) => return Ended::Broken(format!("couldn't reach Tuta: {e}")),
                Err(_) => return Ended::Broken("Tuta didn't answer in time".into()),
            };
        let status = response.status().as_u16();
        if matches!(status, 401 | 403) {
            return Ended::Refused(status);
        }
        if !(200..300).contains(&status) {
            return Ended::Broken(format!("Tuta answered {status}"));
        }
        let mut body = response.into_body();
        let mut heartbeat = DEFAULT_HEARTBEAT;
        let mut silent_until = Instant::now() + heartbeat;
        let mut pending: Vec<u8> = Vec::new();
        // A push held back by `GAP`, and when it's due.
        let mut due: Option<Instant> = None;
        loop {
            let until = due.map_or(silent_until, |d| d.min(silent_until));
            let frame = match tokio::time::timeout_at(until, body.frame()).await {
                Err(_) if due.is_some_and(|d| d <= Instant::now()) => {
                    due = None;
                    if let Err(ended) = self.push(id, registration, topic, last_push).await {
                        return ended;
                    }
                    continue;
                }
                Err(_) => return Ended::Broken("the stream went silent".into()),
                Ok(None) => return Ended::Broken("Tuta closed the stream".into()),
                Ok(Some(Err(e))) => return Ended::Broken(e.to_string()),
                Ok(Some(Ok(frame))) => frame,
            };
            let Some(data) = frame.data_ref() else {
                continue;
            };
            silent_until = Instant::now() + heartbeat;
            pending.extend_from_slice(data);
            while let Some(end) = pending.iter().position(|&b| b == b'\n') {
                let line: Vec<u8> = pending.drain(..=end).collect();
                let line = String::from_utf8_lossy(&line[..line.len() - 1]);
                let line = line.trim_end_matches('\r');
                let Some(data) = line
                    .strip_prefix("data: ")
                    .or_else(|| line.strip_prefix("data:"))
                else {
                    continue;
                };
                if data == "notification" {
                    match *last_push {
                        Some(at) if at.elapsed() < GAP => {
                            due.get_or_insert(at + GAP);
                        }
                        _ => {
                            if let Err(ended) = self.push(id, registration, topic, last_push).await
                            {
                                return ended;
                            }
                        }
                    }
                } else if let Some(secs) = data
                    .strip_prefix("heartbeatTimeout:")
                    .and_then(|s| s.trim().parse::<u64>().ok())
                {
                    heartbeat =
                        Duration::from_secs(secs.clamp(1, MOST_HEARTBEAT)) + HEARTBEAT_SLACK;
                    silent_until = Instant::now() + heartbeat;
                }
            }
            if pending.len() > MOST_LINE {
                return Ended::Broken("a line of the stream is too long".into());
            }
        }
    }

    /// Tells the device to check the account.
    async fn push(
        &self,
        id: &Id,
        registration: &Registration,
        topic: &Option<String>,
        last_push: &mut Option<Instant>,
    ) -> Result<(), Ended> {
        *last_push = Some(Instant::now());
        let collapse: String = id[..4].iter().map(|b| format!("{b:02x}")).collect();
        let delivery = Delivery {
            target: registration.target.clone(),
            topic: topic.clone(),
            instance: registration.instance.clone(),
            body: Vec::new(),
            urgent: true,
            ttl: 3600,
            // A burst of mail makes one check.
            collapse: Some(format!("{collapse}.tuta")),
        };
        match self.deliver.deliver(delivery).await {
            Outcome::Delivered(_) => Ok(()),
            Outcome::Gone => Err(Ended::Gone),
            Outcome::Throttled(_) => {
                note(id, "a push was throttled");
                Ok(())
            }
            Outcome::Unavailable(why) => {
                note(id, &format!("a push wasn't delivered: {why}"));
                Ok(())
            }
        }
    }

    /// Writes the registrations, if they changed, with the expired ones
    /// dropped (and their streams closed).
    pub fn save(&self, now: u64) -> Result<(), String> {
        let kept = {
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
            entries
                .values()
                .map(|e| Kept {
                    stream: e.stream.clone(),
                    token: e.token.clone(),
                    expires: e.expires,
                })
                .collect::<Vec<_>>()
        };
        let blobs: Vec<String> = kept.iter().filter_map(|k| self.kept.seal(k)).collect();
        self.kept.write(&blobs).inspect_err(|_| {
            self.dirty.store(true, Ordering::Release);
        })
    }
}

fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::seal::{Kind, Target, Transport};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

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

    pub(crate) fn stream(identifier: &str) -> Stream {
        Stream {
            identifier: identifier.into(),
            body: format!(
                r#"{{"1353":"0","1354":"{identifier}","1355":[{{"1350":"a","1351":"U1"}}]}}"#
            ),
            version: 160,
            client: "300.250901.0".into(),
            platform: Some(1),
        }
    }

    fn registration() -> Registration {
        Registration {
            target: Target::Fcm {
                token: "device-fcm-token-123".into(),
            },
            instance: "tuta-1".into(),
            vapid: None,
            kind: Kind::Tuta,
        }
    }

    /// A client trusting a certificate made for the test, and a TLS
    /// acceptor serving it.
    pub(crate) fn tls() -> (Client, tokio_rustls::TlsAcceptor) {
        let cert = rcgen::generate_simple_self_signed(vec!["localhost".into()]).unwrap();
        let der = rustls::pki_types::CertificateDer::from(cert.cert.der().to_vec());
        let key =
            rustls::pki_types::PrivateKeyDer::try_from(cert.signing_key.serialize_der()).unwrap();
        let provider = Arc::new(crate::tls_provider());
        let server = rustls::ServerConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(vec![der.clone()], key)
            .unwrap();
        let mut roots = rustls::RootCertStore::empty();
        roots.add(der).unwrap();
        (
            crate::deliver::https_client(roots).unwrap(),
            tokio_rustls::TlsAcceptor::from(Arc::new(server)),
        )
    }

    /// Reads a request's head.
    async fn head<S: tokio::io::AsyncRead + Unpin>(s: &mut S) -> String {
        let mut head = Vec::new();
        let mut byte = [0u8; 1];
        while !head.ends_with(b"\r\n\r\n") {
            s.read_exact(&mut byte).await.unwrap();
            head.push(byte[0]);
        }
        String::from_utf8(head).unwrap()
    }

    fn checks() -> Vec<Stream> {
        let mut bad = Vec::new();
        let good = stream("abc123");
        bad.push(Stream {
            identifier: String::new(),
            ..good.clone()
        });
        bad.push(Stream {
            identifier: "a b".into(),
            ..good.clone()
        });
        bad.push(Stream {
            body: "[]".into(),
            ..good.clone()
        });
        bad.push(Stream {
            body: r#"{"1354":"other"}"#.into(),
            ..good.clone()
        });
        bad.push(Stream {
            client: "1.0; evil".into(),
            ..good.clone()
        });
        bad.push(Stream {
            body: format!(r#"{{"x":"{}","i":"abc123"}}"#, "y".repeat(MOST_BODY)),
            ..good
        });
        bad
    }

    #[test]
    fn streams_are_checked_and_addressed() {
        assert!(stream("abc123").check().is_ok());
        for bad in checks() {
            assert!(bad.check().is_err(), "{bad:?}");
        }
        let url = stream("abc").url("https://app.tuta.com");
        assert!(url.starts_with("https://app.tuta.com/sse?_body=%7B%221353%22"));
        assert!(!url.contains(['"', '{', ' ']));
    }

    /// Against a fake Tuta: the stream is opened with the device's request,
    /// a notification reaches the device, a burst makes one push more
    /// after `GAP`; kept registrations survive a restart; a stream Tuta
    /// refuses is dropped.
    #[tokio::test]
    async fn notifications_reach_the_device() {
        let (client, acceptor) = tls();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let (heard, mut heads) = tokio::sync::mpsc::unbounded_channel::<String>();
        let (status, statuses) = std::sync::mpsc::channel::<&'static str>();
        let statuses = Arc::new(Mutex::new(statuses));
        tokio::spawn(async move {
            loop {
                let (tcp, _) = listener.accept().await.unwrap();
                let (acceptor, heard, statuses) =
                    (acceptor.clone(), heard.clone(), statuses.clone());
                tokio::spawn(async move {
                    let mut s = acceptor.accept(tcp).await.unwrap();
                    let _ = heard.send(head(&mut s).await);
                    let answer = statuses.lock().unwrap().try_recv().unwrap_or("200 OK");
                    if answer != "200 OK" {
                        let _ = s
                            .write_all(
                                format!("HTTP/1.1 {answer}\r\ncontent-length: 0\r\n\r\n")
                                    .as_bytes(),
                            )
                            .await;
                        return;
                    }
                    let mut out = String::from(
                        "HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\ntransfer-encoding: chunked\r\n\r\n",
                    );
                    for chunk in [
                        "data: heartbeatTimeout:600\n\n",
                        "data: notifi",
                        "cation\ndata: notification\ndata: notification\n",
                    ] {
                        out.push_str(&format!("{:x}\r\n{chunk}\r\n", chunk.len()));
                    }
                    s.write_all(out.as_bytes()).await.unwrap();
                    s.flush().await.unwrap();
                    // Held open.
                    let mut rest = [0u8; 64];
                    let _ = s.read(&mut rest).await;
                });
            }
        });
        let dir = std::env::temp_dir().join(format!("relay-tuta-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let fake = Arc::new(Fake {
            sent: Mutex::new(Vec::new()),
        });
        let sealer = Sealer::new(&[5; 32], &[]);
        let origin = format!("https://localhost:{port}");
        let tuta = Tuta::new(
            Arc::new(fake.clone()),
            &sealer,
            &[5; 32],
            &[],
            dir.clone(),
            1,
            client.clone(),
            origin.clone(),
            |_| Ok(None),
        )
        .unwrap();
        let token = sealer.seal(&registration()).unwrap();
        assert_eq!(
            tuta.add(stream("abc123"), token.clone(), registration(), None),
            Added::Kept
        );
        // One account only: another is refused; the same is renewed.
        assert_eq!(
            tuta.add(stream("other"), token.clone(), registration(), None),
            Added::Full
        );
        assert_eq!(
            tuta.add(stream("abc123"), token.clone(), registration(), None),
            Added::Kept
        );
        let head = heads.recv().await.unwrap();
        assert!(head.starts_with("GET /sse?_body=%7B%221353%22"), "{head}");
        let lower = head.to_ascii_lowercase();
        assert!(lower.contains("\r\nv: 160\r\n") && lower.contains("\r\ncv: 300.250901.0\r\n"));
        assert!(lower.contains("\r\ncp: 1\r\n"));
        let agent = format!(
            "\r\nuser-agent: {}\r\n",
            crate::USER_AGENT.to_ascii_lowercase()
        );
        assert!(lower.contains(&agent), "{head}");
        let sent = |n: usize| {
            let fake = fake.clone();
            async move {
                loop {
                    if fake.sent.lock().unwrap().len() >= n {
                        return;
                    }
                    tokio::time::sleep(Duration::from_millis(20)).await;
                }
            }
        };
        tokio::time::timeout(Duration::from_secs(5), sent(1))
            .await
            .unwrap();
        // The other two, within `GAP`, made one push after it.
        tokio::time::timeout(Duration::from_secs(5), sent(2))
            .await
            .unwrap();
        tokio::time::sleep(GAP * 3).await;
        {
            let sent = fake.sent.lock().unwrap();
            assert_eq!(sent.len(), 2);
            assert_eq!(sent[0].instance, "tuta-1");
            assert!(sent[0].body.is_empty());
            assert_eq!(sent[0].collapse, sent[1].collapse);
        }
        // Kept, encrypted, and followed again at the next start.
        tuta.save(now_unix()).unwrap();
        let text = std::fs::read_to_string(dir.join("tuta.json")).unwrap();
        assert!(!text.contains("abc123"));
        assert!(!tuta.remove("abc123", "another-token"));
        assert!(tuta.remove("abc123", &token));
        status.send("403 Forbidden").unwrap();
        let again = Tuta::new(
            Arc::new(fake.clone()),
            &sealer,
            &[5; 32],
            &[],
            dir.clone(),
            10,
            client,
            origin,
            |_| Ok(None),
        )
        .unwrap();
        assert_eq!(again.len(), 1);
        heads.recv().await.unwrap();
        // Refused: dropped.
        tokio::time::timeout(Duration::from_secs(5), async {
            while !again.is_empty() {
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
        })
        .await
        .unwrap();
        let _ = std::fs::remove_dir_all(dir);
    }
}
