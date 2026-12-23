//! Signing in with a TLS client certificate (`sync::client_tls`):
//!
//! - Settings → Accounts: an IMAP, POP3, JMAP or Exchange account's, also
//!   presented by the calendars and contacts signing in as it;
//! - Settings → Calendar and Settings → Contacts: a CalDAV server's, a
//!   feed's, a CardDAV server's or a directory's own, where the source
//!   has its own sign-in.
//!
//! A PKCS#12 file is chosen, with its password typed first; the server is
//! signed in to with it once before it's kept. Desktops only: phones have
//! no file of their own to choose.
use super::*;
use crate::manage::backend::pim_sources::Pim;

impl MailApp {
    /// Whether the account can use a client certificate here.
    pub(super) fn takes_client_certificate(a: &Account) -> bool {
        a.takes_client_certificate() && !cfg!(any(target_os = "android", target_os = "ios"))
    }

    pub(super) fn choose_client_certificate(
        &mut self,
        id: String,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        // Wiped once used, or when the choice is cancelled.
        let password =
            zeroize::Zeroizing::new(self.client_cert_password.read(cx).value().to_string());
        self.client_cert_password
            .update(w, cx, |input, w, cx| input.set_value("", w, cx));
        let picker = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(t!("client-tls-choose").into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = picker.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                this.task(
                    cx,
                    move |b| {
                        let der = read_certificate_file(&path)?;
                        b.set_client_certificate(&a, &der, &password)
                    },
                    |this, result, cx| match result {
                        Ok(next) => {
                            let label = next.client_certificate.clone();
                            if let Some(a) = this.accounts.iter_mut().find(|a| a.id == next.id) {
                                *a = next;
                            }
                            this.notice(
                                t!("client-tls-signed-in-with", certificate = label),
                                false,
                                cx,
                            );
                        }
                        Err(e) => this.notice(format!("{e:#}"), true, cx),
                    },
                );
            });
        })
        .detach();
    }

    pub(super) fn remove_client_certificate(&mut self, id: String, cx: &mut Context<Self>) {
        let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        self.task(
            cx,
            move |b| b.remove_client_certificate(&a),
            |this, result, cx| match result {
                Ok(next) => {
                    if let Some(a) = this.accounts.iter_mut().find(|a| a.id == next.id) {
                        *a = next;
                    }
                    this.notice(t!("client-tls-no-longer-presented"), false, cx);
                }
                Err(e) => this.notice(format!("{e:#}"), true, cx),
            },
        );
    }

    /// The account's row: the certificate it presents, with Remove; or
    /// the password field and Choose.
    pub(super) fn client_certificate_setting(&self, a: &Account, cx: &Context<Self>) -> Div {
        let c = self.colors();
        if !a.client_certificate.is_empty() {
            return self.setting_row(
                t!("client-tls-client-certificate"),
                &t!(
                    "client-tls-presents-and-signs-in-with",
                    certificate = a.client_certificate.clone()
                ),
                self.button(
                    format!("client-certificate-remove-{}", a.id),
                    t!("settings-remove"),
                    "",
                    Action::RemoveClientCertificate(a.id.clone()),
                    false,
                    cx,
                )
                .border_1()
                .border_color(rgb(c.border)),
            );
        }
        self.setting(
            t!("client-tls-client-certificate"),
            t!("client-tls-for-servers-that-ask-for-one"),
            div()
                .id(SharedString::from(format!("client-certificate-{}", a.id)))
                .debug_selector(|| "client-certificate".into())
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .max_w(px(460.))
                .child(div().flex_1().min_w(px(180.)).child(field(
                    Input::new(self.client_cert_password.shown(cx)),
                    c,
                    false,
                )))
                .child(self.button(
                    format!("client-certificate-choose-{}", a.id),
                    t!("client-tls-choose"),
                    "",
                    Action::ChooseClientCertificate(a.id.clone()),
                    false,
                    cx,
                )),
        )
    }

    /// Presents a certificate of its own to calendar or contacts source
    /// `id`'s server: a PKCS#12 file chosen next, opened with the password
    /// typed in the group.
    pub(super) fn choose_source_certificate(
        &mut self,
        kind: Pim,
        id: String,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Wiped once used, or when the choice is cancelled.
        let password =
            zeroize::Zeroizing::new(self.client_cert_password.read(cx).value().to_string());
        self.client_cert_password
            .update(w, cx, |input, w, cx| input.set_value("", w, cx));
        let picker = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(t!("client-tls-choose").into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = picker.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                this.task(
                    cx,
                    move |b| {
                        let der = read_certificate_file(&path)?;
                        match kind {
                            Pim::Calendar => {
                                b.set_calendar_client_certificate(&id, &der, &password)
                            }
                            Pim::Contacts => {
                                b.set_contacts_client_certificate(&id, &der, &password)
                            }
                        }
                    },
                    |this, result, cx| match result {
                        Ok(label) => {
                            this.notice(
                                t!("client-tls-signed-in-with", certificate = label),
                                false,
                                cx,
                            );
                            cx.notify();
                        }
                        Err(e) => this.notice(format!("{e:#}"), true, cx),
                    },
                );
            });
        })
        .detach();
    }

    pub(super) fn remove_source_certificate(
        &mut self,
        kind: Pim,
        id: String,
        cx: &mut Context<Self>,
    ) {
        self.task(
            cx,
            move |b| match kind {
                Pim::Calendar => b.remove_calendar_client_certificate(&id),
                Pim::Contacts => b.remove_contacts_client_certificate(&id),
            },
            |this, result, cx| match result {
                Ok(()) => {
                    this.notice(t!("client-tls-no-longer-presented"), false, cx);
                    cx.notify();
                }
                Err(e) => this.notice(format!("{e:#}"), true, cx),
            },
        );
    }

    /// Settings → Calendar or Contacts: the sources with a sign-in of their
    /// own, each with the certificate it presents (and Remove) or Choose,
    /// and the password field for the file chosen. None on phones, or
    /// where no source can take one.
    pub(super) fn source_certificates_group(&self, kind: Pim, cx: &Context<Self>) -> Option<Div> {
        if cfg!(any(target_os = "android", target_os = "ios")) {
            return None;
        }
        let sources = self.backend.sources_taking_client_certificates(kind);
        if sources.is_empty() {
            return None;
        }
        let c = self.colors();
        let prefix = match kind {
            Pim::Calendar => "calendar",
            Pim::Contacts => "contacts",
        };
        let mut rows = Rows::new();
        if sources.iter().any(|(_, _, label)| label.is_empty()) {
            rows = rows.row(
                self.setting(
                    t!("ui-certificate-password-if-any"),
                    t!("client-tls-for-servers-that-ask-for-one"),
                    div()
                        .id(SharedString::from(format!("{prefix}-certificate-password")))
                        .debug_selector(move || format!("{prefix}-certificate-password"))
                        .max_w(px(460.))
                        .child(field(
                            Input::new(self.client_cert_password.shown(cx)),
                            c,
                            false,
                        )),
                ),
            );
        }
        for (id, name, label) in sources {
            let row = if label.is_empty() {
                self.setting_row(
                    &name,
                    t!("source-certificates-none"),
                    self.button(
                        format!("{prefix}-certificate-choose-{id}"),
                        t!("client-tls-choose"),
                        "",
                        Action::ChooseSourceCertificate(kind, id.clone()),
                        false,
                        cx,
                    )
                    .debug_selector(move || format!("{prefix}-certificate-choose")),
                )
            } else {
                self.setting_row(
                    &name,
                    &t!("source-certificates-presents", certificate = label),
                    self.button(
                        format!("{prefix}-certificate-remove-{id}"),
                        t!("settings-remove"),
                        "",
                        Action::RemoveSourceCertificate(kind, id.clone()),
                        false,
                        cx,
                    )
                    .border_1()
                    .border_color(rgb(c.border)),
                )
            };
            rows = rows.row(row);
        }
        Some(self.settings_group(t!("source-certificates-client-certificates"), rows))
    }
}

/// The most read of a certificate file: PKCS#12 files are a few kilobytes,
/// a long chain tens; anything far larger isn't one.
const MAX_CERTIFICATE_FILE: u64 = 1024 * 1024;

/// Reads a chosen PKCS#12 file, refusing one too large to be one.
pub(super) fn read_certificate_file(path: &std::path::Path) -> anyhow::Result<Vec<u8>> {
    use std::io::Read as _;
    let file = crate::sys::fs::File::open(path)?;
    let mut der = Vec::new();
    file.take(MAX_CERTIFICATE_FILE + 1).read_to_end(&mut der)?;
    anyhow::ensure!(
        der.len() as u64 <= MAX_CERTIFICATE_FILE,
        t!("client-tls-that-isnt-a-pkcs-12-file")
    );
    Ok(der)
}
