//! A message's attachments, listed and saved for another program
//! (`picacho attachment list ID`, `picacho attachment save ID PART --out
//! PATH`), and the files a new message from a program may attach
//! (`attachable_files`).
//!
//! Both keep to the request's `Gate` as reading a message does
//! (`reading_allowed`, `visible_message`): the `read_body` tier, not while
//! Picacho is locked, nothing of an account or folder kept from programs.
//! Nothing is fetched: an attachment is saved from its message's source
//! as the store keeps it (`attachment_files::saved_part`), and one whose
//! message isn't downloaded whole says so (`AttachmentStatus::
//! NotDownloaded`, `Failure::NotDownloaded`). What mail kept only in
//! memory holds is never given (`Failure::KeptInMemory`).
//!
//! Every path a program names keeps to `attachment_files::Rules`, with the
//! store's own folders added (`path_rules`): files to attach are regular
//! files, never links, nothing hidden, the system's, apps' data or
//! Picacho's own, `MAX_ATTACH_FILE` each and `MAX_ATTACH_TOTAL` together;
//! an attachment is saved as a new file (or over a regular file, when
//! asked), checked again just before it's written, at most
//! `MAX_SAVE_BYTES`.
#![cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
use super::reading::header;
use super::*;
use crate::manage::attachment_files::{self as files, Destination, Reason, Refused, Rules};
pub use crate::manage::attachment_files::{MAX_ATTACH_TOTAL, MAX_SAVE_BYTES};
use crate::manage::model::{Attachment, Mail};
use std::collections::HashSet;
use std::path::PathBuf;

/// The most attachments `attachment list` gives of a message.
pub const MAX_LISTED_ATTACHMENTS: usize = 1024;
/// The longest type given (`application/pdf`), in characters.
const MAX_MIME: usize = 255;
/// The highest attachment number: one of the leaves the listing counts
/// (`sync::mime::MAX_LEAVES`).
pub const MAX_PART: usize = crate::sync::mime::MAX_LEAVES - 1;

fn internal(e: anyhow::Error) -> Reply {
    Reply::failed(Failure::Internal, format!("{e:#}"))
}

/// The rules for paths programs name where `store` is: this computer's
/// (`Rules::here`), the store's own folders, and the folders the person
/// lets programs use though their path is hidden
/// (`AutomationSettings::allowed_folders`).
pub fn path_rules(store: &Store) -> Rules {
    let mut rules = Rules::here()
        .protecting(&store.path)
        .protecting(&store.cache_path);
    for dir in AutomationSettings::load(store).allowed_folders {
        rules = rules.allowing(&dir);
    }
    rules
}

/// The reply that says why a path was refused: `not_a_file`,
/// `file_exists` and `too_large` where those are why (`not_a_file` only
/// for a file to attach), otherwise `path_refused` with the reason.
fn refusal(refused: Refused, attaching: bool) -> Reply {
    match refused.reason {
        Reason::NotAFile if attaching => Reply::failed(Failure::NotAFile, refused.path),
        Reason::Exists => Reply::failed(Failure::FileExists, refused.path),
        Reason::TooLarge => Reply::failed(Failure::TooLarge, refused.path),
        _ => Reply::failed(Failure::PathRefused, refused.detail()),
    }
}

/// `paths`, the files a new message from a program attaches, if `rules`
/// let it attach every one (`Rules::open_attachable`: each opened as it
/// would be read) and they hold at most `MAX_ATTACH_TOTAL` bytes
/// together: each where it is (the folders' links followed), once.
pub fn attachable_files(rules: &Rules, paths: Vec<PathBuf>) -> Result<Vec<PathBuf>, Reply> {
    Ok(opened_files(rules, paths)?
        .into_iter()
        .map(|(_, found)| found.path)
        .collect())
}

/// `attachable_files`, each file open as it was checked.
pub fn opened_files(
    rules: &Rules,
    paths: Vec<PathBuf>,
) -> Result<Vec<(crate::sys::fs::File, files::Attachable)>, Reply> {
    let mut seen = HashSet::new();
    let mut opened = Vec::with_capacity(paths.len());
    let mut total: u64 = 0;
    for path in paths {
        let (file, found) = rules.open_attachable(&path).map_err(|r| refusal(r, true))?;
        if seen.insert(found.path.clone()) {
            total = total.saturating_add(found.size);
            if total > MAX_ATTACH_TOTAL {
                return Err(Reply::failed(Failure::TooLarge, "attachments"));
            }
            opened.push((file, found));
        }
    }
    Ok(opened)
}

/// Whether what `m` holds is kept only in memory: as `message_get` tells
/// (`reading::kept_only_in_memory`, the start of its source read) where
/// `probe`, else as listed alone (`kept_in_memory`), for a caller that
/// reads the whole source next and looks at it there.
fn kept(store: &Store, m: &Mail, probe: bool) -> Result<bool, Reply> {
    let accounts = store.accounts().map_err(internal)?;
    let zero_access = zero_access_accounts(&accounts);
    Ok(if probe {
        kept_only_in_memory(store, m, &zero_access)
    } else {
        kept_in_memory(store, m, &zero_access, false)
    })
}

/// An attachment as listed (`AttachmentInfo`): its name and type one line
/// each, without invisible characters, cut short.
fn info(a: &Attachment, status: AttachmentStatus) -> AttachmentInfo {
    AttachmentInfo {
        part: a.part,
        name: header(&a.name)
            .0
            .chars()
            .take(MAX_ATTACHMENT_NAME)
            .collect(),
        file_name: files::saved_name(&a.name),
        mime: header(&a.mime).0.chars().take(MAX_MIME).collect(),
        size: a.size as u64,
        status,
    }
}

/// Message `asked.id`'s attachments, each with whether it can be saved
/// now: from what the store lists, nothing fetched.
pub fn attachment_list(
    store: &Store,
    gate: &Gate,
    asked: &AttachmentListRequest,
) -> Result<Reply, Reply> {
    reading_allowed(store, gate)?;
    let m = visible_message(store, gate, &asked.id)?;
    let all = m.attachments();
    // Looked at only where there's something to list.
    let status = if all.is_empty() {
        AttachmentStatus::Ok
    } else if kept(store, &m, true)? {
        AttachmentStatus::KeptInMemory
    } else if !store.has_raw(&m.id).map_err(internal)? {
        AttachmentStatus::NotDownloaded
    } else {
        AttachmentStatus::Ok
    };
    Ok(Reply::Attachments {
        id: m.id.clone(),
        attachments: all
            .iter()
            .take(MAX_LISTED_ATTACHMENTS)
            .map(|a| info(a, status))
            .collect(),
        total: all.len(),
        untrusted_content: true,
    })
}

/// What saving an attachment would do, checked: the message, its
/// attachment, the most it may hold and where it goes.
pub struct Prepared {
    m: Mail,
    attachment: Attachment,
    most: u64,
    destination: Destination,
    rules: Rules,
}

/// Checks `asked` as saving it would, without reading the whole source:
/// the gate, the message and its attachment, that it can be saved from
/// what's here at its listed size, and where it would go. `probe`: the
/// start of the source is read to tell whether it's encrypted (a dry run;
/// saving reads it whole and looks there instead).
pub fn prepare_save(
    store: &Store,
    gate: &Gate,
    asked: &AttachmentSaveRequest,
    probe: bool,
) -> Result<Prepared, Reply> {
    reading_allowed(store, gate)?;
    let m = visible_message(store, gate, &asked.id)?;
    let attachment = m
        .attachments()
        .iter()
        .find(|a| a.part == asked.part)
        .cloned()
        .ok_or_else(|| Reply::failed(Failure::NoSuchAttachment, asked.part.to_string()))?;
    if kept(store, &m, probe)? {
        return Err(Reply::failed(Failure::KeptInMemory, ""));
    }
    let most = asked
        .max_bytes
        .unwrap_or(MAX_SAVE_BYTES)
        .clamp(1, MAX_SAVE_BYTES);
    let named = || clean(&files::saved_name(&attachment.name));
    if attachment.size as u64 > most {
        return Err(Reply::failed(Failure::TooLarge, named()));
    }
    if !store.has_raw(&m.id).map_err(internal)? {
        return Err(Reply::failed(Failure::NotDownloaded, named()));
    }
    let rules = path_rules(store);
    let destination = rules
        .destination(&asked.out, &attachment.name, asked.overwrite)
        .map_err(|r| refusal(r, false))?;
    Ok(Prepared {
        m,
        attachment,
        most,
        destination,
        rules,
    })
}

/// Saves message `asked.id`'s attachment `asked.part` as `asked.out` (or
/// in it), from the message's saved source.
pub fn attachment_save(
    store: &Store,
    gate: &Gate,
    asked: &AttachmentSaveRequest,
) -> Result<Reply, Reply> {
    let Prepared {
        m,
        attachment,
        most,
        destination,
        rules,
    } = prepare_save(store, gate, asked, false)?;
    let named = || clean(&files::saved_name(&attachment.name));
    let bytes = {
        let raw = store
            .raw(&m.id)
            .map_err(internal)?
            .ok_or_else(|| Reply::failed(Failure::NotDownloaded, named()))?;
        // As listed, it may not have looked encrypted; its whole source
        // decides.
        if crate::manage::crypto::is_encrypted(&raw) {
            return Err(Reply::failed(Failure::KeptInMemory, ""));
        }
        match files::saved_part(&raw, attachment.part, &attachment.name, &attachment.mime) {
            Ok(Ok(bytes)) => bytes,
            Ok(Err(_)) => {
                return Err(Reply::failed(
                    Failure::NoSuchAttachment,
                    attachment.part.to_string(),
                ));
            }
            Err(e) => return Err(internal(e)),
        }
    };
    if bytes.len() as u64 > most {
        return Err(Reply::failed(Failure::TooLarge, named()));
    }
    // Looked at again just before writing: the folder may have changed
    // while the source was read.
    let again = rules
        .destination(&asked.out, &attachment.name, asked.overwrite)
        .map_err(|r| refusal(r, false))?;
    if again != destination {
        return Err(Reply::failed(
            Failure::PathRefused,
            format!("changed: {}", clean(&asked.out.display().to_string())),
        ));
    }
    let written = files::write(&destination, &bytes).map_err(|e| {
        let shown = clean(&destination.path.display().to_string());
        match e.kind() {
            std::io::ErrorKind::AlreadyExists => Reply::failed(Failure::FileExists, shown),
            _ => Reply::failed(Failure::Internal, format!("{shown}: {e}")),
        }
    })?;
    Ok(Reply::AttachmentSaved {
        saved: Box::new(SavedAttachment {
            id: m.id.clone(),
            part: attachment.part,
            name: info(&attachment, AttachmentStatus::Ok).name,
            mime: info(&attachment, AttachmentStatus::Ok).mime,
            path: clean(&destination.path.display().to_string()),
            size: written.size,
            sha256: written.sha256,
            replaced: destination.replaces,
        }),
    })
}

#[cfg(test)]
#[path = "attachments_tests.rs"]
mod tests;
