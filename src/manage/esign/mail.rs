//! Signed documents attached to a message.
use super::lists::Lists;
use super::online::{self, Asking};
use super::{Report, Sources, examine, may_be_signed};
use crate::manage::backend::Backend;
use crate::manage::model::{Account, Mail};
use crate::manage::smime::revocation::{CrlCache, HttpFetcher};
use std::sync::Arc;

/// The most attachments of one message looked at.
const MAX_FILES: usize = 20;

/// Whether `m` has attachments that may be signed documents, all here: none
/// is downloaded to be looked at.
pub fn worth_checking(m: &Mail) -> bool {
    !m.partial
        && m.attachments()
            .iter()
            .any(|a| a.section.is_empty() && may_be_signed(&a.mime, &a.name))
}

impl Backend {
    /// The signed documents among `m`'s attachments, by their place in
    /// `m.attachments()`, checked with what is on this device. Encrypted
    /// mail's aren't looked at: decrypting it again could ask for a security
    /// key.
    pub fn signed_documents(&self, a: &Account, m: &Mail) -> Vec<(usize, Report)> {
        if !worth_checking(m)
            || self
                .store
                .raw(&m.id)
                .ok()
                .flatten()
                .is_none_or(|raw| crate::manage::crypto::is_encrypted(&raw))
        {
            return Vec::new();
        }
        let Ok(source) = self.cached_readable_source(a, m) else {
            return Vec::new();
        };
        let Ok(parsed) = mailparse::parse_mail(&source) else {
            return Vec::new();
        };
        let lists = self.trusted_lists();
        let sources = self.document_sources(&lists, None);
        m.attachments()
            .iter()
            .enumerate()
            .filter(|(_, x)| {
                x.section.is_empty() && x.size <= super::MAX_PDF && may_be_signed(&x.mime, &x.name)
            })
            .take(MAX_FILES)
            .filter_map(|(i, x)| {
                let bytes = crate::sync::mime::part_bytes(&parsed, x.part).ok()?;
                Some((i, examine(&bytes, &sources)?))
            })
            .collect()
    }
    /// `report` again, its certificates' issuers asked whether they were
    /// revoked and the EU's trusted lists downloaded where needed. Asking
    /// tells an issuer that a document by its certificate was opened: only
    /// where the person chose to.
    pub fn check_signed_document(&self, report: &Report) -> anyhow::Result<Report> {
        let (issuers, downloads) = (HttpFetcher::new()?, HttpFetcher::for_lists()?);
        let asking = Asking::new(&issuers, &downloads, online::MOST);
        let lists = self.trusted_lists();
        let sources = self.document_sources(&lists, Some(&asking));
        Ok(Report::of(Arc::clone(&report.found), &sources))
    }
    fn trusted_lists(&self) -> Lists {
        Lists::new(self.store.cache_path.join("trusted-lists"))
    }
    fn document_sources<'a>(
        &self,
        lists: &'a Lists,
        asking: Option<&'a Asking<'a>>,
    ) -> Sources<'a> {
        Sources {
            lists,
            lists_fetcher: asking.map(|a| a as _),
            crls: CrlCache {
                folder: self.store.cache_path.join("crls-fetched"),
            },
            added: self.smime_crl_check(),
            fetcher: asking.map(|a| a as _),
            now: chrono::Utc::now().timestamp(),
        }
    }
}
