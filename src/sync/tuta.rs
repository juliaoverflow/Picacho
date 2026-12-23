//! Tuta Mail through Tuta's own API, with the `safe_email_bridge` library
//! (`../ProtectedEmailBridge`), with no IMAP or SMTP in between.
//!
//! This is the protocol side only: signing in (with an authenticator code
//! where the account has one), resuming the saved session, the mailbox's
//! folders and labels, listing and decrypting mails, state changes and
//! sending. Manage's `tuta.rs` decides what is cached and when. Nothing
//! here touches the database or the UI.
//!
//! The library is asynchronous; Picacho's account work runs on its own
//! background threads, so every call here blocks on the shared runtime.
use anyhow::{Context, Result, anyhow, bail, ensure};
use safe_email_bridge::{
    Error as TutaError, ErrorAction,
    account::{PasswordArchive, PersistedAccount, StateStore},
    auth::{self, PersistedSession, SecondFactorType},
    config::GatewaySettings,
    entities::EntityClient,
    gateway::{AccountContext, MailboxContext},
    ids::IdTuple,
    import::{ImportMessage, Importer},
    keys::identity::TrustDatabase,
    mail::{Mail as TutaMail, MailSet, MailSetKind, MailState},
    rest::{ClientConfig, ClientPlatform, RestClient, transport::TransportOptions},
    smtp::pipeline,
};
use std::sync::{Arc, Mutex};
use zeroize::Zeroizing;

/// What builds set for Tuta (`app_config`, Settings → Developer): the
/// client version Tuta sees (`cv`, required: without it Tuta Mail isn't
/// offered), the `Client-Name` header, and the platform it's told (`cp`).
const CLIENT_VERSION: &str = "PICACHO_TUTA_CLIENT_VERSION";
const CLIENT_NAME: &str = "PICACHO_TUTA_CLIENT_NAME";
const PLATFORM: &str = "PICACHO_TUTA_PLATFORM_OVERRIDE";
/// The deployment, each with Tuta's own as its default; development builds
/// may point them at a test server: its origin, the mail namespace its
/// paths and keys name (`{M}`, §3.2), and its system sender, which
/// authenticates mail from outside (§7.8.6).
const API: &str = "PICACHO_TUTA_API";
const MAIL_NAMESPACE: &str = "PICACHO_TUTA_MAIL_NAMESPACE";
const SYSTEM_SENDER: &str = "PICACHO_TUTA_SYSTEM_SENDER";

fn set(name: &str) -> Option<String> {
    crate::sync::app_config::get(name)
}
/// Tuta's API, as `https://host`.
pub(crate) fn api_origin() -> String {
    set(API)
        .unwrap_or_else(|| "https://app.tuta.com".into())
        .trim_end_matches('/')
        .to_owned()
}
/// The API's host, for the account's server fields.
pub(crate) fn api_host() -> String {
    url::Url::parse(&api_origin())
        .ok()
        .and_then(|u| u.host_str().map(str::to_owned))
        .unwrap_or_else(|| "app.tuta.com".into())
}
fn mail_namespace() -> String {
    set(MAIL_NAMESPACE).unwrap_or_else(|| "tutanota".into())
}
fn system_sender() -> String {
    set(SYSTEM_SENDER).unwrap_or_else(|| "system@tutanota.de".into())
}

/// Whether this build offers Tuta Mail: it needs a client version Tuta
/// accepts. Tests always have it.
pub fn available() -> bool {
    cfg!(test) || set(CLIENT_VERSION).is_some()
}
/// Why Tuta Mail isn't offered, when it isn't.
pub fn unavailable() -> &'static str {
    t!("sync-tuta-unavailable")
}
/// How this session is named in Tuta's list of sessions.
fn client_name() -> String {
    set(CLIENT_NAME).unwrap_or_else(|| "Picacho".into())
}

/// Mails asked for per listing request.
pub const PAGE: usize = 100;
/// The most mails a listing goes through (a million).
const MAX_PAGES: usize = 1_000_000 / PAGE;
/// How long importing a message may take before Tuta's answer is given up
/// on; the import goes on at Tuta, and the mail arrives with a later sync.
const IMPORT_WAIT: std::time::Duration = std::time::Duration::from_secs(20);
/// The mail type ({M}#97) and the mail-set type ({M}#429).
const MAIL_TYPE: u64 = 97;
const MAIL_SET_TYPE: u64 = 429;
/// The most attachments a draft updated in place may have had; one with
/// more (another app's) is saved again as a new draft instead.
const MAX_DRAFT_ATTACHMENTS: usize = 1_000;
/// The largest attachment of a draft read back to compare with the one
/// saved here, where its digest isn't known; larger ones are uploaded again.
const MAX_COMPARED: usize = 25 * 1024 * 1024;
/// The most attachment digests a session keeps (cleared when full).
const MAX_DIGESTS: usize = 4_096;

fn digest_of(data: &[u8]) -> [u8; 32] {
    use sha2::Digest;
    sha2::Sha256::digest(data).into()
}

/// Which of a draft's attachments at Tuta may be the same as one of those
/// it has now: same name, size and content id, each paired once, in
/// order. Their contents are compared before one is kept.
fn pair_attachments(
    existing: &[safe_email_bridge::mail::Attachment],
    added: &[safe_email_bridge::mail::send::NewAttachment],
) -> Vec<(usize, usize)> {
    let mut taken = vec![false; added.len()];
    let mut out = Vec::new();
    for (e, x) in existing.iter().enumerate() {
        let found = added.iter().enumerate().position(|(i, a)| {
            !taken[i]
                && a.name == x.name
                && a.data.len() as u64 == x.size
                && a.content_id.as_deref().filter(|c| !c.is_empty())
                    == x.content_id.as_deref().filter(|c| !c.is_empty())
        });
        if let Some(i) = found {
            taken[i] = true;
            out.push((e, i));
        }
    }
    out
}

/// A platform by the name `PICACHO_TUTA_PLATFORM_OVERRIDE` takes.
pub(crate) fn platform_named(name: &str) -> Option<ClientPlatform> {
    Some(match name.trim().to_ascii_lowercase().as_str() {
        "linux" => ClientPlatform::DesktopLinux,
        "macos" => ClientPlatform::DesktopMacOs,
        "windows" => ClientPlatform::DesktopWindows,
        "android" => ClientPlatform::AndroidMail,
        "ios" => ClientPlatform::IosMail,
        "web" => ClientPlatform::Web,
        _ => return None,
    })
}

/// The platform this build runs on, unless the build names another.
fn platform() -> ClientPlatform {
    if let Some(named) = set(PLATFORM).as_deref().and_then(platform_named) {
        return named;
    }
    if cfg!(target_os = "android") {
        ClientPlatform::AndroidMail
    } else if cfg!(target_os = "ios") {
        ClientPlatform::IosMail
    } else if cfg!(target_os = "macos") {
        ClientPlatform::DesktopMacOs
    } else if cfg!(windows) {
        ClientPlatform::DesktopWindows
    } else {
        ClientPlatform::DesktopLinux
    }
}

fn runtime() -> &'static tokio::runtime::Runtime {
    super::shared_runtime().expect("start the Tuta runtime")
}

fn block_on<T>(future: impl std::future::Future<Output = T>) -> T {
    runtime().block_on(future)
}

/// A client for Tuta's API by the network of `route` (Settings → Network).
fn rest_client(route: crate::sync::proxy::Route) -> Result<Arc<RestClient>> {
    let version = set(CLIENT_VERSION).unwrap_or_else(|| env!("CARGO_PKG_VERSION").into());
    let mut config = ClientConfig::new(api_origin(), mail_namespace(), version);
    config.platform = platform();
    config.client_name = Some(client_name());
    let options = TransportOptions {
        proxy: Some(crate::sync::proxy::reqwest_proxy_for(route.clone())),
        // The event channel goes the same way as the requests.
        connector: Some(Arc::new(ProxyConnector(route))),
        observer: Some(Arc::new(HealthObserver)),
        user_agent: Some(crate::sync::USER_AGENT.to_owned()),
        ..Default::default()
    };
    Ok(Arc::new(
        RestClient::with_options(config, options).explained()?,
    ))
}

/// Opens the event channel's TCP connection through the proxy Settings →
/// Network gives the account (Tor included), as every other connection.
struct ProxyConnector(crate::sync::proxy::Route);

impl safe_email_bridge::rest::transport::TcpConnector for ProxyConnector {
    fn connect<'a>(
        &'a self,
        host: &'a str,
        port: u16,
    ) -> futures::future::BoxFuture<'a, std::io::Result<tokio::net::TcpStream>> {
        let route = self.0.clone();
        let host = host.to_owned();
        Box::pin(async move {
            let stream = tokio::task::spawn_blocking(move || {
                crate::sync::proxy::connect_for(
                    &route,
                    crate::sync::proxy::Service::Web,
                    &host,
                    port,
                    crate::sync::proxy::Patience::MAIL,
                )
                .map_err(|e| std::io::Error::other(e.to_string()))
            })
            .await
            .map_err(std::io::Error::other)??;
            stream.set_nonblocking(true)?;
            tokio::net::TcpStream::from_std(stream)
        })
    }
}

/// Tells `health` how the library's connections were secured, for
/// Settings → Developer → Sync Diagnostics.
struct HealthObserver;

impl safe_email_bridge::rest::transport::ConnectionObserver for HealthObserver {
    fn wants(&self) -> bool {
        crate::sync::health::enabled()
    }
    fn connected(&self, info: &safe_email_bridge::rest::transport::ConnectionInfo) {
        crate::sync::health::note_handshake_parts(crate::sync::health::Seen {
            host: &info.host,
            port: info.port,
            upgrade: crate::sync::trust::Upgrade::None,
            der: info.peer_certificate.clone(),
            version: info.version.clone(),
            cipher: info.cipher.clone(),
            exception: false,
            client_certificate: false,
            pinned: false,
            // Seen by its answers: the handshake itself wasn't timed.
            millis: None,
        });
    }
    fn failed(&self, host: &str, port: u16, error: &str) {
        crate::sync::health::note_failure(host, port, crate::sync::trust::Upgrade::None, error);
    }
}

/// Tuta's error, said the way the rest of Picacho expects: a session Tuta
/// ended needs the person to sign in again (`AccessFailure`), and a
/// network failure or a busy server can be tried again later
/// (`Unreachable`).
fn explain(e: TutaError) -> anyhow::Error {
    use crate::manage::status::AccessFailure;
    match e.action() {
        ErrorAction::SignInAgain => anyhow!(t!("sync-tuta-tuta-ended-this-session-sign-in"))
            .context(AccessFailure::Authentication),
        ErrorAction::Offline | ErrorAction::RetryLater => {
            anyhow::Error::new(crate::sync::retry::Unreachable(t!(
                "sync-tuta-couldnt-reach-tuta",
                why = e.to_string()
            )))
        }
        ErrorAction::UpdateClient => anyhow!(t!("sync-tuta-tuta-doesnt-accept-this-version")),
        ErrorAction::AccountUnusable => anyhow!(t!("sync-tuta-tuta-says-this-account-cant")),
        _ => anyhow::Error::new(e),
    }
}

/// A failure while signing in, where a refusal means the password (or the
/// address) was wrong rather than that a session ended.
fn explain_sign_in(e: TutaError) -> anyhow::Error {
    if matches!(e.status(), Some(401 | 404)) {
        return anyhow!(t!("sync-tuta-tuta-didnt-accept-that-email"));
    }
    explain(e)
}

/// The account's addresses, sender names, signatures, mail-account
/// properties and custom domains.
pub mod addresses;
/// The user's own reminders on events, read with them.
mod alarms;
/// The birthday calendar made from the contacts.
pub mod birthdays;
/// Calendars' settings of the user's own, subscriptions and invitations.
pub mod calendars;
/// Tuta Drive: files for large attachments, shared by links.
pub mod drive;
/// Inbox rules, the out-of-office reply and inbox processing.
pub mod inbox;
/// Labels' colours, names and deletion, and folders moved under another.
pub mod labels;
/// Contact lists: named lists of addresses, kept as group cards.
pub mod lists;
/// List elements read and made in bounded steps.
mod paged;
/// Spam and phishing reports, and one-click unsubscribing through Tuta.
pub mod reports;
/// Sessions, second factors, the recovery code and key rotation.
pub mod security;
/// Scheduled sending, undo, and password-protected mail to outside
/// recipients.
pub mod sending;
/// Email templates and the knowledge base.
pub mod templates;
/// Identity keys: the account's fingerprint and QR code, and contacts'
/// keys verified, trusted and changed.
pub mod verification;
/// Security keys signed for Tuta's own sites.
pub mod webauthn;

trait Explained<T> {
    fn explained(self) -> Result<T>;
}
impl<T> Explained<T> for std::result::Result<T, TutaError> {
    fn explained(self) -> Result<T> {
        self.map_err(explain)
    }
}

/// What a Tuta account keeps in the keychain: its persistent session (the
/// access token and the passphrase key wrapped with the session's own key,
/// which only Tuta's session record holds), and the recipients' identity
/// keys seen so far. The password itself isn't kept.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Saved {
    pub user_id: String,
    pub access_token: String,
    /// The wrapped passphrase key, base64.
    pub key: String,
    /// Recipients' identity keys (`TrustDatabase`), JSON.
    pub trust: String,
}
/// Only the user's id: the token and key stay out of logs.
impl std::fmt::Debug for Saved {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Saved")
            .field("user_id", &self.user_id)
            .finish_non_exhaustive()
    }
}
impl Saved {
    fn session(&self) -> Option<PersistedSession> {
        if self.user_id.is_empty() || self.access_token.is_empty() {
            return None;
        }
        Some(PersistedSession {
            access_token: self.access_token.clone(),
            user_id: self.user_id.clone(),
            encrypted_passphrase_key: safe_email_bridge::encoding::b64_decode(&self.key).ok()?,
        })
    }
    fn trust_database(&self) -> TrustDatabase {
        serde_json::from_str(&self.trust).unwrap_or_default()
    }
}

/// What a Tuta sign-in needs next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Next {
    /// A second factor: the code from an authenticator app (`code`), a
    /// security key (`key`), or, whatever the account has, the sign-in
    /// approved in Tuta on another device.
    SecondFactor { code: bool, key: bool },
    /// Nothing more.
    Ready,
}

/// How long a sign-in waits to be approved on another device.
const APPROVAL_WAIT: std::time::Duration = std::time::Duration::from_secs(5 * 60);
/// The longest one ask of whether it was approved is waited on (Tuta holds
/// the request open until something changes).
const APPROVAL_POLL: std::time::Duration = std::time::Duration::from_secs(70);

/// A finished sign-in.
pub struct SignedIn {
    pub saved: Saved,
    pub name: String,
    /// The mailbox's addresses, the primary one first.
    pub addresses: Vec<String>,
    /// Every address with its state and sender name, and the mail-account
    /// properties, where Tuta gave them.
    pub state: Option<(Vec<addresses::Address>, addresses::Properties)>,
    /// The session, ready for use.
    pub session: Session,
}

/// A Tuta sign-in in progress: the password was accepted (`begin`), and
/// Tuta may still want a second factor. Dropped unfinished, its session is
/// cancelled at Tuta.
pub struct Login {
    pending: Option<auth::PendingSession>,
    password: Zeroizing<String>,
    address: String,
}

impl Login {
    /// Sends the password (as its key's verifier, never the password).
    pub fn begin(address: &str, password: &str) -> Result<Self> {
        anyhow::ensure!(available(), "{}", unavailable());
        let route = crate::sync::proxy::Route::ambient();
        let rest = rest_client(route)?;
        let pending = block_on(auth::login(rest, address, password, &client_name(), true))
            .map_err(explain_sign_in)?;
        Ok(Self {
            pending: Some(pending),
            password: Zeroizing::new(password.to_owned()),
            address: address.to_owned(),
        })
    }
    fn pending(&self) -> Result<&auth::PendingSession> {
        self.pending
            .as_ref()
            .with_context(|| t!("sync-tuta-this-sign-in-has-ended"))
    }
    /// Whether the sign-in can't go on; it has to start again.
    pub fn ended(&self) -> bool {
        self.pending.is_none()
    }
    /// What Tuta needs next. A security key is offered where one is
    /// registered for Tuta's own sites (`webauthn::key_requests`).
    pub fn next(&self) -> Result<Next> {
        let p = self.pending()?;
        if !p.needs_second_factor() {
            return Ok(Next::Ready);
        }
        let code = p
            .challenges
            .iter()
            .any(|c| c.kind == SecondFactorType::Totp as u64);
        let key = webauthn::has_usable_key(&p.challenges, &api_origin());
        Ok(Next::SecondFactor { code, key })
    }
    /// Signs Tuta's challenge with a security key (`method`), as Tuta's web
    /// app would at its own address. Fails with `fido::NeedsPin` where the
    /// key wants its PIN.
    pub fn submit_key(
        &mut self,
        method: crate::sync::fido::Method,
        pin: Option<String>,
        prompt: Arc<Mutex<crate::sync::fido::Prompt>>,
        cancel: &std::sync::atomic::AtomicBool,
    ) -> Result<()> {
        let pending = self
            .pending
            .as_mut()
            .with_context(|| t!("sync-tuta-this-sign-in-has-ended"))?;
        let requests = webauthn::key_requests(&pending.challenges, &api_origin())?;
        block_on(async {
            // Each site's keys in turn, until the key is one of them.
            let mut signed = None;
            let mut last = None;
            for request in requests {
                match crate::sync::fido::assert_for_site(
                    method,
                    request.options,
                    &request.origin,
                    &request.client_data_json,
                    &request.client_data_hash,
                    pin.clone(),
                    prompt.clone(),
                    cancel,
                )
                .await
                {
                    Ok(s) => {
                        signed = Some(s);
                        break;
                    }
                    Err(e)
                        if e.downcast_ref::<crate::sync::fido::NotRegistered>()
                            .is_some() =>
                    {
                        last = Some(e);
                    }
                    Err(e) => return Err(e),
                }
            }
            let signed = match (signed, last) {
                (Some(s), _) => s,
                (None, Some(e)) => return Err(e),
                (None, None) => bail!(t!("sync-tuta-no-security-key-picacho-can-use")),
            };
            let response = auth::WebAuthnResponse {
                key_handle: signed.credential_id,
                client_data: signed.client_data_json,
                authenticator_data: signed.authenticator_data,
                signature: signed.signature,
            };
            pending.submit_webauthn(&response).await.map_err(|e| {
                if matches!(e.status(), Some(400 | 401 | 403 | 404)) {
                    anyhow!(t!("sync-tuta-tuta-didnt-accept-that-security-key"))
                } else {
                    explain(e)
                }
            })
        })?;
        pending.challenges.clear();
        Ok(())
    }
    /// Waits, up to `APPROVAL_WAIT` or until `cancel`, for the sign-in to
    /// be approved in Tuta on a device signed in to the account: Tuta's
    /// apps offer that for every second factor, a security key Picacho
    /// can't reach included. Declined there, the sign-in ends.
    pub fn wait_for_approval(&mut self, cancel: &std::sync::atomic::AtomicBool) -> Result<()> {
        use std::sync::atomic::Ordering;
        let deadline = web_time::Instant::now() + APPROVAL_WAIT;
        let mut failures = 0;
        loop {
            ensure!(
                !cancel.load(Ordering::Relaxed),
                t!("sync-fido-sign-in-cancelled")
            );
            let left = deadline.saturating_duration_since(web_time::Instant::now());
            ensure!(!left.is_zero(), t!("sync-tuta-not-approved-in-time"));
            let pending = self
                .pending
                .as_ref()
                .with_context(|| t!("sync-tuta-this-sign-in-has-ended"))?;
            let asked = block_on(async {
                let stop = async {
                    while !cancel.load(Ordering::Relaxed) {
                        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
                    }
                };
                tokio::select! {
                    r = tokio::time::timeout(left.min(APPROVAL_POLL), pending.poll_second_factor()) => Some(r),
                    () = stop => None,
                }
            });
            match asked {
                None => bail!(t!("sync-fido-sign-in-cancelled")),
                // Asked again: the wait is Tuta's to end.
                Some(Err(_)) => {}
                Some(Ok(Ok(false))) => {
                    if let Some(p) = self.pending.as_mut() {
                        p.challenges.clear();
                    }
                    return Ok(());
                }
                Some(Ok(Ok(true))) => {
                    // Answered at once: not more than once a second.
                    crate::sys::thread::sleep(std::time::Duration::from_secs(1));
                }
                Some(Ok(Err(e))) if matches!(e.status(), Some(401 | 403 | 404 | 410)) => {
                    // Declined on the other device, or the session ended:
                    // nothing left to cancel.
                    drop(self.pending.take());
                    bail!(t!("sync-tuta-the-sign-in-was-declined"));
                }
                Some(Ok(Err(e))) => {
                    failures += 1;
                    if failures > 10 {
                        return Err(explain(e));
                    }
                    crate::sys::thread::sleep(std::time::Duration::from_secs(2));
                }
            }
        }
    }
    /// The code from an authenticator app.
    pub fn submit_code(&mut self, code: &str) -> Result<()> {
        let code: String = code.chars().filter(|c| !c.is_whitespace()).collect();
        ensure!(
            !code.is_empty() && code.chars().all(|c| c.is_ascii_digit()),
            t!("sync-tuta-enter-the-code-from-your")
        );
        let pending = self
            .pending
            .as_mut()
            .with_context(|| t!("sync-tuta-this-sign-in-has-ended"))?;
        block_on(pending.submit_totp(&code)).map_err(|e| {
            if matches!(e.status(), Some(400 | 401 | 403 | 404)) {
                anyhow!(t!("sync-tuta-tuta-didnt-accept-that-code"))
            } else {
                explain(e)
            }
        })?;
        pending.challenges.clear();
        Ok(())
    }
    /// Unlocks the account's keys and opens its mailbox.
    pub fn finish(&mut self) -> Result<SignedIn> {
        ensure!(
            self.next()? == Next::Ready,
            t!("sync-tuta-enter-the-code-from-your")
        );
        let pending = self
            .pending
            .take()
            .with_context(|| t!("sync-tuta-this-sign-in-has-ended"))?;
        let password = self.password.clone();
        let session = block_on(pending.finish(Some(&password))).map_err(explain_sign_in)?;
        let persisted = session
            .persist()
            .with_context(|| t!("sync-tuta-this-sign-in-has-ended"))?;
        let saved = Saved {
            user_id: persisted.user_id.clone(),
            access_token: persisted.access_token.clone(),
            key: safe_email_bridge::encoding::b64(&persisted.encrypted_passphrase_key),
            trust: String::new(),
        };
        let session = Session::install(Arc::new(session), &saved, &self.address)?;
        let mbx = session.mailbox.clone();
        // Signed in without them: the next check or Settings reads them.
        let state = session.account_state().ok();
        Ok(SignedIn {
            saved,
            name: mbx.display_name.trim().to_owned(),
            addresses: mbx.addresses.clone(),
            state,
            session,
        })
    }
}
impl Drop for Login {
    fn drop(&mut self) {
        if let Some(p) = self.pending.take() {
            // Left half done: its session ends at Tuta, in the background.
            runtime().spawn(async move {
                let _ = p.cancel().await;
            });
        }
    }
}

/// Ends a saved session at Tuta (the account is being removed here).
pub fn sign_out(saved: &Saved) {
    let Some(persisted) = saved.session() else {
        return;
    };
    let route = crate::sync::proxy::Route::ambient();
    let Ok(rest) = rest_client(route) else {
        return;
    };
    block_on(async {
        // Resuming needs the session's own record, which is how a session
        // is deleted; a session already gone has nothing to end.
        if let Ok(session) = auth::Session::resume(rest, &persisted).await {
            let _ = session.logout(None).await;
        }
    });
}

/// The library keeps gateway state through this. Picacho keeps the
/// session in the keychain; only the identity keys it learns while
/// sending are taken from here, to be saved with it (`Session::trust`).
#[derive(Default)]
struct Kept {
    trust: Mutex<Option<TrustDatabase>>,
}
impl StateStore for Kept {
    fn load_all(&self) -> safe_email_bridge::Result<Vec<PersistedAccount>> {
        Ok(Vec::new())
    }
    fn save(&self, account: &PersistedAccount) -> safe_email_bridge::Result<()> {
        *self.trust.lock().unwrap() = Some(account.trust.clone());
        Ok(())
    }
    fn delete(&self, _: &str) -> safe_email_bridge::Result<()> {
        Ok(())
    }
    fn load_archive(&self) -> safe_email_bridge::Result<PasswordArchive> {
        Ok(PasswordArchive::default())
    }
    fn save_archive(&self, _: &PasswordArchive) -> safe_email_bridge::Result<()> {
        Ok(())
    }
}

/// A folder or label of the mailbox.
#[derive(Clone, Debug, PartialEq)]
pub struct Folder {
    pub id: IdTuple,
    /// Its full name, with `/` between levels; empty for Tuta's own
    /// folders (Inbox, Sent…), which `kind` names.
    pub path: String,
    pub depth: usize,
    pub kind: Option<MailSetKind>,
    /// Its entries list, which the event channel names.
    pub entries: String,
    /// The mail group of the shared mailbox it is in; `None` in the
    /// account's own. A shared mailbox's folders are listed inside a
    /// folder named after it, its Inbox, Sent… among them as `Custom`.
    pub shared: Option<String>,
    /// One of Tuta's own folders of a shared mailbox (listed as `Custom`):
    /// it can't be renamed or deleted.
    pub system: bool,
}
impl Folder {
    /// A folder (where a mail is) rather than a label (tags on it).
    pub fn exclusive(&self) -> bool {
        self.kind != Some(MailSetKind::Label)
    }
}

/// The longest shared mailbox name listed, in characters.
const MAX_SHARED_NAME: usize = 64;
/// The most shared mailboxes an account lists.
const MAX_SHARED: usize = 64;

/// The name a shared mailbox's folders are listed inside: its sender name,
/// else its first address, without the path separator.
pub(crate) fn shared_name(display_name: &str, addresses: &[String]) -> String {
    let name = display_name.trim();
    let name = if name.is_empty() {
        addresses.first().map(|a| a.trim()).unwrap_or_default()
    } else {
        name
    };
    let name: String = name
        .chars()
        .map(|c| if c == '/' || c.is_control() { '-' } else { c })
        .take(MAX_SHARED_NAME)
        .collect();
    if name.trim().is_empty() {
        "Shared".into()
    } else {
        name.trim().to_owned()
    }
}

/// The English name a shared mailbox's own folder is listed by.
fn system_name(kind: MailSetKind) -> Option<&'static str> {
    Some(match kind {
        MailSetKind::Inbox => "Inbox",
        MailSetKind::Sent => "Sent",
        MailSetKind::Drafts => "Drafts",
        MailSetKind::Trash => "Trash",
        MailSetKind::Spam => "Spam",
        MailSetKind::Archive => "Archive",
        _ => return None,
    })
}

/// The folders and labels of `sets`, each with its path through its
/// parents; inside `shared` (its mail group and the name it is listed
/// by) for a shared mailbox's.
fn folders_of(
    sets: &std::collections::HashMap<String, MailSet>,
    shared: Option<(&str, &str)>,
) -> Vec<Folder> {
    // Bounded: parents that loop can't keep this going.
    const MAX_DEPTH: usize = 32;
    let mut out: Vec<Folder> = sets
        .values()
        .filter_map(|s| {
            let mut parts = vec![s.name.trim().to_owned()];
            let mut parent = s.parent.as_ref();
            while let Some(p) = parent.filter(|_| parts.len() < MAX_DEPTH) {
                let Some(up) = sets.get(&p.element_id) else {
                    break;
                };
                parts.push(up.name.trim().to_owned());
                parent = up.parent.as_ref();
            }
            parts.reverse();
            let system = !matches!(s.kind, Some(MailSetKind::Custom | MailSetKind::Label));
            let Some((group, name)) = shared else {
                return Some(Folder {
                    id: s.id.clone(),
                    path: if system {
                        String::new()
                    } else {
                        parts.join("/")
                    },
                    depth: parts.len() - 1,
                    kind: s.kind,
                    entries: s.entries.clone(),
                    shared: None,
                    system: false,
                });
            };
            // A shared mailbox's own folders are listed by name inside it;
            // its others (All Mail, Scheduled…) aren't.
            let (inner, kind) = if system {
                (system_name(s.kind?)?.to_owned(), Some(MailSetKind::Custom))
            } else {
                (parts.join("/"), s.kind)
            };
            Some(Folder {
                id: s.id.clone(),
                depth: inner.matches('/').count() + 1,
                path: format!("{name}/{inner}"),
                kind,
                entries: s.entries.clone(),
                shared: Some(group.to_owned()),
                system,
            })
        })
        .collect();
    out.sort_by_key(|f| f.path.to_lowercase());
    out
}

/// A signed-in Tuta account with its keys unlocked, held in memory.
pub struct Session {
    /// The signed-in session itself: its passphrase key proves the password
    /// to Tuta for the recovery code and runs scheduled key rotations.
    auth: Arc<auth::Session>,
    ctx: Arc<AccountContext>,
    /// The account's own mailbox.
    mailbox: Arc<MailboxContext>,
    /// The shared mailboxes the user is a member of, each listed inside a
    /// folder of its own (`Folder::shared`).
    shared: Vec<Arc<MailboxContext>>,
    kept: Arc<Kept>,
    /// Whether Tuta's event channel named this client the leader, which
    /// processes new mail (inbox rules, spam); `None` until it said.
    leader: Mutex<Option<bool>>,
    /// The spam classifier trained from the mailbox's training data, and
    /// when (`tuta/inbox.rs`).
    spam: Mutex<Option<inbox::Trained>>,
    /// Whether the plan has scheduled mail, once asked (`tuta/sending.rs`).
    schedules: Mutex<Option<bool>>,
    /// Mails sent lately with their duplicate check (`tuta/sending.rs`).
    sent_keys: Mutex<Vec<(IdTuple, safe_email_bridge::smtp::dedup::DedupKey)>>,
    /// Whether the key rotations Tuta scheduled were looked at since the
    /// session opened (`tuta/security.rs`).
    rotations_checked: std::sync::atomic::AtomicBool,
    /// Addresses whose keys changed since trusted, found while sending or
    /// checking (`tuta/verification.rs`).
    key_changes: Mutex<std::collections::BTreeSet<String>>,
    /// The report-moved-mails setting, once read (`tuta/reports.rs`).
    report_moved: Mutex<Option<reports::ReportMoved>>,
    /// SHA-256 of drafts' attachments at Tuta, by file element id, so a
    /// draft saved again keeps those unchanged (`update_draft`).
    attachment_digests: Mutex<std::collections::HashMap<String, [u8; 32]>>,
}

/// An attachment of a mail: its file id (`list/element`), name, size and type.
pub type AttachmentInfo = (String, String, usize, String);

impl Session {
    /// Resumes a saved session and unlocks its keys. `address` picks the
    /// mailbox when the account has more than one.
    pub fn open(saved: &Saved, address: &str) -> Result<Self> {
        use crate::manage::status::AccessFailure;
        let persisted = saved.session().ok_or_else(|| {
            anyhow!(t!("sync-tuta-tuta-ended-this-session-sign-in"))
                .context(AccessFailure::Authentication)
        })?;
        let rest = rest_client(crate::sync::proxy::Route::ambient())?;
        let session = block_on(auth::Session::resume(rest, &persisted)).explained()?;
        Self::install(Arc::new(session), saved, address)
    }
    fn install(session: Arc<auth::Session>, saved: &Saved, address: &str) -> Result<Self> {
        let entities = EntityClient::new(session.keys().clone());
        entities.set_aead(session.entities().aead());
        let settings = GatewaySettings {
            system_sender_address: Some(system_sender()),
            import_wait: IMPORT_WAIT,
            ..Default::default()
        };
        let persisted = PersistedAccount {
            user_id: session.user_id().to_owned(),
            primary_email: address.to_owned(),
            trust: saved.trust_database(),
            ..Default::default()
        };
        let kept = Arc::new(Kept::default());
        let ctx = AccountContext::new(entities, Arc::new(settings), kept.clone(), persisted);
        block_on(ctx.load_mailboxes()).explained()?;
        let mailboxes = ctx.mailboxes();
        let mailbox = mailboxes
            .iter()
            .find(|m| m.owns(address))
            .or_else(|| mailboxes.first())
            .cloned()
            .with_context(|| t!("sync-tuta-this-tuta-account-has-no"))?;
        let shared = mailboxes
            .iter()
            .filter(|m| m.mail_group != mailbox.mail_group)
            .take(MAX_SHARED)
            .cloned()
            .collect();
        Ok(Self {
            auth: session,
            ctx,
            mailbox,
            shared,
            kept,
            leader: Mutex::new(None),
            spam: Mutex::new(None),
            schedules: Mutex::new(None),
            sent_keys: Mutex::new(Vec::new()),
            rotations_checked: Default::default(),
            key_changes: Default::default(),
            report_moved: Mutex::new(None),
            attachment_digests: Default::default(),
        })
    }
    /// The shared mailboxes: the name each is listed by, and its addresses.
    pub fn shared_mailboxes(&self) -> Vec<(String, Vec<String>)> {
        self.shared
            .iter()
            .map(|m| (self.shared_listed_name(m), m.addresses.clone()))
            .collect()
    }
    /// The name a shared mailbox's folders are listed inside, kept apart
    /// from a top-level folder of the account's own of that name.
    pub(super) fn shared_listed_name(&self, m: &MailboxContext) -> String {
        let name = shared_name(&m.display_name, &m.addresses);
        let taken = self.mailbox.sets().values().any(|s| {
            s.parent.is_none()
                && matches!(s.kind, Some(MailSetKind::Custom | MailSetKind::Label))
                && s.name.trim().eq_ignore_ascii_case(&name)
        });
        if taken {
            format!("{name} (shared)")
        } else {
            name
        }
    }
    /// The mailbox a folder of the account is in.
    fn mailbox_with(&self, element_id: &str) -> Option<&Arc<MailboxContext>> {
        std::iter::once(&self.mailbox)
            .chain(self.shared.iter())
            .find(|m| m.set(element_id).is_some())
    }
    /// The mailbox an address of the account belongs to.
    fn mailbox_of(&self, address: &str) -> Option<&Arc<MailboxContext>> {
        std::iter::once(&self.mailbox)
            .chain(self.shared.iter())
            .find(|m| m.owns(address))
    }
    /// The identity keys learned since the last call, to save (JSON).
    pub fn trust(&self) -> Option<String> {
        let db = self.kept.trust.lock().unwrap().take()?;
        serde_json::to_string(&db).ok()
    }
    /// The folders and labels of the account's mailbox, then of each
    /// shared mailbox, as last read.
    pub fn folders(&self) -> Vec<Folder> {
        let mut out = folders_of(&self.mailbox.sets(), None);
        for m in &self.shared {
            let name = self.shared_listed_name(m);
            out.extend(folders_of(&m.sets(), Some((&m.mail_group, &name))));
        }
        out
    }
    /// Reads the folders and labels again, the shared mailboxes' too (one
    /// that can't be read keeps what it had).
    pub fn reload_folders(&self) -> Result<()> {
        let sets = block_on(self.ctx.mail().mail_sets(&self.mailbox.mailbox)).explained()?;
        self.mailbox
            .replace_sets(sets, &self.ctx.settings.recovery_mailbox)
            .explained()?;
        for m in &self.shared {
            if let Ok(sets) = block_on(self.ctx.mail().mail_sets(&m.mailbox)) {
                let _ = m.replace_sets(sets, &self.ctx.settings.recovery_mailbox);
            }
        }
        Ok(())
    }
    fn set(&self, id: &IdTuple) -> Result<MailSet> {
        self.mailbox_with(&id.element_id)
            .and_then(|m| m.set(&id.element_id))
            .with_context(|| t!("sync-tuta-that-folder-no-longer-exists"))
    }
    /// One page of a folder's mails, newest first, after the entry `before`;
    /// each with its entry id, to continue from.
    pub fn list(
        &self,
        folder: &IdTuple,
        before: Option<&str>,
        size: usize,
    ) -> Result<Vec<(String, TutaMail)>> {
        let set = self.set(folder)?;
        let listed = block_on(self.ctx.mail().folder_mails(&set, size, before)).explained()?;
        Ok(listed.into_iter().map(|(entry, m, _)| (entry, m)).collect())
    }
    /// A folder's mails, newest first, up to `most`, with those older than
    /// `since` (seconds) left out and the listing stopped there. Returns
    /// them and whether the whole folder (back to `since`) was listed.
    pub fn list_all(
        &self,
        folder: &IdTuple,
        most: usize,
        since: Option<i64>,
    ) -> Result<(Vec<TutaMail>, bool)> {
        let mut out = Vec::new();
        let mut before: Option<String> = None;
        for _ in 0..MAX_PAGES {
            let page = self.list(folder, before.as_deref(), PAGE)?;
            let last = page.len() < PAGE;
            before = page.last().map(|(entry, _)| entry.clone());
            for (_, m) in page {
                if since.is_some_and(|since| m.received_ms / 1000 < since) {
                    return Ok((out, true));
                }
                out.push(m);
            }
            if last {
                return Ok((out, true));
            }
            if out.len() >= most {
                break;
            }
        }
        let complete = out.len() < most;
        out.truncate(most);
        Ok((out, complete))
    }
    /// The current state of these mails; ones that are gone are left out.
    pub fn mails(&self, ids: &[IdTuple]) -> Result<Vec<TutaMail>> {
        let mut out = Vec::with_capacity(ids.len());
        for chunk in ids.chunks(safe_email_bridge::rest::MAX_BATCH) {
            let loaded = block_on(self.ctx.mail().mails(chunk)).explained()?;
            out.extend(loaded.into_iter().map(|(m, _)| m));
        }
        Ok(out)
    }
    /// A mail as standard MIME (RFC 5322), decrypted, attachments included.
    /// A mail that won't decrypt is a note saying so.
    pub fn literal(&self, id: &IdTuple) -> Result<Vec<u8>> {
        block_on(self.literal_async(id, false)).map(|(raw, _)| raw)
    }
    /// `literal`, with TutaCrypt's check of who sent it: Tuta's where its
    /// sorting stored one, else (`check`) worked out here.
    pub fn literal_checked(
        &self,
        id: &IdTuple,
        check: bool,
    ) -> Result<(Vec<u8>, verification::SenderStatus)> {
        block_on(self.literal_async(id, check))
    }
    /// Several mails as `literal` gives each, asked for at once: each its
    /// own result, in order.
    pub fn literals(&self, ids: &[IdTuple]) -> Vec<Result<Vec<u8>>> {
        block_on(futures::future::join_all(ids.iter().map(|id| async {
            self.literal_async(id, false).await.map(|(raw, _)| raw)
        })))
    }
    async fn literal_async(
        &self,
        id: &IdTuple,
        check: bool,
    ) -> Result<(Vec<u8>, verification::SenderStatus)> {
        let client = self.ctx.mail();
        let (mail, keys) = client.mail(id).await.map_err(gone)?;
        let (literal, _) = safe_email_bridge::literal::fetch_literal(&client, &mail, &keys, None)
            .await
            .explained()?;
        let sender = self.sender_status(&client, &mail, &keys, check).await;
        Ok((literal, sender))
    }
    /// A mail's text alone, as MIME, and its attachments, each downloaded
    /// by itself when saved (`attachment`).
    pub fn text_only(&self, id: &IdTuple) -> Result<(Vec<u8>, Vec<AttachmentInfo>)> {
        block_on(self.text_only_async(id))
    }
    /// Several mails as `text_only` gives each, asked for at once: each
    /// its own result, in order.
    pub fn texts_only(&self, ids: &[IdTuple]) -> Vec<Result<(Vec<u8>, Vec<AttachmentInfo>)>> {
        block_on(futures::future::join_all(
            ids.iter().map(|id| self.text_only_async(id)),
        ))
    }
    async fn text_only_async(&self, id: &IdTuple) -> Result<(Vec<u8>, Vec<AttachmentInfo>)> {
        let client = self.ctx.mail();
        let (mail, keys) = client.mail(id).await.map_err(gone)?;
        if mail.decryption_errors {
            return Ok((
                safe_email_bridge::literal::placeholder_literal(
                    &mail,
                    "the mail could not be decrypted",
                    None,
                ),
                Vec::new(),
            ));
        }
        let details = client.mail_details(&mail, &keys).await.explained()?;
        let attachments = client
            .attachments(&mail, &keys)
            .await
            .explained()?
            .into_iter()
            .map(|a| {
                (
                    file_id(&a.id),
                    a.name,
                    usize::try_from(a.size).unwrap_or(usize::MAX),
                    a.mime_type
                        .unwrap_or_else(|| "application/octet-stream".into()),
                )
            })
            .collect();
        let literal = safe_email_bridge::literal::build_literal(&mail, &details, Vec::new(), None);
        Ok((literal, attachments))
    }
    /// One attachment of a mail, decrypted; `file` is its `list/element` id.
    pub fn attachment(&self, id: &IdTuple, file: &str) -> Result<Vec<u8>> {
        block_on(async {
            let client = self.ctx.mail();
            let (mail, keys) = client.mail(id).await.map_err(gone)?;
            let attachment = client
                .attachments(&mail, &keys)
                .await
                .explained()?
                .into_iter()
                .find(|a| file_id(&a.id) == file)
                .with_context(|| t!("sync-tuta-that-attachment-is-no-longer"))?;
            client.download_attachment(&attachment).await.explained()
        })
    }
    pub fn mark_read(&self, ids: &[IdTuple], read: bool) -> Result<()> {
        block_on(self.ctx.mail().set_unread(ids, !read)).explained()
    }
    /// Records that mails were answered and/or forwarded, keeping what
    /// each was already.
    pub fn set_reply_type(
        &self,
        mails: &[TutaMail],
        answered: bool,
        forwarded: bool,
    ) -> Result<()> {
        block_on(async {
            for m in mails {
                let was_answered = m.reply_type & 1 != 0;
                let was_forwarded = m.reply_type & 2 != 0;
                if (was_answered || !answered) && (was_forwarded || !forwarded) {
                    continue;
                }
                self.ctx
                    .mail()
                    .set_reply_type(&m.id, was_answered || answered, was_forwarded || forwarded)
                    .await?;
            }
            Ok(())
        })
        .explained()
    }
    /// Moves mails to one of Tuta's own folders.
    pub fn move_to_kind(&self, kind: MailSetKind, ids: &[IdTuple]) -> Result<()> {
        block_on(self.ctx.mail().move_to_kind(kind, ids)).explained()
    }
    /// Moves mails to a folder.
    pub fn move_to(&self, folder: &IdTuple, ids: &[IdTuple]) -> Result<()> {
        block_on(self.ctx.mail().move_mails(folder, ids, None)).explained()
    }
    pub fn label(&self, label: &IdTuple, ids: &[IdTuple], add: bool) -> Result<()> {
        let one = std::slice::from_ref(label);
        let (added, removed): (&[IdTuple], &[IdTuple]) = if add { (one, &[]) } else { (&[], one) };
        block_on(self.ctx.mail().apply_labels(ids, added, removed)).explained()
    }
    /// Deletes mails for good.
    pub fn delete(&self, ids: &[IdTuple]) -> Result<()> {
        block_on(self.ctx.mail().delete_mails(ids, None)).explained()
    }
    /// Makes a folder (in `parent`, or at the top); returns its id. Inside
    /// a shared mailbox's folder it is made in that mailbox.
    pub fn create_folder(&self, name: &str, parent: Option<&IdTuple>) -> Result<IdTuple> {
        let mailbox = match parent {
            Some(p) => self
                .mailbox_with(&p.element_id)
                .with_context(|| t!("sync-tuta-that-folder-no-longer-exists"))?,
            None => &self.mailbox,
        };
        // A shared mailbox's own folder (its Inbox…) holds no folders
        // here: they go at the shared mailbox's top.
        let parent = parent.filter(|p| {
            mailbox
                .set(&p.element_id)
                .is_some_and(|s| s.kind == Some(MailSetKind::Custom))
        });
        block_on(
            self.ctx
                .mail()
                .create_folder(&mailbox.mail_group, name, parent),
        )
        .explained()
    }
    /// Makes a label in the mailbox of mail group `group` (the account's
    /// own where `None`, or a shared one); returns its id.
    pub fn create_label_in(&self, group: Option<&str>, name: &str) -> Result<IdTuple> {
        let mailbox = match group {
            None => &self.mailbox,
            Some(g) => self
                .shared
                .iter()
                .find(|m| m.mail_group == g)
                .with_context(|| t!("sync-tuta-that-folder-no-longer-exists"))?,
        };
        block_on(
            self.ctx
                .mail()
                .create_label(&mailbox.mail_group, name, None, None),
        )
        .explained()
    }
    /// Makes a label; returns its id.
    pub fn create_label(&self, name: &str) -> Result<IdTuple> {
        block_on(
            self.ctx
                .mail()
                .create_label(&self.mailbox.mail_group, name, None, None),
        )
        .explained()
    }
    pub fn rename(&self, folder: &IdTuple, name: &str) -> Result<()> {
        ensure!(
            !self.is_shared_system(folder),
            t!("sync-tuta-shared-folder-fixed")
        );
        // A label's name changes through the label service, with its colour.
        if self.set(folder)?.kind == Some(MailSetKind::Label) {
            return self.update_label(folder, Some(name), None);
        }
        block_on(async {
            let client = self.ctx.mail();
            let model = client
                .entities
                .models()
                .require(&mail_namespace(), MAIL_SET_TYPE)?
                .clone();
            let wire = client
                .entities
                .rest()
                .load(&model, Some(&folder.list_id), &folder.element_id)
                .await?;
            client.rename_mail_set(&wire, name).await
        })
        .explained()
    }
    /// Whether `folder` is one of Tuta's own folders of a shared mailbox.
    fn is_shared_system(&self, folder: &IdTuple) -> bool {
        self.shared.iter().any(|m| {
            m.set(&folder.element_id)
                .is_some_and(|s| !matches!(s.kind, Some(MailSetKind::Custom | MailSetKind::Label)))
        })
    }
    pub fn delete_folder(&self, folder: &Folder) -> Result<()> {
        ensure!(
            !folder.system && !self.is_shared_system(&folder.id),
            t!("sync-tuta-shared-folder-fixed")
        );
        if folder.exclusive() {
            block_on(
                self.ctx
                    .mail()
                    .delete_folders(std::slice::from_ref(&folder.id)),
            )
            .explained()
        } else {
            block_on(self.ctx.mail().delete_label(&folder.id)).explained()
        }
    }
    /// One of Tuta's own folders, by kind.
    pub fn folder_of_kind(&self, kind: MailSetKind) -> Result<IdTuple> {
        self.mailbox
            .set_of_kind(kind)
            .map(|s| s.id)
            .with_context(|| t!("sync-tuta-that-folder-no-longer-exists"))
    }
    /// Something that changes when new mail arrives: the inbox's newest
    /// entry. One small request.
    pub fn inbox_signature(&self) -> Result<String> {
        let inbox = self.folder_of_kind(MailSetKind::Inbox)?;
        Ok(self
            .list(&inbox, None, 1)?
            .into_iter()
            .next()
            .map(|(entry, m)| format!("{entry}:{}", m.unread))
            .unwrap_or_default())
    }
    /// The newest `most` mails of a conversation (by its conversation
    /// list), oldest first.
    pub fn conversation(&self, list: &str, most: usize) -> Result<Vec<TutaMail>> {
        block_on(async {
            let client = self.ctx.mail();
            let mut entries = client.conversation_entries(list).await?;
            // In the order they were added: only the newest are decrypted.
            entries.drain(..entries.len().saturating_sub(most));
            let mails = client.conversation_mails(&entries).await?;
            Ok(mails.into_iter().map(|(m, _)| m).collect())
        })
        .explained()
    }
    /// Saves a draft written here (a whole MIME message) as a new draft at
    /// Tuta. Returns its id.
    pub fn save_draft(&self, raw: &[u8]) -> Result<IdTuple> {
        let (mailbox, content, conversation, previous) = self.draft_parts(raw)?;
        block_on(self.ctx.mail().create_draft(
            &mailbox.mail_group,
            &content,
            conversation,
            previous.as_deref(),
        ))
        .explained()
    }
    /// Writes a draft written here over Tuta's draft `id`, which keeps its
    /// id, conversation and session key (`draftservice` PUT); attachments
    /// it has already (same name, size and content) stay, the rest are
    /// removed and the message's new ones uploaded. A draft that moved to
    /// another mailbox's address, or that Tuta no longer has, is saved as
    /// a new one, and the old one deleted. Returns the draft's id now.
    pub fn update_draft(&self, id: &IdTuple, raw: &[u8]) -> Result<IdTuple> {
        let (mailbox, mut content, _, _) = self.draft_parts(raw)?;
        let client = self.ctx.mail();
        let updated = block_on(async {
            let model = client
                .entities
                .models()
                .require(&mail_namespace(), MAIL_TYPE)?
                .clone();
            let wire = match client
                .entities
                .rest()
                .load(&model, Some(&id.list_id), &id.element_id)
                .await
            {
                Ok(wire) => wire,
                Err(e) if matches!(e.status(), Some(404 | 410)) => return Ok(false),
                Err(e) => return Err(e),
            };
            let (mail, keys) = client.decrypt_mail(&wire).await?;
            if mail.owner_group.as_deref() != Some(mailbox.mail_group.as_str())
                || mail.attachments.len() > MAX_DRAFT_ATTACHMENTS
            {
                return Ok(false);
            }
            // Attachments the draft has already stay at Tuta, not uploaded
            // again; only those added or changed go.
            let existing = if mail.attachments.is_empty() {
                Vec::new()
            } else {
                client.attachments(&mail, &keys).await?
            };
            let mut kept = Vec::new();
            for (e, a) in pair_attachments(&existing, &content.added_attachments) {
                let have = existing[e].id.element_id.clone();
                let known = self.attachment_digests.lock().unwrap().get(&have).copied();
                let digest = match known {
                    Some(d) => Some(d),
                    None if existing[e].size <= MAX_COMPARED as u64 => {
                        match client.download_attachment(&existing[e]).await {
                            Ok(data) => Some(digest_of(&data)),
                            Err(_) => None,
                        }
                    }
                    None => None,
                };
                if digest == Some(digest_of(&content.added_attachments[a].data)) {
                    kept.push((e, a));
                }
            }
            content.removed_attachments = existing
                .iter()
                .enumerate()
                .filter(|(i, _)| !kept.iter().any(|(e, _)| e == i))
                .map(|(_, x)| x.id.clone())
                .chain(
                    // Listed on the mail, but unreadable as files.
                    mail.attachments
                        .iter()
                        .filter(|id| !existing.iter().any(|x| x.id == **id))
                        .cloned(),
                )
                .collect();
            let mut added_at: Vec<usize> = kept.iter().map(|(_, a)| *a).collect();
            added_at.sort_unstable_by(|a, b| b.cmp(a));
            for a in added_at {
                content.added_attachments.remove(a);
            }
            let uploaded: Vec<(String, usize, [u8; 32])> = content
                .added_attachments
                .iter()
                .map(|a| (a.name.clone(), a.data.len(), digest_of(&a.data)))
                .collect();
            let kept_ids: Vec<String> = kept
                .iter()
                .map(|(e, _)| existing[*e].id.element_id.clone())
                .collect();
            client.update_draft(&wire, &content).await?;
            drop(content);
            // The new files' digests, so the next save keeps them unread.
            if !uploaded.is_empty()
                && let Ok((mail, keys)) = client.mail(id).await
                && let Ok(now) = client.attachments(&mail, &keys).await
            {
                let mut digests = self.attachment_digests.lock().unwrap();
                if digests.len() + now.len() > MAX_DIGESTS {
                    digests.clear();
                }
                let mut left = uploaded;
                for f in now.iter().filter(|f| !kept_ids.contains(&f.id.element_id)) {
                    if let Some(i) = left
                        .iter()
                        .position(|(n, len, _)| *n == f.name && *len as u64 == f.size)
                    {
                        let (_, _, d) = left.remove(i);
                        digests.insert(f.id.element_id.clone(), d);
                    }
                }
            }
            Ok(true)
        })
        .explained()?;
        if updated {
            return Ok(id.clone());
        }
        let new = self.save_draft(raw)?;
        // Gone already, or another mailbox's: either way not kept twice.
        let _ = self.delete(std::slice::from_ref(id));
        Ok(new)
    }
    /// A whole MIME draft as Tuta's draft content, with the mailbox its
    /// sender is an address of and the conversation it continues.
    #[allow(clippy::type_complexity)]
    fn draft_parts(
        &self,
        raw: &[u8],
    ) -> Result<(
        &Arc<MailboxContext>,
        safe_email_bridge::mail::send::DraftContent,
        safe_email_bridge::mail::send::ConversationType,
        Option<String>,
    )> {
        let m = safe_email_bridge::smtp::parse::parse_message(raw, true).explained()?;
        // A draft from a shared mailbox's address is that mailbox's.
        let mailbox = m
            .from
            .as_ref()
            .and_then(|f| self.mailbox_of(&f.address))
            .unwrap_or(&self.mailbox);
        let primary = mailbox.addresses.first().cloned().unwrap_or_default();
        let (content, conversation, previous) = pipeline::draft_content(mailbox, &m, &primary)
            .map_err(|_| {
                anyhow!(t!(
                    "sync-tuta-isnt-one-of-this-tuta",
                    from = m
                        .from
                        .as_ref()
                        .map(|f| f.address.as_str())
                        .unwrap_or_default()
                ))
            })?;
        let conversation = if previous.is_some() {
            conversation
        } else {
            safe_email_bridge::mail::send::ConversationType::New
        };
        Ok((mailbox, content, conversation, previous))
    }
    /// Adds a finished message to a folder (Sent, say) without sending it.
    /// Tuta files it on its own time: the new mail's id when it did so
    /// within `IMPORT_WAIT`, else `None` (it arrives with a later sync).
    pub fn import(&self, raw: &[u8], folder: &IdTuple, sent: bool) -> Result<Option<IdTuple>> {
        self.import_as(raw, folder, sent, false, 0)
    }
    /// `import`, the mail unread or not and with its reply type (1
    /// answered, 2 forwarded, 3 both).
    pub fn import_as(
        &self,
        raw: &[u8],
        folder: &IdTuple,
        sent: bool,
        unread: bool,
        reply_type: u64,
    ) -> Result<Option<IdTuple>> {
        let folder = self.set(folder)?;
        let mut root = safe_email_bridge::mime::Part::parse(raw)
            .with_context(|| t!("sync-tuta-the-message-couldnt-be-read"))?;
        safe_email_bridge::smtp::parse::ensure_text_part(&mut root);
        let parsed =
            safe_email_bridge::smtp::parse::parse_message(&root.to_bytes(), true).explained()?;
        let received = parsed
            .root
            .header
            .get("Date")
            .and_then(|d| safe_email_bridge::mime::parse_date(&d))
            .map(|d| d.timestamp_millis())
            .unwrap_or_else(|| chrono::Utc::now().timestamp_millis());
        let state = if sent {
            MailState::Sent
        } else {
            MailState::Received
        };
        let message = ImportMessage::new(parsed, state, unread, reply_type & 3, received);
        let group = self
            .mailbox_with(&folder.id.element_id)
            .map_or(&self.mailbox.mail_group, |m| &m.mail_group);
        block_on(
            Importer::new(&self.ctx.entities, &self.ctx.blobs).import_one(
                group,
                &folder.id,
                &folder.name,
                &[],
                &message,
                IMPORT_WAIT,
            ),
        )
        .explained()
    }
    /// The Message-ID Tuta sent mail `sent` with (it writes its own), from
    /// its conversation entry; empty where that has none yet.
    pub fn sent_message_id(&self, sent: &IdTuple) -> Result<String> {
        block_on(async {
            let client = self.ctx.mail();
            let (mail, _) = client.mail(sent).await?;
            let entries = client.conversation(&mail).await?;
            Ok(entries
                .into_iter()
                .find(|e| e.mail.as_ref() == Some(sent))
                .map(|e| e.message_id.trim().to_owned())
                .unwrap_or_default())
        })
        .explained()
    }
}

// Contacts: the user's contact list, as vCards.
impl Session {
    fn contact_client(&self) -> safe_email_bridge::contacts::book::ContactClient<'_> {
        safe_email_bridge::contacts::book::ContactClient::new(&self.ctx.entities)
    }
    /// Every contact.
    pub fn contacts(&self) -> Result<Vec<crate::sync::carddav::Card>> {
        let stored = block_on(self.contact_client().contacts()).explained()?;
        Ok(stored.iter().map(card_of).collect())
    }
    /// Adds a contact, or changes one read from Tuta; returns it as saved.
    pub fn save_contact(
        &self,
        card: &crate::sync::carddav::Card,
    ) -> Result<crate::sync::carddav::Card> {
        let vcard = crate::sync::carddav::write_vcard(card);
        let contact = safe_email_bridge::contacts::parse_vcards(&vcard)
            .into_iter()
            .next()
            .with_context(|| t!("sync-tuta-the-contact-couldnt-be-read"))?;
        let client = self.contact_client();
        let id = match card.href.strip_prefix("tuta:").and_then(parse_key) {
            Some(id) => {
                block_on(async {
                    let all = client.contacts().await?;
                    let stored = all
                        .iter()
                        .find(|c| c.id == id)
                        .ok_or_else(|| safe_email_bridge::Error::NotFound("contact".into()))?;
                    client.update(stored, &contact).await
                })
                .map_err(gone)?;
                id
            }
            None => block_on(client.create(std::slice::from_ref(&contact)))
                .explained()?
                .pop()
                .with_context(|| t!("sync-tuta-the-contact-couldnt-be-read"))?,
        };
        let stored = safe_email_bridge::contacts::book::StoredContact {
            id,
            contact,
            wire: Default::default(),
        };
        Ok(card_of(&stored))
    }
    pub fn delete_contact(&self, card: &crate::sync::carddav::Card) -> Result<()> {
        let Some(id) = card.href.strip_prefix("tuta:").and_then(parse_key) else {
            return Ok(());
        };
        match block_on(self.contact_client().delete(&[id])) {
            Err(e) if matches!(e.status(), Some(404 | 410)) => Ok(()),
            other => other.explained(),
        }
    }
}

/// What one batch of Tuta's events changed in mail: the folders mails
/// arrived in or left (by their entries list), mails changed or deleted,
/// and whether folders and labels changed.
#[derive(Clone, Debug, Default)]
pub struct Heard {
    pub entry_lists: Vec<String>,
    pub mails: Vec<IdTuple>,
    pub sets_changed: bool,
    /// Calendar events or contacts changed (by anyone, here included).
    pub calendars: bool,
    pub contacts: bool,
    /// Templates or knowledge base entries changed.
    pub templates: bool,
    /// This client was named the leader, which processes new mail.
    pub lead: bool,
}

/// The types whose changes mean calendars or contacts changed: calendar
/// events ({M}#933), invitations to share a calendar received (sys#1602)
/// and contacts ({M}#64), whose birthdays are a calendar; contact list
/// entries ({M}#1325); templates ({M}#1158) and knowledge base entries
/// ({M}#1171).
const EVENT_TYPE: u64 = 933;
const RECEIVED_INVITATION_TYPE: u64 = 1602;
/// The user (sys#84), whose memberships are the groups they're in.
const USER_TYPE: u64 = 84;
const CONTACT_TYPE: u64 = 64;
const CONTACT_LIST_ENTRY_TYPE: u64 = 1325;
const TEMPLATE_TYPES: [u64; 2] = [1158, 1171];

/// Whether `batch` changes user `user` (sys#84), whose memberships may then
/// have changed.
fn user_changed(batch: &safe_email_bridge::events::EventBatch, user: &str) -> bool {
    batch
        .of_type("sys", USER_TYPE)
        .any(|u| u.instance_id == user)
}

/// How long the event channel waits between checks that it should stop.
const STOP_CHECK: std::time::Duration = std::time::Duration::from_millis(500);

// Tuta's event channel (§9): its pushes, as they come.
impl Session {
    /// Follows the event channel until `stop` (then `Ok`) or until it
    /// closes or fails (`Err`; the caller reconnects). `state` carries the
    /// last batch of each group across reconnections, so those missed
    /// meanwhile come first. Each batch's mail changes go to `heard`. When
    /// the user's groups change (a calendar shared with them accepted, left
    /// or taken away, here or elsewhere), it connects again for the groups
    /// they have now.
    pub fn follow_events(
        &self,
        state: &mut safe_email_bridge::events::SyncState,
        stop: &std::sync::atomic::AtomicBool,
        heard: &mut dyn FnMut(Heard),
    ) -> Result<()> {
        use safe_email_bridge::events::{self, EventConnection, EventMessage};
        use std::sync::atomic::Ordering;
        let rest = self.ctx.entities.rest().clone();
        let namespace = mail_namespace();
        block_on(async {
            let now = rest.clock().now_ms();
            if state.is_out_of_sync(now) {
                *state = Default::default();
            }
            let keys = self.ctx.entities.keys();
            let groups_now = || {
                let mut groups: Vec<String> =
                    keys.memberships().into_iter().map(|m| m.group).collect();
                groups.push(keys.user_group_id().to_owned());
                groups.sort();
                groups
            };
            'connect: loop {
                let groups = groups_now();
                // A group left (a shared calendar) isn't asked for again.
                state.last_batch_ids.retain(|g, _| groups.contains(g));
                state.initialise_groups(&groups, rest.clock().now_ms());
                let origin = rest.config().api_origin.clone();
                let token = rest.access_token().unwrap_or_default();
                let url = events::event_url(
                    rest.config(),
                    &events::ConnectParams {
                        event_origin: &origin,
                        sys_version: rest.models().version("sys").unwrap_or(0),
                        mail_version: rest.models().version(&namespace).unwrap_or(0),
                        user_id: keys.user_id(),
                        access_token: &token,
                        last_phishing_markers_id: None,
                        sync: state,
                    },
                );
                let mut conn = EventConnection::connect_with(rest.transport(), &url)
                    .await
                    .explained()?;
                loop {
                    if stop.load(Ordering::Acquire) {
                        let _ = conn.close().await;
                        return Ok(());
                    }
                    if groups_now() != groups {
                        let _ = conn.close().await;
                        continue 'connect;
                    }
                    let next = match tokio::time::timeout(STOP_CHECK, conn.next()).await {
                        Err(_) => continue,
                        Ok(next) => next.explained()?,
                    };
                    match next {
                        Some((EventMessage::EntityUpdate(batch), hash)) => {
                            if let Some(h) = hash {
                                rest.note_schema_hash(&h);
                            }
                            state.record(&batch, rest.clock().now_ms());
                            let calendars = batch.of_type(&namespace, EVENT_TYPE).next().is_some()
                                || batch
                                    .of_type("sys", RECEIVED_INVITATION_TYPE)
                                    .next()
                                    .is_some();
                            let contacts = [CONTACT_TYPE, CONTACT_LIST_ENTRY_TYPE]
                                .iter()
                                .any(|t| batch.of_type(&namespace, *t).next().is_some());
                            let calendars = calendars
                                || batch.of_type(&namespace, CONTACT_TYPE).next().is_some();
                            // Invitations to template groups are read with them.
                            let templates = TEMPLATE_TYPES
                                .iter()
                                .any(|t| batch.of_type(&namespace, *t).next().is_some())
                                || batch
                                    .of_type("sys", RECEIVED_INVITATION_TYPE)
                                    .next()
                                    .is_some();
                            // The user changed: their groups may have (a calendar
                            // shared with them taken away by its owner, or one
                            // accepted in another app). Read again, a change
                            // reads what groups hold again and reconnects for
                            // the groups they have now.
                            let groups_changed = user_changed(&batch, keys.user_id())
                                && keys.refresh_memberships().await.is_ok()
                                && groups_now() != groups;
                            let calendars = calendars || groups_changed;
                            let contacts = contacts || groups_changed;
                            let templates = templates || groups_changed;
                            let c = batch.mail_changes(&namespace);
                            let mut mails = c.changed;
                            mails.extend(c.deleted);
                            let mut entry_lists: Vec<String> = c
                                .entries_added
                                .into_iter()
                                .map(|(list, _, _)| list)
                                .chain(c.entries_removed.into_iter().map(|(list, _)| list))
                                .collect();
                            entry_lists.sort();
                            entry_lists.dedup();
                            if c.sets_changed
                                || calendars
                                || contacts
                                || templates
                                || !mails.is_empty()
                                || !entry_lists.is_empty()
                            {
                                heard(Heard {
                                    entry_lists,
                                    mails,
                                    sets_changed: c.sets_changed,
                                    calendars,
                                    contacts,
                                    templates,
                                    lead: false,
                                });
                            }
                        }
                        Some((EventMessage::LeaderStatus(leader), _)) => {
                            self.set_leader(leader);
                            // Named the leader: mail waiting to be processed is
                            // looked at now, through the inbox's check.
                            if leader {
                                heard(Heard {
                                    lead: true,
                                    ..Heard::default()
                                });
                            }
                        }
                        Some(_) => {}
                        None => {
                            return Err(match conn.close_code() {
                                // 4000 + an HTTP status: 401 means the session ended.
                                Some(4401) => explain(TutaError::Status(
                                    safe_email_bridge::StatusError::new(401),
                                )),
                                code => anyhow::Error::new(crate::sync::retry::Unreachable(
                                    format!("Tuta's event channel closed ({code:?})"),
                                )),
                            });
                        }
                    }
                }
            }
        })
    }
}

/// One of the account's calendars (a calendar group it's a member of).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TutaCalendar {
    pub group: String,
    pub name: String,
    pub writable: bool,
    /// The user's own (not one shared with it).
    pub owned: bool,
    /// The user may share it: their own, or shared with them with the
    /// invite capability.
    pub shares: bool,
}

/// Someone a calendar is shared with: their user, address and access.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    pub user: String,
    pub address: String,
    pub capability: ShareCapability,
}

pub use safe_email_bridge::groups::ShareCapability;

/// A share capability as Tuta numbers it; one Picacho doesn't know reads
/// as read-only, the least it can be.
pub fn capability_of(n: Option<u64>) -> ShareCapability {
    n.and_then(ShareCapability::from_number)
        .unwrap_or(ShareCapability::Read)
}

/// An event as read: its id (the series' where it repeats), version, and
/// the series with its changed occurrences as one iCalendar object.
#[derive(Clone, Debug)]
pub struct TutaEvent {
    pub id: IdTuple,
    pub etag: String,
    pub ics: String,
}

/// What the push relay needs to follow Tuta's notification stream for an
/// account (§17.3): the push identifier, and the stream request's `_body`
/// and `v`, `cv` and `cp` headers, as `push::sse_request` makes them. Opened
/// without a session: the identifier is what lets it in.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Sse {
    pub identifier: String,
    pub body: String,
    pub version: u64,
    pub client: String,
    pub platform: u8,
}

// This device's push identifier, for the push relay (`manage::tuta_push`).
impl Session {
    /// Registers `identifier` as one of the user's push identifiers, for
    /// the notification stream (SSE), named after Picacho in Tuta's list of
    /// them. Returns its id.
    pub fn register_sse(&self, identifier: &str) -> Result<IdTuple> {
        use safe_email_bridge::push::{PushApp, PushServiceType, register_push_identifier};
        let registered = block_on(register_push_identifier(
            &self.ctx.entities,
            PushServiceType::Sse,
            identifier,
            crate::i18n::language(),
            &client_name(),
            PushApp::Mail,
        ))
        .explained()?;
        Ok(registered.id)
    }
    /// Whether the push identifier `id` is still the user's.
    pub fn has_push_identifier(&self, id: &IdTuple) -> Result<bool> {
        let entities = &self.ctx.entities;
        let model = entities
            .models()
            .require("sys", 625)
            .map_err(explain)?
            .clone();
        match block_on(
            entities
                .rest()
                .load(&model, Some(&id.list_id), &id.element_id),
        ) {
            Ok(_) => Ok(true),
            Err(e) if matches!(e.status(), Some(404 | 410)) => Ok(false),
            Err(e) => Err(explain(e)),
        }
    }
    /// Removes the push identifier `id` (already gone is as good).
    pub fn delete_push_identifier(&self, id: &IdTuple) -> Result<()> {
        match block_on(safe_email_bridge::push::delete_push_identifier(
            &self.ctx.entities,
            id,
        )) {
            Err(e) if !matches!(e.status(), Some(404 | 410)) => Err(explain(e)),
            _ => Ok(()),
        }
    }
    /// The notification stream's request for `identifier` and this user.
    pub fn sse(&self, identifier: &str) -> Result<Sse> {
        let rest = self.ctx.entities.rest();
        let user = self.ctx.entities.keys().user_id().to_owned();
        let request =
            safe_email_bridge::push::sse_request(rest, &api_origin(), identifier, &[user])
                .map_err(explain)?;
        let body = request
            .query
            .iter()
            .find(|(name, _)| name == "_body")
            .map(|(_, value)| value.clone())
            .context("the stream's request has no body")?;
        Ok(Sse {
            identifier: identifier.to_owned(),
            body,
            version: request
                .version
                .context("the stream's request has no version")?,
            client: rest.config().client_version.clone(),
            platform: rest.config().platform as u8,
        })
    }
}

// Storage, and calendars' colours in the user's settings.
impl Session {
    /// Storage used and allowed, in bytes, where this user may read them
    /// (the customer's plan and the storage counter); `None` otherwise.
    pub fn quota(&self) -> Result<Option<(u64, u64)>> {
        use safe_email_bridge::manage::{AccountManager, CounterType};
        let entities = &self.ctx.entities;
        let read = block_on(async {
            let billing = safe_email_bridge::billing::BillingClient::new(entities);
            let customer = billing.customer().await?;
            let info = billing.customer_info(&customer).await?;
            let used = AccountManager::new(entities)
                .read_counter(
                    CounterType::UserStorage,
                    &customer.id,
                    entities.keys().user_group_id(),
                )
                .await?;
            Ok::<_, safe_email_bridge::Error>((info, used))
        });
        let (info, used) = match read {
            Ok(read) => read,
            // Not this user's to read (a member of another's customer).
            Err(e) if matches!(e.status(), Some(401 | 403 | 404)) => return Ok(None),
            Err(e) => return Err(explain(e)),
        };
        // Tuta counts storage in decimal gigabytes.
        const GB: u64 = 1_000_000_000;
        let limit = (info.included_storage + info.promotion_storage).saturating_mul(GB);
        let used = used.and_then(|u| u64::try_from(u).ok()).unwrap_or(0);
        Ok((limit > 0).then_some((used, limit)))
    }
    async fn settings_root(
        &self,
    ) -> safe_email_bridge::Result<(
        std::sync::Arc<safe_email_bridge::model::TypeModel>,
        safe_email_bridge::entity::Entity,
    )> {
        let entities = &self.ctx.entities;
        let model = entities.models().require(&mail_namespace(), 972)?.clone();
        let root = entities
            .rest()
            .load_root(entities.keys().user_group_id(), &model)
            .await?;
        Ok((model, root))
    }
    /// Sets a calendar's colour (`#rrggbb`) in the user's settings, where
    /// Tuta's apps read it too.
    pub fn set_calendar_color(&self, group: &str, color: &str) -> Result<()> {
        let hex = color.trim().trim_start_matches('#').to_ascii_lowercase();
        if hex.len() != 6 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
            return Ok(());
        }
        block_on(async {
            let entities = &self.ctx.entities;
            let (model, wire) = self.settings_root().await?;
            let mut root = entities.decrypt(&model, &wire).await?.entity;
            let mut settings = root.aggregates(979);
            match settings
                .iter_mut()
                .find(|g| g.single_ref(970).as_deref() == Some(group))
            {
                Some(g) => {
                    g.set_str(971, hex.as_str());
                }
                None => {
                    let mut g = safe_email_bridge::entity::Entity::new().with(971, hex.as_str());
                    g.set_refs(970, &[group.to_owned()]);
                    settings.push(g);
                }
            }
            root.set_aggregates(979, settings);
            entities.update(&model, &wire, &root).await
        })
        .explained()
    }
}

// Calendars: the calendar groups the user is a member of.
impl Session {
    fn calendar_client(&self) -> safe_email_bridge::calendar::store::CalendarClient<'_> {
        safe_email_bridge::calendar::store::CalendarClient::new(&self.ctx.entities, &self.ctx.blobs)
    }
    /// The account's calendars, named by their group info.
    pub fn calendars(&self) -> Result<Vec<TutaCalendar>> {
        use safe_email_bridge::keys::GroupType;
        let keys = self.ctx.entities.keys();
        block_on(keys.refresh_memberships()).explained()?;
        let model = self
            .ctx
            .entities
            .models()
            .require("sys", 14)
            .explained()?
            .clone();
        let mut out = Vec::new();
        for m in keys
            .memberships()
            .into_iter()
            .filter(|m| m.group_type == Some(GroupType::Calendar))
        {
            let name = match &m.group_info {
                Some(gi) => block_on(self.ctx.entities.load(
                    &model,
                    Some(&gi.list_id),
                    &gi.element_id,
                ))
                .map(|d| d.entity.string(21))
                .unwrap_or_default(),
                None => String::new(),
            };
            // Without a capability: the user's own.
            let capability = m.capability.map(|c| capability_of(Some(c)));
            out.push(TutaCalendar {
                group: m.group.clone(),
                name,
                writable: capability != Some(ShareCapability::Read),
                owned: capability.is_none(),
                shares: matches!(capability, None | Some(ShareCapability::Invite)),
            });
        }
        Ok(out)
    }
    /// Makes a calendar; returns it.
    pub fn create_calendar(&self, name: &str) -> Result<TutaCalendar> {
        let group = block_on(self.calendar_client().create_calendar(name)).explained()?;
        Ok(TutaCalendar {
            group,
            name: name.to_owned(),
            writable: true,
            owned: true,
            shares: true,
        })
    }
    /// Renames a calendar: its group info's name.
    pub fn rename_calendar(&self, group: &str, name: &str) -> Result<()> {
        let keys = self.ctx.entities.keys();
        let info = keys
            .memberships()
            .into_iter()
            .find(|m| m.group == group)
            .and_then(|m| m.group_info)
            .with_context(|| t!("sync-tuta-that-calendar-no-longer-exists"))?;
        block_on(async {
            let entities = &self.ctx.entities;
            let model = entities.models().require("sys", 14)?.clone();
            let wire = entities
                .rest()
                .load(&model, Some(&info.list_id), &info.element_id)
                .await?;
            let mut changed = entities.decrypt(&model, &wire).await?.entity;
            changed.set_str(21, name);
            entities.update(&model, &wire, &changed).await
        })
        .explained()
    }
    pub fn delete_calendar(&self, group: &str) -> Result<()> {
        block_on(self.calendar_client().delete_calendar(group)).explained()
    }
    /// Who else is a member of calendar `group`, with their access. (The
    /// member list and the addresses in it aren't encrypted.)
    pub fn members(&self, group: &str) -> Result<Vec<Member>> {
        // Without a capability: an owner, not someone it's shared with.
        Ok(self
            .group_members(group, Option::is_some)?
            .into_iter()
            .filter_map(|(user, address, capability)| {
                Some(Member {
                    user,
                    address,
                    capability: capability_of(Some(capability?)),
                })
            })
            .collect())
    }
    /// Group `group`'s members but the user whose capability (none for an
    /// owner) `wanted` takes: (user, address, capability). The member list
    /// and the addresses in it aren't encrypted; only those taken have
    /// their address read.
    fn group_members(
        &self,
        group: &str,
        wanted: impl Fn(&Option<u64>) -> bool,
    ) -> Result<Vec<(String, String, Option<u64>)>> {
        /// A group's members read at most, past any real one's.
        const MAX_MEMBERS: usize = 1000;
        let me = self.ctx.entities.keys().user_id().to_owned();
        block_on(async {
            let rest = self.ctx.entities.rest();
            let models = self.ctx.entities.models();
            let group_wire = rest
                .load(&models.require("sys", 5)?.clone(), None, group)
                .await?;
            let Some(list) = group_wire.single_ref(safe_email_bridge::keys::group_attr::MEMBERS)
            else {
                return Ok(Vec::new());
            };
            let member_model = models.require("sys", 216)?.clone();
            let info_model = models.require("sys", 14)?.clone();
            let mut out = Vec::new();
            for m in rest
                .load_all(&member_model, &list)
                .await?
                .iter()
                .take(MAX_MEMBERS)
            {
                let Some(user) = m.single_ref(223).filter(|u| *u != me) else {
                    continue;
                };
                let capability = m.unsigned(1625);
                if !wanted(&capability) {
                    continue;
                }
                let address = match m.single_ref_tuple(221) {
                    Some(info) => rest
                        .load(&info_model, Some(&info.list_id), &info.element_id)
                        .await?
                        .str(22)
                        .unwrap_or_default()
                        .to_owned(),
                    None => String::new(),
                };
                out.push((user, address, capability));
            }
            Ok::<_, safe_email_bridge::Error>(out)
        })
        .explained()
    }
    /// The owners' addresses of each calendar shared with the user (one it
    /// is a member of with a capability): (group, addresses). Tuta has no
    /// free/busy; what their shared calendars hold says when they're busy.
    pub fn calendar_owners(&self) -> Result<Vec<(String, Vec<String>)>> {
        use safe_email_bridge::keys::GroupType;
        /// The most shared calendars asked about.
        const MAX_SHARED_CALENDARS: usize = 64;
        let keys = self.ctx.entities.keys();
        block_on(keys.refresh_memberships()).explained()?;
        let shared: Vec<String> = keys
            .memberships()
            .into_iter()
            .filter(|m| m.group_type == Some(GroupType::Calendar) && m.capability.is_some())
            .map(|m| m.group)
            .take(MAX_SHARED_CALENDARS)
            .collect();
        let mut out = Vec::with_capacity(shared.len());
        for group in shared {
            let owners: Vec<String> = self
                .group_members(&group, Option::is_none)?
                .into_iter()
                .filter(|(_, address, _)| !address.is_empty())
                .map(|(_, address, _)| address)
                .collect();
            if !owners.is_empty() {
                out.push((group, owners));
            }
        }
        Ok(out)
    }
    /// Whether `address` is a Tuta user's, who a calendar can be shared with.
    pub fn is_tuta_user(&self, address: &str) -> Result<bool> {
        Ok(block_on(self.ctx.mail().public_keys(address))
            .explained()?
            .is_some())
    }
    /// Invites `address` to calendar `group` with `capability`: to read
    /// it, change it too, or also share it with others. Someone already a
    /// member is invited again with the new access.
    pub fn share_calendar(
        &self,
        group: &str,
        name: &str,
        address: &str,
        capability: ShareCapability,
    ) -> Result<()> {
        use safe_email_bridge::groups::GroupClient;
        let inviter = if self.mailbox.display_name.trim().is_empty() {
            self.mailbox.addresses.first().cloned().unwrap_or_default()
        } else {
            self.mailbox.display_name.trim().to_owned()
        };
        if let Some(m) = self
            .members(group)?
            .into_iter()
            .find(|m| m.address.eq_ignore_ascii_case(address))
        {
            if m.capability == capability {
                return Ok(());
            }
            self.unshare_calendar(group, &m.user)?;
        }
        let result = block_on(GroupClient::new(&self.ctx.entities).invite(
            group,
            capability,
            name,
            &inviter,
            &[address.to_owned()],
        ))
        .map_err(|e| match e {
            TutaError::Recipients(_) => {
                anyhow!(t!(
                    "sync-tuta-only-shares-with-tuta-users",
                    address = address
                ))
            }
            e => explain(e),
        })?;
        ensure!(
            result.invalid.is_empty(),
            t!("sync-tuta-only-shares-with-tuta-users", address = address)
        );
        Ok(())
    }
    /// Takes member `user` out of calendar `group`.
    pub fn unshare_calendar(&self, group: &str, user: &str) -> Result<()> {
        block_on(
            safe_email_bridge::groups::GroupClient::new(&self.ctx.entities)
                .remove_member(user, group),
        )
        .explained()
    }
    /// A calendar's events between `from` and `to` (seconds; repeating and
    /// long events whenever they are), each series with its changed
    /// occurrences and the user's reminders on them.
    pub fn events(&self, group: &str, from: i64, to: i64) -> Result<Vec<TutaEvent>> {
        use std::collections::BTreeMap;
        let client = self.calendar_client();
        let stored = block_on(async {
            let root = client.root(group).await?;
            let mut stored = client.events(&root, from * 1000, to * 1000).await?;
            stored.retain(|e| !e.decryption_errors);
            self.fill_alarms(&mut stored).await?;
            Ok::<_, TutaError>(stored)
        })
        .explained()?;
        // By UID: the series first, then its changed occurrences.
        let mut by_uid: BTreeMap<String, Vec<&safe_email_bridge::calendar::store::StoredEvent>> =
            BTreeMap::new();
        for e in &stored {
            let uid = e.event.uid.clone().unwrap_or_else(|| mail_key(&e.id));
            by_uid.entry(uid).or_default().push(e);
        }
        let now = chrono::Utc::now().timestamp_millis();
        let mut out = Vec::new();
        for (_, mut group) in by_uid {
            group.sort_by_key(|e| e.event.recurrence_id.is_some());
            let events: Vec<_> = group.iter().map(|e| e.event.clone()).collect();
            let ics = safe_email_bridge::calendar::ics::export(&events, 0, PRODID, now);
            out.push(TutaEvent {
                id: group[0].id.clone(),
                etag: digest(&strip_stamps(&ics)),
                ics,
            });
        }
        Ok(out)
    }
    /// Writes an event (an iCalendar object: the series and its changed
    /// occurrences) to calendar `group`: in place of `existing` (its
    /// series' id as last read) when it's there, else as a new one (a move
    /// from another calendar deletes it there). Returns the series' id.
    pub fn save_event(
        &self,
        group: &str,
        ics: &str,
        existing: Option<(&str, &IdTuple)>,
    ) -> Result<IdTuple> {
        let parsed = safe_email_bridge::calendar::ics::parse(ics).explained()?;
        let mut series: Vec<_> = parsed.events;
        let at = series
            .iter()
            .position(|e| e.recurrence_id.is_none())
            .unwrap_or(0);
        ensure!(
            !series.is_empty(),
            t!("sync-tuta-the-event-couldnt-be-read")
        );
        let main = series.remove(at);
        let overrides = series;
        let client = self.calendar_client();
        let domain = api_host();
        block_on(async {
            let root = client.root(group).await?;
            // Its changed occurrences are written again whole: they're few.
            let old = match existing {
                Some((from, id)) => {
                    let stored = client.event(id).await.ok();
                    let from_root = if from == group {
                        root.clone()
                    } else {
                        client.root(from).await?
                    };
                    let uid = stored
                        .as_ref()
                        .and_then(|s| s.event.uid.clone())
                        .or(main.uid.clone());
                    if let Some(uid) = uid
                        && let Some(index) = client.lookup_uid(&from_root, &uid).await?
                    {
                        for altered in index.altered_instances {
                            if let Ok(a) = client.event(&altered).await {
                                client.delete_event(&a).await?;
                            }
                        }
                    }
                    stored.map(|s| (from == group, s))
                }
                None => None,
            };
            let id = match old {
                Some((true, stored)) => {
                    client
                        .update_event(&root, &stored, &main, Some(&main.alarms))
                        .await?
                }
                Some((false, stored)) => {
                    client.delete_event(&stored).await?;
                    client
                        .create_event(&root, &main, &main.alarms, &domain)
                        .await?
                }
                None => {
                    client
                        .create_event(&root, &main, &main.alarms, &domain)
                        .await?
                }
            };
            for o in &overrides {
                let mut o = o.clone();
                o.uid = o.uid.or(main.uid.clone());
                client.create_event(&root, &o, &o.alarms, &domain).await?;
            }
            Ok::<_, safe_email_bridge::Error>(id)
        })
        .explained()
    }
    /// Deletes an event with its changed occurrences.
    pub fn delete_event(&self, group: &str, id: &IdTuple) -> Result<()> {
        let client = self.calendar_client();
        block_on(async {
            let stored = match client.event(id).await {
                Ok(s) => s,
                Err(e) if matches!(e.status(), Some(404 | 410)) => return Ok(()),
                Err(e) => return Err(e),
            };
            if let Some(uid) = &stored.event.uid {
                let root = client.root(group).await?;
                if let Some(index) = client.lookup_uid(&root, uid).await? {
                    for altered in index.altered_instances {
                        if let Ok(a) = client.event(&altered).await {
                            client.delete_event(&a).await?;
                        }
                    }
                }
            }
            client.delete_event(&stored).await
        })
        .explained()
    }
}

/// What Tuta's exported calendars say made them.
const PRODID: &str = "-//PinalTech//Picacho//EN";

/// `DTSTAMP` changes with every export: the version leaves it out.
fn strip_stamps(ics: &str) -> String {
    ics.lines()
        .filter(|l| !l.starts_with("DTSTAMP"))
        .collect::<Vec<_>>()
        .join("\n")
}
fn digest(text: &str) -> String {
    use sha2::Digest;
    sha2::Sha256::digest(text.as_bytes())[..12]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// A Tuta contact as a card here: read through its vCard, so what Picacho
/// doesn't show stays with it. Its version is its vCard's digest, as Tuta
/// keeps no modification time.
fn card_of(
    stored: &safe_email_bridge::contacts::book::StoredContact,
) -> crate::sync::carddav::Card {
    let vcard = safe_email_bridge::contacts::export_vcards(std::slice::from_ref(&stored.contact));
    let mut card = crate::sync::carddav::parse_vcards(&vcard)
        .into_iter()
        .next()
        .unwrap_or_default();
    card.href = format!("tuta:{}", mail_key(&stored.id));
    card.etag = digest(&vcard);
    if card.uid.is_empty() {
        card.uid = format!("tuta-{}", stored.id.element_id);
    }
    card.vcard = vcard;
    card
}

/// A mail's id as the cache keeps it: `list/element`.
pub fn mail_key(id: &IdTuple) -> String {
    format!("{}/{}", id.list_id, id.element_id)
}
/// The id `mail_key` made.
pub fn parse_key(key: &str) -> Option<IdTuple> {
    let (list, element) = key.split_once('/')?;
    (!list.is_empty() && !element.is_empty()).then(|| IdTuple::new(list, element))
}
fn file_id(id: &IdTuple) -> String {
    mail_key(id)
}
/// A mail Tuta no longer has says so, rather than "not found".
fn gone(e: TutaError) -> anyhow::Error {
    if matches!(e.status(), Some(404 | 410)) {
        anyhow!(t!("sync-tuta-this-message-is-no-longer"))
    } else {
        explain(e)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at_tuta(
        id: &str,
        name: &str,
        size: u64,
        cid: Option<&str>,
    ) -> safe_email_bridge::mail::Attachment {
        safe_email_bridge::mail::Attachment {
            id: IdTuple::new("files", id),
            name: name.into(),
            size,
            mime_type: None,
            content_id: cid.map(str::to_owned),
            blobs: Vec::new(),
            session_key: None,
        }
    }
    fn here(
        name: &str,
        data: &[u8],
        cid: Option<&str>,
    ) -> safe_email_bridge::mail::send::NewAttachment {
        safe_email_bridge::mail::send::NewAttachment {
            name: name.into(),
            mime_type: "application/octet-stream".into(),
            content_id: cid.map(str::to_owned),
            data: data.to_vec(),
        }
    }

    /// A draft's attachments at Tuta pair with the draft's own by name,
    /// size and content id, each once; others go and come again.
    #[test]
    fn draft_attachments_pair_by_name_size_and_id() {
        let existing = [
            at_tuta("a", "report.pdf", 4, None),
            at_tuta("b", "logo.png", 3, Some("logo")),
            at_tuta("c", "report.pdf", 4, None),
            at_tuta("d", "old.txt", 2, None),
            at_tuta("e", "notes.txt", 9, None),
        ];
        let added = [
            here("logo.png", b"png", Some("logo")),
            here("report.pdf", b"pdf1", None),
            here("notes.txt", b"changed!!!", None),
            here("report.pdf", b"pdf2", None),
        ];
        assert_eq!(
            pair_attachments(&existing, &added),
            [(0, 1), (1, 0), (2, 3)]
        );
        // An inline image's id counts; an empty one is none.
        let inline = [at_tuta("x", "logo.png", 3, Some(""))];
        assert_eq!(
            pair_attachments(&inline, &[here("logo.png", b"png", None)]),
            [(0, 0)]
        );
        assert!(pair_attachments(&inline, &[here("logo.png", b"png", Some("other"))]).is_empty());
        assert_ne!(digest_of(b"pdf1"), digest_of(b"pdf2"));
    }

    fn set(id: &str, name: &str, kind: MailSetKind, parent: Option<&str>) -> MailSet {
        MailSet {
            id: IdTuple::new("sets", id),
            name: name.into(),
            kind: Some(kind),
            color: None,
            parent: parent.map(|p| IdTuple::new("sets", p)),
            entries: format!("entries-{id}"),
        }
    }

    #[test]
    fn folders_follow_their_parents() {
        let sets: std::collections::HashMap<String, MailSet> = [
            set("i", "", MailSetKind::Inbox, None),
            set("w", "Work", MailSetKind::Custom, None),
            set("c", "Clients", MailSetKind::Custom, Some("w")),
            set("l", "Later", MailSetKind::Label, None),
            // A loop ends rather than going on for ever.
            set("x", "X", MailSetKind::Custom, Some("y")),
            set("y", "Y", MailSetKind::Custom, Some("x")),
        ]
        .into_iter()
        .map(|s| (s.id.element_id.clone(), s))
        .collect();
        let folders = folders_of(&sets, None);
        let by = |id: &str| folders.iter().find(|f| f.id.element_id == id).unwrap();
        assert_eq!(by("i").path, "");
        assert_eq!(by("c").path, "Work/Clients");
        assert_eq!(by("c").depth, 1);
        assert!(by("c").exclusive());
        assert!(!by("l").exclusive());
        assert!(by("x").depth < 40);
        assert!(folders.iter().all(|f| f.shared.is_none()));
    }

    #[test]
    fn shared_mailboxes_are_listed_inside_a_folder_of_their_own() {
        let sets: std::collections::HashMap<String, MailSet> = [
            set("i", "", MailSetKind::Inbox, None),
            set("s", "", MailSetKind::Sent, None),
            set("a", "", MailSetKind::All, None),
            set("w", "Work", MailSetKind::Custom, None),
            set("c", "Clients", MailSetKind::Custom, Some("w")),
            set("l", "Later", MailSetKind::Label, None),
        ]
        .into_iter()
        .map(|s| (s.id.element_id.clone(), s))
        .collect();
        let folders = folders_of(&sets, Some(("team-group", "Team")));
        let by = |id: &str| folders.iter().find(|f| f.id.element_id == id);
        let inbox = by("i").unwrap();
        assert_eq!(inbox.path, "Team/Inbox");
        assert_eq!(inbox.kind, Some(MailSetKind::Custom));
        assert!(inbox.system);
        assert_eq!(inbox.shared.as_deref(), Some("team-group"));
        assert_eq!(by("s").unwrap().path, "Team/Sent");
        assert!(by("a").is_none(), "its All Mail isn't listed");
        let clients = by("c").unwrap();
        assert_eq!(clients.path, "Team/Work/Clients");
        assert_eq!(clients.depth, 2);
        assert!(!clients.system);
        assert_eq!(by("l").unwrap().path, "Team/Later");
    }

    #[test]
    fn shared_mailboxes_are_named_safely() {
        assert_eq!(shared_name("  Team / Sales ", &[]), "Team - Sales");
        assert_eq!(
            shared_name("", &["sales@example.com".into()]),
            "sales@example.com"
        );
        assert_eq!(shared_name("", &[]), "Shared");
        assert_eq!(
            shared_name(&"x".repeat(500), &[]).chars().count(),
            MAX_SHARED_NAME
        );
        assert_eq!(shared_name("a\nb", &[]), "a-b");
    }

    #[test]
    fn keys_round_trip() {
        let id = IdTuple::new("Mk-list_1", "El-ement_2");
        assert_eq!(parse_key(&mail_key(&id)), Some(id));
        assert_eq!(parse_key("no-slash"), None);
        assert_eq!(parse_key("/e"), None);
    }

    #[test]
    fn saved_sessions_keep_their_secrets_out_of_debug() {
        let saved = Saved {
            user_id: "user-1".into(),
            access_token: "token-secret".into(),
            key: "key-secret".into(),
            trust: String::new(),
        };
        let shown = format!("{saved:?}");
        assert!(
            shown.contains("user-1") && !shown.contains("secret"),
            "{shown}"
        );
    }

    #[test]
    fn errors_say_what_to_do() {
        let status = |n| TutaError::Status(safe_email_bridge::StatusError::new(n));
        let ended = explain(status(401));
        assert!(
            ended
                .downcast_ref::<crate::manage::status::AccessFailure>()
                .is_some()
        );
        assert!(crate::sync::retry::later(&explain(TutaError::Connection(
            "reset".into()
        ))));
        assert_eq!(
            explain(status(474)).to_string(),
            t!("sync-tuta-tuta-doesnt-accept-this-version")
        );
        // A refused sign-in is the password, not a session that ended.
        let refused = explain_sign_in(status(401));
        assert!(
            refused
                .downcast_ref::<crate::manage::status::AccessFailure>()
                .is_none()
        );
    }

    /// A Tuta contact reads as a card here, and a card written back reads
    /// as the same contact at Tuta.
    #[test]
    fn contacts_cross_between_tutas_and_picachos_vcards() {
        let vcard = "BEGIN:VCARD\r\nVERSION:3.0\r\nFN:Ana Lind\r\nN:Lind;Ana;;;\r\nEMAIL;TYPE=work:ana@example.org\r\nTEL;TYPE=cell:+46 8 123\r\nORG:Lind AB\r\nNOTE:Met at the conference\r\nEND:VCARD\r\n";
        let contact = safe_email_bridge::contacts::parse_vcards(vcard)
            .pop()
            .unwrap();
        let stored = safe_email_bridge::contacts::book::StoredContact {
            id: IdTuple::new("C", "1"),
            contact: contact.clone(),
            wire: Default::default(),
        };
        let card = card_of(&stored);
        assert_eq!(card.name, "Ana Lind");
        assert_eq!(card.emails, ["ana@example.org"]);
        assert_eq!(card.phones, ["+46 8 123"]);
        assert_eq!(card.org, "Lind AB");
        assert_eq!(card.href, "tuta:C/1");
        assert_eq!(card.etag, card_of(&stored).etag, "the version is stable");
        let back =
            safe_email_bridge::contacts::parse_vcards(&crate::sync::carddav::write_vcard(&card))
                .pop()
                .unwrap();
        assert_eq!(back.mail_addresses, contact.mail_addresses);
        assert_eq!(
            (back.first_name, back.last_name),
            (contact.first_name, contact.last_name)
        );
        assert_eq!(back.comment, contact.comment);
    }

    /// Tuta's events read as events here, and an event written here reads
    /// at Tuta with its times, rule and guests.
    #[test]
    fn events_cross_between_tutas_and_picachos_icalendar() {
        use safe_email_bridge::calendar::{CalendarEvent, ics};
        let event = CalendarEvent {
            uid: Some("u-1@example.org".into()),
            summary: "Standup".into(),
            location: "Room 2".into(),
            start_ms: 1_767_258_000_000,
            end_ms: 1_767_259_800_000,
            start_time_zone: Some("Europe/Stockholm".into()),
            ..Default::default()
        };
        let text = ics::export(std::slice::from_ref(&event), 0, PRODID, 0);
        let here = crate::sync::ical::parse(&text).events;
        assert_eq!(here.len(), 1);
        assert_eq!(here[0].uid, "u-1@example.org");
        assert_eq!(here[0].summary, "Standup");
        assert_eq!(here[0].start, 1_767_258_000);
        assert_eq!(here[0].end, 1_767_259_800);
        let written = crate::sync::ical::to_store(&here[0]);
        let back = ics::parse(&written).unwrap().events;
        assert_eq!(back.len(), 1);
        assert_eq!(back[0].uid, event.uid);
        assert_eq!(
            (back[0].start_ms, back[0].end_ms),
            (event.start_ms, event.end_ms)
        );
        assert_eq!(back[0].location, "Room 2");
    }

    #[test]
    fn versions_ignore_the_export_stamp() {
        let a = "BEGIN:VEVENT\nDTSTAMP:20260101T000000Z\nSUMMARY:x\nEND:VEVENT";
        let b = "BEGIN:VEVENT\nDTSTAMP:20270101T000000Z\nSUMMARY:x\nEND:VEVENT";
        assert_eq!(digest(&strip_stamps(a)), digest(&strip_stamps(b)));
        assert_ne!(digest(&strip_stamps(a)), digest(&strip_stamps("SUMMARY:y")));
    }

    #[test]
    fn platforms_by_name() {
        assert_eq!(
            platform_named(" Linux "),
            Some(ClientPlatform::DesktopLinux)
        );
        assert_eq!(platform_named("ios"), Some(ClientPlatform::IosMail));
        assert_eq!(platform_named("amiga"), None);
    }

    #[test]
    fn the_deployment_defaults_to_tutas_own() {
        assert!(api_origin().starts_with("https://"));
        assert!(!api_origin().ends_with('/'));
        assert!(!api_host().is_empty());
        assert!(mail_namespace().chars().all(|c| c.is_ascii_lowercase()));
        assert!(system_sender().contains('@'));
    }

    #[test]
    fn a_session_without_its_key_is_not_resumed() {
        assert!(Saved::default().session().is_none());
        let saved = Saved {
            user_id: "u".into(),
            access_token: "t".into(),
            key: "not base64 !".into(),
            trust: String::new(),
        };
        assert!(saved.session().is_none());
    }

    /// Only a change to the user themselves makes their groups read again.
    #[test]
    fn groups_are_read_again_when_the_user_changes() {
        use safe_email_bridge::events::{EntityUpdate, EventBatch, Operation};
        let update = |app: &str, type_id: u64, id: &str| EntityUpdate {
            app: app.into(),
            type_id,
            list_id: String::new(),
            instance_id: id.into(),
            operation: Operation::Update,
            instance: None,
            blob_instance: None,
            patches: None,
        };
        let batch = |updates| EventBatch {
            batch_id: "B".into(),
            owner_group: "UG".into(),
            updates,
        };
        assert!(user_changed(
            &batch(vec![update("sys", USER_TYPE, "U")]),
            "U"
        ));
        assert!(!user_changed(
            &batch(vec![update("sys", USER_TYPE, "OTHER")]),
            "U"
        ));
        assert!(!user_changed(
            &batch(vec![update("tutanota", USER_TYPE, "U")]),
            "U"
        ));
        assert!(!user_changed(&batch(vec![update("sys", 5, "U")]), "U"));
    }
}
