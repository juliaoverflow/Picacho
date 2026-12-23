//! The app lock (Settings → Privacy): a passcode, and optionally Touch ID,
//! Face ID, the phone's fingerprint or face unlock, Windows Hello, or on
//! Linux a fingerprint (fprintd) or the desktop's sign-in (polkit), or a
//! security key (its hmac-secret, `UnlockKey`), asked for when Picacho
//! opens and when it comes back after being away for a while.
//!
//! It guards the window, not the data: mail is still checked, sent and
//! announced while locked, and the background checks run without it. The
//! database is protected at rest by encrypting it (`vault`). The passcode is
//! kept as an Argon2id hash among the preferences, which are inside that
//! database; tries are slowed after a few wrong ones, across restarts.
use super::store::Store;
use anyhow::{Result, bail};
use base64::{Engine, engine::general_purpose::STANDARD as B64};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use unicode_normalization::UnicodeNormalization;
use zeroize::Zeroizing;

/// The preference with the lock's settings (`LockSettings`'s JSON).
pub const PREFERENCE: &str = "app_lock";
/// Wrong passcodes in a row, and when the last was entered.
const FAILURES: &str = "app_lock_failures";
/// Fingerprints not recognized in a row (`biometric::misses`), so
/// restarting Picacho doesn't give the reader more tries.
const BIOMETRIC_MISSES: &str = "app_lock_biometric_misses";
/// The preference that keeps mail out of notifications and widgets
/// ("true" when on).
const HIDE_CONTENTS: &str = "hide_contents";
/// That preference, as last loaded or set, for notifications, which are
/// shown without a store at hand.
static HIDING: AtomicBool = AtomicBool::new(false);
/// Whether the app lock is on, as last loaded or set, for notifications.
static LOCK_ON: AtomicBool = AtomicBool::new(false);

/// Whether notifications and widgets leave out senders, subjects and
/// previews (Settings → Privacy → Hide mail outside Picacho).
pub fn hides_contents(store: &Store) -> bool {
    store.preference(HIDE_CONTENTS).as_deref() == Some("true")
}

/// Turns hiding mail outside Picacho on or off.
pub fn set_hides_contents(store: &Store, on: bool) -> Result<()> {
    if on {
        store.set_preference(HIDE_CONTENTS, "true")?;
    } else {
        store.remove_preference(HIDE_CONTENTS)?;
    }
    HIDING.store(on, Ordering::Relaxed);
    Ok(())
}

/// Loads the setting for `hiding`, once a store is open, and whether the
/// lock is on for `lock_on`.
pub fn load_hiding(store: &Store) {
    HIDING.store(hides_contents(store), Ordering::Relaxed);
    LOCK_ON.store(LockSettings::load(store).enabled(), Ordering::Relaxed);
}

/// Whether notifications may offer buttons that act on mail (archive,
/// delete, reply): not while mail is hidden outside Picacho, nor while the
/// app lock is on, since they work from a locked phone's lock screen and a
/// computer's notification center, past the lock.
pub fn quick_actions() -> bool {
    !HIDING.load(Ordering::Relaxed) && !LOCK_ON.load(Ordering::Relaxed)
}

/// Whether notifications leave out what mail says, as last loaded.
pub fn hiding() -> bool {
    HIDING.load(Ordering::Relaxed)
}

/// Whether this process's window is unlocked: false until the lock screen
/// is passed (or there is no lock), and again from when it locks. A process
/// with no window (the background checks) never unlocks.
static UNLOCKED: AtomicBool = AtomicBool::new(false);

/// Records the window's lock as locked or not (the display's lock screen).
pub fn set_locked(locked: bool) {
    UNLOCKED.store(!locked, Ordering::Release);
    if locked {
        // What an import kept of an archive (contacts, calendars) goes.
        crate::manage::backend::importers::forget_kept_archives(false);
        crate::manage::backend::packed_parts::forget(false);
    }
}

/// Whether what's behind the lock must stay there now: the lock is on and
/// this process's window hasn't been unlocked (or has locked again). For
/// what answers other programs (the desktop's search), which mustn't
/// show mail the lock screen hides.
#[cfg_attr(not(any(target_os = "linux", target_os = "freebsd")), allow(dead_code))]
pub fn locked_now(store: &Store) -> bool {
    #[cfg(test)]
    if let Some(window_locked) = testing::get() {
        return window_locked && LockSettings::load(store).enabled();
    }
    !UNLOCKED.load(Ordering::Acquire) && LockSettings::load(store).enabled()
}

/// Tests' own window lock, for the thread they answer on: the process's
/// (`UNLOCKED`) is shared with the window's tests, which unlock it.
#[cfg(test)]
pub mod testing {
    use std::cell::Cell;

    thread_local! {
        static LOCKED: Cell<Option<bool>> = const { Cell::new(None) };
    }

    pub(super) fn get() -> Option<bool> {
        LOCKED.with(Cell::get)
    }

    /// In effect on this thread until dropped.
    pub struct Guard(());
    impl Drop for Guard {
        fn drop(&mut self) {
            LOCKED.with(|l| l.set(None));
        }
    }

    /// The window as `locked` (or not) on this thread.
    pub fn set(locked: bool) -> Guard {
        LOCKED.with(|l| l.set(Some(locked)));
        Guard(())
    }
}

/// The shortest passcode.
pub const MIN_PASSCODE: usize = 4;
/// Wrong passcodes entered without waiting; each after these doubles the wait.
const FREE_TRIES: u32 = 5;
const FIRST_WAIT: i64 = 30;
const LONGEST_WAIT: i64 = 60 * 60;

/// How long Picacho may be away (in the background, or another app in front)
/// before it locks again: each choice in seconds, with its label.
pub const AFTER_CHOICES: [(u64, &str); 5] = [
    (0, "Immediately"),
    (60, "1 minute"),
    (5 * 60, "5 minutes"),
    (15 * 60, "15 minutes"),
    (60 * 60, "1 hour"),
];

/// The lock's settings.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LockSettings {
    /// The passcode's hash; the lock is off without one.
    #[serde(default)]
    pub passcode: Option<PasscodeHash>,
    /// Touch ID, Face ID, the phone's biometrics, Windows Hello, a
    /// fingerprint (fprintd) or the computer's sign-in (polkit) unlock too.
    #[serde(default)]
    pub biometrics: bool,
    /// Which of those `biometrics` was turned on for (`Biometry::id`):
    /// another found later (a Linux computer whose fingerprints were
    /// removed offers its sign-in dialog instead) stays off until turned
    /// on itself. `None`, from before this was kept: whichever the device
    /// has, as then (one kind per system).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub biometry: Option<String>,
    /// Seconds away before locking again; 0 locks as soon as Picacho is left.
    #[serde(default = "default_after")]
    pub after: u64,
    /// Security keys that unlock too (their hmac-secret).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub security_keys: Vec<UnlockKey>,
    /// What those keys work out their secret of (32 bytes, Base64).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key_salt: Option<String>,
}

/// The most security keys the lock keeps.
pub const MOST_KEYS: usize = crate::sync::fido_secret::MOST_KEYS;
/// HKDF's info for what is kept of a key's secret.
const KEY_CHECK_INFO: &str = "picacho/v1/app-lock-key-check";

/// A security key that unlocks the lock: its credential (`fido_secret`),
/// and a one-way digest of what it works out for the lock's salt, which
/// unlocking compares. Nothing kept here lets anyone work that out.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UnlockKey {
    pub id: String,
    pub name: String,
    credential: String,
    /// Whether the key verified its user when set up (`Candidate`).
    #[serde(default)]
    uv: bool,
    check: String,
    /// When it was set up (Unix seconds).
    pub added: i64,
}

/// What is kept of a security key's secret: HKDF of it.
fn key_check(output: &[u8; 32]) -> Zeroizing<[u8; 32]> {
    super::crypto::hkdf(output, KEY_CHECK_INFO)
}

fn default_after() -> u64 {
    60
}

impl LockSettings {
    pub fn load(store: &Store) -> Self {
        store
            .preference(PREFERENCE)
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_else(|| Self {
                after: default_after(),
                ..Self::default()
            })
    }

    pub fn save(&self, store: &Store) -> Result<()> {
        // The organization's policy keeps the lock on (`manage::policy`).
        if self.passcode.is_none() && super::policy::current().app_lock_required {
            bail!(t!("applock-required-by-organization"));
        }
        LOCK_ON.store(self.enabled(), Ordering::Relaxed);
        if self.passcode.is_none() {
            store.remove_preference(PREFERENCE)?;
            store.remove_preference(FAILURES)?;
            store.remove_preference(BIOMETRIC_MISSES)?;
            LOCK_ON.store(false, Ordering::Relaxed);
            return Ok(());
        }
        store.set_preference(PREFERENCE, &serde_json::to_string(self)?)?;
        LOCK_ON.store(true, Ordering::Relaxed);
        Ok(())
    }

    pub fn enabled(&self) -> bool {
        self.passcode.is_some()
    }

    /// Seconds away before locking again: as chosen, within the longest
    /// the organization's policy allows.
    pub fn effective_after(&self) -> u64 {
        super::policy::current().lock_after(self.after)
    }

    /// Whether being away for `away` locks Picacho again.
    pub fn locks_after(&self, away: Duration) -> bool {
        self.enabled() && away.as_secs() >= self.effective_after()
    }

    /// Whether `passcode` is the lock's passcode.
    pub fn verify(&self, passcode: &str) -> bool {
        self.passcode.as_ref().is_some_and(|h| h.verify(passcode))
    }

    /// Whether a security key may unlock: the lock is on, with keys set up.
    pub fn allows_security_key(&self) -> bool {
        self.enabled() && !self.security_keys.is_empty() && self.key_salt().is_some()
    }

    /// What the keys work out their secret of.
    pub fn key_salt(&self) -> Option<[u8; 32]> {
        B64.decode(self.key_salt.as_deref()?).ok()?.try_into().ok()
    }

    /// The salt a key being set up works its secret out of: the lock's, or
    /// a new one for the first key.
    pub fn salt_for_new_key(&self) -> [u8; 32] {
        self.key_salt().unwrap_or_else(rand::random)
    }

    /// What unlocking asks a security key about.
    pub fn key_candidates(&self) -> Vec<crate::sync::fido_secret::Candidate> {
        self.security_keys
            .iter()
            .filter_map(|k| {
                Some(crate::sync::fido_secret::Candidate {
                    credential_id: B64.decode(&k.credential).ok()?,
                    user_verified: k.uv,
                })
            })
            .collect()
    }

    /// These settings with the key just set up (`enrolled`, its secret of
    /// `salt`) added as `name`.
    pub fn with_key(
        &self,
        salt: &[u8; 32],
        name: &str,
        enrolled: &crate::sync::fido_secret::Enrolled,
        now: i64,
    ) -> Result<Self> {
        if !self.enabled() {
            bail!(t!("applock-turn-on-the-app-lock-in"));
        }
        if self.security_keys.len() >= MOST_KEYS {
            bail!(t!("manage-vault-keys-at-most", most = MOST_KEYS));
        }
        // Another salt: the keys changed while this one was being set up.
        if self.key_salt().is_some_and(|s| s != *salt) {
            bail!(t!("manage-vault-keys-changed-meanwhile"));
        }
        let credential = B64.encode(&enrolled.credential_id);
        if self
            .security_keys
            .iter()
            .any(|k| k.credential == credential)
        {
            bail!(t!("manage-vault-keys-already-set-up"));
        }
        let mut next = self.clone();
        next.key_salt = Some(B64.encode(salt));
        next.security_keys.push(UnlockKey {
            id: uuid::Uuid::new_v4().to_string(),
            name: super::vault_keys::clean_name(name).unwrap_or_default(),
            credential,
            uv: enrolled.user_verified,
            check: B64.encode(&key_check(&enrolled.output)[..]),
            added: now,
        });
        Ok(next)
    }

    /// These settings with the security key `id` named `name`.
    pub fn with_key_name(&self, id: &str, name: &str) -> Result<Self> {
        let Some(name) = super::vault_keys::clean_name(name) else {
            bail!(t!("applock-keys-name-it"));
        };
        let mut next = self.clone();
        let Some(key) = next.security_keys.iter_mut().find(|k| k.id == id) else {
            bail!(t!("fido-secret-this-security-key-isnt-set-up"));
        };
        key.name = name;
        Ok(next)
    }

    /// These settings without the security key `id`.
    pub fn without_key(&self, id: &str) -> Self {
        let mut next = self.clone();
        next.security_keys.retain(|k| k.id != id);
        if next.security_keys.is_empty() {
            next.key_salt = None;
        }
        next
    }

    /// Whether what a security key worked out is that of a key set up.
    pub fn verify_key(&self, derived: &crate::sync::fido_secret::Derived) -> bool {
        if !self.allows_security_key() {
            return false;
        }
        let credential = B64.encode(&derived.credential_id);
        let Some(key) = self
            .security_keys
            .iter()
            .find(|k| k.credential == credential)
        else {
            return false;
        };
        let Ok(expected) = B64.decode(&key.check) else {
            return false;
        };
        constant_time_eq(&key_check(&derived.output)[..], &expected)
    }

    /// Whether the kind of biometrics named `id` (`Biometry::id`) may
    /// unlock: they're on, for that kind (or for whichever, as saved
    /// before kinds were kept).
    pub fn allows_biometry(&self, id: &str) -> bool {
        self.enabled() && self.biometrics && self.biometry.as_deref().is_none_or(|k| k == id)
    }
}

/// A passcode's Argon2id hash, with its salt and settings.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PasscodeHash {
    salt: String,
    hash: String,
    memory_kib: u32,
    iterations: u32,
    parallelism: u32,
}

impl PasscodeHash {
    /// OWASP's suggestion for Argon2id: 19 MiB, two passes. Tenths of a
    /// second on a phone, run off the window's thread.
    const MEMORY_KIB: u32 = 19 * 1024;
    const ITERATIONS: u32 = 2;
    const PARALLELISM: u32 = 1;

    pub fn new(passcode: &str) -> Result<Self> {
        check_passcode(passcode)?;
        let salt = rand::random::<[u8; 16]>();
        let (m, t, p) = (Self::MEMORY_KIB, Self::ITERATIONS, Self::PARALLELISM);
        let hash = derive(passcode, &salt, m, t, p)?;
        Ok(Self {
            salt: B64.encode(salt),
            hash: B64.encode(&hash[..]),
            memory_kib: m,
            iterations: t,
            parallelism: p,
        })
    }

    pub fn verify(&self, passcode: &str) -> bool {
        let (Ok(salt), Ok(expected)) = (B64.decode(&self.salt), B64.decode(&self.hash)) else {
            return false;
        };
        // Settings within reason only: a changed preference mustn't make
        // each try take minutes or all memory.
        if !(8 * 1024..=256 * 1024).contains(&self.memory_kib)
            || !(1..=10).contains(&self.iterations)
            || !(1..=4).contains(&self.parallelism)
        {
            return false;
        }
        let Ok(hash) = derive(
            passcode,
            &salt,
            self.memory_kib,
            self.iterations,
            self.parallelism,
        ) else {
            return false;
        };
        constant_time_eq(hash.as_ref(), &expected)
    }
}

/// Why `passcode` can't be a passcode, if it can't.
pub fn check_passcode(passcode: &str) -> Result<()> {
    if passcode.chars().count() < MIN_PASSCODE {
        bail!(t!(
            "manage-applock-a-passcode-needs-at-least-characters",
            min_passcode = MIN_PASSCODE
        ));
    }
    if passcode.trim() != passcode {
        bail!(t!("manage-applock-a-passcode-cant-begin-or-end"));
    }
    Ok(())
}

fn derive(passcode: &str, salt: &[u8], m: u32, t: u32, p: u32) -> Result<Zeroizing<[u8; 32]>> {
    let params = argon2::Params::new(m, t, p, Some(32)).map_err(|e| anyhow::anyhow!("{e}"))?;
    let hasher = argon2::Argon2::new(argon2::Algorithm::Argon2id, argon2::Version::V0x13, params);
    // The same passcode typed on another keyboard (composed or not) matches.
    let normalized = Zeroizing::new(passcode.nfc().collect::<String>());
    let mut out = Zeroizing::new([0u8; 32]);
    hasher
        .hash_password_into(normalized.as_bytes(), salt, out.as_mut())
        .map_err(|e| anyhow::anyhow!("{e}"))?;
    Ok(out)
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// Fingerprints not recognized in a row, as last saved.
pub fn biometric_misses(store: &Store) -> u32 {
    store
        .preference(BIOMETRIC_MISSES)
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(0)
}

/// Saves how many fingerprints in a row weren't recognized.
pub fn set_biometric_misses(store: &Store, misses: u32) -> Result<()> {
    if misses == 0 {
        if store.preference(BIOMETRIC_MISSES).is_some() {
            store.remove_preference(BIOMETRIC_MISSES)?;
        }
        return Ok(());
    }
    store.set_preference(BIOMETRIC_MISSES, &misses.to_string())
}

/// Wrong passcodes in a row.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Failures {
    pub count: u32,
    /// When the last was entered (Unix seconds).
    pub last: i64,
}

impl Failures {
    pub fn load(store: &Store) -> Self {
        store
            .preference(FAILURES)
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    /// One more wrong passcode, at `now`; saved.
    pub fn record(store: &Store, now: i64) -> Self {
        let mut f = Self::load(store);
        f.count = f.count.saturating_add(1);
        f.last = now;
        if let Ok(json) = serde_json::to_string(&f) {
            let _ = store.set_preference(FAILURES, &json);
        }
        f
    }

    pub fn clear(store: &Store) {
        if store.preference(FAILURES).is_some() {
            let _ = store.remove_preference(FAILURES);
        }
    }

    /// Until when (Unix seconds) another try must wait, if it must.
    pub fn wait_until(&self) -> Option<i64> {
        if self.count < FREE_TRIES {
            return None;
        }
        let doublings = (self.count - FREE_TRIES).min(16);
        let wait = (FIRST_WAIT << doublings).min(LONGEST_WAIT);
        Some(self.last + wait)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_passcode_matches_only_itself() {
        let hash = PasscodeHash::new("2468").unwrap();
        assert!(hash.verify("2468"));
        assert!(!hash.verify("2469"));
        assert!(!hash.verify(""));
        // Composed or decomposed, the same.
        let hash = PasscodeHash::new("caf\u{e9}1").unwrap();
        assert!(hash.verify("cafe\u{301}1"));
        assert!(PasscodeHash::new("123").is_err());
        assert!(PasscodeHash::new(" 1234").is_err());
    }

    #[test]
    fn unreasonable_hash_settings_never_match() {
        let mut hash = PasscodeHash::new("2468").unwrap();
        hash.memory_kib = 4 * 1024 * 1024;
        assert!(!hash.verify("2468"));
    }

    #[test]
    fn a_security_key_set_up_unlocks_and_no_other() {
        use crate::sync::fido_secret::testing::SoftKey;
        let lock = LockSettings {
            passcode: Some(PasscodeHash::new("2468").unwrap()),
            ..LockSettings::default()
        };
        assert!(!lock.allows_security_key());
        let salt = lock.salt_for_new_key();
        let blue = SoftKey::new(1);
        let lock = lock
            .with_key(&salt, "Blue", &blue.enroll(&salt, None).unwrap(), 10)
            .unwrap();
        assert!(lock.allows_security_key());
        assert_eq!(lock.salt_for_new_key(), salt, "the salt is kept");
        let candidates = lock.key_candidates();
        assert_eq!(candidates.len(), 1);
        assert!(lock.verify_key(&blue.derive(&salt, &candidates, None).unwrap()));
        // The right credential but another secret (a reset key, a forged
        // answer) doesn't unlock.
        let mut forged = blue.clone();
        forged.secret = [7; 32];
        assert!(!lock.verify_key(&forged.derive(&salt, &candidates, None).unwrap()));
        // Nor the right key's secret of another salt.
        assert!(!lock.verify_key(&blue.derive(&[3; 32], &candidates, None).unwrap()));
        // The same key isn't set up twice; another salt is refused.
        assert!(
            lock.with_key(&salt, "Again", &blue.enroll(&salt, None).unwrap(), 11)
                .is_err()
        );
        let green = SoftKey::new(2);
        assert!(
            lock.with_key(
                &[9; 32],
                "Green",
                &green.enroll(&[9; 32], None).unwrap(),
                11
            )
            .is_err()
        );
        let lock = lock
            .with_key(&salt, "Green", &green.enroll(&salt, None).unwrap(), 11)
            .unwrap();
        let candidates = lock.key_candidates();
        assert!(lock.verify_key(&green.derive(&salt, &candidates, None).unwrap()));
        // Kept as saved.
        let back: LockSettings =
            serde_json::from_str(&serde_json::to_string(&lock).unwrap()).unwrap();
        assert_eq!(back, lock);
        // Named again, it still unlocks.
        let id = lock.security_keys[1].id.clone();
        let lock = lock.with_key_name(&id, " Spare ").unwrap();
        assert_eq!(lock.security_keys[1].name, "Spare");
        assert!(lock.with_key_name(&id, "").is_err());
        assert!(lock.verify_key(&green.derive(&salt, &candidates, None).unwrap()));
        // Removed, it no longer unlocks; the last takes the salt with it.
        let id = lock.security_keys[0].id.clone();
        let lock = lock.without_key(&id);
        assert!(!lock.verify_key(&blue.derive(&salt, &candidates, None).unwrap()));
        let id = lock.security_keys[0].id.clone();
        let lock = lock.without_key(&id);
        assert!(!lock.allows_security_key() && lock.key_salt.is_none());
        // Nor while the lock is off.
        assert!(
            LockSettings::default()
                .with_key(&salt, "Blue", &blue.enroll(&salt, None).unwrap(), 12)
                .is_err()
        );
    }

    /// The organization's policy keeps the lock on and its time away short.
    #[test]
    fn an_organizations_policy_keeps_the_lock_on_and_short() -> Result<()> {
        let dir = crate::sys::temp_dir().join(format!("picacho-lock-{}", uuid::Uuid::new_v4()));
        let store = Store::open(&dir)?;
        let _policy = crate::manage::policy::testing::set(crate::manage::policy::Policy {
            app_lock_required: true,
            app_lock_max_after: Some(5 * 60),
            ..Default::default()
        });
        let settings = LockSettings {
            passcode: Some(PasscodeHash::new("1357")?),
            after: 60 * 60,
            ..LockSettings::default()
        };
        settings.save(&store)?;
        assert_eq!(
            settings.effective_after(),
            5 * 60,
            "an hour is cut to five minutes"
        );
        assert!(settings.locks_after(Duration::from_secs(5 * 60)));
        assert!(!settings.locks_after(Duration::from_secs(4 * 60)));
        let short = LockSettings {
            after: 60,
            ..settings.clone()
        };
        assert_eq!(short.effective_after(), 60, "shorter is kept");
        // It can't be turned off.
        assert!(LockSettings::default().save(&store).is_err());
        assert!(LockSettings::load(&store).enabled());
        drop(store);
        crate::sys::fs::remove_dir_all(dir)?;
        Ok(())
    }

    #[test]
    fn tries_slow_down_after_a_few_wrong_ones() {
        let f = |count| Failures { count, last: 1000 };
        assert_eq!(f(4).wait_until(), None);
        assert_eq!(f(5).wait_until(), Some(1030));
        assert_eq!(f(6).wait_until(), Some(1060));
        assert_eq!(f(40).wait_until(), Some(1000 + LONGEST_WAIT));
    }

    #[test]
    fn settings_and_failures_are_kept() -> Result<()> {
        let dir = crate::sys::temp_dir().join(format!("picacho-lock-{}", uuid::Uuid::new_v4()));
        let store = Store::open(&dir)?;
        assert!(!LockSettings::load(&store).enabled());
        assert_eq!(LockSettings::load(&store).after, 60);
        let settings = LockSettings {
            passcode: Some(PasscodeHash::new("1357")?),
            biometrics: true,
            biometry: Some("fingerprint".into()),
            after: 0,
            ..LockSettings::default()
        };
        settings.save(&store)?;
        let loaded = LockSettings::load(&store);
        assert_eq!(loaded, settings);
        assert!(loaded.verify("1357"));
        assert!(loaded.allows_biometry("fingerprint"));
        // Turned on for the fingerprint, not for the password dialog.
        assert!(!loaded.allows_biometry("system"));
        // Saved before kinds were kept: whichever the device has.
        let older: LockSettings = serde_json::from_str(&serde_json::to_string(&LockSettings {
            biometry: None,
            ..settings.clone()
        })?)?;
        assert!(older.allows_biometry("touch-id"));
        assert!(
            !LockSettings {
                biometrics: false,
                ..settings.clone()
            }
            .allows_biometry("fingerprint")
        );
        assert!(loaded.locks_after(Duration::ZERO));
        for _ in 0..5 {
            Failures::record(&store, 50);
        }
        assert_eq!(Failures::load(&store).wait_until(), Some(80));
        assert_eq!(biometric_misses(&store), 0);
        set_biometric_misses(&store, 4)?;
        assert_eq!(biometric_misses(&store), 4);
        set_biometric_misses(&store, 0)?;
        assert_eq!(biometric_misses(&store), 0);
        set_biometric_misses(&store, 2)?;
        Failures::clear(&store);
        assert_eq!(Failures::load(&store), Failures::default());
        assert!(!hides_contents(&store));
        set_hides_contents(&store, true)?;
        assert!(hides_contents(&store) && hiding());
        set_hides_contents(&store, false)?;
        assert!(!hides_contents(&store) && !hiding());
        // Turned off: nothing kept.
        Failures::record(&store, 50);
        LockSettings::default().save(&store)?;
        assert!(!LockSettings::load(&store).enabled());
        assert_eq!(Failures::load(&store), Failures::default());
        assert_eq!(biometric_misses(&store), 0);
        drop(store);
        crate::sys::fs::remove_dir_all(dir)?;
        Ok(())
    }
}
