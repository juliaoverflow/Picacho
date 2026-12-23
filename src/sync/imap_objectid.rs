//! OBJECTID+ (draft-ietf-mailmaint-imap-objectid-bis), for servers that
//! have it without RFC 8474's OBJECTID; those with both work as RFC 8474 has
//! it until OBJECTID+ is turned on, so there it never is.
//!
//! Its ids come bundled, `OBJECTID (EMAILID M1 THREADID T1)`, and are only
//! unique within the account (ACCOUNTID) a mailbox belongs to: a shared
//! folder's may repeat one's own. Replies are rewritten as they arrive into
//! RFC 8474's items, which the rest of Sync reads:
//!
//! - a mailbox of one's own keeps its MAILBOXID; another account's has its
//!   ACCOUNTID put before it;
//! - a message in another account's mailbox loses its EMAILID and THREADID,
//!   so it's never taken for one of one's own (nor its download).
//!
//! SELECT by id (§7.1) isn't used: folders renamed elsewhere are followed
//! from the listing (`Backend::follow_listed_renames`).
use super::imap::{ImapSession, optional_reply};
use anyhow::Result;

/// What rewriting a session's replies needs to know.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct ObjectIds {
    /// The ACCOUNTID of the inbox: one's own account.
    pub(crate) own: String,
    /// The mailbox selected is another account's, or says nothing of whose
    /// it is.
    elsewhere: bool,
}

/// Turns OBJECTID+ on, by asking for the inbox's ids (§2.2); that says
/// which account is one's own. Whether it is on now: not where the server
/// refuses, or names no account.
pub(crate) fn turn_on(session: &mut ImapSession) -> Result<bool> {
    session.object_ids = None;
    let Some(data) = optional_reply(session, "STATUS INBOX (OBJECTID)")? else {
        return Ok(false);
    };
    let own = tokens(&data)
        .next()
        .and_then(|t| value(&t.pairs, "ACCOUNTID").map(str::to_owned));
    session.object_ids = own.map(|own| ObjectIds {
        own,
        elsewhere: false,
    });
    Ok(session.object_ids.is_some())
}

const OBJECTID: &str = "OBJECTID";

/// A bundle of ids in a reply.
struct Bundle {
    start: usize,
    end: usize,
    /// It's a response code (`[OBJECTID (…)]`).
    code: bool,
    pairs: Vec<(String, String)>,
}

fn value<'a>(pairs: &'a [(String, String)], key: &str) -> Option<&'a str> {
    pairs
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(key))
        .map(|(_, v)| v.as_str())
}

pub(super) fn is_id(text: &str) -> bool {
    (1..=255).contains(&text.len())
        && text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}

/// The bundles in `data`, never inside a quoted string or a literal: a
/// message's own text can say anything.
fn tokens(data: &[u8]) -> impl Iterator<Item = Bundle> + '_ {
    let mut at = 0;
    std::iter::from_fn(move || {
        while at < data.len() {
            match data[at] {
                b'"' => at = after_quoted(data, at),
                b'{' => at = after_literal(data, at),
                _ => {
                    let starts = at == 0 || matches!(data[at - 1], b' ' | b'(' | b'[');
                    if starts && let Some(found) = bundle(data, at) {
                        at = found.end;
                        return Some(found);
                    }
                    at += 1;
                }
            }
        }
        None
    })
}

/// Past the quoted string opening at `at`; one that isn't closed on its
/// line was a quote in a server's text.
fn after_quoted(data: &[u8], at: usize) -> usize {
    let mut i = at + 1;
    while i < data.len() {
        match data[i] {
            b'\\' => i += 1,
            b'"' => return i + 1,
            b'\r' | b'\n' => break,
            _ => {}
        }
        i += 1;
    }
    at + 1
}

/// Past the literal announced at `at` (`{12}` and a line end, then twelve
/// bytes).
fn after_literal(data: &[u8], at: usize) -> usize {
    let rest = &data[at + 1..];
    let digits = rest.iter().take_while(|b| b.is_ascii_digit()).count();
    let size = std::str::from_utf8(&rest[..digits])
        .ok()
        .and_then(|n| n.parse::<usize>().ok());
    match (size, rest[digits..].strip_prefix(b"}\r\n")) {
        (Some(size), Some(_)) => (at + 1 + digits + 3).saturating_add(size).min(data.len()),
        _ => at + 1,
    }
}

fn bundle(data: &[u8], at: usize) -> Option<Bundle> {
    let rest = &data[at..];
    rest.get(..OBJECTID.len())
        .filter(|n| n.eq_ignore_ascii_case(OBJECTID.as_bytes()))?;
    let inside = rest[OBJECTID.len()..].strip_prefix(b" (")?;
    let close = memchr::memchr(b')', inside)?;
    let text = std::str::from_utf8(&inside[..close]).ok()?;
    let mut words = text.split_ascii_whitespace();
    let mut pairs = Vec::new();
    while let Some(key) = words.next() {
        let id = words.next()?;
        if is_id(id) {
            pairs.push((key.to_owned(), id.to_owned()));
        }
    }
    Some(Bundle {
        start: at,
        end: at + OBJECTID.len() + 2 + close + 1,
        code: at > 0 && data[at - 1] == b'[',
        pairs,
    })
}

impl ObjectIds {
    /// Whether the mailbox selected may be another account's, whose ids say
    /// nothing about one's own messages.
    pub(crate) fn elsewhere(&self) -> bool {
        self.elsewhere
    }

    /// `response` (one untagged response, whole) with RFC 8474's items for
    /// its bundles.
    pub(super) fn plain(&mut self, response: Vec<u8>) -> Vec<u8> {
        let found: Vec<Bundle> = tokens(&response).collect();
        if found.is_empty() {
            return without_list_item(response);
        }
        let mut out = Vec::with_capacity(response.len());
        let mut at = 0;
        for bundle in found {
            out.extend_from_slice(&response[at..bundle.start]);
            at = bundle.end;
            let account = value(&bundle.pairs, "ACCOUNTID");
            if bundle.code {
                self.elsewhere = account != Some(self.own.as_str());
            }
            let mut items = Vec::new();
            if let Some(id) = value(&bundle.pairs, "MAILBOXID") {
                let id = match account {
                    Some(account) if account != self.own => format!("{account}-{id}"),
                    _ => id.to_owned(),
                };
                if is_id(&id) {
                    items.push(format!("MAILBOXID ({id})"));
                }
            }
            for key in ["EMAILID", "THREADID"] {
                if let Some(id) = value(&bundle.pairs, key).filter(|_| !self.elsewhere) {
                    items.push(format!("{key} ({id})"));
                }
            }
            if items.is_empty() {
                // Nor the space that set it apart.
                if out.last() == Some(&b' ') {
                    out.pop();
                } else if response.get(at) == Some(&b' ') {
                    at += 1;
                }
            }
            out.extend_from_slice(items.join(" ").as_bytes());
        }
        out.extend_from_slice(&response[at..]);
        out
    }
}

/// A LIST the server sends by itself (NOTIFY) without its extended item
/// `("OBJECTID" (…))` (§7.5): the listing asks for ids in its STATUS.
fn without_list_item(response: Vec<u8>) -> Vec<u8> {
    const ITEM: &[u8] = b" (\"OBJECTID\" (";
    let list = response
        .get(..7)
        .is_some_and(|start| start.eq_ignore_ascii_case(b"* LIST "));
    if !list {
        return response;
    }
    let Some(at) = memchr::memmem::find(&response, ITEM) else {
        return response;
    };
    match response[at + ITEM.len()..].strip_suffix(b"))\r\n") {
        Some(ids) if !ids.contains(&b')') => {
            let mut out = response[..at].to_vec();
            out.extend_from_slice(b"\r\n");
            out
        }
        _ => response,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(ids: &mut ObjectIds, line: &str) -> String {
        String::from_utf8(ids.plain(line.as_bytes().to_vec())).unwrap()
    }
    fn mine() -> ObjectIds {
        ObjectIds {
            own: "u1".into(),
            elsewhere: false,
        }
    }

    #[test]
    fn bundles_read_as_rfc_8474_items() {
        let mut ids = mine();
        for (from, to) in [
            (
                "* STATUS foo (MESSAGES 2 OBJECTID (MAILBOXID F2 ACCOUNTID u1))\r\n",
                "* STATUS foo (MESSAGES 2 MAILBOXID (F2))\r\n",
            ),
            (
                "* STATUS Shared (OBJECTID (MAILBOXID F2 ACCOUNTID u2) MESSAGES 2)\r\n",
                "* STATUS Shared (MAILBOXID (u2-F2) MESSAGES 2)\r\n",
            ),
            (
                "* 1 FETCH (UID 4 OBJECTID (EMAILID M6 THREADID T6 FUTURE x))\r\n",
                "* 1 FETCH (UID 4 EMAILID (M6) THREADID (T6))\r\n",
            ),
            (
                "* 1 FETCH (UID 4 objectid (EMAILID M6))\r\n",
                "* 1 FETCH (UID 4 EMAILID (M6))\r\n",
            ),
            (
                "* 1 FETCH (UID 4 OBJECTID () FLAGS ())\r\n",
                "* 1 FETCH (UID 4 FLAGS ())\r\n",
            ),
            (
                "* STATUS foo (OBJECTID () MESSAGES 2)\r\n",
                "* STATUS foo (MESSAGES 2)\r\n",
            ),
            (
                "* LIST () \".\" new (\"OBJECTID\" (MAILBOXID F2 ACCOUNTID u1))\r\n",
                "* LIST () \".\" new\r\n",
            ),
        ] {
            assert_eq!(read(&mut ids, from), to);
        }
        // What a message says isn't a reply's.
        for same in [
            "* 1 FETCH (UID 4 BODY[] {25}\r\n(OBJECTID (EMAILID M666)))\r\n",
            "* 1 FETCH (UID 4 PREVIEW \"\\\" (OBJECTID (EMAILID M666)\")\r\n",
        ] {
            assert_eq!(read(&mut ids, same), same);
        }
        assert_eq!(
            read(
                &mut ids,
                "* 1 FETCH (UID 4 BODY[] {5}\r\n\"{9}x OBJECTID (EMAILID M1))\r\n"
            ),
            "* 1 FETCH (UID 4 BODY[] {5}\r\n\"{9}x EMAILID (M1))\r\n"
        );
    }

    #[test]
    fn messages_of_another_account_have_no_ids() {
        let mut ids = mine();
        let row = "* 1 FETCH (UID 4 OBJECTID (EMAILID M6 THREADID T6))\r\n";
        assert_eq!(
            read(
                &mut ids,
                "* OK [OBJECTID (MAILBOXID F8 ACCOUNTID u2)] Ok\r\n"
            ),
            "* OK [MAILBOXID (u2-F8)] Ok\r\n"
        );
        assert!(ids.elsewhere());
        assert_eq!(read(&mut ids, row), "* 1 FETCH (UID 4)\r\n");
        // Nor where the server doesn't say whose the mailbox is.
        read(&mut ids, "* OK [OBJECTID ()] Ok\r\n");
        assert!(ids.elsewhere());
        read(
            &mut ids,
            "* OK [OBJECTID (MAILBOXID F1 ACCOUNTID u1)] Ok\r\n",
        );
        assert_eq!(
            read(&mut ids, row),
            "* 1 FETCH (UID 4 EMAILID (M6) THREADID (T6))\r\n"
        );
    }
}
