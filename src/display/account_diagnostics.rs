//! Settings → Diagnostics: for each account, its servers with what they
//! say they can do (and the RFCs that define it), how Picacho's last
//! connection to each was secured (TLS version, cipher suite,
//! certificate), its recent syncs with how long each took and each error;
//! security checks run on request (TLS, DANE, MTA-STS, TLS-RPT); and the
//! redacted diagnostic bundle for a bug report (`manage::diagnostics`).
use super::*;
use crate::manage::diagnostics::{
    self as diag, AccountReport, EndpointReport, Role, bundle,
    checks::{self, Accepted, Checks, DaneVerdict, DomainCheck, EndpointCheck, StsMode},
};
use crate::manage::store::SyncRun;
use crate::sync::health::{Certificate, Handshake, Server};
use std::collections::{HashMap, HashSet};

/// The logs a bundle excerpts: the window's process and the background one.
const LOGS: [&str; 2] = ["picacho", "background"];

#[derive(Clone, Debug, PartialEq)]
pub(super) enum DiagAction {
    /// Shows an account's diagnostics (from its own page too).
    Open(String),
    /// Reads what is recorded again.
    Refresh,
    /// Runs the security checks of the account shown.
    RunChecks,
    /// Copies the account's summary, redacted.
    CopySummary,
    /// Asks where to save the bundle, then writes it.
    Export,
    /// Forgets every account's recorded syncs and what was heard of
    /// servers (asked first).
    Clear,
}

#[derive(Default)]
pub(super) struct DiagUi {
    /// The account shown; the first in the sidebar where none is chosen.
    account: Option<String>,
    reports: Vec<AccountReport>,
    loading: bool,
    /// Reports were read at least once.
    loaded: bool,
    /// The last checks of each account, this session.
    checks: HashMap<String, Checks>,
    /// Accounts whose checks are running.
    checking: HashSet<String>,
    exporting: bool,
}

/// A time as Settings writes it.
fn when(at: i64) -> String {
    use crate::i18n::dates::Local as _;
    chrono::DateTime::from_timestamp(at, 0)
        .map(|t| t.with_timezone(&chrono::Local).local(t!("dates-full")))
        .unwrap_or_default()
}

/// A date as Settings writes it.
fn day(at: i64) -> String {
    use crate::i18n::dates::Local as _;
    chrono::DateTime::from_timestamp(at, 0)
        .map(|t| {
            t.with_timezone(&chrono::Local)
                .local(t!("dates-month-day-year"))
        })
        .unwrap_or_default()
}

/// A duration in SI units (the same in every language).
fn duration(millis: u64) -> String {
    if millis < 1000 {
        format!("{millis} ms")
    } else if millis < 60_000 {
        format!("{:.1} s", millis as f64 / 1000.)
    } else {
        format!("{} min {} s", millis / 60_000, (millis % 60_000) / 1000)
    }
}

/// How an account signs in, without with what.
fn sign_in(a: &Account) -> &'static str {
    if !a.client_certificate.is_empty() {
        t!("diagnostics-sign-in-certificate")
    } else if a.kerberos {
        t!("diagnostics-sign-in-kerberos")
    } else if a.oauth {
        t!("diagnostics-sign-in-oauth")
    } else if a.zero_access.as_ref().is_some_and(|z| z.app_password) {
        t!("diagnostics-sign-in-app-password")
    } else {
        t!("diagnostics-sign-in-password")
    }
}

/// A sync's folder as the person knows it.
fn scope_label(scope: &str) -> String {
    match scope.strip_prefix("remote:") {
        Some(name) => crate::sync::transport::decode_name(name),
        None => scope.to_owned(),
    }
}

/// A known detail's name in the interface's language; others (protocol
/// limits, version fields) by their own technical names.
fn detail_label(key: &str) -> String {
    match key {
        "greeting" => t!("diagnostics-detail-greeting").to_owned(),
        "before sign-in" => t!("diagnostics-detail-before-sign-in").to_owned(),
        "implementation" | "server" => t!("diagnostics-detail-software").to_owned(),
        "push" => t!("diagnostics-detail-push").to_owned(),
        other => other.to_owned(),
    }
}

impl MailApp {
    pub(super) fn diag_action(
        &mut self,
        action: DiagAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            DiagAction::Open(id) => {
                self.diag.account = Some(id);
                if self.page != Page::Diagnostics {
                    self.handle(Action::SettingsPage(Page::Diagnostics), w, cx);
                } else {
                    self.settings_scroll.set_offset(point(px(0.), px(0.)));
                }
            }
            DiagAction::Refresh => self.load_diagnostics(cx),
            DiagAction::RunChecks => self.run_checks(cx),
            DiagAction::CopySummary => {
                if let Some(text) = self.diag_summary() {
                    cx.write_to_clipboard(ClipboardItem::new_string(text));
                    self.notice(t!("diagnostics-summary-copied"), false, cx);
                }
            }
            DiagAction::Export => self.export_bundle(cx),
            DiagAction::Clear => {
                self.task(
                    cx,
                    |b| diag::clear(&b.store),
                    |this, result, cx| {
                        this.diag.checks.clear();
                        match result {
                            Ok(()) => this.notice(t!("diagnostics-cleared"), false, cx),
                            Err(e) => this.notice(format!("{e:#}"), true, cx),
                        }
                        this.load_diagnostics(cx);
                    },
                );
            }
        }
        cx.notify();
    }

    /// Reads every account's report again, off the window's thread.
    pub(super) fn load_diagnostics(&mut self, cx: &mut Context<Self>) {
        if self.diag.loading {
            return;
        }
        self.diag.loading = true;
        let accounts = self.accounts.clone();
        self.task(
            cx,
            move |b| Ok(diag::reports(&b.store, &accounts)),
            |this, result, cx| {
                this.diag.loading = false;
                this.diag.loaded = true;
                match result {
                    Ok(reports) => this.diag.reports = reports,
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                }
            },
        );
    }

    /// The account shown: the one chosen, while it is still here; else the
    /// first in the sidebar's order.
    fn diag_account(&self) -> Option<&Account> {
        self.diag
            .account
            .as_deref()
            .and_then(|id| self.accounts.iter().find(|a| a.id == id))
            .or_else(|| {
                tree::sidebar_ordered(&self.tree, &self.accounts)
                    .first()
                    .map(|(_, a)| *a)
            })
    }

    /// Runs the shown account's checks on a thread of their own (they wait
    /// on the network for many seconds; the background executor's few
    /// threads are left to the rest), then reads the reports again.
    fn run_checks(&mut self, cx: &mut Context<Self>) {
        let Some(a) = self.diag_account().cloned() else {
            return;
        };
        if !self.diag.checking.insert(a.id.clone()) {
            return;
        }
        let endpoints: Vec<diag::Endpoint> = self
            .diag
            .reports
            .iter()
            .find(|r| r.account == a.id)
            .map(|r| r.endpoints.iter().map(|e| e.endpoint.clone()).collect())
            .unwrap_or_else(|| diag::endpoints(&a));
        let (tx, rx) = futures::channel::oneshot::channel();
        let id = a.id.clone();
        let backend = self.backend.clone();
        let spawned = std::thread::Builder::new()
            .name("picacho-diagnostics".into())
            .spawn(move || {
                let checked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let selectors = checks::email_domain(&a.email)
                        .map(|d| backend.dkim_selectors(&a, &d))
                        .unwrap_or_default();
                    checks::run(&a, &endpoints, &selectors)
                }));
                let _ = tx.send(checked.ok());
            });
        if let Err(e) = spawned {
            self.diag.checking.remove(&id);
            self.notice(format!("{e:#}"), true, cx);
            return;
        }
        cx.spawn(async move |this, cx| {
            let checked = rx.await.ok().flatten();
            let _ = this.update(cx, |this, cx| {
                this.diag.checking.remove(&id);
                match checked {
                    Some(checked) => {
                        this.diag.checks.insert(id, checked);
                    }
                    None => this.notice(t!("ui-something-went-wrong-while-doing-this"), true, cx),
                }
                // A probe forgets a rejection it found accepted now, and
                // its handshakes taught nothing new to save: read again.
                this.load_diagnostics(cx);
                cx.notify();
            });
        })
        .detach();
    }

    /// The shown account's summary, redacted, as the bundle has it.
    fn diag_summary(&self) -> Option<String> {
        let a = self.diag_account()?;
        let report: Vec<AccountReport> = self
            .diag
            .reports
            .iter()
            .filter(|r| r.account == a.id)
            .cloned()
            .collect();
        let checks: Vec<Checks> = self.diag.checks.get(&a.id).cloned().into_iter().collect();
        let accounts = std::slice::from_ref(a);
        let inputs = bundle::Inputs {
            app: super::diagnostics::diagnostics(),
            accounts,
            reports: &report,
            checks: &checks,
            logs: Vec::new(),
            exceptions: Vec::new(),
        };
        let redactor = diag::redact::Redactor::new(accounts);
        Some(bundle::summary(&bundle::document(
            &inputs,
            &redactor,
            chrono::Utc::now().timestamp(),
        )))
    }

    /// Asks where to save the bundle, then writes it: every account's
    /// report read afresh, this session's checks, the logs' own lines.
    fn export_bundle(&mut self, cx: &mut Context<Self>) {
        if self.diag.exporting {
            return;
        }
        let name = bundle::file_name(chrono::Local::now());
        let start = self.save_start();
        let accounts: Vec<Account> = tree::sidebar_ordered(&self.tree, &self.accounts)
            .into_iter()
            .map(|(_, a)| a.clone())
            .collect();
        let checks: Vec<Checks> = self.diag.checks.values().cloned().collect();
        let app = super::diagnostics::diagnostics();
        self.ask_save_file(start, &name, cx, move |this, mut target, cx| {
            this.diag.exporting = true;
            cx.notify();
            this.task(
                cx,
                move |b| {
                    let reports = diag::reports(&b.store, &accounts);
                    let logs = crate::manage::paths::logs_dir()
                        .map(|dir| {
                            LOGS.iter()
                                .map(|n| ((*n).to_owned(), dir.join(format!("{n}.log"))))
                                .collect()
                        })
                        .unwrap_or_default();
                    let exceptions = crate::sync::trust::active()
                        .exceptions
                        .iter()
                        .map(|e| (e.host.clone(), e.port))
                        .collect();
                    bundle::write(
                        target.path(),
                        &bundle::Inputs {
                            app,
                            accounts: &accounts,
                            reports: &reports,
                            checks: &checks,
                            logs,
                            exceptions,
                        },
                    )?;
                    target.commit()
                },
                |this, result, cx| {
                    this.diag.exporting = false;
                    match result {
                        Ok(()) => this.notice(t!("diagnostics-exported"), false, cx),
                        Err(e) => this.notice(format!("{e:#}"), true, cx),
                    }
                },
            );
        });
    }

    fn diag_caption(&self, text: impl Into<SharedString>) -> Div {
        let c = self.colors();
        div()
            .text_size(self.ts(12.))
            .text_color(rgb(c.muted))
            .child(text.into())
    }

    fn diag_mono(&self, text: impl Into<SharedString>) -> Div {
        let c = self.colors();
        div()
            .min_w_0()
            .text_size(c.ts(11.))
            .font_family(theme::mono_font().unwrap_or_else(|| "monospace".into()))
            .child(text.into())
    }

    /// A name and its value, the value wrapping below on narrow pages.
    fn diag_pair(&self, name: &str, value: impl Into<SharedString>) -> Div {
        let c = self.colors();
        div()
            .flex()
            .flex_wrap()
            .gap_x_3()
            .gap_y_1()
            .text_size(self.ts(12.))
            .child(
                div()
                    .min_w(px(150.))
                    .text_color(rgb(c.muted))
                    .child(name.to_owned()),
            )
            .child(div().flex_1().min_w(px(160.)).child(value.into()))
    }

    /// Settings → Diagnostics.
    pub(super) fn diagnostics_page(&self, cx: &Context<Self>) -> AnyElement {
        let mut column = self
            .settings_column()
            .child(self.diag_caption(t!("diagnostics-intro")));
        let Some(a) = self.diag_account() else {
            return column
                .child(self.diag_caption(t!("diagnostics-no-accounts")))
                .into_any_element();
        };
        let ordered = tree::sidebar_ordered(&self.tree, &self.accounts);
        if ordered.len() > 1 {
            column = column.child(
                self.segmented(
                    "diagnostics-accounts",
                    ordered
                        .iter()
                        .map(|(_, x)| {
                            (
                                x.label().to_owned(),
                                Action::Diagnostics(DiagAction::Open(x.id.clone())),
                                x.id == a.id,
                            )
                        })
                        .collect(),
                    cx,
                ),
            );
        }
        let report = self.diag.reports.iter().find(|r| r.account == a.id);
        let toolbar = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .child(
                self.button(
                    "diagnostics-refresh",
                    t!("diagnostics-refresh"),
                    "refresh",
                    Action::Diagnostics(DiagAction::Refresh),
                    false,
                    cx,
                )
                .when(self.diag.loading, |d| d.opacity(0.6)),
            )
            .child(self.button(
                "diagnostics-copy-summary",
                t!("diagnostics-copy-summary"),
                "copy",
                Action::Diagnostics(DiagAction::CopySummary),
                false,
                cx,
            ));
        column = column.child(toolbar);
        let Some(report) = report else {
            return column
                .child(
                    self.diag_caption(if self.diag.loaded && !self.diag.loading {
                        t!("diagnostics-no-runs")
                    } else {
                        t!("diagnostics-loading")
                    }),
                )
                .child(self.export_group(cx))
                .into_any_element();
        };
        column
            .child(self.overview_group(a, report))
            .child(self.servers_group(report))
            .child(self.runs_group(&report.runs))
            .child(self.checks_group(a, cx))
            .when(!report.rejections.is_empty(), |d| {
                d.child(self.rejections_group(report))
            })
            .child(self.export_group(cx))
            .into_any_element()
    }

    fn overview_group(&self, a: &Account, report: &AccountReport) -> Div {
        let s = &report.stats;
        let mut provider = a.provider.label().to_owned();
        let service = a.service_label();
        if !service.is_empty() && service != provider {
            provider = format!("{provider} · {service}");
        }
        let rows = Rows::new()
            .row(self.diag_pair(t!("diagnostics-provider"), provider))
            .row(self.diag_pair(t!("diagnostics-sign-in"), sign_in(a)))
            .row(
                self.diag_pair(
                    t!("diagnostics-last-success"),
                    s.last_success
                        .map(when)
                        .unwrap_or_else(|| t!("diagnostics-never").to_owned()),
                ),
            )
            .row(self.diag_pair(
                t!("diagnostics-last-error"),
                match &s.last_failure {
                    Some((at, error)) => format!("{} — {error}", when(*at)),
                    None => t!("diagnostics-none").to_owned(),
                },
            ))
            .row(self.diag_pair(t!("diagnostics-runs"), s.runs.to_string()))
            .row(self.diag_pair(t!("diagnostics-failures"), s.failures.to_string()))
            .when(s.failing_for > 0, |rows| {
                rows.row(self.diag_pair(t!("diagnostics-failing-now"), s.failing_for.to_string()))
            })
            .when_some(s.median_millis, |rows, ms| {
                rows.row(self.diag_pair(t!("diagnostics-median"), duration(ms)))
            })
            .when_some(s.slowest_millis, |rows, ms| {
                rows.row(self.diag_pair(t!("diagnostics-slowest"), duration(ms)))
            });
        self.settings_group(t!("diagnostics-overview"), rows)
    }

    fn servers_group(&self, report: &AccountReport) -> Div {
        let rows = Rows::new().rows(
            report
                .endpoints
                .iter()
                .enumerate()
                .map(|(i, e)| self.endpoint_view(i, e)),
        );
        self.settings_group(t!("diagnostics-servers"), rows)
    }

    fn role_label(role: &Role) -> String {
        match role {
            Role::Incoming => t!("diagnostics-role-incoming").to_owned(),
            Role::Outgoing => t!("diagnostics-role-outgoing").to_owned(),
            Role::Api => t!("diagnostics-role-api").to_owned(),
            Role::IdentityOutgoing { email } => {
                t!("diagnostics-role-identity", address = email.as_str())
            }
            Role::Other => t!("diagnostics-role-other").to_owned(),
        }
    }

    fn endpoint_view(&self, index: usize, e: &EndpointReport) -> Stateful<Div> {
        let c = self.colors();
        let endpoint = &e.endpoint;
        let protocol = match endpoint.protocol.rfc() {
            Some(rfc) => format!("{} (RFC {rfc})", endpoint.protocol.label()),
            None => endpoint.protocol.label().to_owned(),
        };
        let title = format!(
            "{} · {protocol} · {}",
            Self::role_label(&endpoint.role),
            checks::upgrade_label(endpoint.upgrade)
        );
        let id = SharedString::from(format!("diagnostics-server-{index}"));
        let selector = id.to_string();
        div()
            .id(id)
            .debug_selector(move || selector)
            .flex()
            .flex_col()
            .gap_2()
            .child(self.setting_label(&title, ""))
            .child(self.diag_mono(format!("{}:{}", endpoint.host, endpoint.port)))
            .child(match &e.handshake {
                Some(h) => self.handshake_view(h),
                None => self.diag_caption(t!("diagnostics-not-connected-yet")),
            })
            .child(match &e.server {
                Some(s) => self.server_view(s),
                None => div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_size(self.ts(12.))
                            .font_weight(FontWeight::MEDIUM)
                            .child(t!("diagnostics-capabilities")),
                    )
                    .child(self.diag_caption(t!("diagnostics-not-heard-yet"))),
            })
            .text_color(rgb(c.text))
    }

    fn handshake_view(&self, h: &Handshake) -> Div {
        let c = self.colors();
        let mut lines = div().flex().flex_col().gap_1();
        let heading = div()
            .text_size(self.ts(12.))
            .font_weight(FontWeight::MEDIUM)
            .child(t!("diagnostics-last-connection"));
        lines = lines.child(heading);
        if let Some(error) = &h.error {
            lines = lines.child(
                div()
                    .text_size(self.ts(12.))
                    .text_color(rgb(c.danger))
                    .child(t!("diagnostics-handshake-failed", error = error.as_str())),
            );
        } else {
            let mut parts: Vec<String> = Vec::new();
            parts.extend(h.version.clone());
            parts.extend(h.cipher.clone());
            parts.push(duration(h.millis));
            lines = lines.child(self.diag_mono(parts.join(" · ")));
            lines = lines.child(
                div()
                    .text_size(self.ts(12.))
                    .text_color(rgb(if h.exception { c.warning } else { c.success }))
                    .child(if h.exception {
                        t!("diagnostics-by-exception")
                    } else {
                        t!("diagnostics-verified")
                    }),
            );
            if h.client_certificate {
                lines = lines.child(self.diag_caption(t!("diagnostics-client-certificate")));
            }
        }
        lines = lines.child(self.diag_caption(t!("diagnostics-seen", when = when(h.at))));
        if let Some(cert) = &h.certificate {
            lines = lines.child(self.certificate_view(cert));
        }
        lines
    }

    fn certificate_view(&self, cert: &Certificate) -> Div {
        let c = self.colors();
        let now = chrono::Utc::now().timestamp();
        let expired = cert.not_after < now;
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(div().text_size(self.ts(12.)).child(format!(
                "{} — {}",
                t!("diagnostics-certificate"),
                cert.subject
            )))
            .child(self.diag_caption(t!("diagnostics-issued-by", issuer = cert.issuer.as_str())))
            .child(
                div()
                    .text_size(self.ts(12.))
                    .text_color(rgb(if expired { c.danger } else { c.muted }))
                    .child(if expired {
                        t!("diagnostics-expired", date = day(cert.not_after))
                    } else {
                        t!("diagnostics-valid-until", date = day(cert.not_after))
                    }),
            )
            .when(!cert.names.is_empty(), |d| {
                d.child(self.diag_mono(cert.names.join(", ")))
            })
            .child(self.diag_mono(format!("SHA-256 {}", cert.sha256)))
    }

    fn server_view(&self, s: &Server) -> Div {
        let c = self.colors();
        let chip = |name: &str| {
            let rfc = crate::sync::health::rfc(s.protocol, name);
            div()
                .flex()
                .items_center()
                .gap_1()
                .px_2()
                .py(px(2.))
                .rounded(px(radius_sm()))
                .border_1()
                .border_color(rgb(c.border))
                .bg(rgb(c.bg))
                .text_size(c.ts(11.))
                .font_family(theme::mono_font().unwrap_or_else(|| "monospace".into()))
                .child(name.to_owned())
                .when_some(rfc, |d, rfc| {
                    d.child(div().text_color(rgb(c.muted)).child(format!("RFC {rfc}")))
                })
        };
        let mut out = div().flex().flex_col().gap_1().child(
            div()
                .text_size(self.ts(12.))
                .font_weight(FontWeight::MEDIUM)
                .child(t!("diagnostics-capabilities")),
        );
        if s.capabilities.is_empty() {
            out = out.child(self.diag_caption(t!("diagnostics-none")));
        } else {
            out = out.child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_1()
                    .children(s.capabilities.iter().map(|cap| chip(cap))),
            );
        }
        if !s.sasl.is_empty() {
            out = out.child(self.diag_pair(t!("diagnostics-sasl"), s.sasl.join(", ")));
        }
        for (key, value) in &s.details {
            out = out.child(self.diag_pair(&detail_label(key), value.clone()));
        }
        out.child(self.diag_caption(t!("diagnostics-seen", when = when(s.at))))
    }

    fn runs_group(&self, runs: &[SyncRun]) -> Div {
        let c = self.colors();
        let mut rows = Rows::new();
        if runs.is_empty() {
            rows = rows.row(self.diag_caption(t!("diagnostics-no-runs")));
        }
        for (i, run) in runs.iter().enumerate() {
            let kind = match run.kind.as_str() {
                "send" => t!("diagnostics-run-send"),
                _ => t!("diagnostics-run-sync"),
            };
            let what = if run.scope.is_empty() {
                format!("{kind} · {}", run.protocol)
            } else {
                format!("{kind} · {} · {}", run.protocol, scope_label(&run.scope))
            };
            let mut result = if run.ok {
                t!("diagnostics-run-ok").to_owned()
            } else {
                run.error.clone().unwrap_or_default()
            };
            if run.retried {
                result = format!("{result} ({})", t!("diagnostics-run-retried"));
            }
            if let Some(count) = run.count.filter(|_| run.ok && run.kind == "sync") {
                result = format!("{result} · {count}");
            }
            let id = SharedString::from(format!("diagnostics-run-{i}"));
            let selector = id.to_string();
            rows = rows.row(
                div()
                    .id(id)
                    .debug_selector(move || selector)
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_x_3()
                            .text_size(self.ts(12.))
                            .child(
                                div()
                                    .min_w(px(150.))
                                    .text_color(rgb(c.muted))
                                    .child(when(run.started)),
                            )
                            .child(div().flex_1().min_w(px(140.)).child(what))
                            .child(self.diag_mono(duration(run.millis))),
                    )
                    .child(
                        div()
                            .text_size(self.ts(12.))
                            .text_color(rgb(if run.ok { c.success } else { c.danger }))
                            .child(result),
                    ),
            );
        }
        self.settings_group(t!("diagnostics-recent-syncs"), rows)
    }

    fn checks_group(&self, a: &Account, cx: &Context<Self>) -> Div {
        let checking = self.diag.checking.contains(&a.id);
        let mut rows = Rows::new().row(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(
                    self.setting_label(t!("diagnostics-checks"), t!("diagnostics-checks-caption"))
                        .flex_1()
                        .min_w(px(180.)),
                )
                .child(
                    self.button(
                        "diagnostics-run-checks",
                        if checking {
                            t!("diagnostics-checking")
                        } else {
                            t!("diagnostics-run-checks")
                        },
                        "shield",
                        Action::Diagnostics(DiagAction::RunChecks),
                        true,
                        cx,
                    )
                    .when(checking, |d| d.opacity(0.6)),
                ),
        );
        if let Some(found) = self.diag.checks.get(&a.id) {
            rows = rows.row(self.diag_caption(t!("diagnostics-checked-at", when = when(found.at))));
            for (i, e) in found.endpoints.iter().enumerate() {
                rows = rows.row(self.endpoint_check_view(i, e));
            }
            if let Some(domain) = &found.domain {
                rows = rows.row(self.domain_check_view(domain));
            }
        }
        self.settings_group(t!("diagnostics-checks"), rows)
    }

    fn endpoint_check_view(&self, index: usize, e: &EndpointCheck) -> Stateful<Div> {
        let c = self.colors();
        let id = SharedString::from(format!("diagnostics-check-{index}"));
        let selector = id.to_string();
        let heading = |text: String| {
            div()
                .text_size(self.ts(12.))
                .font_weight(FontWeight::MEDIUM)
                .child(text)
        };
        let mut out = div()
            .id(id)
            .debug_selector(move || selector)
            .flex()
            .flex_col()
            .gap_1()
            .child(self.diag_mono(format!(
                "{}:{} · {}",
                e.endpoint.host,
                e.endpoint.port,
                e.endpoint.protocol.label()
            )))
            .child(heading(t!("diagnostics-security-tls").to_owned()));
        match &e.tls {
            Ok(tls) => {
                let mut parts: Vec<String> = Vec::new();
                parts.extend(tls.version.clone());
                parts.extend(tls.cipher.clone());
                if !parts.is_empty() {
                    out = out.child(self.diag_mono(parts.join(" · ")));
                }
                out = out.child(
                    div()
                        .text_size(self.ts(12.))
                        .text_color(rgb(match &tls.accepted {
                            Accepted::Verified => c.success,
                            Accepted::Exception => c.warning,
                            Accepted::Refused(_) => c.danger,
                        }))
                        .child(match &tls.accepted {
                            Accepted::Verified => t!("diagnostics-verified").to_owned(),
                            Accepted::Exception => t!("diagnostics-by-exception").to_owned(),
                            Accepted::Refused(why) => {
                                t!("diagnostics-refused", error = why.as_str())
                            }
                        }),
                );
                if !tls.problems.is_empty() {
                    out = out
                        .child(self.diag_pair(t!("diagnostics-problems"), tls.problems.join("; ")));
                }
                if !tls.chain.is_empty() {
                    out = out.child(heading(t!("diagnostics-chain").to_owned()));
                    for cert in &tls.chain {
                        out = out.child(self.certificate_view(cert));
                    }
                }
            }
            Err(error) => {
                out = out.child(
                    div()
                        .text_size(self.ts(12.))
                        .text_color(rgb(c.danger))
                        .child(error.clone()),
                );
            }
        }
        out = out.child(heading("DANE (TLSA)".to_owned()));
        match &e.dane {
            Ok(dane) => {
                let (text, tone) = match &dane.verdict {
                    DaneVerdict::NoRecords => (t!("diagnostics-dane-none").to_owned(), c.muted),
                    DaneVerdict::Unsigned => {
                        (t!("diagnostics-dane-unsigned").to_owned(), c.warning)
                    }
                    DaneVerdict::Bogus => (t!("diagnostics-dane-bogus").to_owned(), c.danger),
                    DaneVerdict::Matched(record) => (
                        t!("diagnostics-dane-matched", record = record.as_str()),
                        c.success,
                    ),
                    DaneVerdict::Mismatch => (t!("diagnostics-dane-mismatch").to_owned(), c.danger),
                    DaneVerdict::Unusable => {
                        (t!("diagnostics-dane-unusable").to_owned(), c.warning)
                    }
                    DaneVerdict::NotCompared => {
                        (t!("diagnostics-dane-not-compared").to_owned(), c.muted)
                    }
                };
                out = out
                    .child(self.diag_mono(format!("{} · {}", dane.name, dane.dnssec.label())))
                    .child(
                        div()
                            .text_size(self.ts(12.))
                            .text_color(rgb(tone))
                            .child(text),
                    );
                for record in &dane.records {
                    out = out.child(self.diag_mono(record.clone()));
                }
            }
            Err(error) => {
                out = out.child(
                    div()
                        .text_size(self.ts(12.))
                        .text_color(rgb(c.danger))
                        .child(error.clone()),
                );
            }
        }
        out
    }

    fn domain_check_view(&self, d: &DomainCheck) -> Stateful<Div> {
        let c = self.colors();
        let error = |text: &str| {
            div()
                .text_size(self.ts(12.))
                .text_color(rgb(c.danger))
                .child(text.to_owned())
        };
        let mut out = div()
            .id("diagnostics-domain")
            .debug_selector(|| "diagnostics-domain".into())
            .flex()
            .flex_col()
            .gap_1()
            .child(self.setting_label(
                &t!("diagnostics-domain", domain = d.domain.as_str()),
                t!("diagnostics-domain-caption"),
            ));
        // Its MX hosts.
        out = out.child(match &d.mx {
            Ok((hosts, sec)) if hosts.is_empty() => self.diag_pair(
                t!("diagnostics-mx"),
                format!("{} · {}", t!("diagnostics-mx-none"), sec.label()),
            ),
            Ok((hosts, sec)) => self.diag_pair(
                t!("diagnostics-mx"),
                format!(
                    "{} · {}",
                    hosts
                        .iter()
                        .map(|(p, h)| format!("{p} {h}"))
                        .collect::<Vec<_>>()
                        .join(", "),
                    sec.label()
                ),
            ),
            Err(e) => error(e),
        });
        // MTA-STS.
        out = out.child(match &d.mta_sts {
            Ok(None) => self.diag_pair("MTA-STS", t!("diagnostics-mta-sts-none")),
            Ok(Some(sts)) => match &sts.policy {
                Ok(p) => {
                    let mode = match p.mode {
                        StsMode::Enforce => t!("diagnostics-mta-sts-enforce"),
                        StsMode::Testing => t!("diagnostics-mta-sts-testing"),
                        StsMode::None => t!("diagnostics-mta-sts-off"),
                    };
                    let mut lines = div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(self.diag_pair("MTA-STS", format!("{mode} · id {}", sts.id)))
                        .child(self.diag_mono(format!(
                            "mx: {} · max_age: {}",
                            p.mx.join(", "),
                            p.max_age
                        )));
                    lines = lines.child(if p.uncovered.is_empty() {
                        div()
                            .text_size(self.ts(12.))
                            .text_color(rgb(c.success))
                            .child(t!("diagnostics-mta-sts-covers-all"))
                    } else {
                        div()
                            .text_size(self.ts(12.))
                            .text_color(rgb(c.danger))
                            .child(t!(
                                "diagnostics-mta-sts-uncovered",
                                hosts = p.uncovered.join(", ")
                            ))
                    });
                    lines
                }
                Err(e) => self.diag_pair("MTA-STS", format!("id {} · {e}", sts.id)),
            },
            Err(e) => error(e),
        });
        // TLS-RPT.
        out = out.child(match &d.tls_rpt {
            Ok(None) => self.diag_pair("TLS-RPT", t!("diagnostics-tls-rpt-none")),
            Ok(Some(list)) => self.diag_pair("TLS-RPT", list.join(", ")),
            Err(e) => error(e),
        });
        // DANE for its MX hosts.
        for found in &d.mx_dane {
            out = out.child(match found {
                Ok(m) => self.diag_pair(
                    &format!("DANE · {}", m.host),
                    format!(
                        "{} · {}",
                        if m.usable {
                            t!("diagnostics-mx-dane-usable")
                        } else {
                            t!("diagnostics-mx-dane-none")
                        },
                        m.dnssec.label()
                    ),
                ),
                Err((host, e)) => self.diag_pair(&format!("DANE · {host}"), e.clone()),
            });
        }
        // Who may send as it, its logo and its key directory.
        for row in checks::health(d)
            .into_iter()
            .filter(|r| matches!(r.name, "SPF" | "DKIM" | "DMARC" | "BIMI" | "WKD"))
        {
            out = out.child(
                self.diag_pair(row.name, row.details.join(" · "))
                    .text_color(rgb(self.grade_tone(row.grade))),
            );
        }
        out
    }

    /// The color a check's grade is drawn in.
    pub(super) fn grade_tone(&self, grade: checks::Grade) -> u32 {
        let c = self.colors();
        match grade {
            checks::Grade::Good => c.success,
            checks::Grade::Weak => c.warning,
            checks::Grade::Bad => c.danger,
            checks::Grade::Absent | checks::Grade::Unknown => c.text,
        }
    }

    fn rejections_group(&self, report: &AccountReport) -> Div {
        let c = self.colors();
        let rows = Rows::new().rows(report.rejections.iter().map(|r| {
            div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(self.diag_mono(format!("{}:{}", r.host, r.port)))
                .child(self.diag_caption(when(r.at)))
                .child(
                    div()
                        .text_size(self.ts(12.))
                        .text_color(rgb(c.danger))
                        .child(r.error.clone()),
                )
        }));
        self.settings_group(t!("diagnostics-rejections"), rows)
    }

    fn export_group(&self, cx: &Context<Self>) -> Div {
        let rows = Rows::new().row(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(
                    self.setting_label(
                        t!("diagnostics-export-title"),
                        t!("diagnostics-export-caption"),
                    )
                    .flex_1()
                    .min_w(px(180.)),
                )
                .child(
                    self.button(
                        "diagnostics-export",
                        t!("diagnostics-export"),
                        "download",
                        Action::Diagnostics(DiagAction::Export),
                        false,
                        cx,
                    )
                    .when(self.diag.exporting, |d| d.opacity(0.6)),
                ),
        );
        let clear = Self::ask(
            t!("diagnostics-clear-title"),
            t!("diagnostics-clear-body").to_owned(),
            t!("diagnostics-clear"),
            Action::Diagnostics(DiagAction::Clear),
        );
        let rows = rows.row(self.setting_row(
            t!("diagnostics-clear-title"),
            t!("diagnostics-clear-caption"),
            self.button(
                "diagnostics-clear",
                t!("diagnostics-clear"),
                "trash",
                clear,
                false,
                cx,
            ),
        ));
        self.settings_group("", rows)
    }

    /// The account page's way to its diagnostics.
    pub(super) fn diagnostics_link(&self, a: &Account, cx: &Context<Self>) -> Div {
        self.settings_group(
            "",
            Rows::new().row(self.setting_row(
                t!("diagnostics-title"),
                t!("diagnostics-open-caption"),
                self.button(
                    format!("diagnostics-open-{}", a.id),
                    t!("diagnostics-open"),
                    "monitor",
                    Action::Diagnostics(DiagAction::Open(a.id.clone())),
                    false,
                    cx,
                ),
            )),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;

    #[test]
    fn durations_read_in_si_units() {
        assert_eq!(duration(42), "42 ms");
        assert_eq!(duration(1500), "1.5 s");
        assert_eq!(duration(125_000), "2 min 5 s");
    }

    #[test]
    fn folders_read_as_named() {
        assert_eq!(scope_label("inbox"), "inbox");
        assert_eq!(scope_label("remote:Projects"), "Projects");
    }
}
