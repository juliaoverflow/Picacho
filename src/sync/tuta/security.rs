//! The account's security (§7.10, §8.3, §8.4, §8.7, §8.9):
//!
//! - The user's sessions, from the user's authentication data; another one
//!   is ended through `closesessionservice`. This one is ended by removing
//!   the account (it is Picacho's own sign-in).
//! - Second factors: the registered ones listed and removed, and an
//!   authenticator app added once a code from it matches the new secret,
//!   so a mistyped secret can't lock the user out. A security key is added
//!   as Tuta's web app adds one (`webauthn::creation_request`), then
//!   signed in with once on a session of its own, ended at once; a key
//!   Tuta doesn't accept there is removed again, so a key added here
//!   always signs in.
//! - The recovery code, shown or made new. Both prove the password to
//!   Tuta (`authVerifier`), and Picacho asks for it first: the password
//!   typed is checked against the session's own key, and dropped after.
//! - Key rotation: the rotations Tuta scheduled for the user's groups are
//!   run once a session (`rotate_if_scheduled`), as Tuta's apps do after
//!   signing in, or from Settings.
use super::{Explained, Session, api_origin, block_on, client_name, explain_sign_in, webauthn};
use crate::sync::fido;
use anyhow::{Result, anyhow, ensure};
use safe_email_bridge::auth::{self, SecondFactorType};
use safe_email_bridge::ids::IdTuple;
use safe_email_bridge::manage::AccountManager;
use safe_email_bridge::rotation::{KeyRotation, RotationReport};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use zeroize::Zeroizing;

/// The most sessions and second factors listed.
pub const MAX_LISTED: usize = 200;
/// The longest second factor name written.
pub const MAX_FACTOR_NAME: usize = 64;
/// The longest password checked (Tuta's apps take no longer).
const MAX_PASSWORD: usize = 1024;
/// A session's state (Appendix A.5): signed in.
const ACTIVE: u64 = 0;

/// One of the user's sessions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignedInSession {
    pub id: IdTuple,
    /// The app and system that signed in, as it said.
    pub client: String,
    pub login_ms: i64,
    pub last_access_ms: i64,
    /// Where it signed in from, where Tuta keeps it.
    pub ip: Option<String>,
    /// Picacho's own session for this account.
    pub this_one: bool,
}

/// What a second factor is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FactorKind {
    Authenticator,
    SecurityKey,
}

/// A registered second factor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Factor {
    pub id: IdTuple,
    pub kind: FactorKind,
    pub name: String,
}

/// What Settings shows of the account's security.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Security {
    /// Signed-in sessions, the most recently used first.
    pub sessions: Vec<SignedInSession>,
    pub factors: Vec<Factor>,
    /// Whether the account has a recovery code.
    pub recovery_code: bool,
    /// Key rotations Tuta scheduled that haven't run.
    pub pending_rotations: usize,
}

/// A new authenticator being added: the secret to put in the app (as a
/// QR code of `uri`, or typed as `key`).
#[derive(Clone)]
pub struct Enrolment {
    pub secret: Zeroizing<Vec<u8>>,
    pub uri: Zeroizing<String>,
    /// The secret in base32, upper case, in groups of four.
    pub key: Zeroizing<String>,
}
impl std::fmt::Debug for Enrolment {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Enrolment").finish_non_exhaustive()
    }
}

/// What a key rotation run did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Rotated {
    pub rotated: usize,
    /// Groups left for later, each with why.
    pub skipped: Vec<String>,
    /// Waiting for other administrators of the customer.
    pub waiting: bool,
}
impl From<&RotationReport> for Rotated {
    fn from(r: &RotationReport) -> Self {
        Self {
            rotated: r.rotated.len(),
            skipped: r
                .skipped
                .iter()
                .take(MAX_LISTED)
                .map(|(group, why)| format!("{group}: {why}"))
                .collect(),
            waiting: r.waiting_for_admins || r.aborted,
        }
    }
}

/// The sessions as Settings lists them: those signed in, the most recently
/// used first, `own` marked.
pub fn shown_sessions(
    sessions: Vec<safe_email_bridge::manage::SessionInfo>,
    own: Option<&IdTuple>,
) -> Vec<SignedInSession> {
    let mut out: Vec<SignedInSession> = sessions
        .into_iter()
        .filter(|s| s.state == ACTIVE)
        .map(|s| SignedInSession {
            this_one: own.is_some_and(|o| *o == s.id),
            client: one_line(&s.client_identifier, 200),
            ip: s.login_ip.map(|ip| one_line(&ip, 64)),
            login_ms: s.login_ms,
            last_access_ms: s.last_access_ms,
            id: s.id,
        })
        .collect();
    out.sort_by(|a, b| {
        b.this_one
            .cmp(&a.this_one)
            .then(b.last_access_ms.cmp(&a.last_access_ms))
    });
    out.truncate(MAX_LISTED);
    out
}

fn one_line(text: &str, most: usize) -> String {
    text.chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .take(most)
        .collect::<String>()
        .trim()
        .to_owned()
}

/// An authenticator code as typed: six digits, spaces dropped.
pub fn totp_code(input: &str) -> Result<String> {
    let code: String = input.chars().filter(|c| !c.is_whitespace()).collect();
    ensure!(
        code.len() == 6 && code.chars().all(|c| c.is_ascii_digit()),
        t!("sync-tuta-enter-the-code-from-your")
    );
    Ok(code)
}

/// A second factor's name as written: one line, trimmed, bounded; a
/// default where none was typed.
pub fn factor_name(input: &str) -> String {
    let name = one_line(input, MAX_FACTOR_NAME);
    if name.is_empty() {
        "Picacho".to_owned()
    } else {
        name
    }
}

/// The secret in groups of four upper-case base32 letters, as typed into
/// an authenticator app by hand.
pub fn grouped_key(secret: &[u8]) -> String {
    let base32 = safe_email_bridge::crypto::totp::base32_lower(secret).to_uppercase();
    base32
        .as_bytes()
        .chunks(4)
        .map(|c| String::from_utf8_lossy(c).into_owned())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Compares two verifiers in constant time.
fn same(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len()
        && std::hint::black_box(a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y))) == 0
}

impl Session {
    /// The sessions, second factors, recovery code and key rotations due.
    pub fn security(&self) -> Result<Security> {
        let entities = &self.ctx.entities;
        let manager = AccountManager::new(entities);
        let rotation = KeyRotation::new(entities, None);
        let (sessions, factors, user, pending) = block_on(async {
            futures::join!(
                manager.sessions(),
                manager.second_factors(),
                entities.keys().load_user(),
                rotation.pending(),
            )
        });
        let own = self.own_session();
        Ok(Security {
            sessions: shown_sessions(sessions.explained()?, own.as_ref()),
            factors: factors
                .explained()?
                .into_iter()
                .take(MAX_LISTED)
                .map(|f| Factor {
                    kind: match f.kind {
                        Some(SecondFactorType::Totp) => FactorKind::Authenticator,
                        _ => FactorKind::SecurityKey,
                    },
                    name: one_line(&f.name, MAX_FACTOR_NAME),
                    id: f.id,
                })
                .collect(),
            recovery_code: auth::recovery_code_id(&user.explained()?).is_some(),
            // Only administrators may read some groups' rotations.
            pending_rotations: pending.map(|p| p.len()).unwrap_or(0),
        })
    }

    /// This session's record, from its access token.
    fn own_session(&self) -> Option<IdTuple> {
        safe_email_bridge::ids::session_id_from_access_token(&self.auth.access_token()).ok()
    }

    /// Ends another of the user's sessions.
    pub fn close_session(&self, id: &IdTuple) -> Result<()> {
        ensure!(
            self.own_session().as_ref() != Some(id),
            t!("sync-tuta-this-session")
        );
        block_on(AccountManager::new(&self.ctx.entities).close_session(id)).explained()
    }

    /// Ends every session but this one; how many were ended.
    pub fn close_other_sessions(&self) -> Result<usize> {
        let manager = AccountManager::new(&self.ctx.entities);
        let own = self.own_session();
        block_on(async {
            let others: Vec<IdTuple> = manager
                .sessions()
                .await?
                .into_iter()
                .filter(|s| s.state == ACTIVE && Some(&s.id) != own.as_ref())
                .map(|s| s.id)
                .take(MAX_LISTED)
                .collect();
            for id in &others {
                match manager.close_session(id).await {
                    Ok(()) => {}
                    // Ended meanwhile.
                    Err(e) if matches!(e.status(), Some(404 | 410)) => {}
                    Err(e) => return Err(e),
                }
            }
            Ok(others.len())
        })
        .explained()
    }

    /// Checks `password` against the session's own key: Tuta's salt for
    /// the address, the key derived from it, its verifier compared.
    pub fn check_password(&self, password: &str) -> Result<()> {
        ensure!(
            !password.is_empty() && password.len() <= MAX_PASSWORD,
            t!("sync-tuta-wrong-password")
        );
        let address = self.primary_address()?;
        let (salt, kdf) = block_on(auth::salt(self.auth.rest(), &address)).explained()?;
        let key = safe_email_bridge::crypto::kdf::passphrase_key(kdf, password, &salt)
            .map_err(|_| anyhow!(t!("sync-tuta-wrong-password")))?;
        let typed = safe_email_bridge::crypto::kdf::auth_verifier(&key);
        ensure!(
            same(&typed, &self.auth.auth_verifier()),
            t!("sync-tuta-wrong-password")
        );
        Ok(())
    }

    /// The account's recovery code, made where it has none. The password
    /// is checked first.
    pub fn recovery_code(&self, password: &str) -> Result<Zeroizing<String>> {
        self.check_password(password)?;
        block_on(async {
            let user = self.ctx.entities.keys().load_user().await?;
            match auth::recovery_code_id(&user) {
                Some(id) => self.auth.read_recovery_code(&id).await,
                None => self.auth.create_recovery_code().await,
            }
        })
        .explained()
    }

    /// A new recovery code in place of the old one, which stops working.
    pub fn new_recovery_code(&self, password: &str) -> Result<Zeroizing<String>> {
        self.check_password(password)?;
        block_on(self.auth.create_recovery_code()).explained()
    }

    /// A fresh secret for an authenticator app, named for the account.
    pub fn begin_authenticator(&self) -> Enrolment {
        let label = self.mailbox.addresses.first().cloned().unwrap_or_default();
        let (secret, uri) = safe_email_bridge::manage::new_totp(&format!("Tuta:{label}"));
        let key = grouped_key(&secret);
        Enrolment {
            secret: Zeroizing::new(secret.to_vec()),
            uri: Zeroizing::new(uri),
            key: Zeroizing::new(key),
        }
    }

    /// Adds the authenticator once `code` matches its secret.
    pub fn add_authenticator(&self, name: &str, enrolment: &Enrolment, code: &str) -> Result<()> {
        let code = totp_code(code)?;
        block_on(AccountManager::new(&self.ctx.entities).add_totp(
            &factor_name(name),
            &enrolment.secret,
            &code,
        ))
        .map(drop)
        .map_err(|e| match e {
            safe_email_bridge::Error::Invalid(_) => anyhow!(t!("sync-tuta-code-doesnt-match")),
            e => super::explain(e),
        })
    }

    /// Adds a security key (`method`: USB or NFC, a phone, Windows Hello)
    /// as a second factor named `name`, once `password` checks out: the key
    /// makes a credential for Tuta's site, Tuta keeps it, and the key signs
    /// in once to show Tuta takes it (two touches). A key Tuta doesn't
    /// take is removed again. Fails with `fido::NeedsPin` where the key
    /// wants its PIN.
    pub fn add_security_key(
        &self,
        name: &str,
        password: &str,
        method: fido::Method,
        pin: Option<String>,
        prompt: Arc<Mutex<fido::Prompt>>,
        cancel: &std::sync::atomic::AtomicBool,
    ) -> Result<()> {
        self.check_password(password)?;
        let manager = AccountManager::new(&self.ctx.entities);
        let existing: Vec<Vec<u8>> = block_on(manager.second_factors())
            .explained()?
            .into_iter()
            .filter_map(|f| f.key_handle)
            .collect();
        let address = self.primary_address()?;
        let creation =
            webauthn::creation_request(&api_origin(), self.auth.user_id(), &address, &existing)?;
        let made = block_on(fido::register_for_site(
            method,
            creation.options,
            &creation.origin,
            &creation.client_data_hash,
            pin.clone(),
            prompt.clone(),
            cancel,
        ))?;
        let key = webauthn::read_registration(
            &made.attestation_object,
            &made.credential_id,
            &creation.rp_id,
        )?;
        let id = block_on(manager.add_webauthn(
            &factor_name(name),
            &key.handle,
            &creation.rp_id,
            &key.public_key,
        ))
        .map_err(|e| match e {
            safe_email_bridge::Error::Invalid(_) => {
                anyhow!(t!("sync-fido-the-key-made-an-odd-credential"))
            }
            e => super::explain(e),
        })?;
        if let Err(e) =
            self.sign_in_with_key(&address, password, &key.handle, method, pin, prompt, cancel)
        {
            // Not kept unless it signs in: a key that can't would lock out.
            let removed = block_on(manager.delete_second_factor(&id)).is_ok();
            return Err(if removed {
                anyhow!(t!("sync-tuta-new-key-removed", why = format!("{e:#}")))
            } else {
                anyhow!(t!("sync-tuta-new-key-not-removed", why = format!("{e:#}")))
            });
        }
        Ok(())
    }

    /// Signs in to the account with `password` and the key `handle` alone,
    /// on a session ended at once, whatever comes of it.
    #[allow(clippy::too_many_arguments)]
    fn sign_in_with_key(
        &self,
        address: &str,
        password: &str,
        handle: &[u8],
        method: fido::Method,
        pin: Option<String>,
        prompt: Arc<Mutex<fido::Prompt>>,
        cancel: &std::sync::atomic::AtomicBool,
    ) -> Result<()> {
        let rest = super::rest_client(crate::sync::proxy::Route::ambient())?;
        let pending = block_on(auth::login(rest, address, password, &client_name(), false))
            .map_err(explain_sign_in)?;
        let tried = (|| {
            let request = webauthn::key_request_for(&pending.challenges, &api_origin(), handle)?;
            let signed = block_on(fido::assert_for_site(
                method,
                request.options,
                &request.origin,
                &request.client_data_json,
                &request.client_data_hash,
                pin,
                prompt,
                cancel,
            ))?;
            let response = auth::WebAuthnResponse {
                key_handle: signed.credential_id,
                client_data: signed.client_data_json,
                authenticator_data: signed.authenticator_data,
                signature: signed.signature,
            };
            block_on(pending.submit_webauthn(&response)).map_err(|e| {
                if matches!(e.status(), Some(400 | 401 | 403 | 404)) {
                    anyhow!(t!("sync-tuta-tuta-didnt-accept-that-security-key"))
                } else {
                    super::explain(e)
                }
            })
        })();
        let _ = block_on(pending.cancel());
        tried
    }

    fn primary_address(&self) -> Result<String> {
        self.mailbox
            .addresses
            .first()
            .cloned()
            .ok_or_else(|| anyhow!(t!("sync-tuta-this-tuta-account-has-no")))
    }

    /// Removes a second factor; the password is checked first.
    pub fn remove_factor(&self, id: &IdTuple, password: &str) -> Result<()> {
        self.check_password(password)?;
        block_on(AccountManager::new(&self.ctx.entities).delete_second_factor(id)).explained()
    }

    /// Runs the key rotations Tuta scheduled, and applies key updates
    /// waiting for this user.
    pub fn rotate_keys(&self) -> Result<Rotated> {
        self.rotations_checked.store(true, Ordering::Relaxed);
        let report = block_on(self.auth.rotate_keys()).explained()?;
        Ok(Rotated::from(&report))
    }

    /// `rotate_keys`, the first time it is asked this session; later
    /// calls do nothing. A failure is left for the next session.
    pub fn rotate_if_scheduled(&self) {
        if self.rotations_checked.swap(true, Ordering::Relaxed) {
            return;
        }
        let _ = block_on(self.auth.rotate_keys());
    }
}

#[cfg(test)]
#[path = "security_tests.rs"]
mod tests;
