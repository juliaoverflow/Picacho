//! Credentials on iOS, readable by Picacho's Notification Service Extension
//! too, also while the device is locked.
//!
//! The extension checks the account a push named (`apns_push`), with the
//! account's credentials and the store's key, usually while the phone is in
//! a pocket. Keychain items were made accessible only while the device is
//! unlocked, in the app's own access group: now they're made in the access
//! group the app and the extension share (the app's own ID, which both list
//! in `keychain-access-groups`), accessible after the device's first unlock
//! and never leaving this device (not in backups, not in iCloud), under a
//! service of their own.
//!
//! Items made before are moved over as they're read: the item is written
//! the new way, then the old one removed, so an interruption leaves the
//! secret readable one way or the other. Writes go to the new item and
//! remove any old one; removals remove both.
use keyring_core::api::{Credential, CredentialApi, CredentialStoreApi};
use keyring_core::{Entry, Error, Result};
use std::any::Any;
use std::collections::HashMap;
use std::sync::Arc;

/// The access group the app and its extension share, as the app's
/// Info.plist names it (`PicachoKeychainGroup`: the app's identifier with
/// its team's prefix), handed over by the Swift side before anything reads
/// the keychain.
#[cfg(target_os = "ios")]
static ACCESS_GROUP: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// Sets the shared access group, once, at launch.
#[cfg(target_os = "ios")]
pub fn set_access_group(group: &str) {
    let group = group.trim();
    // `<team prefix>.<bundle ID>`: anything else would be refused by the
    // keychain, or name another app's group.
    if !group.is_empty()
        && group.len() <= 255
        && group.contains('.')
        && group
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
    {
        let _ = ACCESS_GROUP.set(group.to_owned());
    }
}

/// The shared access group, if the Swift side named one.
#[cfg(target_os = "ios")]
pub fn access_group() -> Option<String> {
    ACCESS_GROUP.get().cloned()
}

/// The service new items are made under: the old one with the old items'
/// protection can't hold a second item for the same account.
#[cfg_attr(not(target_os = "ios"), allow(dead_code))]
pub const SHARED_SERVICE: &str = "tech.pinal.picacho.shared";

/// One secret, read from the new item, else the old one (moved over).
pub struct Migrating {
    current: Entry,
    legacy: Option<Entry>,
}

impl Migrating {
    pub fn new(current: Entry, legacy: Option<Entry>) -> Self {
        Self { current, legacy }
    }
}

fn missing(e: &Error) -> bool {
    matches!(e, Error::NoEntry)
}

impl CredentialApi for Migrating {
    fn set_secret(&self, secret: &[u8]) -> Result<()> {
        self.current.set_secret(secret)?;
        if let Some(legacy) = &self.legacy {
            let _ = legacy.delete_credential();
        }
        Ok(())
    }

    fn get_secret(&self) -> Result<Vec<u8>> {
        match self.current.get_secret() {
            Err(e) if missing(&e) => {}
            other => return other,
        }
        let Some(legacy) = &self.legacy else {
            return Err(Error::NoEntry);
        };
        let secret = legacy.get_secret()?;
        // Moved over only once the new item holds it.
        if self.current.set_secret(&secret).is_ok() {
            let _ = legacy.delete_credential();
        }
        Ok(secret)
    }

    fn delete_credential(&self) -> Result<()> {
        let current = self.current.delete_credential();
        let legacy = match &self.legacy {
            Some(l) => l.delete_credential(),
            None => Err(Error::NoEntry),
        };
        match (current, legacy) {
            (Ok(()), _) | (Err(Error::NoEntry), Ok(())) => Ok(()),
            (Err(Error::NoEntry), Err(Error::NoEntry)) => Err(Error::NoEntry),
            (Err(Error::NoEntry), Err(e)) | (Err(e), _) => Err(e),
        }
    }

    fn get_credential(&self) -> Result<Option<Arc<Credential>>> {
        // A specifier: there is a secret behind it, or none.
        self.get_secret().map(|_| None)
    }

    fn get_specifiers(&self) -> Option<(String, String)> {
        self.current.get_specifiers()
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn debug_fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Migrating keychain entry")
    }
}

/// Makes the entries: the new item for (service, user), and the old one.
type Maker = dyn Fn(&str, &str) -> Result<(Entry, Option<Entry>)> + Send + Sync;

/// The credential store `keyring_core` is given: every entry `Migrating`.
pub struct SharedStore {
    make: Box<Maker>,
}

impl SharedStore {
    pub fn new(make: Box<Maker>) -> Arc<Self> {
        Arc::new(Self { make })
    }
}

impl std::fmt::Debug for SharedStore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SharedStore")
    }
}

impl CredentialStoreApi for SharedStore {
    fn vendor(&self) -> String {
        "Picacho's shared keychain".into()
    }

    fn id(&self) -> String {
        "picacho-shared".into()
    }

    fn build(&self, service: &str, user: &str, _: Option<&HashMap<&str, &str>>) -> Result<Entry> {
        let (current, legacy) = (self.make)(service, user)?;
        Ok(Entry::new_with_credential(Arc::new(Migrating::new(
            current, legacy,
        ))))
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// iOS's: the new item in `group` (when known) under `SHARED_SERVICE`,
/// accessible after the first unlock on this device only; the old one as
/// it was made (the app's default group, the old service).
#[cfg(target_os = "ios")]
pub fn ios_store(group: Option<String>) -> Result<Arc<SharedStore>> {
    use apple_native_keyring_store::protected::Store as Protected;
    let mut config = HashMap::new();
    if let Some(group) = group.as_deref().filter(|g| !g.is_empty()) {
        config.insert("access-group", group);
    }
    let shared = Protected::new_with_configuration(&config)?;
    let legacy = Protected::new()?;
    let modifiers = HashMap::from([("access-policy", "AfterFirstUnlockThisDeviceOnly")]);
    Ok(SharedStore::new(Box::new(move |service, user| {
        let current = shared.build(SHARED_SERVICE, user, Some(&modifiers))?;
        let old = legacy.build(service, user, None)?;
        Ok((current, Some(old)))
    })))
}

#[cfg(test)]
mod tests {
    use super::*;
    use keyring_core::api::CredentialStore;

    fn store() -> (Arc<CredentialStore>, Arc<SharedStore>) {
        let mock: Arc<CredentialStore> = keyring_core::mock::Store::new().unwrap();
        let backing = mock.clone();
        let shared = SharedStore::new(Box::new(move |service, user| {
            Ok((
                Entry::new_in_store(&backing, "shared", user)?,
                Some(Entry::new_in_store(&backing, service, user)?),
            ))
        }));
        (mock, shared)
    }

    #[test]
    fn old_items_move_over_as_they_are_read() {
        let (mock, shared) = store();
        let old = Entry::new_in_store(&mock, "old-service", "acct").unwrap();
        old.set_password("hunter2").unwrap();
        let entry = shared.build("old-service", "acct", None).unwrap();
        assert_eq!(entry.get_password().unwrap(), "hunter2");
        // Now in the new item, gone from the old.
        let new = Entry::new_in_store(&mock, "shared", "acct").unwrap();
        assert_eq!(new.get_password().unwrap(), "hunter2");
        assert!(matches!(old.get_password(), Err(Error::NoEntry)));
        assert_eq!(entry.get_password().unwrap(), "hunter2");
    }

    #[test]
    fn writes_and_removals_cover_both() {
        let (mock, shared) = store();
        let old = Entry::new_in_store(&mock, "old-service", "acct").unwrap();
        old.set_password("before").unwrap();
        let entry = shared.build("old-service", "acct", None).unwrap();
        entry.set_password("after").unwrap();
        assert!(matches!(old.get_password(), Err(Error::NoEntry)));
        assert_eq!(entry.get_password().unwrap(), "after");
        old.set_password("stale").unwrap();
        entry.delete_credential().unwrap();
        assert!(matches!(old.get_password(), Err(Error::NoEntry)));
        assert!(matches!(entry.get_password(), Err(Error::NoEntry)));
        assert!(matches!(entry.delete_credential(), Err(Error::NoEntry)));
        let none = shared.build("old-service", "nobody", None).unwrap();
        assert!(matches!(none.get_password(), Err(Error::NoEntry)));
    }
}
