//! The reports mail servers send as mail, shown above the message's text
//! as tables rather than left as attachments: delivery reports (DSN, RFC
//! 3464, drawn in `reader.rs`), SMTP TLS reports (TLS-RPT, RFC 8460),
//! DMARC aggregate reports (RFC 9990, and RFC 7489's before it) and
//! feedback reports (ARF, RFC 5965, with RFC 9991's DMARC fields). Each is
//! read once per message from its downloaded source, off the UI thread
//! (`Backend::reports`).
use super::*;
use crate::sync::arf::Kind;

/// Reporting a message as abuse, which makes such a report.
#[path = "abuse_report.rs"]
pub(super) mod abuse_report;
use crate::sync::dmarc_report::{DmarcReport, Outcome};

/// The most rows a report's table shows; the rest are counted below it.
const MOST_ROWS: usize = 50;
/// The most failure details shown per policy of a TLS report.
const MOST_FAILURES: usize = 20;

/// One cell of a report's table: its text and, where it tells a result,
/// its color.
struct Cell {
    text: String,
    tone: Option<u32>,
    mono: bool,
}

impl Cell {
    fn text(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            tone: None,
            mono: false,
        }
    }
    fn mono(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            tone: None,
            mono: true,
        }
    }
    fn toned(text: impl Into<String>, tone: u32) -> Self {
        Self {
            text: text.into(),
            tone: Some(tone),
            mono: false,
        }
    }
}

/// A count as the tables write it, grouped by thousands the same way in
/// every language (as Settings' diagnostics write numbers).
fn count(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push('\u{202F}');
        }
        out.push(c);
    }
    out
}

/// A day of a report's period, as the reader writes dates.
fn day(at: i64) -> String {
    use crate::i18n::dates::Local as _;
    chrono::DateTime::from_timestamp(at, 0)
        .map(|t| {
            t.with_timezone(&chrono::Local)
                .local(t!("dates-month-day-year"))
        })
        .unwrap_or_default()
}

impl MailApp {
    /// Reads a downloaded message once for the reports it may carry
    /// (delivery, TLS, DMARC, feedback), from its cached source: nothing is fetched
    /// for it.
    pub(super) fn check_delivery_report(&mut self, m: &Mail, cx: &mut Context<Self>) {
        if self.delivery_reports.contains_key(&m.id) {
            return;
        }
        // Until its source is downloaded there's nothing to read; it is
        // looked at again once there is (asked of the index alone, cheaply).
        if !self.backend.store.has_source(&m.id).unwrap_or(false) {
            return;
        }
        if self.delivery_reports.len() >= super::READER_CACHE {
            // New maps, not `clear`: that keeps the full ones' buckets.
            self.delivery_reports = HashMap::new();
            self.tls_reports = HashMap::new();
            self.dmarc_reports = HashMap::new();
            self.feedback_reports = HashMap::new();
        }
        // Read off the UI thread: its source is inflated (up to tens of
        // megabytes) and parsed, once for every kind. Marked meanwhile, so
        // it's read once.
        self.delivery_reports.insert(m.id.clone(), None);
        let (id, mail) = (m.id.clone(), m.clone());
        self.task(
            cx,
            move |b| Ok(b.reports(&mail)),
            move |this,
                  result: anyhow::Result<Option<crate::manage::backend::MessageReports>>,
                  cx| {
                let Ok(Some(found)) = result else { return };
                if let Some(report) = found.delivery {
                    this.delivery_reports.insert(id.clone(), Some(report));
                    cx.notify();
                }
                if let Some(report) = found.tls {
                    this.tls_reports.insert(id.clone(), report);
                    cx.notify();
                }
                if let Some(report) = found.dmarc {
                    this.dmarc_reports.insert(id.clone(), report);
                    cx.notify();
                }
                if let Some(report) = found.feedback {
                    this.feedback_reports.insert(id, report);
                    cx.notify();
                }
            },
        );
    }

    /// A report's table: a header row and `rows`, the first column taking
    /// the room left, scrolling sideways where the reader is narrow.
    fn report_table(
        &self,
        id: &str,
        label: &str,
        header: &[&str],
        widths: &[f32],
        rows: Vec<Vec<Cell>>,
    ) -> Stateful<Div> {
        let c = self.colors();
        let mono = theme::mono_font().unwrap_or_else(|| "monospace".into());
        let cell = |i: usize| {
            let width = widths.get(i).copied().unwrap_or(80.);
            let d = div().min_w_0().px(px(4.)).py(px(3.));
            if i == 0 {
                d.flex_1().min_w(px(width))
            } else {
                d.w(px(width)).flex_shrink_0()
            }
        };
        let least: f32 = widths.iter().sum::<f32>() + 8. * widths.len() as f32;
        let head = div()
            .id(SharedString::from(format!("{id}-head")))
            .flex()
            .role(Role::Row)
            .border_b_1()
            .border_color(rgb(c.border))
            .text_size(c.ts(11.))
            .text_color(rgb(c.muted))
            .font_weight(FontWeight::MEDIUM)
            .children(header.iter().enumerate().map(|(i, name)| {
                cell(i)
                    .id(SharedString::from(format!("{id}-head-{i}")))
                    .role(Role::ColumnHeader)
                    .aria_label(SharedString::from((*name).to_owned()))
                    .child((*name).to_owned())
            }));
        let body = rows.into_iter().enumerate().map(|(r, row)| {
            div()
                .id(SharedString::from(format!("{id}-row-{r}")))
                .flex()
                .role(Role::Row)
                .text_size(c.ts(12.))
                .when(r % 2 == 1, |d| d.bg(rgb(c.surface)))
                .children(row.into_iter().enumerate().map(|(i, value)| {
                    cell(i)
                        .id(SharedString::from(format!("{id}-{r}-{i}")))
                        .role(Role::Cell)
                        .aria_label(SharedString::from(value.text.clone()))
                        .when_some(value.tone, |d, tone| d.text_color(rgb(tone)))
                        .when(value.mono, |d| d.font_family(mono.clone()))
                        .child(value.text)
                }))
        });
        let selector = id.to_owned();
        div()
            .id(SharedString::from(id.to_owned()))
            .debug_selector(move || selector)
            .w_full()
            .overflow_x_scroll()
            .child(
                div()
                    .id(SharedString::from(format!("{id}-table")))
                    .role(Role::Table)
                    .aria_label(SharedString::from(label.to_owned()))
                    .min_w(px(least))
                    .flex()
                    .flex_col()
                    .child(head)
                    .children(body),
            )
    }

    /// The card a report is drawn in.
    fn report_frame(&self, id: &'static str, label: &'static str) -> Stateful<Div> {
        let c = self.colors();
        div()
            .id(id)
            .debug_selector(move || id.into())
            .role(Role::Region)
            .aria_label(label)
            .m_3()
            .p_3()
            .flex()
            .flex_col()
            .gap_2()
            .rounded(px(radius_md()))
            .border_1()
            .border_color(rgb(c.border))
            .bg(rgb(c.raised))
    }

    /// A pass or fail as the tables write and color it.
    fn outcome_cell(&self, outcome: Outcome) -> Cell {
        let c = self.colors();
        match outcome {
            Outcome::Pass => Cell::toned(t!("reader-report-pass"), c.success),
            Outcome::Fail => Cell::toned(t!("reader-report-fail"), c.danger),
            Outcome::Other => Cell::toned(t!("reader-report-neutral"), c.muted),
        }
    }

    /// "N more" below a table that left rows out.
    fn more_rows(&self, left: usize) -> Option<Div> {
        (left > 0).then(|| {
            div()
                .text_size(self.colors().ts(11.))
                .text_color(rgb(self.colors().muted))
                .child(t!("reader-report-more", n = left))
        })
    }

    /// What an SMTP TLS report (RFC 8460) says, above its text: who sent
    /// it, the days, its totals, a table of each policy's successful and
    /// failed sessions, and a table of why sessions failed.
    pub(super) fn tls_report_card(&self, m: &Mail) -> Option<AnyElement> {
        let report = self.tls_reports.get(&m.id)?;
        let c = self.colors();
        let day = |t: &str| t.split('T').next().unwrap_or(t).to_owned();
        let heading = t!(
            "reader-tls-report-from",
            organization = if report.organization.is_empty() {
                report.contact.clone()
            } else {
                report.organization.clone()
            },
            start = day(&report.start),
            end = day(&report.end)
        );
        let (successes, failures) = report.totals();
        let kind = |k: &str| -> String {
            match k {
                "sts" => "MTA-STS".into(),
                "tlsa" => "DANE".into(),
                _ => t!("reader-tls-report-no-policy").into(),
            }
        };
        let policies: Vec<Vec<Cell>> = report
            .policies
            .iter()
            .take(MOST_ROWS)
            .map(|p| {
                vec![
                    Cell::text(p.domain.clone()),
                    Cell::text(kind(&p.kind)),
                    Cell::toned(
                        count(p.successes),
                        if p.successes > 0 { c.success } else { c.muted },
                    ),
                    Cell::toned(
                        count(p.failures),
                        if p.failures > 0 { c.danger } else { c.muted },
                    ),
                ]
            })
            .collect();
        let failures_rows: Vec<Vec<Cell>> = report
            .policies
            .iter()
            .flat_map(|p| p.failure_details.iter().take(MOST_FAILURES))
            .take(MOST_ROWS)
            .map(|f| {
                let why = if f.reason.is_empty() {
                    f.result.clone()
                } else {
                    format!("{} ({})", f.result, f.reason)
                };
                vec![
                    Cell::toned(why, c.danger),
                    Cell::mono(f.mx.clone()),
                    Cell::mono(f.sending_ip.clone()),
                    Cell::text(count(f.count)),
                ]
            })
            .collect();
        let shown_failures = failures_rows.len();
        // Kinds of failure left out: those past each policy's kept ones,
        // and past the table's rows.
        let detail_count: usize = report
            .policies
            .iter()
            .map(|p| p.detail_count.max(p.failure_details.len()))
            .sum();
        let mut card = self
            .report_frame("tls-report", t!("reader-tls-report"))
            .child(div().font_weight(FontWeight::MEDIUM).child(heading))
            .child(
                div()
                    .text_size(c.ts(12.))
                    .text_color(rgb(if failures > 0 { c.danger } else { c.success }))
                    .child(t!(
                        "reader-tls-report-sessions",
                        successes = count(successes),
                        failures = count(failures)
                    )),
            )
            .child(self.report_table(
                "tls-report-policies",
                t!("reader-tls-report"),
                &[
                    t!("reader-report-domain"),
                    t!("reader-report-policy"),
                    t!("reader-report-successful"),
                    t!("reader-report-failed"),
                ],
                &[160., 90., 90., 90.],
                policies,
            ))
            .children(
                self.more_rows(
                    report
                        .policy_count
                        .max(report.policies.len())
                        .saturating_sub(MOST_ROWS),
                ),
            );
        if !failures_rows.is_empty() {
            card = card
                .child(self.report_table(
                    "tls-report-failures",
                    t!("reader-report-failures"),
                    &[
                        t!("reader-report-failure"),
                        t!("reader-report-receiving-server"),
                        t!("reader-report-sending-server"),
                        t!("reader-report-sessions"),
                    ],
                    &[180., 170., 130., 70.],
                    failures_rows,
                ))
                .children(self.more_rows(detail_count.saturating_sub(shown_failures)));
        }
        Some(card.into_any_element())
    }

    /// What a DMARC aggregate report (RFC 9990) says, above its text: who
    /// sent it, for which domain and days, the policy it applied, totals
    /// passed and failed, and a table of each sending server's messages
    /// with DKIM, SPF and DMARC's results and what the receiver did.
    pub(super) fn dmarc_report_card(&self, m: &Mail) -> Option<AnyElement> {
        let report: &DmarcReport = self.dmarc_reports.get(&m.id)?;
        let c = self.colors();
        let organization = if report.organization.is_empty() {
            report.contact.clone()
        } else {
            report.organization.clone()
        };
        let heading = t!(
            "reader-dmarc-report-from",
            organization = organization,
            domain = links::shown_domain(&report.published.domain),
            start = report.begin.map(day).unwrap_or_default(),
            end = report.end.map(day).unwrap_or_default()
        );
        let policy = |p: &str| -> String {
            match p {
                "reject" => t!("reader-report-rejected").into(),
                "quarantine" => t!("reader-report-quarantined").into(),
                // RFC 9990's `pass`: delivered, DMARC having passed.
                "none" | "pass" | "" => t!("reader-report-delivered").into(),
                other => other.to_owned(),
            }
        };
        let rows: Vec<Vec<Cell>> = report
            .records
            .iter()
            .take(MOST_ROWS)
            .map(|r| {
                let applied = {
                    let word = policy(&r.disposition);
                    if r.reasons.is_empty() {
                        word
                    } else {
                        format!("{word} ({})", r.reasons.join(", "))
                    }
                };
                let applied_tone = match r.disposition.as_str() {
                    "reject" => c.danger,
                    "quarantine" => c.warning,
                    _ => c.muted,
                };
                vec![
                    Cell::mono(r.source_ip.clone()),
                    Cell::text(count(r.count)),
                    self.outcome_cell(if r.passed() {
                        Outcome::Pass
                    } else {
                        Outcome::Fail
                    }),
                    self.outcome_cell(r.dkim),
                    self.outcome_cell(r.spf),
                    Cell::toned(applied, applied_tone),
                    Cell::text(r.header_from.clone()),
                ]
            })
            .collect();
        let failed = report.failed();
        let mut card = self
            .report_frame("dmarc-report", t!("reader-dmarc-report"))
            .child(div().font_weight(FontWeight::MEDIUM).child(heading))
            .child(
                div()
                    .text_size(c.ts(12.))
                    .text_color(rgb(if failed > 0 { c.danger } else { c.success }))
                    .child(t!(
                        "reader-dmarc-report-totals",
                        messages = count(report.messages),
                        passed = count(report.passed),
                        failed = count(failed),
                        quarantined = count(report.quarantined),
                        rejected = count(report.rejected)
                    )),
            )
            .child(
                div()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(dmarc_policy_line(&report.published, policy)),
            )
            .child(self.report_table(
                "dmarc-report-records",
                t!("reader-dmarc-report"),
                &[
                    t!("reader-report-sending-server"),
                    t!("reader-report-messages"),
                    "DMARC",
                    "DKIM",
                    "SPF",
                    t!("reader-report-applied"),
                    t!("reader-report-from-domain"),
                ],
                &[150., 70., 64., 64., 64., 110., 140.],
                rows,
            ))
            .children(self.more_rows(report.record_count.saturating_sub(MOST_ROWS)));
        for error in &report.errors {
            card = card.child(
                div()
                    .text_size(c.ts(11.))
                    .text_color(rgb(c.muted))
                    .child(error.clone()),
            );
        }
        Some(card.into_any_element())
    }

    /// What a feedback report (ARF, RFC 5965) says, above its text: what
    /// kind it is, and a table of what it gives of the reported message
    /// (its headers, where it came from) and of who reported it.
    pub(super) fn feedback_report_card(&self, m: &Mail) -> Option<AnyElement> {
        let report = self.feedback_reports.get(&m.id)?;
        let c = self.colors();
        let kind = report.kind.name();
        let tone = match report.kind {
            Kind::NotSpam => c.success,
            Kind::Other => c.muted,
            _ => c.danger,
        };
        let mut rows: Vec<Vec<Cell>> = Vec::new();
        let mut row = |label: &str, value: &str, mono: bool| {
            if !value.is_empty() {
                rows.push(vec![
                    Cell::text(label),
                    if mono {
                        Cell::mono(value)
                    } else {
                        Cell::text(value)
                    },
                ]);
            }
        };
        let original = &report.original;
        row(t!("reader-feedback-from"), &original.from, false);
        row(t!("reader-feedback-to"), &original.to, false);
        row(t!("reader-feedback-subject"), &original.subject, false);
        row(t!("reader-feedback-sent"), &original.date, false);
        row(t!("reader-feedback-message-id"), &original.message_id, true);
        row(t!("reader-feedback-envelope-from"), &report.mail_from, true);
        for to in &report.rcpt_to {
            row(t!("reader-feedback-envelope-to"), to, true);
        }
        row(t!("reader-report-sending-server"), &report.source(), true);
        row(t!("reader-feedback-arrived"), &report.arrival_date, false);
        let check = report.failure();
        let failed = if check.is_empty() {
            report.auth_failure.clone()
        } else {
            t!("reader-feedback-check", check = check)
        };
        row(t!("reader-feedback-failed-check"), &failed, false);
        for domain in &report.domains {
            row(t!("reader-report-domain"), domain, false);
        }
        for uri in &report.uris {
            row(t!("reader-feedback-link"), uri, true);
        }
        // RFC 9991's DMARC failure fields.
        let unaligned = report
            .unaligned
            .iter()
            .map(|m| match m.as_str() {
                "dkim" | "spf" => m.to_ascii_uppercase(),
                other => other.to_owned(),
            })
            .collect::<Vec<_>>()
            .join(", ");
        row(t!("reader-feedback-unaligned"), &unaligned, false);
        let signature = [
            ("d", &report.dkim_domain),
            ("s", &report.dkim_selector),
            ("i", &report.dkim_identity),
        ]
        .iter()
        .filter(|(_, v)| !v.is_empty())
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join("; ");
        row(t!("reader-feedback-dkim-signature"), &signature, true);
        // RFC 6651 §3.1.
        if report.requested {
            row(
                t!("reader-feedback-requested"),
                t!("reader-feedback-requested-by-signature"),
                false,
            );
        }
        for record in &report.spf_dns {
            row(t!("reader-feedback-spf-record"), record, true);
        }
        row(
            t!("reader-feedback-delivery"),
            &report.delivery_result,
            false,
        );
        for results in &report.authentication_results {
            row(t!("reader-feedback-auth-results"), results, true);
        }
        let times = report.incidents.map(count).unwrap_or_default();
        row(t!("reader-feedback-incidents"), &times, false);
        row(
            t!("reader-feedback-reported-by"),
            &report.reporting_mta,
            true,
        );
        row(
            t!("reader-feedback-reported-with"),
            &report.user_agent,
            false,
        );
        let card = self
            .report_frame("feedback-report", t!("reader-feedback-report"))
            .child(
                div()
                    .font_weight(FontWeight::MEDIUM)
                    .child(t!("reader-feedback-report-kind", kind = kind)),
            )
            .child(
                div()
                    .text_size(c.ts(12.))
                    .text_color(rgb(tone))
                    .child(t!("reader-feedback-report-says", kind = kind)),
            )
            .when(!rows.is_empty(), |card| {
                card.child(self.report_table(
                    "feedback-report-details",
                    t!("reader-feedback-report"),
                    &[t!("reader-feedback-detail"), t!("reader-feedback-value")],
                    &[150., 260.],
                    rows,
                ))
            });
        Some(card.into_any_element())
    }

    /// The dev driver's `feedback`: a spam report, or a DKIM failure's,
    /// shown on the open message, in memory only.
    #[cfg(all(debug_assertions, any(target_os = "macos", target_os = "linux")))]
    pub(super) fn stage_feedback_report(&mut self, dkim: bool) {
        let Some(id) = self.selected.clone() else {
            return;
        };
        let report = crate::sync::arf::FeedbackReport {
            kind: Kind::Abuse,
            user_agent: "SomeGenerator/1.0".into(),
            reporting_mta: "mail.example.com".into(),
            source_ip: "192.0.2.1".into(),
            source_port: Some(56789),
            arrival_date: "Thu, 8 Mar 2005 14:00:00 EDT".into(),
            mail_from: "somespammer@example.net".into(),
            rcpt_to: vec!["user@example.com".into()],
            domains: vec!["example.net".into()],
            uris: vec!["http://example.net/earn_money.html".into()],
            incidents: Some(2),
            original: crate::sync::arf::Original {
                from: "Earn Money <somespammer@example.net>".into(),
                to: "Undisclosed Recipients".into(),
                subject: "Earn money".into(),
                date: "Thu, 02 Sep 2004 12:31:03 -0500".into(),
                message_id: "8787KJKJ3K4J3K4J3K4J3.mail@example.net".into(),
            },
            ..Default::default()
        };
        let report = if dkim {
            crate::sync::arf::FeedbackReport {
                kind: Kind::AuthFailure,
                auth_failure: "bodyhash".into(),
                dkim_domain: "example.com".into(),
                dkim_selector: "jan2012".into(),
                requested: true,
                ..report
            }
        } else {
            report
        };
        self.delivery_reports.insert(id.clone(), None);
        self.feedback_reports.insert(id, report);
    }
}

/// The policy a DMARC report says the domain published: in test mode
/// (RFC 9989's `t=y`), or for a share of failing mail (an RFC 7489
/// report's `pct`), and for subdomains that don't exist (`np`) where that
/// differs.
fn dmarc_policy_line(
    published: &crate::sync::dmarc_report::Published,
    word: impl Fn(&str) -> String,
) -> String {
    let policy = word(&published.policy);
    let mut line = match published.percent.filter(|p| *p < 100) {
        _ if published.testing => t!("reader-dmarc-report-policy-testing", policy = policy),
        Some(percent) => t!(
            "reader-dmarc-report-policy",
            policy = policy,
            percent = percent
        ),
        None => t!("reader-dmarc-report-policy-all", policy = policy),
    };
    if !published.nonexistent_policy.is_empty() && published.nonexistent_policy != published.policy
    {
        line.push_str(" · ");
        line.push_str(&t!(
            "reader-dmarc-report-nonexistent",
            policy = word(&published.nonexistent_policy)
        ));
    }
    line
}

#[cfg(test)]
mod tests {
    use super::super::tests::{act, frame, two_accounts};
    use super::*;
    use std::prelude::v1::test;

    /// A message's TLS, DMARC and feedback reports show as tables above
    /// its text.
    #[gpui::test]
    fn reports_show_as_tables(cx: &mut gpui::TestAppContext) {
        let (view, cx, _store) = two_accounts(cx);
        let m = view.read_with(cx, |this, _| this.messages[0].id.clone());
        let dmarc = crate::sync::dmarc_report::report_from_xml(
            br#"<feedback><report_metadata><org_name>acme.com</org_name><date_range><begin>1335571200</begin><end>1335657599</end></date_range></report_metadata><policy_published><domain>example.com</domain><p>reject</p></policy_published><record><row><source_ip>192.0.2.1</source_ip><count>3</count><policy_evaluated><disposition>reject</disposition><dkim>fail</dkim><spf>fail</spf></policy_evaluated></row><identifiers><header_from>example.com</header_from></identifiers></record></feedback>"#,
        )
        .unwrap();
        let tls = crate::sync::tls_rpt::TlsReport {
            organization: "Company-X".into(),
            start: "2016-04-01T00:00:00Z".into(),
            end: "2016-04-01T23:59:59Z".into(),
            policies: vec![crate::sync::tls_rpt::PolicyResult {
                kind: "sts".into(),
                domain: "example.com".into(),
                successes: 10,
                failures: 2,
                failure_details: vec![crate::sync::tls_rpt::FailureDetail {
                    result: "certificate-expired".into(),
                    mx: "mx1.example.com".into(),
                    sending_ip: "192.0.2.9".into(),
                    count: 2,
                    reason: String::new(),
                }],
                detail_count: 1,
            }],
            policy_count: 1,
            ..Default::default()
        };
        let feedback = crate::sync::arf::FeedbackReport {
            kind: Kind::AuthFailure,
            auth_failure: "bodyhash".into(),
            requested: true,
            source_ip: "192.0.2.1".into(),
            original: crate::sync::arf::Original {
                subject: "Earn money".into(),
                ..Default::default()
            },
            ..Default::default()
        };
        view.update(cx, |this, cx| {
            this.delivery_reports.insert(m.clone(), None);
            this.dmarc_reports.insert(m.clone(), dmarc);
            this.tls_reports.insert(m.clone(), tls);
            this.feedback_reports.insert(m.clone(), feedback);
            cx.notify();
        });
        act(&view, Action::Select(m), cx);
        frame(cx);
        for table in [
            "dmarc-report-records",
            "tls-report-policies",
            "tls-report-failures",
            "feedback-report-details",
        ] {
            assert!(cx.debug_bounds(table).is_some(), "{table}");
        }
    }

    #[test]
    fn counts_group_thousands() {
        assert_eq!(count(7), "7");
        assert_eq!(count(5326), "5\u{202F}326");
        assert_eq!(count(1_234_567), "1\u{202F}234\u{202F}567");
    }
}
