//! A SentencePiece unigram tokenizer for Marian (OPUS-MT) models, without
//! the C++ library or the `tokenizers` crate: the pieces and scores read
//! from `source.spm`, Viterbi segmentation, and Marian's shared
//! `vocab.json` for ids. Also built into `models/translation/tool`.
use anyhow::{Context, Result, bail};
use std::collections::HashMap;
use unicode_normalization::UnicodeNormalization;

const SPACE: char = '\u{2581}'; // ▁

pub struct Unigram {
    scores: HashMap<String, f32>,
    longest: usize,
    unknown_score: f32,
}

/// One protobuf varint at `at`, and where the next field starts.
fn varint(bytes: &[u8], at: &mut usize) -> Result<u64> {
    let mut value = 0u64;
    for shift in (0..64).step_by(7) {
        let b = *bytes.get(*at).context("truncated varint")?;
        *at += 1;
        value |= u64::from(b & 0x7f) << shift;
        if b & 0x80 == 0 {
            return Ok(value);
        }
    }
    bail!("varint too long")
}

/// One protobuf field: its number, wire type, payload (length-delimited and
/// fixed-size fields) and value (varints).
type Field<'a> = (u64, u8, &'a [u8], u64);

/// Each field of one protobuf message.
fn fields(bytes: &[u8]) -> Result<Vec<Field<'_>>> {
    let mut out = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        let key = varint(bytes, &mut at)?;
        let (number, wire) = (key >> 3, (key & 7) as u8);
        match wire {
            0 => {
                let v = varint(bytes, &mut at)?;
                out.push((number, wire, &bytes[at..at], v));
            }
            1 => {
                out.push((number, wire, bytes.get(at..at + 8).context("truncated")?, 0));
                at += 8;
            }
            2 => {
                let len = varint(bytes, &mut at)? as usize;
                out.push((
                    number,
                    wire,
                    bytes.get(at..at + len).context("truncated")?,
                    0,
                ));
                at += len;
            }
            5 => {
                out.push((number, wire, bytes.get(at..at + 4).context("truncated")?, 0));
                at += 4;
            }
            _ => bail!("unsupported wire type {wire}"),
        }
    }
    Ok(out)
}

impl Unigram {
    /// Reads a SentencePiece model (`ModelProto`: field 1 holds each piece,
    /// whose field 1 is its text, 2 its score and 3 its type).
    pub fn load(bytes: &[u8]) -> Result<Self> {
        let mut scores = HashMap::new();
        let mut longest = 1;
        let mut lowest = 0f32;
        for (number, wire, payload, _) in fields(bytes)? {
            // The trainer's settings: its model type (field 3) is 1 for
            // unigram, 2 for BPE, whose pieces merge rather than score.
            if number == 2 && wire == 2 {
                let bpe = fields(payload)?
                    .iter()
                    .any(|(n, w, _, v)| *n == 3 && *w == 0 && *v == 2);
                if bpe {
                    bail!("BPE SentencePiece models aren't supported");
                }
                continue;
            }
            if number != 1 || wire != 2 {
                continue;
            }
            let (mut piece, mut score, mut kind) = (None, 0f32, 1u64);
            for (n, w, p, v) in fields(payload)? {
                match (n, w) {
                    (1, 2) => piece = Some(std::str::from_utf8(p)?.to_owned()),
                    (2, 5) => score = f32::from_le_bytes(p.try_into()?),
                    (3, 0) => kind = v,
                    _ => {}
                }
            }
            // 1: normal, 4: user defined. Control (3), unknown (2) and
            // unused (5) pieces never come out of segmentation.
            if let Some(piece) = piece.filter(|_| kind == 1 || kind == 4) {
                longest = longest.max(piece.chars().count());
                lowest = lowest.min(score);
                scores.insert(piece, score);
            }
        }
        Ok(Self {
            scores,
            longest,
            unknown_score: lowest - 10.,
        })
    }

    /// `text`'s pieces: NFKC, spaces as ▁ with one in front, then the
    /// segmentation with the highest total score. A character no piece
    /// covers is a piece of its own (an unknown one).
    pub fn pieces(&self, text: &str) -> Vec<String> {
        let normalized: String = text.nfkc().collect();
        let mut chars = vec![SPACE];
        let mut last_space = true;
        for c in normalized.chars() {
            if c.is_whitespace() {
                if !last_space {
                    chars.push(SPACE);
                }
                last_space = true;
            } else {
                chars.push(c);
                last_space = false;
            }
        }
        if chars.len() > 1 && chars.last() == Some(&SPACE) {
            chars.pop();
        }
        let n = chars.len();
        let mut best = vec![f32::NEG_INFINITY; n + 1];
        let mut from = vec![0usize; n + 1];
        best[0] = 0.;
        for end in 1..=n {
            for start in end.saturating_sub(self.longest)..end {
                if best[start] == f32::NEG_INFINITY {
                    continue;
                }
                let piece: String = chars[start..end].iter().collect();
                let score = match self.scores.get(&piece) {
                    Some(s) => *s,
                    None if end - start == 1 => self.unknown_score,
                    None => continue,
                };
                if best[start] + score > best[end] {
                    best[end] = best[start] + score;
                    from[end] = start;
                }
            }
        }
        let mut out = Vec::new();
        let mut end = n;
        while end > 0 {
            let start = from[end];
            out.push(chars[start..end].iter().collect());
            end = start;
        }
        out.reverse();
        out
    }
}

/// Every piece of a SentencePiece model, in order: a piece's index is its id
/// in models trained with Marian itself, whose vocabulary is the model.
#[allow(dead_code)]
pub fn all_pieces(bytes: &[u8]) -> Result<Vec<String>> {
    let mut out = Vec::new();
    for (number, wire, payload, _) in fields(bytes)? {
        if number == 1 && wire == 2 {
            let piece = fields(payload)?
                .into_iter()
                .find(|(n, w, ..)| *n == 1 && *w == 2)
                .map(|(_, _, p, _)| String::from_utf8_lossy(p).into_owned())
                .unwrap_or_default();
            out.push(piece);
        }
    }
    Ok(out)
}

/// Marian's vocabulary, shared by source and target in OPUS-MT models.
pub struct Vocab {
    ids: HashMap<String, u32>,
    pieces: Vec<String>,
    pub unknown: u32,
    pub eos: u32,
    pub pad: u32,
}

impl Vocab {
    pub fn load(json: &str) -> Result<Self> {
        let ids: HashMap<String, u32> = serde_json::from_str(json)?;
        let mut pieces = vec![String::new(); ids.values().max().map_or(0, |m| *m as usize + 1)];
        for (piece, id) in &ids {
            pieces[*id as usize] = piece.clone();
        }
        let get = |p: &str| {
            ids.get(p)
                .copied()
                .with_context(|| format!("no {p} in vocab"))
        };
        Ok(Self {
            unknown: get("<unk>")?,
            eos: get("</s>")?,
            pad: get("<pad>")?,
            ids,
            pieces,
        })
    }

    /// A piece's id: a target language's token (">>por<<") in models that
    /// translate into several.
    pub fn id(&self, piece: &str) -> Option<u32> {
        self.ids.get(piece).copied()
    }

    pub fn encode(&self, pieces: &[String]) -> Vec<u32> {
        let mut out: Vec<u32> = pieces
            .iter()
            .map(|p| self.ids.get(p).copied().unwrap_or(self.unknown))
            .collect();
        out.push(self.eos);
        out
    }

    pub fn decode(&self, ids: &[u32]) -> String {
        let text: String = ids
            .iter()
            .filter(|id| ![self.eos, self.pad].contains(id))
            .filter_map(|id| self.pieces.get(*id as usize))
            .map(String::as_str)
            .collect();
        text.replace(SPACE, " ").trim().to_owned()
    }
}
