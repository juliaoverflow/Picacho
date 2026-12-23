//! Signed documents attached to a message.
use super::lists::Lists;
use super::online::{self, Asking};
use super::read::{self, Attached, Content, Read, marked, may_be_signed};
use super::{Found, Report, Sources};
use crate::manage::backend::Backend;
use crate::manage::model::{Account, Attachment, Mail};
use crate::manage::smime::budget::Budget;
use crate::manage::smime::revocation::{CrlCache, HttpFetcher};
use anyhow::{Context, Result};
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// The most attachments of one message looked at.
const MAX_FILES: usize = 20;
/// The most decrypted messages whose documents are kept, and the most their
/// files may come to until they are looked at.
const MAX_DECRYPTED: usize = 32;
const MAX_WAITING: usize = 64 << 20;

/// How long the files of one message are read for, and judged, together.
const TIME: Duration = Duration::from_secs(15);
/// The most read without being asked: of one file, and of a message. What
/// is larger waits for Signature Details.
const MAX_UNASKED: usize = 10 << 20;
const MAX_UNASKED_TOGETHER: usize = 25 << 20;
/// The largest file read when asked.
const MAX_FILE: usize = 100 << 20;

/// Whether an attachment is here and small enough to be looked at.
fn here(a: &Attachment) -> bool {
    a.section.is_empty() && a.size <= MAX_FILE
}

/// What is read of a message's attachments without being asked. `left` is
/// what the message may still take; `bytes` gives an attachment's.
fn unasked(a: &Attachment, left: &Cell<usize>, bytes: impl FnOnce() -> Option<Vec<u8>>) -> Content {
    if !here(a) {
        return Content::Missing;
    }
    let fits = |size: usize| size <= MAX_UNASKED.min(left.get());
    let signable = may_be_signed(&a.mime, &a.name);
    if !fits(a.size) && !signable {
        return Content::Large(false);
    }
    match bytes() {
        None => Content::Missing,
        // Its size as listed is about right.
        Some(bytes) if !fits(bytes.len()) => Content::Large(marked(&a.mime, &a.name, &bytes)),
        Some(bytes) => {
            left.set(left.get() - bytes.len());
            Content::Bytes(bytes)
        }
    }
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

/// Documents in encrypted mail opened lately. They are taken when the
/// message is decrypted to be read: decrypting it again to look at them
/// could ask for a security key. In memory only, as the message is.
#[derive(Default)]
pub(in crate::manage) struct Decrypted(VecDeque<(String, Opened)>);

enum Opened {
    /// The attachments' content, by their place, until they are looked at.
    Waiting(Vec<Content>),
    Read(Documents),
}

impl Decrypted {
    #[cfg(test)]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    fn keep(&mut self, id: &str, opened: Opened) {
        self.0.retain(|(i, _)| i != id);
        self.0.push_back((id.to_owned(), opened));
        let waiting = |all: &VecDeque<(String, Opened)>| -> usize {
            all.iter()
                .map(|(_, o)| match o {
                    Opened::Waiting(files) => files.iter().map(Content::held).sum(),
                    Opened::Read(_) => 0,
                })
                .sum()
        };
        while self.0.len() > MAX_DECRYPTED || (self.0.len() > 1 && waiting(&self.0) > MAX_WAITING) {
            self.0.pop_front();
        }
    }
}

/// Reads the documents among attachments with this content.
fn documents(m: &Mail, content: &dyn Fn(usize, &Attachment) -> Content) -> Documents {
    let until = Instant::now() + TIME;
    let files: Vec<Attached> = m
        .attachments()
        .iter()
        .enumerate()
        .map(|(i, a)| Attached::new(&a.name, &a.mime, move || content(i, a)))
        .collect();
    m.attachments()
        .iter()
        .enumerate()
        .filter(|(_, a)| here(a) && may_be_signed(&a.mime, &a.name))
        .take(MAX_FILES)
        .map(|(i, _)| (i, read::read(&files, i, &Budget::until(until))))
        .filter(|(_, read)| !read.found.is_empty())
        .map(|(i, Read { found, holds })| (i, Arc::new(found), holds))
        .collect()
}

impl Backend {
    /// The signed documents among `m`'s attachments, by their place in
    /// `m.attachments()`, checked with what is on this device. Encrypted
    /// mail's are those `note_signed_files` took when it was decrypted.
    pub fn signed_documents(&self, a: &Account, m: &Mail) -> Vec<(usize, Report)> {
        if !worth_checking(m) {
            return Vec::new();
        }
        self.forget_deleted_signed_files(&[]);
        let encrypted = self
            .store
            .raw(&m.id)
            .ok()
            .flatten()
            .is_none_or(|raw| crate::manage::crypto::is_encrypted(&raw));
        let found = if encrypted {
            self.decrypted_documents(m)
        } else {
            self.plain_documents(a, m).unwrap_or_default()
        };
        if found.is_empty() {
            return Vec::new();
        }
        let lists = self.trusted_lists();
        let until = Instant::now() + TIME;
        found
            .into_iter()
            .map(|(i, found, holds)| {
                let sources = self.document_sources(&lists, None, Budget::until(until));
                (i, Report::of(found, holds, &sources))
            })
            .collect()
    }
    fn plain_documents(&self, a: &Account, m: &Mail) -> Option<Documents> {
        let source = self.cached_readable_source(a, m).ok()?;
        let parsed = mailparse::parse_mail(&source).ok()?;
        let left = Cell::new(MAX_UNASKED_TOGETHER);
        Some(documents(m, &|_, a| {
            unasked(a, &left, || {
                crate::sync::mime::part_bytes(&parsed, a.part).ok()
            })
        }))
    }
    fn decrypted_documents(&self, m: &Mail) -> Documents {
        let mut kept = self.signed_files().lock().unwrap();
        let Some(at) = kept.0.iter().position(|(id, _)| *id == m.id) else {
            return Vec::new();
        };
        let files = match &mut kept.0[at].1 {
            Opened::Read(documents) => return documents.clone(),
            Opened::Waiting(files) => std::mem::take(files),
        };
        kept.0.remove(at);
        // Not held while they are read: another message may be opening.
        drop(kept);
        let files = RefCell::new(files);
        // Each is asked for once (`Attached`).
        let found = documents(m, &|i, _| {
            let mut files = files.borrow_mut();
            files
                .get_mut(i)
                .map_or(Content::Missing, |f| std::mem::replace(f, Content::Missing))
        });
        self.signed_files()
            .lock()
            .unwrap()
            .keep(&m.id, Opened::Read(found.clone()));
        found
    }
    /// Takes the files that may be signed from `m`, just decrypted to
    /// `plain`, for `signed_documents`.
    pub(in crate::manage) fn note_signed_files(&self, m: &Mail, plain: &[u8]) {
        if !worth_checking(m) {
            return;
        }
        let Ok(parsed) = mailparse::parse_mail(plain) else {
            return;
        };
        let left = Cell::new(MAX_UNASKED_TOGETHER);
        let files = m
            .attachments()
            .iter()
            .map(|a| {
                unasked(a, &left, || {
                    crate::sync::mime::part_bytes(&parsed, a.part).ok()
                })
            })
            .collect();
        self.signed_files()
            .lock()
            .unwrap()
            .keep(&m.id, Opened::Waiting(files));
    }
    /// Forgets those of `account`'s messages: it was locked or removed.
    pub(in crate::manage) fn forget_signed_files(&self, account: &str) {
        let mine = format!("{account}:");
        self.signed_files()
            .lock()
            .unwrap()
            .0
            .retain(|(id, _)| !id.starts_with(&mine));
    }
    /// Forgets those of messages being deleted (`gone`), and of any that
    /// were since: mail goes in many ways, on this device and others.
    pub(in crate::manage) fn forget_deleted_signed_files(&self, gone: &[Mail]) {
        self.signed_files().lock().unwrap().0.retain(|(id, _)| {
            !gone.iter().any(|m| m.id == *id) && self.store.has_message(id).unwrap_or(true)
        });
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
    /// The report on `m`'s attachment at `at`, too large to be read before
    /// the person asked for it. Of encrypted mail, it and what it is of are
    /// decrypted as for opening them.
    pub fn check_large_document(&self, a: &Account, m: &Mail, at: usize) -> Report {
        let files: Vec<Attached> = m
            .attachments()
            .iter()
            .map(|x| {
                Attached::new(&x.name, &x.mime, || {
                    let bytes = here(x)
                        .then(|| self.attachment(a, m, x.part).ok())
                        .flatten();
                    bytes
                        .filter(|b| b.len() <= MAX_FILE)
                        .map_or(Content::Missing, Content::Bytes)
                })
            })
            .collect();
        let Read { found, holds } = read::read(&files, at, &Budget::new());
        let lists = self.trusted_lists();
        let sources = self.document_sources(&lists, None, Budget::new());
        Report::of(Arc::new(found), holds, &sources)
    }
    /// `report` again, its certificates' issuers asked whether they were
    /// revoked and the EU's trusted lists downloaded where needed. Asking
    /// tells an issuer that a document by its certificate was opened: only
    /// where the person chose to.
    pub fn check_signed_document(&self, report: &Report) -> Result<Report> {
        let (issuers, downloads) = (HttpFetcher::new()?, HttpFetcher::for_lists()?);
        let asking = Asking::new(&issuers, &downloads, online::MOST);
        let lists = self.trusted_lists();
        let sources =
            self.document_sources(&lists, Some(&asking), Budget::lasting(2 * online::MOST));
        let (found, holds) = (Arc::clone(&report.found), report.holds.clone());
        Ok(Report::of(found, holds, &sources))
    }
    /// Where the revocation lists asked for to check documents are kept:
    /// apart from S/MIME's, which has the ones mail came with too
    /// (`keep_carried_crls`). Whoever sends a document could send the list
    /// from before its certificate was revoked.
    pub(in crate::manage) fn document_crls(&self) -> CrlCache {
        CrlCache {
            folder: self.store.cache_path.join("crls-documents"),
        }
    }
    fn trusted_lists(&self) -> Lists {
        Lists::new(self.store.cache_path.join("trusted-lists"))
    }
    fn document_sources<'a>(
        &self,
        lists: &'a Lists,
        asking: Option<&'a Asking<'a>>,
        budget: Budget,
    ) -> Sources<'a> {
        Sources {
            lists,
            lists_fetcher: asking.map(|a| a as _),
            crls: self.document_crls(),
            added: self.smime_crl_check(),
            fetcher: asking.map(|a| a as _),
            now: chrono::Utc::now().timestamp(),
            budget,
        }
    }
}
