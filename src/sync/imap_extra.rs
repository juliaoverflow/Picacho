//! More IMAP extensions: limits on how many messages a command may name
//! (MESSAGELIMIT, RFC 9738), a mailbox's batches by UID (UIDBATCHES, RFC
//! 10022), annotations and rights returned with the
//! folder list (LIST-METADATA, RFC 9590; LIST-MYRIGHTS, RFC 8440), the
//! server's language (LANGUAGE and I18NLEVEL, RFC 5255), sorting by the
//! names shown (SORT=DISPLAY, RFC 5957), named searches kept on the server
//! (FILTERS, RFC 5466), URLFETCH's decoded parts (URLAUTH=BINARY, RFC
//! 5524), referrals to other servers (LOGIN-REFERRALS, RFC 2221;
//! MAILBOX-REFERRALS, RFC 2193), per-message annotations (ANNOTATE, RFC
//! 5257), signing out without disconnecting (UNAUTHENTICATE, RFC 8437) and
//! Sieve scripts run on IMAP events (IMAPSIEVE, RFC 6785).
//!
//! As the rest of Sync, these only talk to the server.
use super::imap::{
    ImapSession, Token, encode_name, other_lines, quote, responses, tokens, untagged_replies,
};
use crate::sync::imap_session::ImapError;
use anyhow::{Context, Result, bail, ensure};

/// A reply's words with their parentheses made into lists.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Item {
    Text(String),
    Nil,
    List(Vec<Item>),
}
/// How deep lists in a reply are made into lists: deeper ones (no reply
/// read here nests more than a few) are left out, as `Nil`, rather than
/// recursed into without end.
const MAX_LIST_DEPTH: usize = 32;

fn tree(line: &str) -> Vec<Item> {
    fn take(it: &mut std::vec::IntoIter<Token>, depth: usize) -> Vec<Item> {
        let mut out = Vec::new();
        while let Some(t) = it.next() {
            match t {
                Token::Open if depth >= MAX_LIST_DEPTH => {
                    // Passed over to its close, without recursing.
                    let mut open = 1usize;
                    for t in it.by_ref() {
                        match t {
                            Token::Open => open += 1,
                            Token::Close => open -= 1,
                            _ => {}
                        }
                        if open == 0 {
                            break;
                        }
                    }
                    out.push(Item::Nil);
                }
                Token::Open => out.push(Item::List(take(it, depth + 1))),
                Token::Close => return out,
                Token::Nil => out.push(Item::Nil),
                Token::Text(s) => out.push(Item::Text(s)),
            }
        }
        out
    }
    take(&mut tokens(line).into_iter(), 0)
}
fn text(i: Option<&Item>) -> Option<&str> {
    match i {
        Some(Item::Text(t)) => Some(t),
        _ => None,
    }
}

// ----- MESSAGELIMIT (RFC 9738) -----

/// A command's MESSAGELIMIT response code (RFC 9738 §3.1): the server's
/// limit, and the lowest UID it processed (the rest are below it), where
/// it says.
pub(crate) fn message_limit_code(heard: &[u8]) -> Option<(u32, Option<u32>)> {
    let text = String::from_utf8_lossy(heard);
    let upper = text.to_ascii_uppercase();
    let at = upper.find("[MESSAGELIMIT ")? + "[MESSAGELIMIT ".len();
    let end = at + upper[at..].find(']')?;
    let mut words = upper[at..end].split_ascii_whitespace();
    let limit = words.next()?.parse().ok()?;
    let last = words.next().and_then(|w| w.parse().ok());
    Some((limit, last))
}

// ----- UIDBATCHES (RFC 10022) -----

/// The smallest batch a client may ask for (RFC 10022 §3.1.3).
pub(crate) const MIN_UID_BATCH: u32 = 500;
/// The most messages a range of batches may span (§3.1.5).
const MAX_UID_BATCHES_SPAN: u64 = 100_000;
/// The most ranges read of one reply: a range of batches never spans more
/// than `MAX_UID_BATCHES_SPAN` messages, so at most this many batches.
const MAX_UID_BATCH_RANGES: usize = (MAX_UID_BATCHES_SPAN / MIN_UID_BATCH as u64) as usize;

/// `UIDBATCHES size first:last` (RFC 10022 §3.1): the UID ranges of the
/// selected mailbox's batches `first` to `last` of `size` messages each,
/// batch 1 the newest, as (highest, lowest) UIDs. The UIDs needn't be
/// messages' (§3.1.4), and a batch may hold fewer than `size`. Refusals
/// (TOOFEW, TOOMANY, LIMIT) come back as `ImapError::No` or `Bad`.
pub(crate) fn uid_batches(
    session: &mut ImapSession,
    size: u32,
    first: u32,
    last: u32,
) -> crate::sync::imap_session::ImapResult<Vec<(u32, u32)>> {
    let spans = u64::from(last.saturating_sub(first)) + 1;
    if size < MIN_UID_BATCH
        || first == 0
        || last < first
        || spans * u64::from(size) > MAX_UID_BATCHES_SPAN
    {
        return Err(ImapError::Bad(format!("UIDBATCHES {size} {first}:{last}")));
    }
    let data =
        session.run_command_and_read_response(format!("UIDBATCHES {size} {first}:{last}"))?;
    uid_batches_reply(&data).map_err(|e| ImapError::Bad(format!("{e:#}")))
}

/// The ranges of a UIDBATCHES reply: `* UIDBATCHES (TAG "a") 9:5,4:1`,
/// highest first; none where the mailbox (or the batches asked for) is
/// empty (§3.1.6).
pub(crate) fn uid_batches_reply(data: &[u8]) -> Result<Vec<(u32, u32)>> {
    let mut out = Vec::new();
    for line in super::imap::other_lines(data, "UIDBATCHES")? {
        // The search correlator, `(TAG "…")`, comes first.
        let rest = match line.strip_prefix('(') {
            Some(after) => after.split_once(')').map_or("", |(_, r)| r),
            None => &line,
        };
        for part in rest.trim().split(',').filter(|p| !p.trim().is_empty()) {
            ensure!(
                out.len() < MAX_UID_BATCH_RANGES,
                t!("sync-imap-ext-the-servers-search-result-is-too")
            );
            let (a, b) = part.trim().split_once(':').unwrap_or((part, part));
            let (a, b): (u32, u32) = (
                a.trim()
                    .parse()
                    .with_context(|| t!("sync-imap-ext-invalid-imap-sequence-set"))?,
                b.trim()
                    .parse()
                    .with_context(|| t!("sync-imap-ext-invalid-imap-sequence-set"))?,
            );
            ensure!(a > 0 && b > 0, t!("sync-imap-ext-invalid-imap-uid-0"));
            out.push((a.max(b), a.min(b)));
        }
    }
    Ok(out)
}

/// The part of a UID set below `last` (what a command cut short by
/// MESSAGELIMIT left, as it works from the highest UID down); `None` where
/// nothing is left.
pub(crate) fn set_below(set: &str, last: u32) -> Option<String> {
    if last <= 1 {
        return None;
    }
    let mut parts = Vec::new();
    for part in set.split(',') {
        let (lo, hi) = match part.split_once(':') {
            Some((a, b)) => (a, b),
            None => (part, part),
        };
        let num = |s: &str| -> Option<u32> {
            if s == "*" {
                Some(u32::MAX)
            } else {
                s.trim().parse().ok()
            }
        };
        let (Some(a), Some(b)) = (num(lo), num(hi)) else {
            continue;
        };
        let (a, b) = (a.min(b), a.max(b));
        if a >= last {
            continue;
        }
        let b = b.min(last - 1);
        parts.push(if a == b {
            a.to_string()
        } else {
            format!("{a}:{b}")
        });
    }
    (!parts.is_empty()).then(|| parts.join(","))
}

// ----- CONDSTORE's conditional STORE (RFC 7162 §3.1.3) -----

/// The most UIDs a `[MODIFIED …]` code is read for: no more than one
/// STORE names (`Connection::batch`, at most a few hundred).
const MAX_MODIFIED: usize = 100_000;

/// The messages a conditional STORE (UNCHANGEDSINCE) left alone because
/// they changed since, as its reply's `[MODIFIED set]` names them (UIDs,
/// for UID STORE). Empty where it changed every one, or the set can't be
/// read; at most `MAX_MODIFIED`.
pub(crate) fn modified_uids(heard: &[u8]) -> Vec<u32> {
    let text = String::from_utf8_lossy(heard);
    let upper = text.to_ascii_uppercase();
    let Some(at) = upper.find("[MODIFIED ").map(|at| at + "[MODIFIED ".len()) else {
        return Vec::new();
    };
    let Some(end) = upper[at..].find(']').map(|end| at + end) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for part in text[at..end].trim().split(',') {
        let (lo, hi) = part.split_once(':').unwrap_or((part, part));
        let (Ok(lo), Ok(hi)) = (lo.trim().parse::<u32>(), hi.trim().parse::<u32>()) else {
            return Vec::new();
        };
        let (lo, hi) = (lo.min(hi), lo.max(hi));
        if lo == 0 || out.len() as u64 + u64::from(hi - lo) >= MAX_MODIFIED as u64 {
            return Vec::new();
        }
        out.extend(lo..=hi);
    }
    out
}

// ----- OBJECTID's EMAILID search key (RFC 8474 §6) -----

/// The SEARCH key finding a message by its EMAILID (`EMAILID M6d99…`),
/// where `id` is one: RFC 8474 §4's objectid, 1 to 255 of A-Z a-z 0-9
/// `_` `-`. Anything else would be read as other search keys.
pub(crate) fn email_id_criterion(id: &str) -> Option<String> {
    let valid = (1..=255).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
    valid.then(|| format!("EMAILID {id}"))
}

// ----- LIST-METADATA (RFC 9590) and LIST-MYRIGHTS (RFC 8440) -----

/// One folder as LIST … RETURN (MYRIGHTS METADATA (…)) describes it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct ListedExtras {
    /// The folder's name, as the cache keeps it (modified UTF-7).
    pub(crate) name: String,
    /// The sign-in's rights there (RFC 4314 letters), where asked.
    pub(crate) rights: Option<String>,
    /// Annotations asked for, with their values (`None`: not set).
    pub(crate) metadata: Vec<(String, Option<String>)>,
}

/// Folders' rights (RFC 8440) and annotations (RFC 9590) in one LIST,
/// instead of a MYRIGHTS and a GETMETADATA for each: `rights` asks for
/// MYRIGHTS, `entries` for those annotations.
pub(crate) fn list_extras(
    session: &mut ImapSession,
    pattern: &str,
    rights: bool,
    entries: &[&str],
    utf8: bool,
) -> Result<Vec<ListedExtras>> {
    ensure!(
        entries
            .iter()
            .all(|e| e.starts_with('/') && !e.contains([' ', '\r', '\n', '"'])),
        t!("sync-imap-ext-invalid-metadata-entry")
    );
    let mut options = Vec::new();
    if rights {
        options.push("MYRIGHTS".to_owned());
    }
    if !entries.is_empty() {
        // §2: MAXSIZE keeps a huge annotation out of the listing.
        options.push(format!("METADATA ({}) MAXSIZE 4096", entries.join(" ")));
    }
    let command = format!(
        "LIST \"\" {} RETURN ({})",
        quote(pattern)?,
        options.join(" ")
    );
    let data = session.run_command_and_read_response(command)?;
    Ok(parse_list_extras(&data, utf8))
}

fn parse_list_extras(data: &[u8], utf8: bool) -> Vec<ListedExtras> {
    let mut out: Vec<ListedExtras> = Vec::new();
    fn entry(out: &mut Vec<ListedExtras>, name: String) -> usize {
        match out.iter().position(|e| e.name == name) {
            Some(i) => i,
            None => {
                out.push(ListedExtras {
                    name,
                    ..Default::default()
                });
                out.len() - 1
            }
        }
    }
    let name_of = |t: Option<&Item>| -> Option<String> {
        let raw = text(t)?;
        Some(if utf8 {
            encode_name(raw)
        } else {
            raw.to_owned()
        })
    };
    // Untagged responses, each whole with its literals (a value of
    // several lines, a name sent as a literal).
    for reply in untagged_replies(data) {
        let rest: &str = &reply;
        let upper = rest.to_ascii_uppercase();
        if upper.starts_with("MYRIGHTS ") {
            let words = tree(&rest[9..]);
            if let (Some(name), Some(r)) = (name_of(words.first()), text(words.get(1))) {
                let i = entry(&mut out, name);
                out[i].rights = Some(r.to_owned());
            }
        } else if upper.starts_with("METADATA ") {
            let words = tree(&rest[9..]);
            let (Some(name), Some(Item::List(values))) = (name_of(words.first()), words.get(1))
            else {
                continue;
            };
            let i = entry(&mut out, name);
            for pair in values.chunks(2) {
                let Some(key) = text(pair.first()) else {
                    continue;
                };
                let value = text(pair.get(1)).map(str::to_owned);
                out[i].metadata.push((key.to_owned(), value));
            }
        }
    }
    out
}

// ----- LANGUAGE and I18NLEVEL (RFC 5255) -----

/// Asks the server for its replies in `language` (a BCP 47 tag, the
/// interface's), where it has LANGUAGE (§3.1): its alerts and refusals,
/// shown as they come, are then in the person's language. Returns the
/// language it chose.
pub(crate) fn set_language(session: &mut ImapSession, language: &str) -> Result<Option<String>> {
    let tag: String = language
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
        .collect();
    if tag.is_empty() {
        return Ok(None);
    }
    // A language it lacks is refused (NO); the default stays.
    let data = match session.run_command_and_read_response(format!("LANGUAGE {tag}")) {
        Ok(d) => d,
        Err(ImapError::No(_) | ImapError::Bad(_)) => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    Ok(chosen_language(&data))
}

/// The language a LANGUAGE reply says is in use (`* LANGUAGE (de)`).
fn chosen_language(data: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(data);
    text.lines().find_map(|l| {
        let rest = l.strip_prefix("* ")?;
        rest.get(..9)
            .filter(|p| p.eq_ignore_ascii_case("LANGUAGE "))?;
        let list = rest[9..]
            .trim()
            .trim_start_matches('(')
            .trim_end_matches(')');
        list.split_ascii_whitespace().next().map(str::to_owned)
    })
}

/// With I18NLEVEL=2 (§4.7), the comparator searches and sorts use: the
/// Unicode case-insensitive one (RFC 5051), so a search for "élan" finds
/// "Élan". Returns whether the server took it.
pub(crate) fn use_unicode_comparator(session: &mut ImapSession) -> Result<bool> {
    super::imap::optional(session.run_command_and_check_ok("COMPARATOR \"i;unicode-casemap\""))
}

// ----- SORT=DISPLAY (RFC 5957) -----

/// What a mailbox can be ordered by on the server, for the message list.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum SortBy {
    /// The sender's name shown (DISPLAYFROM, RFC 5957 §3).
    Sender,
    /// The first recipient's name shown (DISPLAYTO).
    Recipient,
    /// The subject without "Re:" and "Fwd:" (RFC 5256 §2.1's base subject).
    Subject,
    /// The message's size (RFC 5256 SIZE).
    Size,
}

impl SortBy {
    /// Whether the server needs SORT=DISPLAY for it, beyond SORT.
    pub(crate) fn needs_display(self) -> bool {
        matches!(self, Self::Sender | Self::Recipient)
    }
}

/// The SORT key for ordering by sender or recipient: the name shown
/// (DISPLAYFROM, DISPLAYTO, RFC 5957 §3) where the server has SORT=DISPLAY,
/// else the address's mailbox part (RFC 5256 FROM, TO).
pub(crate) fn sort_key(by_sender: bool, display: bool) -> &'static str {
    match (by_sender, display) {
        (true, true) => "DISPLAYFROM",
        (true, false) => "FROM",
        (false, true) => "DISPLAYTO",
        (false, false) => "TO",
    }
}

/// The SORT criteria for `by`, `reverse` from Z to A (or largest first):
/// messages that tie newest first either way (RFC 5256 §3's further
/// keys), as the message list keeps ties.
pub(crate) fn sort_order(by: SortBy, reverse: bool) -> String {
    let key = match by {
        SortBy::Sender => sort_key(true, true),
        SortBy::Recipient => sort_key(false, true),
        SortBy::Subject => "SUBJECT",
        SortBy::Size => "SIZE",
    };
    if reverse {
        format!("REVERSE {key} REVERSE DATE")
    } else {
        format!("{key} REVERSE DATE")
    }
}

/// UIDs matching `criteria`, ordered by `by` as people see it, `reverse`
/// from Z to A or largest first (SORT, RFC 5256, with RFC 5957's keys);
/// at most `most` of them, and whether that was all.
pub(crate) fn sorted_by(
    session: &mut ImapSession,
    by: SortBy,
    reverse: bool,
    criteria: &str,
    most: usize,
) -> Result<(Vec<u32>, bool)> {
    ensure!(
        !criteria.is_empty() && !criteria.contains(['\r', '\n', '{']),
        t!("sync-imap-invalid-imap-fetch")
    );
    let order = sort_order(by, reverse);
    let charset = if criteria.is_ascii() {
        "US-ASCII"
    } else {
        "UTF-8"
    };
    let data = session
        .run_command_and_read_response(format!("UID SORT ({order}) {charset} {criteria}"))?;
    sort_reply(&data, most)
}

/// The UIDs of a SORT reply in its order, at most `most` (and whether
/// those were all); a UID given twice counts once, where it first came.
fn sort_reply(data: &[u8], most: usize) -> Result<(Vec<u32>, bool)> {
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for line in other_lines(data, "SORT")? {
        // With CONDSTORE, `(MODSEQ n)` may end the line (RFC 7162
        // §3.1.5); it is no UID.
        let line = line.find('(').map_or(&line[..], |at| &line[..at]);
        for word in line.split_ascii_whitespace() {
            let uid = word
                .parse::<u32>()
                .ok()
                .filter(|u| *u > 0)
                .context(t!("sync-imap-ext-invalid-imap-sort-response"))?;
            if !seen.insert(uid) {
                continue;
            }
            if out.len() == most {
                return Ok((out, false));
            }
            out.push(uid);
        }
    }
    Ok((out, true))
}

// ----- FILTERS (RFC 5466) -----

/// The longest search name used.
const MOST_FILTER_NAME: usize = 255;

/// The annotation a named filter is kept in (§3.1): `/private/filters/
/// values/<name>` (the search criteria) and `…/descriptions/<name>`.
fn filter_entries(name: &str, shared: bool) -> Result<(String, String)> {
    // Never a control character (or more than a name could be): names
    // come from the server and from saved tabs, and go back in commands.
    ensure!(
        !name.is_empty()
            && name.len() <= MOST_FILTER_NAME
            && !name.chars().any(char::is_control)
            && !name.contains(['/', ' ', '"', '\\', '*', '%', '(', ')', '[', ']', '{', '}']),
        t!("sync-imap-extra-that-filter-name-cant-be-used")
    );
    let scope = if shared { "shared" } else { "private" };
    Ok((
        format!("/{scope}/filters/values/{name}"),
        format!("/{scope}/filters/descriptions/{name}"),
    ))
}

/// Keeps a named search on the server (RFC 5466 §3.1: an annotation of the
/// server): `criteria` as IMAP search keys, with a description. `None`
/// removes it. Other mail apps on the account then offer it too.
pub(crate) fn set_filter(
    session: &mut ImapSession,
    strings: &super::imap_ext::Strings,
    name: &str,
    criteria: Option<(&str, &str)>,
) -> Result<bool> {
    let (value, description) = filter_entries(name, false)?;
    let ok = super::imap_ext::set_metadata(session, strings, "", &value, criteria.map(|c| c.0))?;
    if ok {
        super::imap_ext::set_metadata(
            session,
            strings,
            "",
            &description,
            criteria.map(|c| c.1).filter(|d| !d.is_empty()),
        )?;
    }
    Ok(ok)
}

/// The search key that finds what a named filter finds (FILTER, RFC 5466
/// §3.2), for SEARCH or SORT in the selected mailbox.
pub(crate) fn filter_criteria(name: &str) -> Result<String> {
    filter_entries(name, false)?;
    Ok(format!("FILTER {}", quote(name)?))
}

/// The most named searches read from the server: more than anyone keeps,
/// so a server listing endless ones costs no more than this.
const MOST_FILTERS: usize = 500;
/// The longest search criteria or description kept; GETMETADATA's
/// MAXSIZE already holds back longer values.
const MOST_FILTER_TEXT: usize = 64 * 1024;

/// A search kept on the server under a name (RFC 5466 §3.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NamedFilter {
    pub(crate) name: String,
    /// Its IMAP search criteria.
    pub(crate) criteria: String,
    /// What it is for, as written by whoever kept it.
    pub(crate) description: Option<String>,
    /// Kept for everyone on the server (`/shared/filters/…`, usually by
    /// its administrators) rather than for the person alone.
    pub(crate) shared: bool,
}

/// The FILTERS annotations read: each scope's criteria and descriptions.
const FILTER_ENTRIES: [&str; 4] = [
    "/private/filters/values",
    "/private/filters/descriptions",
    "/shared/filters/values",
    "/shared/filters/descriptions",
];

/// The searches kept on the server (`/private/filters/values/<name>`, with
/// `…/descriptions/<name>`), the person's own and those shared with
/// everyone (`/shared/filters/…`), by name. A shared one named as one of
/// the person's own is left out: the FILTER key finds the person's own.
/// Names this client couldn't ask for again (see `filter_entries`) are
/// left out too.
pub(crate) fn named_filters(session: &mut ImapSession) -> Result<Vec<NamedFilter>> {
    let values = super::imap_ext::get_metadata_children(session, "", &FILTER_ENTRIES)?;
    Ok(filters_from(values))
}

/// Named searches from FILTERS' annotations: (entry, value) pairs.
fn filters_from(values: Vec<(String, Option<String>)>) -> Vec<NamedFilter> {
    // (shared, name): the person's own sort first.
    let mut criteria = std::collections::BTreeMap::new();
    let mut descriptions = std::collections::HashMap::new();
    let child = |entry: &str, parent: &str| -> Option<String> {
        let rest = entry
            .get(..parent.len())
            .filter(|p| p.eq_ignore_ascii_case(parent))
            .map(|_| &entry[parent.len()..])?;
        let name = rest.strip_prefix('/')?;
        filter_entries(name, false).ok()?;
        Some(name.to_owned())
    };
    let text = |v: String| -> Option<String> {
        let v = v.trim();
        (!v.is_empty() && v.len() <= MOST_FILTER_TEXT).then(|| v.to_owned())
    };
    for (entry, value) in values {
        let Some(value) = value.and_then(text) else {
            continue;
        };
        for (scope, shared) in [("/private", false), ("/shared", true)] {
            if let Some(name) = child(&entry, &format!("{scope}/filters/values")) {
                // Criteria are only shown, but never with a line break.
                if criteria.len() < MOST_FILTERS && !value.contains(['\r', '\n']) {
                    criteria.insert((shared, name), value);
                }
                break;
            }
            if let Some(name) = child(&entry, &format!("{scope}/filters/descriptions")) {
                if descriptions.len() < MOST_FILTERS {
                    descriptions.insert((shared, name), value);
                }
                break;
            }
        }
    }
    let own: std::collections::HashSet<String> = criteria
        .keys()
        .filter(|(shared, _)| !shared)
        .map(|(_, name)| name.clone())
        .collect();
    criteria
        .into_iter()
        .filter(|((shared, name), _)| !shared || !own.contains(name))
        .map(|((shared, name), criteria)| NamedFilter {
            description: descriptions.remove(&(shared, name.clone())),
            name,
            criteria,
            shared,
        })
        .collect()
}

// ----- URLAUTH (RFC 4467) and URLFETCH with BINARY (RFC 5524) -----

/// The longest URL sent with URLFETCH: RFC 5092 URLs with an RFC 4467
/// token are a few hundred bytes.
pub(crate) const MAX_URL: usize = 4096;

/// Whether `url` is an IMAP URL that URLFETCH can be asked for: `imap://`,
/// authorized (`;URLAUTH=`, RFC 4467 §3), naming a message (`;UID=`), and
/// within `MAX_URL` without spaces, quotes or control characters.
pub(crate) fn fetchable_url(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    url.len() <= MAX_URL
        && lower.starts_with("imap://")
        && lower.contains(";urlauth=")
        && lower.contains(";uid=")
        && !url
            .chars()
            .any(|c| c.is_control() || c.is_whitespace() || matches!(c, '"' | '\\'))
}

/// The content of a URLAUTH-authorized URL (URLFETCH, RFC 4467 §7), with
/// RFC 5524's BINARY: a body part as the server decoded it, rather than in
/// its transfer encoding. `None` where the server wouldn't give it.
pub(crate) fn urlfetch_binary(session: &mut ImapSession, url: &str) -> Result<Option<Vec<u8>>> {
    ensure!(fetchable_url(url), t!("sync-imap-invalid-imap-fetch"));
    let data =
        session.run_command_and_read_response(format!("URLFETCH ({} BINARY)", quote(url)?))?;
    Ok(urlfetch_data(&data))
}

/// The content of a URLAUTH-authorized URL (URLFETCH, RFC 4467 §7), as
/// IMAP's FETCH BODY gives it: a message whole, a body part in its
/// transfer encoding. `None` where the server wouldn't give it.
pub(crate) fn urlfetch(session: &mut ImapSession, url: &str) -> Result<Option<Vec<u8>>> {
    ensure!(fetchable_url(url), t!("sync-imap-invalid-imap-fetch"));
    let data = session.run_command_and_read_response(format!("URLFETCH {}", quote(url)?))?;
    Ok(urlfetch_data(&data))
}

/// Whether an IMAP URL names a part of a message (`;SECTION=…`), not the
/// message whole.
pub(crate) fn url_names_part(url: &str) -> bool {
    url.to_ascii_lowercase().contains(";section=")
}

/// Stops every URL the account authorized from working (RESETKEY, RFC
/// 4467 §6.3): the server makes new keys for all its mailboxes, so links
/// handed to other servers (BURL submissions) and people can't be used
/// to read the mail any more.
pub(crate) fn reset_url_keys(session: &mut ImapSession) -> Result<()> {
    session.run_command_and_check_ok("RESETKEY")?;
    Ok(())
}

/// The data in a URLFETCH reply: `* URLFETCH "url" (BINARY ~{n}\r\n<n
/// bytes>)` (RFC 5524), or the RFC 4467 form `* URLFETCH "url" {n}\r\n…`;
/// NIL gives none. The URL is passed over whole, quoted or a literal, so
/// nothing in it is taken for the data.
fn urlfetch_data(data: &[u8]) -> Option<Vec<u8>> {
    let start = data
        .windows(11)
        .position(|w| w.eq_ignore_ascii_case(b"* URLFETCH "))?;
    let rest = &data[start + 11..];
    let after_url = skip_string(rest)?;
    let mut rest = trim_spaces(&rest[after_url..]);
    if let Some(inside) = rest.strip_prefix(b"(") {
        // Extended items (RFC 5524 §2): BINARY's value, past any other.
        let at = inside
            .windows(7)
            .position(|w| w.eq_ignore_ascii_case(b"BINARY "))?;
        rest = trim_spaces(&inside[at + 7..]);
    }
    nstring(rest, usize::MAX)
}

/// Where a quoted string or literal at the start of `data` ends.
fn skip_string(data: &[u8]) -> Option<usize> {
    match data.first()? {
        b'"' => {
            let mut at = 1;
            while at < data.len() {
                match data[at] {
                    b'\\' => at += 2,
                    b'"' => return Some(at + 1),
                    b'\r' | b'\n' => return None,
                    _ => at += 1,
                }
            }
            None
        }
        _ => {
            let (start, n) = literal_at(data)?;
            start.checked_add(n).filter(|end| *end <= data.len())
        }
    }
}

fn trim_spaces(data: &[u8]) -> &[u8] {
    let n = data.iter().take_while(|b| **b == b' ').count();
    &data[n..]
}

/// A literal (`{n}`, `{n+}` or literal8's `~{n}`, then CRLF) at the start
/// of `data`: where its bytes start, and how many.
fn literal_at(data: &[u8]) -> Option<(usize, usize)> {
    let data_start = usize::from(data.first() == Some(&b'~'));
    let body = data.get(data_start..)?.strip_prefix(b"{")?;
    let close = body.iter().position(|b| *b == b'}')?;
    let digits = &body[..close];
    let digits = digits.strip_suffix(b"+").unwrap_or(digits);
    if digits.is_empty() || digits.len() > 10 || !digits.iter().all(u8::is_ascii_digit) {
        return None;
    }
    let n: usize = std::str::from_utf8(digits).ok()?.parse().ok()?;
    let after = data_start + 1 + close + 1;
    data.get(after..after + 2)
        .filter(|crlf| *crlf == b"\r\n")
        .map(|_| (after + 2, n))
}

/// An nstring or literal8 at the start of `data`: a literal's bytes, a
/// quoted string's text, or none for NIL, an error phrase (RFC 5259's
/// `(ERROR …)`), a literal larger than `most` or one cut short.
fn nstring(data: &[u8], most: usize) -> Option<Vec<u8>> {
    match data.first()? {
        b'"' => {
            let end = skip_string(data)?;
            let mut out = Vec::with_capacity(end);
            let mut escaped = false;
            for b in &data[1..end - 1] {
                if escaped || *b != b'\\' {
                    out.push(*b);
                    escaped = false;
                } else {
                    escaped = true;
                }
            }
            (out.len() <= most).then_some(out)
        }
        b'{' | b'~' => {
            let (start, n) = literal_at(data)?;
            if n > most {
                return None;
            }
            data.get(start..start.checked_add(n)?).map(<[u8]>::to_vec)
        }
        _ => None,
    }
}

// ----- CONVERT (RFC 5259) -----

/// A body part's IMAP section ("2", "1.3"): what CONVERT is asked for.
fn valid_section(section: &str) -> bool {
    !section.is_empty()
        && section.len() <= 64
        && section
            .split('.')
            .all(|n| !n.is_empty() && n.len() <= 9 && n.bytes().all(|b| b.is_ascii_digit()))
}

/// A media type fit to send quoted (`type/subtype`, RFC 6838 §4.2).
fn valid_media_type(mime: &str) -> bool {
    let token = |t: &str| {
        !t.is_empty()
            && t.len() <= 127
            && t.bytes().all(|b| {
                b.is_ascii_alphanumeric()
                    || matches!(
                        b,
                        b'!' | b'#' | b'$' | b'&' | b'-' | b'^' | b'_' | b'.' | b'+'
                    )
            })
    };
    mime.split_once('/')
        .is_some_and(|(t, s)| token(t) && token(s))
}

/// The media types the server can convert message `uid`'s part `section`
/// to (AVAILABLECONVERSIONS, RFC 5259 §8.4), lowercase. Empty where it
/// can convert it to nothing (or says why not).
pub(crate) fn available_conversions(
    session: &mut ImapSession,
    uid: u32,
    section: &str,
) -> Result<Vec<String>> {
    ensure!(valid_section(section), t!("sync-imap-invalid-imap-fetch"));
    let data = session.run_command_and_read_response(format!(
        "UID CONVERT {uid} (NIL) (AVAILABLECONVERSIONS[{section}])"
    ))?;
    Ok(conversions_in(&data, section))
}

/// The types an AVAILABLECONVERSIONS reply lists for `section`:
/// `(AVAILABLECONVERSIONS[2] (("image/jpeg" "application/pdf")))`.
fn conversions_in(data: &[u8], section: &str) -> Vec<String> {
    /// More are never offered for one part.
    const MOST_TYPES: usize = 64;
    let label = format!("AVAILABLECONVERSIONS[{section}]");
    let mut out = Vec::new();
    for reply in untagged_replies(data) {
        if !converted_reply(&reply) {
            continue;
        }
        let upper = reply.to_ascii_uppercase();
        let Some(at) = upper.find(&label.to_ascii_uppercase()) else {
            continue;
        };
        let rest = reply[at + label.len()..].trim_start();
        // Two parentheses: a list; one: `(ERROR …)`.
        let Some(list) = rest.strip_prefix("((") else {
            continue;
        };
        let Some(end) = list.find("))") else {
            continue;
        };
        for word in list[..end].split('"').skip(1).step_by(2) {
            let mime = word.to_ascii_lowercase();
            if valid_media_type(&mime) && !out.contains(&mime) && out.len() < MOST_TYPES {
                out.push(mime);
            }
        }
    }
    out
}

/// Whether an untagged reply is a CONVERTED one (`2 CONVERTED (TAG …`).
fn converted_reply(reply: &str) -> bool {
    let mut words = reply.split_ascii_whitespace();
    words
        .next()
        .is_some_and(|n| n.bytes().all(|b| b.is_ascii_digit()))
        && words
            .next()
            .is_some_and(|w| w.eq_ignore_ascii_case("CONVERTED"))
}

/// Message `uid`'s part `section` converted by the server to `to`
/// (`UID CONVERT uid ("to" (params)) BINARY[section]`, RFC 5259 §6),
/// decoded; text asked for in UTF-8. `None` where the server couldn't
/// convert it (an `ERROR` phrase, NO) or it would be larger than `most`.
pub(crate) fn convert_part(
    session: &mut ImapSession,
    uid: u32,
    section: &str,
    to: &str,
    most: usize,
) -> Result<Option<Vec<u8>>> {
    ensure!(
        valid_section(section) && valid_media_type(to),
        t!("sync-imap-invalid-imap-fetch")
    );
    let params = if to.starts_with("text/") {
        " (\"charset\" \"utf-8\" \"unknown-character-replacement\" \"?\")"
    } else {
        ""
    };
    let command = format!("UID CONVERT {uid} (\"{to}\"{params}) BINARY[{section}]");
    let data = match session.run_command_and_read_response(command) {
        Ok(data) => data,
        // NO: nothing converted (RFC 5259 §6), the session still fine.
        Err(ImapError::No(_)) => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    Ok(converted_data(&data, section, most))
}

/// The converted part in a CONVERTED reply: `* 2 CONVERTED (TAG "a1")
/// (UID 7 BINARY[3] ~{n}\r\n…)`.
fn converted_data(data: &[u8], section: &str, most: usize) -> Option<Vec<u8>> {
    let label = format!("BINARY[{section}]");
    let mut at = 0;
    while at < data.len() {
        let line_end = memchr::memchr(b'\n', &data[at..]).map_or(data.len(), |p| at + p + 1);
        let line = &data[at..line_end];
        let reply = line.strip_prefix(b"* ").unwrap_or_default();
        if converted_reply(&String::from_utf8_lossy(&reply[..reply.len().min(32)]))
            && let Some(found) = line
                .windows(label.len())
                .position(|w| w.eq_ignore_ascii_case(label.as_bytes()))
        {
            let mut value = &data[at + found + label.len()..];
            // A partial's origin (`<0>`) may follow the section.
            if value.first() == Some(&b'<') {
                let close = value.iter().position(|b| *b == b'>')?;
                value = &value[close + 1..];
            }
            return nstring(trim_spaces(value), most);
        }
        // Past this line, and past a literal it announces.
        at = match literal_end(line) {
            Some(n) => line_end.saturating_add(n),
            None => line_end,
        };
    }
    None
}

/// The size of a literal announced at the end of `line`, if one is.
fn literal_end(line: &[u8]) -> Option<usize> {
    let body = line
        .strip_suffix(b"\r\n")
        .or_else(|| line.strip_suffix(b"\n"))?
        .strip_suffix(b"}")?;
    let open = body.iter().rposition(|b| *b == b'{')?;
    let digits = &body[open + 1..];
    let digits = digits.strip_suffix(b"+").unwrap_or(digits);
    if digits.is_empty() || digits.len() > 10 || !digits.iter().all(u8::is_ascii_digit) {
        return None;
    }
    std::str::from_utf8(digits).ok()?.parse().ok()
}

// ----- Referrals (RFC 2221, RFC 2193) -----

/// An IMAP URL a refusal points to (`[REFERRAL imap://…]`): sign in there
/// (LOGIN-REFERRALS, RFC 2221) or find that mailbox there
/// (MAILBOX-REFERRALS, RFC 2193).
pub(crate) fn referral(text: &str) -> Option<url::Url> {
    let upper = text.to_ascii_uppercase();
    let at = upper.find("[REFERRAL ")? + "[REFERRAL ".len();
    let end = at + upper[at..].find(']')?;
    let url = text[at..end].split_ascii_whitespace().next()?;
    let mut parsed = url::Url::parse(url)
        .ok()
        .filter(|u| u.scheme().eq_ignore_ascii_case("imap"))?;
    // Not a special scheme to the URL parser: its host keeps its case.
    let host = parsed.host_str()?.to_ascii_lowercase();
    parsed.set_host(Some(&host)).ok()?;
    Some(parsed)
}

/// Where a login referral may be followed with the password: a host in
/// the same registrable domain as the one asked (as WebDAV and JMAP
/// redirects are judged); elsewhere the person is told instead.
pub(crate) fn may_follow(from: &str, to: &url::Url) -> bool {
    let to = to.host_str().unwrap_or_default().to_ascii_lowercase();
    let from = from.to_ascii_lowercase();
    !to.is_empty()
        && (to == from || psl::domain_str(&to).is_some_and(|d| Some(d) == psl::domain_str(&from)))
}

// ----- ANNOTATE (RFC 5257) -----

/// A message's annotation entries (ANNOTATE-EXPERIMENT-1, RFC 5257 §4):
/// each entry's private and shared value (`value.priv`, `value.shared`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Annotation {
    pub(crate) entry: String,
    pub(crate) private: Option<String>,
    pub(crate) shared: Option<String>,
}

/// A message's annotations `entries` (`/comment`, `/flags/…`).
pub(crate) fn fetch_annotations(
    session: &mut ImapSession,
    uid: u32,
    entries: &[&str],
) -> Result<Vec<Annotation>> {
    let entries = entries
        .iter()
        .map(|e| super::imap_ext::entry_string(e))
        .collect::<Result<Vec<_>>>()?;
    let data = session.run_command_and_read_response(format!(
        "UID FETCH {uid} (ANNOTATION (({}) (\"value.priv\" \"value.shared\")))",
        entries.join(" ")
    ))?;
    annotations_in(&data, uid)
}

/// The annotations in a FETCH reply (imap-codec 0004's
/// `MessageDataItem::Annotation`), for the message with `uid`: FETCH replies
/// about other messages (sent unasked) are left out, as are entries named
/// without values (the form a server reports a change in).
fn annotations_in(data: &[u8], uid: u32) -> Result<Vec<Annotation>> {
    use imap_codec::imap_types::{
        fetch::MessageDataItem,
        response::{Data, Response},
    };
    let mut out = Vec::new();
    for response in responses(data)? {
        let Response::Data(Data::Fetch { items, .. }) = response else {
            continue;
        };
        if items
            .as_ref()
            .iter()
            .any(|i| matches!(i, MessageDataItem::Uid(u) if u.get() != uid))
        {
            continue;
        }
        for item in items.as_ref() {
            let MessageDataItem::Annotation(entries) = item else {
                continue;
            };
            for e in entries.as_ref().iter().filter(|e| !e.values.is_empty()) {
                let mut a = Annotation {
                    entry: String::from_utf8_lossy(e.entry.as_ref()).into_owned(),
                    ..Default::default()
                };
                for (attrib, value) in &e.values {
                    let value = super::imap::nstring8_bytes(value)
                        .map(|v| String::from_utf8_lossy(v).into_owned());
                    let attrib = String::from_utf8_lossy(attrib.as_ref());
                    if attrib.eq_ignore_ascii_case("value.priv") {
                        a.private = value;
                    } else if attrib.eq_ignore_ascii_case("value.shared") {
                        a.shared = value;
                    }
                }
                out.push(a);
            }
        }
    }
    Ok(out)
}

/// An annotation's value as an IMAP string the session takes: quoted where
/// it's one line of 7-bit text, else a literal (RFC 5257 values are
/// strings, so a note of several lines, or in any script, is one): one
/// needing no go-ahead where the server takes those (LITERAL+, or LITERAL-
/// up to 4096 bytes; RFC 7888), else a synchronizing one. NULs, which no
/// IMAP string holds (RFC 9051 §4.3), are left out.
pub(crate) fn annotation_string(value: &str, strings: &super::imap_ext::Strings) -> Result<String> {
    let value: String = value.chars().filter(|c| *c != '\0').collect();
    let crlf = value
        .replace("\r\n", "\n")
        .replace('\r', "\n")
        .replace('\n', "\r\n");
    if !crlf.contains('\n') && (crlf.is_ascii() || strings.utf8) {
        return quote(&crlf);
    }
    let fits = !strings.ext.literal_minus || crlf.len() <= 4096;
    if strings.ext.literal_plus && fits {
        return Ok(format!("{{{}+}}\r\n{crlf}", crlf.len()));
    }
    ensure!(
        strings.literals.is_some(),
        t!("sync-imap-extra-this-connection-cant-send-this-note")
    );
    Ok(format!("{{{}}}\r\n{crlf}", crlf.len()))
}

/// Sets (or, `None`, removes) a message's private annotation (STORE
/// ANNOTATION, RFC 5257 §4.3). Returns whether the server kept it.
pub(crate) fn store_annotation(
    session: &mut ImapSession,
    strings: &super::imap_ext::Strings,
    uid: u32,
    entry: &str,
    value: Option<&str>,
) -> Result<bool> {
    let entry = super::imap_ext::entry_string(entry)?;
    let value = match value {
        Some(v) => annotation_string(v, strings)?,
        None => "NIL".into(),
    };
    let command = format!("UID STORE {uid} ANNOTATION ({entry} (\"value.priv\" {value}))");
    super::imap::optional(
        super::imap_ext::run_with_literals(session, strings.literals, &command).map(|_| ()),
    )
}

// ----- UNAUTHENTICATE (RFC 8437) -----

/// Signs out without closing the connection (UNAUTHENTICATE, RFC 8437 §3),
/// then signs in again as `user` (acting as `authzid`, where it isn't
/// empty) with `password` as a new connection to the same server (a
/// login referral's, where one was followed) would (`sign_in_session`:
/// SCRAM, LOGIN, PLAIN, NTLM… as the server now offers): new credentials on the same TLS connection,
/// without a new handshake. Everything the session had turned on (ENABLE,
/// LANGUAGE, the selected mailbox) is gone after, for the caller to turn
/// on again; COMPRESS stays (§3).
/// Fails where the server refuses either.
pub(crate) fn sign_in_again(
    session: &mut ImapSession,
    user: &str,
    authzid: &str,
    password: &str,
) -> Result<()> {
    session
        .run_command_and_check_ok("UNAUTHENTICATE")
        .context(t!("sync-imap-extra-the-server-didnt-sign-out"))?;
    super::imap::sign_in_session(session, user, authzid, password)
}

// ----- IMAPSIEVE (RFC 6785) -----

/// The ManageSieve server an IMAPSIEVE capability names (`IMAPSIEVE=
/// sieve://host:port`, §3): where the account's scripts are, host and port.
pub(crate) fn imapsieve_server(capability: &str) -> Option<(String, u16)> {
    let url = capability
        .get(..10)
        .filter(|p| p.eq_ignore_ascii_case("IMAPSIEVE="))
        .map(|_| &capability[10..])?;
    let parsed = url::Url::parse(url).ok()?;
    (parsed.scheme() == "sieve").then(|| {
        (
            parsed.host_str().unwrap_or_default().to_owned(),
            parsed.port().unwrap_or(4190),
        )
    })
}

/// The Sieve script run on a mailbox's events (§3.1: its
/// `/shared/imapsieve/script` annotation), by name.
pub(crate) fn mailbox_script(session: &mut ImapSession, mailbox: &str) -> Result<Option<String>> {
    Ok(
        super::imap_ext::get_metadata(session, mailbox, &["/shared/imapsieve/script"])?
            .into_iter()
            .find_map(|(_, v)| v)
            .filter(|v| !v.is_empty()),
    )
}

/// Has the script `script` (on the account's ManageSieve server) run when
/// messages are added to `mailbox` or flagged there (§3.1); `None` stops
/// it. A server without IMAPSIEVE refuses.
pub(crate) fn set_mailbox_script(
    session: &mut ImapSession,
    strings: &super::imap_ext::Strings,
    mailbox: &str,
    script: Option<&str>,
) -> Result<()> {
    if let Some(s) = script {
        ensure!(
            !s.is_empty() && !s.contains(['\r', '\n', '"']),
            t!("sync-imap-extra-that-filter-name-cant-be-used")
        );
    }
    if !super::imap_ext::set_metadata(
        session,
        strings,
        mailbox,
        "/shared/imapsieve/script",
        script,
    )? {
        bail!(t!("sync-imap-extra-the-server-wont-run-scripts-for"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_of_several_lines_or_any_script_go_as_literals() {
        use super::super::imap::Extensions;
        use super::super::imap_ext::Strings;
        let plain = Extensions::default();
        let plus = Extensions {
            literal_plus: true,
            ..Default::default()
        };
        let strings = |ext, utf8| Strings {
            ext,
            utf8,
            literals: None,
        };
        assert_eq!(
            annotation_string("Call \"Bo\"", &strings(&plain, false)).unwrap(),
            "\"Call \\\"Bo\\\"\""
        );
        assert_eq!(
            annotation_string("one\ntwo", &strings(&plus, false)).unwrap(),
            "{8+}\r\none\r\ntwo"
        );
        assert_eq!(
            annotation_string("caf\u{e9}", &strings(&plain, true)).unwrap(),
            "\"caf\u{e9}\""
        );
        // A synchronizing literal needs what sends it.
        assert!(annotation_string("one\ntwo", &strings(&plain, false)).is_err());
        assert_eq!(
            annotation_string("a\0b", &strings(&plain, false)).unwrap(),
            "\"ab\""
        );
    }

    #[test]
    fn uid_batches_are_read_highest_first() {
        let reply = b"* UIDBATCHES (TAG \"A143\") 215295:99696,99695:20351,20350:7830,7829:1\r\n";
        assert_eq!(
            uid_batches_reply(reply).unwrap(),
            [(215295, 99696), (99695, 20351), (20350, 7830), (7829, 1)]
        );
        // An empty mailbox, or batches past its end (RFC 10022 §3.1.6).
        assert!(
            uid_batches_reply(b"* UIDBATCHES (TAG \"A1\")\r\n")
                .unwrap()
                .is_empty()
        );
        assert!(uid_batches_reply(b"* UIDBATCHES (TAG \"A1\") 0:5\r\n").is_err());
        let many = (1..=MAX_UID_BATCH_RANGES as u32 + 1)
            .map(|n| format!("{n}:{n}"))
            .collect::<Vec<_>>()
            .join(",");
        assert!(
            uid_batches_reply(format!("* UIDBATCHES (TAG \"A1\") {many}\r\n").as_bytes()).is_err()
        );
    }

    #[test]
    fn message_limits_resume_below_the_last_uid() {
        assert_eq!(
            message_limit_code(
                b"* 1 FETCH (UID 25000)\r\n10 OK [MESSAGELIMIT 1000 23221] partial\r\n"
            ),
            Some((1000, Some(23221)))
        );
        assert_eq!(
            message_limit_code(b"a NO [MESSAGELIMIT 1000] too many\r\n"),
            Some((1000, None))
        );
        assert_eq!(message_limit_code(b"a OK done\r\n"), None);
        assert_eq!(set_below("1:*", 23221).as_deref(), Some("1:23220"));
        assert_eq!(set_below("5,9:12,30", 11).as_deref(), Some("5,9:10"));
        assert_eq!(set_below("20:30", 20), None);
    }

    #[test]
    fn listings_carry_rights_and_annotations() {
        let data = b"* LIST () \"/\" INBOX\r\n* MYRIGHTS INBOX lrswipkxtecda\r\n* METADATA INBOX (/shared/comment \"Main\" /private/comment NIL)\r\n* LIST () \"/\" \"Caf&AOk-\"\r\n* MYRIGHTS \"Caf&AOk-\" lr\r\n* METADATA \"Caf&AOk-\" (/shared/imapsieve/script {7}\r\nA\r\nnote)\r\na1 OK done\r\n";
        let found = parse_list_extras(data, false);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].rights.as_deref(), Some("lrswipkxtecda"));
        assert_eq!(
            found[0].metadata,
            vec![
                ("/shared/comment".to_owned(), Some("Main".to_owned())),
                ("/private/comment".to_owned(), None)
            ]
        );
        assert_eq!(found[1].name, "Caf&AOk-");
        assert_eq!(found[1].rights.as_deref(), Some("lr"));
        // A value of several lines, as a literal; entries other RFCs define.
        assert_eq!(
            found[1].metadata,
            vec![(
                "/shared/imapsieve/script".to_owned(),
                Some("A\r\nnote".to_owned())
            )]
        );
    }

    #[test]
    fn languages_sort_keys_and_filters() {
        assert_eq!(
            chosen_language(b"* LANGUAGE (de)\r\n").as_deref(),
            Some("de")
        );
        assert_eq!(sort_key(true, true), "DISPLAYFROM");
        assert_eq!(sort_key(false, false), "TO");
        assert_eq!(
            sort_order(SortBy::Sender, false),
            "DISPLAYFROM REVERSE DATE"
        );
        assert_eq!(
            sort_order(SortBy::Recipient, true),
            "REVERSE DISPLAYTO REVERSE DATE"
        );
        assert_eq!(sort_order(SortBy::Size, true), "REVERSE SIZE REVERSE DATE");
        assert_eq!(sort_order(SortBy::Subject, false), "SUBJECT REVERSE DATE");
        assert!(SortBy::Sender.needs_display() && !SortBy::Size.needs_display());
        assert!(filter_entries("work", false).is_ok());
        assert!(filter_entries("a/b", false).is_err());
        assert_eq!(filter_criteria("work").unwrap(), "FILTER \"work\"");
        assert!(filter_criteria("a b").is_err());
        assert!(filter_criteria("").is_err());
        assert!(filter_criteria("tab\there").is_err());
        assert!(filter_criteria("back\\slash").is_err());
        assert!(filter_criteria(&"x".repeat(MOST_FILTER_NAME + 1)).is_err());
        assert!(filter_criteria("Rechnungen-ü").is_ok());
    }

    #[test]
    fn sort_replies_are_bounded_and_checked() {
        let data = b"* SORT 5 3 9 3 (MODSEQ 12)\r\na OK done\r\n";
        assert_eq!(sort_reply(data, 10).unwrap(), (vec![5, 3, 9], true));
        assert_eq!(sort_reply(data, 2).unwrap(), (vec![5, 3], false));
        assert_eq!(sort_reply(data, 3).unwrap(), (vec![5, 3, 9], true));
        assert_eq!(sort_reply(b"* SORT\r\n", 10).unwrap(), (vec![], true));
        assert!(sort_reply(b"* SORT 1 x\r\n", 10).is_err());
        assert!(sort_reply(b"* SORT 0\r\n", 10).is_err());
    }

    #[test]
    fn named_filters_are_read_from_their_annotations() {
        let v = |e: &str, s: Option<&str>| (e.to_owned(), s.map(str::to_owned));
        let found = filters_from(vec![
            v("/private/filters/values/work", Some("FROM boss")),
            v("/private/filters/descriptions/work", Some("From the boss ")),
            v("/private/filters/values/bills", Some("SUBJECT invoice")),
            v("/private/filters/values/gone", None),
            v("/private/filters/values/blank", Some("  ")),
            v("/private/filters/values/two\nlines", Some("ALL")),
            v("/private/filters/values/broken", Some("ALL\r\nLOGOUT")),
            v("/private/filters/values", Some("ALL")),
            v("/private/filters/valuesx/odd", Some("ALL")),
            v("/private/filters/descriptions/orphan", Some("No criteria")),
            v("/shared/filters/values/team", Some("ALL")),
            v("/shared/filters/descriptions/team", Some("Everyone's")),
            // The person's own takes the name.
            v("/shared/filters/values/work", Some("FROM ceo")),
        ]);
        assert_eq!(
            found,
            [
                NamedFilter {
                    name: "bills".into(),
                    criteria: "SUBJECT invoice".into(),
                    description: None,
                    shared: false,
                },
                NamedFilter {
                    name: "work".into(),
                    criteria: "FROM boss".into(),
                    description: Some("From the boss".into()),
                    shared: false,
                },
                NamedFilter {
                    name: "team".into(),
                    criteria: "ALL".into(),
                    description: Some("Everyone's".into()),
                    shared: true,
                },
            ]
        );
        let many = (0..MOST_FILTERS + 20)
            .map(|n| v(&format!("/private/filters/values/f{n}"), Some("ALL")))
            .collect();
        assert_eq!(filters_from(many).len(), MOST_FILTERS);
    }

    #[test]
    fn urlfetch_replies_and_urls_are_read_strictly() {
        // RFC 5524's literal8, and a URL holding what looks like a literal.
        let data = b"* URLFETCH \"imap://a@b/INBOX/;UID=2/;SECTION=1;URLAUTH=anonymous:internal:{9}\" (BINARY ~{3}\r\n\x00\xffz)\r\na1 OK\r\n";
        assert_eq!(urlfetch_data(data).as_deref(), Some(&b"\x00\xffz"[..]));
        // The URL as a literal.
        let data = b"* URLFETCH {8}\r\nimap://x (BINARY {2}\r\nhi)\r\n";
        assert_eq!(urlfetch_data(data).as_deref(), Some(&b"hi"[..]));
        // RFC 4467's own form, a quoted value, and NIL.
        assert_eq!(
            urlfetch_data(b"* URLFETCH \"imap://x\" \"a\\\"b\"\r\n").as_deref(),
            Some(&b"a\"b"[..])
        );
        assert_eq!(
            urlfetch_data(b"* URLFETCH \"imap://x\" (BINARY NIL)\r\n"),
            None
        );
        // A literal longer than the reply is no data.
        assert_eq!(urlfetch_data(b"* URLFETCH \"imap://x\" {99}\r\nab"), None);
        let url = "imap://joe@example.com/INBOX/;UID=20/;SECTION=1.2;URLAUTH=anonymous:internal:91354a473744909de610943775f92038";
        assert!(fetchable_url(url));
        assert!(!fetchable_url("imap://joe@example.com/INBOX/;UID=20"));
        assert!(!fetchable_url("https://example.com/;UID=1;URLAUTH=x"));
        assert!(!fetchable_url(&format!("{url}\r\nA1 LOGOUT")));
        assert!(!fetchable_url(&format!("{url}\"")));
        assert!(!fetchable_url(&format!("{url}{}", "a".repeat(MAX_URL))));
    }

    #[test]
    fn conversions_are_read_and_bounded() {
        let offered = b"* 2 CONVERTED (TAG \"a5\") (UID 7 AVAILABLECONVERSIONS[2] ((\"APPLICATION/PDF\" \"text/plain\" \"bad type\")))\r\na5 OK\r\n";
        assert_eq!(
            conversions_in(offered, "2"),
            ["application/pdf", "text/plain"]
        );
        // Another part's, or an error phrase: nothing.
        assert!(conversions_in(offered, "3").is_empty());
        assert!(
            conversions_in(
                b"* 2 CONVERTED (TAG \"a5\") (AVAILABLECONVERSIONS[2] (ERROR \"no\" TEMPFAIL))\r\n",
                "2"
            )
            .is_empty()
        );
        let pdf =
            b"* 2 CONVERTED (TAG \"a6\") (UID 7 BINARY[1.2] ~{8}\r\n%PDF-1.7)\r\na6 OK done\r\n";
        assert_eq!(
            converted_data(pdf, "1.2", 100).as_deref(),
            Some(&b"%PDF-1.7"[..])
        );
        assert_eq!(converted_data(pdf, "1.2", 4), None, "larger than allowed");
        assert_eq!(converted_data(pdf, "2", 100), None);
        // An earlier reply's literal that holds the label isn't taken.
        let tricky = b"* 1 FETCH (UID 1 BODY[1] {29}\r\n* 2 CONVERTED BINARY[1] {1}\r\n)\r\n* 2 CONVERTED (TAG \"a7\") (UID 7 BINARY[1] {2}\r\nok)\r\n";
        assert_eq!(
            converted_data(tricky, "1", 100).as_deref(),
            Some(&b"ok"[..])
        );
        let failed = b"* 2 CONVERTED (TAG \"b1\") (BINARY[3] (ERROR \"Source text has non us-ascii\" BADPARAMETERS \"text/html\" \"text/plain\" (\"charset\" \"us-ascii\")))\r\n";
        assert_eq!(converted_data(failed, "3", 100), None);
        assert!(valid_section("1.2.10"));
        assert!(!valid_section("1..2"));
        assert!(!valid_section("1.2]x"));
        assert!(!valid_section(""));
        assert!(valid_media_type("application/vnd.oasis.opendocument.text"));
        assert!(!valid_media_type("text/plain\" x"));
        assert!(!valid_media_type("text"));
    }

    #[test]
    fn urlfetch_referrals_annotations_and_imapsieve() {
        let data = b"* URLFETCH \"imap://a@b/INBOX;UIDVALIDITY=1/;UID=2/;SECTION=2;urlauth=anonymous:internal:x\" (BINARY {5}\r\nhello)\r\n";
        assert_eq!(urlfetch_data(data).as_deref(), Some(&b"hello"[..]));
        assert_eq!(urlfetch_data(b"* URLFETCH \"imap://x\" NIL\r\n"), None);
        let r = referral("NO [REFERRAL IMAP://user;AUTH=*@SERVER2.example.com/] Remote server")
            .unwrap();
        assert_eq!(r.host_str(), Some("server2.example.com"));
        assert!(may_follow("server1.example.com", &r));
        assert!(!may_follow("mail.other.org", &r));
        // RFC 5257 §4.4: values as quoted strings or literals (several
        // lines, bytes that aren't UTF-8); other messages' replies and
        // entries named without values are left out.
        let a = annotations_in(
            b"* 1 FETCH (UID 7 ANNOTATION (/comment (\"value.priv\" {12}\r\nCall\r\nback \xff \"value.shared\" NIL) /altsubject (\"value.shared\" \"say \\\"hi\\\"\")))\r\n* 2 FETCH (UID 8 ANNOTATION (/comment (\"value.priv\" \"other\")))\r\n* 1 FETCH (ANNOTATION (/comment))\r\n",
            7,
        )
        .unwrap();
        assert_eq!(a.len(), 2, "{a:?}");
        assert_eq!(a[0].entry, "/comment");
        assert_eq!(a[0].private.as_deref(), Some("Call\r\nback \u{fffd}"));
        assert_eq!(a[0].shared, None);
        assert_eq!(a[1].entry, "/altsubject");
        assert_eq!(a[1].shared.as_deref(), Some("say \"hi\""));
        assert_eq!(
            imapsieve_server("IMAPSIEVE=sieve://sieve.example.com"),
            Some(("sieve.example.com".into(), 4190))
        );
        assert_eq!(imapsieve_server("IMAPSIEVE=http://x"), None);
    }

    #[test]
    fn conditional_stores_say_what_changed_since() {
        assert_eq!(
            modified_uids(b"* 1 FETCH (UID 4 MODSEQ (9))\r\na1 OK [MODIFIED 7,9:11] Conditional STORE failed\r\n"),
            [7, 9, 10, 11]
        );
        assert!(modified_uids(b"a1 OK done\r\n").is_empty());
        // Unreadable or absurd: nothing taken for changed.
        assert!(modified_uids(b"a1 OK [MODIFIED 7,x] no\r\n").is_empty());
        assert!(modified_uids(b"a1 OK [MODIFIED 1:4000000000] no\r\n").is_empty());
        assert!(modified_uids(b"a1 OK [MODIFIED 0] no\r\n").is_empty());
    }

    #[test]
    fn email_ids_search_only_as_objectids() {
        assert_eq!(
            email_id_criterion("M6d99ac3275bb4e").as_deref(),
            Some("EMAILID M6d99ac3275bb4e")
        );
        for bad in ["", "a b", "x) OR (ALL", "M\"1", &"a".repeat(256)] {
            assert_eq!(email_id_criterion(bad), None, "{bad}");
        }
    }

    #[test]
    fn urlfetch_gives_a_part_as_it_is_or_decoded() {
        let url = "imap://qa@h/INBOX;UIDVALIDITY=5/;UID=7/;SECTION=2;URLAUTH=anonymous:internal:00";
        assert!(url_names_part(url));
        assert!(!url_names_part(
            "imap://qa@h/INBOX;UIDVALIDITY=5/;UID=7;URLAUTH=anonymous:internal:00"
        ));
        // RFC 4467's form: the URL, then the data.
        let reply = format!("* URLFETCH \"{url}\" {{5}}\r\nabcde\r\nt1 OK done\r\n");
        assert_eq!(
            urlfetch_data(reply.as_bytes()).as_deref(),
            Some(&b"abcde"[..])
        );
        let none = format!("* URLFETCH \"{url}\" NIL\r\n");
        assert_eq!(urlfetch_data(none.as_bytes()), None);
    }
}
