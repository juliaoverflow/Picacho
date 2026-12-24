use super::*;

impl MailApp {
    /// A service's mark: the Pinal logo for Pinal, otherwise a color tile.
    pub(super) fn service_tile(&self, service: Service, size: f32) -> Div {
        let c = self.colors();
        if service == Service::Pinal {
            return div()
                .size(px(size))
                .flex_shrink_0()
                .rounded(px(size * 0.25))
                .bg(rgb(if self.dark { 0xf4f5f7 } else { 0xffffff }))
                .border_1()
                .border_color(rgb(c.border))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    img("brand/pinal.svg")
                        .w(px(size * 0.7))
                        .h(px(size * 0.7 * 468. / 568.)),
                );
        }
        let key = match service {
            Service::Gmail => "gmail",
            Service::Outlook => "outlook",
            Service::ICloud => "icloud",
            Service::Fastmail => "fastmail",
            Service::Zoho => "zoho",
            Service::ProtonBridge | Service::Proton => "proton",
            Service::Tuta => "tuta",
            Service::Exchange => "exchange",
            _ => "other",
        };
        div()
            .size(px(size))
            .flex_shrink_0()
            .child(img(SharedString::from(format!("brand/{key}.svg"))).size_full())
    }
    /// The first setup step: Pinal Mail (with the `pinal` feature), then the
    /// other supported services.
    pub(super) fn provider_picker(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let pinal = div()
            .id("service-Pinal")
            .debug_selector(|| "service-Pinal".into())
            .w_full()
            .p_4()
            .flex()
            .items_center()
            .gap_4()
            .rounded(px(radius_lg()))
            .border_1()
            .border_color(rgb(c.accent))
            .bg(rgb(c.soft))
            .cursor_pointer()
            .hover(|s| s.opacity(0.88))
            .active(|s| s.opacity(0.75))
            .child(self.service_tile(Service::Pinal, 60.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .flex_wrap()
                            .gap_2()
                            .child(
                                div()
                                    .text_size(c.ts(17.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("Pinal Mail"),
                            )
                            .child(
                                div()
                                    .px_2()
                                    .h(px(18.))
                                    .flex()
                                    .items_center()
                                    .rounded_full()
                                    .bg(rgb(c.accent))
                                    .text_color(rgb(c.on_accent))
                                    .text_size(c.ts(10.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(t!("ui-recommended")),
                            ),
                    )
                    .child(
                        div()
                            .text_size(c.ts(12.))
                            .text_color(rgb(c.muted))
                            .child(t!("ui-private-email-designed-for-picacho-sign")),
                    ),
            )
            .child(icon_el("chevron-right", 16., c.accent))
            .on_click(cx.listener(|this, _, w, cx| {
                this.handle(Action::ChooseService(Service::Pinal), w, cx)
            }));
        let card = |service: Service| {
            let id = format!("service-{service:?}");
            div()
                .id(SharedString::from(id.clone()))
                .debug_selector(move || id)
                .w_full()
                .h(px(96.))
                .px_2()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_2()
                .rounded(px(radius_lg()))
                .border_1()
                .border_color(rgb(c.border))
                .bg(rgb(c.raised))
                .cursor_pointer()
                .hover(move |s| s.border_color(rgb(c.accent)))
                .active(|s| s.opacity(0.75))
                .child(self.service_tile(service, 36.))
                .child(
                    div()
                        .max_w_full()
                        .truncate()
                        .text_size(c.ts(13.))
                        .font_weight(FontWeight::MEDIUM)
                        .child(service.label()),
                )
                .on_click(cx.listener(move |this, _, w, cx| {
                    this.handle(Action::ChooseService(service), w, cx)
                }))
        };
        let others: Vec<Service> = Service::PICKER
            .iter()
            .copied()
            .filter(|s| *s != Service::Pinal)
            .collect();
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap_3()
            .children(cfg!(feature = "pinal").then_some(pinal))
            // Rows of three equal cards; a shorter last row (Exchange on
            // its own) keeps the same card width, centered. Each card sits
            // in a third of the row with half the gap on either side, and
            // the row reaches half a gap past the edges so the outer cards
            // line up with the cards above and below.
            .children(others.chunks(3).map(|row| {
                div()
                    .mx(px(-6.))
                    .flex()
                    .justify_center()
                    .children(row.iter().map(|s| {
                        div()
                            .w(relative(1. / 3.))
                            .flex_shrink_0()
                            .px(px(6.))
                            .child(card(*s))
                    }))
            }))
            .child(div().pt_1().flex().justify_center().child(self.link(
                "service-Other",
                t!("ui-use-another-provider"),
                Action::ChooseService(Service::Other),
                cx,
            )))
            .into_any_element()
    }
    /// The address and password form for services without browser sign-in.
    pub(super) fn setup_form(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        if self.step == Step::Email {
            return div()
                .flex()
                .flex_col()
                .gap_4()
                .child(self.field(t!("ui-email-address"), EMAIL))
                .into_any_element();
        }
        // Proton's steps after the password replace the form.
        if self.service.sign_in().stepped()
            && let Some(step) = self.proton_step_view(false, cx)
        {
            return step;
        }
        // A build without a Tuta client version: why, and nothing to fill in.
        if self.service == Service::Tuta && !crate::sync::tuta::available() {
            return notice_box(crate::sync::tuta::unavailable(), c).into_any_element();
        }
        let mut content = div().flex().flex_col().gap_4();
        if matches!(self.service, Service::Proton | Service::ProtonBridge) {
            content = content.child(if self.proton_direct {
                self.proton_tabs(cx)
            } else {
                notice_box(crate::sync::proton::unavailable(), c)
            });
        }
        if self.service == Service::Other {
            let email = Self::value(&self.form[EMAIL], cx);
            content = content.child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_size(c.ts(13.))
                    .child(avatar(&initials(&email), 24., person_index(&email), c))
                    .child(div().flex_1().min_w_0().truncate().child(email))
                    .child(self.link("setup-change", t!("ui-change"), Action::SetupBack, cx)),
            );
        } else {
            content = content.child(self.field(t!("ui-email-address"), EMAIL));
        }
        if self.manual {
            content = content
                .child(
                    div().flex().gap_2().children(
                        [
                            Provider::Imap,
                            Provider::Pop3,
                            Provider::Jmap,
                            Provider::Ews,
                        ]
                        .map(|p| {
                            self.button(
                                format!("protocol-{}", p.label()),
                                p.label(),
                                "",
                                Action::Protocol(p),
                                false,
                                cx,
                            )
                            .h(px(30.))
                            .flex_1()
                            .border_1()
                            .border_color(rgb(if p == self.provider {
                                c.accent
                            } else {
                                c.border
                            }))
                            .when(p == self.provider, |d| {
                                d.bg(rgb(c.soft)).text_color(rgb(c.accent))
                            })
                        }),
                    ),
                )
                .child(
                    div()
                        .flex()
                        .gap_3()
                        .child(self.field(
                            if self.provider == Provider::Jmap {
                                t!("ui-jmap-server")
                            } else if self.provider == Provider::Ews {
                                t!("ui-exchange-server-or-its-ews-address")
                            } else {
                                t!("ui-incoming-server")
                            },
                            IMAP_HOST,
                        ))
                        .child(div().w(px(80.)).child(self.field(t!("ui-port"), IMAP_PORT))),
                )
                .when(
                    matches!(self.provider, Provider::Imap | Provider::Pop3),
                    |d| {
                        d.child(self.switch_setting(
                            t!("ui-incoming-starttls"),
                            t!("ui-on-for-servers-that-start-plain"),
                            "setup-incoming-starttls".into(),
                            self.incoming_starttls,
                            Action::ToggleIncomingStarttls,
                            cx,
                        ))
                    },
                )
                // JMAP and Exchange send through the same server.
                .when(
                    !matches!(self.provider, Provider::Jmap | Provider::Ews),
                    |d| {
                        d.child(
                            div()
                                .flex()
                                .gap_3()
                                .child(self.field(t!("ui-smtp-server"), SMTP_HOST))
                                .child(
                                    div().w(px(80.)).child(self.field(t!("ui-port"), SMTP_PORT)),
                                ),
                        )
                        .child(self.switch_setting(
                            t!("ui-tls-from-the-start"),
                            t!("ui-on-for-servers-that-encrypt-from"),
                            "setup-smtp-tls".into(),
                            self.setup_smtp_tls(cx),
                            Action::ToggleSmtpTls,
                            cx,
                        ))
                    },
                )
                .child(self.field(t!("ui-sign-in-name-if-not-the"), LOGIN))
                .when(
                    matches!(
                        self.provider,
                        Provider::Imap | Provider::Pop3 | Provider::Ews
                    ),
                    |d| {
                        d.child(self.switch_setting(
                            t!("ui-sign-in-with-your-organization"),
                            t!("ui-single-sign-on-in-the-browser"),
                            "setup-sso".into(),
                            self.setup_sso,
                            Action::ToggleSetupSso,
                            cx,
                        ))
                        .children(self.found_issuer_line(cx))
                        .when(self.setup_sso, |d| {
                            d.child(self.field(t!("ui-sign-in-service-issuer-url"), SSO_ISSUER))
                                .child(self.field(
                                    t!("ui-client-id-if-your-administrator-gave"),
                                    SSO_CLIENT,
                                ))
                                .child(self.signing_key_row(false, cx))
                        })
                    },
                )
                .when(
                    matches!(
                        self.provider,
                        Provider::Imap | Provider::Pop3 | Provider::Ews
                    ) && !cfg!(any(
                        target_os = "android",
                        target_os = "ios",
                        target_family = "wasm"
                    )),
                    |d| {
                        d.child(self.switch_setting(
                            t!("ui-sign-in-with-kerberos"),
                            t!("ui-for-organizations-whose-mail-servers-use"),
                            "setup-kerberos".into(),
                            self.setup_kerberos,
                            Action::ToggleSetupKerberos,
                            cx,
                        ))
                    },
                )
                .when(self.provider == Provider::Jmap, |d| {
                    d.child(notice_box(t!("ui-some-jmap-services-such-as-fastmail"), c))
                        .child(
                            self.field(t!("ui-client-id-if-your-administrator-gave"), SSO_CLIENT),
                        )
                        .child(div().flex().child(self.link(
                            "jmap-browser",
                            t!("ui-sign-in-with-the-browser-instead"),
                            Action::JmapBrowser,
                            cx,
                        )))
                });
        }
        if let Some(why) = self.service.browser_unavailable() {
            content = content.child(notice_box(why, c));
        }
        let imap_or_pop = matches!(self.provider, Provider::Imap | Provider::Pop3);
        // Exchange Server: the sign-in name and the server, found from
        // the address where they are left empty; or Kerberos.
        // (The server settings have their own fields.)
        let exchange = self.service == Service::Exchange && !self.manual;
        if exchange {
            content = content
                .child(self.field(t!("ui-sign-in-name-domain-name-if-not"), LOGIN))
                .child(self.field(t!("ui-exchange-server-found-from-the-address"), IMAP_HOST))
                .child(self.switch_setting(
                    t!("ui-sign-in-with-your-organization"),
                    t!("ui-exchange-hybrid-sign-in"),
                    "setup-sso".into(),
                    self.setup_sso,
                    Action::ToggleSetupSso,
                    cx,
                ))
                .children(self.found_issuer_line(cx))
                .when(self.setup_sso, |d| {
                    d.child(self.field(t!("ui-sign-in-service-issuer-url"), SSO_ISSUER))
                        .child(
                            self.field(t!("ui-client-id-if-your-administrator-gave"), SSO_CLIENT),
                        )
                        .child(self.signing_key_row(false, cx))
                });
            if !cfg!(any(
                target_os = "android",
                target_os = "ios",
                target_family = "wasm"
            )) {
                content = content.child(self.switch_setting(
                    t!("ui-sign-in-with-kerberos"),
                    t!("ui-for-organizations-whose-mail-servers-use"),
                    "setup-kerberos".into(),
                    self.setup_kerberos,
                    Action::ToggleSetupKerberos,
                    cx,
                ));
            }
        }
        let kerberos = self.setup_kerberos
            && ((self.manual && (imap_or_pop || self.provider == Provider::Ews)) || exchange);
        let ews_sso = self.setup_sso && self.provider == Provider::Ews && (exchange || self.manual);
        // Basic sign-in, once the server turned out to offer nothing else
        // (or already chosen): the person decides to send the password.
        if (exchange || (self.manual && self.provider == Provider::Ews))
            && !kerberos
            && !ews_sso
            && (self.setup_basic_offered || self.setup_basic)
        {
            content = content.child(self.switch_setting(
                t!("ui-allow-basic-sign-in"),
                t!("ui-basic-sign-in-sends-your-password"),
                "setup-basic".into(),
                self.setup_basic,
                Action::ToggleSetupBasic,
                cx,
            ));
        }
        let offered = self
            .found_issuer(cx)
            .filter(|_| !self.manual && imap_or_pop && self.service == Service::Other);
        if let Some(issuer) = offered {
            content = content.child(self.switch_setting(
                t!("ui-sign-in-with-your-organization"),
                &t!(
                    "ui-uses-your-organizations-sign-in-service",
                    issuer = issuer
                ),
                "setup-sso".into(),
                self.setup_sso,
                Action::ToggleSetupSso,
                cx,
            ));
        }
        let sso = (self.setup_sso && imap_or_pop && self.service == Service::Other) || ews_sso;
        if sso && !self.manual && !ews_sso {
            // Found from the domain: say so, with the service it uses.
            let issuer = Self::value(&self.form[SSO_ISSUER], cx);
            content = content.child(notice_box(
                t!("ui-your-organization-signs-you-in-to", issuer = issuer),
                c,
            ));
        }
        content = content.children(self.server_names(cx));
        if !kerberos && !sso {
            content = content.child(self.field(self.service.password_label(), PASSWORD));
        }
        if let Some((help, url)) = self.service.password_help() {
            content = content.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(help)
                    .child(
                        div().flex().child(
                            self.link(
                                "password-help",
                                if self.service == Service::Proton {
                                    t!("ui-open-your-proton-account")
                                } else if self.service == Service::Tuta {
                                    t!("ui-open-your-tuta-account")
                                } else {
                                    t!("ui-make-one-now")
                                },
                                Action::OpenLink(url),
                                cx,
                            )
                            .flex()
                            .items_center()
                            .gap_1()
                            .child(icon_el(
                                "external-link",
                                12.,
                                c.accent,
                            )),
                        ),
                    ),
            );
        }
        // Proton's API has no server settings to change.
        if !self.manual && !self.service.sign_in().stepped() {
            content = content.child(div().flex().justify_end().child(self.link(
                "setup-manual",
                t!("ui-server-settings"),
                Action::Manual,
                cx,
            )));
        }
        content.into_any_element()
    }
    /// In a form with a field for the issuer: that the address's domain
    /// named the one in it.
    fn found_issuer_line(&self, cx: &App) -> Option<Div> {
        let issuer = self.found_issuer(cx)?;
        let c = self.colors();
        Some(
            div()
                .debug_selector(|| "setup-issuer-found".into())
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(t!(
                    "ui-uses-your-organizations-sign-in-service",
                    issuer = issuer
                )),
        )
    }
    /// Picacho's mark, name and tagline, as About shows them.
    pub(crate) fn about_heading(&self) -> Div {
        let c = self.colors();
        div()
            .flex()
            .flex_col()
            .items_center()
            .child(img("brand/picacho.svg").w(px(112.)).h(px(94.)))
            .child(
                div()
                    .mt_4()
                    .text_size(c.ts(24.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Picacho"),
            )
            .child(
                div()
                    .mt_1()
                    .text_size(c.ts(13.))
                    .text_color(rgb(c.muted))
                    .text_center()
                    .child(t!("ui-fast-native-email-for-every-inbox")),
            )
    }
    /// The copyright, licence and version line at the foot of About.
    pub(crate) fn about_footer(&self) -> Div {
        let c = self.colors();
        div()
            .text_size(c.ts(11.))
            .text_color(rgb(c.muted))
            .text_center()
            .child(t!(
                "ui-pinal-technologies-2026-mit-licensed",
                version_label = version_label()
            ))
    }
    /// A hyperlink with an icon, opening `url` in the browser.
    pub(super) fn about_link(
        &self,
        id: &str,
        label: &str,
        icon: &str,
        url: &'static str,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let c = self.colors();
        let selector = id.to_owned();
        div()
            .id(SharedString::from(id.to_owned()))
            .debug_selector(move || selector)
            .flex()
            .items_center()
            .gap_1p5()
            .text_size(c.ts(13.))
            .text_color(rgb(c.accent))
            .cursor_pointer()
            .hover(|s| s.opacity(0.75))
            .child(icon_el(icon, 14., c.accent))
            .child(label.to_owned())
            .child(icon_el("external-link", 11., c.accent))
            .on_click(cx.listener(move |this, _, w, cx| this.handle(Action::OpenLink(url), w, cx)))
    }
    pub(super) fn about_modal(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        div()
            .flex()
            .flex_col()
            .items_center()
            .pt_2()
            .child(self.about_heading())
            .child(
                div()
                    .mt_6()
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap_5()
                    .child(self.about_link(
                        "about-source",
                        t!("ui-source-code"),
                        "github",
                        REPO_URL,
                        cx,
                    ))
                    .child(self.about_link(
                        "about-website",
                        t!("ui-website"),
                        "globe",
                        WEBSITE_URL,
                        cx,
                    )),
            )
            .child(div().mt_5().mb_4().w_full().h(px(1.)).bg(rgb(c.border)))
            .child(self.about_footer())
            .into_any_element()
    }
    /// The steps for adding an account, shared by onboarding and the Add
    /// Account dialog.
    pub(super) fn setup_view(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let in_modal = self.modal == Some(Modal::Connect);
        let browser = !self.sign_in().typed();
        let label = self.service.label();
        let (title, subtitle): (String, String) = match self.step {
            Step::Welcome => (
                t!("ui-welcome-to-picacho").into(),
                t!("ui-fast-native-email-for-every-inbox").into(),
            ),
            Step::Provider => (
                t!("ui-add-your-email").into(),
                t!("ui-choose-where-your-mail-lives").into(),
            ),
            Step::Email => (
                t!("ui-another-provider").into(),
                t!("ui-enter-your-address-and-well-find").into(),
            ),
            Step::Credentials if browser => (
                t!("ui-sign-in-to", label = label),
                if self.connecting && self.sign_in_step != SignInStep::Browser {
                    t!("ui-picacho-has-your-sign-in-and").into()
                } else if self.connecting && self.sign_in_device.is_some() {
                    t!("sign-in-device-continue").into()
                } else if self.connecting {
                    t!("ui-continue-in-the-browser-window-that").into()
                } else {
                    t!("ui-sign-in-with-your-browser-picacho").into()
                },
            ),
            // Proton's steps after the password name themselves.
            Step::Credentials
                if self.service.sign_in().stepped() && self.proton_heading().is_some() =>
            {
                let (title, about) = self.proton_heading().unwrap_or_default();
                (title.into(), about.into())
            }
            Step::Credentials => (
                if self.service == Service::Other {
                    t!("ui-sign-in").into()
                } else {
                    t!("ui-sign-in-to", label = label)
                },
                if self.manual {
                    t!("ui-we-couldnt-find-your-settings-enter").into()
                } else if self.service.browser_unavailable().is_some() {
                    t!("ui-connect-with-an-app-password-from").into()
                } else if let Some(what) = self.service.token_instead().filter(|_| self.setup_token)
                {
                    t!("ui-connect-with-an-instead-of-the", what = what)
                } else {
                    String::new()
                },
            ),
            Step::Done => (
                t!("ui-youre-all-set").into(),
                t!("ui-your-mail-is-syncing").into(),
            ),
        };
        let hero = match self.step {
            Step::Welcome => img("brand/picacho.svg")
                .w(px(112.))
                .h(px(94.))
                .with_animation(
                    "welcome-logo",
                    Animation::new(Duration::from_millis(700)),
                    |d, t| d.opacity(t).mt(px((1. - back_out(t)) * 24.)),
                )
                .into_any_element(),
            Step::Done => div()
                .size(px(72.))
                .rounded_full()
                .bg(rgb(c.accent))
                .flex()
                .items_center()
                .justify_center()
                .child(icon_el("check", 34., c.on_accent))
                .with_animation(
                    ("done-check", self.anim),
                    Animation::new(Duration::from_millis(520)),
                    |d, t| d.size(px(72. * back_out(t).max(0.01))).opacity(t),
                )
                .into_any_element(),
            Step::Credentials => self.service_tile(self.service, 56.).into_any_element(),
            Step::Provider => img("brand/picacho.svg")
                .w(px(64.))
                .h(px(54.))
                .into_any_element(),
            Step::Email => self.service_tile(Service::Other, 56.).into_any_element(),
        };
        let width = if in_modal {
            560.
        } else if self.step == Step::Provider {
            540.
        } else {
            400.
        };
        // A fixed width (narrower windows shrink it), not a share of the
        // parent: measured as a share, the wrapped text in the form came
        // out taller than it is, leaving empty space to scroll into.
        let mut card = div()
            .w(px(width))
            .max_w_full()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .items_center()
            .gap_5()
            // A phone's Add Account sheet is titled already, and its
            // services fit without scrolling where the logo isn't above.
            .when(
                !(self.mobile.on && in_modal && self.step == Step::Provider),
                |d| d.child(div().min_h(px(56.)).flex().items_center().child(hero)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .text_size(px(if in_modal { 22. } else { 26. }))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_center()
                            .max_w_full()
                            .child(title),
                    )
                    .when(!subtitle.is_empty(), |d| {
                        d.child(
                            div()
                                .text_size(c.ts(14.))
                                .text_color(rgb(c.muted))
                                .text_center()
                                .child(subtitle),
                        )
                    }),
            );
        match self.step {
            Step::Provider => {
                card = card.child(div().w_full().mt_1().child(self.provider_picker(cx)))
            }
            Step::Email => card = card.child(div().w_full().mt_2().child(self.setup_form(cx))),
            Step::Credentials if !browser => {
                card = card.child(div().w_full().mt_2().child(self.setup_form(cx)))
            }
            // Gmail and Outlook: their own API instead of IMAP, chosen
            // before the browser.
            Step::Credentials
                if browser
                    && !self.setup_token
                    && matches!(self.service, Service::Gmail | Service::Outlook)
                    && !self.connecting =>
            {
                let (title, about) = if self.service == Service::Gmail {
                    (
                        t!("ui-use-the-gmail-api"),
                        t!("ui-gmail-api-instead-of-imap"),
                    )
                } else {
                    (t!("ui-use-microsoft-graph"), t!("ui-graph-instead-of-imap"))
                };
                card = card.child(div().w_full().mt_2().child(self.switch_setting(
                    title,
                    about,
                    "setup-api".into(),
                    self.setup_api,
                    Action::ToggleSetupApi,
                    cx,
                )));
                // A Google Workspace service account acting for the address.
                if self.service == Service::Gmail {
                    let service_account = self.signs_in_with_service_account();
                    card = card.child(
                        div()
                            .w_full()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(self.signing_key_row(true, cx))
                            .when(service_account, |d| {
                                d.child(self.field(t!("sign-in-key-acts-as"), EMAIL))
                            }),
                    );
                }
            }
            Step::Credentials if self.connecting => {
                card = card
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .text_size(c.ts(13.))
                            .text_color(rgb(c.muted))
                            .child(spinner(16., c.accent))
                            .child(
                                if self.sign_in_device.is_some()
                                    && self.sign_in_step == SignInStep::Browser
                                {
                                    t!("sign-in-device-waiting")
                                } else {
                                    self.sign_in_step.label()
                                },
                            ),
                    )
                    .children(self.sign_in_code_note())
                    .children(self.device_note(cx));
            }
            _ => {}
        }
        if matches!(self.step, Step::Email | Step::Credentials) && !self.status.is_empty() {
            card = card.child(
                div()
                    .w_full()
                    .text_size(c.ts(12.))
                    .text_center()
                    .text_color(rgb(if self.error { c.danger } else { c.muted }))
                    .child(self.status.clone()),
            );
        }
        let primary = match self.step {
            Step::Welcome => Some(
                self.button(
                    "onboard-start",
                    t!("ui-get-started"),
                    "",
                    Action::Start,
                    true,
                    cx,
                )
                .into_any_element(),
            ),
            Step::Done => Some(
                self.button(
                    "onboard-finish",
                    t!("ui-open-inbox"),
                    "",
                    Action::Finish,
                    true,
                    cx,
                )
                .into_any_element(),
            ),
            Step::Provider => None,
            Step::Credentials if browser && self.connecting => None,
            // Nothing to submit: the form is only the notice why.
            Step::Credentials
                if self.service == Service::Tuta && !crate::sync::tuta::available() =>
            {
                None
            }
            // A security key alone: its own buttons.
            Step::Credentials
                if self.service.sign_in().stepped() && self.proton_submit_label().is_none() =>
            {
                None
            }
            Step::Credentials if self.sign_in_retry => Some(
                self.button(
                    "setup-retry",
                    t!("ui-try-again"),
                    "",
                    Action::RetrySignIn,
                    true,
                    cx,
                )
                .min_w(px(120.))
                .into_any_element(),
            ),
            _ => Some(self.setup_submit(cx)),
        };
        let primary_none = primary.is_none();
        let retry_or_token = self.sign_in_retry || self.service.token_instead().is_some();
        let mut actions = div()
            .w_full()
            .mt_2()
            .flex()
            .flex_col()
            .items_center()
            .gap_3()
            .children(primary.map(|p| div().w_full().max_w(px(400.)).flex().flex_col().child(p)));
        let back = match self.step {
            Step::Provider if !in_modal => Some(t!("ui-back")),
            Step::Email | Step::Credentials => Some(if self.connecting {
                t!("ui-cancel")
            } else if self.proton_stage.is_some() {
                // Back to the password (SetupBack leaves Proton's step).
                t!("ui-back")
            } else {
                t!("ui-choose-another-provider")
            }),
            _ => None,
        };
        let back_none = back.is_none();
        if self.step == Step::Credentials && self.sign_in_retry && !self.connecting {
            // Retry reuses what the browser returned; this starts over.
            actions = actions.child(self.link(
                "setup-start-over",
                if browser {
                    t!("ui-open-browser-again")
                } else {
                    t!("ui-connect-again")
                },
                Action::SubmitAccount,
                cx,
            ));
        }
        // Where the service takes one: an API token or app password instead
        // of the browser, and back.
        if self.step == Step::Credentials
            && !self.connecting
            && let Some(what) = self.service.token_instead()
        {
            actions = actions.child(if self.setup_token {
                self.link(
                    "setup-use-browser",
                    t!("ui-sign-in-with-the-browser-instead"),
                    Action::UseToken(false),
                    cx,
                )
            } else {
                self.link(
                    "setup-use-token",
                    &t!("ui-use-an-instead", what = what),
                    Action::UseToken(true),
                    cx,
                )
            });
        }
        // No browser here, or the phone's: a code entered on another device.
        if self.step == Step::Credentials
            && (!self.connecting || self.waiting_for_browser())
            && !self.setup_token
            && self.device_sign_in_offered(cx)
        {
            actions = actions.child(self.link(
                "setup-on-device",
                t!("sign-in-device-instead"),
                Action::ConnectOnDevice,
                cx,
            ));
        }
        // Google Workspace: a service account's key instead of the browser.
        if self.step == Step::Credentials
            && self.service == Service::Gmail
            && self.waiting_for_browser()
        {
            actions = actions.child(self.link(
                "setup-service-account",
                t!("sign-in-key-service-account-instead"),
                Action::ChooseSigningKey,
                cx,
            ));
        }
        if let Some(back) = back {
            actions = actions.child(self.link("onboard-back", back, Action::SetupBack, cx));
        }
        if self.step == Step::Welcome {
            actions = actions.child(self.link(
                "onboard-restore",
                t!("migration-restore-or-import"),
                Action::Migration(migration::MigrationAction::OpenPage),
                cx,
            ));
        }
        #[cfg(feature = "sample-data")]
        if self.step == Step::Welcome {
            actions = actions.child(self.link(
                "onboard-sample",
                t!("ui-explore-a-sample-inbox"),
                Action::Sample,
                cx,
            ));
        }
        if self.step == Step::Done {
            actions = actions.child(self.link(
                "onboard-another",
                t!("ui-add-another-account"),
                Action::Connect,
                cx,
            ));
        }
        // No actions (the service picker in a dialog) leave no empty row,
        // with its gap, to scroll into below the last choice.
        let empty = primary_none
            && back_none
            && !(self.step == Step::Credentials && !self.connecting && retry_or_token)
            && !matches!(self.step, Step::Done | Step::Welcome);
        card.when(!empty, |d| {
            d.child(actions.debug_selector(|| "setup-actions".into()))
        })
        .with_animation(
            ("onboard-step", self.anim),
            Animation::new(Duration::from_millis(320)).with_easing(|t| 1. - (1. - t).powi(3)),
            |d, t| d.opacity(t).ml(px((1. - t) * 28.)),
        )
        .into_any_element()
    }
    pub(super) fn onboarding(&self, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let c = self.colors();
        let close = self.close_listener(cx);
        let current = match self.step {
            Step::Welcome => 0,
            Step::Provider => 1,
            Step::Email | Step::Credentials => 2,
            Step::Done => 3,
        };
        let dots = div().flex().gap_2().children((0..4).map(|i| {
            div()
                .h(px(6.))
                .w(px(if i == current { 20. } else { 6. }))
                .rounded_full()
                .bg(rgb(if i <= current { c.accent } else { c.border }))
        }));
        div()
            .id("onboarding")
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .bg(rgb(c.bg))
            .map(|d| {
                let r = window::window_corners(w);
                d.rounded_tl(r.top_left)
                    .rounded_tr(r.top_right)
                    .rounded_bl(r.bottom_left)
                    .rounded_br(r.bottom_right)
            })
            .child(window::client_titlebar(
                div()
                    .id("onboarding-titlebar")
                    .h(px(TITLEBAR_HEIGHT))
                    .w_full()
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_end()
                    .pr_3()
                    .gap_1()
                    .on_click(window::on_titlebar_double_click),
                c,
                true,
                close,
                w,
                cx,
            ))
            .child(
                div()
                    .id("onboarding-body")
                    .track_scroll(&self.onboarding_scroll)
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .items_center()
                    .px_4()
                    .py_8()
                    .child(
                        div()
                            .my_auto()
                            .w_full()
                            .flex_shrink_0()
                            .flex()
                            .flex_col()
                            .items_center()
                            .child(self.setup_view(cx)),
                    ),
            )
            .map(|d| {
                // The scrollbar sits over the body only, above the page dots.
                d.child(
                    div()
                        .absolute()
                        .top(px(TITLEBAR_HEIGHT))
                        .left_0()
                        .right_0()
                        .bottom(px(56.))
                        .child(
                            Scrollbar::vertical(&self.onboarding_scroll)
                                .placement(panes::scrollbar_placement()),
                        ),
                )
            })
            .child(div().h(px(56.)).flex().items_center().child(dots))
            .into_any_element()
    }
}
