//! A Proton account's security, as Proton's settings show it: Proton
//! Sentinel (`HighSecurity`), the sessions signed in to the account (each
//! ended apart, or all but this one), the sign-in log and how much it
//! keeps, the address keys (made, made primary, marked compromised or
//! obsolete, deleted, imported, their public keys exported), each
//! address's end-to-end encryption where Proton lets it be turned off
//! (`address_encryption`), Key Transparency (`kt.rs`), and the
//! post-quantum opt-in (`enable_post_quantum`): v6 keys, ML-KEM and ML-DSA
//! with X25519 and Ed25519, for the account and each address.
//!
//! Changes Proton keeps for a recently confirmed password (its `password`
//! and `locked` scopes) take the password, and the authenticator code
//! where the account has one (`Reauth`): asked of the person, used once
//! for that change, never kept.
use super::{Explained, ProtonError, Session, block_on};
use anyhow::{Context, Result, anyhow, bail, ensure};
use base64::Engine;
use futures::future::BoxFuture;
use protected_email_bridge::{
    api::auth::TwoFactorInfo,
    api::types::Key,
    crypto, keyops,
    manage::{
        Manager, addresses, forwarding,
        keys::{self, AddressKey, FlagChange, KeyManager, SklHook, active_keys, key_flags},
        kt::{
            KtClient,
            pending::{CommitmentStore, KtRecorder, PendingCommitments},
        },
        scopes::{self, ReauthPrompt, Scope, SecondFactor},
        security::{self, SettingChange},
    },
    mobile::core::Address,
};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use zeroize::Zeroizing;

/// The most sessions, sign-in log entries and keys shown.
const MAX_SESSIONS: usize = 200;
const MAX_LOG: usize = 100;
const MAX_KEYS: usize = 100;
/// The most forwardings named in the post-quantum warning.
const MAX_FORWARDINGS: usize = 50;
/// The largest private key imported, in bytes of armor.
const MAX_IMPORTED_KEY: usize = 256 * 1024;
/// Address flags (`ADDRESS_FLAGS`): end-to-end encryption off, unsigned
/// mail expected.
const FLAG_DISABLE_E2EE: i64 = 16;
const FLAG_DISABLE_EXPECTED_SIGNED: i64 = 32;
/// `User.Subscribed`'s mail bit: a paid mail plan.
const SUBSCRIBED_MAIL: i64 = 1;

/// One session signed in to the account.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignedInSession {
    pub uid: String,
    /// The app, as Proton names it.
    pub client: String,
    pub created: i64,
    /// This one (Picacho's own).
    pub current: bool,
    pub revocable: bool,
}

/// One entry of the sign-in log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignInEvent {
    pub time: i64,
    /// What happened (`security::auth_event_name`).
    pub what: &'static str,
    /// Whether it went wrong (a failed or blocked attempt).
    pub failed: bool,
    pub ip: String,
    pub location: String,
    pub device: String,
    pub app: String,
    /// Sentinel judged it (`ProtectionDesc`), where it did.
    pub protection: String,
}

/// One address key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyShown {
    pub id: String,
    pub fingerprint: String,
    /// OpenPGP version (4 or 6).
    pub version: u8,
    pub primary: bool,
    pub active: bool,
    pub compromised: bool,
    pub obsolete: bool,
    /// Others may encrypt to it.
    pub encrypts: bool,
}

/// An address and its keys.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AddressKeys {
    pub id: String,
    pub email: String,
    pub keys: Vec<KeyShown>,
}

/// What the account's Security settings read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SecurityShown {
    /// Proton Sentinel: `None` where the plan doesn't offer it.
    pub sentinel: Option<bool>,
    /// What the sign-in log keeps: 0 nothing, 1 sign-ins, 2 with IP
    /// addresses too.
    pub log_auth: i64,
    pub sessions: Vec<SignedInSession>,
    pub log: Vec<SignInEvent>,
    pub keys: Vec<AddressKeys>,
    /// The Key Transparency setting (Proton's `KT`).
    pub kt: bool,
    /// Whether the account has an authenticator app (a code is asked for
    /// changes that need the password).
    pub two_factor: bool,
    pub post_quantum: PostQuantum,
}

/// The account's post-quantum (v6) keys.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PostQuantum {
    /// Proton's `SupportPgpV6Keys`: the account takes v6 keys.
    pub on: bool,
    /// Addresses with no active v6 key yet.
    pub missing: usize,
    /// Who the end-to-end encrypted forwardings that stop once addresses
    /// have v6 keys go to (forwarding needs the v4 key).
    pub forwardings: Vec<String>,
}

/// What turning on post-quantum keys did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PostQuantumDone {
    /// Addresses whose v6 key wasn't made; turning it on again retries
    /// only these.
    pub failed: usize,
    /// The recovery phrase was set and no longer covers the new key.
    pub phrase_outdated: bool,
}

/// A key change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyMark {
    Compromised(bool),
    Obsolete(bool),
}

/// The password (and authenticator code) for a change Proton keeps for a
/// recently confirmed password, used once.
#[derive(Default)]
pub struct Reauth {
    pub password: Zeroizing<String>,
    pub code: String,
}
impl std::fmt::Debug for Reauth {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Reauth").finish_non_exhaustive()
    }
}

/// `Reauth` as the library asks for it. Proton asking again (a wrong
/// password, a wrong code) cancels, and is said so.
struct Prompt {
    reauth: Reauth,
    asked: AtomicBool,
    wrong: AtomicBool,
    no_code: AtomicBool,
}
impl Prompt {
    fn new(reauth: Reauth) -> Self {
        Self {
            reauth,
            asked: AtomicBool::new(false),
            wrong: AtomicBool::new(false),
            no_code: AtomicBool::new(false),
        }
    }
}
impl ReauthPrompt for Prompt {
    fn password(&self, _: Scope, retry: bool) -> BoxFuture<'_, Option<Zeroizing<Vec<u8>>>> {
        self.asked.store(true, Ordering::Release);
        if retry {
            self.wrong.store(true, Ordering::Release);
        }
        let given = (!retry && !self.reauth.password.is_empty())
            .then(|| Zeroizing::new(self.reauth.password.as_bytes().to_vec()));
        Box::pin(async move { given })
    }
    fn second_factor(&self, info: TwoFactorInfo) -> BoxFuture<'_, Option<SecondFactor>> {
        let code: String = self
            .reauth
            .code
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect();
        let given = (info.totp() && !code.is_empty()).then(|| SecondFactor {
            totp: Some(code),
            fido2: None,
        });
        if given.is_none() {
            self.no_code.store(true, Ordering::Release);
        }
        Box::pin(async move { given })
    }
    fn sso_reauth_token(&self, _: String) -> BoxFuture<'_, Option<String>> {
        Box::pin(async { None })
    }
}

/// A change's failure said plainly: the password it wanted (none given, or
/// a wrong one), the code, or Proton's own reason.
fn refused(prompt: &Prompt, e: ProtonError) -> anyhow::Error {
    let wanted = scopes::missing_scopes(&e).is_some() || e.status() == Some(403);
    if prompt.wrong.load(Ordering::Acquire) {
        return anyhow!(t!("sync-proton-security-wrong-password"));
    }
    if prompt.no_code.load(Ordering::Acquire) {
        return anyhow!(t!("sync-proton-security-needs-code"));
    }
    if wanted && prompt.reauth.password.is_empty() {
        return anyhow!(t!("sync-proton-security-needs-password"));
    }
    if e.api().is_some_and(|a| a.code == 8002) {
        return anyhow!(t!("sync-proton-security-wrong-password"));
    }
    super::explain(e)
}

fn session_of(
    s: &protected_email_bridge::api::types::SessionInfo,
    current: &str,
) -> SignedInSession {
    SignedInSession {
        uid: s.uid.clone(),
        client: if s.localized_client_name.trim().is_empty() {
            s.client_id.clone()
        } else {
            s.localized_client_name.trim().to_owned()
        },
        created: s.create_time,
        current: s.uid == current,
        revocable: s.revocable,
    }
}

fn event_of(log: &security::AuthLog) -> SignInEvent {
    let text = |o: &Option<String>| o.as_deref().unwrap_or_default().trim().to_owned();
    SignInEvent {
        time: log.time,
        what: security::auth_event_name(log.event),
        failed: matches!(log.event, 0 | 3 | 5 | 7 | 9 | 10 | 11),
        ip: log.ip.trim().to_owned(),
        location: text(&log.location),
        device: log.device.trim().to_owned(),
        app: text(&log.app_version),
        protection: text(&log.protection_desc),
    }
}

/// An address's keys as shown: each key of it, with what its signed key
/// list says of it (primary, flags) where the key unlocked.
fn keys_of(address: &Address, active: &[AddressKey]) -> AddressKeys {
    let shown = address
        .keys
        .iter()
        .take(MAX_KEYS)
        .map(|k| key_shown(k, active.iter().find(|a| a.id == k.id)))
        .collect();
    AddressKeys {
        id: address.id.clone(),
        email: address.email.clone(),
        keys: shown,
    }
}

fn key_shown(k: &Key, active: Option<&AddressKey>) -> KeyShown {
    let public = active.map(|a| a.public.clone()).or_else(|| {
        crypto::parse_secret_key(k.private_key.as_bytes())
            .map(|s| s.to_public_key())
            .ok()
            .or_else(|| crypto::parse_public_key(k.private_key.as_bytes()).ok())
    });
    let flags = active.map(|a| a.flags).unwrap_or(k.flags);
    KeyShown {
        id: k.id.clone(),
        fingerprint: public
            .as_ref()
            .map(crypto::fingerprint_hex)
            .unwrap_or_else(|| k.fingerprint.clone())
            .to_uppercase(),
        version: public.as_ref().map(keyops::key_version).unwrap_or(4),
        primary: active.map(|a| a.primary).unwrap_or(k.primary),
        active: k.active,
        compromised: flags & key_flags::NOT_COMPROMISED == 0,
        obsolete: flags & key_flags::NOT_OBSOLETE == 0,
        encrypts: flags & key_flags::NO_ENCRYPT == 0,
    }
}

/// How many addresses have no active v6 key.
fn without_v6(keys: &[AddressKeys]) -> usize {
    keys.iter()
        .filter(|a| !a.keys.iter().any(|k| k.active && k.version == 6))
        .count()
}

/// Whether an address's end-to-end encryption may be turned on (`Some(
/// false)`, it's off) or off (`Some(true)`) here, as Proton's settings
/// allow it (`getAddressFlagsData`): turned off only on a paid plan, for
/// an address elsewhere signing in to Proton (not one brought with its
/// mail) or at a custom domain whose mail doesn't reach Proton; turned
/// back on where it's off, but at an address elsewhere.
pub fn encryption_toggle(kind: i64, flags: i64, proton_mx: bool, paid_mail: bool) -> Option<bool> {
    use protected_email_bridge::api::types::address_type;
    let disabled = flags & FLAG_DISABLE_E2EE != 0;
    let external = kind == address_type::EXTERNAL;
    let custom_without_mx = kind == address_type::CUSTOM && !proton_mx;
    let byoe = flags & protected_email_bridge::mobile::core::ADDRESS_FLAG_BYOE != 0;
    let may_enable = disabled && (!external || custom_without_mx);
    let may_disable = paid_mail && !disabled && ((external && !byoe) || custom_without_mx);
    (may_enable || may_disable).then_some(!disabled)
}

/// The SKL hook that keeps each list published for the self-audit.
fn recorder(
    api: &protected_email_bridge::api::ApiClient,
    user_id: &str,
    ring: &crypto::KeyRing,
    store: Option<Arc<dyn CommitmentStore>>,
) -> Option<Arc<dyn SklHook>> {
    let store = store?;
    let kt = KtClient::new(
        api.clone(),
        Arc::new(super::kt::config(chrono::Utc::now().timestamp())),
    );
    if !kt.enabled() {
        return None;
    }
    let user_key = ring.first().ok()?.public_key();
    Some(Arc::new(KtRecorder {
        kt,
        pending: PendingCommitments::new(store, user_id),
        user_key,
    }))
}

impl Session {
    fn manager(&self, prompt: Option<Arc<dyn ReauthPrompt>>) -> Manager {
        Manager::new(
            self.ctx.client.clone(),
            Arc::new(super::mail_extras::management_config()),
            &self.ctx.user().name,
            prompt,
        )
    }
    fn salted(&self) -> Result<Zeroizing<Vec<u8>>> {
        base64::engine::general_purpose::STANDARD
            .decode(&self.saved.lock().unwrap().key)
            .map(Zeroizing::new)
            .ok()
            .with_context(|| t!("sync-proton-sign-in-to-proton-again"))
    }
    /// The account's addresses, as Proton's key management reads them.
    fn key_addresses(&self) -> Result<Vec<Address>> {
        block_on(addresses::list(&self.ctx.client)).explained()
    }
    fn address_and_keys(&self, address_id: &str) -> Result<(Address, Vec<AddressKey>)> {
        let address = self
            .key_addresses()?
            .into_iter()
            .find(|a| a.id == address_id)
            .with_context(|| t!("sync-proton-security-no-such-address"))?;
        let keys = active_keys(&address, &self.ctx.user_ring(), &self.salted()?);
        Ok((address, keys))
    }
    fn key_manager(
        &self,
        prompt: &Arc<Prompt>,
        store: Option<Arc<dyn CommitmentStore>>,
    ) -> KeyManager {
        let hook = recorder(
            &self.ctx.client,
            &self.ctx.user_id(),
            &self.ctx.user_ring(),
            store,
        );
        KeyManager::new(
            self.manager(Some(prompt.clone() as Arc<dyn ReauthPrompt>)),
            hook,
        )
    }
    /// Addresses and keys changed at Proton: read again for sending.
    fn keys_changed(&self) {
        if let Ok(addresses) = block_on(self.ctx.client.get_addresses()) {
            self.ctx.set_addresses(addresses);
            self.ctx.unlock_address_rings();
        }
    }

    /// Everything the Security settings show.
    pub fn security_shown(&self) -> Result<SecurityShown> {
        let api = &self.ctx.client;
        let settings = block_on(security::get_settings(api)).explained()?;
        let current = self.saved.lock().unwrap().uid.clone();
        let mut sessions: Vec<SignedInSession> = block_on(api.list_sessions())
            .explained()?
            .iter()
            .take(MAX_SESSIONS)
            .map(|s| session_of(s, &current))
            .collect();
        sessions.sort_by_key(|s| (!s.current, std::cmp::Reverse(s.created)));
        let log = self.sign_in_log()?;
        let ring = self.ctx.user_ring();
        let salted = self.salted()?;
        let keys: Vec<AddressKeys> = self
            .key_addresses()?
            .iter()
            .take(MAX_KEYS)
            .map(|a| keys_of(a, &active_keys(a, &ring, &salted)))
            .collect();
        let kt = block_on(protected_email_bridge::mobile::mail::api::get_settings(api))
            .map(|s| s.kt() == 1)
            .unwrap_or(false);
        let post_quantum = self.post_quantum_shown(settings.supports_v6_keys(), &keys);
        Ok(SecurityShown {
            sentinel: (settings.high_security.eligible != 0)
                .then_some(settings.high_security.value != 0),
            log_auth: settings.log_auth,
            sessions,
            log,
            keys,
            kt,
            two_factor: settings.two_factor.enabled & security::TWO_FACTOR_TOTP != 0,
            post_quantum,
        })
    }
    fn post_quantum_shown(&self, on: bool, keys: &[AddressKeys]) -> PostQuantum {
        let missing = without_v6(keys);
        // Only asked while turning it on is still offered.
        let forwardings = if !on || missing > 0 {
            block_on(forwarding::outgoing(&self.ctx.client, None))
                .map(|all| {
                    keys::forwardings_broken_by_v6(&all)
                        .into_iter()
                        .take(MAX_FORWARDINGS)
                        .map(|f| f.forwardee_email.clone())
                        .collect()
                })
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        PostQuantum {
            on,
            missing,
            forwardings,
        }
    }
    /// The newest page of the sign-in log.
    fn sign_in_log(&self) -> Result<Vec<SignInEvent>> {
        let v = self.pim_get(
            "/core/v4/logs/auth",
            &[("Page", "0".into()), ("PageSize", MAX_LOG.to_string())],
        )?;
        let logs: Vec<security::AuthLog> = v
            .get("Logs")
            .cloned()
            .map(serde_json::from_value)
            .transpose()?
            .unwrap_or_default();
        Ok(logs.iter().take(MAX_LOG).map(event_of).collect())
    }
    /// Runs a settings change that may want the password.
    fn change(&self, change: SettingChange, reauth: Reauth) -> Result<()> {
        let prompt = Arc::new(Prompt::new(reauth));
        let manager = self.manager(Some(prompt.clone() as Arc<dyn ReauthPrompt>));
        block_on(security::change_setting(&manager, &change))
            .map(|_| ())
            .map_err(|e| refused(&prompt, e))
    }
    /// Proton Sentinel on or off.
    pub fn set_sentinel(&self, on: bool, reauth: Reauth) -> Result<()> {
        self.change(SettingChange::HighSecurity(on), reauth)
    }
    /// What the sign-in log keeps: 0 nothing, 1 sign-ins, 2 with IP
    /// addresses too.
    pub fn set_log_auth(&self, level: i64, reauth: Reauth) -> Result<()> {
        ensure!(
            (0..=2).contains(&level),
            t!("sync-proton-security-no-such-level")
        );
        self.change(SettingChange::LogAuth(level), reauth)
    }
    pub fn clear_sign_in_log(&self) -> Result<()> {
        block_on(security::clear_auth_log(&self.ctx.client)).explained()
    }
    /// Ends another session (this one ends by removing the account).
    pub fn revoke_session(&self, uid: &str) -> Result<()> {
        ensure!(
            uid != self.saved.lock().unwrap().uid,
            t!("sync-proton-security-not-this-session")
        );
        ensure!(
            !uid.is_empty()
                && uid
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_'),
            t!("sync-proton-security-no-such-session")
        );
        block_on(self.ctx.client.revoke_session(uid)).explained()
    }
    /// Ends every session but this one.
    pub fn revoke_other_sessions(&self) -> Result<()> {
        block_on(self.ctx.client.revoke_all_sessions()).explained()
    }

    /// Turns on post-quantum keys (`KeyManager::enable_post_quantum`): a
    /// v6 user key, made primary, and a v6 key for each address without
    /// one. Run again, it makes only the keys still missing.
    pub fn enable_post_quantum(
        &self,
        reauth: Reauth,
        store: Option<Arc<dyn CommitmentStore>>,
    ) -> Result<PostQuantumDone> {
        use protected_email_bridge::manage::{keys::PostQuantumContext, recovery::phrase_status};
        use protected_email_bridge::mobile::core::user_role;
        let api = &self.ctx.client;
        let salted = self.salted()?;
        let prompt = Arc::new(Prompt::new(reauth));
        // Adding the user key wants the password, and the library sends
        // that request without asking for it, so it's confirmed first.
        let elevated = block_on(
            self.manager(Some(prompt.clone() as Arc<dyn ReauthPrompt>))
                .elevate(),
        )
        .map_err(|e| refused(&prompt, e))?;
        if !elevated {
            bail!(if prompt.wrong.load(Ordering::Acquire) {
                t!("sync-proton-security-wrong-password")
            } else if prompt.no_code.load(Ordering::Acquire) {
                t!("sync-proton-security-needs-code")
            } else {
                t!("sync-proton-security-needs-password")
            });
        }
        let user = block_on(protected_email_bridge::mobile::core::get_user(api)).explained()?;
        let mut user_keys: Vec<(String, crypto::UnlockedKey)> = user
            .keys
            .iter()
            .filter(|k| k.active)
            .filter_map(|k| {
                crypto::UnlockedKey::unlock(&k.private_key, &salted)
                    .ok()
                    .map(|u| (k.id.clone(), u.with_primary(k.primary)))
            })
            .collect();
        ensure!(
            !user_keys.is_empty(),
            t!("sync-proton-sign-in-to-proton-again")
        );
        user_keys.sort_by_key(|(_, k)| !k.is_primary());
        let addresses = self.key_addresses()?;
        let org = if user.role == user_role::ADMIN {
            block_on(protected_email_bridge::mobile::org::organization_keys(api)).ok()
        } else {
            None
        };
        let ring = self.ctx.user_ring();
        let primary = self
            .ctx
            .primary_address()
            .and_then(|p| addresses.iter().find(|a| a.id == p.id));
        let primary_keys = primary
            .map(|a| active_keys(a, &ring, &salted))
            .unwrap_or_default();
        let grant_source = primary.zip(primary_keys.iter().find_map(|k| k.unlocked.as_ref()));
        let kt = self.kt_client();
        let ctx = PostQuantumContext {
            user_keys: &user_keys,
            org_keys: org.as_ref(),
            // Picacho keeps no recovery file of its own to replace.
            recovery_file: false,
            grant_source: grant_source.map(|(a, k)| (a.id.as_str(), k)),
            kt: kt.enabled().then_some(&kt),
        };
        let result = block_on(
            self.key_manager(&prompt, store)
                .enable_post_quantum(&salted, &ctx, &addresses, &salted),
        );
        // Whatever was made, the keys are read again before any error is said.
        if let Ok(u) = block_on(api.get_user()) {
            self.ctx.set_user(u);
            let _ = self.ctx.reunlock_user_ring();
        }
        self.keys_changed();
        let done = result.map_err(|e| refused(&prompt, e))?;
        Ok(PostQuantumDone {
            failed: done.failed.len(),
            phrase_outdated: done.user_key_id.is_some()
                && user.mnemonic_status == phrase_status::SET,
        })
    }

    /// Makes a new key for an address; it becomes the primary one.
    pub fn new_address_key(
        &self,
        address_id: &str,
        reauth: Reauth,
        store: Option<Arc<dyn CommitmentStore>>,
    ) -> Result<()> {
        let (address, keys) = self.address_and_keys(address_id)?;
        let prompt = Arc::new(Prompt::new(reauth));
        let ring = self.ctx.user_ring();
        block_on(
            self.key_manager(&prompt, store)
                .create_address_key(&address, &keys, &ring, 4, None, None),
        )
        .map_err(|e| refused(&prompt, e))?;
        self.keys_changed();
        Ok(())
    }
    /// Makes a key the address's primary one (mail is encrypted to it).
    pub fn make_key_primary(
        &self,
        address_id: &str,
        key_id: &str,
        reauth: Reauth,
        store: Option<Arc<dyn CommitmentStore>>,
    ) -> Result<()> {
        let (address, keys) = self.address_and_keys(address_id)?;
        let key = keys
            .iter()
            .find(|k| k.id == key_id)
            .with_context(|| t!("sync-proton-security-key-not-usable"))?;
        ensure!(
            key.flags & key_flags::NOT_COMPROMISED != 0,
            t!("sync-proton-security-compromised-not-primary")
        );
        let prompt = Arc::new(Prompt::new(reauth));
        block_on(
            self.key_manager(&prompt, store)
                .set_primary(&address, &keys, key_id, true),
        )
        .map_err(|e| refused(&prompt, e))?;
        self.keys_changed();
        Ok(())
    }
    /// Marks a key compromised (Proton stops trusting its signatures and
    /// no one encrypts to it) or obsolete (no one encrypts to it), or
    /// takes the mark back.
    pub fn mark_key(
        &self,
        address_id: &str,
        key_id: &str,
        mark: KeyMark,
        reauth: Reauth,
        store: Option<Arc<dyn CommitmentStore>>,
    ) -> Result<()> {
        let (address, keys) = self.address_and_keys(address_id)?;
        let key = keys
            .iter()
            .find(|k| k.id == key_id)
            .with_context(|| t!("sync-proton-security-key-not-usable"))?;
        if matches!(mark, KeyMark::Compromised(true) | KeyMark::Obsolete(true)) {
            ensure!(!key.primary, t!("sync-proton-security-primary-stays"));
        }
        let change = match mark {
            KeyMark::Compromised(true) => FlagChange::MarkCompromised,
            KeyMark::Compromised(false) => FlagChange::MarkNotCompromised,
            KeyMark::Obsolete(true) => FlagChange::MarkObsolete,
            KeyMark::Obsolete(false) => FlagChange::MarkNotObsolete,
        };
        let prompt = Arc::new(Prompt::new(reauth));
        block_on(
            self.key_manager(&prompt, store)
                .change_flags(&address, &keys, key_id, change),
        )
        .map_err(|e| refused(&prompt, e))?;
        self.keys_changed();
        Ok(())
    }
    /// Deletes a key that isn't the address's primary one. Mail encrypted
    /// to it can't be read afterwards.
    pub fn delete_address_key(
        &self,
        address_id: &str,
        key_id: &str,
        reauth: Reauth,
        store: Option<Arc<dyn CommitmentStore>>,
    ) -> Result<()> {
        let (address, keys) = self.address_and_keys(address_id)?;
        ensure!(
            !keys.iter().any(|k| k.id == key_id && k.primary),
            t!("sync-proton-security-primary-stays")
        );
        let prompt = Arc::new(Prompt::new(reauth));
        block_on(
            self.key_manager(&prompt, store)
                .delete_address_key(&address, &keys, key_id),
        )
        .map_err(|e| refused(&prompt, e))?;
        self.keys_changed();
        Ok(())
    }
    /// Imports a private key (armored, with its passphrase) for an
    /// address: Proton protects it with a key of its own.
    pub fn import_address_key(
        &self,
        address_id: &str,
        armored: &str,
        passphrase: &str,
        reauth: Reauth,
        store: Option<Arc<dyn CommitmentStore>>,
    ) -> Result<()> {
        let armored = armored.trim();
        ensure!(
            !armored.is_empty()
                && armored.len() <= MAX_IMPORTED_KEY
                && armored.contains("-----BEGIN PGP PRIVATE KEY BLOCK-----"),
            t!("sync-proton-security-not-a-private-key")
        );
        let (address, keys) = self.address_and_keys(address_id)?;
        let prompt = Arc::new(Prompt::new(reauth));
        let ring = self.ctx.user_ring();
        block_on(self.key_manager(&prompt, store).import_address_key(
            &address,
            &keys,
            &ring,
            armored,
            passphrase.as_bytes(),
        ))
        .map_err(|e| match e {
            ProtonError::KeyUnlock => anyhow!(t!("sync-proton-security-key-passphrase-wrong")),
            ProtonError::Crypto(why) | ProtonError::Pgp(why) => {
                anyhow!(t!("sync-proton-security-key-unreadable", why = why))
            }
            e => refused(&prompt, e),
        })?;
        self.keys_changed();
        Ok(())
    }
    /// An address key's public key, armored.
    pub fn export_public_key(&self, address_id: &str, key_id: &str) -> Result<String> {
        let address = self
            .key_addresses()?
            .into_iter()
            .find(|a| a.id == address_id)
            .with_context(|| t!("sync-proton-security-no-such-address"))?;
        let key = address
            .keys
            .iter()
            .find(|k| k.id == key_id)
            .with_context(|| t!("sync-proton-security-key-not-usable"))?;
        let public = crypto::parse_secret_key(key.private_key.as_bytes())
            .map(|s| s.to_public_key())
            .or_else(|_| crypto::parse_public_key(key.private_key.as_bytes()))
            .explained()?;
        crypto::armored_public_key(&public).explained()
    }

    /// Each of the account's addresses whose end-to-end encryption may be
    /// changed here, with whether it's on (`encryption_toggle`).
    pub fn address_encryption(&self) -> Result<Vec<(String, bool)>> {
        let user = block_on(protected_email_bridge::mobile::core::get_user(
            &self.ctx.client,
        ))
        .explained()?;
        let paid = user.subscribed & SUBSCRIBED_MAIL != 0;
        Ok(self
            .key_addresses()?
            .iter()
            .filter_map(|a| {
                let mx = protected_email_bridge::mobile::wire::extra_flag(&a.extra, "ProtonMX");
                encryption_toggle(a.kind, a.flags, mx, paid).map(|on| (a.email.to_lowercase(), on))
            })
            .collect())
    }
    /// Turns end-to-end encryption to an address on or off (its keys'
    /// `NO_ENCRYPT` flag and Proton's address flag), as Proton's address
    /// settings do. Whether unsigned mail is expected stays as it is.
    pub fn set_address_encryption(
        &self,
        email: &str,
        on: bool,
        store: Option<Arc<dyn CommitmentStore>>,
    ) -> Result<()> {
        let user = block_on(protected_email_bridge::mobile::core::get_user(
            &self.ctx.client,
        ))
        .explained()?;
        let paid = user.subscribed & SUBSCRIBED_MAIL != 0;
        let address = self
            .key_addresses()?
            .into_iter()
            .find(|a| a.email.eq_ignore_ascii_case(email.trim()))
            .with_context(|| t!("sync-proton-security-no-such-address"))?;
        let mx = protected_email_bridge::mobile::wire::extra_flag(&address.extra, "ProtonMX");
        match encryption_toggle(address.kind, address.flags, mx, paid) {
            Some(now) if now == on => return Ok(()),
            Some(_) => {}
            None => bail!(t!("sync-proton-security-encryption-fixed")),
        }
        let keys = active_keys(&address, &self.ctx.user_ring(), &self.salted()?);
        let sign = address.flags & FLAG_DISABLE_EXPECTED_SIGNED == 0;
        let prompt = Arc::new(Prompt::new(Reauth::default()));
        block_on(
            self.key_manager(&prompt, store)
                .set_address_encryption(&address, &keys, on, sign),
        )
        .map_err(|e| refused(&prompt, e))?;
        self.keys_changed();
        Ok(())
    }
}

#[cfg(test)]
#[path = "security_tests.rs"]
mod tests;
