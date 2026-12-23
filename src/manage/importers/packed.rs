//! Archives other apps and services export, read where they are, an entry
//! at a time and never unpacked onto the disk: Outlook for Mac's `.olm`
//! files and Google Takeout's `.zip` downloads (ZIP, with ZIP64), and
//! Takeout's `.tgz` (tar, gzipped). A `Packed` names one file inside one
//! (or a plain file), for reading again when it's imported.
//!
//! Archives come from anywhere: every entry is read through a bound (what
//! its header says is not trusted), names are only ever looked up and
//! shown (never joined to a path written to), and the number of entries
//! an archive may list is bounded. A panic in a reader (a crafted file)
//! is an error, through `guarded`.
use super::*;
use std::io::{BufReader, Read};

/// The most entries an archive is read with: Outlook for Mac writes a
/// file per message and per attachment, so a large mailbox has hundreds
/// of thousands.
pub(super) const MAX_ENTRIES: usize = 4_000_000;

/// A file to read: on its own, or inside an archive.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Packed {
    /// A file on its own (an mbox, a vCard, an iCalendar file).
    File(PathBuf),
    /// An entry of a ZIP archive, by its name there.
    Zip { file: PathBuf, entry: String },
    /// An entry of a tar archive (gzipped or not), by its name there.
    Tar { file: PathBuf, entry: String },
}

/// What kind of archive a file is, from its first bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Zip,
    Tar,
    TarGz,
}

/// The kind of archive `path` is, `None` when it's none of them (or can't
/// be read).
pub(super) fn kind_of(path: &Path) -> Option<Kind> {
    let mut start = [0u8; 512];
    let mut file = crate::sys::fs::File::open(path).ok()?;
    let mut read = 0;
    while read < start.len() {
        match file.read(&mut start[read..]) {
            Ok(0) => break,
            Ok(n) => read += n,
            Err(_) => return None,
        }
    }
    let start = &start[..read];
    if start.starts_with(b"PK\x03\x04") || start.starts_with(b"PK\x05\x06") {
        Some(Kind::Zip)
    } else if start.starts_with(&[0x1f, 0x8b]) {
        Some(Kind::TarGz)
    } else if start.len() >= 262 && &start[257..262] == b"ustar" {
        Some(Kind::Tar)
    } else {
        None
    }
}

/// An entry's name as both archive formats are read here: `/` between
/// folders, without a leading `./` or `/`.
pub(super) fn normalized(name: &str) -> String {
    let name = name.replace('\\', "/");
    let mut name = name.as_str();
    loop {
        if let Some(rest) = name.strip_prefix("./") {
            name = rest;
        } else if let Some(rest) = name.strip_prefix('/') {
            name = rest;
        } else {
            break;
        }
    }
    name.to_owned()
}

/// A ZIP archive opened for reading, refusing one listing more entries
/// than `MAX_ENTRIES`.
pub(super) fn open_zip(path: &Path) -> Result<zip::ZipArchive<BufReader<crate::sys::fs::File>>> {
    let file = BufReader::new(crate::sys::fs::File::open(path)?);
    let archive = zip::ZipArchive::new(file).map_err(|e| {
        anyhow::anyhow!(t!(
            "manage-importers-archive-unreadable",
            error = e.to_string()
        ))
    })?;
    ensure!(
        archive.len() <= MAX_ENTRIES,
        t!(
            "manage-importers-archive-unreadable",
            error = "too many entries"
        )
    );
    Ok(archive)
}

/// The index of the ZIP archive's entry `name` (as `normalized`): by its
/// name as written, else by going through the names (an archive that
/// writes them `./like/this`).
pub(super) fn zip_index<R: Read + std::io::Seek>(
    archive: &zip::ZipArchive<R>,
    name: &str,
) -> Option<usize> {
    archive.index_for_name(name).or_else(|| {
        archive
            .file_names()
            .position(|n| n.is_ok_and(|n| normalized(&n) == name))
    })
}

/// The most a gzipped tar (or a ZIP's entry) may inflate to, for each
/// byte of it: Takeout's
/// mail, contacts and calendars compress a few times over, pictures not
/// at all; a gzip bomb, a thousand times and more.
const MAX_GZ_RATIO: u64 = 100;
/// What any gzipped tar (or a ZIP's entry) may inflate to, however small.
const MIN_GZ_INFLATED: u64 = 1 << 30;

/// Reads `inner` up to `left` bytes, then fails: an archive inflating past
/// what it could hold is a bomb, and reading it on (to reach an entry, or
/// past entries left unread) would take as long as it can.
pub(super) struct Bounded<R> {
    inner: R,
    left: u64,
}

impl<R> Bounded<R> {
    pub(super) fn new(inner: R, most: u64) -> Self {
        Self { inner, left: most }
    }
}

impl<R: Read> Read for Bounded<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        if self.left == 0 {
            // At the bound: the end, or more than allowed.
            let mut probe = [0u8; 1];
            return match self.inner.read(&mut probe)? {
                0 => Ok(0),
                _ => Err(std::io::Error::other(
                    t!("manage-importers-archive-entry-too-large").to_owned(),
                )),
            };
        }
        let want = buf
            .len()
            .min(usize::try_from(self.left).unwrap_or(usize::MAX));
        let n = self.inner.read(&mut buf[..want])?;
        self.left -= n as u64;
        Ok(n)
    }
}

/// A tar archive's entries read in order, gunzipped first where `gz`
/// (several gzip members one after the other, as some tools write, read
/// as one), inflating to at most `MAX_GZ_RATIO` times its size.
fn tar_archive(path: &Path, gz: bool) -> Result<tar::Archive<Box<dyn Read>>> {
    let opened = crate::sys::fs::File::open(path)?;
    let size = opened.metadata().map_or(0, |m| m.len());
    let file = BufReader::new(opened);
    let reader: Box<dyn Read> = if gz {
        let most = size.saturating_mul(MAX_GZ_RATIO).max(MIN_GZ_INFLATED);
        Box::new(BufReader::new(Bounded::new(
            flate2::read::MultiGzDecoder::new(file),
            most,
        )))
    } else {
        Box::new(file)
    };
    Ok(tar::Archive::new(reader))
}

impl Packed {
    /// Its name for showing: the entry's last part, or the file's.
    pub fn label(&self) -> String {
        match self {
            Self::File(file) => file_label(file),
            Self::Zip { entry, .. } | Self::Tar { entry, .. } => entry
                .rsplit('/')
                .find(|p| !p.is_empty())
                .unwrap_or(entry)
                .to_owned(),
        }
    }

    /// Hands its content to `read`, as a stream (a ZIP entry inflated as
    /// it's read; a tar's read through to it).
    pub(super) fn with_reader<T>(
        &self,
        read: impl FnOnce(&mut dyn Read) -> Result<T>,
    ) -> Result<T> {
        match self {
            Self::File(file) => {
                let mut f = BufReader::new(crate::sys::fs::File::open(file)?);
                read(&mut f)
            }
            Self::Zip { file, entry } => {
                let mut archive = open_zip(file)?;
                let index = zip_index(&archive, entry)
                    .context(t!("manage-importers-archive-entry-gone"))?;
                let found = archive.by_index(index).map_err(|e| {
                    anyhow::anyhow!(t!(
                        "manage-importers-archive-unreadable",
                        error = e.to_string()
                    ))
                })?;
                ensure!(!found.encrypted(), t!("manage-importers-archive-encrypted"));
                // Inflating to no more than a gzipped tar may: a small
                // entry can otherwise inflate a thousand times over.
                let most = found
                    .compressed_size()
                    .saturating_mul(MAX_GZ_RATIO)
                    .max(MIN_GZ_INFLATED);
                read(&mut Bounded::new(found, most))
            }
            Self::Tar { file, entry } => {
                let gz = kind_of(file) == Some(Kind::TarGz);
                let mut archive = tar_archive(file, gz)?;
                for item in archive.entries()? {
                    let mut item = item?;
                    if !item.header().entry_type().is_file() {
                        continue;
                    }
                    let name = normalized(&String::from_utf8_lossy(&item.path_bytes()));
                    if name == *entry {
                        return read(&mut item);
                    }
                }
                bail!(t!("manage-importers-archive-entry-gone"))
            }
        }
    }

    /// Its whole content, refused when larger than `most` bytes (whatever
    /// its header said). A tar's entry kept as it was looked at (`keep`)
    /// is taken from there, rather than read through the archive again.
    pub(super) fn read_all(&self, most: usize) -> Result<Vec<u8>> {
        if let Some(bytes) = kept(self) {
            ensure!(
                bytes.len() <= most,
                t!("manage-importers-archive-entry-too-large")
            );
            return Ok(bytes.to_vec());
        }
        self.with_reader(|r| read_bounded(r, most))
    }
}

/// The most of tar archives' small entries kept (`keep`), all together,
/// and the largest one kept.
const MAX_KEPT: usize = 96 * 1024 * 1024;
const MAX_KEPT_ENTRY: usize = 16 * 1024 * 1024;

/// How long kept entries stay once nothing reads or keeps any: they're
/// for importing what was just looked at, and hold its contacts and
/// calendars in the clear.
const KEPT_FOR: std::time::Duration = std::time::Duration::from_secs(10 * 60);

/// A tar archive (by its path, size and time) and an entry's name.
type KeptKey = (PathBuf, u64, Option<web_time::SystemTime>, String);

/// Small entries of tar archives, as they were read while looked at: a tar
/// (a Takeout's `.tgz`) can only be read from its start, so reading each
/// of its entries again to import it inflated the archive up to it each
/// time. Oldest first, with when they were last used.
struct Kept {
    entries: std::collections::VecDeque<(KeptKey, Arc<Vec<u8>>)>,
    used: Option<web_time::Instant>,
}
static KEPT: std::sync::Mutex<Kept> = std::sync::Mutex::new(Kept {
    entries: std::collections::VecDeque::new(),
    used: None,
});

/// Lets go of the entries kept: all of them, or (`idle_only`) only once
/// none was used for `KEPT_FOR`.
/// Returns whether any are still kept.
pub(super) fn forget_kept(idle_only: bool) -> bool {
    let mut kept = KEPT.lock().unwrap_or_else(|e| e.into_inner());
    if idle_only && kept.used.is_some_and(|at| at.elapsed() < KEPT_FOR) {
        return !kept.entries.is_empty();
    }
    kept.entries = std::collections::VecDeque::new();
    kept.used = None;
    false
}

/// Whether something used now is idle (`KEPT_FOR` unused) at `used`.
pub(super) fn idle(used: web_time::Instant) -> bool {
    used.elapsed() >= KEPT_FOR
}

fn kept_key(source: &Packed) -> Option<KeptKey> {
    let Packed::Tar { file, entry } = source else {
        return None;
    };
    let meta = crate::sys::fs::metadata(file).ok()?;
    Some((
        file.clone(),
        meta.len(),
        meta.modified().ok(),
        entry.clone(),
    ))
}

/// Keeps `bytes`, `source`'s whole content just read, if it is a tar's
/// entry small enough (see `KEPT`).
pub(super) fn keep(source: &Packed, bytes: &[u8]) {
    if bytes.len() > MAX_KEPT_ENTRY {
        return;
    }
    let Some(key) = kept_key(source) else {
        return;
    };
    // Let go once idle in whichever process keeps them (the window's
    // imports too, which the background check's upkeep doesn't reach).
    super::watch_kept();
    let mut guard = KEPT.lock().unwrap_or_else(|e| e.into_inner());
    guard.used = Some(web_time::Instant::now());
    let kept = &mut guard.entries;
    kept.retain(|(k, _)| *k != key);
    kept.push_back((key, Arc::new(bytes.to_vec())));
    let mut total: usize = kept.iter().map(|(_, b)| b.len()).sum();
    while total > MAX_KEPT {
        let Some((_, gone)) = kept.pop_front() else {
            break;
        };
        total -= gone.len();
    }
}

fn kept(source: &Packed) -> Option<Arc<Vec<u8>>> {
    let key = kept_key(source)?;
    let mut kept = KEPT.lock().unwrap_or_else(|e| e.into_inner());
    let found = kept
        .entries
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, b)| b.clone());
    if found.is_some() {
        kept.used = Some(web_time::Instant::now());
    }
    found
}

/// All of `r`, refused when it's more than `most` bytes.
pub(super) fn read_bounded(r: &mut dyn Read, most: usize) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    r.take(most as u64 + 1).read_to_end(&mut out)?;
    ensure!(
        out.len() <= most,
        t!("manage-importers-archive-entry-too-large")
    );
    Ok(out)
}

/// One file of an archive, as `visit` hands it over.
pub(super) struct Entry<'a> {
    /// Its name in the archive, `normalized`.
    pub name: &'a str,
    /// Its size as the archive says (a ZIP's central directory, a tar's
    /// header): for passing over what's too large without reading it,
    /// never trusted as a bound for reading.
    pub size: u64,
}

/// Hands each file of the archive `path` (of kind `kind`) to `each`, in
/// the archive's order, with a stream of its content that `each` may read
/// or leave. Folders, links and encrypted entries are passed over.
pub(super) fn visit(
    path: &Path,
    kind: Kind,
    each: &mut dyn FnMut(&Entry<'_>, &mut dyn Read) -> Result<()>,
) -> Result<()> {
    match kind {
        Kind::Zip => {
            let mut archive = open_zip(path)?;
            for i in 0..archive.len() {
                let mut file = match archive.by_index(i) {
                    Ok(f) => f,
                    // One entry's damage doesn't keep the rest from being read.
                    Err(zip::result::ZipError::UnsupportedArchive(_)) => continue,
                    Err(e) => {
                        bail!(t!(
                            "manage-importers-archive-unreadable",
                            error = e.to_string()
                        ))
                    }
                };
                if file.is_dir() || file.encrypted() {
                    continue;
                }
                let Ok(name) = file.name().map(|n| normalized(&n)) else {
                    continue;
                };
                let size = file.size();
                each(&Entry { name: &name, size }, &mut file)?;
            }
            Ok(())
        }
        Kind::Tar | Kind::TarGz => {
            let mut archive = tar_archive(path, kind == Kind::TarGz)?;
            for (seen, item) in archive.entries()?.enumerate() {
                ensure!(
                    seen < MAX_ENTRIES,
                    t!(
                        "manage-importers-archive-unreadable",
                        error = "too many entries"
                    )
                );
                let mut item = item.map_err(|e| {
                    anyhow::anyhow!(t!(
                        "manage-importers-archive-unreadable",
                        error = e.to_string()
                    ))
                })?;
                if !item.header().entry_type().is_file() {
                    continue;
                }
                let name = normalized(&String::from_utf8_lossy(&item.path_bytes()));
                let size = item.header().size().unwrap_or(0);
                each(&Entry { name: &name, size }, &mut item)?;
            }
            Ok(())
        }
    }
}

/// The packed source an archive's entry `name` is.
pub(super) fn entry_of(path: &Path, kind: Kind, name: &str) -> Packed {
    match kind {
        Kind::Zip => Packed::Zip {
            file: path.to_owned(),
            entry: name.to_owned(),
        },
        Kind::Tar | Kind::TarGz => Packed::Tar {
            file: path.to_owned(),
            entry: name.to_owned(),
        },
    }
}

/// How many times `needle` is in `start` and what's left of `rest`, read
/// through a piece at a time.
/// No more than `most` bytes are read in all (what would be refused when
/// imported isn't counted through: an archive's entry that inflates
/// without end ends there).
pub(super) fn count_in(
    start: &[u8],
    rest: &mut dyn std::io::Read,
    needle: &[u8],
    most: usize,
) -> usize {
    let finder = memchr::memmem::Finder::new(needle);
    let mut count = 0;
    let mut carry: Vec<u8> = start.to_vec();
    let mut total = start.len();
    let mut buf = vec![0u8; 256 * 1024];
    loop {
        count += finder.find_iter(&carry).count();
        if total >= most {
            break;
        }
        // Keep the end, in case the needle is split between pieces.
        let keep = carry.len().min(needle.len().saturating_sub(1));
        let tail = carry[carry.len() - keep..].to_vec();
        let want = buf.len().min(most - total);
        let n = match rest.read(&mut buf[..want]) {
            Ok(0) | Err(_) => break,
            Ok(n) => n,
        };
        total += n;
        carry = tail;
        carry.extend_from_slice(&buf[..n]);
    }
    count
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use std::io::Write as _;

    /// A ZIP archive at `path` holding `files` (name, content), deflated.
    pub(crate) fn write_zip(path: &Path, files: &[(&str, &[u8])]) -> Result<()> {
        let mut zip = zip::ZipWriter::new(crate::sys::fs::File::create(path)?);
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        for (name, content) in files {
            zip.start_file(*name, options)?;
            zip.write_all(content)?;
        }
        zip.finish()?;
        Ok(())
    }

    /// A gzipped tar archive at `path` holding `files`.
    pub(crate) fn write_tgz(path: &Path, files: &[(&str, &[u8])]) -> Result<()> {
        let gz = flate2::write::GzEncoder::new(
            crate::sys::fs::File::create(path)?,
            flate2::Compression::fast(),
        );
        let mut tar = tar::Builder::new(gz);
        for (name, content) in files {
            let mut header = tar::Header::new_gnu();
            header.set_size(content.len() as u64);
            header.set_mode(0o644);
            header.set_cksum();
            tar.append_data(&mut header, name, *content)?;
        }
        tar.into_inner()?.finish()?;
        Ok(())
    }

    #[test]
    fn archives_are_read_in_place_and_bounded() -> Result<()> {
        let dir = crate::sys::temp_dir().join(format!("picacho-packed-{}", uuid::Uuid::new_v4()));
        crate::sys::fs::create_dir_all(&dir)?;
        let zip = dir.join("a.zip");
        write_zip(&zip, &[("x/one.txt", b"one"), ("./two.txt", b"two two")])?;
        let tgz = dir.join("a.tgz");
        write_tgz(&tgz, &[("x/one.txt", b"one"), ("two.txt", b"two two")])?;
        let plain = dir.join("plain.txt");
        crate::sys::fs::write(&plain, "plain")?;
        assert_eq!(kind_of(&zip), Some(Kind::Zip));
        assert_eq!(kind_of(&tgz), Some(Kind::TarGz));
        assert_eq!(kind_of(&plain), None);
        for (path, kind) in [(&zip, Kind::Zip), (&tgz, Kind::TarGz)] {
            let mut seen = Vec::new();
            visit(path, kind, &mut |e, r| {
                let mut text = String::new();
                r.read_to_string(&mut text)?;
                seen.push((e.name.to_owned(), e.size, text));
                Ok(())
            })?;
            assert_eq!(
                seen,
                [
                    ("x/one.txt".to_owned(), 3, "one".to_owned()),
                    ("two.txt".to_owned(), 7, "two two".to_owned())
                ]
            );
            let two = entry_of(path, kind, "two.txt");
            assert_eq!(two.read_all(7)?, b"two two");
            // More than allowed: refused, whatever the header says.
            assert!(two.read_all(6).is_err());
            assert_eq!(two.label(), "two.txt");
            assert!(entry_of(path, kind, "missing").read_all(10).is_err());
        }
        assert_eq!(Packed::File(plain).read_all(10)?, b"plain");
        assert_eq!(normalized("./a\\b/c"), "a/b/c");
        assert_eq!(normalized("//x"), "x");
        let _ = crate::sys::fs::remove_dir_all(dir);
        Ok(())
    }

    /// What inflates past its bound fails, rather than reading on.
    #[test]
    fn inflating_stops_at_its_bound() {
        let mut exact = Bounded::new(std::io::Cursor::new(vec![1u8; 100]), 100);
        let mut out = Vec::new();
        assert!(exact.read_to_end(&mut out).is_ok());
        assert_eq!(out.len(), 100);
        let mut over = Bounded::new(std::io::Cursor::new(vec![1u8; 101]), 100);
        let mut out = Vec::new();
        assert!(over.read_to_end(&mut out).is_err());
        assert_eq!(out.len(), 100);
    }

    /// A tar's entry kept as it was looked at is read from there; one whose
    /// archive changed since isn't.
    #[test]
    fn kept_entries_are_read_again_from_memory() -> Result<()> {
        let dir = crate::sys::temp_dir().join(format!("picacho-kept-{}", std::process::id()));
        crate::sys::fs::create_dir_all(&dir)?;
        let path = dir.join("t.tgz");
        write_tgz(&path, &[("a.ics", b"BEGIN:VEVENT")])?;
        let source = Packed::Tar {
            file: path.clone(),
            entry: "a.ics".into(),
        };
        keep(&source, b"kept copy");
        assert_eq!(source.read_all(100)?, b"kept copy");
        assert!(source.read_all(3).is_err());
        // Written again (another size): read from the archive.
        write_tgz(&path, &[("a.ics", b"BEGIN:VEVENT BEGIN:VTODO")])?;
        assert_eq!(source.read_all(100)?, b"BEGIN:VEVENT BEGIN:VTODO");
        let _ = crate::sys::fs::remove_dir_all(&dir);
        Ok(())
    }
}
