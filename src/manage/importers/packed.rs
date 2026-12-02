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
    let mut file = std::fs::File::open(path).ok()?;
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
pub(super) fn open_zip(path: &Path) -> Result<zip::ZipArchive<BufReader<std::fs::File>>> {
    let file = BufReader::new(std::fs::File::open(path)?);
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

/// A tar archive's entries read in order, gunzipped first where `gz`
/// (several gzip members one after the other, as some tools write, read
/// as one).
fn tar_archive(path: &Path, gz: bool) -> Result<tar::Archive<Box<dyn Read>>> {
    let file = BufReader::new(std::fs::File::open(path)?);
    let reader: Box<dyn Read> = if gz {
        Box::new(BufReader::new(flate2::read::MultiGzDecoder::new(file)))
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
                let mut f = BufReader::new(std::fs::File::open(file)?);
                read(&mut f)
            }
            Self::Zip { file, entry } => {
                let mut archive = open_zip(file)?;
                let index = zip_index(&archive, entry)
                    .context(t!("manage-importers-archive-entry-gone"))?;
                let mut found = archive.by_index(index).map_err(|e| {
                    anyhow::anyhow!(t!(
                        "manage-importers-archive-unreadable",
                        error = e.to_string()
                    ))
                })?;
                ensure!(!found.encrypted(), t!("manage-importers-archive-encrypted"));
                read(&mut found)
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
    /// its header said).
    pub(super) fn read_all(&self, most: usize) -> Result<Vec<u8>> {
        self.with_reader(|r| read_bounded(r, most))
    }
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
        let mut zip = zip::ZipWriter::new(std::fs::File::create(path)?);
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
            std::fs::File::create(path)?,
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
        let dir = std::env::temp_dir().join(format!("picacho-packed-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir)?;
        let zip = dir.join("a.zip");
        write_zip(&zip, &[("x/one.txt", b"one"), ("./two.txt", b"two two")])?;
        let tgz = dir.join("a.tgz");
        write_tgz(&tgz, &[("x/one.txt", b"one"), ("two.txt", b"two two")])?;
        let plain = dir.join("plain.txt");
        std::fs::write(&plain, "plain")?;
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
        let _ = std::fs::remove_dir_all(dir);
        Ok(())
    }
}
