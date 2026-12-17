//! A Tuta account's security from Settings (`sync::tuta::security`): its
//! sessions (others ended), second factors (an authenticator app or a
//! security key added, any removed), the recovery code (shown, or made new) and the key
//! rotations Tuta scheduled (run once a session from the inbox's check,
//! or from Settings).
//!
//! The password Settings asks for is checked against the session's key and
//! used for that one request; the recovery code comes back to the window
//! to be shown, never stored. A new authenticator's secret is held by the
//! window between showing it and the code that confirms it.
//!
//! Key verification (`sync::tuta::verification`): the account's own
//! identity key (fingerprint and QR code), contacts' keys verified by
//! fingerprint or QR code, changed keys found and accepted. The trust kept
//! goes to the keychain with the session (`with_tuta`). A mail's
//! `encryption_auth` says whether TutaCrypt proved its sender.
use super::*;
use crate::manage::model::EncryptionAuth;
pub use crate::sync::tuta::security::{Enrolment, FactorKind, Rotated, Security};
pub use crate::sync::tuta::verification::{
    ContactKey, OwnKey, Scanned, Trust, TrustedContact, shown_fingerprint,
};
use safe_email_bridge::ids::IdTuple;
use zeroize::Zeroizing;

impl Backend {
    fn tuta_secured<T>(
        &self,
        a: &Account,
        work: impl FnOnce(&crate::sync::tuta::Session) -> Result<T>,
    ) -> Result<T> {
        ensure!(a.tuta(), t!("manage-tuta-not-tuta"));
        self.with_tuta_locked(a, work)
    }
    /// What Settings shows of the account's security.
    pub fn tuta_security(&self, a: &Account) -> Result<Security> {
        self.tuta_secured(a, |s| s.security())
    }
    /// Ends another of the account's sessions.
    pub fn tuta_close_session(&self, a: &Account, id: &IdTuple) -> Result<()> {
        self.tuta_secured(a, |s| s.close_session(id))
    }
    /// Ends every session but Picacho's; how many.
    pub fn tuta_close_other_sessions(&self, a: &Account) -> Result<usize> {
        self.tuta_secured(a, |s| s.close_other_sessions())
    }
    /// A new secret for an authenticator app.
    pub fn tuta_begin_authenticator(&self, a: &Account) -> Result<Enrolment> {
        self.tuta_secured(a, |s| Ok(s.begin_authenticator()))
    }
    /// Adds the authenticator once a code from it matches.
    pub fn tuta_add_authenticator(
        &self,
        a: &Account,
        name: &str,
        enrolment: &Enrolment,
        code: &str,
    ) -> Result<()> {
        self.tuta_secured(a, |s| s.add_authenticator(name, enrolment, code))
    }
    /// Adds a security key (`method`) as a second factor, once `password`
    /// checks out; the key is signed in with once before it's kept
    /// (`Session::add_security_key`). `prompt` follows what the key waits
    /// for. Fails with `NeedsPin` where the key wants its PIN.
    #[allow(clippy::too_many_arguments)]
    pub fn tuta_add_security_key(
        &self,
        a: &Account,
        name: &str,
        password: &str,
        method: KeyMethod,
        pin: Option<String>,
        prompt: Arc<Mutex<KeyPrompt>>,
        cancel: Arc<AtomicBool>,
    ) -> Result<()> {
        ensure!(a.tuta(), t!("manage-tuta-not-tuta"));
        // Without the account's lock: the key is waited for for minutes,
        // and the session is shared, so the account's mail goes on.
        let added = self.with_tuta(a, |s| {
            s.add_security_key(name, password, method, pin, prompt.clone(), &cancel)
        });
        *prompt.lock().unwrap_or_else(|e| e.into_inner()) = KeyPrompt::Idle;
        added
    }
    pub fn tuta_remove_factor(&self, a: &Account, id: &IdTuple, password: &str) -> Result<()> {
        self.tuta_secured(a, |s| s.remove_factor(id, password))
    }
    /// The recovery code (`renew`: a new one, the old one stops working).
    pub fn tuta_recovery_code(
        &self,
        a: &Account,
        password: &str,
        renew: bool,
    ) -> Result<Zeroizing<String>> {
        self.tuta_secured(a, |s| {
            if renew {
                s.new_recovery_code(password)
            } else {
                s.recovery_code(password)
            }
        })
    }
    /// Runs the key rotations Tuta scheduled now.
    pub fn tuta_rotate_keys(&self, a: &Account) -> Result<Rotated> {
        self.tuta_secured(a, |s| s.rotate_keys())
    }
    /// The account's identity key; `None` where it has none yet.
    pub fn tuta_own_key(&self, a: &Account) -> Result<Option<OwnKey>> {
        self.tuta_secured(a, |s| s.own_identity_key(&a.email))
    }
    /// Each shared mailbox's identity key, by the name it's listed by.
    pub fn tuta_shared_keys(&self, a: &Account) -> Result<Vec<SharedKey>> {
        self.tuta_secured(a, |s| {
            Ok(s.shared_identity_keys()
                .into_iter()
                .map(|(name, key)| SharedKey {
                    name,
                    key: key.map_err(|e| format!("{e:#}")),
                })
                .collect())
        })
    }
    /// Makes the account's identity key.
    pub fn tuta_create_own_key(&self, a: &Account) -> Result<OwnKey> {
        self.tuta_secured(a, |s| s.create_identity_key(&a.email))
    }
    /// Contacts' keys trusted on this device, changed ones first.
    pub fn tuta_trusted_contacts(&self, a: &Account) -> Result<Vec<TrustedContact>> {
        self.tuta_secured(a, |s| Ok(s.trusted_contacts()))
    }
    /// Checks every trusted contact's key with Tuta.
    pub fn tuta_check_contacts(&self, a: &Account) -> Result<Vec<TrustedContact>> {
        self.tuta_secured(a, |s| s.check_trusted_contacts())
    }
    /// A contact's key at Tuta, beside the one trusted here.
    pub fn tuta_contact_key(&self, a: &Account, address: &str) -> Result<ContactKey> {
        self.tuta_secured(a, |s| s.contact_key(address))
    }
    /// Verifies a contact's key, compared by its fingerprint.
    pub fn tuta_verify_contact(&self, a: &Account, address: &str, fingerprint: &str) -> Result<()> {
        self.tuta_secured(a, |s| s.verify_contact(address, fingerprint))
    }
    /// Takes Tuta's new key for each of `addresses`.
    pub fn tuta_accept_keys(&self, a: &Account, addresses: &[String]) -> Result<()> {
        self.tuta_secured(a, |s| {
            addresses
                .iter()
                .take(crate::sync::tuta::verification::MAX_LISTED)
                .try_for_each(|address| s.accept_new_key(address))
        })
    }
    pub fn tuta_forget_contact_key(&self, a: &Account, address: &str) -> Result<()> {
        self.tuta_secured(a, |s| s.forget_contact_key(address))
    }
    /// Checks the key QR code in a picture of it.
    pub fn tuta_scan_key_picture(&self, a: &Account, picture: &[u8]) -> Result<Scanned> {
        let text = qr_text_in_picture(picture)?;
        self.tuta_scan_key_code(a, &text)
    }
    /// Checks a contact's key QR code, as read by a QR reader.
    pub fn tuta_scan_key_code(&self, a: &Account, text: &str) -> Result<Scanned> {
        self.tuta_secured(a, |s| s.scan_key_code(text))
    }
    /// The recipients of `addresses` whose keys changed since trusted, as
    /// the composer warns of them.
    pub fn tuta_key_changes(&self, a: &Account, addresses: &[String]) -> Result<Vec<String>> {
        self.tuta_secured(a, |s| s.key_changes(addresses))
    }
}

/// The largest picture a key code is read from.
pub const MAX_PICTURE: u64 = 32 * 1024 * 1024;
/// A picture is scaled down to this many pixels a side before it's
/// searched: a code from a screen or a phone's camera still reads.
const SEARCHED_SIDE: u32 = 1600;
/// The most codes in one picture tried.
const MOST_CODES: usize = 8;

/// The text of the QR code in a picture (a screenshot or photo of a
/// contact's key code): one naming an address where there are several.
pub fn qr_text_in_picture(bytes: &[u8]) -> Result<String> {
    use crate::sync::tuta::verification::MAX_QR;
    let none = || anyhow::anyhow!(t!("tuta-keys-no-code-in-picture"));
    ensure!(
        bytes.len() as u64 <= MAX_PICTURE,
        t!("tuta-keys-picture-too-large")
    );
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|_| none())?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(16_384);
    limits.max_image_height = Some(16_384);
    limits.max_alloc = Some(512 * 1024 * 1024);
    reader.limits(limits);
    let picture = reader.decode().map_err(|_| none())?;
    let picture = if picture.width().max(picture.height()) > SEARCHED_SIDE {
        picture.resize(
            SEARCHED_SIDE,
            SEARCHED_SIDE,
            image::imageops::FilterType::Triangle,
        )
    } else {
        picture
    };
    let grey = picture.into_luma8();
    // The decoder reads what the picture says: a panic in it is no code.
    let found = std::panic::catch_unwind(|| {
        let mut prepared = rqrr::PreparedImage::prepare_from_greyscale(
            grey.width() as usize,
            grey.height() as usize,
            |x, y| grey.get_pixel(x as u32, y as u32)[0],
        );
        let mut first = None;
        for grid in prepared.detect_grids().into_iter().take(MOST_CODES) {
            let Ok((_, text)) = grid.decode() else {
                continue;
            };
            if text.len() > MAX_QR {
                continue;
            }
            if text.contains("\"mailAddress\"") {
                return Some(text);
            }
            first.get_or_insert(text);
        }
        first
    })
    .ok()
    .flatten();
    found.ok_or_else(none)
}

/// A picture's bytes from `path`, at most `MAX_PICTURE`.
pub fn read_picture(path: &std::path::Path) -> Result<Vec<u8>> {
    use std::io::Read as _;
    let mut bytes = Vec::new();
    std::fs::File::open(path)?
        .take(MAX_PICTURE + 1)
        .read_to_end(&mut bytes)?;
    ensure!(
        bytes.len() as u64 <= MAX_PICTURE,
        t!("tuta-keys-picture-too-large")
    );
    Ok(bytes)
}

/// A shared mailbox's identity key: `Ok(None)` where it has none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SharedKey {
    pub name: String,
    pub key: Result<Option<OwnKey>, String>,
}

/// What Tuta's `encryptionAuthStatus` says of a mail's sender (§7.8.6).
/// TutaCrypt mail from outside Tuta (`confidential` off) is encrypted by
/// Tuta's own system sender, so its proving that says nothing of the
/// person: only a failure is kept for it. `None` only where nothing was
/// decided yet; a status that proves nothing is `NotProven`.
/// `verified_by_you`: the sender's identity key is one the user verified.
pub fn encryption_auth(
    status: Option<u64>,
    confidential: bool,
    verified_by_you: bool,
) -> Option<EncryptionAuth> {
    use safe_email_bridge::mail::EncryptionAuthStatus as S;
    match status? {
        s if s == S::HybridAuthenticationSucceeded as u64 && confidential => {
            Some(if verified_by_you {
                EncryptionAuth::VerifiedByYou
            } else {
                EncryptionAuth::Verified
            })
        }
        s if s == S::HybridAuthenticationFailed as u64 => Some(EncryptionAuth::Failed),
        s if s == S::RsaDespitePq as u64 && confidential => Some(EncryptionAuth::Downgraded),
        _ => Some(EncryptionAuth::NotProven),
    }
}

/// A recovery code as shown: groups of four hex digits, eight a line.
pub fn shown_recovery_code(code: &str) -> Zeroizing<String> {
    // Written straight into one buffer, so no copy is left unzeroed.
    let mut out = Zeroizing::new(String::with_capacity(code.len() * 5 / 4 + 1));
    for (i, c) in code.chars().filter(|c| !c.is_whitespace()).enumerate() {
        if i > 0 && i % 32 == 0 {
            out.push('\n');
        } else if i > 0 && i % 4 == 0 {
            out.push(' ');
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
#[path = "tuta_security_tests.rs"]
mod tests;
