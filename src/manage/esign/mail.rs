//! Signed documents attached to a message.
use super::lists::Lists;
use super::online::{self, Asking};
use super::read::{self, Attached, MAX_FILE, Read, may_be_signed};
use super::{Found, MAX_EVIDENCE, Report, Sources};
use crate::manage::backend::Backend;
use crate::manage::model::{Account, Attachment, Mail};
use crate::manage::smime::revocation::{CrlCache, HttpFetcher};
use anyhow::{Context, Result};
use std::cell::Cell;
use std::path::PathBuf;
use std::sync::Arc;

/// The most attachments of one message looked at.
const MAX_FILES: usize = 20;
/// Whether an attachment is here and small enough to be looked at.
fn here(a: &Attachment) -> bool {
    a.section.is_empty() && a.size <= MAX_FILE
}

/// Whether `m` has attachments that may be signed documents, all here: none
/// is downloaded to be looked at.
pub fn worth_checking(m: &Mail) -> bool {
    !m.partial
        && m.attachments()
            .iter()
            .any(|a| here(a) && may_be_signed(&a.mime, &a.name))
}

/// What was read of the signed ones among a message's attachments, by their
/// place.
type Documents = Vec<(usize, Arc<Vec<Found>>, Option<String>)>;

/// Reads the documents among attachments with this content.
fn documents(m: &Mail, content: &dyn Fn(usize, &Attachment) -> Option<Vec<u8>>) -> Documents {
    let files: Vec<Attached> = m
        .attachments()
        .iter()
        .enumerate()
        .map(|(i, a)| {
            Attached::new(&a.name, &a.mime, move || {
                here(a).then(|| content(i, a)).flatten()
            })
        })
        .collect();
    m.attachments()
        .iter()
        .enumerate()
        .filter(|(_, a)| here(a) && may_be_signed(&a.mime, &a.name))
        .take(MAX_FILES)
        .map(|(i, _)| (i, read::read(&files, i)))
        .filter(|(_, read)| !read.found.is_empty())
        .map(|(i, Read { found, holds })| (i, Arc::new(found), holds))
        .collect()
}

impl Backend {
    /// The signed documents among `m`'s attachments, by their place in
    /// `m.attachments()`, checked with what is on this device. Encrypted
    /// mail's aren't: decrypting it again could ask for a security key.
    pub fn signed_documents(&self, a: &Account, m: &Mail) -> Vec<(usize, Report)> {
        if !worth_checking(m) {
            return Vec::new();
        }
        if self
            .store
            .raw(&m.id)
            .ok()
            .flatten()
            .is_none_or(|raw| crate::manage::crypto::is_encrypted(&raw))
        {
            return Vec::new();
        }
        let found = self.plain_documents(a, m).unwrap_or_default();
        if found.is_empty() {
            return Vec::new();
        }
        let lists = self.trusted_lists();
        found
            .into_iter()
            .map(|(i, found, holds)| {
                let sources = self.document_sources(&lists, None);
                (i, Report::of(found, holds, &sources))
            })
            .collect()
    }
    fn plain_documents(&self, a: &Account, m: &Mail) -> Option<Documents> {
        let source = self.cached_readable_source(a, m).ok()?;
        let parsed = mailparse::parse_mail(&source).ok()?;
        Some(documents(m, &|_, a| {
            crate::sync::mime::part_bytes(&parsed, a.part).ok()
        }))
    }
    /// The file inside `m`'s attachment `part`, a CMS file (`Report::
    /// holds`), written out to be opened by another app as an attachment
    /// is.
    pub fn signed_content(&self, a: &Account, m: &Mail, part: usize) -> Result<PathBuf> {
        let missing = || t!("manage-backend-attachment-not-found");
        let attachment = m
            .attachments()
            .iter()
            .find(|x| x.part == part)
            .with_context(missing)?;
        let bytes = self.attachment(a, m, part)?;
        let (name, content) = read::held(&attachment.name, &bytes).with_context(missing)?;
        self.content_file(m, part, &name, &content)
    }
    /// `report` again, its certificates' issuers asked whether they were
    /// revoked and the EU's trusted lists downloaded where needed. Asking
    /// tells an issuer that a document by its certificate was opened: only
    /// where the person chose to.
    pub fn check_signed_document(&self, report: &Report) -> Result<Report> {
        let (issuers, downloads) = (HttpFetcher::new()?, HttpFetcher::for_lists()?);
        let asking = Asking::new(&issuers, &downloads, online::MOST);
        let lists = self.trusted_lists();
        let sources = self.document_sources(&lists, Some(&asking));
        let (found, holds) = (Arc::clone(&report.found), report.holds.clone());
        Ok(Report::of(found, holds, &sources))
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
            work: Cell::new(MAX_EVIDENCE),
        }
    }
}
