//! IMAP extensions beyond the basics in `imap.rs`: ENABLE (QRESYNC,
//! UTF8=ACCEPT, UIDONLY), compact and windowed searches (ESEARCH), SORT and THREAD,
//! QRESYNC's resynchronizing SELECT, METADATA, NOTIFY, message structure
//! (BODYSTRUCTURE), single parts (BINARY) and partial downloads.
//!
//! These helpers have no database or UI access, like the rest of Sync.
use super::imap::{
    Extensions, ImapSession, Row, Selected, Token, decode_name, encode_name, other_lines, quote,
    responses, tokens, uid_fetch_rows,
};
use crate::sync::imap_session::{ImapError, ImapResult};
use anyhow::{Context, Result, bail, ensure};
use imap_codec::imap_types::{
    body::{BasicFields, BodyStructure, SpecificFields},
    core::IString,
    fetch::MessageDataItem,
    response::{Data, Response},
};

/// What ENABLE turned on for a session.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Enabled {
    pub(crate) qresync: bool,
    pub(crate) utf8: bool,
    /// UIDONLY (RFC 9586): the server reports messages by UID (UIDFETCH,
    /// VANISHED) and refuses sequence numbers, which Picacho never sends.
    pub(crate) uidonly: bool,
    /// IMAP4rev2 (RFC 9051) was turned on for a server offering both.
    pub(crate) rev2: bool,
}
/// Turns on QRESYNC (RFC 7162), UTF8=ACCEPT (RFC 6855) and UIDONLY (RFC
/// 9586) where offered. Must come before any SELECT. A refusal turns on
/// nothing.
pub(crate) fn enable(session: &mut ImapSession, ext: &Extensions) -> Result<Enabled> {
    // IMAP4rev2's mailbox names are UTF-8 (RFC 9051 §5.1), as UTF8=ACCEPT's.
    let base = Enabled {
        utf8: ext.rev2,
        ..Enabled::default()
    };
    if !ext.enable {
        return Ok(base);
    }
    let mut wanted = Vec::new();
    // rev2 first: its replies (ESEARCH for SEARCH, UTF-8 names, no
    // \Recent) are those Picacho already reads from rev2-only servers.
    if ext.offers_rev2 {
        wanted.push("IMAP4rev2");
    }
    if ext.qresync {
        wanted.push("QRESYNC");
    }
    // UTF8=ACCEPT is enabled alongside rev2 too: rev2 alone allows UTF-8
    // mailbox names, but not UTF-8 in quoted strings and headers.
    if ext.utf8_accept {
        wanted.push("UTF8=ACCEPT");
    }
    // Every command Picacho sends names messages by UID already; UIDONLY
    // spares the server its sequence numbers. Its replies come as
    // UIDFETCH, which only a parser with Picacho-Patches' imap-codec patch
    // 0007 reads; without it, every fetch would fail.
    if ext.uidonly && reads_uidfetch() {
        wanted.push("UIDONLY");
    }
    if wanted.is_empty() {
        return Ok(base);
    }
    let data = match session.run_command_and_read_response(format!("ENABLE {}", wanted.join(" "))) {
        Ok(data) => data,
        Err(ImapError::No(_) | ImapError::Bad(_)) => {
            // UTF8=ONLY servers refuse a session that hasn't enabled
            // UTF-8 (RFC 6855 §7).
            ensure!(
                !ext.utf8_only,
                t!("sync-imap-ext-the-server-only-accepts-utf-8")
            );
            return Ok(base);
        }
        Err(e) => return Err(e.into()),
    };
    let mut enabled = base;
    for line in other_lines(&data, "ENABLED")? {
        for word in line.split_ascii_whitespace() {
            enabled.qresync |= word.eq_ignore_ascii_case("QRESYNC");
            enabled.utf8 |= word.eq_ignore_ascii_case("UTF8=ACCEPT");
            enabled.uidonly |= word.eq_ignore_ascii_case("UIDONLY");
            enabled.rev2 |= word.eq_ignore_ascii_case("IMAP4rev2");
        }
    }
    // rev2's mailbox names are UTF-8 (RFC 9051 §5.1).
    enabled.utf8 |= enabled.rev2;
    ensure!(
        !ext.utf8_only || enabled.utf8,
        t!("sync-imap-ext-the-server-only-accepts-utf-8-2")
    );
    Ok(enabled)
}
/// Whether the IMAP parser reads UIDONLY's `UIDFETCH` replies as UID
/// FETCH replies (RFC 9586; Picacho-Patches' imap-codec patch 0007).
pub(crate) fn reads_uidfetch() -> bool {
    use imap_codec::{
        ResponseCodec,
        decode::Decoder,
        imap_types::{fetch::MessageDataItem, response::Data},
    };
    matches!(
        ResponseCodec::new().decode(b"* 9 UIDFETCH (FLAGS ())\r\n"),
        Ok((rest, imap_codec::imap_types::response::Response::Data(Data::Fetch { items, .. })))
            if rest.is_empty()
                && items
                    .as_ref()
                    .iter()
                    .any(|i| matches!(i, MessageDataItem::Uid(u) if u.get() == 9))
    )
}

/// A mailbox name as the session takes it: the cache always keeps modified
/// UTF-7 (as servers without UTF8=ACCEPT send it); with UTF8=ACCEPT the
/// wire carries plain UTF-8, where `&` is no escape.
pub(crate) fn wire_name(name: &str, utf8: bool) -> String {
    if utf8 {
        decode_name(name)
    } else {
        name.to_owned()
    }
}
/// A name from a UTF8=ACCEPT session in the form the cache keeps.
pub(crate) fn cache_name(name: &str, utf8: bool) -> String {
    if utf8 {
        encode_name(name)
    } else {
        name.to_owned()
    }
}

/// A sequence set such as `1:5,9` as its numbers, refusing sets that would
/// be absurdly large (a broken or hostile server).
#[cfg(test)]
pub(crate) fn parse_set(set: &str) -> Result<Vec<u32>> {
    let mut out = Vec::new();
    parse_set_into(set, &mut out, 0)?;
    Ok(out)
}

/// The most UIDs one reply's sets give, together: a mailbox holds far
/// fewer. Counted across all of a reply's lines, which each could give as
/// many before.
const MOST_UIDS: usize = 20_000_000;

/// `parse_set`, added to `out`, which with them (and `elsewhere`, the
/// reply's UIDs kept apart from it) may hold at most `MOST_UIDS`.
fn parse_set_into(set: &str, out: &mut Vec<u32>, elsewhere: usize) -> Result<()> {
    for part in set.split(',').filter(|p| !p.is_empty()) {
        let (a, b) = match part.split_once(':') {
            Some((a, b)) => (a, b),
            None => (part, part),
        };
        let (a, b): (u32, u32) = (
            a.trim()
                .parse()
                .with_context(|| t!("sync-imap-ext-invalid-imap-sequence-set"))?,
            b.trim()
                .parse()
                .with_context(|| t!("sync-imap-ext-invalid-imap-sequence-set"))?,
        );
        let (lo, hi) = (a.min(b), a.max(b));
        ensure!(lo > 0, t!("sync-imap-ext-invalid-imap-uid-0"));
        ensure!(
            (out.len() + elsewhere) as u64 + u64::from(hi - lo) < MOST_UIDS as u64,
            t!("sync-imap-ext-the-servers-search-result-is-too")
        );
        out.extend(lo..=hi);
    }
    Ok(())
}

/// The UIDs an ESEARCH reply's `ALL` lists (RFC 4731).
fn esearch_uids(data: &[u8]) -> Result<Vec<u32>> {
    let mut out = Vec::new();
    for line in other_lines(data, "ESEARCH")? {
        let words: Vec<&str> = line.split_ascii_whitespace().collect();
        if let Some(i) = words.iter().position(|w| w.eq_ignore_ascii_case("ALL"))
            && let Some(set) = words.get(i + 1)
        {
            parse_set_into(set, &mut out, 0)?;
        }
    }
    Ok(out)
}

/// One mailbox's part of a MULTISEARCH reply.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Found {
    /// The mailbox as the session names it (UTF-8 or modified UTF-7).
    pub(crate) mailbox: String,
    pub(crate) validity: u32,
    pub(crate) uids: Vec<u32>,
    pub(crate) count: usize,
}
/// One search across `mailboxes` (MULTISEARCH, RFC 7377): `ESEARCH IN
/// (mailboxes …) RETURN (COUNT ALL) criteria`, without selecting each.
/// `names` are as the session takes them, quoted. Each mailbox's UIDs
/// come with its UIDVALIDITY, so they can name cached mail.
pub(crate) fn multisearch(
    session: &mut ImapSession,
    literals: Option<&super::stream::Literals>,
    names: &[String],
    criteria: &str,
    utf8: bool,
) -> Result<Vec<Found>> {
    ensure!(
        literals_only(criteria),
        t!("sync-imap-ext-invalid-imap-search")
    );
    if names.is_empty() {
        return Ok(Vec::new());
    }
    let charset = search_charset(criteria, utf8);
    let data = run_with_literals(
        session,
        literals,
        &format!(
            "ESEARCH IN (mailboxes ({})) RETURN (COUNT ALL) {charset}{criteria}",
            names.join(" ")
        ),
    )?;
    parse_multisearch(&data)
}
/// `* ESEARCH (TAG "a" MAILBOX "INBOX" UIDVALIDITY 9) UID COUNT 3 ALL 4:6`
fn parse_multisearch(data: &[u8]) -> Result<Vec<Found>> {
    let mut out = Vec::new();
    // UIDs of the mailboxes already read, which count toward the limit.
    let mut listed = 0;
    for line in other_lines(data, "ESEARCH")? {
        let tokens = tokens(&line);
        let text = |i: usize| match tokens.get(i) {
            Some(Token::Text(t)) => Some(t.as_str()),
            _ => None,
        };
        let mut found = Found::default();
        let mut i = 0;
        // The correlator: (TAG "…" MAILBOX "…" UIDVALIDITY n)
        if tokens.first() == Some(&Token::Open) {
            i = 1;
            while i < tokens.len() && tokens[i] != Token::Close {
                // Keyword and value in pairs: a mailbox named "UIDVALIDITY"
                // is a value, not read as the keyword.
                match text(i).map(str::to_ascii_uppercase).as_deref() {
                    Some("MAILBOX") => {
                        found.mailbox = text(i + 1).unwrap_or_default().to_owned();
                        i += 1;
                    }
                    Some("TAG") => i += 1,
                    Some("UIDVALIDITY") => {
                        found.validity = text(i + 1).and_then(|v| v.parse().ok()).unwrap_or(0);
                        i += 1;
                    }
                    _ => {}
                }
                i += 1;
            }
            i += 1;
        }
        while i < tokens.len() {
            match (text(i).map(str::to_ascii_uppercase).as_deref(), text(i + 1)) {
                (Some("COUNT"), Some(n)) => found.count = n.parse().unwrap_or(0),
                (Some("ALL"), Some(set)) => {
                    found.uids.clear();
                    parse_set_into(set, &mut found.uids, listed)?;
                }
                _ => {}
            }
            i += 1;
        }
        if found.mailbox.is_empty() || found.validity == 0 {
            continue;
        }
        if found.count == 0 {
            found.count = found.uids.len();
        }
        listed += found.uids.len();
        out.push(found);
    }
    Ok(out)
}

/// UID SEARCH that also keeps its result on the server as `$` (SEARCHRES,
/// RFC 5182), for the next commands to act on exactly those messages; it
/// needs ESEARCH's form of reply. Returns the UIDs.
pub(crate) fn uid_search_saved(
    session: &mut ImapSession,
    criteria: &str,
    utf8: bool,
) -> Result<Vec<u32>> {
    let charset = search_charset(criteria, utf8);
    let data = session.run_command_and_read_response(format!(
        "UID SEARCH RETURN (SAVE ALL) {charset}{criteria}"
    ))?;
    let mut uids = esearch_uids(&data)?;
    uids.sort_unstable();
    uids.dedup();
    Ok(uids)
}

/// UID SEARCH as the session's `uid_search`, answered with ESEARCH where
/// the server has it (and must, speaking IMAP4rev2, whose SEARCH replies
/// are ESEARCH, which `uid_search` doesn't read). Refusals come back as
/// `ImapError::No` and `Bad`, as from `uid_search`.
pub(crate) fn uid_search_any(
    session: &mut ImapSession,
    esearch: bool,
    criteria: &str,
) -> ImapResult<std::collections::HashSet<u32>> {
    if !esearch {
        return session.uid_search(criteria);
    }
    let data =
        session.run_command_and_read_response(format!("UID SEARCH RETURN (ALL) {criteria}"))?;
    esearch_uids(&data)
        .map(|uids| uids.into_iter().collect())
        .map_err(|e| ImapError::Bad(format!("{e:#}")))
}

/// UIDs of the selected mailbox's messages matching `criteria` (UID
/// SEARCH syntax, ASCII), oldest first. With ESEARCH the reply is a
/// compact set (`1:90000`), so even a very large mailbox fits in one reply.
/// Without it, a large mailbox is searched a window of UIDs at a time, so
/// no single reply outgrows the connection's size limit.
pub(crate) fn search_uids(
    session: &mut ImapSession,
    literals: Option<&super::stream::Literals>,
    ext: &Extensions,
    selected: &Selected,
    criteria: &str,
) -> Result<Vec<u32>> {
    ensure!(
        literals_only(criteria),
        t!("sync-imap-ext-invalid-imap-search")
    );
    let mut uids = if ext.esearch {
        let data = run_with_literals(
            session,
            literals,
            &format!("UID SEARCH RETURN (ALL) {criteria}"),
        )?;
        esearch_uids(&data)?
    } else if criteria.contains('\n') {
        // A search with literals: its SEARCH reply read here, as the imap
        // crate's `uid_search` would.
        let data = run_with_literals(session, literals, &format!("UID SEARCH {criteria}"))?;
        search_reply_uids(&data)?
    } else {
        // Each UID costs up to 11 bytes in a SEARCH reply; windows of
        // 500,000 stay far below the 32 MB limit.
        const WINDOW: u32 = 500_000;
        let top = selected.uid_next.unwrap_or(0);
        if selected.exists <= WINDOW || top == 0 {
            session.uid_search(criteria)?.into_iter().collect()
        } else {
            let mut all = Vec::new();
            let mut start = 1u32;
            while start < top {
                let end = start.saturating_add(WINDOW - 1).min(top - 1);
                all.extend(
                    session
                        .uid_search(format!("UID {start}:{end} {criteria}"))?
                        .into_iter()
                        .filter(|uid| (start..=end).contains(uid)),
                );
                start = end.saturating_add(1);
            }
            // Anything that arrived meanwhile is above UIDNEXT; the next
            // check lists it.
            all
        }
    };
    ensure!(
        uids.iter().all(|uid| *uid > 0),
        t!("sync-imap-ext-invalid-imap-uid-in-search-response")
    );
    uids.sort_unstable();
    uids.dedup();
    Ok(uids)
}

/// The UIDs in a SEARCH reply (`* SEARCH 2 84 882`).
fn search_reply_uids(data: &[u8]) -> Result<Vec<u32>> {
    let mut out = Vec::new();
    for response in responses(data)? {
        if let imap_codec::imap_types::response::Response::Data(
            imap_codec::imap_types::response::Data::Search(ids, ..),
        ) = response
        {
            out.extend(ids.iter().map(|id| id.get()));
        }
    }
    Ok(out)
}
/// Whether every line break in `command` begins a literal (`{n}` or
/// LITERAL+'s `{n+}`, then CRLF and exactly `n` bytes, without line breaks
/// of their own). One literal anywhere let any other line break through
/// before, which would end the command and start another.
pub(crate) fn literals_only(command: &str) -> bool {
    let bytes = command.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'\r' | b'\n' => {
                // "{n+}" must come just before.
                if bytes[i] != b'\r' || bytes.get(i + 1) != Some(&b'\n') {
                    return false;
                }
                let Some(open) = command[..i].rfind('{') else {
                    return false;
                };
                let Some(n) = command[open + 1..i]
                    .strip_suffix('}')
                    .map(|n| n.strip_suffix('+').unwrap_or(n))
                    .and_then(|n| n.parse::<usize>().ok())
                else {
                    return false;
                };
                let start = i + 2;
                let Some(text) = bytes.get(start..start + n) else {
                    return false;
                };
                if text.iter().any(|b| matches!(b, b'\r' | b'\n')) {
                    return false;
                }
                i = start + n;
            }
            _ => i += 1,
        }
    }
    true
}

/// A search term's text as an IMAP string the session accepts: quoted
/// where it can be (ASCII, or any text once UTF8=ACCEPT is on), else a
/// literal. RFC 9051 §4.3 (RFC 3501 §4.3): a quoted string holds 7-bit
/// text only, so 8-bit text goes as a literal: one needing no go-ahead
/// (LITERAL+, or LITERAL- up to 4096 bytes; RFC 7888), else a synchronizing
/// one, which the command must be sent with `run_with_literals` for.
pub(crate) fn search_string(text: &str, ext: &Extensions, utf8: bool) -> Result<String> {
    let text = text.replace(['\r', '\n'], " ");
    if text.is_ascii() || utf8 {
        return quote(&text);
    }
    // LITERAL- literals hold at most 4096 bytes (RFC 7888 §5).
    let fits = !ext.literal_minus || text.len() <= 4096;
    if ext.literal_plus && fits {
        Ok(format!("{{{}+}}\r\n{text}", text.len()))
    } else {
        Ok(format!("{{{}}}\r\n{text}", text.len()))
    }
}
/// How a session takes strings in commands: whether UTF8=ACCEPT is on,
/// which literals it can send without a go-ahead, and what sends the
/// synchronizing ones (none: the session can't).
#[derive(Clone, Copy)]
pub(crate) struct Strings<'a> {
    pub(crate) ext: &'a Extensions,
    pub(crate) utf8: bool,
    pub(crate) literals: Option<&'a super::stream::Literals>,
}
impl Strings<'_> {
    /// `text`, a name the person typed or the server sent (an ACL
    /// identifier), as an IMAP string this session takes: quoted where
    /// it can be, else a literal (`search_string`). Line breaks and NULs
    /// are refused rather than changed: a literal can't hold NUL (RFC
    /// 9051 §4.3), and the name would no longer be the one meant.
    pub(crate) fn string(&self, text: &str) -> Result<String> {
        ensure!(
            !text.contains(['\r', '\n', '\0']),
            t!("sync-imap-invalid-mailbox-name-from-the-server")
        );
        search_string(text, self.ext, self.utf8)
    }
    /// Runs `command` (with strings made by `string`) and checks the
    /// server accepted it, returning what it sent.
    pub(crate) fn run(&self, session: &mut ImapSession, command: &str) -> ImapResult<Vec<u8>> {
        run_with_literals(session, self.literals, command)
    }
}
/// Runs `command`, which may hold synchronizing literals (`{n}` CRLF and
/// n bytes, as `search_string` makes them): each is sent once the server
/// says to go ahead (RFC 9051 §7.5). Without such literals, or without
/// `literals` to send them with, the command goes as one line.
pub(crate) fn run_with_literals(
    session: &mut ImapSession,
    literals: Option<&super::stream::Literals>,
    command: &str,
) -> ImapResult<Vec<u8>> {
    let parts = synchronizing_parts(command);
    match literals {
        // The session sends each literal once the server asks for it.
        Some(_) => session.run_command_and_read_response(command),
        None if parts.len() > 1 => Err(ImapError::Bad(
            t!("sync-imap-ext-this-connection-cant-send-text-with").into(),
        )),
        None => session.run_command_and_read_response(command),
    }
}
/// `command` as text and its synchronizing literals' bytes, in order;
/// LITERAL+ literals (`{n+}`) stay in the text, needing no go-ahead.
fn synchronizing_parts(command: &str) -> Vec<super::stream::Part<'_>> {
    use super::stream::Part;
    let mut parts = Vec::new();
    let mut start = 0;
    let mut at = 0;
    while let Some(found) = command[at..].find("}\r\n") {
        let close = at + found;
        let after = close + 3;
        // `{n}` or `{n+}` just before: its n bytes follow.
        let literal = command[..close].rfind('{').and_then(|open| {
            let inside = &command[open + 1..close];
            let (digits, plus) = match inside.strip_suffix('+') {
                Some(d) => (d, true),
                None => (inside, false),
            };
            (!digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
                .then(|| digits.parse::<usize>().ok())
                .flatten()
                .and_then(|n| Some((n, after.checked_add(n)?)))
                .filter(|(_, end)| *end <= command.len() && command.is_char_boundary(*end))
                .map(|(n, end)| (open, n, end, plus))
        });
        match literal {
            // LITERAL+: stays in the text, and so does its content, which
            // is passed over whole (whatever it holds is data, not a
            // literal's announcement).
            Some((_, _, end, true)) => at = end,
            Some((open, n, end, false)) => {
                parts.push(Part::Text(&command[start..open]));
                parts.push(Part::Literal(&command.as_bytes()[after..after + n]));
                start = end;
                at = start;
            }
            None => at = after,
        }
    }
    if parts.is_empty() {
        return vec![Part::Text(command)];
    }
    parts.push(Part::Text(&command[start..]));
    parts
}
/// `CHARSET UTF-8 ` when a search has non-ASCII text and UTF8=ACCEPT is
/// off (with it on, a CHARSET is not used).
pub(crate) fn search_charset(criteria: &str, utf8: bool) -> &'static str {
    if !utf8 && !criteria.is_ascii() {
        "CHARSET UTF-8 "
    } else {
        ""
    }
}

/// UIDs matching `criteria`, newest first, ordered by the server (SORT,
/// RFC 5256) when it can; else by UID.
pub(crate) fn sorted_search(
    session: &mut ImapSession,
    literals: Option<&super::stream::Literals>,
    ext: &Extensions,
    selected: &Selected,
    criteria: &str,
    utf8: bool,
) -> Result<Vec<u32>> {
    if ext.sort {
        let charset = if utf8 {
            "UTF-8"
        } else if criteria.is_ascii() {
            "US-ASCII"
        } else {
            "UTF-8"
        };
        let data = run_with_literals(
            session,
            literals,
            &format!("UID SORT (REVERSE DATE) {charset} {criteria}"),
        )?;
        let mut out = Vec::new();
        for line in other_lines(&data, "SORT")? {
            // With CONDSTORE, a MODSEQ search adds `(MODSEQ n)` at the
            // end (RFC 7162 §3.1.5); it is no UID.
            let line = match line.find('(') {
                Some(at) => &line[..at],
                None => &line[..],
            };
            for word in line.split_ascii_whitespace() {
                out.push(
                    word.parse::<u32>()
                        .with_context(|| t!("sync-imap-ext-invalid-imap-sort-response"))?,
                );
            }
        }
        return Ok(out);
    }
    let charset = search_charset(criteria, utf8);
    let mut uids = search_uids(
        session,
        literals,
        ext,
        selected,
        &format!("{charset}{criteria}"),
    )?;
    uids.reverse();
    Ok(uids)
}

/// The newest `limit` messages matching `criteria` (newest first) and how
/// many match in all. Sorted by the server where it can; otherwise, where
/// it has PARTIAL (RFC 9394), only the newest page is asked for, so a
/// search matching most of a large mailbox doesn't bring back every UID.
pub(crate) fn newest_search(
    session: &mut ImapSession,
    literals: Option<&super::stream::Literals>,
    ext: &Extensions,
    selected: &Selected,
    criteria: &str,
    utf8: bool,
    limit: usize,
) -> Result<(Vec<u32>, usize)> {
    // Sorted by date with one page asked for (ESORT and PARTIAL, RFC 5267
    // and 9394): the newest `limit` and the count, without every match's
    // UID. ESORT's set loses the order, so the page is sorted again; it is
    // only `limit` UIDs.
    if ext.sort && ext.esort && ext.partial && limit > 0 {
        let charset = if utf8 || !criteria.is_ascii() {
            "UTF-8"
        } else {
            "US-ASCII"
        };
        let data = run_with_literals(
            session,
            literals,
            &format!(
                "UID SORT RETURN (COUNT PARTIAL 1:{limit}) (REVERSE DATE) {charset} {criteria}"
            ),
        )?;
        let (page, count) = partial_uids(&data)?;
        let count = count.unwrap_or(page.len());
        if page.is_empty() {
            return Ok((page, count));
        }
        let set = super::imap::uid_ranges(&page);
        let ordered = sorted_search(
            session,
            literals,
            ext,
            selected,
            &format!("UID {set}"),
            utf8,
        )?;
        return Ok((ordered.into_iter().take(limit).collect(), count));
    }
    if !ext.sort && ext.partial && ext.esearch && limit > 0 {
        let charset = search_charset(criteria, utf8);
        let data = run_with_literals(
            session,
            literals,
            &format!("UID SEARCH RETURN (COUNT PARTIAL -1:-{limit}) {charset}{criteria}"),
        )?;
        let (mut uids, count) = partial_uids(&data)?;
        uids.sort_unstable_by(|a, b| b.cmp(a));
        uids.truncate(limit);
        let count = count.unwrap_or(uids.len());
        return Ok((uids, count));
    }
    let uids = sorted_search(session, literals, ext, selected, criteria, utf8)?;
    let total = uids.len();
    Ok((uids.into_iter().take(limit).collect(), total))
}

/// The UIDs and match count of an ESEARCH reply with PARTIAL and COUNT:
/// `* ESEARCH (TAG "a1") UID COUNT 120 PARTIAL (-1:-100 3:90,200)`.
fn partial_uids(data: &[u8]) -> Result<(Vec<u32>, Option<usize>)> {
    let mut uids = Vec::new();
    let mut count = None;
    for line in other_lines(data, "ESEARCH")? {
        let words: Vec<&str> = line.split_ascii_whitespace().collect();
        if let Some(i) = words.iter().position(|w| w.eq_ignore_ascii_case("COUNT")) {
            count = words.get(i + 1).and_then(|n| n.parse().ok());
        }
        if let Some(i) = words.iter().position(|w| w.eq_ignore_ascii_case("PARTIAL"))
            && let Some(set) = words.get(i + 2)
        {
            let set = set.trim_end_matches(')');
            if !set.eq_ignore_ascii_case("NIL") && !set.is_empty() {
                parse_set_into(set, &mut uids, 0)?;
            }
        }
    }
    Ok((uids, count))
}

/// A threading algorithm a server offers (RFC 5256, and REFS from its
/// update, draft-ietf-morg-inthread), best first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Threading {
    /// By References and In-Reply-To alone, never subjects.
    Refs,
    /// By References and In-Reply-To, then joined by subject.
    References,
    /// By subject alone (base subjects, RFC 5256 §2.1), ordered by date.
    OrderedSubject,
}
impl Threading {
    /// The best algorithm among the capabilities `has` says a server lists.
    pub(crate) fn best(has: impl Fn(&str) -> bool) -> Option<Self> {
        [Self::Refs, Self::References, Self::OrderedSubject]
            .into_iter()
            .find(|t| has(&format!("THREAD={}", t.name())))
    }
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Refs => "REFS",
            Self::References => "REFERENCES",
            Self::OrderedSubject => "ORDEREDSUBJECT",
        }
    }
}
/// Conversations among the selected mailbox's messages matching
/// `criteria`, as the server threads them with `algorithm`: each thread's
/// UIDs, in no particular order.
pub(crate) fn threads(
    session: &mut ImapSession,
    algorithm: Threading,
    criteria: &str,
) -> Result<Vec<Vec<u32>>> {
    ensure!(
        !criteria.is_empty() && !criteria.contains(['\r', '\n', '{']),
        t!("sync-imap-ext-invalid-imap-search")
    );
    let data = session.run_command_and_read_response(format!(
        "UID THREAD {} UTF-8 {criteria}",
        algorithm.name()
    ))?;
    let mut out = Vec::new();
    for line in other_lines(&data, "THREAD")? {
        out.extend(parse_threads(&line)?);
    }
    Ok(out)
}
/// `(2)(3 6 (4 23)(44 7 96))` as `[[2], [3, 6, 4, 23, 44, 7, 96]]`: every
/// top-level parenthesis is one conversation, however it branches.
fn parse_threads(line: &str) -> Result<Vec<Vec<u32>>> {
    let mut out = Vec::new();
    let mut depth = 0usize;
    let mut current: Vec<u32> = Vec::new();
    let mut number = String::new();
    let flush = |number: &mut String, current: &mut Vec<u32>| -> Result<()> {
        if !number.is_empty() {
            current.push(
                number
                    .parse()
                    .with_context(|| t!("sync-imap-ext-invalid-imap-thread-response"))?,
            );
            number.clear();
        }
        Ok(())
    };
    for c in line.chars() {
        match c {
            '(' => {
                flush(&mut number, &mut current)?;
                depth += 1;
            }
            ')' => {
                flush(&mut number, &mut current)?;
                ensure!(depth > 0, t!("sync-imap-ext-invalid-imap-thread-response"));
                depth -= 1;
                if depth == 0 && !current.is_empty() {
                    out.push(std::mem::take(&mut current));
                }
            }
            ' ' => flush(&mut number, &mut current)?,
            d if d.is_ascii_digit() => number.push(d),
            _ => bail!(t!("sync-imap-ext-invalid-imap-thread-response")),
        }
    }
    ensure!(depth == 0, t!("sync-imap-ext-invalid-imap-thread-response"));
    Ok(out)
}

/// What a resynchronizing SELECT (QRESYNC) reported besides the counts:
/// UIDs removed since the given modseq, and the flags of messages changed.
#[derive(Debug, Default)]
pub(crate) struct Resync {
    pub(crate) vanished: Vec<u32>,
    pub(crate) changed: Vec<Row>,
}
/// The longest known-uids set a resynchronizing SELECT sends (RFC 7162
/// §3.2.5.1): a mailbox whose cached UIDs are scattered would otherwise
/// make a command line no server takes (RFC 7162 §4 asks for lines of at
/// most 8192 octets). Past it, none are sent, and the server reports
/// every removal since the modseq.
const MAX_KNOWN_UIDS: usize = 4096;
/// The most messages seq-match-data names (RFC 7162 §3.2.5.2).
const MAX_SEQ_MATCH: usize = 24;

/// seq-match-data for UIDs in a mailbox's order whose sequence numbers
/// are their places (the cache holds the whole mailbox as it was): a few
/// of them, closer together towards the newest, where removals are most
/// likely, as `(known-sequence-set known-uid-set)` (RFC 7162 §3.2.5.2).
/// With it, a server that doesn't remember every removal can still find
/// where the client's view parted from its own.
pub(crate) fn seq_match_data(uids: &[u32]) -> Option<String> {
    if uids.len() < 2 {
        return None;
    }
    let mut places = Vec::new();
    let mut back = 1usize;
    while back <= uids.len() && places.len() < MAX_SEQ_MATCH {
        places.push(uids.len() - back);
        back *= 2;
    }
    places.sort_unstable();
    places.dedup();
    let seqs: Vec<String> = places.iter().map(|p| (p + 1).to_string()).collect();
    let known: Vec<String> = places.iter().map(|p| uids[*p].to_string()).collect();
    Some(format!("({} {})", seqs.join(","), known.join(",")))
}

/// SELECT with `(QRESYNC (validity modseq))` (RFC 7162). Where the
/// validity still matches, the server answers with VANISHED (EARLIER) for
/// what was removed and FETCH for what changed since `modseq`. Returns
/// the selected state, and the resync when the validity matched.
/// `known` are the UIDs kept here (RFC 7162 §3.2.5.1's known-uids): the
/// server reports as VANISHED only those, not every UID ever removed
/// (unless they make too long a set, `MAX_KNOWN_UIDS`). `numbered`: they
/// are the whole mailbox as last seen, in order, so their places are
/// their sequence numbers then, and seq-match-data goes too.
pub(crate) fn select_qresync(
    session: &mut ImapSession,
    name: &str,
    utf8: bool,
    validity: u32,
    modseq: u64,
    known: &[u32],
    numbered: bool,
) -> Result<(Selected, Option<Resync>)> {
    let wire = wire_name(name, utf8);
    let ranges = super::imap::uid_ranges(known);
    let mut tail = String::new();
    if !known.is_empty() && ranges.len() <= MAX_KNOWN_UIDS {
        tail.push(' ');
        tail.push_str(&ranges);
    }
    if numbered && let Some(matched) = seq_match_data(known) {
        tail.push(' ');
        tail.push_str(&matched);
    }
    let command = format!(
        "SELECT {} (QRESYNC ({validity} {modseq}{tail}))",
        quote(&wire)?
    );
    let data = session.run_command_and_read_response(command)?;
    // Where a mailbox was selected before, its end is marked `[CLOSED]`
    // (RFC 7162 §3.2.11): what came before is about that one, not this.
    let data = after_closed(&data);
    let selected = super::imap::selected_from(data, name, true)?;
    if selected.validity != validity || selected.modseq.is_none() {
        // A changed validity, or a mailbox that keeps no mod-sequences
        // ([NOMODSEQ]): nothing to resynchronize from.
        return Ok((selected, None));
    }
    let resync = Resync {
        vanished: vanished_in(data)?,
        changed: super::imap::rows_from(data)?,
    };
    Ok((selected, Some(resync)))
}
/// The UIDs a reply's VANISHED lines name (RFC 7162 §3.2.10), EARLIER
/// or not; at most `MOST_UIDS`. Read from the reply's text: the parser
/// takes an unsolicited VANISHED (an expunge while the command ran) for
/// an expunge without its UIDs.
pub(crate) fn vanished_in(data: &[u8]) -> Result<Vec<u32>> {
    let mut out = Vec::new();
    for reply in super::imap::untagged_replies(data) {
        let Some(line) = reply
            .get(..9)
            .filter(|w| w.eq_ignore_ascii_case("VANISHED "))
            .map(|_| &reply[9..])
        else {
            continue;
        };
        let line = line.trim_start();
        let set = match line.get(..9) {
            Some(head) if head.eq_ignore_ascii_case("(EARLIER)") => &line[9..],
            _ => line,
        };
        parse_set_into(set.trim(), &mut out, 0)?;
    }
    Ok(out)
}
/// What follows the last `* OK [CLOSED]` line of a reply, or all of it.
pub(crate) fn after_closed(data: &[u8]) -> &[u8] {
    let mut start = 0;
    let mut at = 0;
    while at < data.len() {
        let end = data[at..]
            .windows(2)
            .position(|w| w == b"\r\n")
            .map_or(data.len(), |p| at + p + 2);
        let line = &data[at..end];
        if line.len() > 13 && line[..13].eq_ignore_ascii_case(b"* OK [CLOSED]") {
            start = end;
        }
        at = end;
    }
    &data[start..]
}

/// A server or mailbox annotation (METADATA, RFC 5464), such as
/// `/shared/comment` or `/private/vendor/…`. `mailbox` "" is the server.
pub(crate) fn get_metadata(
    session: &mut ImapSession,
    mailbox: &str,
    entries: &[&str],
) -> Result<Vec<(String, Option<String>)>> {
    metadata_with(session, mailbox, entries, false)
}
/// The annotations directly below `entries` (GETMETADATA's DEPTH 1, RFC
/// 5464 §4.2.2), such as each named search under FILTERS'
/// `/private/filters/values` (RFC 5466 §3.1), with the entries' own.
pub(crate) fn get_metadata_children(
    session: &mut ImapSession,
    mailbox: &str,
    entries: &[&str],
) -> Result<Vec<(String, Option<String>)>> {
    metadata_with(session, mailbox, entries, true)
}
fn metadata_with(
    session: &mut ImapSession,
    mailbox: &str,
    entries: &[&str],
    children: bool,
) -> Result<Vec<(String, Option<String>)>> {
    let entries = entries
        .iter()
        .map(|e| entry_string(e))
        .collect::<Result<Vec<_>>>()?;
    // Values past 64 KB aren't sent (MAXSIZE, RFC 5464 §4.2.1): the
    // server says how long the longest was, rather than a huge reply.
    let depth = if children { " DEPTH 1" } else { "" };
    let data = match session.run_command_and_read_response(format!(
        "GETMETADATA (MAXSIZE 65536{depth}) {} ({})",
        quote(mailbox)?,
        entries.join(" ")
    )) {
        Ok(data) => data,
        Err(ImapError::No(_) | ImapError::Bad(_)) => return Ok(vec![]),
        Err(e) => return Err(e.into()),
    };
    use imap_codec::imap_types::{extensions::metadata::MetadataResponse, response::Data};
    let mut out = Vec::new();
    for response in responses(&data)? {
        if let Response::Data(Data::Metadata {
            items: MetadataResponse::WithValues(values),
            ..
        }) = response
        {
            out.extend(values.as_ref().iter().map(|m| {
                let value = super::imap::nstring8_bytes(&m.value)
                    .map(|v| String::from_utf8_lossy(v).into_owned());
                let entry = String::from_utf8_lossy(m.entry.inner().as_ref()).into_owned();
                (entry, value)
            }));
        }
    }
    Ok(out)
}
/// Sets (or, with `None`, removes) an annotation. Returns whether the
/// server kept it.
pub(crate) fn set_metadata(
    session: &mut ImapSession,
    strings: &Strings,
    mailbox: &str,
    entry: &str,
    value: Option<&str>,
) -> Result<bool> {
    let entry = entry_string(entry)?;
    let value = match value {
        Some(v) => metadata_value(v, strings)?,
        None => "NIL".into(),
    };
    let command = format!("SETMETADATA {} ({entry} {value})", quote(mailbox)?);
    super::imap::optional(run_with_literals(session, strings.literals, &command).map(|_| ()))
}
/// A METADATA value (RFC 5464 §5: an nstring) as this session takes it:
/// quoted where it is one line of 7-bit text (or any text once
/// UTF8=ACCEPT is on), else a literal, its bytes exactly as given (line
/// breaks of any kind included): one needing no go-ahead where the
/// server takes those (LITERAL+, or LITERAL- up to 4096 bytes; RFC 7888),
/// else a synchronizing one. NULs, which no IMAP string holds (RFC 9051
/// §4.3), are left out, as for ANNOTATE's values.
pub(crate) fn metadata_value(value: &str, strings: &Strings) -> Result<String> {
    let value: std::borrow::Cow<'_, str> = if value.contains('\0') {
        value.replace('\0', "").into()
    } else {
        value.into()
    };
    if !value.contains(['\r', '\n']) && (value.is_ascii() || strings.utf8) {
        return quote(&value);
    }
    let fits = !strings.ext.literal_minus || value.len() <= 4096;
    if strings.ext.literal_plus && fits {
        return Ok(format!("{{{}+}}\r\n{value}", value.len()));
    }
    ensure!(
        strings.literals.is_some(),
        t!("sync-imap-ext-this-connection-cant-send-text-with")
    );
    Ok(format!("{{{}}}\r\n{value}", value.len()))
}

/// A METADATA or ANNOTATION entry name (`/private/comment`) for a command
/// (RFC 5464 and RFC 5257 take an astring there): as it is where it's made
/// of atom characters (and `*` and `%`, ANNOTATION's wildcards), as every
/// usual entry is; quoted otherwise, so that `(`, `)`, `{`, a space or a
/// quote in it can't change the command.
pub(crate) fn entry_string(entry: &str) -> Result<String> {
    ensure!(
        entry.starts_with('/') && !entry.chars().any(char::is_control),
        t!("sync-imap-ext-invalid-metadata-entry")
    );
    let bare = entry.bytes().all(|b| {
        b.is_ascii_graphic() && !matches!(b, b'(' | b')' | b'{' | b'}' | b'"' | b'\\' | b']')
    });
    if bare {
        Ok(entry.to_owned())
    } else {
        quote(entry)
    }
}

/// Asks the server to report changes in the selected mailbox and every
/// personal one over this connection (NOTIFY, RFC 5465). Returns whether
/// it agreed.
pub(crate) fn notify_personal(session: &mut ImapSession, condstore: bool) -> Result<bool> {
    // FlagChange for mailboxes other than the selected one needs CONDSTORE
    // (RFC 5465 §5.4); a server would refuse it with [BADEVENT].
    let others = if condstore {
        "MessageNew MessageExpunge FlagChange"
    } else {
        "MessageNew MessageExpunge"
    };
    // Folders made, renamed or deleted, and subscriptions changed, come as
    // untagged LIST lines (MailboxName, SubscriptionChange; RFC 5465 §5.4
    // and §5.5); see `mailbox_list_changed`.
    let commands = [
        format!(
            "NOTIFY SET STATUS (SELECTED (MessageNew MessageExpunge FlagChange)) \
             (PERSONAL ({others} MailboxName SubscriptionChange))"
        ),
        format!(
            "NOTIFY SET STATUS (SELECTED (MessageNew MessageExpunge FlagChange)) \
             (PERSONAL ({others}))"
        ),
        "NOTIFY SET STATUS (SELECTED (MessageNew MessageExpunge)) \
         (PERSONAL (MessageNew MessageExpunge))"
            .to_owned(),
    ];
    for command in &commands {
        match session.run_command_and_check_ok(command) {
            Ok(()) => return Ok(true),
            // [BADEVENT] (RFC 5465 §6): the server can't report one of
            // those; ask again for less.
            Err(ImapError::No(e) | ImapError::Bad(e))
                if e.to_ascii_uppercase().contains("BADEVENT") => {}
            Err(e) => return super::imap::optional(Err(e)),
        }
    }
    Ok(false)
}
/// Whether a NOTIFY session heard a mailbox made, renamed, deleted or
/// (un)subscribed (an untagged LIST line, RFC 5465 §5.4 and §5.5): the
/// folder list should be read again. One answer for however many lines.
pub(crate) fn mailbox_list_changed(heard: &[u8]) -> bool {
    String::from_utf8_lossy(heard).lines().any(|line| {
        line.get(..7)
            .is_some_and(|start| start.eq_ignore_ascii_case("* LIST "))
    })
}
/// Whether a NOTIFY session lost events ([NOTIFICATIONOVERFLOW], RFC 5465
/// §5.8): the server stopped notifying, and every mailbox may have
/// changed.
pub(crate) fn notification_overflow(heard: &[u8]) -> bool {
    const CODE: &[u8] = b"[NOTIFICATIONOVERFLOW]";
    heard
        .windows(CODE.len())
        .any(|w| w.eq_ignore_ascii_case(CODE))
}
/// The mailboxes a NOTIFY session's untagged STATUS lines name, as the
/// cache keeps their names.
pub(crate) fn status_mailboxes(heard: &[u8], utf8: bool) -> Vec<String> {
    let mut out = Vec::new();
    // Each whole, a name sent as a literal too.
    for reply in super::imap::untagged_replies(heard) {
        let Some(rest) = reply
            .get(..7)
            .filter(|p| p.eq_ignore_ascii_case("STATUS "))
            .map(|_| &reply[7..])
        else {
            continue;
        };
        let name = match tokens(rest).into_iter().next() {
            Some(Token::Text(name)) => name,
            _ => continue,
        };
        let name = cache_name(&name, utf8);
        if !out.contains(&name) {
            out.push(name);
        }
    }
    out
}

/// One leaf of a message's structure (BODYSTRUCTURE), in the order the
/// MIME parser lists leaves, with its section number for fetching it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Leaf {
    pub(crate) section: String,
    pub(crate) mime: String,
    pub(crate) charset: Option<String>,
    pub(crate) encoding: String,
    pub(crate) size: usize,
    pub(crate) filename: Option<String>,
    pub(crate) attachment: bool,
    pub(crate) content_id: Option<String>,
    /// A part of a multipart/multilingual (RFC 8255): its preface or one
    /// of its languages.
    pub(crate) multilingual: bool,
}
/// The leaves of a message's structure, depth first.
pub(crate) fn structure(session: &mut ImapSession, uid: u32) -> Result<Vec<Leaf>> {
    let fetched = session.uid_fetch(uid.to_string(), "(UID BODYSTRUCTURE)")?;
    let bs = fetched
        .iter()
        .filter(|f| f.uid == Some(uid))
        .find_map(|f| f.bodystructure())
        .with_context(|| t!("sync-imap-ext-the-server-didnt-describe-this-messages"))?;
    let mut out = Vec::new();
    leaves(bs, "", &mut out);
    Ok(out)
}
/// The leaves of a structure written as IMAP writes it (BODYSTRUCTURE),
/// as a zero-access message's sealed index keeps it. None where it doesn't
/// read as one.
pub(crate) fn leaves_of_text(text: &str) -> Option<Vec<Leaf>> {
    // Read as the one thing in a FETCH response; literals and line breaks
    // would end it early or be another command's.
    if text.is_empty() || text.len() > 64 * 1024 || text.contains(['\r', '\n', '{']) {
        return None;
    }
    use imap_codec::{ResponseCodec, decode::Decoder};
    let response = format!("* 1 FETCH (BODYSTRUCTURE {text})\r\n");
    let (rest, parsed) = ResponseCodec::new().decode(response.as_bytes()).ok()?;
    if !rest.is_empty() {
        return None;
    }
    let Response::Data(Data::Fetch { items, .. }) = parsed else {
        return None;
    };
    let bs = items.as_ref().iter().find_map(|a| match a {
        MessageDataItem::BodyStructure(bs) => Some(bs),
        _ => None,
    })?;
    let mut out = Vec::new();
    leaves(bs, "", &mut out);
    Some(out)
}
/// `structure` for several messages of the selected mailbox in one FETCH,
/// by UID. Messages the server didn't describe are left out.
pub(crate) fn structures(
    session: &mut ImapSession,
    uids: &[u32],
) -> Result<std::collections::HashMap<u32, Vec<Leaf>>> {
    let set = uids
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(",");
    let fetched = session.uid_fetch(set, "(UID BODYSTRUCTURE)")?;
    let mut out = std::collections::HashMap::new();
    for f in fetched.iter() {
        let (Some(uid), Some(bs)) = (f.uid, f.bodystructure()) else {
            continue;
        };
        if !uids.contains(&uid) {
            continue;
        }
        let mut list = Vec::new();
        leaves(bs, "", &mut list);
        out.insert(uid, list);
    }
    Ok(out)
}
/// Whether `error` is a reply the IMAP parser couldn't read. The rest of
/// such a reply was read, so the connection can still be used.
pub(crate) fn unreadable_reply(error: &anyhow::Error) -> bool {
    error.chain().any(|cause| {
        matches!(
            cause.downcast_ref::<ImapError>(),
            Some(ImapError::Unreadable(_))
        )
    })
}
/// Messages' leaves, by UID (`structures`).
pub(crate) type Structures = std::collections::HashMap<u32, Vec<Leaf>>;
/// `structures`, for a server that describes some messages in a way that
/// can't be read. Outlook's does this for some messages, such as ones with
/// raw 8-bit attachment names or empty parameter lists. When the whole
/// set can't be read, each message is asked about alone. Messages that
/// still can't be read are listed apart, so they can be downloaded whole.
pub(crate) fn structures_or_unreadable(
    session: &mut ImapSession,
    uids: &[u32],
) -> Result<(Structures, Vec<u32>)> {
    match structures(session, uids) {
        Ok(found) => Ok((found, Vec::new())),
        Err(e) if unreadable_reply(&e) && uids.len() > 1 => {
            let mut found = std::collections::HashMap::new();
            let mut unreadable = Vec::new();
            for &uid in uids {
                match structures(session, &[uid]) {
                    Ok(one) => found.extend(one),
                    Err(e) if unreadable_reply(&e) => {
                        note_unreadable("structure", uid, &e);
                        unreadable.push(uid);
                    }
                    Err(e) => return Err(e),
                }
            }
            Ok((found, unreadable))
        }
        Err(e) if unreadable_reply(&e) => {
            if let Some(&uid) = uids.first() {
                note_unreadable("structure", uid, &e);
            }
            Ok((Default::default(), uids.to_vec()))
        }
        Err(e) => Err(e),
    }
}
/// Messages' sources (`BODY.PEEK[]`), by UID. When the reply can't be read,
/// each message is asked for alone. A message that still can't be read is
/// left out and noted in the log, so one bad reply doesn't stop the rest
/// from downloading.
pub(crate) fn fetch_sources(
    session: &mut ImapSession,
    uids: &[u32],
) -> Result<Vec<Vec<super::imap::Fetch>>> {
    const ITEMS: &str = "(UID BODY.PEEK[])";
    match session.uid_fetch(super::imap::uid_set(uids), ITEMS) {
        Ok(fetched) => Ok(vec![fetched]),
        Err(e) => {
            let e = anyhow::Error::from(e);
            if !unreadable_reply(&e) {
                return Err(e);
            }
            if uids.len() == 1 {
                note_unreadable("source", uids[0], &e);
                return Ok(Vec::new());
            }
            let mut out = Vec::new();
            for &uid in uids {
                match session.uid_fetch(uid.to_string(), ITEMS) {
                    Ok(fetched) => out.push(fetched),
                    Err(e) => {
                        let e = anyhow::Error::from(e);
                        if !unreadable_reply(&e) {
                            return Err(e);
                        }
                        note_unreadable("source", uid, &e);
                    }
                }
            }
            Ok(out)
        }
    }
}
/// Notes in the log a reply about message `uid` that couldn't be read, with
/// its start, so the server's quirk can be found.
fn note_unreadable(what: &str, uid: u32, error: &anyhow::Error) {
    let reply = error
        .chain()
        .find_map(|cause| match cause.downcast_ref::<ImapError>() {
            Some(ImapError::Unreadable(data)) => Some(data),
            _ => None,
        });
    let start = reply.map_or_else(String::new, |data| {
        String::from_utf8_lossy(&data[..data.len().min(400)])
            .escape_debug()
            .to_string()
    });
    eprintln!(
        "Picacho: IMAP: the server's reply about message {uid}'s {what} couldn't be read: {start}"
    );
}
impl Leaf {
    /// Whether this part is what a message says (its text or HTML) rather
    /// than something it carries.
    pub(crate) fn is_text(&self) -> bool {
        !self.attachment && self.filename.is_none() && self.mime.starts_with("text/")
    }
    /// A multipart the server described as one part, without its parts.
    /// Outlook does this for some mail, such as `multipart/byteranges` with
    /// a size of -1. What it holds is only known from its source.
    pub(crate) fn is_undescribed(&self) -> bool {
        self.mime.starts_with("multipart/")
    }
    /// A signature's own part (`signature_part`).
    pub(crate) fn is_signature(&self) -> bool {
        signature_part(&self.mime)
    }
    /// An encryption's own part (`encrypted_part`).
    pub(crate) fn is_encrypted(&self) -> bool {
        encrypted_part(&self.mime, self.filename.as_deref())
    }
}
/// Whether a part of this type is a signature (OpenPGP or S/MIME), which
/// comes with the message rather than being an attachment of its own.
pub(crate) fn signature_part(mime: &str) -> bool {
    matches!(
        mime.to_ascii_lowercase().as_str(),
        "application/pgp-signature"
            | "application/pkcs7-signature"
            | "application/x-pkcs7-signature"
    )
}
/// Whether a part of this type and name is encrypted mail's own (OpenPGP's
/// or S/MIME's), whose text can't be read apart from the rest.
pub(crate) fn encrypted_part(mime: &str, filename: Option<&str>) -> bool {
    let mime = mime.to_ascii_lowercase();
    matches!(
        mime.as_str(),
        "application/pgp-encrypted" | "application/pkcs7-mime" | "application/x-pkcs7-mime"
    ) || (mime == "application/octet-stream"
        && filename.is_some_and(|n| n.eq_ignore_ascii_case("encrypted.asc")))
}
/// Whether a message of these parts carries attachments (or pictures)
/// besides its text and signature: its text then downloads apart from them
/// ahead of time. Encrypted mail is read whole, as its text is inside, and
/// so is mail the server didn't break into its parts (`is_undescribed`).
pub(crate) fn carries_files(leaves: &[Leaf]) -> bool {
    // A multilingual message's languages are parts of their own, not
    // files: it downloads whole, to be read in the person's language.
    !leaves
        .iter()
        .any(|l| l.is_encrypted() || l.is_undescribed() || l.multilingual)
        && leaves.iter().any(|l| !l.is_text() && !l.is_signature())
}
fn leaves(bs: &BodyStructure<'_>, prefix: &str, out: &mut Vec<Leaf>) {
    let section = |i: usize| {
        if prefix.is_empty() {
            format!("{}", i + 1)
        } else {
            format!("{prefix}.{}", i + 1)
        }
    };
    match bs {
        BodyStructure::Multi {
            bodies, subtype, ..
        } => {
            let multilingual = text_of(subtype).eq_ignore_ascii_case("multilingual");
            for (i, body) in bodies.as_ref().iter().enumerate() {
                match body {
                    BodyStructure::Multi { .. } => leaves(body, &section(i), out),
                    BodyStructure::Single { .. } => out.push(Leaf {
                        multilingual,
                        ..leaf(body, section(i))
                    }),
                }
            }
        }
        // A message of one part: its body is section 1.
        single => out.push(leaf(
            single,
            if prefix.is_empty() {
                "1".into()
            } else {
                prefix.into()
            },
        )),
    }
}
fn text_of(s: &IString<'_>) -> String {
    String::from_utf8_lossy(s.as_ref()).into_owned()
}
fn leaf(bs: &BodyStructure<'_>, section: String) -> Leaf {
    let BodyStructure::Single {
        body,
        extension_data,
    } = bs
    else {
        return Leaf {
            section,
            mime: "multipart/mixed".into(),
            encoding: "7bit".into(),
            ..Default::default()
        };
    };
    let BasicFields {
        parameter_list,
        id,
        content_transfer_encoding,
        size,
        ..
    } = &body.basic;
    let param = |params: &[(IString<'_>, IString<'_>)], key: &str| {
        let pairs: Vec<(String, String)> = params
            .iter()
            .map(|(k, v)| (text_of(k), text_of(v)))
            .collect();
        let refs: Vec<(&str, &str)> = pairs.iter().map(|(k, v)| (&**k, &**v)).collect();
        rfc2231(&refs, key).or_else(|| {
            pairs
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(key))
                .map(|(_, v)| mailparse_decode(v))
        })
    };
    let (ty, subtype) = match &body.specific {
        SpecificFields::Basic { r#type, subtype } => (text_of(r#type), text_of(subtype)),
        SpecificFields::Message { .. } => ("message".into(), "rfc822".into()),
        SpecificFields::Text { subtype, .. } => ("text".into(), text_of(subtype)),
    };
    let disposition = extension_data
        .as_ref()
        .and_then(|e| e.tail.as_ref())
        .and_then(|t| t.disposition.as_ref());
    let filename = disposition
        .and_then(|(_, params)| param(params, "filename"))
        .or_else(|| param(parameter_list, "name"));
    let attachment = disposition
        .is_some_and(|(kind, _)| text_of(kind).eq_ignore_ascii_case("attachment"))
        || matches!(body.specific, SpecificFields::Message { .. });
    let encoding = text_of(content_transfer_encoding).to_ascii_lowercase();
    Leaf {
        section,
        mime: format!("{ty}/{subtype}").to_ascii_lowercase(),
        charset: param(parameter_list, "charset"),
        encoding: if encoding.is_empty() {
            "7bit".into()
        } else {
            encoding
        },
        size: *size as usize,
        filename,
        attachment,
        content_id: id.0.as_ref().map(text_of),
        multilingual: false,
    }
}
/// A parameter in RFC 2231's forms, from a server's BODYSTRUCTURE:
/// `name*` (charset'language'%XX…), or continued as `name*0`, `name*1*`…
/// in order. `None` where it isn't written so.
fn rfc2231(params: &[(&str, &str)], key: &str) -> Option<String> {
    let lower = key.to_ascii_lowercase();
    let mut pieces: Vec<(u32, bool, &str)> = Vec::new();
    for (k, v) in params {
        let k = k.to_ascii_lowercase();
        let Some(rest) = k.strip_prefix(&lower).and_then(|r| r.strip_prefix('*')) else {
            continue;
        };
        let (number, encoded) = match rest.strip_suffix('*') {
            Some(n) => (n, true),
            None if rest.is_empty() => ("", true),
            None => (rest, false),
        };
        let index = if number.is_empty() {
            0
        } else {
            number.parse().ok()?
        };
        pieces.push((index, encoded, v));
    }
    if pieces.is_empty() {
        return None;
    }
    pieces.sort_by_key(|p| p.0);
    let mut charset = String::from("utf-8");
    let mut bytes = Vec::new();
    for (i, (_, encoded, value)) in pieces.iter().enumerate() {
        let mut value = *value;
        if *encoded {
            if i == 0 {
                // charset'language'
                let mut parts = value.splitn(3, '\'');
                if let (Some(cs), Some(_), Some(rest)) = (parts.next(), parts.next(), parts.next())
                {
                    if !cs.is_empty() {
                        charset = cs.to_owned();
                    }
                    value = rest;
                }
            }
            let raw = value.as_bytes();
            let mut j = 0;
            while j < raw.len() {
                if raw[j] == b'%'
                    && let Some(b) = raw
                        .get(j + 1..j + 3)
                        .and_then(|h| std::str::from_utf8(h).ok())
                        .and_then(|h| u8::from_str_radix(h, 16).ok())
                {
                    bytes.push(b);
                    j += 3;
                } else {
                    bytes.push(raw[j]);
                    j += 1;
                }
            }
        } else {
            bytes.extend_from_slice(value.as_bytes());
        }
    }
    let encoding =
        encoding_rs::Encoding::for_label(charset.as_bytes()).unwrap_or(encoding_rs::UTF_8);
    Some(encoding.decode(&bytes).0.into_owned())
}
/// A parameter value, with RFC 2047 encoded words decoded.
fn mailparse_decode(value: &str) -> String {
    let header = format!("X: {value}\r\n\r\n");
    mailparse::parse_header(header.as_bytes())
        .map(|(h, _)| h.get_value())
        .unwrap_or_else(|_| value.to_owned())
}

/// The decoded sizes of a message's parts `sections` ("1.2"), where the
/// server can say (BINARY.SIZE, RFC 3516 §4.2), in one FETCH: exact where
/// the transfer encoding's size is only an estimate. Parts the server
/// can't decode ([UNKNOWN-CTE]) or doesn't answer for are left out.
pub(crate) fn binary_sizes(
    session: &mut ImapSession,
    uid: u32,
    sections: &[&str],
) -> Result<std::collections::HashMap<String, u64>> {
    let mut out = std::collections::HashMap::new();
    let sections: Vec<&str> = sections
        .iter()
        .copied()
        .filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit() || b == b'.'))
        .collect();
    if sections.is_empty() {
        return Ok(out);
    }
    let items: Vec<String> = sections
        .iter()
        .map(|s| format!("BINARY.SIZE[{s}]"))
        .collect();
    let data = match session
        .run_command_and_read_response(format!("UID FETCH {uid} (UID {})", items.join(" ")))
    {
        Ok(data) => data,
        Err(ImapError::No(_) | ImapError::Bad(_)) => return Ok(out),
        Err(e) => return Err(e.into()),
    };
    for item in items_about(&data, uid)? {
        if let MessageDataItem::BinarySize { section, size } = item {
            let name: Vec<String> = section.iter().map(|n| n.get().to_string()).collect();
            out.insert(name.join("."), u64::from(size));
        }
    }
    Ok(out)
}

/// One part of a message, decoded: by the server where it can (BINARY,
/// RFC 3516), else fetched as it is and decoded here.
pub(crate) fn fetch_part(
    session: &mut ImapSession,
    ext: &Extensions,
    uid: u32,
    leaf: &Leaf,
    limit: usize,
) -> Result<Vec<u8>> {
    ensure!(
        leaf.section
            .bytes()
            .all(|b| b.is_ascii_digit() || b == b'.'),
        t!("sync-imap-ext-invalid-imap-section")
    );
    ensure!(
        leaf.size <= limit,
        t!(
            "sync-imap-ext-this-part-is-larger-than-picacho",
            megabytes = limit / (1024 * 1024)
        )
    );
    if ext.binary {
        let data = session.run_command_and_read_response(format!(
            "UID FETCH {uid} (UID BINARY.PEEK[{}])",
            leaf.section
        ));
        match data {
            Ok(data) => {
                for item in items_about(&data, uid)? {
                    if let MessageDataItem::Binary { value, .. } = &item
                        && let Some(d) = super::imap::nstring8_bytes(value)
                    {
                        return Ok(d.to_vec());
                    }
                }
            }
            // [UNKNOWN-CTE]: the server can't decode it; do it here.
            Err(ImapError::No(_)) => {}
            Err(e) => return Err(e.into()),
        }
    }
    let rows = uid_fetch_rows(
        session,
        &uid.to_string(),
        &format!("(UID BODY.PEEK[{}])", leaf.section),
    )?;
    let raw = rows
        .into_iter()
        // A flag update can come first, as a reply of its own.
        .filter(|r| r.uid == uid)
        .find_map(|r| r.header)
        .with_context(|| t!("sync-imap-ext-the-message-no-longer-exists-on"))?;
    decode_part(&raw, &leaf.encoding)
}
/// A part's body in its transfer encoding, decoded.
pub(crate) fn decode_part(raw: &[u8], encoding: &str) -> Result<Vec<u8>> {
    // The server names the encoding, and it is put in a header line here:
    // only a name (a line break would add headers of the server's own).
    ensure!(
        encoding
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-'),
        t!("sync-imap-ext-the-server-named-an-invalid-transfer")
    );
    // Not MIME's, but sent by old mail apps.
    if crate::sync::mime::uuencode::is_encoding(encoding) {
        return Ok(crate::sync::mime::uuencode::whole_body(raw).unwrap_or_else(|| raw.to_vec()));
    }
    // Decoded where it is, as a part with that header would be (not
    // copied behind a made-up header first: an attachment of tens of MB).
    use mailparse::body::Body;
    let kind = mailparse::ParsedContentType::default();
    Ok(
        match Body::new(raw, &kind, &Some(encoding.to_ascii_lowercase())) {
            Body::Base64(body) | Body::QuotedPrintable(body) => body.get_decoded()?,
            Body::SevenBit(body) | Body::EightBit(body) => body.get_raw().to_vec(),
            Body::Binary(body) => body.get_raw().to_vec(),
        },
    )
}

/// Part of one of a message's parts as the server decoded it: `length`
/// bytes from `offset` of the decoded part (`BINARY.PEEK[section]<offset.
/// length>`, RFC 3516 §4.1), for attachments downloaded in pieces. `None`
/// where the server can't decode the part (`[UNKNOWN-CTE]`, a refusal):
/// the caller fetches it as it is and decodes it here. A piece shorter
/// than `length` is the last.
pub(crate) fn fetch_binary_range(
    session: &mut ImapSession,
    uid: u32,
    section: &str,
    offset: usize,
    length: usize,
) -> Result<Option<Vec<u8>>> {
    ensure!(
        !section.is_empty() && section.bytes().all(|b| b.is_ascii_digit() || b == b'.'),
        t!("sync-imap-ext-invalid-imap-section")
    );
    let data = match session.run_command_and_read_response(format!(
        "UID FETCH {uid} (UID BINARY.PEEK[{section}]<{offset}.{length}>)"
    )) {
        Ok(data) => data,
        Err(ImapError::No(_) | ImapError::Bad(_)) => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    for item in items_about(&data, uid)? {
        if let MessageDataItem::Binary { value, .. } = &item {
            {
                let piece = super::imap::nstring8_bytes(value)
                    .map(<[u8]>::to_vec)
                    .unwrap_or_default();
                // More than asked: a server not counting as asked.
                ensure!(
                    piece.len() <= length,
                    t!("sync-imap-ext-the-message-no-longer-exists-on")
                );
                return Ok(Some(piece));
            }
        }
    }
    bail!(t!("sync-imap-ext-the-message-no-longer-exists-on"))
}

/// The items of the FETCH replies in `data` about the message `uid`
/// (FETCH replies about others, sent unasked, are left out).
fn items_about(data: &[u8], uid: u32) -> Result<Vec<MessageDataItem<'_>>> {
    let mut out = Vec::new();
    for response in responses(data)? {
        let Response::Data(Data::Fetch { items, .. }) = response else {
            continue;
        };
        let items = items.into_inner();
        if items
            .iter()
            .any(|i| matches!(i, MessageDataItem::Uid(u) if u.get() == uid))
        {
            out.extend(items);
        }
    }
    Ok(out)
}
/// Part of a message's source: `length` bytes from `offset`
/// (`BODY.PEEK[]<offset.length>`), for downloads that resume.
pub(crate) fn fetch_range(
    session: &mut ImapSession,
    uid: u32,
    offset: usize,
    length: usize,
) -> Result<Vec<u8>> {
    let rows = uid_fetch_rows(
        session,
        &uid.to_string(),
        &format!("(UID BODY.PEEK[]<{offset}.{length}>)"),
    )?;
    rows.into_iter()
        .filter(|r| r.uid == uid)
        .find_map(|r| r.header)
        .with_context(|| t!("sync-imap-ext-the-message-no-longer-exists-on"))
}

#[cfg(test)]
#[path = "imap_ext_tests.rs"]
mod imap_ext_tests;

#[cfg(test)]
mod tests {
    #[test]
    fn rfc_2231_parameters_are_read() {
        assert_eq!(
            rfc2231(&[("filename*", "utf-8''Caf%C3%A9.pdf")], "filename").as_deref(),
            Some("Café.pdf")
        );
        assert_eq!(
            rfc2231(
                &[("NAME*1", "rt.txt"), ("NAME*0*", "iso-8859-1'en'%E9")],
                "name"
            )
            .as_deref(),
            Some("ért.txt")
        );
        assert_eq!(rfc2231(&[("name", "plain.txt")], "name"), None);
    }
    /// RFC 3516 §4.2: BINARY.SIZE replies, as the parser reads them.
    #[test]
    fn binary_sizes_are_read() {
        let data = b"* 3 FETCH (UID 9 BINARY.SIZE[2] 1024 BINARY.SIZE[3.1] 77)\r\n";
        let sizes: Vec<(String, u32)> = items_about(data, 9)
            .unwrap()
            .into_iter()
            .filter_map(|i| match i {
                MessageDataItem::BinarySize { section, size } => Some((
                    section
                        .iter()
                        .map(|n| n.to_string())
                        .collect::<Vec<_>>()
                        .join("."),
                    size,
                )),
                _ => None,
            })
            .collect();
        assert_eq!(sizes, [("2".to_owned(), 1024), ("3.1".to_owned(), 77)]);
        assert!(items_about(data, 8).unwrap().is_empty());
    }
    #[test]
    fn closed_splits_a_reselect_and_overflow_is_seen() {
        let data =
            b"* 3 FETCH (UID 9 FLAGS ())\r\n* OK [CLOSED] previous mailbox\r\n* 1 EXISTS\r\n";
        assert_eq!(after_closed(data), b"* 1 EXISTS\r\n");
        assert_eq!(after_closed(b"* 1 EXISTS\r\n"), b"* 1 EXISTS\r\n");
        assert!(notification_overflow(
            b"* OK [NOTIFICATIONOVERFLOW] lost\r\n"
        ));
        assert!(mailbox_list_changed(
            b"* LIST () \"/\" \"Projects/2027\"\r\n* list (\\NonExistent) \"/\" Old\r\n"
        ));
        assert!(!mailbox_list_changed(
            b"* STATUS Work (MESSAGES 4)\r\n* 3 EXISTS\r\n"
        ));
        assert!(!notification_overflow(b"* OK still here\r\n"));
    }
    use super::*;

    /// A zero-access message's structure, as its sealed index keeps it
    /// (Picacho Server's BODYSTRUCTURE), reads as the server's would.
    #[test]
    fn structures_kept_as_text_read_as_leaves() {
        let text = r#"(("text" "plain" ("charset" "utf-8") NIL NIL "quoted-printable" 40 1 NIL NIL NIL NIL)("application" "pdf" ("name" "minutes.pdf") NIL NIL "base64" 900 NIL ("attachment" ("filename" "minutes.pdf")) NIL NIL) "mixed" ("boundary" "b1") NIL NIL NIL)"#;
        let leaves = leaves_of_text(text).unwrap();
        assert_eq!(leaves.len(), 2);
        assert_eq!(
            (
                leaves[0].section.as_str(),
                leaves[0].mime.as_str(),
                leaves[0].is_text()
            ),
            ("1", "text/plain", true)
        );
        assert_eq!(leaves[1].filename.as_deref(), Some("minutes.pdf"));
        assert!(leaves[1].attachment && carries_files(&leaves));
        assert!(!leaves.iter().any(|l| l.multilingual));
        // A multilingual message (RFC 8255): its languages are message
        // parts, not files, so it's read whole.
        let multilingual = leaves_of_text(
            r#"(("text" "plain" ("charset" "utf-8") NIL NIL "7bit" 40 1 NIL NIL NIL NIL)("message" "rfc822" NIL NIL NIL "7bit" 60 ("Mon, 1 Jan 2024 00:00:00 +0000" "Hello" NIL NIL NIL NIL NIL NIL NIL NIL) ("text" "plain" ("charset" "us-ascii") NIL NIL "7bit" 5 1 NIL NIL NIL NIL) 3 NIL NIL ("en") NIL) "multilingual" ("boundary" "b") NIL NIL NIL)"#,
        )
        .unwrap();
        assert_eq!(multilingual.len(), 2);
        assert!(multilingual.iter().all(|l| l.multilingual));
        assert!(!carries_files(&multilingual));
        // Outlook's multipart described as one part, its size -1: read
        // whole, not taken for an attachment.
        let outlook = leaves_of_text(
            r#"("multipart" "byteranges" ("boundary" "5CE2J7j04uDWc-7O9r7xJDxI") NIL NIL "7BIT" -1 NIL NIL NIL NIL)"#,
        )
        .expect("read");
        assert_eq!(outlook.len(), 1);
        assert!(outlook[0].is_undescribed() && !carries_files(&outlook));
        // Anything else that could be read as more than one structure: not.
        assert!(leaves_of_text("").is_none());
        assert!(leaves_of_text(&format!("{text})\r\n* BYE")).is_none());
        assert!(leaves_of_text("(\"text\" {5}\r\nplain)").is_none());
    }

    #[test]
    fn sets_threads_and_notify_statuses() {
        assert_eq!(parse_set("1:3,7,9:8").unwrap(), vec![1, 2, 3, 7, 8, 9]);
        assert!(parse_set("0").is_err());
        assert!(parse_set("1:4294967295").is_err());
        // The limit is for a whole reply, not each of its lines.
        let mut out = Vec::new();
        parse_set_into("1:15000000", &mut out, 0).unwrap();
        assert!(parse_set_into("1:15000000", &mut out, 0).is_err());
        assert!(parse_set_into("1:6000000", &mut Vec::new(), 15_000_000).is_err());
        assert_eq!(
            parse_threads("(2)(3 6 (4 23)(44 7 96))").unwrap(),
            vec![vec![2], vec![3, 6, 4, 23, 44, 7, 96]]
        );
        assert!(parse_threads("(2").is_err());
        assert_eq!(
            esearch_uids(b"* ESEARCH (TAG \"a7\") UID ALL 4:6,10\r\n").unwrap(),
            vec![4, 5, 6, 10]
        );
        assert_eq!(
            partial_uids(b"* ESEARCH (TAG \"a8\") UID COUNT 120 PARTIAL (-1:-3 90,95:96)\r\n")
                .unwrap(),
            (vec![90, 95, 96], Some(120))
        );
        assert_eq!(
            partial_uids(b"* ESEARCH (TAG \"a9\") UID COUNT 0 PARTIAL (-1:-3 NIL)\r\n").unwrap(),
            (vec![], Some(0))
        );
        assert_eq!(
            status_mailboxes(
                b"* STATUS \"Caf&AOk-\" (MESSAGES 3)\r\n* STATUS Work (UIDNEXT 9)\r\n",
                false
            ),
            vec!["Caf&AOk-".to_owned(), "Work".to_owned()]
        );
        assert_eq!(
            status_mailboxes("* STATUS \"Café\" (MESSAGES 3)\r\n".as_bytes(), true),
            vec!["Caf&AOk-".to_owned()]
        );
        assert_eq!(
            status_mailboxes(b"* status {4}\r\nWork (MESSAGES 1)\r\n", false),
            vec!["Work".to_owned()]
        );
        assert_eq!(decode_part(b"aGVsbG8=", "base64").unwrap(), b"hello");
        assert!(decode_part(b"x", "7bit\r\nContent-Type: text/html").is_err());
        // Line breaks only as literals' own, of their stated length.
        assert!(literals_only("TEXT {3+}\r\nabc SUBJECT {2+}\r\nhi"));
        assert!(literals_only("TEXT {5}\r\ncaf\u{e9}"));
        // 8-bit text is a literal: LITERAL+ where it can, else synchronizing.
        let plain = Extensions::default();
        let plus = Extensions {
            literal_plus: true,
            ..Extensions::default()
        };
        assert_eq!(
            search_string("caf\u{e9}", &plain, false).unwrap(),
            "{5}\r\ncaf\u{e9}"
        );
        assert_eq!(
            search_string("caf\u{e9}", &plus, false).unwrap(),
            "{5+}\r\ncaf\u{e9}"
        );
        assert_eq!(
            search_string("caf\u{e9}", &plain, true).unwrap(),
            "\"caf\u{e9}\""
        );
        assert_eq!(
            search_string("a \"b\"", &plain, false).unwrap(),
            "\"a \\\"b\\\"\""
        );
        // Names (ACL identifiers) take the same forms, and are refused,
        // never changed, with a line break or NUL.
        let strings = |ext, utf8| Strings {
            ext,
            utf8,
            literals: None,
        };
        assert_eq!(strings(&plain, false).string("bo").unwrap(), "\"bo\"");
        assert_eq!(
            strings(&plain, false).string("Jos\u{e9}").unwrap(),
            "{5}\r\nJos\u{e9}"
        );
        assert_eq!(
            strings(&plus, false).string("Jos\u{e9}").unwrap(),
            "{5+}\r\nJos\u{e9}"
        );
        assert_eq!(
            strings(&plain, true).string("Jos\u{e9}").unwrap(),
            "\"Jos\u{e9}\""
        );
        for bad in ["bo\r\nA1 LOGOUT", "bo\n", "bo\0"] {
            assert!(strings(&plain, false).string(bad).is_err(), "{bad:?}");
        }
        use super::super::stream::Part;
        let parts = synchronizing_parts("UID SEARCH TEXT {5}\r\ncaf\u{e9} FROM {2+}\r\n\u{e9}");
        assert!(matches!(
            parts.as_slice(),
            [Part::Text("UID SEARCH TEXT "), Part::Literal(l), Part::Text(" FROM {2+}\r\n\u{e9}")]
                if *l == "caf\u{e9}".as_bytes()
        ));
        assert!(matches!(
            synchronizing_parts("UID SEARCH ALL").as_slice(),
            [Part::Text("UID SEARCH ALL")]
        ));
        // A LITERAL+ literal's content is data, even when it looks like a
        // literal's announcement: it isn't split there.
        let tricky = "UID STORE 1 ANNOTATION (\"/comment\" (\"value.priv\" {9+}\r\nab{2}\r\nxy)) X {3}\r\nabc";
        assert!(matches!(
            synchronizing_parts(tricky).as_slice(),
            [Part::Text(t), Part::Literal(b"abc"), Part::Text("")]
                if t.ends_with("{9+}\r\nab{2}\r\nxy)) X ")
        ));
        // Entries: usual ones bare, others quoted, never able to end the
        // list or start a literal.
        assert_eq!(
            entry_string("/private/comment").unwrap(),
            "/private/comment"
        );
        assert_eq!(entry_string("/flags/*").unwrap(), "/flags/*");
        assert_eq!(
            entry_string("/private/x) (y {5}").unwrap(),
            "\"/private/x) (y {5}\""
        );
        assert!(entry_string("/a\r\nb").is_err());
        assert!(entry_string("comment").is_err());
        // Too many digits to add up: not a literal, and no panic.
        let huge = format!("TEXT {{{}}}\r\nab", usize::MAX);
        assert!(matches!(
            synchronizing_parts(&huge).as_slice(),
            [Part::Text(_)]
        ));
        assert!(literals_only("TEXT \"a\""));
        assert!(!literals_only("TEXT {3+}\r\nabc\r\nLOGOUT"));
        assert!(!literals_only("TEXT {9+}\r\nab\r\nLOGOUT"));
        assert!(!literals_only("TEXT x\r\n"));
        assert_eq!(wire_name("Caf&AOk-", true), "Café");
        assert_eq!(cache_name("Café", true), "Caf&AOk-");
    }

    #[test]
    fn seq_match_data_samples_the_newest_closest() {
        use super::seq_match_data;
        assert_eq!(seq_match_data(&[7]), None);
        assert_eq!(
            seq_match_data(&[1, 2, 3, 7]).as_deref(),
            Some("(1,3,4 1,3,7)")
        );
        let uids: Vec<u32> = (1..=1000).map(|n| n * 2).collect();
        let data = seq_match_data(&uids).unwrap();
        let inner = data.trim_matches(['(', ')']);
        let (seqs, known) = inner.split_once(' ').unwrap();
        let seqs: Vec<usize> = seqs.split(',').map(|n| n.parse().unwrap()).collect();
        let known: Vec<u32> = known.split(',').map(|n| n.parse().unwrap()).collect();
        assert!(seqs.len() <= super::MAX_SEQ_MATCH && seqs.len() == known.len());
        assert!(seqs.windows(2).all(|w| w[0] < w[1]));
        assert_eq!(seqs.last(), Some(&1000));
        assert!(seqs.iter().zip(&known).all(|(s, u)| uids[s - 1] == *u));
    }

    #[test]
    fn vanished_lines_are_read_earlier_or_not() {
        let data = b"* VANISHED (EARLIER) 3:5,9\r\n* VANISHED 12\r\n* 1 FETCH (UID 2 FLAGS ())\r\n";
        assert_eq!(super::vanished_in(data).unwrap(), [3, 4, 5, 9, 12]);
        assert!(super::vanished_in(b"* VANISHED (EARLIER) 0:4\r\n").is_err());
        assert!(super::vanished_in(b"* VANISHED 1:4294967295\r\n").is_err());
    }
}
