//! The reports mail servers send as mail, read from a message's source
//! for the reader (`display/report_cards.rs`), and the DKIM selectors
//! DMARC reports name, kept for the domain health check.
use super::*;

/// The reports a message carries (see `Backend::reports`).
#[derive(Clone, Debug, Default)]
pub struct MessageReports {
    pub delivery: Option<crate::sync::dsn::DeliveryReport>,
    pub tls: Option<crate::sync::tls_rpt::TlsReport>,
    pub dmarc: Option<crate::sync::dmarc_report::DmarcReport>,
    pub feedback: Option<crate::sync::arf::FeedbackReport>,
}

/// The preference prefix keeping, per domain, the DKIM selectors DMARC
/// reports saw it sign with (comma-separated).
const DKIM_SELECTORS: &str = "dkim_selectors:";
/// The newest Sent messages whose headers are read for selectors.
const SELECTOR_MESSAGES: usize = 10;

impl Backend {
    /// What a delivery report (DSN, RFC 3464) says of each recipient:
    /// `None` until `m`'s source is downloaded, then `Some(None)` where it
    /// isn't a report. For the reader to show each recipient's outcome.
    #[cfg(test)]
    pub fn delivery_report(&self, m: &Mail) -> Option<Option<crate::sync::dsn::DeliveryReport>> {
        let raw = self.store.raw(&m.id).ok()??;
        Some(crate::sync::dsn::parse(&raw))
    }
    /// The reports `m` carries, read from its source in one parse: a
    /// delivery report (RFC 3464), an SMTP TLS report (TLS-RPT, RFC 8460),
    /// a DMARC aggregate report (RFC 9990) and a feedback report (ARF,
    /// RFC 5965). `None` until its source is downloaded. The DKIM
    /// selectors a DMARC report saw signing for one of your accounts'
    /// domains are noted for its domain health check.
    pub fn reports(&self, m: &Mail) -> Option<MessageReports> {
        let raw = self.store.raw(&m.id).ok()??;
        let Ok(mail) = mailparse::parse_mail(&raw) else {
            return Some(MessageReports::default());
        };
        let delivery = crate::sync::dsn::from_mail(&mail);
        // A message is one kind of report at most; the others aren't
        // looked for once one is found.
        let tls = delivery
            .is_none()
            .then(|| crate::sync::tls_rpt::from_mail(&mail))
            .flatten();
        let dmarc = (delivery.is_none() && tls.is_none())
            .then(|| crate::sync::dmarc_report::from_mail(&mail))
            .flatten();
        let feedback = (delivery.is_none() && tls.is_none() && dmarc.is_none())
            .then(|| crate::sync::arf::from_mail(&mail))
            .flatten();
        if let Some(report) = &dmarc {
            self.note_dkim_selectors(report);
        }
        Some(MessageReports {
            delivery,
            tls,
            dmarc,
            feedback,
        })
    }
    /// Keeps the selectors `report` saw signing for its domain, where it
    /// is one of your accounts' (`DKIM_SELECTORS`), the newest first.
    fn note_dkim_selectors(&self, report: &crate::sync::dmarc_report::DmarcReport) {
        let domain = &crate::sync::auth::a_labels(&report.published.domain);
        if domain.is_empty() {
            return;
        }
        let own = self.store.accounts().is_ok_and(|accounts| {
            accounts.iter().any(|a| {
                crate::manage::diagnostics::checks::email_domain(&a.email).as_deref()
                    == Some(domain.as_str())
            })
        });
        if !own {
            return;
        }
        let seen = &report.dkim_selectors;
        if seen.is_empty() {
            return;
        }
        let key = format!("{DKIM_SELECTORS}{domain}");
        let kept = self.store.preference(&key).unwrap_or_default();
        let mut list: Vec<&str> = seen.iter().map(String::as_str).collect();
        for s in kept.split(',').filter(|s| !s.is_empty()) {
            if !list.contains(&s) {
                list.push(s);
            }
        }
        list.truncate(crate::sync::domain_audit::MOST_SELECTORS / 2);
        let value = list.join(",");
        if value != kept {
            let _ = self.store.set_preference(&key, &value);
        }
    }
    /// The DKIM selectors to look `domain`'s keys up under: those DMARC
    /// reports saw it sign with, those of the account's own downloaded
    /// Sent mail (`DKIM-Signature: d=<domain>; s=…`, read from the newest
    /// few messages' headers alone), then common ones.
    pub fn dkim_selectors(&self, a: &Account, domain: &str) -> Vec<String> {
        let mut out: Vec<String> = self
            .store
            .preference(&format!("{DKIM_SELECTORS}{domain}"))
            .unwrap_or_default()
            .split(',')
            .filter(|s| crate::sync::dmarc_report::is_selector(s))
            .map(str::to_owned)
            .collect();
        for m in self
            .store
            .newest(&a.id, Folder::Sent, SELECTOR_MESSAGES)
            .unwrap_or_default()
        {
            let Ok(Some(head)) = self.store.raw_head(&m.id, 64 * 1024) else {
                continue;
            };
            for s in crate::sync::domain_audit::signature_selectors(&head, domain) {
                if !out.contains(&s) {
                    out.push(s);
                }
            }
        }
        for s in crate::sync::domain_audit::COMMON_SELECTORS {
            if !out.iter().any(|o| o == s) {
                out.push((*s).to_owned());
            }
        }
        out.truncate(crate::sync::domain_audit::MOST_SELECTORS);
        out
    }
}
