//! MacBinary (the MacBinary II standard of 1987, and III's signature): a
//! Mac file in one, a 128-byte header before its data fork and its
//! resource fork.
use super::binhex::crc;
use super::mac::mac_name;

const HEADER: usize = 128;
/// The largest fork the standard allows without a checksum to go by.
const MOST_UNCHECKED: usize = 0x7F_FFFF;

pub(super) struct MacBinary<'a> {
    pub(super) name: String,
    pub(super) kind: [u8; 4],
    pub(super) data: &'a [u8],
    /// How long its resource fork is.
    pub(super) resources: usize,
}

/// The file in `bytes`; `None` where it isn't MacBinary, or has no data fork.
pub(super) fn read(bytes: &[u8]) -> Option<MacBinary<'_>> {
    let (header, rest) = bytes.split_at_checked(HEADER)?;
    let number = |at: usize| -> Option<usize> {
        let four: [u8; 4] = header.get(at..at + 4)?.try_into().ok()?;
        usize::try_from(u32::from_be_bytes(four)).ok()
    };
    let named = usize::from(header[1]);
    if header[0] != 0 || header[74] != 0 || !(1..=63).contains(&named) {
        return None;
    }
    let (data, resources) = (number(83)?, number(87)?);
    let sum = header[..124].iter().fold(0, |sum, &b| crc(sum, b));
    let second = sum.to_be_bytes() == header[124..126] || &header[102..106] == b"mBIN";
    // The first MacBinary has no checksum: what it leaves empty says so.
    let first = header[82] == 0
        && header[101..126].iter().all(|&b| b == 0)
        && data.max(resources) <= MOST_UNCHECKED;
    if !second && !first {
        return None;
    }
    // A second header, in whole blocks.
    let more = usize::from(u16::from_be_bytes([header[120], header[121]]));
    let start = more.next_multiple_of(HEADER);
    let data = rest
        .get(start..start.checked_add(data)?)
        .filter(|d| !d.is_empty())?;
    Some(MacBinary {
        name: mac_name(&header[2..2 + named]),
        kind: header[65..69].try_into().ok()?,
        data,
        resources,
    })
}

/// A MacBinary II file, for tests.
#[cfg(test)]
pub(super) fn encode(name: &[u8], kind: &[u8; 4], data: &[u8], resources: &[u8]) -> Vec<u8> {
    let mut out = vec![0; HEADER];
    out[1] = name.len() as u8;
    out[2..2 + name.len()].copy_from_slice(name);
    out[65..69].copy_from_slice(kind);
    out[83..87].copy_from_slice(&(data.len() as u32).to_be_bytes());
    out[87..91].copy_from_slice(&(resources.len() as u32).to_be_bytes());
    out[122..124].copy_from_slice(&[129, 129]);
    let sum = out[..124].iter().fold(0, |sum, &b| crc(sum, b));
    out[124..126].copy_from_slice(&sum.to_be_bytes());
    for fork in [data, resources] {
        out.extend_from_slice(fork);
        out.resize(out.len().next_multiple_of(HEADER), 0);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_data_fork_comes_out() {
        let bytes = encode(b"R\x8esum\x8e", b"PDF ", b"%PDF-1.4", b"icons");
        let file = read(&bytes).unwrap();
        assert_eq!(file.name, "Résumé");
        assert_eq!(&file.kind, b"PDF ");
        assert_eq!(file.data, b"%PDF-1.4");
        // The first version: no checksum, no version numbers.
        let mut first = bytes.clone();
        first[122..126].fill(0);
        assert_eq!(read(&first).unwrap().data, b"%PDF-1.4");
        // A header after the header.
        let mut second = encode(b"a", b"TEXT", b"data", b"");
        second[121] = 5;
        let sum = second[..124].iter().fold(0, |s, &b| crc(s, b));
        second[124..126].copy_from_slice(&sum.to_be_bytes());
        second.splice(HEADER..HEADER, [7; HEADER]);
        assert_eq!(read(&second).unwrap().data, b"data");
    }

    #[test]
    fn what_isnt_macbinary_isnt_read() {
        let good = encode(b"a", b"TEXT", b"data", b"");
        for cut in 0..HEADER + 4 {
            assert!(read(&good[..cut]).is_none(), "{cut}");
        }
        // Any byte of the header changed: the checksum says so.
        for at in 0..124 {
            let mut bad = good.clone();
            bad[at] ^= 0x41;
            assert!(read(&bad).is_none(), "{at}");
        }
        assert!(read(&encode(b"a", b"rsrc", b"", b"icons")).is_none());
        assert!(read(&[0; 256]).is_none());
        let mut huge = good.clone();
        huge[83..87].fill(0xFF);
        let sum = huge[..124].iter().fold(0, |s, &b| crc(s, b));
        huge[124..126].copy_from_slice(&sum.to_be_bytes());
        assert!(read(&huge).is_none());
    }
}
