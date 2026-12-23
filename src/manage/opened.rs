//! Where attachments open from. Another app needs a file to open, so an
//! attachment opens from the file it was saved as (Save…), while that file
//! is still what was saved; otherwise from Picacho's own copy in the
//! `attachments` folder beside its cache, written the first time the
//! attachment opens and opened again from there after, without being
//! downloaded or written again. Copies nobody opened for 30 days are
//! removed (`Backend::tidy_files`), as are a message's when it is deleted
//! for good from this computer's cache.
use super::*;
use sha2::Digest as _;
use std::path::{Path, PathBuf};

/// The preference remembering where attachments were saved.
const SAVED: &str = "saved_attachments";
/// Copies unopened this long are removed.
const KEEP: std::time::Duration = std::time::Duration::from_secs(30 * 86_400);
/// Copies of attachments of encrypted mail, unopened this long: decrypted,
/// they lie outside the (perhaps encrypted) database, readable on disk.
const KEEP_SEALED: std::time::Duration = std::time::Duration::from_secs(86_400);
/// Marks a copy's folder as one of encrypted mail (`KEEP_SEALED`).
const SEALED_MARK: &str = ".sealed";

/// A file an attachment was saved as, and what it held then.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct Saved {
    path: PathBuf,
    size: u64,
    sha256: String,
}

fn digest(bytes: &[u8]) -> String {
    sha2::Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// A file being written, hashed (SHA-256) as it is.
struct Hashing<'f> {
    file: std::io::BufWriter<&'f mut crate::sys::fs::File>,
    hasher: sha2::Sha256,
}
impl std::io::Write for Hashing<'_> {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        let n = self.file.write(bytes)?;
        self.hasher.update(&bytes[..n]);
        Ok(n)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.file.flush()
    }
}

/// A file an attachment was written to: its size and SHA-256 (hex).
pub struct Written {
    pub size: u64,
    pub sha256: String,
}

/// The key of message `id`'s attachment `part`.
fn key(id: &str, part: usize) -> String {
    format!("{id}#{part}")
}

impl Backend {
    /// The folder of Picacho's own copies of opened attachments.
    pub fn opened_attachments(&self) -> PathBuf {
        self.store.cache_path.join("attachments")
    }

    /// A file holding `m`'s attachment `part`, to hand to another app: the
    /// file it was saved as while that's unchanged, else Picacho's copy,
    /// written now if it isn't there yet.
    pub fn attachment_file(
        &self,
        a: &Account,
        m: &Mail,
        part: usize,
        name: &str,
    ) -> Result<PathBuf> {
        if let Some(saved) = self.saved_attachment(&m.id, part) {
            return Ok(saved);
        }
        let dir = self
            .opened_attachments()
            .join(&digest(key(&m.id, part).as_bytes())[..24]);
        let path = dir.join(safe_file_name(name));
        let expected = m
            .attachments()
            .iter()
            .find(|x| x.part == part)
            .map(|x| x.size as u64);
        if let Ok(meta) = crate::sys::fs::metadata(&path)
            && meta.is_file()
            && expected.is_none_or(|size| size == 0 || size == meta.len())
        {
            // Opened again: kept another 30 days from now.
            let _ = crate::sys::fs::File::options()
                .append(true)
                .open(&path)
                .and_then(|f| f.set_modified(web_time::SystemTime::now()));
            // A copy made before copies were marked is marked now.
            mark_from_internet(&path);
            return Ok(path);
        }
        self.copy_folder(m, &dir)?;
        // Written whole, then named, so a half-written copy is never opened.
        let partial = dir.join(format!(".{}.partial", uuid::Uuid::new_v4().simple()));
        self.attachment_to(a, m, part, &partial)?;
        crate::sys::fs::rename(&partial, &path)?;
        mark_from_internet(&path);
        Ok(path)
    }

    /// A file holding `content`, taken out of `m`'s attachment `part` and
    /// named `name` there, beside Picacho's copy of the attachment: kept
    /// and removed as that is.
    pub(in crate::manage) fn content_file(
        &self,
        m: &Mail,
        part: usize,
        name: &str,
        content: &[u8],
    ) -> Result<PathBuf> {
        let dir = self
            .opened_attachments()
            .join(&digest(key(&m.id, part).as_bytes())[..24]);
        self.copy_folder(m, &dir)?;
        let path = dir.join(safe_file_name(name));
        let partial = dir.join(format!(".{}.partial", uuid::Uuid::new_v4().simple()));
        crate::sys::fs::write(&partial, content)?;
        crate::sys::fs::rename(&partial, &path)?;
        mark_from_internet(&path);
        Ok(path)
    }

    /// Makes `dir`, where copies of `m`'s attachments go.
    fn copy_folder(&self, m: &Mail, dir: &Path) -> Result<()> {
        create_private_dir(dir)?;
        // Of encrypted mail: kept a day, not a month (`tidy_opened_attachments`).
        // So is every copy while the database is encrypted: a month of
        // plain copies beside it would undo what encrypting it keeps safe.
        let sealed = self.store.encrypted()
            || self
                .store
                .raw(&m.id)
                .ok()
                .flatten()
                .is_some_and(|raw| crate::manage::crypto::is_encrypted(&raw));
        if sealed {
            let _ = crate::sys::fs::write(dir.join(SEALED_MARK), b"");
        }
        Ok(())
    }

    /// `attachment_into` the new file `path`, removed again on a failure.
    pub fn attachment_to(
        &self,
        a: &Account,
        m: &Mail,
        part: usize,
        path: &Path,
    ) -> Result<Written> {
        let to = ChosenFile::now(path.to_path_buf());
        self.save_attachment(a, m, part, &to)
    }

    /// Saves `m`'s attachment `part` as the file chosen.
    pub fn save_attachment(
        &self,
        a: &Account,
        m: &Mail,
        part: usize,
        to: &ChosenFile,
    ) -> Result<Written> {
        let mut contents = |file: &mut crate::sys::fs::File| self.attachment_into(a, m, part, file);
        saving::save_as(to, &mut contents)
    }

    /// Writes `m`'s attachment `part` to `file`. One downloading apart from
    /// its message from an IMAP or JMAP server or Microsoft Graph goes to
    /// the file as it downloads and is never held whole in memory; others
    /// as `attachment` gives them.
    pub(crate) fn attachment_into(
        &self,
        a: &Account,
        m: &Mail,
        part: usize,
        file: &mut crate::sys::fs::File,
    ) -> Result<Written> {
        use std::io::Write as _;
        let mut out = Hashing {
            file: std::io::BufWriter::new(file),
            hasher: sha2::Sha256::new(),
        };
        let mut write = || -> Result<u64> {
            // Proton's come whole from its API, to be decrypted, and are
            // at most 25 MB, and files packed in a part come out of it: as
            // `attachment` gives them.
            if let Some(attachment) = m
                .attachments()
                .iter()
                .find(|x| x.part == part && !x.section.is_empty())
                && !crate::sync::mime::is_nested(part)
                && a.provider != Provider::Proton
                && !a.tuta()
                && !self.store.has_raw(&m.id)?
            {
                let lock = self.account_lock(&a.id);
                let _operation = lock.lock().unwrap();
                let attachment = attachment.clone();
                if a.provider == Provider::Jmap {
                    return self.jmap_attachment_into(a, &attachment, &mut out);
                }
                // Gmail's API, Graph and EWS, by the id each gave it.
                if a.native_api() || a.ews() {
                    return self.api_attachment_into(a, m, &attachment, &mut out);
                }
                return self.with_imap(a, |c| {
                    let (_, m) = &c.here(m)?;
                    self.fetch_attachment_into(c, m, &attachment, &mut out)
                });
            }
            // Downloaded whole: decoded as it's written, not held decoded.
            if self.store.has_raw(&m.id)? {
                return self.cached_attachment_into(a, m, part, &mut out);
            }
            let bytes = self.attachment(a, m, part)?;
            out.write_all(&bytes)?;
            Ok(bytes.len() as u64)
        };
        let size = write()?;
        out.flush()?;
        let sha256 = out
            .hasher
            .finalize()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        Ok(Written { size, sha256 })
    }

    /// Remembers that `m`'s attachment `part` was saved as `path`, holding
    /// what `written` says, so opening it opens that file.
    pub fn note_saved_attachment(&self, m: &Mail, part: usize, path: &Path, written: &Written) {
        let mut saved = self.saved_attachments();
        saved.insert(
            key(&m.id, part),
            Saved {
                path: path.to_path_buf(),
                size: written.size,
                sha256: written.sha256.clone(),
            },
        );
        // Only the latest few hundred are remembered.
        while saved.len() > 500 {
            let Some(first) = saved.keys().next().cloned() else {
                break;
            };
            saved.remove(&first);
        }
        if let Ok(json) = serde_json::to_string(&saved) {
            let _ = self.store.set_preference(SAVED, &json);
        }
    }

    fn saved_attachments(&self) -> std::collections::BTreeMap<String, Saved> {
        self.store
            .preference(SAVED)
            .and_then(|json| serde_json::from_str(&json).ok())
            .unwrap_or_default()
    }

    /// Forgets where message `id`'s attachments were saved: once it's
    /// rewritten, their numbers are other files'.
    pub(super) fn forget_saved_attachments(&self, id: &str) {
        let mut saved = self.saved_attachments();
        let before = saved.len();
        let own = key(id, 0);
        let own = own.trim_end_matches('0');
        saved.retain(|k, _| {
            !k.strip_prefix(own)
                .is_some_and(|part| part.bytes().all(|b| b.is_ascii_digit()))
        });
        if saved.len() < before
            && let Ok(json) = serde_json::to_string(&saved)
        {
            let _ = self.store.set_preference(SAVED, &json);
        }
    }

    /// The file `id`'s attachment `part` was saved as, while it still holds
    /// what was saved.
    fn saved_attachment(&self, id: &str, part: usize) -> Option<PathBuf> {
        let saved = self.saved_attachments().remove(&key(id, part))?;
        let meta = crate::sys::fs::metadata(&saved.path).ok()?;
        if !meta.is_file() || meta.len() != saved.size {
            return None;
        }
        // Hashed as it's read, not read whole first (it may be large).
        let mut hasher = sha2::Sha256::new();
        let mut file = crate::sys::fs::File::open(&saved.path).ok()?;
        let mut buffer = vec![0u8; 256 * 1024];
        loop {
            use std::io::Read as _;
            let n = file.read(&mut buffer).ok()?;
            if n == 0 {
                break;
            }
            hasher.update(&buffer[..n]);
        }
        let hash: String = hasher
            .finalize()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        (hash == saved.sha256).then_some(saved.path)
    }

    /// Removes Picacho's copies of opened attachments for `mails` (when
    /// deleted for good from this computer's cache).
    pub(super) fn remove_opened_attachments(&self, mails: &[Mail]) {
        for m in mails {
            for a in m.attachments() {
                let dir = self
                    .opened_attachments()
                    .join(&digest(key(&m.id, a.part).as_bytes())[..24]);
                let _ = crate::sys::fs::remove_dir_all(dir);
            }
        }
    }

    /// Removes every copy of an opened attachment (they're written again
    /// when opened): once the database is encrypted, decrypted copies of
    /// attachments outside it would still lie readable on disk.
    pub fn forget_opened_attachments(&self) {
        let _ = crate::sys::fs::remove_dir_all(self.opened_attachments());
    }

    /// Removes copies of opened attachments nobody opened for 30 days (of
    /// encrypted mail, for a day).
    pub(super) fn tidy_opened_attachments(&self) {
        let Ok(dirs) = crate::sys::fs::read_dir(self.opened_attachments()) else {
            return;
        };
        for dir in dirs.flatten() {
            let path = dir.path();
            let keep = if path.join(SEALED_MARK).exists() {
                KEEP_SEALED
            } else {
                KEEP
            };
            large::remove_older_than(&path, keep, |file| {
                file.file_name() != Some(std::ffi::OsStr::new(SEALED_MARK))
            });
            // Only the mark left: the folder goes too.
            if crate::sys::fs::read_dir(&path)
                .is_ok_and(|mut d| d.all(|e| e.is_ok_and(|e| e.file_name() == SEALED_MARK)))
            {
                let _ = crate::sys::fs::remove_file(path.join(SEALED_MARK));
            }
            // Empty now: gone too.
            let _ = crate::sys::fs::remove_dir(&path);
        }
    }
}

/// An attachment's name (a sender's choice) made safe to suggest for a
/// file: no folders (`/` or `\\`, on every system), no control or
/// direction-changing characters (U+202E shows "doc\u{202E}fdp.exe" as
/// "docexe.pdf"), and not hidden by a leading dot.
pub fn safe_file_name(name: &str) -> String {
    let base = name.rsplit(['/', '\\']).next().unwrap_or_default();
    let cleaned: String = base
        .chars()
        .filter(|c| {
            !c.is_control()
                && !matches!(c, '\u{200E}' | '\u{200F}' | '\u{061C}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
        })
        .map(|c| if matches!(c, ':' | '*' | '?' | '"' | '<' | '>' | '|') { '_' } else { c })
        .collect();
    // Not ending in dots or spaces either: Windows drops them, so
    // "invoice.exe." would be saved, and run, as "invoice.exe".
    let cleaned = cleaned
        .trim()
        .trim_start_matches('.')
        .trim_end_matches(['.', ' '])
        .trim();
    if cleaned.is_empty() {
        return "attachment".into();
    }
    // Nor a Windows device name, with any extension ("CON", "nul.txt",
    // "COM1.png"): writing to one writes to the device, not a file.
    let stem = cleaned
        .split('.')
        .next()
        .unwrap_or_default()
        .trim_end()
        .to_ascii_uppercase();
    let device = matches!(
        stem.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || (stem.chars().count() == 4
        && (stem.starts_with("COM") || stem.starts_with("LPT"))
        && matches!(stem.chars().nth(3), Some('0'..='9' | '¹' | '²' | '³')));
    if device {
        format!("_{cleaned}")
    } else {
        cleaned.to_owned()
    }
}

/// Marks `path` (an attachment written from an email) as having come from
/// the internet, as browsers mark their downloads: Windows' Zone.Identifier
/// stream (Mark of the Web, which SmartScreen and Office's Protected View
/// go by) and macOS's quarantine attribute (which Gatekeeper goes by).
/// Unmarked, a program or script attached to an email ran without either
/// asking. Best effort: a disk without streams or attributes keeps none.
pub fn mark_from_internet(path: &Path) {
    #[cfg(windows)]
    {
        let mut stream = path.as_os_str().to_owned();
        stream.push(":Zone.Identifier");
        let _ = crate::sys::fs::write(PathBuf::from(stream), "[ZoneTransfer]\r\nZoneId=3\r\n");
    }
    #[cfg(target_os = "macos")]
    {
        use std::os::unix::ffi::OsStrExt as _;
        unsafe extern "C" {
            fn setxattr(
                path: *const std::ffi::c_char,
                name: *const std::ffi::c_char,
                value: *const std::ffi::c_void,
                size: usize,
                position: u32,
                options: std::ffi::c_int,
            ) -> std::ffi::c_int;
        }
        let Ok(c_path) = std::ffi::CString::new(path.as_os_str().as_bytes()) else {
            return;
        };
        let now = web_time::SystemTime::now()
            .duration_since(web_time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        // Flags (downloaded, not yet approved), time, the app that wrote it.
        let value = format!("0081;{now:08x};Picacho;");
        // SAFETY: both strings are NUL-terminated and `value` outlives the
        // call, which reads `value.len()` bytes of it.
        unsafe {
            setxattr(
                c_path.as_ptr(),
                c"com.apple.quarantine".as_ptr(),
                value.as_ptr().cast(),
                value.len(),
                0,
                0,
            );
        }
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    let _ = path;
}

/// Whether a file named `name` is a program, script, shortcut or disk image
/// that opening would run (or mount) rather than show: such an attachment is
/// shown in its folder instead of opened with one click.
pub fn runs_code(name: &str) -> bool {
    const KINDS: &[&str] = &[
        // Windows: programs, installers, scripts, shortcuts, disk images.
        "exe",
        "com",
        "scr",
        "pif",
        "bat",
        "cmd",
        "msi",
        "msp",
        "mst",
        "msix",
        "msixbundle",
        "appx",
        "appxbundle",
        "appinstaller",
        "application",
        "lnk",
        "url",
        "hta",
        "js",
        "jse",
        "vbs",
        "vbe",
        "wsf",
        "wsh",
        "ws",
        "wsc",
        "ps1",
        "psm1",
        "psd1",
        "ps1xml",
        "reg",
        "cpl",
        "inf",
        "scf",
        "chm",
        "jar",
        "jnlp",
        "gadget",
        "iso",
        "img",
        "vhd",
        "vhdx",
        "settingcontent-ms",
        "library-ms",
        "search-ms",
        "xll",
        "xbap",
        "msc",
        "diagcab",
        // macOS.
        "app",
        "command",
        "tool",
        "terminal",
        "pkg",
        "mpkg",
        "workflow",
        "scpt",
        "applescript",
        "fileloc",
        "inetloc",
        "webloc",
        "dmg",
        "sparseimage",
        "sparsebundle",
        // Linux and other Unix.
        "desktop",
        "sh",
        "bash",
        "zsh",
        "csh",
        "run",
        "bin",
        "appimage",
        "deb",
        "rpm",
        "flatpakref",
        "flatpak",
        "snap",
        // Android.
        "apk",
        "apks",
        "xapk",
    ];
    let name = name.trim_end_matches(['.', ' ']);
    name.rsplit_once('.')
        .is_some_and(|(_, ext)| KINDS.iter().any(|k| ext.eq_ignore_ascii_case(k)))
}

/// A folder readable by you alone, where the system allows.
fn create_private_dir(dir: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt as _;
        crate::sys::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(dir)
    }
    #[cfg(not(unix))]
    crate::sys::fs::create_dir_all(dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Programs and scripts are told by their last extension, whatever its
    /// case and however Windows would trim it; documents aren't.
    #[test]
    fn programs_are_told_from_documents() {
        for name in [
            "invoice.exe",
            "INVOICE.EXE",
            "a.pdf.lnk",
            "x.js",
            "run.command",
            "y.exe. ",
            "z.desktop",
        ] {
            assert!(runs_code(name), "{name}");
        }
        for name in [
            "report.pdf",
            "photo.jpg",
            "notes.txt",
            "exe",
            "archive.zip",
            "sheet.xlsx",
        ] {
            assert!(!runs_code(name), "{name}");
        }
        assert_eq!(safe_file_name("invoice.exe. . "), "invoice.exe");
    }

    /// A name from mail is a file in the folder it's saved to: no path out
    /// of it, no Windows stream, no device.
    #[test]
    fn file_names_stay_in_their_folder() {
        assert_eq!(safe_file_name("..\\..\\Startup\\run.bat"), "run.bat");
        assert_eq!(safe_file_name("../../.bashrc"), "bashrc");
        assert_eq!(
            safe_file_name("x.txt:Zone.Identifier"),
            "x.txt_Zone.Identifier"
        );
        assert_eq!(safe_file_name("CON"), "_CON");
        assert_eq!(safe_file_name("nul.txt"), "_nul.txt");
        assert_eq!(safe_file_name("com1.png"), "_com1.png");
        assert_eq!(safe_file_name("console.txt"), "console.txt");
        assert_eq!(safe_file_name(".."), "attachment");
        assert_eq!(
            crate::manage::backend::picture_extension("image/..\\..\\x"),
            "x"
        );
        assert_eq!(
            crate::manage::backend::picture_extension("image/svg+xml"),
            "svg"
        );
        assert_eq!(crate::manage::backend::picture_extension("image/"), "png");
    }

    /// BinHex and AppleDouble (`sync::mime::mac`): one attachment, the file
    /// itself under its own name, opened, saved, forwarded and detached.
    #[test]
    fn mac_files_open_save_and_forward_as_what_they_hold() -> Result<()> {
        let path = crate::sys::temp_dir().join(format!("picacho-mac-{}", uuid::Uuid::new_v4()));
        let b = Backend::new(Arc::new(crate::manage::store::Store::open(&path)?));
        let a = Account::new(Provider::Pop3);
        let raw = [
            b"From: a@example.org\r\nSubject: Files\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=b\r\n\r\n--b\r\nContent-Type: text/plain\r\n\r\nSee attached\r\n--b\r\nContent-Type: application/mac-binhex40; name=hello.hqx\r\n\r\n".as_slice(),
            include_bytes!("../../tests/fixtures/mac/hello.hqx"),
            b"\r\n--b\r\nContent-Type: multipart/appledouble; boundary=m\r\n\r\n--m\r\nContent-Type: application/applefile; name=notes.csv\r\nContent-Transfer-Encoding: base64\r\n\r\nAAUWBwACAAAAAAAAAAAAAAAAAAAAAAAAAAEAAAACAAAAJgAAAANyZXM=\r\n--m\r\nContent-Type: text/csv; name=notes.csv\r\n\r\na,b\r\n--m--\r\n--b--\r\n",
        ]
        .concat();
        let id = format!("{}:pop:1", a.id);
        let m = parse_message(&raw, &a, &id, Folder::Inbox, "", 0)?;
        b.store.save_messages(std::slice::from_ref(&m))?;
        b.store.save_raw(&id, &raw)?;
        let names: Vec<_> = m.attachments().iter().map(|x| x.name.as_str()).collect();
        assert_eq!(names, ["h\u{e9}llo.txt", "notes.csv"]);
        let hello = &m.attachments()[0];
        let opened = b.attachment_file(&a, &m, hello.part, &hello.name)?;
        let bytes = crate::sys::fs::read(&opened)?;
        assert!(bytes.starts_with(b"Hello from a Mac.\r"));
        assert_eq!(bytes.len(), hello.size);
        assert_eq!(b.attachment(&a, &m, hello.part)?, bytes);
        let saved = path.join("saved");
        b.attachment_to(&a, &m, hello.part, &saved)?;
        assert_eq!(crate::sys::fs::read(&saved)?, bytes);

        let forwarded = b.forward_files(&a, &m, "draft")?;
        let names: Vec<_> = forwarded.iter().filter_map(|p| p.file_name()).collect();
        assert_eq!(names, ["h\u{e9}llo.txt", "notes.csv"]);
        assert_eq!(crate::sys::fs::read(&forwarded[0])?, bytes);
        assert_eq!(crate::sys::fs::read(&forwarded[1])?, b"a,b");

        // Listed before Picacho read them: read again, not saved wrong.
        let mut old = m.clone();
        let mut listed = m.attachments().to_vec();
        listed[0].name = "hello.hqx".into();
        listed[0].mime = "application/mac-binhex40".into();
        old.set_attachments(listed);
        let ready = b.attachments_ready(&a, &old)?;
        assert_eq!(ready.attachments()[0].name, "h\u{e9}llo.txt");
        drop(b);
        crate::sys::fs::remove_dir_all(path)?;
        Ok(())
    }

    #[test]
    fn attachments_open_from_their_saved_file_or_one_copy() -> Result<()> {
        let path = crate::sys::temp_dir().join(format!("picacho-opened-{}", uuid::Uuid::new_v4()));
        let b = Backend::new(Arc::new(crate::manage::store::Store::open(&path)?));
        let a = Account::new(Provider::Pop3);
        let raw = b"From: a@example.org\r\nSubject: File\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=b\r\n\r\n--b\r\nContent-Type: text/plain\r\n\r\nSee attached\r\n--b\r\nContent-Type: text/plain; name=notes.txt\r\nContent-Disposition: attachment; filename=notes.txt\r\n\r\nThe notes\r\n--b--\r\n";
        let id = format!("{}:pop:1", a.id);
        let m = parse_message(raw, &a, &id, Folder::Inbox, "", 0)?;
        b.store.save_messages(std::slice::from_ref(&m))?;
        b.store.save_raw(&id, raw)?;
        let part = m.attachments()[0].part;

        let first = b.attachment_file(&a, &m, part, "notes.txt")?;
        assert!(first.starts_with(b.opened_attachments()));
        assert_eq!(first.file_name().unwrap(), "notes.txt");
        let bytes = crate::sys::fs::read(&first)?;
        assert_eq!(bytes, b"The notes");
        // Opened again: the same file, not written again.
        crate::sys::fs::write(&first, b"The notes")?;
        let when = crate::sys::fs::metadata(&first)?.len();
        assert_eq!(b.attachment_file(&a, &m, part, "notes.txt")?, first);
        assert_eq!(crate::sys::fs::metadata(&first)?.len(), when);

        // Saved: opens from there, until the file there changes.
        let saved = path.join("Saved notes.txt");
        let written = b.attachment_to(&a, &m, part, &saved)?;
        assert_eq!(
            (written.size, written.sha256.as_str()),
            (9, digest(b"The notes").as_str())
        );
        assert_eq!(crate::sys::fs::read(&saved)?, bytes);
        b.note_saved_attachment(&m, part, &saved, &written);
        assert_eq!(b.attachment_file(&a, &m, part, "notes.txt")?, saved);
        crate::sys::fs::write(&saved, b"Changed")?;
        assert_eq!(b.attachment_file(&a, &m, part, "notes.txt")?, first);
        drop(b);
        crate::sys::fs::remove_dir_all(path)?;
        Ok(())
    }

    /// Files packed in winmail.dat open, save, forward and are found as
    /// attached ones are, also where the message was listed before they
    /// were read.
    #[test]
    fn packed_files_are_attachments() -> Result<()> {
        use crate::sync::mime::tnef::tests::{Tnef, carrying};
        let path = crate::sys::temp_dir().join(format!("picacho-packed-{}", uuid::Uuid::new_v4()));
        let b = Backend::new(Arc::new(crate::manage::store::Store::open(&path)?));
        let a = Account::new(Provider::Pop3);
        b.store.save_account(&a)?;
        let stream = Tnef::new(1252)
            .plain_file(b"notes.txt", b"The aardvark notes")
            .plain_file(b"notes.txt", b"More notes")
            .build();
        let raw = carrying(&stream, Some("See attached"), "application/ms-tnef");
        let id = format!("{}:pop:1", a.id);
        let mut old = parse_message(&raw, &a, &id, Folder::Inbox, "", 0)?;
        old.set_attachments(vec![Attachment {
            name: "winmail.dat".into(),
            size: stream.len(),
            mime: "application/ms-tnef".into(),
            part: 1,
            section: String::new(),
            encoding: String::new(),
        }]);
        b.store.save_messages(std::slice::from_ref(&old))?;
        b.store.save_raw(&id, &raw)?;
        let m = b.read(&a, &old)?;
        let files = m.attachments();
        assert_eq!(files.len(), 2);
        assert_eq!(b.store.message(&id)?.unwrap().attachments().len(), 2);

        let opened = b.attachment_file(&a, &m, files[0].part, "notes.txt")?;
        assert_eq!(crate::sys::fs::read(&opened)?, b"The aardvark notes");
        assert_eq!(b.attachment(&a, &m, files[1].part)?, b"More notes");
        let saved = path.join("saved.txt");
        b.attachment_to(&a, &m, files[1].part, &saved)?;
        assert_eq!(crate::sys::fs::read(&saved)?, b"More notes");
        let part = crate::manage::attachment_files::saved_part(
            &raw,
            files[0].part,
            "notes.txt",
            &files[0].mime,
        )?;
        assert_eq!(part.unwrap(), b"The aardvark notes");

        for forwarded in [
            b.forward_files(&a, &m, "forward")?,
            b.draft_parts(&a, "again", &raw, false)?.attachments,
        ] {
            let read: Vec<_> = forwarded
                .iter()
                .map(|f| crate::sys::fs::read(f).unwrap())
                .collect();
            assert_eq!(read, [b"The aardvark notes".to_vec(), b"More notes".into()]);
        }

        assert_eq!(b.store.index_attachments(&mut String::new(), 10)?, 1);
        assert!(
            !b.store
                .attachment_text_matches(&["aardvark".to_owned()], 10)?
                .is_empty()
        );
        // One detached: its file holds it, and the message no longer does.
        let folder = path.join("detached");
        crate::sys::fs::create_dir_all(&folder)?;
        let to = detach::DetachTo::Folder(folder.clone());
        let done = b.detach_attachments(&a, &m, &files[..1], &to)?;
        assert_eq!(done.names, ["notes.txt"]);
        assert_eq!(crate::sys::fs::read(&done.saved[0])?, b"The aardvark notes");
        let left = b.read(&a, &m)?;
        assert_eq!(left.attachments().len(), 1);
        let part = left.attachments()[0].part;
        assert_eq!(b.attachment(&a, &left, part)?, b"More notes");
        // And the other, with all that's left of winmail.dat.
        b.delete_attachments(&a, &left, &[])?;
        assert!(b.read(&a, &left)?.attachments().is_empty());
        drop(b);
        crate::sys::fs::remove_dir_all(path)?;
        Ok(())
    }

    /// A draft of your own reads back as you typed it, an example of a
    /// uuencoded file too; mail from others has its files taken out.
    #[test]
    fn a_draft_keeps_the_uuencode_typed_in_it() -> Result<()> {
        let path = crate::sys::temp_dir().join(format!("picacho-typed-{}", uuid::Uuid::new_v4()));
        let b = Backend::new(Arc::new(crate::manage::store::Store::open(&path)?));
        let a = Account::new(Provider::Pop3);
        let raw = b"To: bo@example.org\r\nContent-Type: text/plain\r\n\r\nTry:\r\n\r\nbegin 644 cat.txt\r\n#0V%T\r\n`\r\nend\r\n";
        let own = b.draft_parts(&a, "own", raw, true)?;
        assert!(own.body.contains("#0V%T"), "{}", own.body);
        assert!(own.attachments.is_empty());
        let other = b.draft_parts(&a, "other", raw, false)?;
        assert!(!other.body.contains("#0V%T"));
        assert_eq!(other.attachments.len(), 1);
        drop(b);
        crate::sys::fs::remove_dir_all(path)?;
        Ok(())
    }
}
