//! Signed documents attached to a message.
use super::lists::Lists;
use super::online::{self, Asking};
use super::read::{self, Attached, Read, may_be_signed, seems_signed};
use super::{Report, Sources};
use crate::manage::backend::Backend;
use crate::manage::model::{Account, Attachment, Mail};
use crate::manage::smime::budget::{Budget, Cancel};
use crate::manage::smime::revocation::{CrlCache, HttpFetcher};
use anyhow::{Context, Result, anyhow, ensure};
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

/// The largest file read.
const MAX_FILE: usize = 100 << 20;
/// The stack a file is read on: nothing in one nests deeper than this has
/// many times the room for.
const STACK: usize = 8 << 20;
/// How many decrypted messages are remembered.
const MAX_DECRYPTED: usize = 200;

/// Whether an attachment is here and small enough to be looked at.
fn here(a: &Attachment) -> bool {
    a.section.is_empty() && a.size <= MAX_FILE
}

/// Whether `m` has attachments of a kind that may be signed, all here: none
/// is downloaded to be looked at.
pub fn may_seem_signed(m: &Mail) -> bool {
    !m.partial
        && m.attachments()
            .iter()
            .any(|a| here(a) && may_be_signed(&a.mime, &a.name))
}

/// The attachments that seem to be signed, by their place, of messages
/// decrypted lately: looking again could ask for a security key.
pub(in crate::manage) type Decrypted = VecDeque<(String, Vec<usize>)>;

/// Those of `m`'s attachments that seem to be signed, by their place.
fn look(m: &Mail, source: &[u8]) -> Vec<usize> {
    let Ok(parsed) = mailparse::parse_mail(source) else {
        return Vec::new();
    };
    let seems = |a: &Attachment| {
        here(a)
            && seems_signed(&a.mime, &a.name, || {
                crate::sync::mime::part_bytes(&parsed, a.part).ok()
            })
    };
    let all = m.attachments().iter().enumerate();
    all.filter(|(_, a)| seems(a)).map(|(i, _)| i).collect()
}

/// Runs `work`, which reads what a stranger sent, on a thread of its own
/// with a stack of a known size, whatever the one that asks has.
fn apart<T: Send>(work: impl FnOnce() -> Result<T> + Send) -> Result<T> {
    crate::sys::thread::scope(|scope| {
        crate::sys::thread::Builder::new()
            .name("signed document".into())
            .stack_size(STACK)
            .spawn_scoped(scope, work)?
            .join()
            .unwrap_or_else(|_| Err(anyhow!("a document couldn't be read")))
    })
}

impl Backend {
    /// Those of `m`'s attachments, by their place, that seem to be signed:
    /// told by their names and a search for a word, whatever they are.
    /// Encrypted mail's are those `note_signed_files` saw.
    pub fn seem_signed(&self, a: &Account, m: &Mail) -> Vec<usize> {
        if !may_seem_signed(m) {
            return Vec::new();
        }
        let raw = self.store.raw(&m.id).ok().flatten();
        if raw.is_none_or(|raw| crate::manage::crypto::is_encrypted(&raw)) {
            let noted = self.signed_files().lock().unwrap();
            let mine = noted.iter().find(|(id, _)| *id == m.id);
            return mine.map(|(_, seem)| seem.clone()).unwrap_or_default();
        }
        self.cached_readable_source(a, m)
            .map(|source| look(m, &source))
            .unwrap_or_default()
    }
    /// Remembers which files of `m`, just decrypted to `plain`, seem to be
    /// signed.
    pub(in crate::manage) fn note_signed_files(&self, m: &Mail, plain: &[u8]) {
        if !may_seem_signed(m) {
            return;
        }
        let seem = look(m, plain);
        let mut noted = self.signed_files().lock().unwrap();
        noted.retain(|(id, _)| *id != m.id);
        noted.push_back((m.id.clone(), seem));
        if noted.len() > MAX_DECRYPTED {
            noted.pop_front();
        }
    }
    /// Reads and checks the signatures of `m`'s attachment at `at`, with
    /// what is on this device: none where it isn't signed after all. Files
    /// are read one at a time. Encrypted mail is decrypted as for opening
    /// the attachment.
    pub fn check_document(
        &self,
        a: &Account,
        m: &Mail,
        at: usize,
        cancel: &Cancel,
    ) -> Result<Report> {
        static ONE: Mutex<()> = Mutex::new(());
        let missing = || t!("manage-backend-attachment-not-found");
        let source = self.cached_readable_source(a, m)?;
        apart(|| {
            let _one = ONE.lock().unwrap_or_else(PoisonError::into_inner);
            ensure!(!cancel.cancelled(), "cancelled");
            let parsed = mailparse::parse_mail(&source)?;
            let files: Vec<Attached> = m
                .attachments()
                .iter()
                .map(|x| {
                    Attached::new(&x.name, &x.mime, || {
                        here(x)
                            .then(|| crate::sync::mime::part_bytes(&parsed, x.part).ok())?
                            .filter(|b| b.len() <= MAX_FILE)
                    })
                })
                .collect();
            // One that can't be had isn't one without a signature.
            let file = files.get(at).with_context(missing)?;
            file.bytes().with_context(missing)?;
            let Read { found, holds } = read::read(&files, at, &Budget::new().unless(cancel));
            let lists = self.trusted_lists();
            let sources = self.document_sources(&lists, None, Budget::new().unless(cancel));
            Ok(Report::of(Arc::new(found), holds, &sources))
        })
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
        let held = || read::held(&attachment.name, &bytes).with_context(missing);
        let (name, content) = apart(held)?;
        self.content_file(m, part, &name, &content)
    }
    /// `report` again, its certificates' issuers asked whether they were
    /// revoked and the EU's trusted lists downloaded where needed, the way
    /// `account`'s requests go. Asking tells an issuer that a document by
    /// its certificate was opened: only where the person chose to.
    pub fn check_document_online(
        &self,
        account: &str,
        report: &Report,
        cancel: &Cancel,
    ) -> Result<Report> {
        apart(|| {
            let _route = crate::sync::proxy::scope(account);
            let (issuers, downloads) = (HttpFetcher::new()?, HttpFetcher::for_lists()?);
            let asking = Asking::new(&issuers, &downloads, online::MOST);
            let lists = self.trusted_lists();
            let budget = Budget::lasting(2 * online::MOST).unless(cancel);
            let sources = self.document_sources(&lists, Some(&asking), budget);
            let (found, holds) = (Arc::clone(&report.found), report.holds.clone());
            Ok(Report::of(found, holds, &sources))
        })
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
