//! Mail kept as one file per message by other apps, read for imports:
//! Maildir folders (mutt, offlineimap, mbsync, Dovecot, Thunderbird's
//! Maildir storage, and Picacho's own, `maildir`) and Apple Mail's `.emlx`
//! files.
//!
//! Each reader hands its messages one at a time, oldest file first where
//! the order is known, each read and let go before the next, and a file
//! larger than an import may be is left out unread (`None`).
use super::archive::{MboxMessage, MboxStatus};
use anyhow::Result;
use std::path::{Path, PathBuf};

/// How deep a mailbox folder is looked into for its messages (Apple Mail
/// nests them a few numbered folders down).
const MAX_DEPTH: usize = 12;
/// The most files one folder's walk reads.
const MAX_FILES: usize = 500_000;

/// Whether `dir` is a Maildir: it has `cur` and `new` folders.
pub fn is_maildir(dir: &Path) -> bool {
    dir.join("cur").is_dir() && dir.join("new").is_dir()
}

/// A Maildir message's marks, from its file name's `:2,` info (`!2,` on
/// Windows' file systems, which refuse `:`): S seen, R replied, F flagged,
/// T trashed, D draft. A message in `new` hasn't been seen.
pub fn maildir_status(name: &str, in_new: bool) -> MboxStatus {
    let flags = name
        .rsplit_once(":2,")
        .or_else(|| name.rsplit_once("!2,"))
        .map(|(_, f)| f)
        .unwrap_or("");
    // Lower-case letters are other apps' keywords.
    let has = |c: char| flags.contains(c);
    MboxStatus {
        known: true,
        read: has('S') && !in_new,
        answered: has('R'),
        flagged: has('F'),
        deleted: has('T'),
        draft: has('D'),
    }
}

/// Each message of the Maildir `dir` (`cur`, then `new`), oldest first by
/// the time its name begins with. Returns how many were left out for their
/// size (handed as `None` too).
pub fn read_maildir(
    dir: &Path,
    limit: usize,
    add: &mut dyn FnMut(Option<MboxMessage>) -> Result<()>,
) -> Result<usize> {
    let mut files: Vec<(u64, String, PathBuf, bool)> = Vec::new();
    for (sub, new) in [("cur", false), ("new", true)] {
        let Ok(entries) = crate::sys::fs::read_dir(dir.join(sub)) else {
            continue;
        };
        for entry in entries.flatten() {
            if files.len() >= MAX_FILES {
                break;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') || !entry.file_type().is_ok_and(|t| t.is_file()) {
                continue;
            }
            let time = name
                .split('.')
                .next()
                .and_then(|t| t.parse::<u64>().ok())
                .unwrap_or(u64::MAX);
            files.push((time, name, entry.path(), new));
        }
    }
    files.sort();
    let mut too_large = 0;
    for (_, name, path, new) in files {
        let size = crate::sys::fs::metadata(&path)
            .map(|m| m.len())
            .unwrap_or(0);
        if size > limit as u64 {
            too_large += 1;
            add(None)?;
            continue;
        }
        let Ok(raw) = crate::sys::fs::read(&path) else {
            add(None)?;
            continue;
        };
        add(Some(MboxMessage {
            raw: super::archive::into_crlf(raw),
            received: None,
            status: Some(maildir_status(&name, new)),
        }))?;
    }
    Ok(too_large)
}

/// Whether `bytes` look like an `.emlx` file: a line with the message's
/// length in bytes, then the message.
pub fn is_emlx(bytes: &[u8]) -> bool {
    let line = bytes.iter().take(24).position(|&b| b == b'\n');
    line.is_some_and(|end| {
        let digits = bytes[..end].trim_ascii();
        !digits.is_empty() && digits.iter().all(u8::is_ascii_digit)
    })
}

/// An `.emlx` file's message and marks: the message (as long as its first
/// line says), then a property list whose `flags` integer keeps them (bit
/// 0 read, 1 deleted, 2 answered, 4 flagged, 6 draft).
pub fn parse_emlx(bytes: &[u8]) -> Option<(Vec<u8>, MboxStatus)> {
    let end = bytes.iter().take(24).position(|&b| b == b'\n')?;
    let length: usize = std::str::from_utf8(bytes[..end].trim_ascii())
        .ok()?
        .parse()
        .ok()?;
    let start = end + 1;
    let stop = start.checked_add(length)?;
    let message = bytes.get(start..stop)?.to_vec();
    let plist = String::from_utf8_lossy(&bytes[stop..]);
    let flags = plist_integer(&plist, "flags").unwrap_or(0);
    let status = MboxStatus {
        known: true,
        read: flags & 1 != 0,
        deleted: flags & (1 << 1) != 0,
        answered: flags & (1 << 2) != 0,
        flagged: flags & (1 << 4) != 0,
        draft: flags & (1 << 6) != 0,
    };
    Some((message, status))
}

/// The integer under `key` in an XML property list's top dictionary.
fn plist_integer(plist: &str, key: &str) -> Option<u64> {
    let at = plist.find(&format!("<key>{key}</key>"))?;
    let rest = &plist[at..];
    let open = rest.find("<integer>")? + "<integer>".len();
    let close = rest[open..].find("</integer>")? + open;
    // The integer belongs to this key: nothing but space between them.
    let between = &rest[format!("<key>{key}</key>").len()..open - "<integer>".len()];
    if !between.trim().is_empty() {
        return None;
    }
    rest[open..close].trim().parse().ok()
}

/// Each `.emlx` message under the Apple Mail mailbox folder `dir` (its
/// `Messages` folders, however deep), in the order of their numbers (the
/// order Mail received them). Returns how many were left out for their
/// size.
pub fn read_emlx_folder(
    dir: &Path,
    limit: usize,
    add: &mut dyn FnMut(Option<MboxMessage>) -> Result<()>,
) -> Result<usize> {
    let mut files = Vec::new();
    emlx_files(dir, 0, &mut files);
    files.sort_by_key(|p| {
        let stem = p
            .file_name()
            .and_then(|n| n.to_str())
            .and_then(|n| n.split('.').next())
            .and_then(|n| n.parse::<u64>().ok())
            .unwrap_or(u64::MAX);
        (stem, p.clone())
    });
    let mut too_large = 0;
    for path in files {
        let size = crate::sys::fs::metadata(&path)
            .map(|m| m.len())
            .unwrap_or(0);
        if size > limit as u64 + 64 * 1024 {
            too_large += 1;
            add(None)?;
            continue;
        }
        match crate::sys::fs::read(&path)
            .ok()
            .and_then(|b| parse_emlx(&b))
        {
            Some((raw, status)) if raw.len() <= limit => add(Some(MboxMessage {
                raw: super::archive::into_crlf(raw),
                received: None,
                status: Some(status),
            }))?,
            _ => add(None)?,
        }
    }
    Ok(too_large)
}

/// The `.emlx` files under `dir`, but not inside mailboxes nested in it
/// (other `.mbox` folders, which are mailboxes of their own).
fn emlx_files(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    if depth > MAX_DEPTH || out.len() >= MAX_FILES {
        return;
    }
    let Ok(entries) = crate::sys::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_symlink() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_lowercase();
        if kind.is_dir() {
            if name.ends_with(".mbox") {
                continue;
            }
            emlx_files(&path, depth + 1, out);
        } else if name.ends_with(".emlx") {
            out.push(path);
        }
    }
}

/// Counts the messages a mailbox source holds without reading them, for
/// showing before an import: a Maildir's files, or Apple Mail's `.emlx`.
pub fn count_messages(dir: &Path) -> usize {
    if is_maildir(dir) {
        ["cur", "new"]
            .iter()
            .filter_map(|s| crate::sys::fs::read_dir(dir.join(s)).ok())
            .map(|e| e.flatten().count())
            .sum()
    } else {
        let mut files = Vec::new();
        emlx_files(dir, 0, &mut files);
        files.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maildir_names_give_marks() {
        let s = maildir_status("1700000000.M1P2.host:2,FRS", false);
        assert!(s.known && s.read && s.answered && s.flagged && !s.deleted && !s.draft);
        let n = maildir_status("1700000000.M1P2.host:2,S", true);
        assert!(!n.read, "a message in new hasn't been seen");
        let w = maildir_status("1700000000.M1P2.host!2,DT", false);
        assert!(w.draft && w.deleted && !w.read);
        let none = maildir_status("1700000000.M1P2.host", false);
        assert!(!none.read && none.known);
    }

    #[test]
    fn a_maildir_is_read_oldest_first_with_its_marks() -> Result<()> {
        let dir = crate::sys::temp_dir().join(format!("picacho-maildir-{}", uuid::Uuid::new_v4()));
        for sub in ["cur", "new", "tmp"] {
            crate::sys::fs::create_dir_all(dir.join(sub))?;
        }
        crate::sys::fs::write(
            dir.join("cur/1700000002.b.host:2,S"),
            "Subject: second\n\nB\n",
        )?;
        crate::sys::fs::write(
            dir.join("cur/1700000001.a.host:2,F"),
            "Subject: first\n\nA\n",
        )?;
        crate::sys::fs::write(dir.join("new/1700000003.c.host"), "Subject: third\n\nC\n")?;
        crate::sys::fs::write(dir.join("cur/1700000004.d.host:2,"), vec![b'x'; 200])?;
        crate::sys::fs::write(dir.join("tmp/1700000005.e.host"), "Subject: not yet\n\n")?;
        assert!(is_maildir(&dir));
        assert_eq!(count_messages(&dir), 4);
        let mut got = Vec::new();
        let left_out = read_maildir(&dir, 100, &mut |m| {
            got.push(m);
            Ok(())
        })?;
        assert_eq!(left_out, 1);
        let found: Vec<_> = got.into_iter().flatten().collect();
        assert_eq!(found.len(), 3);
        assert!(found[0].raw.starts_with(b"Subject: first\r\n"));
        assert!(found[0].status.unwrap().flagged);
        assert!(found[1].status.unwrap().read);
        assert!(!found[2].status.unwrap().read);
        let _ = crate::sys::fs::remove_dir_all(dir);
        Ok(())
    }

    #[test]
    fn emlx_files_give_their_message_and_flags() -> Result<()> {
        let message = b"Subject: hi\nFrom: a@example.com\n\nHello\n";
        let mut file = format!("{}\n", message.len()).into_bytes();
        file.extend_from_slice(message);
        file.extend_from_slice(
            b"<?xml version=\"1.0\"?><plist><dict><key>date-sent</key><real>1.0</real>\
              <key>flags</key>\n<integer>17</integer></dict></plist>",
        );
        assert!(is_emlx(&file));
        let (raw, status) = parse_emlx(&file).unwrap();
        assert_eq!(raw, message);
        assert!(status.read && status.flagged && !status.answered);
        // A length past the end, or no length: not one.
        assert!(parse_emlx(b"9999\nshort").is_none());
        assert!(!is_emlx(b"Subject: x\n\n"));

        let dir = crate::sys::temp_dir().join(format!("picacho-emlx-{}", uuid::Uuid::new_v4()));
        let messages = dir.join("Inbox.mbox/ABC/Data/1/Messages");
        crate::sys::fs::create_dir_all(&messages)?;
        crate::sys::fs::write(messages.join("12.emlx"), &file)?;
        crate::sys::fs::write(messages.join("3.emlx"), &file)?;
        crate::sys::fs::create_dir_all(dir.join("Inbox.mbox/Sub.mbox/Messages"))?;
        crate::sys::fs::write(dir.join("Inbox.mbox/Sub.mbox/Messages/1.emlx"), &file)?;
        let mut got = 0;
        read_emlx_folder(&dir.join("Inbox.mbox"), 1 << 20, &mut |m| {
            assert!(m.is_some());
            got += 1;
            Ok(())
        })?;
        assert_eq!(got, 2, "the nested mailbox is a mailbox of its own");
        let _ = crate::sys::fs::remove_dir_all(dir);
        Ok(())
    }
}
