//! Proton's Key Transparency: the public log in which Proton commits to
//! every address's keys (signed key lists), so a server handing out keys
//! other than those committed would be caught.
//!
//! - Recipients: before mail is sent, the keys Proton serves for each
//!   recipient are checked against the log (`verify_recipients`). With the
//!   account's Key Transparency setting on (Proton's mail setting `KT`), a
//!   recipient whose keys fail stops the send, as Proton's apps stop
//!   encrypting to them; with it off, nothing is checked.
//! - The account's own addresses (`self_audit`): their key lists' history
//!   in the log is checked, the lists published lately and not yet in it
//!   kept (encrypted to the account's key, `CommitmentStore`) and checked
//!   later, and each address's verified epoch signed and uploaded, as
//!   Proton's apps audit themselves.
//!
//! What the log is checked against (its VRF key, the certificate roots
//! that sign its epochs and the Certificate Transparency logs whose
//! timestamps they carry) is Proton's own, taken from its web client
//! (`kt_data.json`). Like Proton's apps, checks stop once that data is
//! older than `DATA_VALID_FOR`: a later build brings it up to date.
use super::{Explained, Session, block_on};
use anyhow::{Context, Result};
use base64::Engine;
use protected_email_bridge::config::{CtLog, KtConfig, KtMode};
use protected_email_bridge::manage::kt::{
    KtClient,
    audit::{AuditResult, AuditWarning, SelfAudit},
    outbound::{self, KtResult},
    pending::{CommitmentStore, PendingCommitments, RecordOutcome},
};
use std::collections::BTreeMap;
use std::sync::Arc;

/// The log's constants as Proton's web client has them
/// (`packages/key-transparency/lib/constants`).
const DATA: &str = include_str!("kt_data.json");
/// How long after its CT log list was taken the data is trusted (Proton's
/// `KT_DATA_VALIDITY_PERIOD`).
pub const DATA_VALID_FOR: i64 = 70 * 86_400;
/// The most recipients checked for one message.
const MAX_RECIPIENTS: usize = 100;
/// The most addresses audited.
const MAX_ADDRESSES: usize = 1000;
/// How long the account's Key Transparency setting, once asked, is taken
/// as it was (it changes rarely; changed here, it's known at once).
const KT_KNOWN_FOR: std::time::Duration = std::time::Duration::from_secs(300);

#[derive(serde::Deserialize)]
struct Data {
    log_list_timestamp: String,
    vrf_public_key: String,
    base_domain: String,
    roots: BTreeMap<i64, Vec<String>>,
    ct_logs: Vec<Log>,
    exempt_domains: Vec<String>,
}
#[derive(serde::Deserialize)]
struct Log {
    operator: String,
    log_id: String,
    key: String,
}

fn data() -> &'static Data {
    static DATA_PARSED: std::sync::OnceLock<Data> = std::sync::OnceLock::new();
    DATA_PARSED.get_or_init(|| serde_json::from_str(DATA).expect("kt_data.json is valid"))
}

/// When the data's CT log list was taken (Unix seconds).
pub fn data_taken() -> i64 {
    chrono::DateTime::parse_from_rfc3339(&data().log_list_timestamp)
        .map(|t| t.timestamp())
        .unwrap_or(0)
}

/// Whether the data may still be used at `now`.
pub fn data_current(now: i64) -> bool {
    let taken = data_taken();
    taken > 0 && now >= taken - 86_400 && now - taken <= DATA_VALID_FOR
}

fn unhex(s: &str) -> Option<Vec<u8>> {
    if !s.len().is_multiple_of(2) {
        return None;
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(s.get(i..i + 2)?, 16).ok())
        .collect()
}

fn pem_der(pem: &str) -> Option<Vec<u8>> {
    let body: String = pem
        .lines()
        .filter(|l| !l.starts_with("-----"))
        .map(str::trim)
        .collect();
    base64::engine::general_purpose::STANDARD.decode(body).ok()
}

/// The log's configuration at `now`: checks run (`Enforced`, shown where
/// the account's setting is on) while the data is current, none after.
pub fn config(now: i64) -> KtConfig {
    let d = data();
    let b64 = |s: &str| {
        base64::engine::general_purpose::STANDARD
            .decode(s)
            .unwrap_or_default()
    };
    KtConfig {
        mode: if data_current(now) {
            KtMode::Enforced
        } else {
            KtMode::Disabled
        },
        vrf_public_key: unhex(&d.vrf_public_key).unwrap_or_default(),
        base_domain: d.base_domain.clone(),
        root_certificates: d
            .roots
            .iter()
            .map(|(issuer, pems)| (*issuer, pems.iter().filter_map(|p| pem_der(p)).collect()))
            .collect(),
        ct_logs: d
            .ct_logs
            .iter()
            .map(|l| CtLog {
                operator: l.operator.clone(),
                log_id: b64(&l.log_id),
                public_key: b64(&l.key),
            })
            .collect(),
        exempt_domains: d.exempt_domains.clone(),
    }
}

/// How one of the account's addresses stands in the log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AddressState {
    Verified,
    /// No keys, or a history that can't be checked (lists from before the
    /// log): nothing contradicts it.
    Unverifiable,
    Failed(String),
}

/// What a self-audit found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Audit {
    /// Each address audited: (email, state).
    pub addresses: Vec<(String, AddressState)>,
    /// Lists published lately that the log now contradicts.
    pub commitments_failed: Vec<String>,
    /// Lists published lately not in the log yet.
    pub pending: usize,
}

/// A recipient whose keys the log contradicts: their address and why.
pub type Contradicted = (String, String);

impl Session {
    pub(super) fn kt_client(&self) -> KtClient {
        KtClient::new(
            self.ctx.client.clone(),
            Arc::new(config(chrono::Utc::now().timestamp())),
        )
    }
    /// Whether Key Transparency checks run for this account: the data is
    /// current and the account's setting (`KT`) is on.
    /// Asked of Proton at most every `KT_KNOWN_FOR`.
    pub fn kt_on(&self) -> Result<bool> {
        if !data_current(chrono::Utc::now().timestamp()) {
            return Ok(false);
        }
        if let Some((at, on)) = *self.kt_known.lock().unwrap()
            && at.elapsed() < KT_KNOWN_FOR
        {
            return Ok(on);
        }
        let settings = block_on(protected_email_bridge::mobile::mail::api::get_settings(
            &self.ctx.client,
        ))
        .explained()?;
        let on = outbound::visible(KtMode::Enforced, settings.kt());
        *self.kt_known.lock().unwrap() = Some((std::time::Instant::now(), on));
        Ok(on)
    }
    /// The log's client where checks run for this account (`kt_on`).
    pub(crate) fn kt_if_on(&self) -> Result<Option<KtClient>> {
        Ok(self.kt_on()?.then(|| self.kt_client()))
    }
    /// Fails where the log contradicts the keys Proton served for `email`
    /// (`keys`), naming them, as a send refuses.
    pub(crate) fn refuse_unverified(
        &self,
        kt: &KtClient,
        email: &str,
        keys: &protected_email_bridge::mobile::mail::api::AllPublicKeys,
    ) -> Result<()> {
        let hosted_mx = protected_email_bridge::mobile::wire::extra_flag(&keys.extra, "ProtonMX");
        let result = match block_on(outbound::verify_recipient(kt, None, email, keys, hosted_mx)) {
            Ok(selection) => selection.kt,
            Err(e) => KtResult::Failure(e.to_string()),
        };
        match result {
            KtResult::Failure(why) => anyhow::bail!(t!(
                "sync-proton-kt-key-failed",
                address = email.to_owned(),
                why = why
            )),
            _ => Ok(()),
        }
    }
    /// Turns the account's Key Transparency setting on or off.
    pub fn set_kt(&self, on: bool) -> Result<()> {
        use protected_email_bridge::manage::mail_settings::{MailSettingChange, change};
        block_on(change(&self.ctx.client, &MailSettingChange::Kt(on))).explained()?;
        *self.kt_known.lock().unwrap() = Some((std::time::Instant::now(), on));
        Ok(())
    }
    /// The recipients (of `recipients`, not the account's own addresses)
    /// whose served keys the log contradicts, when checks run for this
    /// account; none otherwise. A recipient Proton has no keys for isn't
    /// checked (nothing is encrypted to them); one the check can't be made
    /// for counts as contradicted, as Proton's apps never call it verified.
    pub fn verify_recipients(&self, recipients: &[String]) -> Result<Vec<Contradicted>> {
        if !self.kt_on()? {
            return Ok(Vec::new());
        }
        let kt = self.kt_client();
        let own: Vec<String> = self
            .ctx
            .addresses()
            .into_iter()
            .map(|a| a.email.to_lowercase())
            .collect();
        let mut seen = std::collections::HashSet::new();
        let mut out = Vec::new();
        for r in recipients.iter().take(MAX_RECIPIENTS) {
            let email = r.trim().to_lowercase();
            if email.is_empty() || own.contains(&email) || !seen.insert(email.clone()) {
                continue;
            }
            let keys = match block_on(protected_email_bridge::mobile::mail::api::all_public_keys(
                &self.ctx.client,
                &email,
                None,
            )) {
                Ok(keys) => keys,
                // Proton knows no such address: the send says so itself.
                Err(e) if protected_email_bridge::mobile::api_code(&e) == Some(33102) => continue,
                Err(e) => return Err(super::explain(e)),
            };
            if keys.address.keys.is_empty()
                && keys.catch_all.as_ref().is_none_or(|c| c.keys.is_empty())
            {
                continue;
            }
            let hosted_mx =
                protected_email_bridge::mobile::wire::extra_flag(&keys.extra, "ProtonMX");
            let result = match block_on(outbound::verify_recipient(
                &kt, None, &email, &keys, hosted_mx,
            )) {
                Ok(selection) => selection.kt,
                Err(e) => KtResult::Failure(e.to_string()),
            };
            if let KtResult::Failure(why) = result {
                out.push((email, why));
            }
        }
        Ok(out)
    }
    /// Audits the account's own addresses in the log; `store` keeps the
    /// lists published lately (encrypted to the account's key) until the
    /// log has them.
    pub fn self_audit(&self, store: Arc<dyn CommitmentStore>) -> Result<Audit> {
        use protected_email_bridge::manage::keys::active_keys;
        let kt = self.kt_client();
        anyhow::ensure!(
            kt.enabled(),
            t!(
                "sync-proton-kt-data-old",
                date = data().log_list_timestamp.clone()
            )
        );
        let salted = zeroize::Zeroizing::new(
            base64::engine::general_purpose::STANDARD
                .decode(&self.saved.lock().unwrap().key)
                .ok()
                .with_context(|| t!("sync-proton-sign-in-to-proton-again"))?,
        );
        let ring = self.ctx.user_ring();
        let mut addresses = block_on(protected_email_bridge::manage::addresses::list(
            &self.ctx.client,
        ))
        .explained()?;
        addresses.truncate(MAX_ADDRESSES);
        let with_keys: Vec<_> = addresses
            .into_iter()
            .map(|a| {
                let keys = active_keys(&a, &ring, &salted);
                (a, keys)
            })
            .collect();
        let pending = PendingCommitments::new(store, &self.ctx.user_id());
        let report = block_on(
            SelfAudit {
                kt: &kt,
                pending: &pending,
                user_ring: &ring,
                notation: super::drive::SIG_CONTEXT_NOTATION,
            }
            .run(&with_keys),
        )
        .explained()?;
        let email_of = |id: &str| {
            with_keys
                .iter()
                .find(|(a, _)| a.id == id)
                .map(|(a, _)| a.email.clone())
                .unwrap_or_default()
        };
        Ok(Audit {
            addresses: report
                .addresses
                .iter()
                .map(|(id, r)| {
                    (
                        email_of(id),
                        match r {
                            AuditResult::Success => AddressState::Verified,
                            AuditResult::Warning(
                                AuditWarning::AddressWithoutKeys
                                | AuditWarning::UnverifiableHistory,
                            ) => AddressState::Unverifiable,
                            AuditResult::Failure(why) => AddressState::Failed(why.clone()),
                        },
                    )
                })
                .collect(),
            commitments_failed: report
                .commitments
                .iter()
                .filter_map(|(r, o)| match o {
                    RecordOutcome::Failed(why) => Some(format!("{}: {why}", r.email)),
                    _ => None,
                })
                .collect(),
            pending: report
                .commitments
                .iter()
                .filter(|(_, o)| *o == RecordOutcome::Keep)
                .count(),
        })
    }
}

#[cfg(test)]
#[path = "kt_tests.rs"]
mod tests;
