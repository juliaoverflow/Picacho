//! Files sent with a reply to a password-protected message (Proton's and
//! Tuta's pages for outside recipients), read from where the person picked
//! them, as the reply goes.
use super::*;
use crate::sync::mime::{MAX_REPLY_FILE_BYTES, MAX_REPLY_FILES, ReplyFile};
use std::io::Read;

/// Reads the files picked for a reply, each named as it is (made safe) and
/// typed by its extension. Refused past `MAX_REPLY_FILES`, past
/// `MAX_REPLY_FILE_BYTES` together (checked before reading and while
/// reading, so a file growing meanwhile can't take more), or for anything
/// that isn't a regular file.
pub fn read_reply_files(paths: &[std::path::PathBuf]) -> Result<Vec<ReplyFile>> {
    ensure!(
        paths.len() <= MAX_REPLY_FILES,
        t!("sync-reply-too-many-files", most = MAX_REPLY_FILES)
    );
    let too_large = || {
        anyhow::anyhow!(t!(
            "sync-reply-files-too-large",
            most = MAX_REPLY_FILE_BYTES / (1024 * 1024)
        ))
    };
    let mut left = MAX_REPLY_FILE_BYTES;
    let mut out = Vec::with_capacity(paths.len());
    for path in paths {
        let file = crate::sys::fs::File::open(path)
            .with_context(|| t!("manage-reply-file-unreadable", name = path.display()))?;
        let meta = file.metadata()?;
        ensure!(
            meta.is_file(),
            t!("manage-reply-file-unreadable", name = path.display())
        );
        if meta.len() > left as u64 {
            return Err(too_large());
        }
        let mut data = Vec::with_capacity(meta.len() as usize);
        file.take(left as u64 + 1).read_to_end(&mut data)?;
        left = left.checked_sub(data.len()).ok_or_else(too_large)?;
        let name = super::opened::safe_file_name(
            &path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default(),
        );
        let mime_type = new_mime_guess::from_path(&name)
            .first_or_octet_stream()
            .essence_str()
            .to_owned();
        out.push(ReplyFile {
            name,
            mime_type,
            data,
        });
    }
    Ok(out)
}

#[cfg(test)]
#[path = "reply_files_tests.rs"]
mod tests;
