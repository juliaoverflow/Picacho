use super::*;
use std::io::Cursor;

/// A GGUF header: version 3, no tensors, and `entries` (already encoded).
fn header(entries: &[Vec<u8>]) -> Vec<u8> {
    let mut out = b"GGUF".to_vec();
    out.extend(3u32.to_le_bytes());
    out.extend(0u64.to_le_bytes());
    out.extend((entries.len() as u64).to_le_bytes());
    for e in entries {
        out.extend(e);
    }
    out
}

fn string(s: &str) -> Vec<u8> {
    let mut out = (s.len() as u64).to_le_bytes().to_vec();
    out.extend(s.as_bytes());
    out
}

fn entry(key: &str, kind: u32, value: Vec<u8>) -> Vec<u8> {
    let mut out = string(key);
    out.extend(kind.to_le_bytes());
    out.extend(value);
    out
}

#[test]
fn reads_the_architecture_past_other_metadata() {
    // A u32, a string, an array of strings (a tokenizer's vocabulary) and
    // an array of u32 come before it, as in real files.
    let mut tokens = STRING.to_le_bytes().to_vec();
    tokens.extend(2u64.to_le_bytes());
    tokens.extend(string("<|im_start|>"));
    tokens.extend(string("hello"));
    let mut numbers = 4u32.to_le_bytes().to_vec();
    numbers.extend(3u64.to_le_bytes());
    numbers.extend([0u8; 12]);
    let file = header(&[
        entry("general.alignment", 4, 32u32.to_le_bytes().to_vec()),
        entry("general.name", STRING, string("Qwen3 0.6B")),
        entry("tokenizer.ggml.tokens", ARRAY, tokens),
        entry("tokenizer.ggml.ids", ARRAY, numbers),
        entry("general.architecture", STRING, string("qwen3")),
    ]);
    assert_eq!(architecture(&mut Cursor::new(file)).unwrap(), "qwen3");
}

#[test]
fn refuses_what_isnt_a_gguf_file_it_reads() {
    // Not GGUF, an old or unknown version, cut short, no architecture.
    assert!(architecture(&mut Cursor::new(b"PK\x03\x04rest".to_vec())).is_err());
    let mut v1 = header(&[]);
    v1[4..8].copy_from_slice(&1u32.to_le_bytes());
    assert!(architecture(&mut Cursor::new(v1)).is_err());
    let file = header(&[entry("general.architecture", STRING, string("qwen3"))]);
    assert!(architecture(&mut Cursor::new(file[..file.len() - 2].to_vec())).is_err());
    assert!(architecture(&mut Cursor::new(header(&[]))).is_err());
    // The architecture as a number.
    let file = header(&[entry(
        "general.architecture",
        4,
        7u32.to_le_bytes().to_vec(),
    )]);
    assert!(architecture(&mut Cursor::new(file)).is_err());
    // An unknown value type before it.
    let file = header(&[
        entry("x", 99, vec![]),
        entry("general.architecture", STRING, string("qwen3")),
    ]);
    assert!(architecture(&mut Cursor::new(file)).is_err());
}

#[test]
fn hostile_lengths_are_refused_without_allocating_them() {
    // A key claiming to be 2^63 bytes long.
    let mut file = header(&[]);
    file[16..24].copy_from_slice(&1u64.to_le_bytes());
    file.extend((1u64 << 63).to_le_bytes());
    assert!(architecture(&mut Cursor::new(file)).is_err());
    // An architecture string claiming to be huge.
    let mut value = (u64::MAX).to_le_bytes().to_vec();
    value.extend(b"qwen3");
    let file = header(&[entry("general.architecture", STRING, value)]);
    assert!(architecture(&mut Cursor::new(file)).is_err());
    // An array claiming 2^40 u64 items, and one whose size overflows.
    let mut huge = 10u32.to_le_bytes().to_vec();
    huge.extend((1u64 << 40).to_le_bytes());
    let file = header(&[
        entry("a", ARRAY, huge),
        entry("general.architecture", STRING, string("qwen3")),
    ]);
    assert!(architecture(&mut Cursor::new(file)).is_err());
    // Billions of entries in the header.
    let mut file = header(&[]);
    file[16..24].copy_from_slice(&u64::MAX.to_le_bytes());
    assert!(architecture(&mut Cursor::new(file)).is_err());
}
