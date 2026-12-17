//! Telling Tuta about mail (`sync::tuta::reports`): a message's Report
//! Spam and Report Phishing (reported, and moved to Spam by the window, as
//! Tuta's apps do), mail moved to Spam reported as spam where the
//! account's "report moved mails" setting says so (`change_tuta`), or
//! once the person says to where it says to ask (`tuta_report_moved`), and
//! one-click unsubscribing done by Tuta's server, so the sender doesn't
//! see this device.
use super::*;
use crate::sync::tuta::reports::{MAX_REPORTED, ReportMoved, ReportType};
use crate::sync::tuta::{self, Session};

/// What a mail is reported as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Report {
    Spam,
    Phishing,
}
impl Report {
    fn kind(self) -> ReportType {
        match self {
            Self::Spam => ReportType::Spam,
            Self::Phishing => ReportType::Phishing,
        }
    }
}

/// The mails of `a` to report: Tuta's, at most `MAX_REPORTED`.
pub(super) fn reportable(a: &Account, mails: &[Mail]) -> Vec<Mail> {
    mails
        .iter()
        .filter(|m| super::tuta::tuta_id(a, m).is_some())
        .take(MAX_REPORTED)
        .cloned()
        .collect()
}

/// Whether a move to `folder` is reported, by the account's setting.
pub(super) fn reports_move(folder: Folder, setting: ReportMoved) -> bool {
    folder == Folder::Junk && setting == ReportMoved::Automatically
}

impl Backend {
    /// Reports Tuta mails (as they were before the window moved them to
    /// Spam) as spam or phishing. Mail on its way to Spam isn't reported as
    /// spam here where the move reports it (`report_moved_tuta`). How many
    /// were reported.
    pub fn tuta_report(&self, a: &Account, mails: &[Mail], report: Report) -> Result<usize> {
        ensure!(a.tuta(), t!("manage-tuta-this-message-isnt-from-tuta"));
        let mails = reportable(a, mails);
        ensure!(
            !mails.is_empty(),
            t!("manage-tuta-this-message-isnt-from-tuta")
        );
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.with_tuta(a, |s| {
            let by_move = report == Report::Spam
                && s.report_moved()
                    .is_ok_and(|r| reports_move(Folder::Junk, r));
            let asked: Vec<Mail> = mails
                .into_iter()
                .filter(|m| !(by_move && m.folder != Folder::Junk))
                .collect();
            let ids = super::tuta::ids(a, &asked);
            if ids.is_empty() {
                return Ok(0);
            }
            s.report(&ids, report.kind())
        })
    }
    /// Reports mails just moved to Spam as spam, where the account's
    /// setting says so. A failure leaves them moved: only the report is
    /// missing, as when Tuta's apps can't reach Tuta.
    pub(super) fn report_moved_tuta(&self, s: &Session, ids: &[safe_email_bridge::ids::IdTuple]) {
        if !s
            .report_moved()
            .is_ok_and(|r| reports_move(Folder::Junk, r))
        {
            return;
        }
        let _ = s.report(&ids[..ids.len().min(MAX_REPORTED)], ReportType::Spam);
    }
    /// The account's report-moved-mails setting (read once a session), for
    /// the window to ask about mail moved to Spam where it says to.
    pub fn tuta_report_moved(&self, a: &Account) -> Result<ReportMoved> {
        ensure!(a.tuta(), t!("manage-tuta-not-tuta"));
        self.with_tuta_locked(a, |s| s.report_moved())
    }
    /// Changes the account's report-moved-mails setting at Tuta.
    pub fn tuta_set_report_moved(&self, a: &Account, to: ReportMoved) -> Result<()> {
        ensure!(a.tuta(), t!("manage-tuta-not-tuta"));
        self.with_tuta_locked(a, |s| s.set_report_moved(to))
    }
    /// One-click unsubscribing done by Tuta's server for the mail
    /// `message` (its `list/element` key) with the sender's `link`.
    pub(super) fn tuta_unsubscribe(&self, a: &Account, message: &str, link: &str) -> Result<()> {
        let id = tuta::parse_key(message)
            .with_context(|| t!("manage-tuta-this-message-isnt-from-tuta"))?;
        self.with_tuta_locked(a, |s| s.unsubscribe(&id, link))
    }
}

#[cfg(test)]
#[path = "tuta_reports_tests.rs"]
mod tests;
