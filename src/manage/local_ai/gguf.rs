//! Reading a GGUF file's header, to tell a downloaded language model is one
//! Picacho runs before keeping it: the magic, the version, and the
//! architecture its metadata names. Only the header is read (a few
//! kilobytes, then seeking past what isn't needed), never the weights, and
//! every length is bounded, so a damaged or hostile file can't make it
//! allocate or loop without end.
use anyhow::{Result, bail, ensure};
use std::io::{Read, Seek, SeekFrom};

/// The file's first bytes: "GGUF".
const MAGIC: &[u8; 4] = b"GGUF";
/// The longest metadata key (llama.cpp's own limit is far below it).
const LONGEST_KEY: u64 = 64 * 1024;
/// The longest string value read; longer ones are skipped, never read.
const LONGEST_VALUE: u64 = 1024;
/// The most metadata entries and array items taken as real.
const MOST_ENTRIES: u64 = 1 << 24;

/// Metadata value types, as GGUF numbers them.
const STRING: u32 = 8;
const ARRAY: u32 = 9;

/// The architecture a GGUF file's metadata names (`general.architecture`:
/// "qwen3", "llama"…).
pub fn architecture(file: &mut (impl Read + Seek)) -> Result<String> {
    let mut magic = [0u8; 4];
    file.read_exact(&mut magic)?;
    ensure!(&magic == MAGIC, "not a GGUF file");
    let version = u32(file)?;
    // Version 1 counted in 32 bits; nothing current writes it.
    ensure!(
        matches!(version, 2 | 3),
        "GGUF version {version} isn't supported"
    );
    let tensors = u64(file)?;
    let entries = u64(file)?;
    ensure!(
        tensors <= MOST_ENTRIES && entries <= MOST_ENTRIES,
        "the GGUF header is damaged"
    );
    for _ in 0..entries {
        let key_len = u64(file)?;
        ensure!(key_len <= LONGEST_KEY, "the GGUF header is damaged");
        let mut key = vec![0u8; key_len as usize];
        file.read_exact(&mut key)?;
        let kind = u32(file)?;
        if key == b"general.architecture" {
            ensure!(kind == STRING, "the GGUF architecture isn't a string");
            let len = u64(file)?;
            ensure!(len <= LONGEST_VALUE, "the GGUF architecture is too long");
            let mut value = vec![0u8; len as usize];
            file.read_exact(&mut value)?;
            return Ok(String::from_utf8(value)?);
        }
        skip(file, kind, 0)?;
    }
    bail!("the GGUF file names no architecture")
}

/// Moves past a value of type `kind`, without reading it in.
fn skip(file: &mut (impl Read + Seek), kind: u32, depth: u8) -> Result<()> {
    match fixed(kind) {
        Some(size) => {
            file.seek(SeekFrom::Current(size))?;
        }
        None if kind == STRING => {
            let len = u64(file)?;
            let len = i64::try_from(len).map_err(|_| anyhow::anyhow!("damaged GGUF string"))?;
            file.seek(SeekFrom::Current(len))?;
        }
        None if kind == ARRAY => {
            // Arrays of arrays exist in the format, not deeper ones.
            ensure!(depth < 2, "the GGUF header is damaged");
            let item = u32(file)?;
            let count = u64(file)?;
            ensure!(count <= MOST_ENTRIES, "the GGUF header is damaged");
            match fixed(item) {
                Some(size) => {
                    let bytes = size
                        .checked_mul(count as i64)
                        .ok_or_else(|| anyhow::anyhow!("damaged GGUF array"))?;
                    file.seek(SeekFrom::Current(bytes))?;
                }
                None => {
                    for _ in 0..count {
                        skip(file, item, depth + 1)?;
                    }
                }
            }
        }
        None => bail!("unknown GGUF value type {kind}"),
    }
    Ok(())
}

/// The size of a fixed-size value type, in bytes.
fn fixed(kind: u32) -> Option<i64> {
    Some(match kind {
        0 | 1 | 7 => 1, // u8, i8, bool
        2 | 3 => 2,     // u16, i16
        4..=6 => 4,     // u32, i32, f32
        10..=12 => 8,   // u64, i64, f64
        _ => return None,
    })
}

fn u32(file: &mut impl Read) -> Result<u32> {
    let mut b = [0u8; 4];
    file.read_exact(&mut b)?;
    Ok(u32::from_le_bytes(b))
}

fn u64(file: &mut impl Read) -> Result<u64> {
    let mut b = [0u8; 8];
    file.read_exact(&mut b)?;
    Ok(u64::from_le_bytes(b))
}

#[cfg(test)]
#[path = "gguf_tests.rs"]
mod tests;
