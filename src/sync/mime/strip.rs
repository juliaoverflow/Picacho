//! Attachments taken out of a message already received (Delete Attachment,
//! Detach Attachment): the message's source rewritten with each removed
//! part in place of a short note saying what it was and when it went, so
//! the message keeps its headers, text and structure and takes up less
//! room on the server and here.
//!
//! The note is the part Thunderbird writes for the same (`text/x-moz-
//! deleted`, named `Deleted: <name>`, with `X-Mozilla-Altered`), so mail
//! apps that know it show it as a removed attachment, and the others as a
//! small text file explaining what happened. Picacho's own reading leaves
//! these notes out of a message's attachments (`is_removed`).
//!
//! Everything else is copied byte for byte: boundaries, preambles, other
//! parts and their encodings. A removed part inside a signed entity
//! (multipart/signed) would leave a signature that no longer verifies, so
//! that entity is unwrapped to the content it signed: the message reads
//! as unsigned rather than as forged.
//!
//! A file packed inside a part (winmail.dat, uuencoded text) is taken out
//! of it, and its note put after what's left of the part (`repack`).
use super::{NESTED, collect_leaves, is_nested, multilingual, removal, repack, tnef};
use anyhow::{Context as _, Result, bail, ensure};
use mailparse::{MailHeaderMap as _, ParsedMail};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::ops::Range;

/// The type of a removed attachment's note (Thunderbird's).
pub(crate) const REMOVED_TYPE: &str = "text/x-moz-deleted";

/// Whether a part of this type is a removed attachment's note.
pub(crate) fn is_removed(mime: &str) -> bool {
    mime.trim().eq_ignore_ascii_case(REMOVED_TYPE)
}

/// The longest file name a note keeps, in characters.
const MAX_NAME: usize = 200;
/// The longest saved-file path a note keeps, in characters.
const MAX_PATH: usize = 1024;

/// One attachment to take out: its part (as `collect_leaves` numbers the
/// message's leaves, and `Attachment::part` names them, `nested_part`'s for
/// a file packed in one), and where it was
/// saved first when it was detached rather than deleted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Removal {
    pub part: usize,
    pub saved_as: Option<String>,
}

/// A message with attachments taken out.
#[derive(Debug)]
pub(crate) struct Stripped {
    /// Its new source.
    pub raw: Vec<u8>,
    /// The names of the attachments taken out, in part order.
    pub names: Vec<String>,
    /// Whether a signature had to go with them (see the module's note).
    pub unsigned: bool,
}

/// Whether a leaf is an attachment as `parse_message` lists them: named,
/// or marked as one; never a note left by an earlier removal. A Mac file's
/// is asked of the part standing in for it (`mac::Forks::with`).
pub(crate) fn is_attachment(part: &ParsedMail<'_>) -> bool {
    if is_removed(&part.ctype.mimetype) {
        return false;
    }
    let disposition = part.get_content_disposition();
    disposition.params.contains_key("filename")
        || part.ctype.params.contains_key("name")
        || disposition.disposition == mailparse::DispositionType::Attachment
}

/// `is_attachment`, or winmail.dat without a name, which is listed where it
/// says something that isn't shown.
pub(super) fn is_listed(part: &ParsedMail<'_>) -> bool {
    is_attachment(part) || tnef::is_tnef(part)
}

/// Whether a message of these leaves has no plain text beside its HTML.
pub(super) fn html_only<'l, 'a: 'l>(leaves: impl IntoIterator<Item = &'l ParsedMail<'a>>) -> bool {
    !leaves
        .into_iter()
        .any(|l| l.ctype.mimetype == "text/plain" && !is_attachment(l))
}

/// An attachment's name as `parse_message` gives it.
fn attachment_name(part: &ParsedMail<'_>) -> String {
    let disposition = part.get_content_disposition();
    disposition
        .params
        .get("filename")
        .or_else(|| part.ctype.params.get("name"))
        .cloned()
        .unwrap_or_else(|| {
            let name = if tnef::is_tnef(part) {
                "winmail.dat"
            } else {
                "attachment"
            };
            name.into()
        })
}

/// The byte range of `part` (a part of `root`, as mailparse slices them)
/// within `root`.
fn range_in(root: &[u8], part: &[u8]) -> Option<Range<usize>> {
    let start = (part.as_ptr() as usize).checked_sub(root.as_ptr() as usize)?;
    let end = start.checked_add(part.len())?;
    (end <= root.len()).then_some(start..end)
}

/// The line ending `raw` uses: CRLF unless its first line ends in a bare LF.
fn line_ending(raw: &[u8]) -> &'static str {
    match memchr::memchr(b'\n', raw) {
        Some(at) if at == 0 || raw[at - 1] != b'\r' => "\n",
        _ => "\r\n",
    }
}

/// Text fit for one header parameter or note line: no control characters
/// (line breaks would end the header), trimmed, at most `most` characters.
fn clean(text: &str, most: usize) -> String {
    let cleaned: String = text
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    let trimmed = cleaned.trim();
    match trimmed.char_indices().nth(most) {
        Some((at, _)) => format!("{}…", &trimmed[..at]),
        None => trimmed.to_owned(),
    }
}

/// A header parameter: quoted where it is ASCII, else RFC 2231's
/// `name*=UTF-8''…` (percent-encoded), which mailparse and mail apps read.
fn parameter(name: &str, value: &str) -> String {
    if value.is_ascii() {
        let quoted = value.replace(['\\', '"'], "");
        format!("{name}=\"{quoted}\"")
    } else {
        let encoded: String = value
            .bytes()
            .map(|b| {
                if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
                    (b as char).to_string()
                } else {
                    format!("%{b:02X}")
                }
            })
            .collect();
        format!("{name}*=UTF-8''{encoded}")
    }
}

/// A size as the note says it.
fn size_text(bytes: usize) -> String {
    if bytes >= 1024 * 1024 {
        let mb = crate::i18n::in_outgoing(|| crate::i18n::decimal(bytes as f64 / 1_048_576., 1));
        format!("{mb} MB")
    } else if bytes >= 1024 {
        format!("{} KB", bytes / 1024)
    } else {
        format!("{bytes} B")
    }
}

/// An attachment taken out, as it was listed.
#[derive(Clone)]
struct Removed<'a> {
    name: String,
    kind: String,
    size: usize,
    saved_as: Option<&'a str>,
}

impl<'a> Removed<'a> {
    fn of(shown: &ParsedMail<'_>, removal: &'a Removal) -> Self {
        Self {
            name: attachment_name(shown),
            kind: shown.ctype.mimetype.clone(),
            size: super::decoded_size(shown),
            saved_as: removal.saved_as.as_deref(),
        }
    }
}

/// The note in place of `removed`: its headers (with `eol`), a blank line
/// and what it says, without a line ending after (the boundary that follows
/// brings its own).
fn note(removed: &Removed<'_>, when: &chrono::DateTime<chrono::FixedOffset>, eol: &str) -> Vec<u8> {
    use base64::Engine as _;
    let name = clean(&removed.name, MAX_NAME);
    let kind = clean(&removed.kind, 100);
    let size = size_text(removed.size);
    let date = when.format("%Y-%m-%d %H:%M").to_string();
    let text = crate::i18n::in_outgoing(|| match removed.saved_as {
        Some(path) => t!(
            "sync-mime-attachment-detached-note",
            name = name.as_str(),
            size = size.as_str(),
            kind = kind.as_str(),
            date = date.as_str(),
            path = clean(path, MAX_PATH)
        )
        .to_string(),
        None => t!(
            "sync-mime-attachment-deleted-note",
            name = name.as_str(),
            size = size.as_str(),
            kind = kind.as_str(),
            date = date.as_str()
        )
        .to_string(),
    });
    let shown = format!("Deleted: {name}");
    let altered = if removed.saved_as.is_some() {
        "AttachmentDetached"
    } else {
        "AttachmentDeleted"
    };
    // Thunderbird's own date format for X-Mozilla-Altered.
    let stamp = when.format("%a %b %d %H:%M:%S %Y");
    let mut out = format!(
        "Content-Type: {REMOVED_TYPE}; charset=UTF-8; {}{eol}\
         Content-Disposition: inline; {}{eol}\
         X-Mozilla-Altered: {altered}; date=\"{stamp}\"{eol}",
        parameter("name", &shown),
        parameter("filename", &shown),
    );
    // Short ASCII lines as they are; anything else as base64, which every
    // transport carries.
    // Never a line that could be read as a boundary ("--…").
    if text.is_ascii()
        && text
            .lines()
            .all(|l| l.len() <= 900 && !l.trim_start().starts_with("--"))
    {
        out.push_str(&format!("Content-Transfer-Encoding: 7bit{eol}{eol}"));
        out.push_str(&text.lines().collect::<Vec<_>>().join(eol));
    } else {
        out.push_str(&format!("Content-Transfer-Encoding: base64{eol}{eol}"));
        let encoded = base64::engine::general_purpose::STANDARD.encode(text.as_bytes());
        let lines: Vec<&str> = encoded
            .as_bytes()
            .chunks(76)
            .map(|c| std::str::from_utf8(c).unwrap_or_default())
            .collect();
        out.push_str(&lines.join(eol));
    }
    out.into_bytes()
}

/// The message header section of `raw` without the fields that describe
/// its content (Content-*), each kept field with its continuation lines.
/// For a message whose root is replaced by another entity, which brings
/// its own Content-* fields.
fn message_fields(raw: &[u8], body_start: usize, eol: &str) -> Vec<u8> {
    let head = &raw[..body_start.min(raw.len())];
    let mut out = Vec::with_capacity(head.len());
    let mut keep = true;
    for line in head.split_inclusive(|&b| b == b'\n') {
        let bare = line
            .strip_suffix(b"\n")
            .map(|l| l.strip_suffix(b"\r").unwrap_or(l))
            .unwrap_or(line);
        if bare.is_empty() {
            // The blank line ending the header section.
            break;
        }
        if !bare.starts_with(b" ") && !bare.starts_with(b"\t") {
            let name = bare.split(|&b| b == b':').next().unwrap_or_default();
            keep = !name
                .trim_ascii()
                .to_ascii_lowercase()
                .starts_with(b"content-");
        }
        if keep {
            out.extend_from_slice(line);
            if !line.ends_with(b"\n") {
                out.extend_from_slice(eol.as_bytes());
            }
        }
    }
    out
}

/// Where the body of `part` starts within `root`: after its headers and
/// the blank line ending them.
fn body_start(root: &[u8], part: &ParsedMail<'_>) -> Option<usize> {
    let range = range_in(root, part.raw_bytes)?;
    let bytes = &root[range.clone()];
    let crlf = memchr::memmem::find(bytes, b"\r\n\r\n").map(|at| at + 4);
    let lf = memchr::memmem::find(bytes, b"\n\n").map(|at| at + 2);
    let at = match (crlf, lf) {
        (Some(c), Some(l)) => c.min(l),
        (c, l) => c.or(l).unwrap_or(bytes.len()),
    };
    Some(range.start + at)
}

/// What one part of the message becomes.
struct Plan<'a, 'b> {
    root: &'b [u8],
    /// The removed leaves, by address, with what each removal says.
    removed: HashMap<usize, Removed<'b>>,
    /// What stands in place of leaves some of whose files are removed.
    replaced: HashMap<usize, Vec<u8>>,
    parts: std::marker::PhantomData<&'b ParsedMail<'a>>,
    when: &'b chrono::DateTime<chrono::FixedOffset>,
    eol: &'static str,
    unsigned: bool,
}

impl<'a> Plan<'a, '_> {
    fn removal(&self, part: &ParsedMail<'a>) -> Option<&Removed<'_>> {
        self.removed.get(&(part as *const ParsedMail<'a> as usize))
    }
    fn replacement(&self, part: &ParsedMail<'a>) -> Option<&[u8]> {
        self.replaced
            .get(&(part as *const ParsedMail<'a> as usize))
            .map(Vec::as_slice)
    }
    /// Whether `part` is, or holds, a removed or replaced leaf.
    fn touches(&self, part: &ParsedMail<'a>) -> bool {
        self.removal(part).is_some()
            || self.replacement(part).is_some()
            || part.subparts.iter().any(|p| self.touches(p))
    }
    /// `part` as it becomes: as it was where nothing in it is removed; a
    /// note where it is removed; its first child, rendered, where it is a
    /// signed entity something in it is removed from; else its own bytes
    /// with its children rendered in their places.
    fn render(&mut self, part: &ParsedMail<'a>, out: &mut Vec<u8>) -> Result<()> {
        let range = range_in(self.root, part.raw_bytes)
            .with_context(|| t!("sync-mime-the-message-couldnt-be-rewritten"))?;
        if !self.touches(part) {
            out.extend_from_slice(&self.root[range]);
            return Ok(());
        }
        if let Some(replacement) = self.replacement(part) {
            out.extend_from_slice(replacement);
            return Ok(());
        }
        if let Some(removal) = self.removal(part) {
            out.extend_from_slice(&note(removal, self.when, self.eol));
            return Ok(());
        }
        if part.ctype.mimetype.eq_ignore_ascii_case("multipart/signed")
            && let Some(first) = part.subparts.first()
        {
            self.unsigned = true;
            return self.render(first, out);
        }
        let mut at = range.start;
        for child in &part.subparts {
            let inner = range_in(self.root, child.raw_bytes)
                .with_context(|| t!("sync-mime-the-message-couldnt-be-rewritten"))?;
            ensure!(
                inner.start >= at && inner.end <= range.end,
                t!("sync-mime-the-message-couldnt-be-rewritten")
            );
            out.extend_from_slice(&self.root[at..inner.start]);
            self.render(child, out)?;
            at = inner.end;
        }
        out.extend_from_slice(&self.root[at..range.end]);
        Ok(())
    }
}

/// A leaf's address, only ever compared.
fn address(leaf: &ParsedMail<'_>) -> usize {
    std::ptr::from_ref(leaf) as usize
}

/// `text`'s letters and digits, to tell whether one text is in another.
pub(super) fn bare(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// `bare` of a text or of what HTML says.
pub(super) fn bare_text(text: &str) -> String {
    if text.trim_start().starts_with('<') {
        bare(&super::html_to_text(text))
    } else {
        bare(text)
    }
}

/// Whether `own` says what `theirs` does: all its words, in their order,
/// whatever the two put between them (an address after a link, a bullet).
pub(super) fn says(own: &str, theirs: &str) -> bool {
    let words = |text: &str| -> Vec<String> {
        text.split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .map(str::to_lowercase)
            .collect()
    };
    let own = words(own);
    let mut own = own.iter();
    words(theirs).iter().all(|word| own.any(|w| w == word))
}

/// Whether a text is in the message's own: its letters and digits, in
/// their order, in one of its text parts.
fn own_text(leaves: &[&ParsedMail<'_>]) -> impl Fn(&str) -> bool + use<> {
    let own: Vec<String> = leaves
        .iter()
        .filter(|l| l.ctype.mimetype.starts_with("text/") && !is_attachment(l))
        .filter_map(|l| {
            let text = l.get_body().ok()?;
            Some(bare(&match l.ctype.mimetype.as_str() {
                "text/html" => super::html_to_text(&text),
                _ => text,
            }))
        })
        .collect();
    move |text| {
        let text = bare_text(text);
        own.iter().any(|o| o.contains(&text))
    }
}

/// Refuses to remove `leaf`, called `name`, over files still listed in it:
/// they'd go without having been chosen.
fn still_inside(
    leaf: &ParsedMail<'_>,
    name: &str,
    leaves: &[&ParsedMail<'_>],
    packed: &BTreeMap<usize, Vec<(usize, Removed<'_>)>>,
    listed: &HashSet<usize>,
) -> Result<()> {
    let Some(place) = leaves.iter().position(|l| std::ptr::eq(*l, leaf)) else {
        return Ok(());
    };
    let chosen: Vec<usize> = packed
        .get(&place)
        .map(|files| files.iter().map(|(inner, _)| *inner).collect())
        .unwrap_or_default();
    let others = repack::names(leaf)
        .into_iter()
        .filter(|(inner, _)| {
            !chosen.contains(inner)
                && super::nested_part(place, *inner).is_some_and(|part| listed.contains(&part))
        })
        .map(|(_, name)| clean(&name, MAX_NAME))
        .collect::<Vec<_>>();
    ensure!(
        others.is_empty(),
        t!(
            "sync-mime-still-holds-files",
            name = clean(name, MAX_NAME),
            files = others.join(", ")
        )
    );
    Ok(())
}

/// `raw` with the attachments `removals` name taken out, each replaced by
/// a note saying what it was, that it went at `when`, and where it was
/// saved if it was. Refused, changing nothing, where a part isn't one of
/// the message's attachments. Only `removal::remove` calls it, which checks
/// what comes of it.
pub(super) fn strip(
    raw: &[u8],
    removals: &[Removal],
    when: &chrono::DateTime<chrono::FixedOffset>,
) -> Result<Stripped> {
    ensure!(
        !removals.is_empty(),
        t!("sync-mime-choose-attachments-to-remove")
    );
    let parsed = mailparse::parse_mail(raw)?;
    let mut leaves = Vec::new();
    collect_leaves(&parsed, &mut leaves);
    let forks = super::mac::Forks::of(&parsed);
    let mut seen = HashSet::new();
    let mut chosen: Vec<(&ParsedMail<'_>, Removed<'_>)> = Vec::new();
    // Those packed in a leaf, by it.
    let mut packed: BTreeMap<usize, Vec<(usize, Removed<'_>)>> = BTreeMap::new();
    for removal in removals {
        if !seen.insert(removal.part) {
            continue;
        }
        if is_nested(removal.part) {
            let outer = super::outer_part(removal.part);
            let within_message = leaves
                .get(outer)
                .is_some_and(|leaf| multilingual::is_message(leaf));
            let removed = super::with_part(&parsed, removal.part, |shown| {
                is_attachment(shown).then(|| Removed::of(shown, removal))
            });
            let Some(removed) = removed.flatten().filter(|_| !within_message) else {
                bail!(t!("sync-mime-the-attachment-is-no-longer-in"));
            };
            packed
                .entry(outer)
                .or_default()
                .push((removal.part % NESTED, removed));
            continue;
        }
        let Some(leaf) = leaves.get(removal.part).copied() else {
            bail!(t!("sync-mime-the-attachment-is-no-longer-in"));
        };
        let removed = forks.with(leaf, |shown| {
            is_listed(shown).then(|| Removed::of(shown, removal))
        });
        let Some(removed) = removed else {
            bail!(t!("sync-mime-only-attachments-can-be-removed"));
        };
        chosen.push((leaf, removed));
    }
    let eol = line_ending(raw);
    let own_text = own_text(&leaves);
    let boundaries = repack::Boundaries::of(&parsed);
    let mut names: Vec<(usize, String)> = Vec::new();
    let mut replaced: HashMap<usize, Vec<Vec<u8>>> = HashMap::new();
    let mut unsigned = false;
    let listed = super::listed_parts(&parsed);
    for (leaf, removed) in &chosen {
        still_inside(leaf, &removed.name, &leaves, &packed, &listed)?;
    }
    for (outer, mut files) in packed {
        let leaf = leaves[outer];
        files.sort_by_key(|(inner, _)| *inner);
        // The part itself goes too: there's only its own note to add.
        let mut parts = if chosen.iter().any(|(l, _)| std::ptr::eq(*l, leaf)) {
            Vec::new()
        } else {
            let places: Vec<usize> = files.iter().map(|(inner, _)| *inner).collect();
            let root = std::ptr::eq(leaf, &parsed);
            let rest = repack::without(leaf, &places, root, eol, &own_text)
                .with_context(|| t!("sync-mime-the-message-couldnt-be-rewritten"))?;
            if leaf.ctype.mimetype == "text/plain" && !tnef::is_tnef(leaf) {
                // The same files in the HTML beside it, or the message would
                // still hold what it says is gone.
                let (gone, kept): (Vec<_>, Vec<_>) = repack::held_all(leaf)
                    .into_iter()
                    .partition(|(i, _)| places.contains(i));
                let bare = |files: Vec<(usize, (removal::Hash, String))>| -> Vec<_> {
                    files.into_iter().map(|(_, held)| held).collect()
                };
                let (gone, kept) = (bare(gone), bare(kept));
                for html in repack::html_beside(&parsed, leaf) {
                    if let Some(part) = repack::twin(html, &gone, &kept, eol)? {
                        ensure!(
                            replaced.insert(address(html), vec![part]).is_none(),
                            t!("sync-mime-the-message-couldnt-be-rewritten")
                        );
                    }
                }
            }
            unsigned |= rest.unsigned;
            match rest.part {
                Some(part) => vec![part],
                None => Vec::new(),
            }
        };
        for (_, removed) in &files {
            names.push((leaf.raw_bytes.as_ptr() as usize, removed.name.clone()));
            parts.push(note(removed, when, eol));
        }
        replaced.insert(address(leaf), parts);
    }
    // winmail.dat itself removed: what only it says stays, as the message's.
    for (leaf, removed) in &chosen {
        names.push((leaf.raw_bytes.as_ptr() as usize, removed.name.clone()));
        let mut parts = repack::own_parts(leaf, &parsed, eol, &own_text, &boundaries);
        let within = replaced.remove(&address(leaf)).unwrap_or_default();
        if !parts.is_empty() || !within.is_empty() {
            parts.extend(within);
            parts.push(note(removed, when, eol));
            replaced.insert(address(leaf), parts);
        }
    }
    let replaced: HashMap<usize, Vec<u8>> = replaced
        .into_iter()
        .map(|(leaf, parts)| (leaf, repack::mixed(parts, eol, &boundaries)))
        .collect();
    names.sort_by_key(|(at, _)| *at);
    let names = names.into_iter().map(|(_, name)| name).collect();
    chosen.sort_by_key(|(leaf, _)| leaf.raw_bytes.as_ptr() as usize);
    // An AppleDouble's resource fork goes with its file.
    for i in 0..chosen.len() {
        if let Some(header) = forks.header_of(chosen[i].0, &leaves) {
            let removed = chosen[i].1.clone();
            chosen.push((header, removed));
        }
    }
    let mut plan = Plan {
        root: raw,
        removed: chosen
            .iter()
            .map(|(l, r)| (address(l), r.clone()))
            .collect(),
        replaced,
        parts: std::marker::PhantomData,
        when,
        eol,
        unsigned,
    };
    let mut out = Vec::with_capacity(raw.len().min(1 << 20));
    // The root itself replaced (the message is one attachment, or is
    // signed as a whole): its own fields kept, the new entity's after.
    let root_replaced = plan.removal(&parsed).is_some()
        || plan.replacement(&parsed).is_some()
        || (parsed
            .ctype
            .mimetype
            .eq_ignore_ascii_case("multipart/signed")
            && !parsed.subparts.is_empty());
    if root_replaced {
        let start = body_start(raw, &parsed).unwrap_or(raw.len());
        out.extend_from_slice(&message_fields(raw, start, plan.eol));
        // A message without MIME-Version gains one: its content is MIME now.
        if parsed.headers.get_first_value("MIME-Version").is_none() {
            out.extend_from_slice(format!("MIME-Version: 1.0{}", plan.eol).as_bytes());
        }
        let mut entity = Vec::new();
        if let Some(replacement) = plan.replacement(&parsed) {
            entity.extend_from_slice(replacement);
        } else if let Some(removal) = plan.removal(&parsed) {
            entity = note(removal, when, plan.eol);
        } else if let Some(first) = parsed.subparts.first() {
            plan.unsigned = true;
            plan.render(first, &mut entity)?;
        }
        out.extend_from_slice(&entity);
        // A single-part message ends with a line ending, as it did.
        if !out.ends_with(b"\n") {
            out.extend_from_slice(plan.eol.as_bytes());
        }
    } else {
        plan.render(&parsed, &mut out)?;
    }
    // Whatever mailparse left outside the root (nothing, normally).
    if let Some(range) = range_in(raw, parsed.raw_bytes)
        && !root_replaced
    {
        out.extend_from_slice(&raw[range.end..]);
    }
    let unsigned = plan.unsigned;
    Ok(Stripped {
        raw: out,
        names,
        unsigned,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn when() -> chrono::DateTime<chrono::FixedOffset> {
        chrono::DateTime::parse_from_rfc3339("2026-11-29T10:30:00+01:00").unwrap()
    }
    fn delete(part: usize) -> Removal {
        Removal {
            part,
            saved_as: None,
        }
    }

    const MIXED: &[u8] = b"From: Ana <ana@example.org>\r\n\
To: bo@example.net\r\n\
Subject: Plans\r\n\
Message-ID: <plans@example.org>\r\n\
MIME-Version: 1.0\r\n\
Content-Type: multipart/mixed; boundary=\"outer\"\r\n\
\r\n\
This is a multi-part message.\r\n\
--outer\r\n\
Content-Type: multipart/alternative; boundary=\"inner\"\r\n\
\r\n\
--inner\r\n\
Content-Type: text/plain; charset=utf-8\r\n\
\r\n\
See the attached plan.\r\n\
--inner\r\n\
Content-Type: text/html; charset=utf-8\r\n\
\r\n\
<p>See the attached plan.</p>\r\n\
--inner--\r\n\
--outer\r\n\
Content-Type: application/pdf; name=\"plan.pdf\"\r\n\
Content-Disposition: attachment; filename=\"plan.pdf\"\r\n\
Content-Transfer-Encoding: base64\r\n\
\r\n\
JVBERi0xLjQKJcfsj6IKNSAwIG9iago8PC9MZW5ndGggNiAwIFI+PgpzdHJlYW0KeJwr\r\n\
VAhUKFQwAEIDAwMDAwMDAwMDAwMDAwMDAwMDAwMDAwMDAwMDAwMDAwMDAwMDAwMDAwMD\r\n\
--outer\r\n\
Content-Type: image/png; name=\"photo.png\"\r\n\
Content-Disposition: attachment; filename=\"photo.png\"\r\n\
Content-Transfer-Encoding: base64\r\n\
\r\n\
iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGA\r\n\
--outer--\r\n\
Epilogue.\r\n";

    fn parsed(raw: &[u8]) -> crate::manage::model::Mail {
        let mut account = crate::manage::model::Account::new(crate::manage::model::Provider::Imap);
        account.id = "a".into();
        crate::sync::mime::parse_message(
            raw,
            &account,
            "a:1",
            crate::manage::model::Folder::Inbox,
            "INBOX",
            1,
        )
        .unwrap()
    }

    #[test]
    fn a_deleted_attachment_leaves_a_note_and_everything_else() {
        let before = parsed(MIXED);
        assert_eq!(before.attachments().len(), 2);
        let pdf = before.attachments()[0].part;
        let out = strip(MIXED, &[delete(pdf)], &when()).unwrap();
        assert_eq!(out.names, vec!["plan.pdf".to_owned()]);
        assert!(!out.unsigned);
        let text = String::from_utf8(out.raw.clone()).unwrap();
        // Headers, text, the other attachment, preamble and epilogue stay.
        assert!(text.starts_with("From: Ana <ana@example.org>\r\nTo: bo@example.net\r\n"));
        assert!(text.contains("This is a multi-part message.\r\n--outer\r\n"));
        assert!(text.contains("<p>See the attached plan.</p>"));
        assert!(text.contains("photo.png"));
        assert!(text.ends_with("--outer--\r\nEpilogue.\r\n"));
        // The PDF's data is gone, a note in its place.
        assert!(!text.contains("JVBERi0x"));
        assert!(text.contains(
            "Content-Type: text/x-moz-deleted; charset=UTF-8; name=\"Deleted: plan.pdf\""
        ));
        assert!(
            text.contains(
                "X-Mozilla-Altered: AttachmentDeleted; date=\"Sun Nov 29 10:30:00 2026\""
            )
        );
        assert!(text.contains("plan.pdf"));
        // Read again: one attachment left, the same text.
        let after = parsed(&out.raw);
        assert_eq!(after.attachments().len(), 1);
        assert_eq!(after.attachments()[0].name, "photo.png");
        assert!(after.has_attachments);
        assert_eq!(after.body, before.body);
        assert_eq!(after.html, before.html);
        assert_eq!(after.subject, "Plans");
        assert_eq!(after.message_id, before.message_id);
    }

    #[test]
    fn a_large_attachment_frees_its_room() {
        let line = "QUJDREVGR0hJSktMTU5PUFFSU1RVVldYWVphYmNkZWZnaGlqa2xtbm9wcXJzdHV2d3h5\r\n";
        let big = String::from_utf8_lossy(MIXED).replace(
            "JVBERi0xLjQK",
            &format!("{}JVBERi0xLjQK", line.repeat(20_000)),
        );
        let out = strip(big.as_bytes(), &[delete(2)], &when()).unwrap();
        assert!(out.raw.len() + 1_000_000 < big.len());
        assert_eq!(parsed(&out.raw).attachments().len(), 1);
    }

    #[test]
    fn every_attachment_can_go_and_the_message_has_none() {
        let before = parsed(MIXED);
        let parts: Vec<Removal> = before
            .attachments()
            .iter()
            .map(|a| delete(a.part))
            .collect();
        let out = strip(MIXED, &parts, &when()).unwrap();
        assert_eq!(out.names.len(), 2);
        let after = parsed(&out.raw);
        assert!(after.attachments().is_empty());
        assert!(!after.has_attachments);
        // The notes aren't body text either.
        assert_eq!(after.body, before.body);
        // Removing again finds nothing to remove: notes aren't attachments.
        let leaves_after = {
            let p = mailparse::parse_mail(&out.raw).unwrap();
            let mut l = Vec::new();
            collect_leaves(&p, &mut l);
            l.len()
        };
        assert_eq!(leaves_after, 4);
        assert!(strip(&out.raw, &[delete(2)], &when()).is_err());
    }

    #[test]
    fn a_detached_attachment_says_where_it_was_saved() {
        let out = strip(
            MIXED,
            &[Removal {
                part: 3,
                saved_as: Some("/home/ana/Pictures/photo.png".into()),
            }],
            &when(),
        )
        .unwrap();
        let text = String::from_utf8(out.raw).unwrap();
        assert!(text.contains("X-Mozilla-Altered: AttachmentDetached"));
        assert!(text.contains("/home/ana/Pictures/photo.png"));
        assert!(text.contains("JVBERi0x"));
        assert!(!text.contains("iVBORw0KGgo"));
    }

    #[test]
    fn text_parts_and_unknown_parts_are_refused() {
        // Part 0 is the plain text, 1 the HTML.
        assert!(strip(MIXED, &[delete(0)], &when()).is_err());
        assert!(strip(MIXED, &[delete(1)], &when()).is_err());
        assert!(strip(MIXED, &[delete(9)], &when()).is_err());
        assert!(strip(MIXED, &[], &when()).is_err());
    }

    #[test]
    fn non_ascii_names_are_encoded_and_read_back() {
        let raw = b"From: a@example.org\r\nSubject: x\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=b\r\n\r\n--b\r\nContent-Type: text/plain\r\n\r\nHi\r\n--b\r\nContent-Type: application/octet-stream\r\nContent-Disposition: attachment; filename*=UTF-8''%C3%9Cbersicht%0D%0A.xlsx\r\n\r\nDATA\r\n--b--\r\n";
        let out = strip(raw, &[delete(1)], &when()).unwrap();
        assert_eq!(out.names, vec!["Übersicht\r\n.xlsx".to_owned()]);
        let p = mailparse::parse_mail(&out.raw).unwrap();
        let note = &p.subparts[1];
        assert!(is_removed(&note.ctype.mimetype));
        // The line break in the name became a space: no header injection.
        assert_eq!(
            note.get_content_disposition()
                .params
                .get("filename")
                .map(String::as_str),
            Some("Deleted: Übersicht  .xlsx")
        );
        assert!(note.get_body().unwrap().contains("Übersicht"));
    }

    #[test]
    fn a_message_that_is_one_attachment_keeps_its_headers() {
        let raw = b"From: a@example.org\nSubject: Scan\nMIME-Version: 1.0\nContent-Type: application/pdf; name=scan.pdf\nContent-Transfer-Encoding: base64\nContent-Disposition: attachment; filename=scan.pdf\n\nJVBERi0xLjQK\n";
        let out = strip(raw, &[delete(0)], &when()).unwrap();
        let text = String::from_utf8(out.raw.clone()).unwrap();
        assert!(text.starts_with("From: a@example.org\nSubject: Scan\nMIME-Version: 1.0\nContent-Type: text/x-moz-deleted"));
        assert_eq!(text.matches("Content-Type:").count(), 1);
        assert_eq!(text.matches("Content-Transfer-Encoding:").count(), 1);
        assert!(!text.contains("JVBERi0x"));
        let after = parsed(&out.raw);
        assert_eq!(after.subject, "Scan");
        assert!(after.attachments().is_empty());
    }

    #[test]
    fn a_signed_message_is_unwrapped_to_what_it_signed() {
        let raw = b"From: a@example.org\r\nSubject: Signed\r\nMIME-Version: 1.0\r\nContent-Type: multipart/signed; protocol=\"application/pgp-signature\"; micalg=pgp-sha256; boundary=s\r\n\r\n--s\r\nContent-Type: multipart/mixed; boundary=m\r\n\r\n--m\r\nContent-Type: text/plain\r\n\r\nSigned text\r\n--m\r\nContent-Type: application/zip; name=a.zip\r\nContent-Disposition: attachment; filename=a.zip\r\nContent-Transfer-Encoding: base64\r\n\r\nUEsDBBQ=\r\n--m--\r\n\r\n--s\r\nContent-Type: application/pgp-signature; name=signature.asc\r\n\r\n-----BEGIN PGP SIGNATURE-----\r\nabc\r\n-----END PGP SIGNATURE-----\r\n--s--\r\n";
        let before = parsed(raw);
        let zip = before
            .attachments()
            .iter()
            .find(|a| a.name == "a.zip")
            .unwrap()
            .part;
        let out = strip(raw, &[delete(zip)], &when()).unwrap();
        assert!(out.unsigned);
        let text = String::from_utf8(out.raw.clone()).unwrap();
        assert!(!text.contains("multipart/signed"));
        assert!(!text.contains("PGP SIGNATURE"));
        assert!(!text.contains("UEsDBBQ="));
        assert!(text.starts_with("From: a@example.org\r\nSubject: Signed\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=m\r\n"));
        let after = parsed(&out.raw);
        assert_eq!(after.body.as_deref(), Some("Signed text"));
        assert!(after.attachments().is_empty());
    }

    #[test]
    fn notes_written_by_thunderbird_are_not_attachments() {
        let raw = b"From: a@example.org\r\nSubject: x\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=b\r\n\r\n--b\r\nContent-Type: text/plain\r\n\r\nHi\r\n--b\r\nContent-Type: text/x-moz-deleted; name=\"Deleted: a.pdf\"\r\nContent-Transfer-Encoding: 8bit\r\nContent-Disposition: inline; filename=\"Deleted: a.pdf\"\r\nX-Mozilla-Altered: AttachmentDeleted; date=\"Mon Jan 01 10:00:00 2024\"\r\n\r\nYou deleted an attachment from this message.\r\n--b--\r\n";
        let m = parsed(raw);
        assert!(m.attachments().is_empty());
        assert!(!m.has_attachments);
        assert_eq!(m.body.as_deref(), Some("Hi"));
    }
}
