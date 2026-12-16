//! A Proton account's security (`sync/proton/security.rs`, `kt.rs`):
//! Sentinel, sessions, the sign-in log, address keys, post-quantum keys, and Key
//! Transparency, whose self-audit also runs in the background once a day
//! while the account's events are followed (`proton_audit_if_due`), its
//! failure told as Proton's notices are.
//!
//! Key Transparency's pending commitments (lists published lately, not yet
//! in the log) are kept in the database, already encrypted to the
//! account's own key by the library: `Commitments`, one preference an
//! account, bounded.
use super::*;
use crate::sync::proton::kt::{AddressState, Audit};
pub use crate::sync::proton::security::{KeyMark, PostQuantumDone, Reauth, SecurityShown};
use base64::Engine;
use protected_email_bridge::manage::kt::pending::CommitmentStore;

/// Where an account's pending commitments are kept.
const COMMITMENTS: &str = "proton_kt_commitments:";
/// When an account's self-audit last ran, and what it found.
const AUDITED: &str = "proton_kt_audit:";
/// The most commitment groups kept an account (each a list published).
const MAX_GROUPS: usize = 512;
/// The largest commitment group kept, in bytes (encrypted).
const MAX_BLOB: usize = 64 * 1024;
/// How often the self-audit runs in the background.
const AUDIT_EVERY: i64 = 86_400;
/// How often the background asks whether Key Transparency is on for an
/// account, while it isn't (a request each time).
const ASK_KT_EVERY: std::time::Duration = std::time::Duration::from_secs(3600);

/// When each account was last asked whether its audit is due, by id.
static ASKED: Mutex<Vec<(String, std::time::Instant)>> = Mutex::new(Vec::new());

/// What Settings shows of a Proton account's security.
#[derive(Clone, Debug, Default)]
pub struct SecurityPanel {
    pub shown: SecurityShown,
    /// When Key Transparency's data in this build was taken, and whether
    /// it's still used.
    pub kt_data: (i64, bool),
    /// The last self-audit: when, and what it found.
    pub audit: Option<(i64, AuditSummary)>,
}

/// A self-audit, as kept.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct AuditSummary {
    pub verified: usize,
    pub unverifiable: usize,
    /// What failed: an address and why, or a list published lately.
    pub failures: Vec<String>,
    pub pending: usize,
}
impl From<&Audit> for AuditSummary {
    fn from(a: &Audit) -> Self {
        let count =
            |want: fn(&AddressState) -> bool| a.addresses.iter().filter(|(_, s)| want(s)).count();
        Self {
            verified: count(|s| *s == AddressState::Verified),
            unverifiable: count(|s| *s == AddressState::Unverifiable),
            failures: a
                .addresses
                .iter()
                .filter_map(|(email, s)| match s {
                    AddressState::Failed(why) => Some(format!("{email}: {why}")),
                    _ => None,
                })
                .chain(a.commitments_failed.iter().cloned())
                .take(50)
                .collect(),
            pending: a.pending,
        }
    }
}

/// An account's pending Key Transparency commitments in the database:
/// `{"<user>\n<group>": base64}`. The blobs are encrypted to the account's
/// key before they get here.
pub(super) struct Commitments {
    store: Arc<Store>,
    key: String,
}
impl Commitments {
    pub(super) fn new(store: Arc<Store>, account: &str) -> Self {
        Self {
            store,
            key: format!("{COMMITMENTS}{account}"),
        }
    }
    fn read(&self) -> std::collections::BTreeMap<String, String> {
        self.store
            .preference(&self.key)
            .and_then(|v| serde_json::from_str(&v).ok())
            .unwrap_or_default()
    }
}
fn slot(user: &str, group: &str) -> String {
    format!("{user}\n{group}")
}
impl CommitmentStore for Commitments {
    fn groups(&self, user_id: &str) -> Vec<String> {
        let prefix = slot(user_id, "");
        self.read()
            .keys()
            .filter_map(|k| k.strip_prefix(&prefix).map(str::to_owned))
            .collect()
    }
    fn load(&self, user_id: &str, group: &str) -> Option<Vec<u8>> {
        self.read()
            .get(&slot(user_id, group))
            .and_then(|b| base64::engine::general_purpose::STANDARD.decode(b).ok())
    }
    fn save(&self, user_id: &str, group: &str, blob: Option<Vec<u8>>) {
        if blob.as_ref().is_some_and(|b| b.len() > MAX_BLOB) {
            return;
        }
        let key = slot(user_id, group);
        let saved = self.store.update_preference(&self.key, |current| {
            let mut all: std::collections::BTreeMap<String, String> = current
                .as_deref()
                .and_then(|v| serde_json::from_str(v).ok())
                .unwrap_or_default();
            match &blob {
                Some(b) => {
                    if !all.contains_key(&key) && all.len() >= MAX_GROUPS {
                        // The oldest list's record goes: the audit checks
                        // the newest first.
                        let first = all.keys().next().cloned();
                        if let Some(first) = first {
                            all.remove(&first);
                        }
                    }
                    all.insert(
                        key.clone(),
                        base64::engine::general_purpose::STANDARD.encode(b),
                    );
                }
                None => {
                    all.remove(&key);
                }
            }
            let next = (!all.is_empty()).then(|| serde_json::to_string(&all).unwrap_or_default());
            (next, ())
        });
        if saved.is_err() {
            eprintln!("Picacho: a Key Transparency record couldn't be saved");
        }
    }
}

impl Backend {
    fn commitments(&self, a: &Account) -> Arc<dyn CommitmentStore> {
        self.proton_kt_store(&a.id)
    }
    /// Where Proton account `id`'s Key Transparency records are kept.
    pub(crate) fn proton_kt_store(&self, id: &str) -> Arc<dyn CommitmentStore> {
        Arc::new(Commitments::new(self.store.clone(), id))
    }
    fn last_audit(&self, a: &Account) -> Option<(i64, AuditSummary)> {
        self.store
            .preference(&format!("{AUDITED}{}", a.id))
            .and_then(|v| serde_json::from_str(&v).ok())
    }
    /// What Settings shows of the account's security.
    pub fn proton_security(&self, a: &Account) -> Result<SecurityPanel> {
        use crate::sync::proton::kt;
        let shown = self.proton_secured(a, |s| s.security_shown())?;
        let now = chrono::Utc::now().timestamp();
        Ok(SecurityPanel {
            shown,
            kt_data: (kt::data_taken(), kt::data_current(now)),
            audit: self.last_audit(a),
        })
    }
    fn proton_secured<T>(
        &self,
        a: &Account,
        work: impl FnOnce(&crate::sync::proton::Session) -> Result<T>,
    ) -> Result<T> {
        ensure!(
            a.provider == Provider::Proton,
            t!("manage-proton-extras-proton-only")
        );
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.with_proton(a, work)
    }
    pub fn proton_set_sentinel(&self, a: &Account, on: bool, reauth: Reauth) -> Result<()> {
        self.proton_secured(a, |s| s.set_sentinel(on, reauth))
    }
    pub fn proton_set_log_auth(&self, a: &Account, level: i64, reauth: Reauth) -> Result<()> {
        self.proton_secured(a, |s| s.set_log_auth(level, reauth))
    }
    pub fn proton_clear_sign_in_log(&self, a: &Account) -> Result<()> {
        self.proton_secured(a, |s| s.clear_sign_in_log())
    }
    pub fn proton_revoke_session(&self, a: &Account, uid: &str) -> Result<()> {
        self.proton_secured(a, |s| s.revoke_session(uid))
    }
    pub fn proton_revoke_other_sessions(&self, a: &Account) -> Result<()> {
        self.proton_secured(a, |s| s.revoke_other_sessions())
    }
    pub fn proton_new_key(&self, a: &Account, address: &str, reauth: Reauth) -> Result<()> {
        let store = self.commitments(a);
        self.proton_secured(a, |s| s.new_address_key(address, reauth, Some(store)))
    }
    pub fn proton_primary_key(
        &self,
        a: &Account,
        address: &str,
        key: &str,
        reauth: Reauth,
    ) -> Result<()> {
        let store = self.commitments(a);
        self.proton_secured(a, |s| s.make_key_primary(address, key, reauth, Some(store)))
    }
    pub fn proton_mark_key(
        &self,
        a: &Account,
        address: &str,
        key: &str,
        mark: KeyMark,
        reauth: Reauth,
    ) -> Result<()> {
        let store = self.commitments(a);
        self.proton_secured(a, |s| s.mark_key(address, key, mark, reauth, Some(store)))
    }
    pub fn proton_delete_key(
        &self,
        a: &Account,
        address: &str,
        key: &str,
        reauth: Reauth,
    ) -> Result<()> {
        let store = self.commitments(a);
        self.proton_secured(a, |s| {
            s.delete_address_key(address, key, reauth, Some(store))
        })
    }
    pub fn proton_import_key(
        &self,
        a: &Account,
        address: &str,
        armored: &str,
        passphrase: &str,
        reauth: Reauth,
    ) -> Result<()> {
        let store = self.commitments(a);
        self.proton_secured(a, |s| {
            s.import_address_key(address, armored, passphrase, reauth, Some(store))
        })
    }
    /// Turns on post-quantum keys for the account and its addresses.
    pub fn proton_enable_post_quantum(
        &self,
        a: &Account,
        reauth: Reauth,
    ) -> Result<PostQuantumDone> {
        let store = self.commitments(a);
        self.proton_secured(a, |s| s.enable_post_quantum(reauth, Some(store)))
    }
    pub fn proton_export_key(&self, a: &Account, address: &str, key: &str) -> Result<String> {
        self.proton_secured(a, |s| s.export_public_key(address, key))
    }
    /// Turns the account's Key Transparency setting on or off; turned on,
    /// the self-audit runs at once.
    pub fn proton_set_kt(&self, a: &Account, on: bool) -> Result<()> {
        self.proton_secured(a, |s| s.set_kt(on))?;
        if on {
            self.proton_audit(a)?;
        }
        Ok(())
    }
    /// Runs the self-audit now and keeps what it found.
    pub fn proton_audit(&self, a: &Account) -> Result<AuditSummary> {
        let store = self.commitments(a);
        let audit = self.proton_secured(a, |s| s.self_audit(store))?;
        let summary = AuditSummary::from(&audit);
        let now = chrono::Utc::now().timestamp();
        self.store.set_preference(
            &format!("{AUDITED}{}", a.id),
            &serde_json::to_string(&(now, &summary))?,
        )?;
        Ok(summary)
    }
    /// Runs the self-audit where Key Transparency is on for the account and
    /// it hasn't run for a day; a failure is told as Proton's notices are.
    pub(super) fn proton_audit_if_due(&self, a: &Account) {
        let now = chrono::Utc::now().timestamp();
        if self
            .last_audit(a)
            .is_some_and(|(at, _)| (0..AUDIT_EVERY).contains(&(now - at)))
        {
            return;
        }
        {
            let mut asked = ASKED.lock().unwrap_or_else(|e| e.into_inner());
            if asked
                .iter()
                .any(|(id, at)| *id == a.id && at.elapsed() < ASK_KT_EVERY)
            {
                return;
            }
            asked.retain(|(id, _)| *id != a.id);
            asked.push((a.id.clone(), std::time::Instant::now()));
        }
        if !crate::sync::proton::kt::data_current(now)
            || !self.with_proton(a, |s| s.kt_on()).unwrap_or(false)
        {
            return;
        }
        let before = self.last_audit(a).map(|(_, s)| s.failures);
        let Ok(summary) = self.proton_audit(a) else {
            return;
        };
        if !summary.failures.is_empty()
            && before.as_ref() != Some(&summary.failures)
            && let Some(hear) = self.proton_notice.lock().unwrap().clone()
        {
            hear(
                a,
                t!("manage-proton-kt-audit-failed-title"),
                &summary.failures.join("\n"),
            );
        }
    }
    /// Forgets the account's Key Transparency records (it is removed).
    pub(super) fn forget_proton_kt(&self, a: &Account) {
        let _ = self
            .store
            .remove_preference(&format!("{COMMITMENTS}{}", a.id));
        let _ = self.store.remove_preference(&format!("{AUDITED}{}", a.id));
    }
}

#[cfg(test)]
#[path = "proton_security_tests.rs"]
mod tests;
