//! Searches and sorts the server keeps current (CONTEXT=SEARCH and
//! CONTEXT=SORT, RFC 5267 §4): `RETURN (ALL UPDATE)` asks for the result
//! and for every later change to it, which the server reports as ADDTO
//! and REMOVEFROM in unsolicited ESEARCH responses tagged with the
//! command's tag, until CANCELUPDATE or the mailbox is closed.
//!
//! Updates may come during any command, which the commands reading
//! typed replies would take for theirs: a context belongs on a connection
//! that sends only its own commands and IDLE (`manage::live_context`),
//! never on a pooled one.
use super::imap::{ImapSession, quote};
use anyhow::{Context as _, Result, bail, ensure};

/// The most results one context keeps: past them, a list is ordered
/// without updates (`MOST_ORDERED` in `manage::extras` is the same).
pub(crate) const MOST_RESULTS: usize = 200_000;
/// The longest tag accepted as a context's correlator: servers' replies
/// carry the command's tag back, and the session's are a few bytes.
const MOST_TAG: usize = 64;
/// The most changes applied one by one to a sorted context at once (each
/// moves the results along): past them, the order is asked for whole.
const MOST_SORTED_CHANGES: usize = 256;

/// What a context keeps: a search's matches in mailbox (UID) order, or a
/// sort's in its order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Context {
    /// The tag of the command that opened it, which its updates carry.
    pub(crate) tag: String,
    /// Sorted (UID SORT), rather than in UID order (UID SEARCH).
    pub(crate) sorted: bool,
    pub(crate) uids: Vec<u32>,
    /// The server said it won't send updates (`[NOUPDATE]`, §4.3.1).
    pub(crate) refused: bool,
}

/// One change to a context's results (RFC 5267 §4.3.3–4.3.4): UIDs added
/// at a 1-based position, or removed from one; 0 is no position.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Change {
    Add { position: u32, uids: Vec<u32> },
    Remove { position: u32, uids: Vec<u32> },
}

/// What applying changes left a context as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Applied {
    /// Nothing for this context.
    Same,
    /// Its results changed, as the server said.
    Changed,
    /// A change couldn't be placed (a position past the end, a sorted
    /// result's position 0, too many results): ask for it whole again.
    Lost,
}

/// Opens a context on the selected mailbox: `UID SEARCH` (or, with `order`,
/// `UID SORT` in that order) with `RETURN (ALL UPDATE)` for `criteria`,
/// whose literals (text not in UTF-8 on the wire) go with `literals`.
/// `charset` is a SORT's charset or a SEARCH's `CHARSET …` prefix (empty
/// for none). At most `MOST_RESULTS` results.
pub(crate) fn open(
    session: &mut ImapSession,
    literals: Option<&super::stream::Literals>,
    order: Option<&str>,
    charset: &str,
    criteria: &str,
) -> Result<Context> {
    ensure!(
        !criteria.trim().is_empty()
            && !criteria.contains('\0')
            && super::imap_ext::literals_only(criteria),
        t!("sync-imap-ext-invalid-imap-search")
    );
    let command = match order {
        Some(order) => {
            ensure!(
                order
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b' '),
                t!("sync-imap-ext-invalid-imap-search")
            );
            format!("UID SORT RETURN (ALL UPDATE) ({order}) {charset} {criteria}")
        }
        None => format!("UID SEARCH RETURN (ALL UPDATE) {charset}{criteria}"),
    };
    let data = super::imap_ext::run_with_literals(session, literals, &command)?;
    opened(&data, order.is_some())
}

/// A context from its opening command's reply.
fn opened(data: &[u8], sorted: bool) -> Result<Context> {
    let text = String::from_utf8_lossy(data);
    let mut found: Option<Context> = None;
    for line in text.lines() {
        let Some(reply) = esearch(line)? else {
            continue;
        };
        let Some(tag) = reply.tag else {
            continue;
        };
        let mut uids = Vec::new();
        if let Some(all) = reply.all {
            ordered_set_into(all, &mut uids, MOST_RESULTS)?;
        }
        if !sorted {
            uids.sort_unstable();
            uids.dedup();
        }
        found = Some(Context {
            tag,
            sorted,
            uids,
            refused: false,
        });
    }
    let mut context = found.context(t!("sync-imap-context-no-result"))?;
    // §4.3.1: `* NO [NOUPDATE "tag"]` keeps the result, without updates.
    context.refused = text.lines().any(|line| {
        let upper = line.to_ascii_uppercase();
        upper.starts_with("* NO [NOUPDATE") && line.contains(&format!("\"{}\"", context.tag))
    });
    Ok(context)
}

/// Ends the updates of the context opened by `tag` (CANCELUPDATE, §4.3.5).
pub(crate) fn cancel(session: &mut ImapSession, tag: &str) -> Result<()> {
    ensure!(valid_tag(tag), t!("sync-imap-ext-invalid-imap-search"));
    session.run_command_and_check_ok(format!("CANCELUPDATE {}", quote(tag)?))?;
    Ok(())
}

/// The changes to the context opened by `tag` among what a server sent
/// (`heard`: an IDLE's lines, or a command's reply), in order.
pub(crate) fn changes(heard: &[u8], tag: &str) -> Result<Vec<Change>> {
    let text = String::from_utf8_lossy(heard);
    let mut out = Vec::new();
    let mut count = 0usize;
    for line in text.lines() {
        let Some(reply) = esearch(line)? else {
            continue;
        };
        if reply.tag.as_deref() != Some(tag) {
            continue;
        }
        for (add, list) in reply.updates {
            let words: Vec<&str> = list.split_ascii_whitespace().collect();
            ensure!(
                words.len().is_multiple_of(2) && !words.is_empty(),
                t!("sync-imap-context-invalid-update")
            );
            for pair in words.chunks(2) {
                let position: u32 = pair[0]
                    .parse()
                    .ok()
                    .context(t!("sync-imap-context-invalid-update"))?;
                let mut uids = Vec::new();
                ordered_set_into(pair[1], &mut uids, MOST_RESULTS.saturating_sub(count))?;
                count += uids.len();
                out.push(if add {
                    Change::Add { position, uids }
                } else {
                    Change::Remove { position, uids }
                });
            }
        }
    }
    Ok(out)
}

impl Context {
    /// Applies `changes` (in order, as §4.3.2 asks).
    pub(crate) fn apply(&mut self, changes: &[Change]) -> Applied {
        if changes.is_empty() {
            return Applied::Same;
        }
        if !self.sorted {
            return self.apply_to_set(changes);
        }
        if changes.len() > MOST_SORTED_CHANGES {
            return Applied::Lost;
        }
        let mut applied = Applied::Same;
        for change in changes {
            match change {
                Change::Add { position, uids } => {
                    let fresh: std::collections::HashSet<u32> = uids.iter().copied().collect();
                    self.uids.retain(|u| !fresh.contains(u));
                    if self.uids.len() + uids.len() > MOST_RESULTS {
                        return Applied::Lost;
                    }
                    // §4.3.3: no position is only for searches.
                    let Some(at) = (*position as usize).checked_sub(1) else {
                        return Applied::Lost;
                    };
                    if at > self.uids.len() {
                        return Applied::Lost;
                    }
                    self.uids.splice(at..at, uids.iter().copied());
                }
                Change::Remove { uids, .. } => {
                    // Wherever they are: a position that doesn't match is
                    // no reason to lose the rest.
                    let gone: std::collections::HashSet<u32> = uids.iter().copied().collect();
                    self.uids.retain(|u| !gone.contains(u));
                }
            }
            applied = Applied::Changed;
        }
        applied
    }
}

impl Context {
    /// A search's changes: its results are a set kept in UID order, so
    /// they're applied to a set and put in order once, however many came.
    fn apply_to_set(&mut self, changes: &[Change]) -> Applied {
        let mut set: std::collections::HashSet<u32> = self.uids.iter().copied().collect();
        for change in changes {
            match change {
                Change::Add { uids, .. } => set.extend(uids.iter().copied()),
                Change::Remove { uids, .. } => {
                    for uid in uids {
                        set.remove(uid);
                    }
                }
            }
            if set.len() > MOST_RESULTS {
                return Applied::Lost;
            }
        }
        let mut uids: Vec<u32> = set.into_iter().collect();
        uids.sort_unstable();
        self.uids = uids;
        Applied::Changed
    }
}

/// An ESEARCH response's parts this module reads.
#[derive(Debug, Default, PartialEq, Eq)]
struct Esearch<'a> {
    tag: Option<String>,
    all: Option<&'a str>,
    /// ADDTO (true) and REMOVEFROM (false) lists, in order, without their
    /// parentheses.
    updates: Vec<(bool, &'a str)>,
}

/// `line` as an untagged ESEARCH response, if it is one.
fn esearch(line: &str) -> Result<Option<Esearch<'_>>> {
    let line = line.trim_end();
    let Some(rest) = line
        .get(..9)
        .filter(|p| p.eq_ignore_ascii_case("* ESEARCH"))
        .map(|_| &line[9..])
        .filter(|r| r.is_empty() || r.starts_with(' '))
    else {
        return Ok(None);
    };
    let rest = rest.trim_start();
    let mut out = Esearch::default();
    let mut items = top_level(rest)?.into_iter().peekable();
    // The search correlator: `(TAG "a1")`.
    if let Some(first) = items.peek()
        && let Some(inner) = first.strip_prefix('(').and_then(|f| f.strip_suffix(')'))
    {
        let inner = inner.trim();
        if inner
            .get(..4)
            .is_some_and(|w| w.eq_ignore_ascii_case("TAG "))
        {
            let tag = inner[4..].trim().trim_matches('"');
            if valid_tag(tag) {
                out.tag = Some(tag.to_owned());
            }
        }
        items.next();
    }
    if items.peek().is_some_and(|w| w.eq_ignore_ascii_case("UID")) {
        items.next();
    }
    while let Some(name) = items.next() {
        let Some(value) = items.next() else {
            break;
        };
        if name.eq_ignore_ascii_case("ALL") {
            out.all = Some(value);
        } else if name.eq_ignore_ascii_case("ADDTO") || name.eq_ignore_ascii_case("REMOVEFROM") {
            let list = value
                .strip_prefix('(')
                .and_then(|v| v.strip_suffix(')'))
                .context(t!("sync-imap-context-invalid-update"))?;
            out.updates.push((name.eq_ignore_ascii_case("ADDTO"), list));
        }
    }
    Ok(Some(out))
}

/// `text`'s top-level items: words, quoted strings, and parenthesized
/// lists whole.
fn top_level(text: &str) -> Result<Vec<&str>> {
    let mut out = Vec::new();
    let bytes = text.as_bytes();
    let mut at = 0;
    while at < bytes.len() {
        match bytes[at] {
            b' ' => at += 1,
            b'(' => {
                let start = at;
                let mut depth = 0usize;
                let mut quoted = false;
                while at < bytes.len() {
                    match bytes[at] {
                        b'"' => quoted = !quoted,
                        b'\\' if quoted => at += 1,
                        b'(' if !quoted => depth += 1,
                        b')' if !quoted => {
                            depth -= 1;
                            if depth == 0 {
                                break;
                            }
                        }
                        _ => {}
                    }
                    at += 1;
                }
                ensure!(at < bytes.len(), t!("sync-imap-context-invalid-update"));
                at += 1;
                out.push(&text[start..at]);
            }
            _ => {
                let start = at;
                while at < bytes.len() && bytes[at] != b' ' {
                    at += 1;
                }
                out.push(&text[start..at]);
            }
        }
    }
    Ok(out)
}

/// The UIDs of a set in the order written, each range ascending whichever
/// way it's written (RFC 5267 §3.2), added to `out` which may then hold at
/// most `most`.
fn ordered_set_into(set: &str, out: &mut Vec<u32>, most: usize) -> Result<()> {
    let start = out.len();
    for part in set.split(',') {
        let (a, b) = match part.split_once(':') {
            Some((a, b)) => (a, b),
            None => (part, part),
        };
        let parse = |n: &str| -> Result<u32> {
            n.parse::<u32>()
                .ok()
                .filter(|n| *n > 0)
                .context(t!("sync-imap-context-invalid-update"))
        };
        let (a, b) = (parse(a)?, parse(b)?);
        let (lo, hi) = (a.min(b), a.max(b));
        if (out.len() - start) as u64 + u64::from(hi - lo) + 1 > most as u64 {
            bail!(t!("sync-imap-ext-the-servers-search-result-is-too"));
        }
        out.extend(lo..=hi);
    }
    Ok(())
}

/// A tag fit to send back quoted: the session's are numbers and letters
/// joined by dots, and nothing a server sends is taken unless it looks so.
fn valid_tag(tag: &str) -> bool {
    !tag.is_empty()
        && tag.len() <= MOST_TAG
        && tag
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_context_opens_with_its_tag_and_ordered_result() {
        let sorted = opened(
            b"* ESEARCH (TAG \"a7\") UID ALL 23765,23764,23763,23761,1:3\r\na7 OK done\r\n",
            true,
        )
        .unwrap();
        assert_eq!(sorted.tag, "a7");
        assert_eq!(sorted.uids, [23765, 23764, 23763, 23761, 1, 2, 3]);
        assert!(!sorted.refused);
        // A search's result is in UID order, whatever the server wrote.
        let searched = opened(b"* ESEARCH (TAG \"a8\") UID ALL 9,4:5\r\n", false).unwrap();
        assert_eq!(searched.uids, [4, 5, 9]);
        // Nothing matched: no ALL.
        assert!(
            opened(b"* ESEARCH (TAG \"a9\") UID\r\n", true)
                .unwrap()
                .uids
                .is_empty()
        );
        // §4.3.1: the result without updates.
        let refused = opened(
            b"* ESEARCH (TAG \"b2\") UID ALL 4\r\n* NO [NOUPDATE \"b2\"] Too many contexts\r\nb2 OK\r\n",
            true,
        )
        .unwrap();
        assert!(refused.refused);
        // No ESEARCH at all, or a tag that couldn't be sent back.
        assert!(opened(b"a1 OK done\r\n", true).is_err());
        assert!(opened(b"* ESEARCH (TAG \"a\\\" x\") UID ALL 1\r\n", true).is_err());
    }

    #[test]
    fn updates_are_read_for_their_own_context() {
        let heard = b"+ idling\r\n* 23762 FETCH (FLAGS (\\Deleted \\Seen))\r\n* ESEARCH (TAG \"B01\") UID ADDTO (0 32768:32769)\r\n* ESEARCH (TAG \"C01\") UID ADDTO (1 2733 1 2731:2732) REMOVEFROM (0 5)\r\n* ESEARCH (TAG \"B01\") UID REMOVEFROM (0 32768)\r\n";
        assert_eq!(
            changes(heard, "B01").unwrap(),
            [
                Change::Add {
                    position: 0,
                    uids: vec![32768, 32769]
                },
                Change::Remove {
                    position: 0,
                    uids: vec![32768]
                },
            ]
        );
        assert_eq!(
            changes(heard, "C01").unwrap(),
            [
                Change::Add {
                    position: 1,
                    uids: vec![2733]
                },
                Change::Add {
                    position: 1,
                    uids: vec![2731, 2732]
                },
                Change::Remove {
                    position: 0,
                    uids: vec![5]
                },
            ]
        );
        assert!(changes(heard, "Z9").unwrap().is_empty());
        // Malformed lists are refused, not guessed at.
        assert!(changes(b"* ESEARCH (TAG \"B01\") UID ADDTO (0)\r\n", "B01").is_err());
        assert!(changes(b"* ESEARCH (TAG \"B01\") UID ADDTO (x 4)\r\n", "B01").is_err());
        assert!(changes(b"* ESEARCH (TAG \"B01\") UID ADDTO (0 0)\r\n", "B01").is_err());
        assert!(changes(b"* ESEARCH (TAG \"B01\") UID ADDTO (0 4\r\n", "B01").is_err());
        // A huge range is refused before anything is made of it.
        assert!(
            changes(
                b"* ESEARCH (TAG \"B01\") UID ADDTO (0 1:4294967295)\r\n",
                "B01"
            )
            .is_err()
        );
    }

    #[test]
    fn rfc_examples_give_their_results() {
        // §4.3.3: three ways of saying the same thing.
        for heard in [
            &b"* ESEARCH (TAG \"C01\") UID ADDTO (1 2733 1 2732 1 2731)\r\n"[..],
            b"* ESEARCH (TAG \"C01\") UID ADDTO (1 2733) ADDTO (1 2731:2732)\r\n",
            b"* ESEARCH (TAG \"C01\") UID ADDTO (1 2731:2733)\r\n",
        ] {
            let mut c = Context {
                tag: "C01".into(),
                sorted: true,
                uids: vec![2734, 2735],
                refused: false,
            };
            let applied = c.apply(&changes(heard, "C01").unwrap());
            assert_eq!(applied, Applied::Changed);
            assert_eq!(c.uids, [2731, 2732, 2733, 2734, 2735]);
        }
    }

    #[test]
    fn changes_keep_a_sort_in_its_order() {
        let mut c = Context {
            tag: "a1".into(),
            sorted: true,
            uids: vec![9, 4, 7],
            refused: false,
        };
        // A message placed second, one moved (re-added elsewhere), one gone.
        assert_eq!(
            c.apply(&[
                Change::Add {
                    position: 2,
                    uids: vec![12]
                },
                Change::Add {
                    position: 1,
                    uids: vec![7]
                },
                Change::Remove {
                    position: 4,
                    uids: vec![4]
                },
            ]),
            Applied::Changed
        );
        assert_eq!(c.uids, [7, 9, 12]);
        assert_eq!(c.apply(&[]), Applied::Same);
        // A sorted result can't place a message without a position, nor
        // past its end.
        assert_eq!(
            c.apply(&[Change::Add {
                position: 0,
                uids: vec![3]
            }]),
            Applied::Lost
        );
        let mut c = Context {
            tag: "a1".into(),
            sorted: true,
            uids: vec![1],
            refused: false,
        };
        assert_eq!(
            c.apply(&[Change::Add {
                position: 3,
                uids: vec![3]
            }]),
            Applied::Lost
        );
        // Too many changes one by one: asked for whole instead.
        let mut c = Context {
            tag: "a1".into(),
            sorted: true,
            uids: vec![1],
            refused: false,
        };
        let many: Vec<Change> = (2..300)
            .map(|uid| Change::Add {
                position: 1,
                uids: vec![uid],
            })
            .collect();
        assert_eq!(c.apply(&many), Applied::Lost);
        // A search keeps UID order.
        let mut s = Context {
            tag: "a2".into(),
            sorted: false,
            uids: vec![2, 8],
            refused: false,
        };
        s.apply(&[
            Change::Add {
                position: 0,
                uids: vec![5, 1],
            },
            Change::Add {
                position: 1,
                uids: vec![9],
            },
        ]);
        assert_eq!(s.uids, [1, 2, 5, 8, 9]);
    }

    #[test]
    fn items_are_split_at_the_top_level() {
        assert_eq!(
            top_level("(TAG \"a (b\") UID ADDTO (1 2 3 4) COUNT 5").unwrap(),
            ["(TAG \"a (b\")", "UID", "ADDTO", "(1 2 3 4)", "COUNT", "5"]
        );
        assert!(top_level("(TAG \"x\"").is_err());
        assert!(valid_tag("A0042"));
        assert!(!valid_tag("a\"b"));
        assert!(!valid_tag(""));
        assert!(!valid_tag(&"a".repeat(65)));
    }
}
