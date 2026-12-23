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

    /// The TLS settings for the web servers `secret`'s sign-in is sent to:
    /// the account's (`account_tls`), showing the certificate the access
    /// token is bound to (RFC 8705 §3) where it is to one. Only one can be
    /// shown, and the token is no use with another.
    pub(super) fn token_tls(
        &self,
        a: &Account,
        secret: &Secret,
    ) -> Result<crate::sync::trust::Tls> {
        let tls = self.account_tls(a)?;
        Ok(match oauth::mtls::bound(secret)? {
            Some(certificate) => tls.with_client(Some(certificate)),
            None => tls,
        })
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;

    /// A server's step-up challenge (RFC 9470) finds the account its token
    /// was read for, so its next sign-in asks for what the server wants.
    #[test]
    fn a_challenge_is_noted_for_the_account_whose_token_it_refuses() -> Result<()> {
        use crate::sync::oauth::step_up::{Holder, refused, wanted};
        let path = crate::sys::temp_dir().join(format!("picacho-step-up-{}", uuid::Uuid::new_v4()));
        let b = Backend::new(Arc::new(Store::open(&path)?));
        let account = |email: &str| Account {
            id: email.into(),
            oauth: true,
            email: email.into(),
            incoming_host: "jmap.example".into(),
            ..Account::new(Provider::Jmap)
        };
        let (ana, bo) = (account("ana@noted.example"), account("bo@noted.example"));
        for a in [&ana, &bo] {
            let secret = Secret {
                access_token: format!("token of {}", a.email),
                expires_at: chrono::Utc::now().timestamp() + 3600,
                ..Default::default()
            };
            b.credentials
                .lock()
                .unwrap()
                .insert(a.id.clone(), Ok(secret));
            b.credentials(a)?;
        }
        let mut headers = reqwest::header::HeaderMap::new();
        headers.insert(
            reqwest::header::WWW_AUTHENTICATE,
            r#"Bearer error="insufficient_user_authentication", max_age="60""#.parse()?,
        );
        assert!(refused("token of ana@noted.example", &headers).is_some());
        assert!(wanted(&Holder::account(&ana)).is_some());
        assert!(wanted(&Holder::account(&bo)).is_none());
        drop(b);
        crate::sys::fs::remove_dir_all(path)?;
        Ok(())
    }

    /// RFC 8705 §3: an Exchange account's token goes with the certificate it
    /// is bound to, over EWS and ActiveSync; one that isn't bound goes
    /// without.
    #[test]
    fn exchange_is_shown_the_certificate_a_token_is_bound_to() -> Result<()> {
        use crate::sync::oauth::test_server::{TlsServer, json};
        let server = TlsServer::start(|_| json(500, serde_json::json!({})));
        let path = crate::sys::temp_dir().join(format!("picacho-bound-{}", uuid::Uuid::new_v4()));
        let mut b = Backend::new(Arc::new(Store::open(&path)?));
        b.test_certificate = Some(server.certificate.clone());
        let mut account = Account {
            id: "bound".into(),
            email: "ana@bound.example".into(),
            oauth: true,
            sso: Some(crate::manage::model::Sso {
                issuer: "https://id.example".into(),
                scope: String::new(),
            }),
            ews_url: format!("{}/EWS/Exchange.asmx", server.origin),
            ..Account::new(Provider::Ews)
        };
        let (cert, key) = crate::sync::client_tls::tests::made("Picacho", 30);
        let pem = [key.private_key_to_pem_pkcs8()?, cert.to_pem()?].concat();
        for certificate_bound in [true, false] {
            let secret = Secret {
                access_token: "at".into(),
                client_secret: String::from_utf8(pem.clone())?,
                certificate_bound,
                ..Default::default()
            };
            assert!(b.check_ews(&mut account, &secret).is_err());
            let seen = server.seen();
            assert!(seen.iter().any(|s| s.request.path.contains("EWS")));
            assert!(seen.iter().any(|s| s.request.path.contains("ActiveSync")));
            for s in &seen {
                assert_eq!(s.shown.len(), usize::from(certificate_bound));
                assert_eq!(s.request.header("authorization"), Some("Bearer at"));
            }
        }
        drop(b);
        crate::sys::fs::remove_dir_all(path)?;
        Ok(())
    }
}
