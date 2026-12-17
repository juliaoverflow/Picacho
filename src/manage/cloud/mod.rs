//! The cloud storages large attachments are shared from beyond WebDAV and
//! the mail accounts' own (those are in `manage::outgoing`): S3-compatible
//! buckets (`s3`), Dropbox (`dropbox`) and a Mac's iCloud Drive
//! (`icloud`), and what they share: files read a piece at a time, answers
//! read up to a bound, and each message's folder.
use anyhow::Result;
use std::io::Read;
use std::path::Path;

pub mod dropbox;
pub mod icloud;
pub mod s3;
mod sigv4;

/// The most of a service's answer (JSON, XML) read: they are a few
/// kilobytes, and one that never ends isn't held in memory whole.
pub(crate) const ANSWER_LIMIT: u64 = 1024 * 1024;

/// A file being uploaded: what it holds, read as it is sent, and its size.
pub(crate) struct Upload {
    reader: Box<dyn Read + Send>,
    pub len: u64,
}

impl Upload {
    /// The attachment at `path`, opened (and unsealed) to be read.
    pub fn open(path: &Path) -> Result<Self> {
        let (reader, len) = crate::manage::sealed_files::reader(path)?;
        // Never more than was said: a file growing as it is sent would
        // send more than its length.
        Ok(Self {
            reader: Box::new(reader.take(len)),
            len,
        })
    }

    /// Up to `max` more bytes: fewer only at its end.
    pub fn chunk(&mut self, max: usize) -> std::io::Result<Vec<u8>> {
        let mut out = Vec::with_capacity(max.min(self.len as usize));
        (&mut self.reader).take(max as u64).read_to_end(&mut out)?;
        Ok(out)
    }

    /// The rest, as a request's body that is read as it is sent.
    pub fn body(self) -> reqwest::blocking::Body {
        reqwest::blocking::Body::sized(self.reader, self.len)
    }

    /// What's left, read into memory (at most `max` bytes are expected:
    /// more is an error, not a larger allocation).
    pub fn into_bytes(mut self, max: usize) -> std::io::Result<Vec<u8>> {
        let bytes = self.chunk(max)?;
        let mut more = [0u8; 1];
        if self.reader.read(&mut more)? > 0 {
            return Err(std::io::Error::other("file changed while being read"));
        }
        Ok(bytes)
    }

    #[cfg(test)]
    pub fn from_bytes(bytes: Vec<u8>) -> Self {
        let len = bytes.len() as u64;
        Self {
            reader: Box::new(std::io::Cursor::new(bytes)),
            len,
        }
    }
}

/// A service's answer as text, read up to `ANSWER_LIMIT`.
pub(crate) fn answer_text(response: reqwest::blocking::Response) -> Result<String> {
    Ok(crate::sync::public_net::bounded_text(
        response,
        ANSWER_LIMIT,
    )?)
}

/// A service's answer as JSON (`Null` where it isn't), read up to
/// `ANSWER_LIMIT`.
pub(crate) fn answer_json(response: reqwest::blocking::Response) -> serde_json::Value {
    answer_text(response)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

/// The folders a message's files go in: the storage's `folder` (Picacho
/// when none), its parts made safe, and in it one for today and this
/// message, so names never clash with other messages' files.
pub(crate) fn message_folder(folder: &str) -> Vec<String> {
    let mut segments = storage_folder(folder);
    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    segments.push(format!(
        "{today}-{}",
        &uuid::Uuid::new_v4().simple().to_string()[..8]
    ));
    segments
}

/// The folder scheduled backups go in (`backup_schedule`): the storage's
/// `folder` (Picacho when none), its parts made safe, and `Backups` in it.
pub(crate) fn backup_folder(folder: &str) -> Vec<String> {
    let mut segments = storage_folder(folder);
    segments.push("Backups".into());
    segments
}

/// The storage's `folder`, its parts made safe; Picacho when none.
pub(crate) fn storage_folder(folder: &str) -> Vec<String> {
    let mut segments: Vec<String> = folder
        .split(['/', '\\'])
        .map(|s| {
            s.chars()
                .filter(|c| !c.is_control())
                .collect::<String>()
                .trim()
                .to_owned()
        })
        .filter(|s| !s.is_empty() && s != "." && s != "..")
        .take(16)
        .collect();
    if segments.is_empty() {
        segments.push("Picacho".into());
    }
    segments
}

/// A `Content-Disposition` that downloads the file under `name`: an ASCII
/// name for old clients, and the whole one (RFC 6266, RFC 8187).
pub(crate) fn content_disposition(name: &str) -> String {
    let ascii: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_graphic() && c != '"' && c != '\\' || c == ' ' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let encoded = percent_encoding::utf8_percent_encode(name, ATTR_CHAR);
    format!("attachment; filename=\"{ascii}\"; filename*=UTF-8''{encoded}")
}

/// RFC 8187's attr-char: everything else in a value is percent-encoded.
const ATTR_CHAR: &percent_encoding::AsciiSet = &percent_encoding::NON_ALPHANUMERIC
    .remove(b'!')
    .remove(b'#')
    .remove(b'$')
    .remove(b'&')
    .remove(b'+')
    .remove(b'-')
    .remove(b'.')
    .remove(b'^')
    .remove(b'_')
    .remove(b'`')
    .remove(b'|')
    .remove(b'~');

/// The content type a file named `name` is served with.
pub(crate) fn content_type(name: &str) -> String {
    new_mime_guess::from_path(name)
        .first_raw()
        .unwrap_or("application/octet-stream")
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn message_folders_are_safe_and_their_own() {
        let f = message_folder(" Mail / ../Large\\x/./\u{7}");
        assert_eq!(&f[..3], ["Mail", "Large", "x"]);
        assert_eq!(f.len(), 4);
        assert_ne!(message_folder("")[1], message_folder("")[1]);
        assert_eq!(message_folder("")[0], "Picacho");
        assert_eq!(backup_folder(" Mail / ../x"), ["Mail", "x", "Backups"]);
        assert_eq!(backup_folder(""), ["Picacho", "Backups"]);
    }

    #[test]
    fn downloads_keep_their_names() {
        assert_eq!(
            content_disposition("Résumé \"v2\".pdf"),
            "attachment; filename=\"R_sum_ _v2_.pdf\"; filename*=UTF-8''R%C3%A9sum%C3%A9%20%22v2%22.pdf"
        );
        assert_eq!(content_type("a.PDF"), "application/pdf");
        assert_eq!(content_type("noext"), "application/octet-stream");
    }

    #[test]
    fn uploads_read_in_pieces_and_no_more_than_their_length() {
        let mut u = Upload::from_bytes(b"abcdefg".to_vec());
        assert_eq!(u.chunk(3).unwrap(), b"abc");
        assert_eq!(u.chunk(3).unwrap(), b"def");
        assert_eq!(u.chunk(3).unwrap(), b"g");
        assert!(u.chunk(3).unwrap().is_empty());
        assert!(Upload::from_bytes(b"abc".to_vec()).into_bytes(2).is_err());
        assert_eq!(
            Upload::from_bytes(b"ab".to_vec()).into_bytes(2).unwrap(),
            b"ab"
        );
    }
}
