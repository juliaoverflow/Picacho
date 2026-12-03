//! More IMAP extensions: limits on how many messages a command may name
//! (MESSAGELIMIT, RFC 9738), annotations and rights returned with the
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
        Err(imap::error::Error::No(_) | imap::error::Error::Bad(_)) => return Ok(None),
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
fn sort_order(by: SortBy, reverse: bool) -> String {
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
    name: &str,
    criteria: Option<(&str, &str)>,
) -> Result<bool> {
    let (value, description) = filter_entries(name, false)?;
    let ok = super::imap_ext::set_metadata(session, "", &value, criteria.map(|c| c.0))?;
    if ok {
        super::imap_ext::set_metadata(
            session,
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

// ----- URLFETCH with BINARY (RFC 5524) -----

/// The content of a URLAUTH-authorized URL (URLFETCH, RFC 4467 §7), with
/// RFC 5524's BINARY: a body part as the server decoded it, rather than in
/// its transfer encoding. `None` where the server wouldn't give it.
pub(crate) fn urlfetch_binary(session: &mut ImapSession, url: &str) -> Result<Option<Vec<u8>>> {
    ensure!(
        !url.contains(['\r', '\n', '"']),
        t!("sync-imap-invalid-imap-fetch")
    );
    let data =
        session.run_command_and_read_response(format!("URLFETCH ({} BINARY)", quote(url)?))?;
    Ok(urlfetch_data(&data))
}

/// The data in a URLFETCH reply: `* URLFETCH "url" (BINARY {n}\r\n<n bytes>)`
/// or the RFC 4467 form `* URLFETCH "url" {n}\r\n…`; NIL gives none.
fn urlfetch_data(data: &[u8]) -> Option<Vec<u8>> {
    let start = data
        .windows(11)
        .position(|w| w.eq_ignore_ascii_case(b"* URLFETCH "))?;
    let rest = &data[start..];
    let open = rest.iter().position(|b| *b == b'{')?;
    let close = open + rest[open..].iter().position(|b| *b == b'}')?;
    let n: usize = std::str::from_utf8(&rest[open + 1..close])
        .ok()?
        .trim_end_matches('+')
        .parse()
        .ok()?;
    let body = close + 3;
    rest.get(body..body + n).map(<[u8]>::to_vec)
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

/// The annotations in a FETCH reply (imap-proto 0011's
/// `AttributeValue::Annotation`), for the message with `uid`: FETCH replies
/// about other messages (sent unasked) are left out, as are entries named
/// without values (the form a server reports a change in).
fn annotations_in(data: &[u8], uid: u32) -> Result<Vec<Annotation>> {
    use imap_proto::{AttributeValue, Response};
    let mut out = Vec::new();
    for response in responses(data)? {
        let Response::Fetch(_, attributes) = response else {
            continue;
        };
        if attributes
            .iter()
            .any(|a| matches!(a, AttributeValue::Uid(u) if *u != uid))
        {
            continue;
        }
        for attribute in attributes {
            let AttributeValue::Annotation(entries) = attribute else {
                continue;
            };
            for e in entries.into_iter().filter(|e| !e.values.is_empty()) {
                let mut a = Annotation {
                    entry: e.entry.to_owned(),
                    ..Default::default()
                };
                for (attrib, value) in e.values {
                    let value = value.map(|v| String::from_utf8_lossy(&v).into_owned());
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
/// then signs in again with SASL PLAIN as `user` (with its initial
/// response, RFC 4959): new credentials on the same TLS connection,
/// without a new handshake. Fails where the server refuses either.
pub(crate) fn sign_in_again(session: &mut ImapSession, user: &str, password: &str) -> Result<()> {
    session
        .run_command_and_check_ok("UNAUTHENTICATE")
        .context(t!("sync-imap-extra-the-server-didnt-sign-out"))?;
    let plain = super::sasl::encode(format!("\0{user}\0{password}").as_bytes());
    session
        .run_command_and_check_ok(format!("AUTHENTICATE PLAIN {plain}"))
        .map_err(|e| {
            anyhow::Error::new(e)
                .context(crate::manage::status::AccessFailure::Authentication)
                .context(t!("sync-imap-imap-authentication-failed"))
        })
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
    mailbox: &str,
    script: Option<&str>,
) -> Result<()> {
    if let Some(s) = script {
        ensure!(
            !s.is_empty() && !s.contains(['\r', '\n', '"']),
            t!("sync-imap-extra-that-filter-name-cant-be-used")
        );
    }
    if !super::imap_ext::set_metadata(session, mailbox, "/shared/imapsieve/script", script)? {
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
}
