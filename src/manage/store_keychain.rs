//! The system keychain entry credentials are kept in, on each system.
use anyhow::{Context, Result};

// The service name predates the Picacho name; keep it so saved credentials
// stay readable.
pub(crate) const SECRET_SERVICE: &str = "com.pinal.native-mail";
#[cfg(not(any(target_os = "ios", target_os = "android", target_family = "wasm")))]
pub fn secret_entry(id: &str) -> Result<keyring::Entry> {
    // Inside Flatpak: the Secret portal's keyring, not the host's whole
    // Secret Service (`portal_keyring`).
    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    if crate::manage::portal_keyring::sandboxed() {
        return Ok(keyring::Entry {
            inner: crate::manage::portal_keyring::entry(SECRET_SERVICE, id),
        });
    }
    keyring::Entry::new(SECRET_SERVICE, id)
        .with_context(|| t!("manage-store-cannot-access-the-system-keychain"))
}
/// The browser keeps them in its storage for the site (`web::secrets`).
#[cfg(target_family = "wasm")]
pub fn secret_entry(id: &str) -> Result<crate::web::secrets::Entry> {
    Ok(crate::web::secrets::Entry::new(SECRET_SERVICE, id)?)
}
/// iOS keeps credentials in the Keychain (Protected Data), in the access
/// group the app shares with its Notification Service Extension
/// (`keychain_share`); Android keeps them in the app's SharedPreferences,
/// encrypted with a key held by the Android Keystore. keyring's own Entry
/// has a default store on neither.
#[cfg(any(target_os = "ios", target_os = "android"))]
pub fn secret_entry(id: &str) -> Result<keyring_core::Entry> {
    static STORE: std::sync::LazyLock<std::result::Result<(), String>> =
        std::sync::LazyLock::new(|| {
            #[cfg(target_os = "ios")]
            let store = crate::manage::keychain_share::ios_store(
                crate::manage::keychain_share::access_group(),
            );
            // Needs ndk-context, which android-activity sets up before android_main.
            #[cfg(target_os = "android")]
            let store = android_native_keyring_store::Store::new();
            store
                .map(|store| keyring_core::set_default_store(store))
                .map_err(|e| e.to_string())
        });
    if let Err(e) = &*STORE {
        anyhow::bail!(t!(
            "manage-store-cannot-access-the-system-keychain-2",
            error = e
        ));
    }
    keyring_core::Entry::new(SECRET_SERVICE, id)
        .with_context(|| t!("manage-store-cannot-access-the-system-keychain"))
}
