//! What a key can be used for: whether mail can be encrypted to it and
//! whether it signs, by its subkeys, or by its primary key where that key's
//! algorithm and flags allow it (RFC 9580 §5.2.3.29). A signature without a
//! Key Flags subpacket, as old keys have, allows whatever the algorithm can.
use super::{
    Keyring, Signer, autocrypt, bound, by_primary, certifies, encryption_subkey, fingerprint,
    has_address, keys, past, primary_expired, v5,
};
use crate::manage::compose_rules::{self, KeyState, Method, Readiness};
use anyhow::{Result, bail};
use pgp::composed::{SignedPublicKey, SignedPublicSubKey, SignedSecretKey};
use pgp::packet::{KeyFlags, PublicKey, Signature, SignatureType, SubpacketData};
use pgp::types::{KeyDetails as _, KeyVersion, SigningKey};

/// What mail to someone is encrypted with.
pub(super) enum Encrypts<'k> {
    Subkey(&'k SignedPublicSubKey),
    Primary(&'k PublicKey),
}

fn newest<'s>(signatures: impl Iterator<Item = &'s Signature>) -> Option<&'s Signature> {
    signatures.max_by_key(|s| s.created().map(|t| t.as_secs()))
}

fn flags(signature: &Signature) -> Option<&KeyFlags> {
    signature
        .config()?
        .hashed_subpackets()
        .find_map(|p| match &p.data {
            SubpacketData::KeyFlags(flags) => Some(flags),
            _ => None,
        })
}

fn encrypting(flags: &KeyFlags) -> bool {
    flags.encrypt_comms() || flags.encrypt_storage()
}

/// Whether a subkey's binding lets it encrypt.
fn binding_encrypts(binding: &Signature) -> bool {
    flags(binding).is_none_or(encrypting)
}

/// Whether the self-signatures in force (the newest on the key, and on each
/// user id not revoked) allow the primary key something: one that says so
/// is enough.
fn primary_allows(key: &SignedPublicKey, allows: impl Fn(&KeyFlags) -> bool) -> bool {
    let own = |s: &&Signature| by_primary(s, key);
    let on_key = key
        .details
        .direct_signatures
        .iter()
        .filter(|s| s.typ() == Some(SignatureType::Key));
    let on_users = key.details.users.iter().filter_map(|u| {
        let counts = |s: &&Signature| {
            own(s) && (certifies(s) || s.typ() == Some(SignatureType::CertRevocation))
        };
        newest(u.signatures.iter().filter(counts)).filter(|s| certifies(s))
    });
    let mut said = newest(on_key.filter(own))
        .into_iter()
        .chain(on_users)
        .filter_map(flags)
        .peekable();
    said.peek().is_none() || said.any(allows)
}

/// Whether a subkey's newest binding lets it encrypt, and it isn't revoked:
/// when it ends (`None`: never).
fn encryption_ends(key: &SignedPublicKey, sub: &SignedPublicSubKey) -> Option<Option<i64>> {
    let of = |typ| sub.signatures.iter().filter(move |s| s.typ() == Some(typ));
    let binding = newest(of(SignatureType::SubkeyBinding))?;
    let revoked = of(SignatureType::SubkeyRevocation).next().is_some();
    if revoked
        || !v5::algorithm_encrypts(&sub.key)
        || !binding_encrypts(binding)
        || !bound(key, sub)
    {
        return None;
    }
    let lasts = binding.key_expiration_time().and_then(|d| d.as_secs());
    Some(lasts.map(|l| i64::from(sub.key.created_at().as_secs()) + i64::from(l)))
}

/// Whether a subkey can be encrypted to now.
pub(super) fn subkey_encrypts(key: &SignedPublicKey, sub: &SignedPublicSubKey) -> bool {
    encryption_ends(key, sub)
        .is_some_and(|end| end.is_none_or(|at| at >= chrono::Utc::now().timestamp()))
}

/// What to encrypt to `key` with: a usable encryption subkey, else the
/// primary key where its algorithm and flags allow it. `None` where mail
/// can't be encrypted to the key.
pub(super) fn encrypts(key: &SignedPublicKey) -> Option<Encrypts<'_>> {
    let primary = || {
        (v5::algorithm_encrypts(&key.primary_key) && primary_allows(key, encrypting))
            .then_some(Encrypts::Primary(&key.primary_key))
    };
    encryption_subkey(key)
        .map(Encrypts::Subkey)
        .or_else(primary)
}

/// Whether `key` is neither revoked nor expired, and mail can be encrypted
/// to it.
pub(super) fn takes_mail(key: &SignedPublicKey) -> bool {
    key.details.revocation_signatures.is_empty() && !primary_expired(key) && encrypts(key).is_some()
}

/// Whether mail can be encrypted to `key`, until when, or why not.
fn state(key: &SignedPublicKey) -> KeyState {
    let ends = keys::expires(key);
    if !key.details.revocation_signatures.is_empty() {
        return KeyState::Revoked;
    }
    if primary_expired(key) {
        return KeyState::Expired { at: ends };
    }
    match encrypts(key) {
        Some(Encrypts::Primary(_)) => KeyState::Usable { expires: ends },
        Some(Encrypts::Subkey(sub)) => {
            let sub_ends = encryption_ends(key, sub).flatten();
            KeyState::Usable {
                expires: ends.into_iter().chain(sub_ends).min(),
            }
        }
        None => {
            // Its encryption subkeys, all ended: renewed, they'd do.
            let ended = key
                .public_subkeys
                .iter()
                .filter_map(|s| encryption_ends(key, s).flatten())
                .max();
            match ended {
                Some(at) => KeyState::Expired { at: Some(at) },
                None if v5::unsupported_encryption(key).is_some() => KeyState::Unsupported,
                None => KeyState::NotForEncryption,
            }
        }
    }
}

/// Of two reasons, the one said: an expired key can be renewed, one that
/// isn't for encryption may get a subkey, a revoked one is given up.
fn said_first(one: KeyState, other: KeyState) -> KeyState {
    let rank = |s: &KeyState| match s {
        KeyState::Usable { .. } => (5, None),
        KeyState::Expired { at } => (4, *at),
        KeyState::Unsupported => (3, None),
        KeyState::NotForEncryption => (2, None),
        KeyState::Revoked => (1, None),
        KeyState::Missing => (0, None),
    };
    if rank(&other) > rank(&one) {
        other
    } else {
        one
    }
}

/// The key of yours that signs: a subkey made for signing, as most keys
/// have, else the primary key where its flags allow it. One that ended signs
/// only without another, as it did: no one could check it. Not LibrePGP's
/// version 5 keys (see `v5`).
pub(super) fn signing_key(key: &SignedSecretKey) -> Result<&dyn SigningKey> {
    v5::ensure_signs(&key.primary_key)?;
    let public = SignedPublicKey::from(key.clone());
    // The key's own copies of its subkeys come after any it has only in public.
    let publics = public.public_subkeys.iter().skip(key.public_subkeys.len());
    let subs = key.secret_subkeys.iter().zip(publics);
    let is_v5 = |sub: &SignedPublicSubKey| sub.key.version() == KeyVersion::V5;
    let signs = |ended: bool| {
        subs.clone().find(|(_, sub)| {
            let of = |typ| sub.signatures.iter().filter(move |s| s.typ() == Some(typ));
            !is_v5(sub)
                && of(SignatureType::SubkeyRevocation).next().is_none()
                && newest(of(SignatureType::SubkeyBinding)).is_some_and(|b| {
                    b.key_flags().sign()
                        && ended == past(sub.key.created_at().as_secs(), b.key_expiration_time())
                })
                && bound(&public, sub)
        })
    };
    if let Some((sub, _)) = signs(false) {
        return Ok(&sub.key);
    }
    if key.primary_key.algorithm().can_sign() && primary_allows(&public, KeyFlags::sign) {
        return Ok(&key.primary_key);
    }
    match signs(true) {
        Some((sub, _)) => Ok(&sub.key),
        None => {
            for sub in &key.secret_subkeys {
                if sub.signatures.iter().any(|b| b.key_flags().sign()) {
                    v5::ensure_signs(&sub.key)?;
                }
            }
            bail!(t!(
                "manage-openpgp-your-key-doesnt-sign",
                key = super::signer_name(&public)
            ))
        }
    }
}

/// Fails where one of `addresses` (none of which can be encrypted to) has a
/// key, saying what is wrong with it.
pub(super) fn ensure_not_unusable(ring: &Keyring, addresses: &[String]) -> Result<()> {
    let states = addresses
        .iter()
        .map(|a| (a.clone(), ring.encryption_state(a)));
    let found = Readiness {
        own_openpgp: true,
        openpgp: states.collect(),
        ..Default::default()
    };
    if found.openpgp.iter().all(|(_, s)| *s == KeyState::Missing) {
        return Ok(());
    }
    let reasons = compose_rules::reasons(&found, Method::OpenPgp).unwrap_or_default();
    bail!(t!("manage-openpgp-cant-be-encrypted", reasons = reasons))
}

/// That mail can't be encrypted to the key of `address`.
pub(super) fn not_for_encryption(address: &str) -> String {
    let reasons = t!("compose-rules-key-not-for-encryption", address = address);
    t!("manage-openpgp-cant-be-encrypted", reasons = reasons)
}

/// Whether signatures `key` makes now would be good.
fn signs(key: &SignedSecretKey) -> bool {
    key.details.revocation_signatures.is_empty()
        && !primary_expired(&SignedPublicKey::from(key.clone()))
        && signing_key(key).is_ok()
}

impl Keyring {
    /// Whether mail can be encrypted to `email` (`key_for`), and until when;
    /// otherwise why not (see `said_first`).
    pub fn encryption_state(&self, email: &str) -> KeyState {
        if let Some(key) = self.key_for(email) {
            return state(&key);
        }
        let others = self
            .each_public()
            .filter(|k| has_address(k, email))
            .map(|k| state(&k));
        let own = self.own_public_keys().into_iter();
        others
            .chain(own.filter(|k| has_address(k, email)).map(|k| state(&k)))
            .fold(KeyState::Missing, said_first)
    }
    /// Your secret key for `email`: one that signs before one that doesn't
    /// (it was revoked, has expired, or isn't for signing), and a version 5
    /// one, which only opens mail, last.
    pub fn own_key(&self, email: &str) -> Option<SignedSecretKey> {
        let mut own = self.own_keys(email);
        let is_v5 = |k: &SignedSecretKey| k.primary_key.version() == KeyVersion::V5;
        let other = || own.iter().position(|k| !is_v5(k));
        let at = own.iter().position(signs).or_else(other).unwrap_or(0);
        (!own.is_empty()).then(|| own.swap_remove(at))
    }
    fn own_keys(&self, email: &str) -> Vec<SignedSecretKey> {
        let mut own = self.secret_keys();
        own.retain(|k| has_address(&SignedPublicKey::from(k.clone()), email));
        own
    }
    /// What signs as `email`: your key here, else your card, else a key here
    /// that doesn't sign, which says why.
    pub(crate) fn signer(&self, email: &str) -> Option<Signer> {
        let key = self.own_key(email);
        let card = || self.own_card(email).cloned().map(Signer::Card);
        match key {
            Some(key) if signs(&key) => Some(Signer::Key(Box::new(key))),
            key => card().or_else(|| key.map(|k| Signer::Key(Box::new(k)))),
        }
    }
    /// Your public key for `email`: of what signs as it.
    pub fn own_public(&self, email: &str) -> Option<SignedPublicKey> {
        self.signer(email).as_ref().and_then(Signer::public)
    }
    /// Your key that your copy of mail from `email` is encrypted to, as
    /// Sent keeps it: the one that signs, else another for the address.
    pub(super) fn own_copy(&self, email: &str) -> Result<Option<SignedPublicKey>> {
        let Some(own) = self.own_public(email) else {
            return Ok(None);
        };
        if encrypts(&own).is_some() {
            return Ok(Some(own));
        }
        let another = self
            .own_public_keys()
            .into_iter()
            .find(|k| has_address(k, email) && takes_mail(k));
        if another.is_none() {
            bail!(t!(
                "manage-openpgp-your-key-cant-be-encrypted-to",
                email = email
            ));
        }
        Ok(another)
    }
    /// Whether a new key can be made for `email`: none of yours signs, nor
    /// would once renewed.
    pub fn needs_own_key(&self, email: &str) -> bool {
        self.own_keys(email)
            .iter()
            .all(|k| !k.details.revocation_signatures.is_empty() || signing_key(k).is_err())
    }
    /// Takes the key a lookup you asked for found: what to say of it, or why
    /// it isn't used.
    pub fn take_lookup(
        &mut self,
        email: &str,
        data: &[u8],
        source: crate::sync::keys::Source,
    ) -> Result<String> {
        let before = self.found_fingerprint(email);
        let label = source.label();
        if self.add_found_from(email, data, source)? {
            let changed = before.is_some_and(|b| self.found_fingerprint(email) != Some(b));
            return Ok(if changed {
                t!(
                    "encryption-found-another-key-for-on",
                    email = email,
                    label = label
                )
            } else {
                t!(
                    "encryption-found-the-key-for-on",
                    email = email,
                    label = label
                )
            });
        }
        let kept = |test: &dyn Fn(&str) -> bool| {
            self.each_public()
                .any(|k| has_address(&k, email) && test(&fingerprint(&*k)))
        };
        bail!(if kept(&|f| !self.found.iter().any(|k| k == f)) {
            t!("encryption-you-already-have-a-key-for-2", email = email)
        } else if kept(&|f| self.checked(f)) {
            t!("encryption-found-key-isnt-the-checked-one", email = email)
        } else if autocrypt::served(data, email).is_some_and(|k| takes_mail(&k)) {
            t!("encryption-found-key-is-gnupgs", email = email)
        } else {
            t!("encryption-found-key-is-no-use", email = email)
        })
    }
    /// Whether the key a lookup from `source` found for `email` stays out, as
    /// the one kept comes before it: mail can be encrypted to that one and not
    /// to it, or only as LibrePGP has it (`v5::rank`). A key that came in mail
    /// alone never keeps one out, as anyone could have sent it, nor does any
    /// keep out what the domain itself vouches for.
    pub(super) fn keeps_out(
        &self,
        email: &str,
        key: &SignedPublicKey,
        source: Option<crate::sync::keys::Source>,
    ) -> bool {
        self.key_for(email).is_some_and(|kept| {
            let fp = fingerprint(&kept);
            fp != fingerprint(key)
                && v5::rank(&kept) < v5::rank(key)
                && source.is_none_or(|s| !s.domain_vouched() && !self.unconfirmed(&fp))
        })
    }
}

#[cfg(test)]
#[path = "usable_tests.rs"]
mod tests;
