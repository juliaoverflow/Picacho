//! What a suggestion changes in the person's text, word by word, for the
//! composer to show before anything is replaced: proofreading's
//! corrections struck through and written in.
//!
//! Texts are split into words and the spaces between them (`tokens`), the
//! common start and end are set aside, and the rest is compared by longest
//! common subsequence. That table is `middle²` cells, so it is bounded
//! (`MAX_CELLS`): past it, the differing middle shows as one change.
//! Neighbouring pieces of the same kind are merged, and a space alone
//! between two changes joins them, so a reworded phrase reads as one.

/// Cells of the comparison table at most (about 4 MB of `u16`s).
pub const MAX_CELLS: usize = 2_000_000;

/// What a piece of the text is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    /// In both.
    Same,
    /// Only in the original: taken out.
    Removed,
    /// Only in the suggestion: put in.
    Added,
}

/// A run of text and what it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Piece {
    pub change: Change,
    pub text: String,
}

/// `text` as words and the runs of white space between them, in order;
/// joined, they are `text` again.
fn tokens(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut space = None;
    for (i, c) in text.char_indices() {
        let is_space = c.is_whitespace();
        match space {
            Some(was) if was != is_space => {
                out.push(&text[start..i]);
                start = i;
            }
            _ => {}
        }
        space = Some(is_space);
    }
    if start < text.len() {
        out.push(&text[start..]);
    }
    out
}

/// Adds `text` as `change` to `out`, merged into the last piece when it is
/// the same kind.
fn push(out: &mut Vec<Piece>, change: Change, text: &str) {
    if text.is_empty() {
        return;
    }
    match out.last_mut() {
        Some(last) if last.change == change => last.text.push_str(text),
        _ => out.push(Piece {
            change,
            text: text.to_owned(),
        }),
    }
}

/// The pieces that make `before` into `after`, nearby changes joined
/// into one to be read (`tidy`).
pub fn diff(before: &str, after: &str) -> Vec<Piece> {
    tidy(changes_in(before, after))
}

/// The pieces that make `before` into `after` word by word, nothing joined
/// but neighbours of a kind: to edit text in place, each word changed
/// taking the style of the one it replaces.
pub fn fine(before: &str, after: &str) -> Vec<Piece> {
    let mut out = Vec::new();
    for (change, text) in changes_in(before, after) {
        push(&mut out, change, text);
    }
    out
}

/// The changes, token by token.
fn changes_in<'a>(before: &'a str, after: &'a str) -> Vec<(Change, &'a str)> {
    let a = tokens(before);
    let b = tokens(after);
    let prefix = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let suffix = a[prefix..]
        .iter()
        .rev()
        .zip(b[prefix..].iter().rev())
        .take_while(|(x, y)| x == y)
        .count();
    let (ma, mb) = (&a[prefix..a.len() - suffix], &b[prefix..b.len() - suffix]);
    let mut raw: Vec<(Change, &str)> = Vec::with_capacity(a.len() + b.len());
    raw.extend(a[..prefix].iter().map(|t| (Change::Same, *t)));
    let cells = (ma.len() + 1).saturating_mul(mb.len() + 1);
    if cells <= MAX_CELLS && ma.len() < u16::MAX as usize && mb.len() < u16::MAX as usize {
        middle(ma, mb, &mut raw);
    } else {
        raw.extend(ma.iter().map(|t| (Change::Removed, *t)));
        raw.extend(mb.iter().map(|t| (Change::Added, *t)));
    }
    raw.extend(a[a.len() - suffix..].iter().map(|t| (Change::Same, *t)));
    raw
}

/// The longest common subsequence of `a` and `b`, as changes, added to
/// `out`: removals before additions where both are at one place.
fn middle<'a>(a: &[&'a str], b: &[&'a str], out: &mut Vec<(Change, &'a str)>) {
    let (n, m) = (a.len(), b.len());
    let width = m + 1;
    // lcs[i][j]: the longest common subsequence of a[i..] and b[j..].
    let mut lcs = vec![0u16; (n + 1) * width];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            lcs[i * width + j] = if a[i] == b[j] {
                lcs[(i + 1) * width + j + 1] + 1
            } else {
                lcs[(i + 1) * width + j].max(lcs[i * width + j + 1])
            };
        }
    }
    let (mut i, mut j) = (0, 0);
    while i < n && j < m {
        if a[i] == b[j] {
            out.push((Change::Same, a[i]));
            i += 1;
            j += 1;
        } else if lcs[(i + 1) * width + j] >= lcs[i * width + j + 1] {
            out.push((Change::Removed, a[i]));
            i += 1;
        } else {
            out.push((Change::Added, b[j]));
            j += 1;
        }
    }
    out.extend(a[i..].iter().map(|t| (Change::Removed, *t)));
    out.extend(b[j..].iter().map(|t| (Change::Added, *t)));
}

/// The changes as pieces: a stretch of changes with single spaces kept
/// between them, that both removes and adds, becomes one removal then one
/// addition, the spaces in both (so "a b" → "c d" reads as one change);
/// everything else stays as it is, neighbours of a kind merged.
fn tidy(raw: Vec<(Change, &str)>) -> Vec<Piece> {
    let changed = |c: Change| c != Change::Same;
    let mut out: Vec<Piece> = Vec::new();
    let mut i = 0;
    while i < raw.len() {
        if !changed(raw[i].0) {
            push(&mut out, Change::Same, raw[i].1);
            i += 1;
            continue;
        }
        // A changed stretch: changes, and spaces between them.
        let start = i;
        i += 1;
        while i < raw.len()
            && (changed(raw[i].0)
                || (raw[i].1.trim().is_empty() && raw.get(i + 1).is_some_and(|(c, _)| changed(*c))))
        {
            i += 1;
        }
        let stretch = &raw[start..i];
        let removes = stretch.iter().any(|(c, _)| *c == Change::Removed);
        let adds = stretch.iter().any(|(c, _)| *c == Change::Added);
        if !(removes && adds) {
            for (change, text) in stretch {
                push(&mut out, *change, text);
            }
            continue;
        }
        let mut removed = String::new();
        let mut added = String::new();
        for (change, text) in stretch {
            match change {
                Change::Removed => removed.push_str(text),
                Change::Added => added.push_str(text),
                Change::Same => {
                    removed.push_str(text);
                    added.push_str(text);
                }
            }
        }
        // Merging into the last piece of a kind would reorder them, so a
        // stretch starts its own.
        out.push(Piece {
            change: Change::Removed,
            text: removed,
        });
        out.push(Piece {
            change: Change::Added,
            text: added,
        });
    }
    out
}

/// How many places `pieces` change: each stretch of removals and additions
/// together counts once.
pub fn changes(pieces: &[Piece]) -> usize {
    let mut count = 0;
    let mut in_change = false;
    for p in pieces {
        let changed = p.change != Change::Same;
        if changed && !in_change {
            count += 1;
        }
        in_change = changed;
    }
    count
}

/// The original text again, from `pieces`.
#[cfg(test)]
pub fn before(pieces: &[Piece]) -> String {
    pieces
        .iter()
        .filter(|p| p.change != Change::Added)
        .map(|p| p.text.as_str())
        .collect()
}

/// The suggested text, from `pieces`.
#[cfg(test)]
pub fn after(pieces: &[Piece]) -> String {
    pieces
        .iter()
        .filter(|p| p.change != Change::Removed)
        .map(|p| p.text.as_str())
        .collect()
}

#[cfg(test)]
#[path = "diff_tests.rs"]
mod tests;
