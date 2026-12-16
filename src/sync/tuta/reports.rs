//! Telling Tuta about mail (§11.6):
//!
//! - Spam and phishing reports (`reportmailservice`): each mail with its
//!   own session key, which lets Tuta read that mail and no other.
//! - The mailbox's "report moved mails" setting (mailbox properties
//!   {M}#1195 [1202], Appendix A.32), which says whether mail moved to Spam
//!   is reported as spam.
//! - One-click unsubscribing (`listunsubscribeservice`, RFC 8058): Tuta's
//!   server sends the POST to the sender's link, so the sender doesn't see
//!   this device; the mail's list-unsubscribe flag is then cleared.
use super::{Explained, Session, TutaError, block_on, mail_namespace};
use anyhow::{Result, anyhow, ensure};
use safe_email_bridge::entity::Entity;
use safe_email_bridge::ids::IdTuple;
pub use safe_email_bridge::mail::ReportType;

/// The most mails reported at once (each is loaded for its key).
pub const MAX_REPORTED: usize = 100;
/// The longest one-click link sent to Tuta.
const MAX_LINK: usize = 2048;
/// The mailbox properties type, its reference on the mailbox's group root,
/// and its "report moved mails" value.
const PROPERTIES_TYPE: u64 = 1195;
const PROPERTIES_REF: u64 = 1203;
const REPORT_MOVED: u64 = 1202;

/// Whether mail moved to Spam is reported to Tuta as spam (Appendix A.32).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ReportMoved {
    /// Tuta's apps ask each time. Picacho doesn't report on a move then:
    /// Report Spam in a message's menu does.
    #[default]
    Ask,
    /// Reported as spam whenever moved to Spam.
    Automatically,
    Never,
}
impl ReportMoved {
    pub fn from_number(n: u64) -> Self {
        match n {
            1 => Self::Automatically,
            3 => Self::Never,
            _ => Self::Ask,
        }
    }
    pub fn number(self) -> u64 {
        match self {
            Self::Ask => 0,
            Self::Automatically => 1,
            Self::Never => 3,
        }
    }
}

/// A one-click unsubscribe link Tuta may be asked to POST to: HTTPS (RFC
/// 8058 §3.1), no credentials in it, of a sane length.
pub fn one_click_link(url: &str) -> Result<String> {
    let url = url.trim();
    let bad = || anyhow!(t!("sync-tuta-unsubscribe-link"));
    ensure!(!url.is_empty() && url.len() <= MAX_LINK, bad());
    let parsed = url::Url::parse(url).map_err(|_| bad())?;
    ensure!(
        parsed.scheme() == "https"
            && parsed.host_str().is_some_and(|h| !h.is_empty())
            && parsed.username().is_empty()
            && parsed.password().is_none(),
        bad()
    );
    Ok(parsed.to_string())
}

impl Session {
    /// The mailbox's report-moved-mails setting, read once a session (a
    /// change made here updates it).
    pub fn report_moved(&self) -> Result<ReportMoved> {
        if let Some(r) = *self.report_moved.lock().unwrap() {
            return Ok(r);
        }
        let read = block_on(async {
            let Some((_, e)) = self.mailbox_properties().await? else {
                return Ok(ReportMoved::Ask);
            };
            Ok::<_, TutaError>(ReportMoved::from_number(
                e.unsigned(REPORT_MOVED).unwrap_or(0),
            ))
        })
        .explained()?;
        *self.report_moved.lock().unwrap() = Some(read);
        Ok(read)
    }

    /// Changes the setting for Tuta's apps too.
    pub fn set_report_moved(&self, to: ReportMoved) -> Result<()> {
        block_on(async {
            let entities = &self.ctx.entities;
            let model = entities
                .models()
                .require(&mail_namespace(), PROPERTIES_TYPE)?
                .clone();
            match self.mailbox_properties().await? {
                Some((wire, mut e)) => {
                    e.set_number(REPORT_MOVED, to.number() as i64);
                    entities.update(&model, &wire, &e).await
                }
                None => {
                    let plain = Entity::new().with(REPORT_MOVED, to.number().to_string());
                    entities
                        .create(&model, None, plain, &self.mailbox.mail_group)
                        .await
                        .map(drop)
                }
            }
        })
        .explained()?;
        *self.report_moved.lock().unwrap() = Some(to);
        Ok(())
    }

    /// The own mailbox's properties as stored and decrypted, if it has any.
    async fn mailbox_properties(&self) -> std::result::Result<Option<(Entity, Entity)>, TutaError> {
        let Some(id) = self.mailbox.mailbox.group_root.single_ref(PROPERTIES_REF) else {
            return Ok(None);
        };
        let entities = &self.ctx.entities;
        let model = entities
            .models()
            .require(&mail_namespace(), PROPERTIES_TYPE)?
            .clone();
        let wire = entities.rest().load(&model, None, &id).await?;
        let e = entities.decrypt(&model, &wire).await?.entity;
        Ok(Some((wire, e)))
    }

    /// Reports mails as spam or phishing. Mails Tuta no longer has are
    /// left out; returns how many were reported.
    pub fn report(&self, ids: &[IdTuple], kind: ReportType) -> Result<usize> {
        ensure!(ids.len() <= MAX_REPORTED, t!("sync-tuta-too-many-reported"));
        block_on(async {
            let client = self.ctx.mail();
            let mut reported = 0;
            for id in ids {
                let (_, keys) = match client.mail(id).await {
                    Ok(found) => found,
                    Err(e) if matches!(e.status(), Some(404 | 410)) => continue,
                    Err(e) => return Err(e),
                };
                let Some(key) = keys.session_key() else {
                    continue;
                };
                client.report(id, key, kind).await?;
                reported += 1;
            }
            Ok(reported)
        })
        .explained()
    }

    /// Has Tuta's server unsubscribe from a mail's sender with its
    /// one-click link, then clears the mail's unsubscribe flag.
    pub fn unsubscribe(&self, mail: &IdTuple, link: &str) -> Result<()> {
        let link = one_click_link(link)?;
        block_on(async {
            let client = self.ctx.mail();
            client.unsubscribe(mail, &link).await?;
            // Only what Tuta's apps show: the unsubscribing is done.
            let _ = client.clear_list_unsubscribe(mail).await;
            Ok(())
        })
        .explained()
    }
}

#[cfg(test)]
#[path = "reports_tests.rs"]
mod tests;
