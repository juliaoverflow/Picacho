//! The one way files are taken out of a message's source (Delete and
//! Detach Attachment): each named by what it holds, not by its name or
//! number alone, and the rewritten message read back before it may take
//! the original's place.
//!
//! `strip` writes the message without the files. `remove` checks, before,
//! that the part to go holds exactly the bytes chosen, and after, without
//! asking `strip`, that everything else is still there (`check`): every
//! other part as it was written, every other file packed in a part, every
//! text, and any meeting. What can't be shown to be safe is refused, and
//! nothing changes.
use super::{
    MAX_LEAVES, NESTED, collect_leaves, inside, is_nested, mac, nested_part, outer_part, repack,
    strip, tnef, tnef_items, uuencode,
};
use anyhow::{Result, bail, ensure};
use mailparse::{MailHeaderMap as _, ParsedMail};
use sha2::Digest as _;
use std::collections::{HashMap, HashSet};

/// What a file holds: the SHA-256 of its decoded bytes.
pub(crate) type Hash = [u8; 32];

pub(crate) fn hash(bytes: &[u8]) -> Hash {
    sha2::Sha256::digest(bytes).into()
}

/// A file to take out: its number, what it holds, and where it was saved
/// first when it is detached rather than deleted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Pick {
    pub part: usize,
    pub holds: Hash,
    pub saved_as: Option<String>,
}

/// What each file `parsed` lists holds, by its number (`Attachment::part`).
/// Files in a language version, which can't be taken out, aren't in it.
pub(crate) fn contents(parsed: &ParsedMail<'_>) -> HashMap<usize, Hash> {
    let mut leaves = Vec::new();
    collect_leaves(parsed, &mut leaves);
    let forks = mac::Forks::of(parsed);
    let mut out = HashMap::new();
    for (i, leaf) in leaves.iter().enumerate() {
        for (inner, holds) in packed(leaf) {
            if let Some(part) = nested_part(i, inner) {
                out.insert(part, holds);
            }
        }
        if forks.hides(leaf) {
            continue;
        }
        let holds = forks.with(leaf, |shown| {
            strip::is_listed(shown).then(|| shown.get_body_raw().ok().map(|b| hash(&b)))
        });
        if let Some(holds) = holds.flatten() {
            out.insert(i, holds);
        }
    }
    out
}

/// What each file packed in `leaf` holds, with its place there.
fn packed(leaf: &ParsedMail<'_>) -> Vec<(usize, Hash)> {
    let Some(opened) = inside::open(leaf, false) else {
        return Vec::new();
    };
    let Ok(entity) = mailparse::parse_mail(&opened.entity) else {
        return Vec::new();
    };
    entity
        .subparts
        .iter()
        .enumerate()
        .filter(|(_, p)| strip::is_attachment(p))
        .filter_map(|(i, p)| Some((i, hash(&p.get_body_raw().ok()?))))
        .collect()
}

/// Refuses `parts` to be taken out for being saved, where a file saved
/// isn't all there is of one: a converted Outlook item, a Mac file with a
/// resource fork.
pub(crate) fn whole(parsed: &ParsedMail<'_>, parts: &[usize]) -> Result<()> {
    let mut leaves = Vec::new();
    collect_leaves(parsed, &mut leaves);
    let forks = mac::Forks::of(parsed);
    for part in parts {
        let whole = leaves.get(outer_part(*part)).is_some_and(|leaf| {
            if !is_nested(*part) {
                return !forks.has_resources(leaf, &leaves);
            }
            as_read(leaf, |l| {
                !tnef::is_tnef(l)
                    || l.get_body_raw()
                        .is_ok_and(|bytes| tnef::is_whole(&bytes, *part % NESTED))
            })
        });
        ensure!(whole, t!("sync-mime-saved-file-is-incomplete"));
    }
    Ok(())
}

/// `raw` without the files `picks`, each replaced by a note, once it's
/// shown that they and nothing else are gone.
pub(crate) fn remove(
    raw: &[u8],
    picks: &[Pick],
    when: &chrono::DateTime<chrono::FixedOffset>,
) -> Result<strip::Stripped> {
    let parsed = mailparse::parse_mail(raw)?;
    let held = contents(&parsed);
    let mut seen = HashSet::new();
    for pick in picks {
        ensure!(
            held.get(&pick.part) == Some(&pick.holds) && seen.insert(pick.part),
            t!("sync-mime-the-attachment-is-no-longer-in")
        );
    }
    let saved: Vec<usize> = picks
        .iter()
        .filter(|p| p.saved_as.is_some())
        .map(|p| p.part)
        .collect();
    whole(&parsed, &saved)?;
    let removals: Vec<strip::Removal> = picks
        .iter()
        .map(|pick| strip::Removal {
            part: pick.part,
            saved_as: pick.saved_as.clone(),
        })
        .collect();
    let out = strip::strip(raw, &removals, when)?;
    if !check(&parsed, &held, &out, picks) {
        bail!(t!("sync-mime-the-message-couldnt-be-rewritten"));
    }
    Ok(out)
}

/// How often each thing is there; `take` uses one up.
struct Pool<T>(HashMap<T, usize>);
impl<T: std::hash::Hash + Eq> Pool<T> {
    fn of(all: impl IntoIterator<Item = T>) -> Self {
        let mut out = HashMap::new();
        for one in all {
            *out.entry(one).or_default() += 1;
        }
        Self(out)
    }
    fn take(&mut self, one: &T) -> bool {
        match self.0.get_mut(one) {
            Some(left) if *left > 0 => {
                *left -= 1;
                true
            }
            _ => false,
        }
    }
}

/// A part as it's read: decoded from uuencode where it was sent so.
fn as_read<R>(leaf: &ParsedMail<'_>, f: impl FnOnce(&ParsedMail<'_>) -> R) -> R {
    let decoded = uuencode::decoded_part(leaf);
    match decoded.as_deref().map(mailparse::parse_mail) {
        Some(Ok(part)) => f(&part),
        _ => f(leaf),
    }
}

/// Whether `out` is `before` without `picks` and with everything else.
fn check(
    before: &ParsedMail<'_>,
    held: &HashMap<usize, Hash>,
    out: &strip::Stripped,
    picks: &[Pick],
) -> bool {
    let Ok(after) = mailparse::parse_mail(&out.raw) else {
        return false;
    };
    let (mut old, mut new) = (Vec::new(), Vec::new());
    collect_leaves(before, &mut old);
    collect_leaves(&after, &mut new);
    // Past the most, parts aren't seen, nor missed.
    if old.len() >= MAX_LEAVES || new.len() >= MAX_LEAVES {
        return false;
    }
    if !same_fields(before, &after) {
        return false;
    }
    let notes = |leaves: &[&ParsedMail<'_>]| {
        leaves
            .iter()
            .filter(|l| strip::is_removed(&l.ctype.mimetype))
            .count()
    };
    if notes(&new) < notes(&old) + picks.len() {
        return false;
    }
    // The files picked are gone, each once.
    let holds = contents(&after);
    let count = |of: &HashMap<usize, Hash>, one: &Hash| of.values().filter(|h| *h == one).count();
    if picks.iter().any(|pick| {
        let gone = picks.iter().filter(|p| p.holds == pick.holds).count();
        count(&holds, &pick.holds) + gone > count(held, &pick.holds)
    }) {
        return false;
    }

    let forks = mac::Forks::of(before);
    let mut whole = Pool::of(new.iter().map(|l| l.raw_bytes));
    let mut files = Pool::of(new.iter().flat_map(|l| packed(l)).map(|(_, holds)| holds));
    let picked: HashSet<usize> = picks.iter().map(|p| p.part).collect();
    // The files gone from a plain text go from the HTML beside it too.
    let mut twins: HashMap<*const ParsedMail<'_>, Vec<usize>> = HashMap::new();
    for (i, leaf) in old.iter().enumerate() {
        let cut: Vec<Hash> = picks
            .iter()
            .filter(|p| is_nested(p.part) && outer_part(p.part) == i)
            .map(|p| p.holds)
            .collect();
        if leaf.ctype.mimetype != "text/plain" || tnef::is_tnef(leaf) || cut.is_empty() {
            continue;
        }
        for html in repack::html_beside(before, leaf) {
            twins.insert(std::ptr::from_ref(html), repack::twins(html, &cut));
        }
    }
    let headers: Vec<*const ParsedMail<'_>> = old
        .iter()
        .enumerate()
        .filter(|(i, _)| picked.contains(i))
        .filter_map(|(_, l)| forks.header_of(l, &old))
        .map(std::ptr::from_ref)
        .collect();
    for (i, leaf) in old.iter().enumerate() {
        if headers.contains(&std::ptr::from_ref(*leaf)) {
            continue;
        }
        if picked.contains(&i) {
            // What only winmail.dat said is said by the message now.
            if !as_read(leaf, |l| said(l, before, &new, &after)) {
                return false;
            }
            continue;
        }
        // The files gone from it: those picked, and in HTML beside a plain
        // text, the same ones.
        let within = packed(leaf);
        let twin = twins.get(&std::ptr::from_ref(*leaf));
        let gone: Vec<usize> = within
            .iter()
            .filter(|(inner, _)| {
                nested_part(i, *inner).is_some_and(|part| picked.contains(&part))
                    || twin.is_some_and(|places| places.contains(inner))
            })
            .map(|(inner, _)| *inner)
            .collect();
        if gone.is_empty() {
            let signature =
                out.unsigned && crate::sync::transport::signature_part(&leaf.ctype.mimetype);
            if !whole.take(&leaf.raw_bytes) && !signature {
                return false;
            }
            for (_, holds) in &within {
                files.take(holds);
            }
            continue;
        }
        let others = within.iter().filter(|(inner, _)| !gone.contains(inner));
        if !others.into_iter().all(|(_, holds)| files.take(holds)) {
            return false;
        }
        let kept = as_read(leaf, |l| {
            if tnef::is_tnef(l) {
                said(l, before, &new, &after)
            } else {
                text_kept(l, &gone, out.unsigned, &new)
            }
        });
        if !kept {
            return false;
        }
    }
    true
}

/// Whether the message's own fields are as they were. One made MIME by the
/// change gains a MIME-Version.
fn same_fields(before: &ParsedMail<'_>, after: &ParsedMail<'_>) -> bool {
    let fields = |mail: &ParsedMail<'_>| -> Vec<(String, Vec<u8>)> {
        let had = before.headers.get_first_header("MIME-Version").is_some();
        mail.headers
            .iter()
            .map(|h| (h.get_key().to_ascii_lowercase(), h.get_value_raw().to_vec()))
            .filter(|(name, _)| !name.starts_with("content-") && (had || name != "mime-version"))
            .collect()
    };
    fields(before) == fields(after)
}

/// Whether what winmail.dat `leaf` of `before` says besides its files is
/// still in `after`: in winmail.dat, or in parts of the message's own.
fn said(
    leaf: &ParsedMail<'_>,
    before: &ParsedMail<'_>,
    new: &[&ParsedMail<'_>],
    after: &ParsedMail<'_>,
) -> bool {
    let Some(bytes) = tnef::is_tnef(leaf)
        .then(|| leaf.get_body_raw().ok())
        .flatten()
    else {
        return true;
    };
    let texts = tnef::texts(&bytes, &leaf.ctype);
    let links = tnef::links(&bytes, &leaf.ctype);
    let meeting = tnef_items::meeting(leaf, before);
    if texts.is_empty() && links.is_empty() && meeting.is_none() {
        return true;
    }
    let mut there: Vec<String> = Vec::new();
    let mut addresses: Vec<String> = Vec::new();
    let mut meetings: Vec<String> = Vec::new();
    for part in new {
        as_read(part, |l| {
            if tnef::is_tnef(l) {
                if let Ok(bytes) = l.get_body_raw() {
                    there.extend(tnef::texts(&bytes, &l.ctype).into_iter().map(|(_, t)| t));
                    addresses.extend(tnef::links(&bytes, &l.ctype).into_iter().map(|(_, a)| a));
                }
                meetings.extend(tnef_items::meeting(l, after));
            } else if l.ctype.mimetype == "text/calendar" {
                meetings.extend(l.get_body().ok());
            } else if l.ctype.mimetype.starts_with("text/") && !strip::is_attachment(l) {
                there.extend(l.get_body().ok());
            }
        });
    }
    let bare: Vec<String> = there.iter().map(|t| strip::bare_text(t)).collect();
    let whole = tnef_items::calendar(leaf, before);
    texts
        .iter()
        .all(|(_, t)| bare.iter().any(|b| b.contains(&strip::bare_text(t))))
        && links.iter().all(|(_, address)| {
            addresses.contains(address) || there.iter().any(|t| t.contains(address))
        })
        && meeting.is_none_or(|m| {
            meetings
                .iter()
                .any(|there| *there == m || whole.as_deref().is_some_and(|w| same_lines(w, there)))
        })
}

fn same_lines(a: &str, b: &str) -> bool {
    a.trim_end().lines().eq(b.trim_end().lines())
}

/// Whether a text part of `new` is `leaf`'s text without its files at the
/// places `gone`, and nothing else missing.
fn text_kept(
    leaf: &ParsedMail<'_>,
    gone: &[usize],
    unsigned: bool,
    new: &[&ParsedMail<'_>],
) -> bool {
    let Ok(text) = leaf.get_body_raw() else {
        return false;
    };
    let mut before = vec![text];
    if unsigned && let Some(text) = repack::without_signature(&before[0]) {
        before.push(text);
    }
    before.iter().any(|text| {
        let blocks: Vec<_> = uuencode::blocks(leaf, text)
            .into_iter()
            .enumerate()
            .filter(|(i, _)| gone.contains(i))
            .map(|(_, range)| range)
            .collect();
        blocks.len() == gone.len()
            && new
                .iter()
                .filter(|l| l.ctype.mimetype == leaf.ctype.mimetype)
                .filter_map(|l| l.get_body_raw().ok())
                .any(|now| is_cut(text, &now, &blocks))
    })
}

/// Whether `after` is `before` without `blocks`, each perhaps with one
/// blank line after it.
fn is_cut(before: &[u8], after: &[u8], blocks: &[std::ops::Range<usize>]) -> bool {
    let mut rest = after;
    let mut from = 0;
    for block in blocks {
        let Some(left) = before
            .get(from..block.start)
            .and_then(|kept| rest.strip_prefix(kept))
        else {
            return false;
        };
        rest = left;
        from = block.end;
        for blank in [&b"\r\n"[..], b"\n"] {
            let next = blocks
                .iter()
                .find(|b| b.start >= from)
                .map_or(before.len(), |b| b.start);
            if let Some(kept) = before[from..next].strip_prefix(blank)
                && !rest.starts_with(&before[from..next])
                && rest.starts_with(kept)
            {
                from += blank.len();
                break;
            }
        }
    }
    before[from..] == *rest
}

/// `raw` as a server takes it, each line ending in CRLF. Refused where a
/// file in it has line feeds of its own, which that would change.
pub(crate) fn for_a_server(raw: Vec<u8>) -> Result<Vec<u8>> {
    if !memchr::memchr_iter(b'\n', &raw).any(|at| at == 0 || raw[at - 1] != b'\r') {
        return Ok(raw);
    }
    let out = crate::manage::backend::archive::crlf(&raw);
    let same = |a: &[u8], b: &[u8]| -> Result<bool> {
        let (a, b) = (mailparse::parse_mail(a)?, mailparse::parse_mail(b)?);
        let (mut old, mut new) = (Vec::new(), Vec::new());
        collect_leaves(&a, &mut old);
        collect_leaves(&b, &mut new);
        // What isn't listed but no text either (a picture in the HTML).
        let hidden = |leaves: &[&ParsedMail<'_>]| -> Vec<Option<Hash>> {
            leaves
                .iter()
                .filter(|l| !l.ctype.mimetype.starts_with("text/"))
                .map(|l| l.get_body_raw().ok().map(|b| hash(&b)))
                .collect()
        };
        Ok(contents(&a) == contents(&b) && hidden(&old) == hidden(&new))
    };
    ensure!(same(&raw, &out)?, t!("sync-mime-line-endings-cant-be-kept"));
    Ok(out)
}

#[cfg(test)]
#[path = "removal_tests.rs"]
mod tests;
