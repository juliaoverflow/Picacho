//! Full archives of a profile: every account's mail in all its folders,
//! kept in their tree, with the messages whole (attachments in them), the
//! Local Folders, the calendars and tasks, the contacts, the notes and
//! the settings, in one portable ZIP file.
//!
//! Inside, under one folder (`Picacho Archive <date>`):
//!
//! - `Mail/<account>/<folder>.mbox`, a folder's subfolders in a directory
//!   of its name beside it (`Projects.mbox`, `Projects/2024.mbox`), each
//!   mbox file (mboxrd) as Thunderbird, Apple Mail and mutt read them, and
//!   as Picacho imports them. Every message the server has is listed
//!   (`list_whole_mailbox`), not only what Picacho had listed, and
//!   downloaded where it wasn't (let go again once written, `Fetched`, so
//!   archiving doesn't fill this computer); a server out of reach gives
//!   what's here.
//!   Messages are as they were delivered, signatures and encryption kept,
//!   but for Pinal Mail's own storage encryption, which nothing else can
//!   open (`Backend::portable`).
//! - `Local Folders/<folder>.mbox`, in the same tree.
//! - `Calendars/<calendar>.ics`: each calendar's events and tasks.
//! - `Contacts/<source>.vcf`: each address book source's cards.
//! - `Notes/<notebook>.ics` (journal entries, as other apps read them) and
//!   `Notes/<notebook>/<title>.md`, one Markdown file per note;
//!   `Notes/Message notes.json` for notes written on messages.
//! - `settings.picacho-backup`: a backup (`backup`) of the settings and
//!   accounts, which Settings → Backup & Sync restores.
//! - `manifest.json`: what's where, for other tools.
//!
//! With a passphrase the whole ZIP file is sealed (`.picacho-archive`):
//! Argon2id as backups are (`backup::new_kdf`), then AES-256-GCM a 64 KiB
//! chunk at a time (the STREAM construction: each chunk's nonce is a
//! random prefix, its number and whether it's the last, so chunks can't be
//! reordered, dropped or the file cut short unseen), the header bound to
//! every chunk. It's written and opened as a stream, so an archive of any
//! size is never held whole, nor written anywhere unsealed. Settings →
//! Backup & Sync opens one again into its ZIP file (`open_sealed`).
use super::*;
use std::io::{Read, Write};
use std::sync::atomic::AtomicUsize;

/// An archive's extension: plain, and sealed with a passphrase.
pub const ZIP_EXTENSION: &str = "zip";
pub const SEALED_EXTENSION: &str = "picacho-archive";
/// What a sealed archive starts with.
const MAGIC: &[u8; 16] = b"PICACHO-ARCHIVE\n";
/// The sealed format's version; later versions' files are refused.
const SEALED_VERSION: u32 = 1;
/// The plaintext of each sealed chunk, and what sealing adds to it.
const CHUNK: usize = 64 * 1024;
const TAG: usize = 16;
/// The largest header a sealed archive may have.
const MAX_HEADER: usize = 16 * 1024;
/// The longest name of a file or folder in an archive.
const MAX_NAME: usize = 100;

/// A sealed archive's header, after `MAGIC` and its length.
#[derive(Serialize, Deserialize)]
struct Header {
    version: u32,
    created: i64,
    #[serde(default)]
    app_version: String,
    kdf: KdfParams,
    /// The chunks' nonce prefix (7 bytes).
    nonce: String,
}

/// What is sealed with `SealWriter`: a whole archive, or a backup of the
/// settings (`backup::write_to`). Each has its own magic, so one is never
/// taken for the other, its own version and its own messages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sealed {
    Archive,
    Backup,
}

impl Sealed {
    pub(super) fn magic(self) -> &'static [u8; 16] {
        match self {
            Self::Archive => MAGIC,
            Self::Backup => BACKUP_MAGIC,
        }
    }
    fn version(self) -> u32 {
        match self {
            Self::Archive => SEALED_VERSION,
            Self::Backup => VERSION,
        }
    }
    fn not_one(self) -> anyhow::Error {
        anyhow::anyhow!(match self {
            Self::Archive => t!("manage-archive-not-sealed-archive"),
            Self::Backup => t!("manage-backup-not-one"),
        })
    }
    fn damaged(self) -> String {
        match self {
            Self::Archive => t!("manage-archive-damaged").to_string(),
            Self::Backup => t!("manage-backup-damaged").to_string(),
        }
    }
    fn wrong_passphrase(self) -> anyhow::Error {
        anyhow::anyhow!(match self {
            Self::Archive => t!("manage-archive-wrong-passphrase"),
            Self::Backup => t!("manage-backup-wrong-passphrase"),
        })
    }
    fn needs_passphrase(self) -> anyhow::Error {
        anyhow::anyhow!(match self {
            Self::Archive => t!("manage-archive-needs-passphrase"),
            Self::Backup => t!("manage-backup-needs-passphrase"),
        })
    }
    fn newer(self, version: String) -> anyhow::Error {
        anyhow::anyhow!(match self {
            Self::Archive => t!("manage-archive-newer-version", version = version),
            Self::Backup => t!("manage-backup-newer-version", version = version),
        })
    }
}

/// What a sealed backup starts with.
const BACKUP_MAGIC: &[u8; 16] = b"PICACHO-BACKUP2\n";

/// The nonce of chunk `counter`: the prefix, its number, whether it's last.
fn chunk_nonce(prefix: &[u8; 7], counter: u32, last: bool) -> [u8; 12] {
    let mut nonce = [0u8; 12];
    nonce[..7].copy_from_slice(prefix);
    nonce[7..11].copy_from_slice(&counter.to_be_bytes());
    nonce[11] = u8::from(last);
    nonce
}

/// Writes what it's given sealed with a passphrase, a chunk at a time;
/// `finish` seals the last one, without which the file doesn't open.
pub struct SealWriter<W: Write> {
    inner: W,
    cipher: Aes256Gcm,
    prefix: [u8; 7],
    counter: u32,
    /// What every chunk is bound to: the magic, the header's length and
    /// the header.
    aad: Vec<u8>,
    buffer: Zeroizing<Vec<u8>>,
}

impl<W: Write> SealWriter<W> {
    pub fn new(inner: W, passphrase: &str) -> Result<Self> {
        Self::sealing(inner, passphrase, Sealed::Archive)
    }

    /// A writer of `kind`'s sealed form.
    pub fn sealing(mut inner: W, passphrase: &str, kind: Sealed) -> Result<Self> {
        ensure!(
            passphrase.chars().count() >= MIN_PASSPHRASE,
            t!("manage-backup-passphrase-too-short", min = MIN_PASSPHRASE)
        );
        let kdf = new_kdf();
        let key = derive(passphrase, &kdf)?;
        let prefix: [u8; 7] = rand::random();
        let header = serde_json::to_vec(&Header {
            version: kind.version(),
            created: chrono::Utc::now().timestamp(),
            app_version: env!("CARGO_PKG_VERSION").into(),
            kdf,
            nonce: base64::engine::general_purpose::STANDARD.encode(prefix),
        })?;
        let mut aad = kind.magic().to_vec();
        aad.extend_from_slice(&(header.len() as u32).to_be_bytes());
        aad.extend_from_slice(&header);
        inner.write_all(&aad)?;
        Ok(Self {
            inner,
            cipher: Aes256Gcm::new_from_slice(key.as_ref()).expect("32-byte key"),
            prefix,
            counter: 0,
            aad,
            buffer: Zeroizing::new(Vec::with_capacity(CHUNK)),
        })
    }

    fn seal(&mut self, last: bool) -> std::io::Result<()> {
        let nonce = chunk_nonce(&self.prefix, self.counter, last);
        let sealed = self
            .cipher
            .encrypt(
                &Nonce::try_from(&nonce[..]).expect("12 bytes"),
                Payload {
                    msg: &self.buffer,
                    aad: &self.aad,
                },
            )
            .map_err(|_| std::io::Error::other(t!("manage-backup-couldnt-seal")))?;
        self.inner.write_all(&sealed)?;
        self.buffer.clear();
        self.counter = self
            .counter
            .checked_add(1)
            .ok_or_else(|| std::io::Error::other(t!("manage-backup-too-large")))?;
        Ok(())
    }

    /// Seals what's left as the last chunk; returns the writer.
    pub fn finish(mut self) -> std::io::Result<W> {
        self.seal(true)?;
        self.inner.flush()?;
        Ok(self.inner)
    }
}

impl<W: Write> Write for SealWriter<W> {
    fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
        if data.is_empty() {
            return Ok(0);
        }
        // A full chunk is sealed only once more follows: the last is
        // sealed by `finish`, marked as last.
        if self.buffer.len() == CHUNK {
            self.seal(false)?;
        }
        let n = (CHUNK - self.buffer.len()).min(data.len());
        self.buffer.extend_from_slice(&data[..n]);
        Ok(n)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.inner.flush()
    }
}

/// Reads a sealed archive's ZIP file, opening it a chunk at a time.
pub struct OpenReader<R: Read> {
    inner: R,
    cipher: Aes256Gcm,
    prefix: [u8; 7],
    counter: u32,
    aad: Vec<u8>,
    plain: Zeroizing<Vec<u8>>,
    at: usize,
    done: bool,
    /// A byte read ahead to tell whether the chunk read was the last.
    peeked: Option<u8>,
    kind: Sealed,
}

impl<R: Read> OpenReader<R> {
    /// Reads the header and opens the first chunk: a wrong passphrase is
    /// said here.
    pub fn new(inner: R, passphrase: &str) -> Result<Self> {
        Self::opening(inner, passphrase, Sealed::Archive)
    }

    /// A reader of `kind`'s sealed form.
    pub fn opening(mut inner: R, passphrase: &str, kind: Sealed) -> Result<Self> {
        let not_one = || kind.not_one();
        let damaged = || anyhow::anyhow!(kind.damaged());
        let mut magic = [0u8; 16];
        inner.read_exact(&mut magic).map_err(|_| not_one())?;
        ensure!(&magic == kind.magic(), not_one());
        let mut len = [0u8; 4];
        inner.read_exact(&mut len).map_err(|_| damaged())?;
        let len = u32::from_be_bytes(len) as usize;
        ensure!(len <= MAX_HEADER, damaged());
        let mut json = vec![0u8; len];
        inner.read_exact(&mut json).map_err(|_| damaged())?;
        let header: Header = serde_json::from_slice(&json).map_err(|_| damaged())?;
        if header.version > kind.version() {
            return Err(kind.newer(header.app_version.clone()));
        }
        let prefix: [u8; 7] = base64::engine::general_purpose::STANDARD
            .decode(&header.nonce)
            .ok()
            .and_then(|p| p.try_into().ok())
            .ok_or_else(damaged)?;
        if passphrase.is_empty() {
            return Err(kind.needs_passphrase());
        }
        let key = derive(passphrase, &header.kdf)?;
        let mut aad = magic.to_vec();
        aad.extend_from_slice(&(len as u32).to_be_bytes());
        aad.extend_from_slice(&json);
        let mut reader = Self {
            inner,
            cipher: Aes256Gcm::new_from_slice(key.as_ref()).expect("32-byte key"),
            prefix,
            counter: 0,
            aad,
            plain: Zeroizing::new(Vec::new()),
            at: 0,
            done: false,
            peeked: None,
            kind,
        };
        reader.next_chunk().map_err(|e| {
            if e.kind() == std::io::ErrorKind::InvalidData {
                kind.wrong_passphrase()
            } else {
                anyhow::Error::from(e)
            }
        })?;
        Ok(reader)
    }

    fn next_chunk(&mut self) -> std::io::Result<()> {
        let mut chunk = vec![0u8; CHUNK + TAG];
        let mut got = 0;
        if let Some(b) = self.peeked.take() {
            chunk[0] = b;
            got = 1;
        }
        while got < chunk.len() {
            match self.inner.read(&mut chunk[got..]) {
                Ok(0) => break,
                Ok(n) => got += n,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                Err(e) => return Err(e),
            }
        }
        chunk.truncate(got);
        let mut one = [0u8; 1];
        let last = loop {
            match self.inner.read(&mut one) {
                Ok(0) => break true,
                Ok(_) => {
                    self.peeked = Some(one[0]);
                    break false;
                }
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                Err(e) => return Err(e),
            }
        };
        let damaged = || std::io::Error::other(self.kind.damaged());
        if chunk.len() < TAG || (!last && chunk.len() != CHUNK + TAG) {
            return Err(damaged());
        }
        let nonce = chunk_nonce(&self.prefix, self.counter, last);
        let plain = self
            .cipher
            .decrypt(
                &Nonce::try_from(&nonce[..]).expect("12 bytes"),
                Payload {
                    msg: &chunk,
                    aad: &self.aad,
                },
            )
            // The first chunk not opening is most likely the passphrase
            // (`new` says so); a later one, the file.
            .map_err(|_| {
                if self.counter == 0 {
                    std::io::Error::new(std::io::ErrorKind::InvalidData, "wrong passphrase")
                } else {
                    damaged()
                }
            })?;
        self.plain = Zeroizing::new(plain);
        self.at = 0;
        self.done = last;
        self.counter = self.counter.checked_add(1).ok_or_else(damaged)?;
        Ok(())
    }
}

impl<R: Read> Read for OpenReader<R> {
    fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
        while self.at == self.plain.len() {
            if self.done || out.is_empty() {
                return Ok(0);
            }
            self.next_chunk()?;
        }
        let n = (self.plain.len() - self.at).min(out.len());
        out[..n].copy_from_slice(&self.plain[self.at..self.at + n]);
        self.at += n;
        Ok(n)
    }
}

/// Whether the file at `path` is a sealed archive (by its first bytes).
pub fn is_sealed(path: &Path) -> bool {
    let mut magic = [0u8; 16];
    crate::sys::fs::File::open(path)
        .and_then(|mut f| f.read_exact(&mut magic))
        .is_ok()
        && &magic == MAGIC
}

/// Opens the sealed archive at `from` with `passphrase` into the ZIP file
/// `to` (written whole, then named; never left half-written).
pub fn open_sealed(from: &Path, to: &Path, passphrase: &str) -> Result<()> {
    let file = std::io::BufReader::new(crate::sys::fs::File::open(from)?);
    let mut reader = OpenReader::new(file, passphrase)?;
    write_partial(to, |out| {
        std::io::copy(&mut reader, out)?;
        Ok(())
    })
}

/// Writes a file at `path` through `write`: into a new file beside it
/// (readable by you alone) that's named `path` once whole, and removed
/// however `write` ends short of that.
fn write_partial(
    path: &Path,
    write: impl FnOnce(&mut std::io::BufWriter<crate::sys::fs::File>) -> Result<()>,
) -> Result<()> {
    let partial = path.with_extension(format!("{}.partial", uuid::Uuid::new_v4().simple()));
    let mut options = crate::sys::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let file = options.open(&partial)?;
    struct Partial<'a>(&'a Path, bool);
    impl Drop for Partial<'_> {
        fn drop(&mut self) {
            if !self.1 {
                let _ = crate::sys::fs::remove_file(self.0);
            }
        }
    }
    let mut cleanup = Partial(&partial, false);
    let mut out = std::io::BufWriter::new(file);
    write(&mut out)?;
    out.into_inner().map_err(|e| e.into_error())?.sync_all()?;
    crate::sys::fs::rename(&partial, path)?;
    cleanup.1 = true;
    Ok(())
}

/// How an archive is made.
#[derive(Clone, Debug, Default)]
pub struct ArchiveOptions {
    /// Seals the archive (`.picacho-archive`); required with `credentials`.
    pub passphrase: Option<Zeroizing<String>>,
    /// Puts the passwords, tokens and keys in its settings backup.
    pub credentials: bool,
}

/// How far an archive has got, for the window: mailboxes done of all.
#[derive(Debug, Default)]
pub struct ArchiveProgress {
    pub done: AtomicUsize,
    pub total: AtomicUsize,
}

/// What an archive holds, in numbers.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ArchiveSummary {
    pub accounts: usize,
    pub mailboxes: usize,
    pub messages: usize,
    /// Messages that couldn't be read (unavailable, refused).
    pub skipped: usize,
    /// Messages servers have that couldn't be listed.
    pub unlisted: usize,
    /// Accounts whose server was out of reach: what's here was archived.
    pub offline: usize,
    pub events: usize,
    pub contacts: usize,
    pub notes: usize,
    pub sealed: bool,
}

impl ArchiveSummary {
    /// A notice for the user.
    pub fn notice(&self) -> String {
        let mut text = t!(
            "manage-archive-made",
            messages = self.messages,
            mailboxes = self.mailboxes,
            events = self.events,
            contacts = self.contacts,
            notes = self.notes
        );
        if self.skipped > 0 {
            text =
                crate::i18n::sentences(&text, &t!("manage-archive-left-out", count = self.skipped));
        }
        if self.unlisted > 0 {
            text = crate::i18n::sentences(
                &text,
                &t!("manage-archive-not-listed", count = self.unlisted),
            );
        }
        if self.offline > 0 {
            text =
                crate::i18n::sentences(&text, &t!("manage-archive-offline", count = self.offline));
        }
        text
    }
}

/// A name made safe to be a file's or folder's on any system: no
/// separators, controls or characters Windows refuses, no dots at either
/// end, not a device name, not too long.
fn safe_name(name: &str) -> String {
    let replaced = name.replace(['/', '\\'], "_");
    if replaced.trim().trim_matches('.').trim().is_empty() {
        return "_".into();
    }
    let safe = crate::manage::backend::opened::safe_file_name(&replaced);
    let mut out: String = safe.chars().take(MAX_NAME).collect();
    let trimmed = out.trim_end_matches(['.', ' ']).len();
    out.truncate(trimmed);
    if out.is_empty() { "_".into() } else { out }
}

/// The names used in an archive (case aside, as Windows and macOS see
/// them), to give each file and folder its own.
#[derive(Default)]
struct Names(HashSet<String>);

impl Names {
    /// `dir/stem.ext` (or `stem 2`, `stem 3`… where taken), its parts made
    /// safe. `ext` empty for a folder.
    fn unique(&mut self, dir: &str, stem: &str, ext: &str) -> String {
        let stem = safe_name(stem);
        let with = |s: &str| {
            let file = if ext.is_empty() {
                s.to_owned()
            } else {
                format!("{s}.{ext}")
            };
            if dir.is_empty() {
                file
            } else {
                format!("{dir}/{file}")
            }
        };
        let mut candidate = with(&stem);
        let mut n = 2;
        while !self.0.insert(candidate.to_lowercase()) {
            candidate = with(&format!("{stem} {n}"));
            n += 1;
        }
        candidate
    }

    /// Notes `path` as taken (a folder made of a mailbox's name).
    fn take(&mut self, path: &str) {
        self.0.insert(path.to_lowercase());
    }
}

/// A mailbox in an archive: where its file is, and what went in it.
#[derive(Serialize)]
struct MailboxEntry {
    name: String,
    file: String,
    messages: usize,
    skipped: usize,
}

#[derive(Serialize)]
struct AccountEntry {
    id: String,
    email: String,
    name: String,
    kind: String,
    folder: String,
    mailboxes: Vec<MailboxEntry>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    offline: bool,
}

#[derive(Serialize)]
struct FileEntry {
    name: String,
    file: String,
    count: usize,
}

#[derive(Serialize)]
struct Manifest {
    format: &'static str,
    version: u32,
    created: i64,
    app_version: &'static str,
    accounts: Vec<AccountEntry>,
    local_folders: Vec<MailboxEntry>,
    calendars: Vec<FileEntry>,
    contacts: Vec<FileEntry>,
    notes: Vec<FileEntry>,
    settings: String,
}

/// A note as a Markdown file: its title, tags, link and dates, then its
/// text.
fn note_markdown(note: &super::super::journal::UserNote) -> String {
    let j = &note.journal;
    let mut out = format!("# {}\n\n", note.title());
    let date = |ts: i64| {
        chrono::DateTime::from_timestamp(ts, 0)
            .map(|d| d.to_rfc3339_opts(chrono::SecondsFormat::Secs, true))
            .unwrap_or_default()
    };
    if !j.categories.is_empty() {
        out.push_str(&format!("Tags: {}\n", j.categories.join(", ")));
    }
    if !j.url.is_empty() {
        out.push_str(&format!("Link: {}\n", j.url));
    }
    if j.created > 0 {
        out.push_str(&format!("Created: {}\n", date(j.created)));
    }
    if j.modified > 0 {
        out.push_str(&format!("Modified: {}\n", date(j.modified)));
    }
    out.push('\n');
    out.push_str(j.description.trim_end());
    out.push('\n');
    out
}

/// Sources a full archive downloaded only to write them: let go when
/// dropped (`Store::forget_sources`).
struct Fetched<'a> {
    store: &'a Store,
    ids: Vec<String>,
}

/// How many bytes of sources downloaded for an archive are let go of at a
/// time (`Fetched::flush`): the database reuses their room for the next,
/// rather than growing by a whole mailbox's.
const FETCHED_AT_ONCE: usize = 64 * 1024 * 1024;

impl Fetched<'_> {
    /// Lets go of the sources noted so far.
    fn flush(&mut self) {
        if self.ids.is_empty() {
            return;
        }
        if let Err(e) = self.store.forget_sources(&self.ids) {
            eprintln!("Picacho: couldn't let go of mail downloaded for an archive: {e:#}");
        }
        self.ids.clear();
    }
}

impl Drop for Fetched<'_> {
    fn drop(&mut self) {
        self.flush();
    }
}

/// What zip's errors become.
fn zip_error(e: zip::result::ZipError) -> anyhow::Error {
    match e {
        zip::result::ZipError::Io(e) => e.into(),
        e => anyhow::anyhow!("{e}"),
    }
}

impl Backend {
    /// Writes a full archive of this profile to `path` (see the module's
    /// notes), sealed with `options.passphrase` where given. `progress`
    /// counts the mailboxes; `cancel` stops it between messages, leaving
    /// no file.
    pub fn export_archive(
        &self,
        path: &Path,
        options: &ArchiveOptions,
        files: &ExtraFiles,
        progress: &ArchiveProgress,
        cancel: &AtomicBool,
    ) -> Result<ArchiveSummary> {
        ensure!(
            !options.credentials || options.passphrase.is_some(),
            t!("manage-backup-credentials-need-passphrase")
        );
        let mut summary = ArchiveSummary::default();
        write_partial(path, |out| {
            summary = match &options.passphrase {
                Some(passphrase) => {
                    let sealed = SealWriter::new(out, passphrase)?;
                    let (sealed, summary) =
                        self.write_archive(sealed, options, files, progress, cancel)?;
                    sealed.finish()?;
                    summary
                }
                None => self.write_archive(out, options, files, progress, cancel)?.1,
            };
            Ok(())
        })?;
        Ok(summary)
    }

    /// Writes the archive's ZIP file to `out` as a stream; returns `out`.
    fn write_archive<W: Write>(
        &self,
        out: W,
        options: &ArchiveOptions,
        files: &ExtraFiles,
        progress: &ArchiveProgress,
        cancel: &AtomicBool,
    ) -> Result<(W, ArchiveSummary)> {
        let now = chrono::Local::now();
        let stamp = {
            use chrono::{Datelike as _, Timelike as _};
            zip::DateTime::from_date_and_time(
                now.year().clamp(1980, 2107) as u16,
                now.month() as u8,
                now.day() as u8,
                now.hour() as u8,
                now.minute() as u8,
                now.second() as u8,
            )
            .unwrap_or_default()
        };
        let small = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated)
            .last_modified_time(stamp)
            .unix_permissions(0o600);
        // Mailboxes may be larger than 4 GiB: ZIP64 sizes.
        let large = small.large_file(true);
        let mut zip = zip::ZipWriter::new_stream(out);
        let mut names = Names::default();
        let root = format!(
            "{} {}",
            t!("manage-archive-folder-name"),
            now.format("%Y-%m-%d")
        );
        let root = safe_name(&root);
        let mut summary = ArchiveSummary {
            sealed: options.passphrase.is_some(),
            ..Default::default()
        };
        let stopped = || -> Result<()> {
            ensure!(
                !cancel.load(Ordering::Relaxed),
                t!("manage-archive-the-export-was-stopped")
            );
            Ok(())
        };

        // What's in it: each account's mailboxes in the sidebar's order,
        // their paths from the folders' tree; then Local Folders.
        let accounts = self.store.accounts()?;
        let mut plan: Vec<(usize, Vec<String>, Mailbox)> = Vec::new();
        for (i, a) in accounts.iter().enumerate() {
            for folder in [
                Folder::Inbox,
                Folder::Sent,
                Folder::Drafts,
                Folder::Archive,
                Folder::Junk,
                Folder::Trash,
            ] {
                plan.push((
                    i,
                    vec![folder.label().to_owned()],
                    Mailbox::Standard(folder),
                ));
            }
            let mut stack: Vec<String> = Vec::new();
            for f in self.store.folders(&a.id) {
                stack.truncate(f.depth);
                let label = if f.label.is_empty() {
                    f.name.clone()
                } else {
                    f.label.clone()
                };
                stack.push(label);
                plan.push((i, stack.clone(), Mailbox::Remote(f.name.clone())));
            }
        }
        let local: Vec<super::super::local_folders::LocalFolder> = if self.local_root().is_dir() {
            self.local_folders()
                .unwrap_or_default()
                .into_iter()
                .filter(|f| !f.in_trash)
                .collect()
        } else {
            Vec::new()
        };
        progress
            .total
            .store(plan.len() + local.len(), Ordering::Relaxed);
        progress.done.store(0, Ordering::Relaxed);

        let mut entries: Vec<AccountEntry> = Vec::new();
        let mut account_dirs: Vec<String> = Vec::new();
        for a in &accounts {
            let label = [&a.email, &a.name, &a.id]
                .into_iter()
                .find(|s| !s.trim().is_empty())
                .cloned()
                .unwrap_or_default();
            let dir = names.unique(&format!("{root}/Mail"), &label, "");
            entries.push(AccountEntry {
                id: a.id.clone(),
                email: a.email.clone(),
                name: a.name.clone(),
                kind: format!("{:?}", a.provider),
                folder: dir.clone(),
                mailboxes: Vec::new(),
                offline: false,
            });
            account_dirs.push(dir);
        }
        summary.accounts = accounts.len();
        // A mailbox's folder path made safe, as each of its parents was.
        let mut made: HashMap<(usize, Vec<String>), String> = HashMap::new();
        for (i, path, mailbox) in &plan {
            stopped()?;
            let a = &accounts[*i];
            let listed = self.list_whole_mailbox(a, mailbox, None, cancel);
            stopped()?;
            let mut mails = match listed {
                Ok((mails, unlisted)) => {
                    summary.unlisted += unlisted;
                    mails
                }
                Err(_) => {
                    entries[*i].offline = true;
                    self.store
                        .summaries(&a.id, mailbox.clone())
                        .unwrap_or_default()
                        .into_iter()
                        .filter(|m| !m.pending)
                        .collect()
                }
            };
            // Where it goes: its parents' folders as they were named.
            let parent = match path.len() {
                0 | 1 => account_dirs[*i].clone(),
                n => made
                    .get(&(*i, path[..n - 1].to_vec()))
                    .map(|p| p.trim_end_matches(".mbox").to_owned())
                    .unwrap_or_else(|| {
                        let mut dir = account_dirs[*i].clone();
                        for part in &path[..n - 1] {
                            dir = format!("{dir}/{}", safe_name(part));
                        }
                        dir
                    }),
            };
            let file = names.unique(&parent, path.last().map_or("_", String::as_str), "mbox");
            // Its subfolders go in a folder of the same name beside it.
            names.take(file.trim_end_matches(".mbox"));
            made.insert((*i, path.clone()), file.clone());
            progress.done.fetch_add(1, Ordering::Relaxed);
            if mails.is_empty() {
                continue;
            }
            mails.sort_by_key(|m| m.date);
            zip.start_file(file.as_str(), large).map_err(zip_error)?;
            let mut entry = MailboxEntry {
                name: path.join("/"),
                file: file.clone(),
                messages: 0,
                skipped: 0,
            };
            // Sources downloaded only to be archived are let go again once
            // written (however this ends): the archive doesn't fill this
            // computer with every message's attachments. What only this
            // computer has (POP3's mail, drafts) is never let go.
            let mut fetched = Fetched {
                store: &self.store,
                ids: Vec::new(),
            };
            let keeps_own = a.provider == Provider::Pop3 || mailbox.folder() == Folder::Drafts;
            let mut fetched_bytes = 0usize;
            for m in &mails {
                stopped()?;
                let had = keeps_own || self.store.has_source(&m.id).unwrap_or(true);
                let size = match self.portable(a, m) {
                    Ok(raw) => {
                        super::super::archive::write_mbox_message(&mut zip, &raw, &m.from, m.date)?;
                        entry.messages += 1;
                        raw.len()
                    }
                    Err(_) => {
                        entry.skipped += 1;
                        0
                    }
                };
                if !had && !m.pending {
                    fetched.ids.push(m.id.clone());
                    fetched_bytes += size;
                    if fetched_bytes >= FETCHED_AT_ONCE {
                        fetched.flush();
                        fetched_bytes = 0;
                    }
                }
            }
            drop(fetched);
            summary.mailboxes += 1;
            summary.messages += entry.messages;
            summary.skipped += entry.skipped;
            entries[*i].mailboxes.push(entry);
        }
        summary.offline = entries.iter().filter(|e| e.offline).count();

        let mut local_entries = Vec::new();
        let local_dir = format!("{root}/{}", super::super::local_folders::DIR);
        for f in &local {
            stopped()?;
            progress.done.fetch_add(1, Ordering::Relaxed);
            if f.count == 0 {
                continue;
            }
            let parts = f.path.parts();
            let mut dir = local_dir.clone();
            for part in &parts[..parts.len().saturating_sub(1)] {
                dir = format!("{dir}/{}", safe_name(part));
            }
            let file = names.unique(&dir, f.path.name(), "mbox");
            zip.start_file(file.as_str(), large).map_err(zip_error)?;
            let outcome = self.write_local_mbox(&f.path, &mut zip, cancel)?;
            summary.mailboxes += 1;
            summary.messages += outcome.done;
            summary.skipped += outcome.skipped;
            local_entries.push(MailboxEntry {
                name: f.path.label(),
                file,
                messages: outcome.done,
                skipped: outcome.skipped,
            });
        }

        // Calendars: each one's events and tasks in a file of its own.
        stopped()?;
        let list = self.calendar_list();
        let mut by_calendar: Vec<(String, Vec<String>)> = Vec::new();
        for s in self
            .calendar_events()
            .into_iter()
            .chain(self.calendar_tasks())
        {
            let object = crate::sync::ical::files::object_of(&s.event, &s.overrides);
            match by_calendar.iter_mut().find(|(c, _)| *c == s.calendar) {
                Some((_, objects)) => objects.push(object),
                None => by_calendar.push((s.calendar.clone(), vec![object])),
            }
        }
        let mut calendars = Vec::new();
        for (href, objects) in &by_calendar {
            let name = list
                .iter()
                .find(|c| &c.href == href)
                .map(|c| c.name.clone())
                .filter(|n| !n.trim().is_empty())
                .unwrap_or_else(|| t!("manage-archive-calendar").to_owned());
            let file = names.unique(&format!("{root}/Calendars"), &name, "ics");
            zip.start_file(file.as_str(), small).map_err(zip_error)?;
            zip.write_all(
                crate::sync::ical::files::bundle(objects.iter().map(String::as_str), &name)
                    .as_bytes(),
            )?;
            summary.events += objects.len();
            calendars.push(FileEntry {
                name,
                file,
                count: objects.len(),
            });
        }

        // Contacts: each source's cards.
        stopped()?;
        let mut by_source: Vec<(String, Vec<crate::sync::carddav::Card>)> = Vec::new();
        for (source, card) in self.contacts_by_source(|_| true) {
            match by_source.iter_mut().find(|(s, _)| *s == source) {
                Some((_, cards)) => cards.push(card),
                None => by_source.push((source, vec![card])),
            }
        }
        let mut contacts = Vec::new();
        for (source, cards) in &by_source {
            let name = Some(self.contacts_source_label(source))
                .filter(|n| !n.trim().is_empty())
                .unwrap_or_else(|| t!("manage-contacts-contacts").to_owned());
            let file = names.unique(&format!("{root}/Contacts"), &name, "vcf");
            zip.start_file(file.as_str(), small).map_err(zip_error)?;
            zip.write_all(crate::sync::carddav::write_vcards(cards).as_bytes())?;
            summary.contacts += cards.len();
            contacts.push(FileEntry {
                name,
                file,
                count: cards.len(),
            });
        }

        // Notes: each notebook as journal entries, and each note as
        // Markdown; then the notes written on messages.
        stopped()?;
        let notes_dir = format!("{root}/Notes");
        let mut notebooks = Vec::new();
        let written = chrono::Utc::now().timestamp();
        for nb in self.notebooks() {
            let notes = self.user_notes(Some(&nb.id));
            if notes.is_empty() {
                continue;
            }
            let texts: Vec<String> = notes
                .iter()
                .map(|n| crate::sync::caldav::journal_text(&n.journal, written))
                .collect();
            let file = names.unique(&notes_dir, &nb.name, "ics");
            zip.start_file(file.as_str(), small).map_err(zip_error)?;
            zip.write_all(
                crate::sync::ical::files::bundle(texts.iter().map(String::as_str), &nb.name)
                    .as_bytes(),
            )?;
            let folder = names.unique(&notes_dir, &nb.name, "");
            for note in &notes {
                let title = note.title();
                let title = if title.trim().is_empty() {
                    t!("manage-archive-untitled-note").to_owned()
                } else {
                    title
                };
                let md = names.unique(&folder, &title, "md");
                zip.start_file(md.as_str(), small).map_err(zip_error)?;
                zip.write_all(note_markdown(note).as_bytes())?;
            }
            summary.notes += notes.len();
            notebooks.push(FileEntry {
                name: nb.name.clone(),
                file,
                count: notes.len(),
            });
        }
        let message_notes: Vec<serde_json::Value> = accounts
            .iter()
            .flat_map(|a| {
                self.store.message_note_entries(&a.id).into_iter().map(
                    move |(key, text, changed)| {
                        serde_json::json!({
                            "account": a.email,
                            "message": key,
                            "text": text,
                            "changed": changed,
                        })
                    },
                )
            })
            .collect();
        if !message_notes.is_empty() {
            let file = names.unique(&notes_dir, "Message notes", "json");
            zip.start_file(file.as_str(), small).map_err(zip_error)?;
            zip.write_all(&serde_json::to_vec_pretty(&message_notes)?)?;
            summary.notes += message_notes.len();
        }

        // The settings and accounts, as a backup Picacho restores.
        stopped()?;
        let contents = collect(&self.store, files, options.credentials, |name| {
            store::read_secret_text(name)
        })?;
        let settings = names.unique(&root, "settings", EXTENSION);
        zip.start_file(settings.as_str(), small)
            .map_err(zip_error)?;
        // Written into the archive as it's made: the address books and
        // calendars it holds are read from the store an item at a time.
        write_to(
            &contents,
            Some(&self.store),
            options.passphrase.as_deref().map(|p| p.as_str()),
            &mut zip,
        )?;

        let readme = names.unique(&root, "README", "txt");
        zip.start_file(readme.as_str(), small).map_err(zip_error)?;
        zip.write_all(t!("manage-archive-readme").as_bytes())?;
        zip.write_all(b"\n")?;

        let manifest = Manifest {
            format: "picacho-archive",
            version: 1,
            created: now.timestamp(),
            app_version: env!("CARGO_PKG_VERSION"),
            accounts: entries,
            local_folders: local_entries,
            calendars,
            contacts,
            notes: notebooks,
            settings,
        };
        let file = names.unique(&root, "manifest", "json");
        zip.start_file(file.as_str(), small).map_err(zip_error)?;
        zip.write_all(&serde_json::to_vec_pretty(&manifest)?)?;
        let out = zip.finish().map_err(zip_error)?.into_inner();
        Ok((out, summary))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sealed_archives_open_with_their_passphrase_only() {
        for size in [0usize, 1, CHUNK - 1, CHUNK, CHUNK + 1, 3 * CHUNK + 17] {
            let plain: Vec<u8> = (0..size).map(|i| (i * 7 % 251) as u8).collect();
            let mut writer = SealWriter::new(Vec::new(), "correct horse").unwrap();
            // Written in odd pieces, as a ZIP writer would.
            for piece in plain.chunks(1000) {
                writer.write_all(piece).unwrap();
            }
            let sealed = writer.finish().unwrap();
            assert!(sealed.starts_with(MAGIC));
            let mut back = Vec::new();
            OpenReader::new(&sealed[..], "correct horse")
                .unwrap()
                .read_to_end(&mut back)
                .unwrap();
            assert_eq!(back, plain, "{size}");
            let wrong = OpenReader::new(&sealed[..], "wrong horse!").err().unwrap();
            assert_eq!(wrong.to_string(), t!("manage-archive-wrong-passphrase"));
            // Cut short at a chunk's end, or by a byte: never read as whole.
            let header = sealed.len() - (size.div_ceil(CHUNK).max(1) * TAG + size);
            if size > CHUNK {
                let cut = &sealed[..header + CHUNK + TAG];
                let mut out = Vec::new();
                let read = OpenReader::new(cut, "correct horse")
                    .and_then(|mut r| Ok(r.read_to_end(&mut out)?));
                assert!(read.is_err(), "{size}");
            }
            let cut = &sealed[..sealed.len() - 1];
            let mut out = Vec::new();
            let read = OpenReader::new(cut, "correct horse")
                .and_then(|mut r| Ok(r.read_to_end(&mut out)?));
            assert!(read.is_err(), "{size}");
        }
        assert!(SealWriter::new(Vec::new(), "short").is_err());
        assert!(OpenReader::new(&b"PK\x03\x04"[..], "correct horse").is_err());
    }

    #[test]
    fn names_are_safe_and_their_own() {
        assert_eq!(safe_name("a/b\\c:d"), "a_b_c_d");
        assert_eq!(safe_name(".."), "_");
        assert_eq!(safe_name("  "), "_");
        assert_eq!(
            safe_name("CON"),
            crate::manage::backend::opened::safe_file_name("CON")
        );
        assert!(safe_name(&"x".repeat(300)).chars().count() <= MAX_NAME);
        let mut names = Names::default();
        assert_eq!(names.unique("r", "Inbox", "mbox"), "r/Inbox.mbox");
        assert_eq!(names.unique("r", "inbox", "mbox"), "r/inbox 2.mbox");
        assert_eq!(names.unique("r", "a/b", ""), "r/a_b");
    }

    /// An archive holds every mailbox's mail, Local Folders, notes and the
    /// settings, and reads back as a ZIP file; sealed, it opens again.
    #[test]
    fn an_archive_holds_the_whole_profile() -> Result<()> {
        let path = crate::sys::temp_dir().join(format!("picacho-full-{}", uuid::Uuid::new_v4()));
        let b = Backend::new(Arc::new(Store::open(&path)?));
        let mut a = Account::new(Provider::Pop3);
        a.id = "a1".into();
        a.email = "qa@example.com".into();
        b.store.save_account(&a)?;
        b.store.set_preference("theme", "dark")?;
        let one = b"From: Ana <ana@example.org>\r\nSubject: Kept\r\nDate: Mon, 1 Jan 2024 10:00:00 +0000\r\nMessage-ID: <1@x>\r\n\r\nFrom the archive\r\n";
        let eml = path.join("one.eml");
        crate::sys::fs::write(&eml, one)?;
        let stop = AtomicBool::new(false);
        let inbox = Mailbox::Standard(Folder::Inbox);
        assert_eq!(
            b.import_messages(&a, &inbox, std::slice::from_ref(&eml), &stop)?
                .done,
            1
        );
        let old = b.create_local_folder(None, "Old")?;
        let local = b.create_local_folder(Some(&old), "Mail 2023")?;
        b.import_into_local(&[eml], &local, &stop)?;
        b.add_user_note(&crate::manage::backend::journal::NoteDraft {
            title: "Plans".into(),
            body: "Archive everything.".into(),
            ..Default::default()
        })?;

        let out = path.join("archive.zip");
        let progress = ArchiveProgress::default();
        let summary = b.export_archive(
            &out,
            &ArchiveOptions::default(),
            &ExtraFiles::default(),
            &progress,
            &stop,
        )?;
        assert_eq!(summary.messages, 2, "{summary:?}");
        assert_eq!(summary.mailboxes, 2);
        assert_eq!(summary.notes, 1);
        assert!(!summary.sealed);
        // POP3's mail is only here: never let go after archiving. Mail the
        // archive downloaded from a server would be (`forget_sources`).
        let kept = b.store.summaries(&a.id, inbox.clone())?;
        assert!(b.store.has_source(&kept[0].id)?);
        assert_eq!(b.store.forget_sources(&[kept[0].id.clone()])?, 1);
        assert!(!b.store.has_source(&kept[0].id)?);
        assert_eq!(
            progress.done.load(Ordering::Relaxed),
            progress.total.load(Ordering::Relaxed)
        );
        let read = |file: crate::sys::fs::File| -> Result<HashMap<String, Vec<u8>>> {
            let mut zip = zip::ZipArchive::new(file)?;
            let mut files = HashMap::new();
            for i in 0..zip.len() {
                let mut f = zip.by_index(i)?;
                let name = f.name().map_err(zip_error)?.to_string();
                let mut bytes = Vec::new();
                f.read_to_end(&mut bytes)?;
                files.insert(name, bytes);
            }
            Ok(files)
        };
        let files = read(crate::sys::fs::File::open(&out)?)?;
        let root = files
            .keys()
            .find(|k| k.ends_with("/manifest.json"))
            .map(|k| k.trim_end_matches("/manifest.json").to_owned())
            .unwrap();
        let inbox_file = format!("{root}/Mail/qa@example.com/{}.mbox", Folder::Inbox.label());
        let mut back = Vec::new();
        super::super::super::archive::read_mbox(&files[&inbox_file][..], |m| {
            back.extend(m);
            Ok(())
        })?;
        assert_eq!(back.len(), 1);
        assert_eq!(back[0].raw, one);
        // The tree kept; the empty parent has no file of its own.
        assert!(
            files.contains_key(&format!("{root}/Local Folders/Old/Mail 2023.mbox")),
            "{:?}",
            files.keys()
        );
        assert!(!files.contains_key(&format!("{root}/Local Folders/Old.mbox")));
        assert!(
            files
                .keys()
                .any(|k| k.ends_with(".ics") && k.contains("/Notes/"))
        );
        assert!(
            files.contains_key(&format!(
                "{root}/Notes/{}/Plans.md",
                t!("manage-journal-notes")
            )),
            "{:?}",
            files.keys()
        );
        let settings = &files[&format!("{root}/settings.{EXTENSION}")];
        let contents = read_settings(settings)?;
        assert_eq!(
            contents.settings.get("theme").map(String::as_str),
            Some("dark")
        );
        let manifest: serde_json::Value =
            serde_json::from_slice(&files[&format!("{root}/manifest.json")])?;
        assert_eq!(manifest["accounts"][0]["email"], "qa@example.com");

        // Sealed: nothing readable in it, and it opens again into the same ZIP.
        let sealed = path.join("archive.picacho-archive");
        let options = ArchiveOptions {
            passphrase: Some(Zeroizing::new("correct horse".into())),
            credentials: false,
        };
        let summary =
            b.export_archive(&sealed, &options, &ExtraFiles::default(), &progress, &stop)?;
        assert!(summary.sealed);
        assert!(is_sealed(&sealed));
        assert!(!is_sealed(&out));
        let bytes = crate::sys::fs::read(&sealed)?;
        assert!(!bytes.windows(16).any(|w| w == b"From the archive"));
        let opened = path.join("opened.zip");
        assert!(open_sealed(&sealed, &opened, "wrong horse!").is_err());
        assert!(!opened.exists());
        open_sealed(&sealed, &opened, "correct horse")?;
        let files = read(crate::sys::fs::File::open(&opened)?)?;
        assert!(
            files
                .keys()
                .any(|k| k.ends_with(&format!("/{}.mbox", Folder::Inbox.label())))
        );

        // Stopped: no file left.
        let stopped = path.join("stopped.zip");
        let stop = AtomicBool::new(true);
        assert!(
            b.export_archive(
                &stopped,
                &ArchiveOptions::default(),
                &ExtraFiles::default(),
                &progress,
                &stop
            )
            .is_err()
        );
        assert!(!stopped.exists());
        assert!(
            crate::sys::fs::read_dir(&path)?
                .flatten()
                .all(|e| !e.file_name().to_string_lossy().ends_with(".partial"))
        );
        drop(b);
        let _ = crate::sys::fs::remove_dir_all(path);
        Ok(())
    }

    fn read_settings(bytes: &[u8]) -> Result<Contents> {
        read(bytes, None)
    }
}
