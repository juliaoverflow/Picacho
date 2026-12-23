//! The sign-in screen's ways besides the browser: a code entered on
//! another device (`oauth::device`, RFC 8628), and a key file in place of
//! a client secret or the browser (`oauth::assertion`, RFC 7523): a
//! private key for an organization's sign-in, or a Google service
//! account's.
use super::*;
use crate::sync::oauth::{assertion::Credential, device};

/// A key file chosen for the sign-in.
pub(super) struct SigningKey {
    pub(super) name: String,
    pub(super) text: zeroize::Zeroizing<String>,
    pub(super) kind: Credential,
}

impl MailApp {
    /// Whether the form's account may sign in on another device instead.
    pub(super) fn device_sign_in_offered(&self, cx: &App) -> bool {
        self.service != Service::Pinal && device::offered(&self.setup_account(cx))
    }

    /// Gmail's sign-in takes a service account's key instead of the browser.
    pub(super) fn signs_in_with_service_account(&self) -> bool {
        self.service == Service::Gmail
            && self
                .setup_signing_key
                .as_ref()
                .is_some_and(|k| k.kind == Credential::ServiceAccount)
    }

    /// A sign-in waiting for the browser, not yet for another device.
    pub(super) fn waiting_for_browser(&self) -> bool {
        self.connecting
            && self.sign_in_step == SignInStep::Browser
            && self.sign_in_device.is_none()
            && self.sign_in_code.is_none()
    }

    /// While a sign-in waits for another device: where to go, and the code.
    pub(super) fn device_note(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let prompt = self.sign_in_device.as_ref().filter(|_| self.connecting)?;
        let c = self.colors();
        let open = prompt
            .verification_uri_complete
            .clone()
            .unwrap_or_else(|| prompt.verification_uri.clone());
        Some(
            div()
                .id("sign-in-device")
                .debug_selector(|| "sign-in-device".into())
                .w_full()
                .flex()
                .flex_col()
                .items_center()
                .gap_2()
                .p_3()
                .rounded(px(radius_sm()))
                .bg(rgb(c.soft))
                .child(div().text_size(c.ts(13.)).text_center().child(t!(
                    "sign-in-device-go-to",
                    uri = prompt.verification_uri.as_str()
                )))
                .child(
                    div()
                        .id("sign-in-device-code")
                        .debug_selector(|| "sign-in-device-code".into())
                        .text_size(c.ts(24.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .font_family(theme::mono_font().unwrap_or_else(|| "monospace".into()))
                        .child(prompt.user_code.clone()),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .justify_center()
                        .gap_3()
                        .child(self.link(
                            "sign-in-device-copy",
                            t!("sign-in-device-copy"),
                            Action::CopyText(prompt.user_code.clone()),
                            cx,
                        ))
                        .child(self.link(
                            "sign-in-device-open",
                            t!("sign-in-device-open-here"),
                            Action::OpenUrl(open),
                            cx,
                        )),
                )
                .into_any_element(),
        )
    }

    /// Chooses a key file for the sign-in: read here, bounded, and kept
    /// only in memory until the sign-in puts it in the keychain.
    pub(super) fn choose_signing_key(&mut self, cx: &mut Context<Self>) {
        let picker = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(t!("sign-in-key-choose").into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = picker.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let read = cx
                .background_executor()
                .spawn(async move { read_key_file(&path) })
                .await;
            let _ = this.update(cx, |this, cx| {
                match read {
                    Ok(key) => {
                        this.setup_signing_key = Some(key);
                        this.status.clear();
                        this.error = false;
                    }
                    Err(e) => {
                        this.status = format!("{e:#}");
                        this.error = true;
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// The key file row: what's chosen, and choosing or dropping one.
    /// `service_account`: a Google service account's, else a private key.
    pub(super) fn signing_key_row(
        &self,
        service_account: bool,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let c = self.colors();
        let chosen = self
            .setup_signing_key
            .as_ref()
            .filter(|k| (k.kind == Credential::ServiceAccount) == service_account);
        let label = if service_account {
            t!("sign-in-key-service-account")
        } else {
            t!("sign-in-key-client")
        };
        div()
            .id("sign-in-key")
            .debug_selector(|| "sign-in-key".into())
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(label),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_3()
                    .children(chosen.map(|k| div().text_size(c.ts(13.)).child(k.name.clone())))
                    .child(self.link(
                        "sign-in-key-choose",
                        if chosen.is_some() {
                            t!("sign-in-key-change")
                        } else {
                            t!("sign-in-key-choose")
                        },
                        Action::ChooseSigningKey,
                        cx,
                    ))
                    .when(chosen.is_some(), |d| {
                        d.child(self.link(
                            "sign-in-key-clear",
                            t!("sign-in-key-clear"),
                            Action::ClearSigningKey,
                            cx,
                        ))
                    }),
            )
    }

    /// Puts the chosen key file where the sign-in takes it: a service
    /// account's in place of a Gmail account's browser sign-in, a private
    /// key in place of an organization's client secret.
    pub(super) fn apply_signing_key(&self, a: &mut Account) {
        if let Some(key) = &self.setup_signing_key {
            apply_key(key, a);
        }
    }
}

fn apply_key(key: &SigningKey, a: &mut Account) {
    match key.kind {
        Credential::ServiceAccount if a.provider == Provider::Gmail && a.sso.is_none() => {
            if let Ok(service) = crate::sync::oauth::assertion::ServiceAccount::parse(&key.text) {
                a.client_id = service.email;
                a.client_secret = key.text.to_string();
            }
        }
        Credential::Key if a.sso.is_some() => a.client_secret = key.text.to_string(),
        _ => {}
    }
}

#[cfg(all(debug_assertions, any(target_os = "macos", target_os = "linux")))]
impl MailApp {
    /// The dev driver's `devicecode`: the open sign-in waiting for a code
    /// entered on another device.
    pub(super) fn stage_device_code(&mut self) {
        // The running sign-in's progress no longer followed.
        self.cancel.store(true, Ordering::Relaxed);
        self.cancel = Arc::new(AtomicBool::new(false));
        self.connecting = true;
        self.sign_in_device = Some(device::Prompt {
            user_code: "WDJB-MJHT".into(),
            verification_uri: "https://microsoft.com/devicelogin".into(),
            verification_uri_complete: None,
            expires_at: 0,
        });
    }
    /// The dev driver's `dohcustom`: Settings → Network's custom service.
    pub(super) fn stage_doh_custom(&mut self) {
        self.network.stage_doh_custom();
    }
    /// The dev driver's `issuer <address>`: Exchange's setup with the
    /// organization's sign-in turned on, which asks the address's domain
    /// (WebFinger) for its service. A real lookup.
    pub(super) fn stage_exchange_issuer(
        &mut self,
        email: &str,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.onboarding {
            self.modal = Some(Modal::Connect);
        }
        self.begin_setup(Step::Credentials, w, cx);
        self.choose_service(Service::Exchange, w, cx);
        Self::set(&self.form[EMAIL], email, w, cx);
        self.handle(Action::ToggleSetupSso, w, cx);
    }
    /// The dev driver's `issuer`: account setup once the address's domain
    /// named its sign-in service.
    pub(super) fn stage_found_issuer(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let email = "ana@harbor.example";
        if !self.onboarding {
            self.modal = Some(Modal::Connect);
        }
        self.begin_setup(Step::Credentials, w, cx);
        Self::set(&self.form[EMAIL], email, w, cx);
        let found = crate::sync::discover::Settings {
            incoming_host: "imap.harbor.example".into(),
            smtp_host: "smtp.harbor.example".into(),
            ..Default::default()
        };
        self.apply_settings(&found, w, cx);
        self.offer_issuer(
            email.into(),
            "https://login.harbor.example/realms/staff".into(),
            w,
            cx,
        );
    }
}

/// A key file's text, if it's one a sign-in can use.
fn read_key_file(path: &std::path::Path) -> anyhow::Result<SigningKey> {
    use std::io::Read as _;
    let max = crate::sync::oauth::jose::MAX_KEY_FILE;
    let mut bytes = Vec::new();
    crate::sys::fs::File::open(path)?
        .take(max as u64 + 1)
        .read_to_end(&mut bytes)?;
    let text = zeroize::Zeroizing::new(String::from_utf8(bytes).unwrap_or_default());
    anyhow::ensure!(text.len() <= max, t!("sign-in-key-unreadable"));
    let kind = Credential::of(&text);
    match kind {
        Credential::Key => {
            crate::sync::oauth::assertion::ClientKey::parse(&text)?;
        }
        Credential::ServiceAccount => {}
        _ => anyhow::bail!(t!("sign-in-key-unreadable")),
    }
    Ok(SigningKey {
        name: path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        text,
        kind,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;

    /// `text` in a file named `key`, in a folder removed when dropped.
    struct Written(std::path::PathBuf);
    impl Drop for Written {
        fn drop(&mut self) {
            let _ = crate::sys::fs::remove_dir_all(&self.0);
        }
    }
    fn written(text: &str) -> (Written, std::path::PathBuf) {
        let dir = crate::sys::temp_dir().join(format!("picacho-key-{}", uuid::Uuid::new_v4()));
        crate::sys::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("key");
        crate::sys::fs::write(&path, text).unwrap();
        (Written(dir), path)
    }

    /// A service account's file signs a Gmail account in; a private key
    /// stands in for an organization's client secret; nothing else is taken.
    #[test]
    fn key_files_go_where_the_sign_in_takes_them() {
        let pem = String::from_utf8(
            openssl::rsa::Rsa::generate(2048)
                .unwrap()
                .private_key_to_pem()
                .unwrap(),
        )
        .unwrap();
        let service = serde_json::json!({
            "type": "service_account",
            "client_email": "robot@project.iam.gserviceaccount.com",
            "private_key": pem,
        })
        .to_string();
        let (_dir, path) = written(&service);
        let key = read_key_file(&path).unwrap();
        assert_eq!(key.kind, Credential::ServiceAccount);
        assert_eq!(key.name, "key");
        let mut gmail = Account::new(Provider::Gmail);
        apply_key(&key, &mut gmail);
        assert_eq!(gmail.client_id, "robot@project.iam.gserviceaccount.com");
        assert_eq!(gmail.client_secret, service);
        let mut outlook = Account::new(Provider::Outlook);
        apply_key(&key, &mut outlook);
        assert!(outlook.client_secret.is_empty());

        let (_dir, path) = written(&pem);
        let key = read_key_file(&path).unwrap();
        assert_eq!(key.kind, Credential::Key);
        let mut sso = Account::new(Provider::Imap);
        sso.sso = Some(crate::manage::model::Sso {
            issuer: "https://id.example".into(),
            scope: String::new(),
        });
        apply_key(&key, &mut sso);
        assert_eq!(sso.client_secret, pem);

        for not_a_key in ["a client secret", "{\"type\":\"other\"}", ""] {
            let (_dir, path) = written(not_a_key);
            assert!(read_key_file(&path).is_err(), "{not_a_key}");
        }
    }
}
