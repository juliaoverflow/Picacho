//! AppleSingle and AppleDouble (RFC 1740, application/applefile): a list of
//! a Mac file's forks and details, each at an offset. AppleSingle holds the
//! data fork too; AppleDouble has it in a file (or part) of its own.
use super::mac::{File, MAX_DATA, mac_name};

const SINGLE: u32 = 0x0005_1600;
const DOUBLE: u32 = 0x0005_1607;
/// Version 2, which RFC 1740 describes, and 1, which is laid out the same.
const VERSIONS: [u32; 2] = [0x0002_0000, 0x0001_0000];
/// The magic number, version, filler and number of entries.
const HEADER: usize = 26;
const ENTRY: usize = 12;

const DATA_FORK: u32 = 1;
const RESOURCE_FORK: u32 = 2;
const REAL_NAME: u32 = 3;
const FINDER_INFO: u32 = 9;

pub(super) struct AppleFile<'a> {
    double: bool,
    data: Option<&'a [u8]>,
    name: Option<&'a [u8]>,
    finder: Option<&'a [u8]>,
    /// It has a resource fork with something in it, as it says.
    pub resources: bool,
}

impl<'a> AppleFile<'a> {
    /// `None` where it isn't one, or an entry of use here lies outside it.
    pub fn read(bytes: &'a [u8]) -> Option<Self> {
        let number = |at: usize| -> Option<u32> {
            Some(u32::from_be_bytes(
                bytes.get(at..at.checked_add(4)?)?.try_into().ok()?,
            ))
        };
        let magic = number(0)?;
        if !matches!(magic, SINGLE | DOUBLE) || !VERSIONS.contains(&number(4)?) {
            return None;
        }
        let count = usize::from(u16::from_be_bytes(bytes.get(24..HEADER)?.try_into().ok()?));
        let mut out = Self {
            double: magic == DOUBLE,
            data: None,
            name: None,
            finder: None,
            resources: false,
        };
        for i in 0..count {
            let at = HEADER + i * ENTRY;
            let place = match number(at)? {
                DATA_FORK => &mut out.data,
                REAL_NAME => &mut out.name,
                FINDER_INFO => &mut out.finder,
                RESOURCE_FORK => {
                    out.resources |= number(at + 8)? > 0;
                    continue;
                }
                _ => continue,
            };
            let start = usize::try_from(number(at + 4)?).ok()?;
            let end = start.checked_add(usize::try_from(number(at + 8)?).ok()?)?;
            place.get_or_insert(bytes.get(start..end)?);
        }
        Some(out)
    }
    /// Whether it is an AppleDouble header, whose data fork is elsewhere.
    pub fn is_header(&self) -> bool {
        self.double && self.data.is_none()
    }
    pub fn name(&self) -> Option<String> {
        self.name
            .map(mac_name)
            .filter(|name| !name.trim().is_empty())
    }
    /// The file an AppleSingle holds; `None` where it's only a resource fork.
    pub fn file(&self) -> Option<File> {
        let data = self.data.filter(|d| !d.is_empty() && d.len() <= MAX_DATA)?;
        Some(File {
            name: self.name().unwrap_or_default(),
            kind: self
                .finder
                .and_then(|f| f.get(..4))
                .and_then(|k| k.try_into().ok()),
            data: data.to_vec(),
        })
    }
}

/// An AppleSingle or AppleDouble file of these entries, for tests.
#[cfg(test)]
pub(crate) fn encode(double: bool, entries: &[(u32, &[u8])]) -> Vec<u8> {
    let mut out = if double { DOUBLE } else { SINGLE }.to_be_bytes().to_vec();
    out.extend_from_slice(&VERSIONS[0].to_be_bytes());
    out.extend_from_slice(&[0; 16]);
    out.extend_from_slice(&(entries.len() as u16).to_be_bytes());
    let mut at = HEADER + ENTRY * entries.len();
    for (id, bytes) in entries {
        for n in [*id, at as u32, bytes.len() as u32] {
            out.extend_from_slice(&n.to_be_bytes());
        }
        at += bytes.len();
    }
    for (_, bytes) in entries {
        out.extend_from_slice(bytes);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_single_file_gives_its_data_fork_and_name() {
        let bytes = encode(
            false,
            &[
                (2, b"resources"),
                (REAL_NAME, b"R\x8esum\x8e.pdf"),
                (FINDER_INFO, b"PDF CARO\0\0\0\0\0\0\0\0"),
                (DATA_FORK, b"%PDF-1.4"),
            ],
        );
        let read = AppleFile::read(&bytes).unwrap();
        assert!(!read.is_header());
        let file = read.file().unwrap();
        assert_eq!(file.name, "Résumé.pdf");
        assert_eq!(file.kind, Some(*b"PDF "));
        assert_eq!(file.data, b"%PDF-1.4");
    }

    #[test]
    fn a_header_has_no_file_of_its_own() {
        let bytes = encode(true, &[(2, b"resources"), (REAL_NAME, b"a")]);
        let read = AppleFile::read(&bytes).unwrap();
        assert!(read.is_header() && read.file().is_none());
        assert_eq!(read.name().as_deref(), Some("a"));
        // An AppleSingle of a resource fork alone, and of an empty data fork.
        for entries in [&[(2, &b"icons"[..])][..], &[(DATA_FORK, &b""[..])]] {
            let bytes = encode(false, entries);
            assert!(AppleFile::read(&bytes).unwrap().file().is_none());
        }
    }

    #[test]
    fn what_lies_outside_the_file_isnt_read() {
        let good = encode(false, &[(DATA_FORK, b"data"), (REAL_NAME, b"name")]);
        for cut in 0..good.len() {
            assert!(AppleFile::read(&good[..cut]).is_none(), "{cut}");
        }
        for at in 0..good.len() {
            for value in [0, 0x7f, 0xff] {
                let mut bad = good.clone();
                bad[at] = value;
                if let Some(read) = AppleFile::read(&bad) {
                    let _ = read.file();
                }
            }
        }
        // More entries than there is room for.
        let mut many = good.clone();
        many[24..26].copy_from_slice(&[0xff, 0xff]);
        assert!(AppleFile::read(&many).is_none());
        assert!(AppleFile::read(b"%PDF-1.4").is_none());
    }
}
