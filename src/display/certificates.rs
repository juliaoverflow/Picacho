//! Settings → Network → Certificates (`sync::trust`): certificate
//! authorities trusted in Picacho beyond the system's (a company's own
//! root, for connections and/or S/MIME), servers whose certificate is
//! accepted although it doesn't verify (exceptions, by fingerprint), the
//! connections lately refused for their certificates, and looking at a
//! server's certificate before trusting it.
use super::*;
use crate::sync::trust::{self, Acceptance, Probe, Settings as Trust, Upgrade};

#[derive(Clone, Debug, PartialEq)]
pub(super) enum CertificatesAction {
    /// Chooses files of authorities to trust for connections.
    ImportAuthorities,
    /// What an authority (by fingerprint) is trusted for: connections,
    /// S/MIME.
    Scope([u8; 32], bool, bool),
    RemoveAuthority([u8; 32]),
    /// An authority's details shown or hidden.
    Details([u8; 32]),
    RemoveException(String, u16),
    /// How the server examined reaches TLS.
    Upgrade(Upgrade),
    /// Looks at the certificate of the server typed.
    Examine,
    /// Looks at the certificate of a server lately refused.
    ExamineRecent(String, u16, Upgrade),
    DismissRecent(String, u16),
    /// Accepts the certificate examined for its server.
    TrustServer,
    /// Trusts the authority at the top of the chain examined.
    TrustAuthority,
    CloseProbe,
}

pub(super) struct CertificatesUi {
    host: Entity<InputState>,
    port: Entity<InputState>,
    upgrade: Upgrade,
    /// What's trusted, as last read or saved.
    trust: Trust,
    probing: bool,
    saving: bool,
    /// What the last examination found.
    probe: Option<Probe>,
    /// What the last action found: whether it worked, and what it said.
    status: Option<(bool, String)>,
    /// The authority whose details are open.
    details: Option<[u8; 32]>,
    /// The organization's authorities (its policy's), shown read only.
    managed: Vec<trust::Authority>,
}

impl CertificatesUi {
    pub(super) fn new(store: &Store, window: &mut Window, cx: &mut App) -> Self {
        Self {
            host: input(t!("trust-host-placeholder"), false, window, cx),
            port: input("993", false, window, cx),
            upgrade: Upgrade::None,
            trust: trust::saved(store),
            probing: false,
            saving: false,
            probe: None,
            status: None,
            details: None,
            managed: trust::managed_authorities(),
        }
    }

    /// Enter in the server's fields examines it.
    pub(super) fn subscribe(
        &self,
        window: &mut Window,
        cx: &mut Context<MailApp>,
    ) -> Vec<Subscription> {
        self.fields()
            .into_iter()
            .map(|(state, _)| {
                cx.subscribe_in(state, window, |this, _, event, w, cx| {
                    if matches!(event, InputEvent::PressEnter { .. }) {
                        this.certificates_action(CertificatesAction::Examine, w, cx);
                    }
                })
            })
            .collect()
    }

    /// The fields, with whether each is a port (`true`) or a server's
    /// name, for the phone's keyboard.
    pub(super) fn fields(&self) -> [(&Entity<InputState>, bool); 2] {
        [(&self.host, false), (&self.port, true)]
    }
}

/// A date as Settings shows certificates' (the ISO form: certificates
/// are compared across systems and languages).
fn day(timestamp: i64) -> String {
    chrono::DateTime::from_timestamp(timestamp, 0)
        .map(|d| d.format("%Y-%m-%d").to_string())
        .unwrap_or_else(|| "?".into())
}

/// The start of a fingerprint, enough to tell certificates apart at a
/// glance (the whole one is in the details).
fn short_fingerprint(info: &trust::CertInfo) -> String {
    info.fingerprint().chars().take(23).collect()
}

/// A typed port: empty takes the usual one for `upgrade`.
fn typed_port(text: &str, upgrade: Upgrade) -> Option<u16> {
    let text = text.trim();
    if text.is_empty() {
        return Some(match upgrade {
            Upgrade::None => 993,
            Upgrade::Imap => 143,
            Upgrade::Pop => 110,
            Upgrade::Smtp => 587,
            Upgrade::Sieve => 4190,
            Upgrade::Ldap => 389,
        });
    }
    text.parse::<u16>().ok().filter(|p| *p != 0)
}

impl MailApp {
    fn examine(&mut self, host: String, port: u16, upgrade: Upgrade, cx: &mut Context<Self>) {
        if self.certificates.probing {
            return;
        }
        self.certificates.probing = true;
        self.certificates.status = None;
        self.certificates.probe = None;
        self.task(
            cx,
            move |_| trust::probe(&host, port, upgrade),
            |this, result, _| {
                this.certificates.probing = false;
                match result {
                    Ok(probe) => this.certificates.probe = Some(probe),
                    Err(e) => this.certificates.status = Some((false, format!("{e:#}"))),
                }
            },
        );
    }

    /// Changes what's trusted with `change` (on the latest saved, not the
    /// page's copy, which another window may have outdated), saves it, and
    /// examines the server again where one was being looked at.
    fn change_trust(
        &mut self,
        change: impl FnOnce(&mut Trust) -> anyhow::Result<String> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        if self.certificates.saving {
            return;
        }
        self.certificates.saving = true;
        self.certificates.status = None;
        let again = self
            .certificates
            .probe
            .as_ref()
            .map(|p| (p.host.clone(), p.port, p.upgrade));
        self.task(
            cx,
            move |b| {
                let mut settings = b.trust();
                let said = change(&mut settings)?;
                b.set_trust(&settings)?;
                // Looked at again with what's trusted now; it failing
                // doesn't undo the change.
                let probe =
                    again.and_then(|(host, port, upgrade)| trust::probe(&host, port, upgrade).ok());
                Ok((trust::active(), said, probe))
            },
            |this, result, cx| {
                this.certificates.saving = false;
                match result {
                    Ok((settings, said, probe)) => {
                        this.certificates.trust = settings;
                        if probe.is_some() {
                            this.certificates.probe = probe;
                        }
                        this.certificates.status = Some((true, said.clone()));
                        this.notice(said, false, cx);
                    }
                    Err(e) => this.certificates.status = Some((false, format!("{e:#}"))),
                }
            },
        );
    }

    pub(super) fn certificates_action(
        &mut self,
        action: CertificatesAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            CertificatesAction::ImportAuthorities => {
                let picker = cx.prompt_for_paths(PathPromptOptions {
                    files: true,
                    directories: false,
                    multiple: true,
                    prompt: Some(t!("trust-add-authority").into()),
                });
                cx.spawn(async move |this, cx| {
                    let Ok(Ok(Some(paths))) = picker.await else {
                        return;
                    };
                    let _ = this.update(cx, |this, cx| {
                        this.change_trust(
                            move |settings| {
                                let mut added = 0;
                                for path in &paths {
                                    let data = read_bounded(path, trust::MAX_FILE)?;
                                    added += settings.add_authorities(&data, true, false)?;
                                }
                                Ok(t!("trust-authorities-added", n = added))
                            },
                            cx,
                        );
                    });
                })
                .detach();
            }
            CertificatesAction::Scope(fp, connections, smime) => {
                self.change_trust(
                    move |settings| {
                        settings.set_scope(&fp, connections, smime);
                        Ok(t!("trust-saved").into())
                    },
                    cx,
                );
            }
            CertificatesAction::RemoveAuthority(fp) => {
                if self.certificates.details == Some(fp) {
                    self.certificates.details = None;
                }
                self.change_trust(
                    move |settings| {
                        settings.remove_authority(&fp);
                        Ok(t!("trust-authority-removed").into())
                    },
                    cx,
                );
            }
            CertificatesAction::Details(fp) => {
                self.certificates.details = if self.certificates.details == Some(fp) {
                    None
                } else {
                    Some(fp)
                };
            }
            CertificatesAction::RemoveException(host, port) => {
                self.change_trust(
                    move |settings| {
                        settings.remove_exception(&host, port);
                        Ok(t!("trust-exception-removed").into())
                    },
                    cx,
                );
            }
            CertificatesAction::Upgrade(upgrade) => self.certificates.upgrade = upgrade,
            CertificatesAction::Examine => {
                let host = Self::value(&self.certificates.host, cx);
                let upgrade = self.certificates.upgrade;
                let Some(port) = typed_port(&Self::value(&self.certificates.port, cx), upgrade)
                else {
                    self.certificates.status = Some((false, t!("trust-invalid-port").into()));
                    cx.notify();
                    return;
                };
                let normalized = trust::normalize_host(&host);
                if !trust::valid_host(&normalized) {
                    self.certificates.status = Some((false, t!("trust-invalid-host").into()));
                    cx.notify();
                    return;
                }
                self.examine(normalized, port, upgrade, cx);
            }
            CertificatesAction::ExamineRecent(host, port, upgrade) => {
                Self::set(&self.certificates.host, &host, w, cx);
                Self::set(&self.certificates.port, port.to_string(), w, cx);
                self.certificates.upgrade = upgrade;
                self.examine(host, port, upgrade, cx);
            }
            CertificatesAction::DismissRecent(host, port) => trust::forget_recent(&host, port),
            CertificatesAction::TrustServer => {
                let Some(probe) = &self.certificates.probe else {
                    return;
                };
                let (host, port) = (probe.host.clone(), probe.port);
                let der = probe.leaf().0.clone();
                self.change_trust(
                    move |settings| {
                        settings.add_exception(&host, port, &der)?;
                        trust::forget_recent(&host, port);
                        Ok(t!(
                            "trust-exception-added",
                            host = host.as_str(),
                            port = port.to_string()
                        ))
                    },
                    cx,
                );
            }
            CertificatesAction::TrustAuthority => {
                let Some((der, info)) = self
                    .certificates
                    .probe
                    .as_ref()
                    .and_then(|p| p.authority())
                    .cloned()
                else {
                    return;
                };
                self.change_trust(
                    move |settings| {
                        settings.add_authority_der(&der)?;
                        Ok(t!("trust-authority-added", name = info.subject.as_str()))
                    },
                    cx,
                );
            }
            CertificatesAction::CloseProbe => self.certificates.probe = None,
        }
        cx.notify();
    }

    /// Settings → Network's certificate groups.
    pub(super) fn certificates_groups(&self, cx: &Context<Self>) -> Vec<Div> {
        vec![
            self.authorities_group(cx),
            self.exceptions_group(cx),
            self.examine_group(cx),
        ]
    }

    fn caption(&self, text: impl Into<SharedString>) -> Div {
        let c = self.colors();
        div()
            .text_size(c.ts(12.))
            .text_color(rgb(c.muted))
            .child(text.into())
    }

    /// A certificate's line: its name, and what to tell it by.
    fn certificate_line(&self, title: String, caption: String) -> Div {
        let c = self.colors();
        div()
            .flex_1()
            .min_w(px(200.))
            .flex()
            .flex_col()
            .gap(px(2.))
            .child(
                div()
                    .text_size(self.ts(13.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(title),
            )
            .child(
                div()
                    .text_size(self.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(caption),
            )
    }

    /// The details of a certificate, as they're compared with what its
    /// owner says.
    fn certificate_details(&self, id: String, info: &trust::CertInfo) -> Stateful<Div> {
        let c = self.colors();
        let row = |label: &str, value: String| {
            div()
                .flex()
                .flex_wrap()
                .gap_x_2()
                .child(
                    div()
                        .w(px(110.))
                        .flex_shrink_0()
                        .text_color(rgb(c.muted))
                        .child(label.to_owned()),
                )
                .child(div().flex_1().min_w(px(160.)).child(value))
        };
        let names = if info.names.is_empty() {
            "—".to_owned()
        } else {
            let mut shown = info
                .names
                .iter()
                .take(12)
                .cloned()
                .collect::<Vec<_>>()
                .join(", ");
            if info.names.len() > 12 {
                shown.push_str(&t!("trust-and-more", n = info.names.len() - 12));
            }
            shown
        };
        div()
            .id(SharedString::from(id))
            .p_2()
            .rounded(px(radius_sm()))
            .bg(rgb(c.bg))
            .flex()
            .flex_col()
            .gap_1()
            .text_size(c.ts(12.))
            .child(row(t!("trust-subject"), info.subject_dn.clone()))
            .child(row(t!("trust-issuer"), info.issuer_dn.clone()))
            .child(row(t!("trust-names"), names))
            .child(row(
                t!("trust-valid"),
                t!(
                    "trust-valid-range",
                    from = day(info.not_before),
                    until = day(info.not_after)
                ),
            ))
            .child(row(t!("trust-serial"), info.serial.clone()))
            .child(row("SHA-256", info.fingerprint()))
    }

    fn authorities_group(&self, cx: &Context<Self>) -> Div {
        let ui = &self.certificates;
        let act = |a: CertificatesAction| Action::Certificates(a);
        let busy = ui.saving;
        let now = chrono::Utc::now().timestamp();
        let mut rows = Rows::new().row(self.caption(t!("trust-authorities-explained")));
        if ui.trust.authorities.is_empty() && ui.managed.is_empty() {
            rows = rows.row(self.caption(t!("trust-no-authorities")));
        }
        // The organization's, which its policy keeps: shown, never changed.
        for (i, a) in ui.managed.iter().enumerate() {
            let fp = a.info.sha256;
            let caption = t!(
                "trust-authority-caption",
                issuer = a.info.issuer.as_str(),
                until = day(a.info.not_after),
                fingerprint = short_fingerprint(&a.info)
            );
            let purpose = match (a.connections, a.smime) {
                (true, true) => t!("trust-managed-both"),
                (false, true) => t!("trust-managed-smime"),
                _ => t!("trust-managed-connections"),
            };
            let mut entry = div().flex().flex_col().gap_2().child(
                div()
                    .id(SharedString::from(format!("trust-managed-{i}")))
                    .debug_selector(move || format!("trust-managed-{i}"))
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_x_4()
                    .gap_y_2()
                    .child(self.certificate_line(a.info.subject.clone(), caption))
                    .child(self.caption(purpose))
                    .child(self.button(
                        format!("trust-managed-details-{i}"),
                        if ui.details == Some(fp) {
                            t!("trust-hide-details")
                        } else {
                            t!("trust-show-details")
                        },
                        "",
                        act(CertificatesAction::Details(fp)),
                        false,
                        cx,
                    )),
            );
            if ui.details == Some(fp) {
                entry = entry
                    .child(self.certificate_details(format!("trust-managed-cert-{i}"), &a.info));
            }
            rows = rows.row(entry);
        }
        for (i, a) in ui.trust.authorities.iter().enumerate() {
            let fp = a.info.sha256;
            let expired = !a.info.current_at(now);
            let caption = t!(
                "trust-authority-caption",
                issuer = a.info.issuer.as_str(),
                until = day(a.info.not_after),
                fingerprint = short_fingerprint(&a.info)
            );
            let line = self
                .certificate_line(a.info.subject.clone(), caption)
                .when(expired, |d| {
                    d.child(
                        div()
                            .text_size(self.ts(12.))
                            .text_color(rgb(self.colors().danger))
                            .child(t!("trust-problem-expired")),
                    )
                });
            let toggles = div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_3()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(self.caption(t!("trust-for-connections")))
                        .child(
                            self.switch(
                                format!("trust-connections-{i}"),
                                a.connections,
                                act(CertificatesAction::Scope(fp, !a.connections, a.smime)),
                                cx,
                            )
                            .aria_label(t!("trust-for-connections")),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(self.caption(t!("trust-for-smime")))
                        .child(
                            self.switch(
                                format!("trust-smime-{i}"),
                                a.smime,
                                act(CertificatesAction::Scope(fp, a.connections, !a.smime)),
                                cx,
                            )
                            .aria_label(t!("trust-for-smime")),
                        ),
                )
                .child(self.button(
                    format!("trust-details-{i}"),
                    if ui.details == Some(fp) {
                        t!("trust-hide-details")
                    } else {
                        t!("trust-show-details")
                    },
                    "",
                    act(CertificatesAction::Details(fp)),
                    false,
                    cx,
                ))
                .child(
                    self.button(
                        format!("trust-remove-authority-{i}"),
                        t!("trust-remove"),
                        "trash",
                        Self::ask(
                            t!("trust-remove-authority-title"),
                            t!(
                                "trust-remove-authority-body",
                                name = a.info.subject.as_str()
                            ),
                            t!("trust-remove"),
                            act(CertificatesAction::RemoveAuthority(fp)),
                        ),
                        false,
                        cx,
                    )
                    .when(busy, |d| d.opacity(0.6)),
                );
            let mut entry = div().flex().flex_col().gap_2().child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_x_4()
                    .gap_y_2()
                    .child(line)
                    .child(toggles),
            );
            if ui.details == Some(fp) {
                entry =
                    entry.child(self.certificate_details(format!("trust-authority-{i}"), &a.info));
            }
            rows = rows.row(entry);
        }
        rows = rows.row(
            div().flex().justify_end().child(
                self.button(
                    "trust-add-authority",
                    t!("trust-add-authority"),
                    "upload",
                    act(CertificatesAction::ImportAuthorities),
                    false,
                    cx,
                )
                .when(busy, |d| d.opacity(0.6)),
            ),
        );
        self.settings_group(t!("trust-authorities"), rows)
    }

    fn exceptions_group(&self, cx: &Context<Self>) -> Div {
        let ui = &self.certificates;
        let act = |a: CertificatesAction| Action::Certificates(a);
        let mut rows = Rows::new().row(self.caption(t!("trust-exceptions-explained")));
        if ui.trust.exceptions.is_empty() {
            rows = rows.row(self.caption(t!("trust-no-exceptions")));
        }
        for (i, e) in ui.trust.exceptions.iter().enumerate() {
            let caption = t!(
                "trust-exception-caption",
                name = e.info.subject.as_str(),
                until = day(e.info.not_after),
                fingerprint = e.info.fingerprint()
            );
            rows = rows.row(
                div()
                    .id(SharedString::from(format!("trust-exception-{i}")))
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_x_4()
                    .gap_y_2()
                    .child(self.certificate_line(format!("{}:{}", e.host, e.port), caption))
                    .child(self.button(
                        format!("trust-remove-exception-{i}"),
                        t!("trust-remove"),
                        "trash",
                        Self::ask(
                            t!("trust-remove-exception-title"),
                            t!(
                                "trust-remove-exception-body",
                                host = e.host.as_str(),
                                port = e.port.to_string()
                            ),
                            t!("trust-remove"),
                            act(CertificatesAction::RemoveException(e.host.clone(), e.port)),
                        ),
                        false,
                        cx,
                    )),
            );
        }
        self.settings_group(t!("trust-exceptions"), rows)
    }

    fn examine_group(&self, cx: &Context<Self>) -> Div {
        let c = self.colors();
        let ui = &self.certificates;
        let act = |a: CertificatesAction| Action::Certificates(a);
        let busy = ui.probing || ui.saving;
        let mut rows = Rows::new();
        let recent = trust::recent();
        if !recent.is_empty() {
            rows = rows.row(self.caption(t!("trust-recent-explained")));
            for (i, r) in recent.iter().enumerate() {
                rows = rows.row(
                    div()
                        .id(SharedString::from(format!("trust-recent-{i}")))
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_x_4()
                        .gap_y_2()
                        .child(
                            self.certificate_line(
                                format!("{}:{}", r.host, r.port),
                                r.error.clone(),
                            ),
                        )
                        .child(
                            div()
                                .flex()
                                .gap_2()
                                .child(self.button(
                                    format!("trust-examine-recent-{i}"),
                                    t!("trust-examine"),
                                    "shield",
                                    act(CertificatesAction::ExamineRecent(
                                        r.host.clone(),
                                        r.port,
                                        r.upgrade,
                                    )),
                                    false,
                                    cx,
                                ))
                                .child(self.button(
                                    format!("trust-dismiss-recent-{i}"),
                                    t!("trust-dismiss"),
                                    "",
                                    act(CertificatesAction::DismissRecent(r.host.clone(), r.port)),
                                    false,
                                    cx,
                                )),
                        ),
                );
            }
        }
        let text_field = |id: &'static str, state: &Entity<InputState>, width: f32| {
            div()
                .id(id)
                .debug_selector(move || id.into())
                .w(px(width))
                .max_w_full()
                .child(field(Input::new(state), c, busy))
        };
        let upgrades = self
            .segmented(
                "trust-upgrade",
                Upgrade::ALL
                    .into_iter()
                    .map(|u| {
                        (
                            u.label().to_owned(),
                            act(CertificatesAction::Upgrade(u)),
                            ui.upgrade == u,
                        )
                    })
                    .collect(),
                cx,
            )
            .max_w(px(620.));
        rows = rows
            .row(self.caption(t!("trust-examine-explained")))
            .row(
                div()
                    .flex()
                    .flex_wrap()
                    .items_end()
                    .gap_2()
                    .child(self.setting(
                        t!("trust-host"),
                        "",
                        text_field("trust-host", &ui.host, 300.),
                    ))
                    .child(self.setting(
                        t!("trust-port"),
                        "",
                        text_field("trust-port", &ui.port, 100.),
                    ))
                    .child(
                        self.button(
                            "trust-examine",
                            t!("trust-examine"),
                            "shield",
                            act(CertificatesAction::Examine),
                            true,
                            cx,
                        )
                        .when(busy, |d| d.opacity(0.6)),
                    ),
            )
            .row(self.setting(t!("trust-upgrade"), "", upgrades));
        let status = if ui.probing {
            Some((c.muted, t!("trust-examining").to_owned()))
        } else if ui.saving {
            Some((c.muted, t!("trust-saving").to_owned()))
        } else {
            ui.status
                .as_ref()
                .map(|(ok, said)| (if *ok { c.accent } else { c.danger }, said.clone()))
        };
        if let Some((color, said)) = status {
            rows = rows.row(
                div()
                    .id("trust-status")
                    .debug_selector(|| "trust-status".into())
                    .text_size(c.ts(12.))
                    .text_color(rgb(color))
                    .child(said),
            );
        }
        if let Some(probe) = &ui.probe {
            rows = rows.row(self.probe_card(probe, cx));
        }
        self.settings_group(t!("trust-examine-title"), rows)
    }

    /// What examining a server found, with the choices it leaves.
    fn probe_card(&self, probe: &Probe, cx: &Context<Self>) -> Stateful<Div> {
        let c = self.colors();
        let act = |a: CertificatesAction| Action::Certificates(a);
        let busy = self.certificates.saving;
        let (_, leaf) = probe.leaf();
        let (verdict, color) = match &probe.acceptance {
            Ok(Acceptance::Verified) => (t!("trust-accepted-verified").to_owned(), c.accent),
            Ok(Acceptance::Exception) => (t!("trust-accepted-exception").to_owned(), c.accent),
            Err(e) => (t!("trust-refused", error = e.as_str()), c.danger),
        };
        let mut card = div()
            .id("trust-probe")
            .debug_selector(|| "trust-probe".into())
            .p_3()
            .rounded(px(radius_md()))
            .border_1()
            .border_color(rgb(c.border))
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .flex_1()
                            .text_size(self.ts(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(format!("{}:{}", probe.host, probe.port)),
                    )
                    .child(self.button(
                        "trust-close-probe",
                        t!("trust-close"),
                        "",
                        act(CertificatesAction::CloseProbe),
                        false,
                        cx,
                    )),
            )
            .child(
                div()
                    .id("trust-verdict")
                    .debug_selector(|| "trust-verdict".into())
                    .text_size(c.ts(12.))
                    .text_color(rgb(color))
                    .child(verdict),
            );
        if !probe.problems.is_empty() {
            card = card.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.danger))
                    .children(probe.problems.iter().map(|p| {
                        div()
                            .flex()
                            .gap_1()
                            .child(icon_el("warning", 13., c.danger))
                            .child(p.message())
                    })),
            );
        }
        card = card.child(self.certificate_details("trust-probe-leaf".into(), leaf));
        if probe.chain.len() > 1 {
            card = card.child(self.caption(t!(
                "trust-chain",
                names = probe
                    .chain
                    .iter()
                    .skip(1)
                    .map(|(_, i)| i.subject.clone())
                    .collect::<Vec<_>>()
                    .join(" → ")
            )));
        }
        let excepted = self
            .certificates
            .trust
            .exception_for(&probe.host, probe.port)
            .is_some_and(|e| e.info.sha256 == leaf.sha256);
        let mut choices = div().flex().flex_wrap().gap_2().justify_end();
        if probe.acceptance.is_err() && !excepted {
            choices = choices.child(
                self.danger_button(
                    "trust-server",
                    t!("trust-this-certificate"),
                    "shield",
                    act(CertificatesAction::TrustServer),
                    cx,
                )
                .when(busy, |d| d.opacity(0.6)),
            );
        }
        if let Some((_, authority)) = probe.authority()
            && probe.acceptance.is_err()
            && self
                .certificates
                .trust
                .authority(&authority.sha256)
                .is_none()
        {
            choices = choices.child(
                self.button(
                    "trust-authority",
                    &t!("trust-its-authority", name = authority.subject.as_str()),
                    "lock",
                    act(CertificatesAction::TrustAuthority),
                    false,
                    cx,
                )
                .when(busy, |d| d.opacity(0.6)),
            );
        }
        if probe.acceptance.is_err() {
            card = card.child(self.caption(t!("trust-before-trusting")));
        }
        card.child(choices)
    }
}

/// Reads `path`, refusing files larger than `max` before reading them.
fn read_bounded(path: &std::path::Path, max: u64) -> anyhow::Result<Vec<u8>> {
    use std::io::Read as _;
    let file = crate::sys::fs::File::open(path)?;
    anyhow::ensure!(
        file.metadata()?.len() <= max,
        t!("trust-file-too-large", file = path.display().to_string())
    );
    let mut data = Vec::new();
    file.take(max + 1).read_to_end(&mut data)?;
    anyhow::ensure!(
        data.len() as u64 <= max,
        t!("trust-file-too-large", file = path.display().to_string())
    );
    Ok(data)
}

#[cfg(test)]
mod tests {
    use super::super::tests::{act, frame, two_accounts};
    use super::*;
    use std::prelude::v1::test;

    /// The groups draw on Settings → Network; a server name that can't
    /// be one is refused before anything connects.
    #[gpui::test]
    fn the_certificates_groups_show_and_refuse_bad_servers(cx: &mut gpui::TestAppContext) {
        let (view, cx, _store) = two_accounts(cx);
        act(&view, Action::Settings, cx);
        act(&view, Action::SettingsPage(Page::Network), cx);
        frame(cx);
        assert!(cx.debug_bounds("trust-add-authority").is_some());
        assert!(cx.debug_bounds("trust-host").is_some());
        assert!(cx.debug_bounds("trust-upgrade-0").is_some());
        view.update_in(cx, |this, w, cx| {
            this.certificates
                .host
                .update(cx, |i, cx| i.set_text("not a host", w, cx));
        });
        act(&view, Action::Certificates(CertificatesAction::Examine), cx);
        cx.run_until_parked();
        view.read_with(cx, |this, _| {
            let (ok, said) = this.certificates.status.clone().expect("a status");
            assert!(!ok);
            assert_eq!(said, t!("trust-invalid-host"));
            assert!(!this.certificates.probing);
        });
        act(
            &view,
            Action::Certificates(CertificatesAction::Upgrade(Upgrade::Smtp)),
            cx,
        );
        view.read_with(cx, |this, _| {
            assert_eq!(this.certificates.upgrade, Upgrade::Smtp)
        });
    }

    #[test]
    fn typed_ports_default_by_upgrade() {
        assert_eq!(typed_port("", Upgrade::Smtp), Some(587));
        assert_eq!(typed_port("", Upgrade::None), Some(993));
        assert_eq!(typed_port(" 8443 ", Upgrade::None), Some(8443));
        assert_eq!(typed_port("0", Upgrade::None), None);
        assert_eq!(typed_port("70000", Upgrade::None), None);
    }

    #[test]
    fn files_are_read_within_bounds() {
        let path = crate::sys::temp_dir().join(format!("picacho-trust-{}", uuid::Uuid::new_v4()));
        crate::sys::fs::write(&path, vec![b'x'; 100]).unwrap();
        assert_eq!(read_bounded(&path, 100).unwrap().len(), 100);
        assert!(read_bounded(&path, 99).is_err());
        crate::sys::fs::remove_file(&path).unwrap();
    }
}
