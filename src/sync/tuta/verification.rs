//! Key verification (TutaCrypt, §7.9.3, Appendix A.14): the Ed25519
//! identity keys that sign Tuta users' public keys, and the trust kept in
//! them on this device.
//!
//! - The account's own identity key: its fingerprint (`hex(SHA-256(version
//!   ‖ 0 ‖ key))`, shown in groups of four) and the QR code Tuta's apps scan
//!   (`{"mailAddress": …, "fingerprint": …}`). An account made before
//!   identity keys has none until one is made.
//! - Contacts' identity keys, trusted on first use when mail is first sent
//!   to them, or verified by hand: their fingerprint compared with theirs,
//!   or their QR code's text checked.
//! - Changed keys: a key no longer signed by the identity key trusted here.
//!   Tuta refuses to send to the address until the new key is accepted (or
//!   verified). Those found, while sending or checking, are kept for the
//!   session (`key_changes`).
//!
//! Every change to the trust kept goes to `Kept` (`save_trust`), from
//! where Manage saves it with the account's session in the keychain.
use super::{Explained, Session, block_on};
use anyhow::{Result, anyhow, ensure};
use futures::StreamExt as _;
use safe_email_bridge::ids::IdTuple;
use safe_email_bridge::keys::identity::{
    Fingerprint, QrResult, TrustDatabase, TrustState, public_identity_key,
};

/// The most contacts' keys listed or checked at once.
pub const MAX_LISTED: usize = 200;
/// The most key changes remembered for a session.
const MAX_CHANGES: usize = 1_000;
/// Key lookups asked for at once while checking.
const LOOKUPS_AT_ONCE: usize = 8;
/// The most mails whose senders a mailbox's check looks into.
pub const MOST_SENDERS_CHECKED: usize = 20;
/// The longest QR code text taken (Tuta's is about 120 bytes).
pub const MAX_QR: usize = 1024;
/// The longest address taken (RFC 5321 §4.5.3.1.3).
const MAX_ADDRESS: usize = 254;

/// The account's own identity key, as shown to be compared.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnKey {
    /// The address its QR code names.
    pub address: String,
    pub fingerprint: String,
    pub version: u64,
    /// The QR code's text.
    pub qr: String,
}

/// How a contact's identity key came to be trusted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trust {
    /// Its fingerprint or QR code was checked.
    Verified,
    /// Taken as it was the first time it was needed.
    FirstUse,
}
impl From<TrustState> for Trust {
    fn from(s: TrustState) -> Self {
        match s {
            TrustState::Manual => Trust::Verified,
            TrustState::TrustOnFirstUse => Trust::FirstUse,
        }
    }
}

/// A contact's identity key trusted on this device.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrustedContact {
    pub address: String,
    pub fingerprint: String,
    pub trust: Trust,
    /// Tuta has a key for the address that its trusted key doesn't sign.
    pub changed: bool,
}

/// A contact's identity key as Tuta has it now, against the one trusted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContactKey {
    pub address: String,
    /// Tuta's current one; `None` where the address has no identity key
    /// (not a Tuta user, or an account made before them).
    pub current: Option<String>,
    /// The one trusted here, and how.
    pub trusted: Option<(String, Trust)>,
}
impl ContactKey {
    /// Tuta's key isn't the one trusted here.
    pub fn changed(&self) -> bool {
        matches!((&self.current, &self.trusted), (Some(c), Some((t, _))) if c != t)
    }
}

/// TutaCrypt's check of who sent a mail (`encryptionAuthStatus`), with
/// whether it came from another Tuta user (`confidential`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SenderStatus {
    pub status: Option<u64>,
    pub confidential: bool,
    /// The sender's identity key is one the user verified.
    pub verified_by_you: bool,
}

/// What checking a QR code's text found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Scanned {
    /// It matches: the address is verified now.
    Verified(String),
    /// Not a Tuta key verification code.
    Malformed,
    /// Tuta has no identity key for the address.
    NoKey(String),
    /// It names another key than the one Tuta (or this device) has.
    Mismatch(String),
}

/// An address as the trust database keys it: trimmed, lower case; `None`
/// where it isn't one address.
pub fn normalized(address: &str) -> Option<String> {
    let a = address.trim().to_lowercase();
    let (local, domain) = a.split_once('@')?;
    let ok = a.len() <= MAX_ADDRESS
        && !local.is_empty()
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !domain.contains('@')
        && !a.chars().any(|c| c.is_whitespace() || c.is_control());
    ok.then_some(a)
}

/// A fingerprint as typed or pasted: its hex digits, lower case; `None`
/// where it isn't 64 of them (spaces and line breaks between groups are
/// fine).
pub fn typed_fingerprint(text: &str) -> Option<String> {
    let hex: String = text
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| c.to_ascii_lowercase())
        .collect();
    (hex.len() == 64 && hex.chars().all(|c| c.is_ascii_hexdigit())).then_some(hex)
}

/// A fingerprint shown to be compared: groups of four, eight a line.
pub fn shown_fingerprint(hex: &str) -> String {
    Fingerprint {
        hex: hex.to_owned(),
        version: 0,
    }
    .display()
}

fn fingerprint(version: u64, key: &[u8; 32]) -> Result<String> {
    Ok(Fingerprint::of(version, key).explained()?.hex)
}

/// The contacts in `db`: addresses in order, at most `MAX_LISTED`, those
/// in `changed` marked.
pub fn trusted_contacts(
    db: &TrustDatabase,
    changed: &std::collections::BTreeSet<String>,
) -> Vec<TrustedContact> {
    // The database keeps its entries to itself; its saved form lists them.
    let addresses: Vec<String> = serde_json::to_value(db)
        .ok()
        .and_then(|v| {
            v.get("entries")?
                .as_object()
                .map(|e| e.keys().cloned().collect())
        })
        .unwrap_or_default();
    let mut out: Vec<TrustedContact> = addresses
        .into_iter()
        .filter_map(|address| {
            let e = db.entry(&address)?;
            Some(TrustedContact {
                fingerprint: fingerprint(e.version, &e.key).ok()?,
                trust: e.state.into(),
                changed: changed.contains(&address),
                address,
            })
        })
        .collect();
    // Changed keys first: they stop mail from going out.
    out.sort_by(|a, b| b.changed.cmp(&a.changed).then(a.address.cmp(&b.address)));
    out.truncate(MAX_LISTED);
    out
}

impl Session {
    /// `mail`'s sender check: Tuta's where its sorting stored one, else,
    /// where `check` asks, worked out here as Tuta's apps do while sorting
    /// (not stored at Tuta). A check that can't be made now is none.
    pub(super) async fn sender_status(
        &self,
        client: &safe_email_bridge::mail::MailClient<'_>,
        mail: &safe_email_bridge::mail::Mail,
        keys: &safe_email_bridge::keys::resolve::ResolvedKeys,
        check: bool,
    ) -> SenderStatus {
        let mut status = mail.encryption_auth_status;
        if status.is_none()
            && check
            && !mail.decryption_errors
            && let Some(bucket) = &keys.bucket
        {
            let system_sender = self.ctx.settings.system_sender_address.as_deref();
            status = client
                .encryption_auth_status(mail, bucket, system_sender)
                .await
                .ok()
                .flatten()
                .map(|s| s as u64);
        }
        SenderStatus {
            status,
            confidential: mail.confidential,
            verified_by_you: self.verified_by_you(&mail.sender.address),
        }
    }

    /// The sender checks of mails `ids` (at most `MOST_SENDERS_CHECKED`):
    /// Tuta's, else worked out here. Mails that can't be read now, or whose
    /// check can't be made now (offline, Tuta busy), have none: they're
    /// asked about again with the next check for mail.
    pub fn check_senders(&self, ids: &[IdTuple]) -> Vec<(IdTuple, SenderStatus)> {
        let ids = &ids[..ids.len().min(MOST_SENDERS_CHECKED)];
        if ids.is_empty() {
            return Vec::new();
        }
        block_on(async {
            let client = self.ctx.mail();
            let Ok(loaded) = client.mails(ids).await else {
                return Vec::new();
            };
            let client = &client;
            futures::stream::iter(loaded)
                .map(|(mail, keys)| async move {
                    let status = self.sender_status(client, &mail, &keys, true).await;
                    (mail.id, status)
                })
                .buffer_unordered(LOOKUPS_AT_ONCE)
                .filter(|(_, s)| std::future::ready(s.status.is_some()))
                .collect()
                .await
        })
    }

    /// Whether the user verified `address`'s identity key by hand.
    pub fn verified_by_you(&self, address: &str) -> bool {
        // Read in place: the database isn't copied for one address.
        self.ctx
            .entities
            .keys()
            .update_trust_database(|db| db.state(address) == Some(TrustState::Manual))
    }

    fn trust_db(&self) -> TrustDatabase {
        self.ctx.entities.keys().trust_database()
    }

    /// Hands the trust kept to `Kept`, for Manage to save.
    fn trust_changed(&self) {
        // Into memory, which can't fail.
        let _ = self.ctx.save_trust();
    }

    /// Remembers addresses Tuta found changed keys for (a refused send).
    pub(super) fn note_key_changes(&self, addresses: &[String]) {
        let mut changes = self.key_changes.lock().unwrap();
        for a in addresses.iter().filter_map(|a| normalized(a)) {
            if changes.len() >= MAX_CHANGES {
                break;
            }
            changes.insert(a);
        }
    }

    fn forget_key_change(&self, address: &str) {
        self.key_changes.lock().unwrap().remove(address);
    }

    /// The address of the account's own that `address` names (its primary
    /// address where it names none of them).
    fn own_address(&self, address: &str) -> Result<String> {
        let own = normalized(address).filter(|a| self.mailbox.owns(a));
        own.or_else(|| self.mailbox.addresses.first().and_then(|a| normalized(a)))
            .ok_or_else(|| anyhow!(t!("sync-tuta-this-tuta-account-has-no")))
    }

    /// The account's own identity key; `None` where it has none yet.
    pub fn own_identity_key(&self, address: &str) -> Result<Option<OwnKey>> {
        let address = self.own_address(address)?;
        let keys = self.ctx.entities.keys();
        self.group_identity_key(keys.user_group_id(), address)
    }

    /// `group`'s identity key, its QR code naming `address`; `None` where
    /// it has none.
    fn group_identity_key(&self, group: &str, address: String) -> Result<Option<OwnKey>> {
        let keys = self.ctx.entities.keys();
        let Some(f) = block_on(keys.own_fingerprint(group)).explained()? else {
            return Ok(None);
        };
        Ok(Some(OwnKey {
            qr: f.qr_payload(&address),
            address,
            fingerprint: f.hex,
            version: f.version,
        }))
    }

    /// Each shared mailbox's identity key, by the name it's listed by: what
    /// others compare when they write to its addresses. Only its
    /// administrators can make one, in Tuta's apps.
    pub fn shared_identity_keys(&self) -> Vec<(String, Result<Option<OwnKey>>)> {
        self.shared
            .iter()
            .filter_map(|m| {
                let address = m.addresses.first().and_then(|a| normalized(a))?;
                let key = self.group_identity_key(&m.mail_group, address);
                Some((self.shared_listed_name(m), key))
            })
            .collect()
    }

    /// Makes the account's identity key, as Tuta's apps do for accounts
    /// made before them, and signs its key pairs with it.
    pub fn create_identity_key(&self, address: &str) -> Result<OwnKey> {
        let keys = self.ctx.entities.keys();
        let group = keys.user_group_id().to_owned();
        block_on(keys.create_identity_key(&group, &group)).explained()?;
        self.own_identity_key(address)?
            .ok_or_else(|| anyhow!(t!("sync-tuta-identity-key-not-made")))
    }

    /// The contacts' keys trusted here, changed ones first.
    pub fn trusted_contacts(&self) -> Vec<TrustedContact> {
        let changed = self.key_changes.lock().unwrap().clone();
        trusted_contacts(&self.trust_db(), &changed)
    }

    /// The addresses of `addresses` whose keys changed since trusted, which
    /// Tuta won't send to. Addresses not seen before are trusted now, as
    /// sending would.
    pub fn key_changes(&self, addresses: &[String]) -> Result<Vec<String>> {
        let mut wanted: Vec<String> = addresses.iter().filter_map(|a| normalized(a)).collect();
        wanted.sort();
        wanted.dedup();
        wanted.truncate(MAX_LISTED);
        if wanted.is_empty() {
            return Ok(Vec::new());
        }
        let keys = self.ctx.entities.keys();
        let checked: Vec<(String, safe_email_bridge::Result<_>)> = block_on(
            futures::stream::iter(wanted)
                .map(|a| async move {
                    let found = keys.verified_public_keys(&a).await;
                    (a, found)
                })
                .buffer_unordered(LOOKUPS_AT_ONCE)
                .collect(),
        );
        let mut changed = Vec::new();
        let mut failed = None;
        {
            let mut known = self.key_changes.lock().unwrap();
            for (address, found) in checked {
                match found {
                    Err(safe_email_bridge::Error::KeyVerification(_)) => {
                        if known.len() < MAX_CHANGES {
                            known.insert(address.clone());
                        }
                        changed.push(address);
                    }
                    Ok(_) => {
                        known.remove(&address);
                    }
                    Err(e) => failed = Some(e),
                }
            }
        }
        self.trust_changed();
        // A lookup that failed says nothing either way: only when none
        // could be checked is it an error.
        if changed.is_empty()
            && let Some(e) = failed
        {
            return Err(super::explain(e));
        }
        changed.sort();
        Ok(changed)
    }

    /// Checks every trusted contact's key against Tuta's; the list after.
    pub fn check_trusted_contacts(&self) -> Result<Vec<TrustedContact>> {
        let addresses: Vec<String> = self
            .trusted_contacts()
            .into_iter()
            .map(|c| c.address)
            .collect();
        self.key_changes(&addresses)?;
        Ok(self.trusted_contacts())
    }

    /// `address`'s identity key at Tuta now, and the one trusted here.
    pub fn contact_key(&self, address: &str) -> Result<ContactKey> {
        let address = normalized(address).ok_or_else(|| anyhow!(t!("sync-tuta-not-an-address")))?;
        let current = block_on(public_identity_key(
            self.ctx.entities.rest(),
            &address,
            None,
        ))
        .explained()?
        .map(|(version, key)| fingerprint(version, &key))
        .transpose()?;
        let trusted = self
            .trust_db()
            .entry(&address)
            .map(|e| Ok::<_, anyhow::Error>((fingerprint(e.version, &e.key)?, e.state.into())))
            .transpose()?;
        Ok(ContactKey {
            address,
            current,
            trusted,
        })
    }

    /// Verifies `address`'s key once its fingerprint was compared: only
    /// when Tuta's key is still the one with `fingerprint` (a key changed
    /// meanwhile isn't verified unseen).
    pub fn verify_contact(&self, address: &str, fingerprint_hex: &str) -> Result<()> {
        let address = normalized(address).ok_or_else(|| anyhow!(t!("sync-tuta-not-an-address")))?;
        let compared = typed_fingerprint(fingerprint_hex)
            .ok_or_else(|| anyhow!(t!("sync-tuta-fingerprint-changed")))?;
        let (version, key) = block_on(public_identity_key(
            self.ctx.entities.rest(),
            &address,
            None,
        ))
        .explained()?
        .ok_or_else(|| anyhow!(t!("sync-tuta-no-identity-key", address = address.clone())))?;
        ensure!(
            fingerprint(version, &key)? == compared,
            t!("sync-tuta-fingerprint-changed")
        );
        self.ctx
            .entities
            .keys()
            .update_trust_database(|db| db.verify_manually(&address, &key, version));
        self.forget_key_change(&address);
        self.trust_changed();
        Ok(())
    }

    /// Takes Tuta's current key for `address` in place of the one trusted
    /// (trusted on first use again).
    pub fn accept_new_key(&self, address: &str) -> Result<()> {
        let address = normalized(address).ok_or_else(|| anyhow!(t!("sync-tuta-not-an-address")))?;
        let accepted = block_on(self.ctx.entities.keys().accept_new_identity_key(&address));
        // Removed before the lookup: saved either way.
        self.trust_changed();
        accepted.explained()?;
        self.forget_key_change(&address);
        Ok(())
    }

    /// Forgets the key trusted for `address`; Tuta's is trusted again the
    /// next time it's needed.
    pub fn forget_contact_key(&self, address: &str) -> Result<()> {
        let address = normalized(address).ok_or_else(|| anyhow!(t!("sync-tuta-not-an-address")))?;
        self.ctx
            .entities
            .keys()
            .update_trust_database(|db| db.remove(&address));
        self.forget_key_change(&address);
        self.trust_changed();
        Ok(())
    }

    /// Checks the text of a contact's key QR code (scanned with any QR
    /// reader): a match verifies the address.
    pub fn scan_key_code(&self, text: &str) -> Result<Scanned> {
        let text = text.trim();
        if text.is_empty() || text.len() > MAX_QR {
            return Ok(Scanned::Malformed);
        }
        let named = serde_json::from_str::<serde_json::Value>(text)
            .ok()
            .and_then(|v| v["mailAddress"].as_str().and_then(normalized));
        let Some(address) = named else {
            return Ok(Scanned::Malformed);
        };
        let result = block_on(self.ctx.entities.keys().scan_qr(text)).explained();
        // A first lookup trusts the key on first use: saved either way.
        self.trust_changed();
        Ok(match result? {
            QrResult::Ok => {
                self.forget_key_change(&address);
                Scanned::Verified(address)
            }
            QrResult::Malformed => Scanned::Malformed,
            QrResult::AddressNotFound => Scanned::NoKey(address),
            QrResult::FingerprintMismatch => Scanned::Mismatch(address),
        })
    }
}

#[cfg(test)]
#[path = "verification_tests.rs"]
mod tests;
