//! Pages of what a search or a list gives (`picacho search`, `accounts`,
//! `folders`, `workspaces`): where a page starts (`Start`: the first, an
//! `offset`, or after a `cursor` an earlier page gave as `next_cursor`),
//! and the cursors themselves.
//!
//! A cursor is opaque to programs: URL-safe base64 of a small JSON object
//! naming the command it pages, a fingerprint of what was asked (so a
//! cursor from another search is refused rather than misread), and where
//! the next page starts: after a message (its date and id, so mail that
//! arrives meanwhile doesn't shift the pages) or at an item's place in a
//! list. It grants nothing: the request it comes with is checked and
//! admitted as any other, and every page keeps to the gate.
#![cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
use super::*;
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde::{Deserialize, Serialize};

/// The longest cursor taken, in bytes.
pub const MAX_CURSOR: usize = 4096;
/// The furthest `offset` taken: deeper pages are reached by cursor, which
/// costs no more the further it goes.
pub const MAX_OFFSET: usize = 5000;
/// Items a list gives unless asked for another number.
pub const DEFAULT_LIST: usize = 100;
/// The most items a list gives at once.
pub const MAX_LIST: usize = 1000;
/// The cursors' format, inside the base64.
const CURSOR_VERSION: u32 = 1;

/// Where a page starts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Start {
    /// At the beginning.
    First,
    /// After so many items.
    Offset(usize),
    /// After the message dated `date` (Unix seconds) with id `id`, newest
    /// first: a search's cursor.
    After { date: i64, id: String },
}

impl Start {
    /// How many items it skips from the beginning (a list's cursor, or an
    /// offset); none for a search's cursor, which says where instead.
    pub fn skipped(&self) -> usize {
        match self {
            Start::Offset(n) => *n,
            Start::First | Start::After { .. } => 0,
        }
    }
}

/// What a cursor says, before its base64.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CursorData {
    v: u32,
    /// The command it pages (`search`).
    k: String,
    /// What was asked (`fingerprint`).
    f: String,
    /// A list's next item, by its place.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    o: Option<usize>,
    /// A search's last message's date.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    d: Option<i64>,
    /// A search's last message's id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    i: Option<String>,
}

/// A short fingerprint of `parts` (what a request asked, its paging
/// aside): the first 8 bytes of their SHA-256, in hex.
pub(super) fn fingerprint(parts: &[&str]) -> String {
    use sha2::Digest as _;
    let mut hasher = sha2::Sha256::new();
    for part in parts {
        // Each part's length first, so parts can't run into each other.
        hasher.update((part.len() as u64).to_le_bytes());
        hasher.update(part.as_bytes());
    }
    hasher.finalize()[..8]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn encode(data: &CursorData) -> String {
    URL_SAFE_NO_PAD.encode(serde_json::to_vec(data).unwrap_or_default())
}

/// The cursor for the page after the message dated `date` with id `id`,
/// of `command`'s request whose fingerprint is `asked`.
pub(super) fn cursor_after(command: &str, asked: &str, date: i64, id: &str) -> String {
    encode(&CursorData {
        v: CURSOR_VERSION,
        k: command.to_owned(),
        f: asked.to_owned(),
        o: None,
        d: Some(date),
        i: Some(id.to_owned()),
    })
}

/// The cursor for the page from item `offset` of `command`'s list whose
/// request's fingerprint is `asked`.
pub(super) fn cursor_at(command: &str, asked: &str, offset: usize) -> String {
    encode(&CursorData {
        v: CURSOR_VERSION,
        k: command.to_owned(),
        f: asked.to_owned(),
        o: Some(offset),
        d: None,
        i: None,
    })
}

/// Where a page of `command`'s request, whose fingerprint is `asked`,
/// starts: `cursor` or `offset`, at most one of them. `Err` with the reply
/// that says which is wrong: both given, an offset beyond `MAX_OFFSET`, or
/// a cursor that isn't one this Picacho made for this very request.
pub(super) fn start(
    command: &str,
    asked: &str,
    cursor: Option<&str>,
    offset: Option<usize>,
) -> Result<Start, Reply> {
    let bad = |what: &str| Reply::failed(Failure::BadRequest, what.to_owned());
    match (cursor, offset) {
        (Some(_), Some(_)) => Err(bad("cursor")),
        (None, None) | (None, Some(0)) => Ok(Start::First),
        (None, Some(n)) if n <= MAX_OFFSET => Ok(Start::Offset(n)),
        (None, Some(_)) => Err(bad("offset")),
        (Some(cursor), None) => {
            let data = decode(cursor).ok_or_else(|| bad("cursor"))?;
            if data.k != command || data.f != asked {
                return Err(bad("cursor"));
            }
            match (data.o, data.d, data.i) {
                (Some(o), None, None) if command != "search" => Ok(Start::Offset(o)),
                (None, Some(date), Some(id)) if command == "search" && !id.is_empty() => {
                    Ok(Start::After { date, id })
                }
                _ => Err(bad("cursor")),
            }
        }
    }
}

/// What `cursor` says, if it can be a cursor: at most `MAX_CURSOR` bytes
/// of URL-safe base64, of this version's JSON.
fn decode(cursor: &str) -> Option<CursorData> {
    if cursor.is_empty()
        || cursor.len() > MAX_CURSOR
        || !cursor
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
    {
        return None;
    }
    let bytes = URL_SAFE_NO_PAD.decode(cursor).ok()?;
    let data: CursorData = serde_json::from_slice(&bytes).ok()?;
    (data.v == CURSOR_VERSION).then_some(data)
}

/// The page of `items` from `start` (a list's), at most `limit` long, with
/// the cursor for the next when there is one: `(page, next_cursor,
/// has_more)`.
pub(super) fn page_of<T>(
    items: Vec<T>,
    start: &Start,
    limit: usize,
    command: &str,
    asked: &str,
) -> (Vec<T>, Option<String>, bool) {
    let from = start.skipped().min(items.len());
    let limit = limit.clamp(1, MAX_LIST);
    let has_more = items.len() - from > limit;
    let page: Vec<T> = items.into_iter().skip(from).take(limit).collect();
    let next = has_more.then(|| cursor_at(command, asked, from + page.len()));
    (page, next, has_more)
}

#[cfg(test)]
#[path = "paging_tests.rs"]
mod tests;
