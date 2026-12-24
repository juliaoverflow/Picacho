use super::*;

impl MailApp {
    pub(super) fn begin_setup(&mut self, step: Step, w: &mut Window, cx: &mut Context<Self>) {
        self.drop_proton_login(cx);
        for i in [
            EMAIL,
            PASSWORD,
            LOGIN,
            TOTP,
            MAILBOX_PASSWORD,
            KEY_PIN,
            SSO_ISSUER,
            SSO_CLIENT,
        ] {
            Self::set(&self.form[i], "", w, cx);
        }
        self.cancel.store(true, Ordering::Relaxed);
        self.sign_in_retry = false;
        self.backend.forget_sign_in();
        self.setup_generation += 1;
        self.step = step;
        self.discovering = false;
        self.manual = false;
        self.connecting = false;
        self.service = Service::Other;
        self.provider = Provider::Imap;
        self.oauth = false;
        self.setup_kerberos = false;
        self.setup_basic = false;
        self.setup_basic_offered = false;
        self.setup_api = false;
        self.setup_sso = false;
        self.sso_scope.clear();
        self.setup_issuer_for = None;
        self.status.clear();
        self.anim += 1;
        if step == Step::Email {
            self.form[EMAIL].update(cx, |s, cx| s.focus(w, cx));
        }
    }
    /// Picks a service from the provider list. Browser sign-in starts at
    /// once; password services ask for the address and password.
    pub(super) fn choose_service(
        &mut self,
        service: Service,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.connecting {
            return;
        }
        // Without Direct in this build, Proton Mail is its Bridge sign-in.
        let service = if service == Service::Proton && !self.proton_direct {
            Service::ProtonBridge
        } else {
            service
        };
        self.drop_proton_login(cx);
        self.status.clear();
        self.manual = false;
        self.anim += 1;
        if service == Service::Other {
            self.service = Service::Other;
            self.step = Step::Email;
            self.form[EMAIL].update(cx, |s, cx| s.focus(w, cx));
            return;
        }
        self.service = service;
        self.provider = service.provider();
        self.setup_token = false;
        self.oauth = service.sign_in() == SignIn::Browser;
        self.step = Step::Credentials;
        if let Some(a) = service.account("") {
            self.apply_settings(
                &discover::Settings {
                    provider: a.provider,
                    incoming_host: a.incoming_host,
                    incoming_port: a.incoming_port,
                    smtp_host: a.smtp_host,
                    smtp_port: a.smtp_port,
                    smtp_tls: a.smtp_tls,
                    incoming_starttls: a.incoming_starttls,
                    ..Default::default()
                },
                w,
                cx,
            );
        }
        if self.sign_in().typed() {
            let field = if Self::value(&self.form[EMAIL], cx).is_empty() {
                EMAIL
            } else {
                PASSWORD
            };
            self.form[field].update(cx, |s, cx| s.focus(w, cx));
        } else {
            self.connect(cx);
        }
    }
    pub(super) fn apply_settings(
        &mut self,
        settings: &discover::Settings,
        w: &mut Window,
        cx: &mut App,
    ) {
        self.provider = settings.provider;
        Self::set(&self.form[IMAP_HOST], settings.incoming_host.clone(), w, cx);
        Self::set(
            &self.form[IMAP_PORT],
            settings.incoming_port.to_string(),
            w,
            cx,
        );
        Self::set(&self.form[SMTP_HOST], settings.smtp_host.clone(), w, cx);
        Self::set(&self.form[SMTP_PORT], settings.smtp_port.to_string(), w, cx);
        self.smtp_tls = settings.smtp_tls;
        self.incoming_starttls = settings.incoming_starttls;
        // The domain says its servers take its single sign-on.
        self.setup_sso = settings.sso.is_some();
        self.setup_issuer_for = None;
        let (issuer, scope) = settings
            .sso
            .as_ref()
            .map(|s| (s.issuer.clone(), s.scope.clone()))
            .unwrap_or_default();
        Self::set(&self.form[SSO_ISSUER], issuer, w, cx);
        self.sso_scope = scope;
        // The organization's policy names the sign-in for its domains, over
        // what the domain's configuration says.
        let email = Self::value(&self.form[EMAIL], cx);
        self.apply_policy_sso(&email, w, cx);
        // The configuration's user name, unless one was typed already.
        if let Some(username) = &settings.username
            && Self::value(&self.form[LOGIN], cx).trim().is_empty()
        {
            Self::set(&self.form[LOGIN], username.clone(), w, cx);
        }
    }
    /// Fills in the sign-in the organization's policy names for `email`'s
    /// domain, if it does.
    fn apply_policy_sso(&mut self, email: &str, w: &mut Window, cx: &mut App) -> bool {
        let policy = crate::manage::policy::current();
        let Some(sso) = policy.sso_for(email) else {
            return false;
        };
        self.setup_sso = true;
        Self::set(&self.form[SSO_ISSUER], sso.issuer.clone(), w, cx);
        Self::set(&self.form[SSO_CLIENT], sso.client_id.clone(), w, cx);
        self.sso_scope = sso.scope.clone();
        true
    }
    pub(super) fn discover(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.discovering {
            return;
        }
        let email = Self::value(&self.form[EMAIL], cx).trim().to_owned();
        if email.parse::<lettre::Address>().is_err() {
            self.notice(t!("ui-enter-a-valid-email-address"), true, cx);
            return;
        }
        if self
            .accounts
            .iter()
            .any(|old| old.email.eq_ignore_ascii_case(&email))
        {
            self.notice(t!("ui-this-account-is-already-added"), true, cx);
            return;
        }
        self.status.clear();
        self.discovering = true;
        self.setup_generation += 1;
        let generation = self.setup_generation;
        cx.spawn_in(w, async move |this, cx| {
            let lookup = email.clone();
            let found = cx
                .background_executor()
                .spawn(async move { discover::discover(&lookup) })
                .await;
            let _ = this.update_in(cx, |this, w, cx| {
                if generation != this.setup_generation {
                    return;
                }
                this.discovering = false;
                // A known service, such as a Google Workspace domain, gets
                // that service's sign-in.
                let service = match found.as_ref() {
                    Some(f) if f.provider == Provider::Gmail => Service::Gmail,
                    Some(f) if f.provider == Provider::Outlook => Service::Outlook,
                    // Fastmail, and custom domains at Fastmail.
                    Some(f)
                        if f.provider == Provider::Jmap
                            && f.incoming_host == crate::sync::oauth::FASTMAIL_JMAP =>
                    {
                        Service::Fastmail
                    }
                    _ => Service::Other,
                };
                if service != Service::Other {
                    this.choose_service(service, w, cx);
                    return;
                }
                let settings = found.clone().unwrap_or_else(|| {
                    let domain = discover::domain(&email).unwrap_or_default();
                    discover::Settings {
                        provider: Provider::Imap,
                        incoming_host: format!("imap.{domain}"),
                        incoming_port: 993,
                        smtp_host: format!("smtp.{domain}"),
                        smtp_port: 587,
                        ..Default::default()
                    }
                });
                this.apply_settings(&settings, w, cx);
                this.manual = found.is_none();
                this.step = Step::Credentials;
                this.anim += 1;
                this.form[PASSWORD].update(cx, |s, cx| s.focus(w, cx));
                this.find_issuer(email, w, cx);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
    /// Asks `email`'s domain which sign-in service is its organization's
    /// (WebFinger), while the form is already there to be filled in.
    fn find_issuer(&self, email: String, w: &mut Window, cx: &mut Context<Self>) {
        if !self.takes_issuer(&email, cx) {
            return;
        }
        let generation = self.setup_generation;
        cx.spawn_in(w, async move |this, cx| {
            let asked = email.clone();
            let found = cx
                .background_executor()
                .spawn(async move { crate::sync::webfinger::issuer(&asked) })
                .await;
            let Some(issuer) = found else {
                return;
            };
            let _ = this.update_in(cx, |this, w, cx| {
                if generation == this.setup_generation {
                    this.offer_issuer(email, issuer, w, cx);
                }
            });
        })
        .detach();
    }
    /// Exchange's form has the address and the organization's sign-in side
    /// by side, with no lookup before it: once that is turned on, its
    /// service is asked for as elsewhere, unless the policy names it.
    pub(super) fn find_exchange_issuer(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let email = Self::value(&self.form[EMAIL], cx).trim().to_owned();
        if self.provider == Provider::Ews
            && self.takes_issuer(&email, cx)
            && !self.apply_policy_sso(&email, w, cx)
            // Tests stay off the network.
            && !cfg!(test)
        {
            self.find_issuer(email, w, cx);
        }
    }
    /// Whether the form for `email` has room for an issuer its domain
    /// names: none from its mail configuration, the organization's policy
    /// or the person. Exchange's only once the person wants one.
    fn takes_issuer(&self, email: &str, cx: &App) -> bool {
        let wanted = match self.provider {
            Provider::Imap | Provider::Pop3 => self.service == Service::Other && !self.setup_sso,
            Provider::Ews => self.setup_sso,
            _ => false,
        };
        // A public provider's mailbox has no organization to ask about.
        let organization = discover::domain(email)
            .is_some_and(|d| !crate::manage::receipts::FREE_MAIL.contains(&d.as_str()));
        wanted
            && organization
            && self.step == Step::Credentials
            && !self.connecting
            && Self::value(&self.form[EMAIL], cx).trim() == email
            && Self::value(&self.form[SSO_ISSUER], cx).trim().is_empty()
    }
    /// The servers found for the address, named before a password is typed
    /// for them: a mistyped address leads to someone else's
    /// (draft-ietf-mailmaint-pacc §5.5). Wraps, as a name cut short could
    /// pass for another.
    pub(super) fn server_names(&self, cx: &App) -> Option<Div> {
        if self.manual || self.service != Service::Other {
            return None;
        }
        let mut hosts = vec![Self::value(&self.form[IMAP_HOST], cx)];
        let outgoing = Self::value(&self.form[SMTP_HOST], cx);
        if !hosts.contains(&outgoing) {
            hosts.push(outgoing);
        }
        hosts.retain(|host| !host.trim().is_empty());
        if hosts.is_empty() {
            return None;
        }
        let c = self.colors();
        Some(
            div()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(t!("ui-signs-in-to-servers", hosts = hosts.join(", "))),
        )
    }
    /// The issuer the domain of the address in the form named, if one did.
    pub(super) fn found_issuer(&self, cx: &App) -> Option<String> {
        let email = Self::value(&self.form[EMAIL], cx);
        (self.setup_issuer_for.as_deref()? == email.trim())
            .then(|| Self::value(&self.form[SSO_ISSUER], cx).trim().to_owned())
            .filter(|issuer| !issuer.is_empty())
    }
    /// Offers `issuer` for `email`: turned off, as many organizations' mail
    /// servers still want a password, but in Exchange's form, where the
    /// person turned it on, in the field for it.
    pub(super) fn offer_issuer(
        &mut self,
        email: String,
        issuer: String,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.takes_issuer(&email, cx) {
            return;
        }
        Self::set(&self.form[SSO_ISSUER], issuer, w, cx);
        self.setup_issuer_for = Some(email);
        cx.notify();
    }
    pub(super) fn set_protocol(&mut self, p: Provider, w: &mut Window, cx: &mut Context<Self>) {
        let port = |p: Provider| match p {
            Provider::Pop3 => "995",
            Provider::Jmap | Provider::Ews => "443",
            _ => "993",
        };
        // The usual port follows the protocol, unless one was typed.
        let current = Self::value(&self.form[IMAP_PORT], cx);
        if current.trim().is_empty()
            || ["993", "995", "443", "143", "110"].contains(&current.trim())
        {
            Self::set(&self.form[IMAP_PORT], port(p), w, cx);
            self.incoming_starttls = false;
        }
        self.provider = p;
        self.oauth = false;
    }
    /// How the account being added signs in: the service's own way, or a
    /// typed API token or app password where the person chose one instead
    /// of the browser.
    pub(super) fn sign_in(&self) -> SignIn {
        match self.service.sign_in() {
            SignIn::Browser if self.setup_token => SignIn::Password,
            other => other,
        }
    }
    /// Switches the setup form between the browser and a typed API token
    /// or app password (`Service::token_instead`).
    pub(super) fn use_token(&mut self, on: bool, w: &mut Window, cx: &mut Context<Self>) {
        if self.connecting || self.service.token_instead().is_none() {
            return;
        }
        self.cancel.store(true, Ordering::Relaxed);
        self.backend.forget_sign_in();
        self.sign_in_retry = false;
        self.status.clear();
        self.setup_token = on;
        self.oauth = !on;
        Self::set(&self.form[PASSWORD], "", w, cx);
        let field = if Self::value(&self.form[EMAIL], cx).is_empty() {
            EMAIL
        } else {
            PASSWORD
        };
        if on {
            self.form[field].update(cx, |s, cx| s.focus(w, cx));
        }
        cx.notify();
    }
    /// The account the setup form describes. Browser and Pinal sign-in learn
    /// the address from the provider.
    pub(super) fn setup_account(&self, cx: &App) -> Account {
        let value = |i: usize| Self::value(&self.form[i], cx).trim().to_owned();
        let email = value(EMAIL);
        let mut a = match self.sign_in() {
            SignIn::Pinal => Service::Pinal.account("").unwrap(),
            SignIn::Browser => {
                let mut a = self
                    .service
                    .account(&email)
                    .unwrap_or_else(|| Account::new(self.service.provider()));
                let client = if a.provider == Provider::Jmap {
                    crate::sync::oauth::jmap_client(&a)
                } else {
                    crate::sync::oauth::client(a.provider)
                };
                a.oauth = true;
                a.client_id = client.id;
                a.client_secret = client.secret;
                a.email = email.clone();
                a.api = self.setup_api && matches!(a.provider, Provider::Gmail | Provider::Outlook);
                a
            }
            SignIn::Password | SignIn::Proton | SignIn::Tuta => {
                let mut a = self
                    .service
                    .account(&email)
                    .unwrap_or_else(|| Account::new(self.provider));
                a.oauth = false;
                if self.manual || self.service == Service::Other {
                    a.provider = self.provider;
                    a.incoming_host = value(IMAP_HOST);
                    a.incoming_port = value(IMAP_PORT).parse().unwrap_or(0);
                    a.smtp_host = value(SMTP_HOST);
                    a.smtp_port = value(SMTP_PORT).parse().unwrap_or(0);
                    a.smtp_tls = self.smtp_tls;
                    a.incoming_starttls = self.incoming_starttls
                        && matches!(a.provider, Provider::Imap | Provider::Pop3);
                    a.username = value(LOGIN);
                    a.kerberos = self.setup_kerberos
                        && matches!(a.provider, Provider::Imap | Provider::Pop3 | Provider::Ews);
                    // Exchange: a whole EWS address, or a server.
                    if a.provider == Provider::Ews {
                        a.set_ews_server(&value(IMAP_HOST));
                    }
                }
                if self.service == Service::Exchange {
                    a.username = value(LOGIN);
                    a.kerberos = self.setup_kerberos;
                    let typed = value(IMAP_HOST);
                    if !typed.is_empty() {
                        a.set_ews_server(&typed);
                    }
                }
                // Exchange with hybrid modern authentication: a token from
                // the organization's Microsoft Entra, for its own server.
                if self.setup_sso && a.provider == Provider::Ews {
                    a.kerberos = false;
                    a.oauth = true;
                    a.client_id = value(SSO_CLIENT);
                    let issuer = value(SSO_ISSUER).trim_end_matches('/').to_owned();
                    let entra = url::Url::parse(&issuer)
                        .ok()
                        .and_then(|u| {
                            u.host_str()
                                .map(|h| h.eq_ignore_ascii_case("login.microsoftonline.com"))
                        })
                        .unwrap_or(false);
                    // Picacho's own registration with Microsoft, unless the
                    // administrator gave one.
                    if a.client_id.is_empty() && entra {
                        a.client_id = crate::sync::oauth::client(Provider::Outlook).id;
                    }
                    a.sso = Some(crate::manage::model::Sso {
                        issuer,
                        scope: self.sso_scope.clone(),
                    });
                }
                // The organization's single sign-on, found or chosen.
                else if self.setup_sso && matches!(a.provider, Provider::Imap | Provider::Pop3) {
                    a.provider = self.provider;
                    a.incoming_host = value(IMAP_HOST);
                    a.incoming_port = value(IMAP_PORT).parse().unwrap_or(0);
                    a.smtp_host = value(SMTP_HOST);
                    a.smtp_port = value(SMTP_PORT).parse().unwrap_or(0);
                    a.smtp_tls = self.smtp_tls;
                    a.incoming_starttls = self.incoming_starttls;
                    a.username = value(LOGIN);
                    a.kerberos = false;
                    a.oauth = true;
                    a.client_id = value(SSO_CLIENT);
                    a.sso = Some(crate::manage::model::Sso {
                        issuer: value(SSO_ISSUER).trim_end_matches('/').to_owned(),
                        scope: self.sso_scope.clone(),
                    });
                    // JMAP sends through the server it reads from.
                    if a.provider == Provider::Jmap {
                        a.smtp_host = a.incoming_host.clone();
                        a.smtp_port = a.incoming_port;
                    }
                }
                // A JMAP server's own browser sign-in, chosen in the form.
                if a.provider == Provider::Jmap && self.oauth {
                    a.oauth = true;
                    a.client_id = crate::sync::oauth::jmap_client(&a).id;
                    if a.client_id.is_empty() {
                        a.client_id = value(SSO_CLIENT);
                    }
                }
                a
            }
        };
        a.service = self.service;
        a.ews_basic = self.setup_basic && a.ews() && !a.oauth && !a.kerberos && a.sso.is_none();
        a.email = if a.service == Service::Pinal {
            String::new()
        } else {
            email
        };
        a.name = a.email.clone();
        self.apply_signing_key(&mut a);
        a
    }
    pub(super) fn connect(&mut self, cx: &mut Context<Self>) {
        self.connect_with(cx, false)
    }
    /// `connect`; `on_device`: signed in on another device (RFC 8628).
    pub(super) fn connect_with(&mut self, cx: &mut Context<Self>, on_device: bool) {
        if self.connecting {
            return;
        }
        if self.service.sign_in().stepped() {
            return self.proton_continue(None, cx);
        }
        let a = self.setup_account(cx);
        let password = Self::value(&self.form[PASSWORD], cx);
        let password = if a.service == Service::Gmail {
            password.replace(' ', "")
        } else {
            password
        };
        if self.sign_in().typed() {
            if let Err(e) = a.validate() {
                self.notice(e.to_string(), true, cx);
                return;
            }
            if password.is_empty() && !a.oauth && !a.kerberos && a.sso.is_none() {
                self.notice(
                    t!(
                        "ui-enter-your",
                        to_lowercase = self.service.password_label().to_lowercase()
                    ),
                    true,
                    cx,
                );
                return;
            }
        }
        let taken: Vec<String> = self.accounts.iter().map(|a| a.email.clone()).collect();
        if taken
            .iter()
            .any(|e| !a.email.is_empty() && e.eq_ignore_ascii_case(&a.email))
        {
            self.notice(t!("ui-this-account-is-already-added"), true, cx);
            return;
        }
        self.sign_in_step = SignInStep::Browser;
        if on_device {
            self.start_connect(cx, move |b, cancel| b.connect_on_device(&a, &taken, cancel));
            return;
        }
        self.start_connect(cx, move |b, cancel| b.connect(&a, password, &taken, cancel));
    }
    /// Follows the backend's progress on this sign-in until it ends or is
    /// replaced, so the waiting text moves on once the browser answers.
    pub(in crate::display) fn follow_sign_in(&mut self, cx: &mut Context<Self>) {
        let cancel = self.cancel.clone();
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(150))
                    .await;
                let running = this.update(cx, |this, cx| {
                    if !this.connecting || !Arc::ptr_eq(&this.cancel, &cancel) {
                        return false;
                    }
                    let step = this.backend.sign_in_step();
                    if step != this.sign_in_step {
                        this.sign_in_step = step;
                        cx.notify();
                    }
                    let code = this.backend.sign_in_code();
                    if code != this.sign_in_code {
                        this.sign_in_code = code;
                        cx.notify();
                    }
                    let device = this.backend.sign_in_device();
                    if device != this.sign_in_device {
                        this.sign_in_device = device;
                        cx.notify();
                    }
                    if this.key_method.is_some() {
                        let prompt = this.backend.proton_prompt();
                        if prompt != this.key_prompt {
                            this.key_prompt = prompt;
                            cx.notify();
                        }
                    }
                    true
                });
                if !matches!(running, Ok(true)) {
                    break;
                }
            }
        })
        .detach();
    }
    /// Runs a new-account sign-in (or its retry) and applies the result.
    pub(super) fn start_connect(
        &mut self,
        cx: &mut Context<Self>,
        sign_in: impl FnOnce(&Backend, Arc<AtomicBool>) -> anyhow::Result<Account> + Send + 'static,
    ) {
        self.connecting = true;
        self.sign_in_retry = false;
        self.cancel = Arc::new(AtomicBool::new(false));
        let cancel = self.cancel.clone();
        let cancelled = cancel.clone();
        self.status.clear();
        self.error = false;
        self.follow_sign_in(cx);
        self.task(
            cx,
            move |b| {
                let saved = sign_in(&b, cancel)?;
                let encrypted = saved.service == Service::Pinal && b.encrypted(&saved);
                Ok((saved, encrypted))
            },
            move |this, result, cx| {
                if cancelled.load(Ordering::Relaxed) {
                    return;
                }
                this.connecting = false;
                match result {
                    Ok((saved, encrypted)) => this.connected(saved, encrypted, cx),
                    // The whole chain: a bare "Sign-in needs attention" hides
                    // whether the token step or the mail server refused.
                    Err(e) => {
                        this.sign_in_retry = this.backend.can_retry_sign_in();
                        // An Exchange server that takes only Basic: the
                        // choice to allow it is shown, for trying again.
                        if e.downcast_ref::<crate::sync::ews::BasicOnly>().is_some() {
                            this.setup_basic_offered = true;
                        }
                        this.notice(format!("{e:#}"), true, cx)
                    }
                }
            },
        );
    }
    /// Shows a newly added account and starts syncing it.
    pub(in crate::display) fn connected(
        &mut self,
        saved: Account,
        encrypted: bool,
        cx: &mut Context<Self>,
    ) {
        if encrypted {
            self.encrypted.insert(saved.id.clone());
        }
        self.accounts.push(saved.clone());
        self.sync_tree();
        self.load_avatar(saved.clone(), cx);
        self.account = Some(saved.id.clone());
        self.update_scope();
        if self.onboarding {
            self.step = Step::Done;
            self.anim += 1;
        } else {
            self.notice(t!("ui-added", email = saved.email), false, cx);
        }
        self.modal = None;
        self.folder = Folder::Inbox;
        self.messages.clear();
        self.visible.clear();
        self.selected = None;
        self.load_generation += 1;
        self.filter(cx);
        if self.onboarding {
            self.status.clear();
        }
        self.refresh(cx);
    }
    /// Repeats the step after the browser that failed, in the open setup or
    /// sign-in-again form.
    pub(super) fn retry_sign_in(&mut self, cx: &mut Context<Self>) {
        if self.connecting || !self.sign_in_retry {
            return;
        }
        match self.modal.clone() {
            Some(Modal::Reconnect(id)) => self.retry_reconnect(id, cx),
            _ if self.step == Step::Credentials => {
                self.sign_in_step = SignInStep::Finishing;
                self.start_connect(cx, |b, cancel| b.retry_sign_in(cancel))
            }
            _ => {}
        }
    }
}
