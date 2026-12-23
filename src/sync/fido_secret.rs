//! A security key's `hmac-secret` (CTAP 2.1 §12.5): a secret that only that
//! key can work out, for unlocking the app lock (`manage::applock`) and the
//! encrypted database's key (`manage::vault_keys`) with it.
//!
//! Setting a key up makes a credential of its own on it (not discoverable:
//! it takes none of the key's passkey slots), for the relying party
//! `RP_ID`, which no website can name, and asks it once for its secret of a
//! salt (`enroll`). Unlocking asks it again for the same salt (`derive`):
//! the same key gives the same 32 bytes, any other key none. The secret
//! never leaves the key; what it works out comes back encrypted to this
//! process (the PIN/UV protocol's shared secret). Salts are given to the key
//! as WebAuthn's PRF extension gives them (`prf_salt`), so the same
//! credential and salt give the same secret through a platform that only
//! offers PRF.
//!
//! A key with a PIN (or a fingerprint) verifies its user each time; CTAP
//! 2.1 keys keep a different secret for verified and unverified use, so
//! each credential is used the way it was set up (`Candidate::user_verified`).
//!
//! The work runs on a thread of its own (`start_enroll`, `start_derive`),
//! with what the key waits for in a shared `Prompt` and a flag that stops
//! the waiting. USB keys work on every desktop (on Windows only where
//! Windows Hello doesn't take them over, `available`); on Android a key is
//! held to the phone or plugged in, and on iPhones held to it.
use super::fido::{self, Answers, Done, Failure, Prompt, Work};
use anyhow::{Result, anyhow};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use webauthn_authenticator_rs::{
    ctap2::CtapAuthenticator,
    error::{CtapError, WebauthnCError},
    transport::Token,
};
use webauthn_rs_proto::{RelyingParty, User};
use zeroize::Zeroizing;

/// The relying party of Picacho's credentials: not a domain, so no web
/// page can ask a browser for them (as OpenSSH's `ssh:`).
pub const RP_ID: &str = "picacho:unlock";
/// How many credentials one unlock asks a key about at once: a key's
/// `maxCredentialCountInList` is often 8 or more, and Picacho keeps fewer.
pub const MOST_KEYS: usize = 8;

/// A credential set up for unlocking, as asked for again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate {
    pub credential_id: Vec<u8>,
    /// Whether the key verified its user when it was set up: asked the
    /// same way again, as CTAP 2.1 keys keep a secret for each.
    pub user_verified: bool,
}

/// A key just set up: its new credential and its secret of the salt.
pub struct Enrolled {
    pub credential_id: Vec<u8>,
    pub output: Zeroizing<[u8; 32]>,
    pub user_verified: bool,
}

/// A key's secret of the salt, and which credential gave it.
pub struct Derived {
    pub credential_id: Vec<u8>,
    pub output: Zeroizing<[u8; 32]>,
}

impl std::fmt::Debug for Enrolled {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Enrolled(…)")
    }
}
impl std::fmt::Debug for Derived {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Derived(…)")
    }
}

/// What a key is asked to do (`fido::Work::Secret`).
pub(super) enum Job {
    Enroll {
        salt: [u8; 32],
    },
    Derive {
        salt: [u8; 32],
        candidates: Vec<Candidate>,
    },
}

/// What it did.
pub(super) enum Outcome {
    Enrolled(Enrolled),
    Derived(Derived),
}

/// Whether this system can reach a security key for this. Windows Hello
/// (webauthn.dll) holds Windows' security keys for itself, and passes
/// `hmac-secret` through from its API version 3 (Windows 10 21H2, Windows
/// 11; `windows_hello`); without it, Picacho talks to them directly.
#[cfg(windows)]
pub fn available() -> bool {
    !crate::display::windows::has_windows_hello()
        || webauthn_authenticator_rs::win10::hmac_secret::supports_hmac_secret()
}
/// Whether this system can reach a security key for this: an iPhone with
/// NFC (not an iPad).
#[cfg(target_os = "ios")]
pub fn available() -> bool {
    crate::ios::keys::available()
}
/// Whether this system can reach a security key for this: always.
#[cfg(not(any(windows, target_os = "ios")))]
pub fn available() -> bool {
    true
}

/// The salt the key is given for `salt`: as WebAuthn's PRF extension
/// gives it (Level 3 §10.1.4, `SHA-256("WebAuthn PRF" || 0x00 || salt)`),
/// so a platform that only offers PRF (Windows Hello, a browser) would work
/// out the same secret for the same credential and salt.
fn prf_salt(salt: &[u8; 32]) -> [u8; 32] {
    use sha2::Digest;
    let mut hash = sha2::Sha256::new();
    hash.update(b"WebAuthn PRF\0");
    hash.update(salt);
    hash.finalize().into()
}

/// A random client data hash: nothing checks what the key signs, only
/// what it works out.
fn client_data_hash() -> Vec<u8> {
    rand::random::<[u8; 32]>().to_vec()
}

/// A library error, said for what this is for where `fido::explain`
/// would speak of signing in.
fn said(e: WebauthnCError) -> Failure {
    match e {
        WebauthnCError::Ctap(CtapError::Ctap2NoCredentials) => {
            Failure::Other(anyhow!(t!("fido-secret-this-security-key-isnt-set-up")))
        }
        WebauthnCError::NotSupported => Failure::Other(anyhow!(t!(
            "fido-secret-this-security-key-has-no-hmac-secret"
        ))),
        WebauthnCError::UserVerificationRequired => Failure::Other(anyhow!(t!(
            "fido-secret-this-security-key-no-longer-verifies"
        ))),
        other => Failure::Webauthn(other),
    }
}

/// Does `job` with a key found and set up.
pub(super) async fn perform<T: Token>(
    auth: &mut CtapAuthenticator<'_, T, Answers>,
    answers: &Answers,
    job: Job,
) -> std::result::Result<Outcome, Failure> {
    if !auth.supports_hmac_secret() {
        return Err(said(WebauthnCError::NotSupported));
    }
    match job {
        Job::Enroll { salt } => {
            let salt = prf_salt(&salt);
            let verify = auth.verifies_user();
            let credential_id = auth
                .make_hmac_secret_credential(
                    client_data_hash(),
                    RelyingParty {
                        id: RP_ID.to_owned(),
                        name: "Picacho".to_owned(),
                    },
                    User {
                        // A random handle: the credential names no one.
                        id: rand::random::<[u8; 16]>().to_vec(),
                        name: "Picacho".to_owned(),
                        display_name: "Picacho".to_owned(),
                    },
                    verify,
                )
                .await
                .map_err(said)?;
            // Asked for the secret straight away: a second touch.
            answers.show(Prompt::Touch);
            let out = auth
                .get_hmac_secret(
                    client_data_hash(),
                    RP_ID.to_owned(),
                    vec![credential_id.clone()],
                    &salt,
                    None,
                    verify,
                )
                .await
                .map_err(said)?;
            Ok(Outcome::Enrolled(Enrolled {
                credential_id,
                output: out.output1,
                user_verified: out.user_verified,
            }))
        }
        Job::Derive { salt, candidates } => {
            let salt = prf_salt(&salt);
            // As many credentials at once as the key takes (CTAP 2.1's
            // `maxCredentialCountInList`; 2.0 keys don't say), and none
            // longer than it takes.
            let info = auth.get_info();
            let at_once = info
                .max_cred_count_in_list
                .and_then(|n| usize::try_from(n).ok())
                .unwrap_or(MOST_KEYS)
                .clamp(1, MOST_KEYS);
            let longest = info
                .max_cred_id_len
                .and_then(|n| usize::try_from(n).ok())
                .unwrap_or(usize::MAX);
            // The credentials asked the way this key verifies now first;
            // the others (set up before a PIN was added, say) after.
            let now = auth.verifies_user();
            let (first, second): (Vec<_>, Vec<_>) = candidates
                .into_iter()
                .filter(|c| !c.credential_id.is_empty() && c.credential_id.len() <= longest)
                .take(MOST_KEYS * 2)
                .partition(|c| c.user_verified == now);
            let asks: Vec<(bool, Vec<Vec<u8>>)> = [(now, first), (!now, second)]
                .into_iter()
                .flat_map(|(uv, group)| {
                    let ids: Vec<Vec<u8>> = group.into_iter().map(|c| c.credential_id).collect();
                    ids.chunks(at_once)
                        .map(|chunk| (uv, chunk.to_vec()))
                        .collect::<Vec<_>>()
                })
                .collect();
            let last = asks.len().saturating_sub(1);
            for (i, (verify, ids)) in asks.into_iter().enumerate() {
                match auth
                    .get_hmac_secret(
                        client_data_hash(),
                        RP_ID.to_owned(),
                        ids,
                        &salt,
                        None,
                        verify,
                    )
                    .await
                {
                    Ok(out) => {
                        return Ok(Outcome::Derived(Derived {
                            credential_id: out.credential_id,
                            output: out.output1,
                        }));
                    }
                    // None of these on this key: perhaps the others.
                    Err(WebauthnCError::Ctap(CtapError::Ctap2NoCredentials)) if i < last => {
                        answers.show(Prompt::Touch);
                    }
                    Err(e) => return Err(said(e)),
                }
            }
            Err(said(WebauthnCError::Ctap(CtapError::Ctap2NoCredentials)))
        }
    }
}

/// Sets up a security key: a new credential on it, and its secret of `salt`.
pub async fn enroll(
    salt: [u8; 32],
    pin: Option<String>,
    prompt: Arc<Mutex<Prompt>>,
    cancel: &AtomicBool,
) -> Result<Enrolled> {
    #[cfg(windows)]
    if crate::display::windows::has_windows_hello() {
        return windows_hello::enroll(salt, prompt, cancel);
    }
    match fido::with_security_key(Work::Secret(Job::Enroll { salt }), pin, prompt, cancel).await? {
        Done::Secret(Outcome::Enrolled(e)) => Ok(e),
        _ => Err(anyhow!(t!("fido-secret-the-security-key-didnt-answer"))),
    }
}

/// A set-up key's secret of `salt`, from whichever of `candidates` it has.
pub async fn derive(
    salt: [u8; 32],
    candidates: Vec<Candidate>,
    pin: Option<String>,
    prompt: Arc<Mutex<Prompt>>,
    cancel: &AtomicBool,
) -> Result<Derived> {
    anyhow::ensure!(
        !candidates.is_empty(),
        t!("fido-secret-this-security-key-isnt-set-up")
    );
    #[cfg(windows)]
    if crate::display::windows::has_windows_hello() {
        return windows_hello::derive(salt, candidates, prompt, cancel);
    }
    let job = Job::Derive { salt, candidates };
    match fido::with_security_key(Work::Secret(job), pin, prompt, cancel).await? {
        Done::Secret(Outcome::Derived(d)) => Ok(d),
        _ => Err(anyhow!(t!("fido-secret-the-security-key-didnt-answer"))),
    }
}

/// Windows Hello's dialog (webauthn.dll), which reaches security keys for
/// programs on Windows. It asks for the key's PIN itself, and takes salts as
/// WebAuthn PRF inputs, hashing them as `prf_salt` does: the raw salt goes
/// in, and the key works out the same secret as when asked directly.
#[cfg(windows)]
mod windows_hello {
    use super::*;
    use webauthn_authenticator_rs::{prelude::Url, win10::hmac_secret as win};
    use webauthn_rs_proto::UserVerificationPolicy;

    fn origin() -> Url {
        Url::parse("picacho://unlock").expect("a valid URL")
    }

    fn timeout() -> u32 {
        fido::WAIT.as_millis() as u32
    }

    /// Asked as the credential was set up: verifying, or not.
    fn policy(verified: bool) -> UserVerificationPolicy {
        if verified {
            UserVerificationPolicy::Required
        } else {
            UserVerificationPolicy::Discouraged_DO_NOT_USE
        }
    }

    fn said_here(e: WebauthnCError, answers: &Answers) -> anyhow::Error {
        match said(e) {
            Failure::Webauthn(e) => fido::explain(e, answers),
            Failure::Other(e) => e,
        }
    }

    pub(super) fn enroll(
        salt: [u8; 32],
        prompt: Arc<Mutex<Prompt>>,
        cancel: &AtomicBool,
    ) -> Result<Enrolled> {
        let answers = Answers::new(None, prompt);
        answers.show(Prompt::Working);
        let made = win::make_hmac_secret_credential(
            origin(),
            RelyingParty {
                id: RP_ID.to_owned(),
                name: "Picacho".to_owned(),
            },
            User {
                id: rand::random::<[u8; 16]>().to_vec(),
                name: "Picacho".to_owned(),
                display_name: "Picacho".to_owned(),
            },
            UserVerificationPolicy::Preferred,
            timeout(),
            Some(cancel),
        );
        let made = match made {
            Ok(m) => m,
            Err(e) => {
                answers.show(Prompt::Idle);
                return Err(said_here(e, &answers));
            }
        };
        let out = win::get_hmac_secret(
            origin(),
            RP_ID,
            vec![made.credential_id.clone()],
            &salt,
            None,
            policy(made.user_verified),
            timeout(),
            Some(cancel),
        );
        answers.show(Prompt::Idle);
        let out = out.map_err(|e| said_here(e, &answers))?;
        Ok(Enrolled {
            credential_id: made.credential_id,
            output: out.output1,
            user_verified: out.user_verified,
        })
    }

    pub(super) fn derive(
        salt: [u8; 32],
        candidates: Vec<Candidate>,
        prompt: Arc<Mutex<Prompt>>,
        cancel: &AtomicBool,
    ) -> Result<Derived> {
        let answers = Answers::new(None, prompt);
        answers.show(Prompt::Working);
        // Each way of asking with its credentials, in at most `MOST_KEYS`.
        let (verified, unverified): (Vec<_>, Vec<_>) = candidates
            .into_iter()
            .filter(|c| !c.credential_id.is_empty())
            .take(MOST_KEYS * 2)
            .partition(|c| c.user_verified);
        let asks: Vec<(bool, Vec<Vec<u8>>)> = [(true, verified), (false, unverified)]
            .into_iter()
            .filter(|(_, g)| !g.is_empty())
            .map(|(uv, g)| {
                (
                    uv,
                    g.into_iter()
                        .take(MOST_KEYS)
                        .map(|c| c.credential_id)
                        .collect(),
                )
            })
            .collect();
        let last = asks.len().saturating_sub(1);
        let mut result = Err(WebauthnCError::Ctap(CtapError::Ctap2NoCredentials));
        for (i, (uv, ids)) in asks.into_iter().enumerate() {
            result = win::get_hmac_secret(
                origin(),
                RP_ID,
                ids,
                &salt,
                None,
                policy(uv),
                timeout(),
                Some(cancel),
            );
            match &result {
                Err(WebauthnCError::Ctap(CtapError::Ctap2NoCredentials)) if i < last => continue,
                _ => break,
            }
        }
        answers.show(Prompt::Idle);
        let out = result.map_err(|e| said_here(e, &answers))?;
        Ok(Derived {
            credential_id: out.credential_id,
            output: out.output1,
        })
    }
}

/// A key's work under way: what it waits for, and how to stop it.
#[derive(Clone)]
pub struct Session {
    pub prompt: Arc<Mutex<Prompt>>,
    pub cancel: Arc<AtomicBool>,
}

impl Default for Session {
    fn default() -> Self {
        Self::new()
    }
}

impl Session {
    /// Waiting for a key to be plugged in, not stopped.
    pub fn new() -> Self {
        Self {
            prompt: Arc::new(Mutex::new(Prompt::Insert)),
            cancel: Arc::new(AtomicBool::new(false)),
        }
    }
    /// Stops waiting for the key.
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
    /// What the key waits for now.
    pub fn prompt(&self) -> Prompt {
        self.prompt
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }
}

/// The answer of work started on its own thread.
pub type Answer<T> = futures::channel::oneshot::Receiver<Result<T>>;

/// Runs `work` on a thread of its own, with a runtime of its own: talking
/// to a key blocks (its touch, its PIN checks), and the window mustn't wait.
fn on_thread<T: Send + 'static>(
    work: impl FnOnce(Session) -> Result<T> + Send + 'static,
) -> (Session, Answer<T>) {
    let session = Session::new();
    let (tx, rx) = futures::channel::oneshot::channel();
    let own = session.clone();
    let tx = Arc::new(Mutex::new(Some(tx)));
    let sender = tx.clone();
    let started = crate::sys::thread::Builder::new()
        .name("security-key".into())
        .spawn(move || {
            let result = work(own);
            if let Some(tx) = sender.lock().unwrap_or_else(|e| e.into_inner()).take() {
                let _ = tx.send(result);
            }
        });
    if let Err(e) = started
        && let Some(tx) = tx.lock().unwrap_or_else(|e| e.into_inner()).take()
    {
        let _ = tx.send(Err(anyhow!(e)));
    }
    (session, rx)
}

fn runtime() -> Result<tokio::runtime::Runtime> {
    Ok(tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?)
}

/// Sets up a key (`enroll`) on a thread of its own.
pub fn start_enroll(salt: [u8; 32], pin: Option<String>) -> (Session, Answer<Enrolled>) {
    #[cfg(test)]
    if let Some(stand_in) = stand_in() {
        return answered(stand_in.enroll(&salt, pin.as_deref()));
    }
    on_thread(move |s| runtime()?.block_on(enroll(salt, pin, s.prompt.clone(), &s.cancel)))
}

/// Asks a key for its secret (`derive`) on a thread of its own.
pub fn start_derive(
    salt: [u8; 32],
    candidates: Vec<Candidate>,
    pin: Option<String>,
) -> (Session, Answer<Derived>) {
    #[cfg(test)]
    if let Some(stand_in) = stand_in() {
        return answered(stand_in.derive(&salt, &candidates, pin.as_deref()));
    }
    on_thread(move |s| {
        runtime()?.block_on(derive(salt, candidates, pin, s.prompt.clone(), &s.cancel))
    })
}

/// A security key for tests: it works out its secret of a salt as a key
/// does (HMAC-SHA-256 of a secret it keeps), at once, and asks for a PIN
/// when it has one.
#[cfg(test)]
pub mod testing {
    use super::*;
    use hmac::{KeyInit, Mac};

    #[derive(Clone)]
    pub struct SoftKey {
        pub secret: [u8; 32],
        pub credential_id: Vec<u8>,
        pub pin: Option<String>,
        pub user_verified: bool,
    }

    impl SoftKey {
        pub fn new(n: u8) -> Self {
            Self {
                secret: [n; 32],
                credential_id: vec![n; 24],
                pin: None,
                user_verified: false,
            }
        }
        fn output(&self, salt: &[u8; 32]) -> Zeroizing<[u8; 32]> {
            let mut mac = hmac::Hmac::<sha2::Sha256>::new_from_slice(&self.secret).unwrap();
            mac.update(salt);
            let mut out = Zeroizing::new([0u8; 32]);
            out.copy_from_slice(&mac.finalize().into_bytes());
            out
        }
        fn check_pin(&self, pin: Option<&str>) -> Result<()> {
            match (&self.pin, pin) {
                (None, _) => Ok(()),
                (Some(want), Some(got)) if want == got => Ok(()),
                (Some(_), Some(_)) => Err(anyhow::Error::new(fido::NeedsPin(t!(
                    "sync-fido-that-pin-isnt-right-enter-your"
                )))),
                (Some(_), None) => Err(anyhow::Error::new(fido::NeedsPin(t!(
                    "sync-fido-this-security-key-has-a-pin"
                )))),
            }
        }
        pub fn enroll(&self, salt: &[u8; 32], pin: Option<&str>) -> Result<Enrolled> {
            self.check_pin(pin)?;
            Ok(Enrolled {
                credential_id: self.credential_id.clone(),
                output: self.output(salt),
                user_verified: self.user_verified,
            })
        }
        pub fn derive(
            &self,
            salt: &[u8; 32],
            candidates: &[Candidate],
            pin: Option<&str>,
        ) -> Result<Derived> {
            self.check_pin(pin)?;
            if !candidates
                .iter()
                .any(|c| c.credential_id == self.credential_id)
            {
                anyhow::bail!(t!("fido-secret-this-security-key-isnt-set-up"));
            }
            Ok(Derived {
                credential_id: self.credential_id.clone(),
                output: self.output(salt),
            })
        }
    }

    thread_local! {
        static KEY: std::cell::RefCell<Option<SoftKey>> = const { std::cell::RefCell::new(None) };
    }

    /// Has `start_enroll` and `start_derive` on this thread use `key` (or,
    /// with `None`, a real security key again).
    pub fn plug_in(key: Option<SoftKey>) {
        KEY.with(|k| *k.borrow_mut() = key);
    }

    pub(super) fn current() -> Option<SoftKey> {
        KEY.with(|k| k.borrow().clone())
    }
}

#[cfg(test)]
fn stand_in() -> Option<testing::SoftKey> {
    testing::current()
}

#[cfg(test)]
fn answered<T>(result: Result<T>) -> (Session, Answer<T>) {
    let (tx, rx) = futures::channel::oneshot::channel();
    let _ = tx.send(result);
    (Session::new(), rx)
}

#[cfg(test)]
mod tests {
    use super::testing::*;
    use super::*;

    #[test]
    fn a_key_gives_the_same_secret_for_the_same_salt_and_others_none() {
        let key = SoftKey::new(3);
        plug_in(Some(key.clone()));
        let salt = [5u8; 32];
        let (_, enrolled) = start_enroll(salt, None);
        let enrolled = futures::executor::block_on(enrolled).unwrap().unwrap();
        let candidates = vec![Candidate {
            credential_id: enrolled.credential_id.clone(),
            user_verified: enrolled.user_verified,
        }];
        let (_, derived) = start_derive(salt, candidates.clone(), None);
        let derived = futures::executor::block_on(derived).unwrap().unwrap();
        assert_eq!(*derived.output, *enrolled.output);
        let (_, other) = start_derive([6; 32], candidates.clone(), None);
        let other = futures::executor::block_on(other).unwrap().unwrap();
        assert_ne!(
            *other.output, *enrolled.output,
            "another salt, another secret"
        );
        plug_in(Some(SoftKey::new(4)));
        let (_, stranger) = start_derive(salt, candidates, None);
        assert!(futures::executor::block_on(stranger).unwrap().is_err());
        plug_in(None);
        assert_eq!(format!("{enrolled:?}"), "Enrolled(…)");
    }

    #[test]
    fn a_key_with_a_pin_asks_for_it() {
        let mut key = SoftKey::new(1);
        key.pin = Some("4321".into());
        plug_in(Some(key));
        let (_, asked) = start_enroll([0; 32], None);
        let e = futures::executor::block_on(asked).unwrap().unwrap_err();
        assert!(e.downcast_ref::<fido::NeedsPin>().is_some());
        let (_, done) = start_enroll([0; 32], Some("4321".into()));
        assert!(futures::executor::block_on(done).unwrap().is_ok());
        plug_in(None);
    }

    #[test]
    fn work_on_its_own_thread_answers_and_can_be_stopped() {
        let (session, answer) = on_thread(|s| {
            while !s.cancel.load(Ordering::Relaxed) {
                crate::sys::thread::sleep(std::time::Duration::from_millis(5));
            }
            Ok(7)
        });
        assert_eq!(session.prompt(), Prompt::Insert);
        session.cancel();
        assert_eq!(futures::executor::block_on(answer).unwrap().unwrap(), 7);
    }

    /// WebAuthn's PRF salt: SHA-256 of "WebAuthn PRF", a zero byte, and
    /// the salt.
    #[test]
    fn salts_are_given_as_webauthns_prf_gives_them() {
        use sha2::Digest;
        let salt = [0x42u8; 32];
        let mut input = b"WebAuthn PRF".to_vec();
        input.push(0);
        input.extend_from_slice(&salt);
        let expected: [u8; 32] = sha2::Sha256::digest(&input).into();
        assert_eq!(prf_salt(&salt), expected);
        assert_ne!(prf_salt(&salt), salt);
    }

    #[test]
    fn library_errors_are_said_for_unlocking() {
        let Failure::Other(e) = said(WebauthnCError::Ctap(CtapError::Ctap2NoCredentials)) else {
            panic!("said as is")
        };
        assert!(!e.to_string().is_empty());
        assert!(matches!(
            said(WebauthnCError::Cancelled),
            Failure::Webauthn(WebauthnCError::Cancelled)
        ));
    }
}
