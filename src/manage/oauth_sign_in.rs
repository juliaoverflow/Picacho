//! The ways an OAuth account signs in besides the browser: a service
//! account's key (RFC 7523, `oauth::assertion`), and a code entered on
//! another device (RFC 8628, `oauth::device`), chosen or taken where no
//! browser can be opened here.
use super::*;
use crate::sync::oauth::{self, assertion::Credential, device};

impl Backend {
    /// The grant `account`'s sign-in gives: from its service account's key
    /// where it has one, else from another device (`on_device`), else from
    /// the browser, or another device where none can be opened here.
    pub(super) fn oauth_grant(
        &self,
        account: &Account,
        cancel: &Arc<AtomicBool>,
        on_device: bool,
    ) -> Result<oauth::Grant> {
        let kept = kept_extra_scopes(account);
        let more: Vec<&str> = kept.split_whitespace().collect();
        if oauth::assertion::uses_service_account(account) {
            return oauth::assertion::authorize(account, &more);
        }
        if on_device {
            return self.device_grant(account, &more, cancel);
        }
        match oauth::authorize_with(account, &more, cancel.clone()) {
            Err(e)
                if e.downcast_ref::<oauth::NoBrowser>().is_some() && device::offered(account) =>
            {
                self.device_grant(account, &more, cancel)
            }
            other => other,
        }
    }

    fn device_grant(
        &self,
        account: &Account,
        more: &[&str],
        cancel: &Arc<AtomicBool>,
    ) -> Result<oauth::Grant> {
        let shown = |prompt: Option<device::Prompt>| {
            if !cancel.load(Ordering::Relaxed) || prompt.is_none() {
                *self.sign_in_device.lock().unwrap() = prompt;
            }
        };
        device::authorize(account, more, cancel.clone(), &shown)
    }

    /// The code to enter on another device for the running sign-in, while
    /// it waits.
    pub fn sign_in_device(&self) -> Option<device::Prompt> {
        self.sign_in_device.lock().unwrap().clone()
    }

    /// `connect`, signed in on another device: its address shows the code
    /// `sign_in_device` gives.
    pub fn connect_on_device(
        &self,
        account: &Account,
        taken: &[String],
        cancel: Arc<AtomicBool>,
    ) -> Result<Account> {
        self.forget_sign_in();
        self.step(&cancel, SignInStep::Browser);
        ensure!(
            device::offered(account),
            t!("sync-oauth-device-not-offered")
        );
        let grant = self.oauth_grant(account, &cancel, true)?;
        self.redeem(account.clone(), grant, taken, &cancel)
    }

    /// `reconnect`, signed in on another device.
    pub fn reconnect_on_device(
        &self,
        account: &Account,
        cancel: Arc<AtomicBool>,
    ) -> Result<Account> {
        let _route = crate::sync::proxy::scope(&account.id);
        let next = self.signing_in_again(account)?;
        self.connect_on_device(&next, &[], cancel)
    }

    /// The key a sign-in signs with in place of a client secret (a private
    /// key or a service account's), kept in the keychain since; empty where
    /// it has none.
    pub(super) fn kept_signing_key(&self, account: &Account) -> String {
        if account.id.is_empty() {
            return String::new();
        }
        let lock = self.account_lock(&account.id);
        let _operation = lock.lock().unwrap();
        let saved = self
            .saved_credentials(&account.id)
            .map(|s| s.client_secret)
            .unwrap_or_default();
        match Credential::of(&saved) {
            Credential::Key | Credential::ServiceAccount => saved,
            Credential::None | Credential::Secret => String::new(),
        }
    }
}

/// Signing in again, an Outlook account keeps the extra access it was
/// given (OneDrive, for large attachments), asked for again: Microsoft's
/// new sign-in covers only what it names. (Google keeps what was granted,
/// `include_granted_scopes`.) A service account asks again for what it
/// was given.
fn kept_extra_scopes(account: &Account) -> String {
    let outlook = account.provider == Provider::Outlook && account.graph();
    if account.id.is_empty() || !(outlook || oauth::assertion::uses_service_account(account)) {
        return String::new();
    }
    store::read_secret(&account.id)
        .map(|s| s.extra_scopes)
        .unwrap_or_default()
}
