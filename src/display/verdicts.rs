//! The list's row pass: everything the list decides about a message that
//! needs more of it than its `ListEntry` holds, worked out from each row
//! once and kept as a `Verdict` per row. The rest of filtering, sorting and
//! grouping reads only entries and verdicts, so it needs no rows.
//!
//! What a verdict says depends on the pass's inputs (the search, the inbox
//! tabs' sorter, the Screener, the aliases shown…), not on toggles the list
//! decides from entries alone (Unread, Starred, the open tab, the lens).
use crate::manage::categories::{Categorizing, Category, Known, Sorter};
use crate::manage::inbox_control::InboxControl;
use crate::manage::model::Mail;
use crate::manage::search::{Search, TextHits};
use std::collections::HashSet;
use std::sync::Arc;

/// What the row pass found of one row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Verdict {
    bits: u8,
    /// The inbox tab it shows under, where the list is sorted into tabs or
    /// searched by category (`Primary` otherwise).
    pub(super) tab: Category,
    /// Its place in the list's order by a name or subject (`Rank`), where
    /// sorted by one.
    pub(super) rank: u32,
    /// The row pass it was worked out by (`RowPass::epoch`); 0 for none.
    pub(super) epoch: u32,
    /// The search its search part (`QUERY`) was worked out for
    /// (`RowPass::query_epoch`): a search typed changes that part alone.
    pub(super) query_epoch: u32,
}

/// The bits the search typed and the Quick Filter bar's text decide.
const QUERY: u8 = MATCHED | QUICK_TEXT;

/// The search typed (or the server's results for it) matches it.
const MATCHED: u8 = 1;
/// The Quick Filter bar's text matches it (or none is typed).
const QUICK_TEXT: u8 = 1 << 1;
/// In the open virtual folder's folders (or none is open).
const WITHIN: u8 = 1 << 2;
/// Waited on (Waiting For), or Waiting For isn't open.
const WAITED: u8 = 1 << 3;
/// The aliases shown let it in (`fwd::Scope::admits`).
const ADMITTED: u8 = 1 << 4;
/// It waits in the Screener.
const SCREENED: u8 = 1 << 5;
/// From a VIP.
const VIP: u8 = 1 << 6;

impl Default for Verdict {
    fn default() -> Self {
        Self {
            bits: MATCHED | QUICK_TEXT | WITHIN | WAITED | ADMITTED,
            tab: Category::Primary,
            rank: Rank::NONE,
            epoch: 0,
            query_epoch: 0,
        }
    }
}

impl Verdict {
    /// Pass `epoch`'s verdict of a row it couldn't read: nothing matches.
    pub(super) fn nothing(epoch: u32, query_epoch: u32) -> Self {
        Self {
            bits: 0,
            epoch,
            query_epoch,
            ..Self::default()
        }
    }
    /// This verdict with its search part to be worked out again.
    pub(super) fn query_stale(self) -> Self {
        Self {
            query_epoch: 0,
            ..self
        }
    }
    /// This verdict with its search part (`QUERY` bits of `bits`) worked
    /// out again, for search `query_epoch`.
    pub(super) fn with_query(self, bits: u8, query_epoch: u32) -> Self {
        Self {
            bits: (self.bits & !QUERY) | (bits & QUERY),
            query_epoch,
            ..self
        }
    }
    fn has(self, bit: u8) -> bool {
        self.bits & bit != 0
    }
    pub(super) fn matched(self) -> bool {
        self.has(MATCHED)
    }
    pub(super) fn quick_text(self) -> bool {
        self.has(QUICK_TEXT)
    }
    pub(super) fn within(self) -> bool {
        self.has(WITHIN)
    }
    pub(super) fn waited(self) -> bool {
        self.has(WAITED)
    }
    pub(super) fn admitted(self) -> bool {
        self.has(ADMITTED)
    }
    pub(super) fn screened(self) -> bool {
        self.has(SCREENED)
    }
    pub(super) fn vip(self) -> bool {
        self.has(VIP)
    }
}

/// Places in an order by text (`Verdict::rank`).
pub(super) struct Rank;
impl Rank {
    /// Nothing to sort by (no name or subject, or a placeholder): last.
    pub(super) const NONE: u32 = u32::MAX;
}

/// What the Screener is decided by.
pub(super) struct Screening<'a> {
    pub(super) control: &'a InboxControl,
    pub(super) known: &'a Known,
    pub(super) sorted: &'a Categorizing,
}

/// The row pass's inputs: each `None` where the list doesn't ask for it.
pub(super) struct RowPass<'a> {
    pub(super) search: &'a Search,
    /// The server's results for the search, where it searched.
    pub(super) server: Option<&'a HashSet<String>>,
    /// Messages whose downloaded text matched the search (the local index).
    pub(super) body: Option<&'a TextHits>,
    /// The Quick Filter bar's text, where some is typed.
    pub(super) quick: Option<(
        &'a super::quick_filter::Criteria,
        super::quick_filter::Lookup<'a>,
    )>,
    pub(super) within: Option<&'a super::organize::SavedOpen>,
    pub(super) waited: Option<&'a HashSet<(String, String)>>,
    pub(super) scope: &'a crate::manage::forwarding::Scope,
    /// Where the list is sorted into tabs or searched by category.
    pub(super) sorter: Option<&'a Sorter>,
    pub(super) screening: Option<Screening<'a>>,
    /// Whose senders are VIPs, where that matters.
    pub(super) vips: Option<&'a InboxControl>,
    /// The list's order by text, where it's sorted by a name or subject.
    pub(super) ranked: Option<super::list_sort::SortField>,
    /// Which pass this is: verdicts of another are worked out again.
    pub(super) epoch: u32,
    /// Which search this is (`Verdict::query_epoch`).
    pub(super) query_epoch: u32,
}

impl RowPass<'_> {
    /// What the search and the Quick Filter bar's text make of `m`: its
    /// `QUERY` bits.
    fn query_bits(&self, m: &Mail) -> u8 {
        let mut bits = 0;
        if match self.server {
            // Found by the server's search, in its own syntax; what it
            // can't tell (code mail, package updates) told here.
            Some(ids) => ids.contains(&m.id) && self.search.matches_kinds(m),
            // Words found in its text (or by a server, for mail not
            // downloaded) by the local index: the operators decide.
            None => self.search.matches_with_text(m, self.body),
        } {
            bits |= MATCHED;
        }
        if self
            .quick
            .as_ref()
            .is_none_or(|(quick, look)| quick.text_keeps(m, look))
        {
            bits |= QUICK_TEXT;
        }
        bits
    }
    /// `m`'s verdict, its rank left to `run`.
    fn judge(&self, m: &Mail) -> Verdict {
        let mut bits = self.query_bits(m);
        let mut set = |on: bool, bit: u8| {
            if on {
                bits |= bit;
            }
        };
        set(
            self.within.is_none_or(|w| !m.pending && w.admits(m)),
            WITHIN,
        );
        set(
            self.waited.is_none_or(|w| {
                !m.pending && w.contains(&(m.account.to_string(), m.message_id.trim().to_owned()))
            }),
            WAITED,
        );
        set(self.scope.admits(m), ADMITTED);
        set(
            self.screening
                .as_ref()
                .is_some_and(|s| !m.pending && s.control.screens(m, s.known, s.sorted)),
            SCREENED,
        );
        set(self.vips.is_some_and(|c| c.is_vip(&m.from)), VIP);
        let tab = match self.sorter {
            Some(sorter) if !m.pending => sorter.tab_known(m),
            _ => Category::Primary,
        };
        Verdict {
            bits,
            tab,
            rank: Rank::NONE,
            epoch: self.epoch,
            query_epoch: self.query_epoch,
        }
    }
    /// Every row's search part (`query_bits`), in their order.
    pub(super) fn run_query(&self, rows: &[impl crate::manage::model::Listing]) -> Vec<u8>
    where
        Self: Sync,
    {
        map_rows(rows, |m| self.query_bits(m))
    }

    /// Every row's verdict, in their order.
    pub(super) fn run(&self, rows: &[impl crate::manage::model::Listing]) -> Vec<Verdict>
    where
        Self: Sync,
    {
        let mut verdicts = map_rows(rows, |m| self.judge(m));
        if let Some(field) = self.ranked {
            for (v, rank) in verdicts
                .iter_mut()
                .zip(super::list_sort::text_ranks(field, rows))
            {
                v.rank = rank;
            }
        }
        verdicts
    }
}

/// `f` of each of `rows`, in order. Long lists are worked through on
/// several threads: matching text is what costs.
pub(super) fn map_rows<T: Sync, R: Send>(rows: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    const PART: usize = 4096;
    let threads = crate::sys::thread::available_parallelism().map_or(1, |n| n.get().min(8));
    if threads < 2 || rows.len() < 2 * PART {
        return rows.iter().map(&f).collect();
    }
    let size = rows.len().div_ceil(threads).max(PART);
    let f = &f;
    crate::sys::thread::scope(|scope| {
        let parts: Vec<_> = rows
            .chunks(size)
            .map(|part| scope.spawn(move || part.iter().map(f).collect::<Vec<R>>()))
            .collect();
        let mut all = Vec::with_capacity(rows.len());
        for part in parts {
            match part.join() {
                Ok(part) => all.extend(part),
                Err(panic) => std::panic::resume_unwind(panic),
            }
        }
        all
    })
}

/// What a row pass is worked out from, owned, so that it can run off the
/// window's thread: a pass's verdicts stand while these stay the same
/// (`MailApp::apply_filter` compares them, and judges again what was
/// judged by others).
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct PassInputs {
    pub(super) query: String,
    pub(super) kinds: Option<Arc<crate::manage::mail_kinds::Kinds>>,
    /// The accounts `account:` picks among: (id, email, name, nickname).
    pub(super) accounts: Vec<[String; 4]>,
    pub(super) server: Option<HashSet<String>>,
    pub(super) body: Option<Arc<TextHits>>,
    /// The Quick Filter bar's criteria and the messages whose text has its
    /// words (Body scope), where it filters.
    pub(super) quick: Option<(super::quick_filter::Criteria, Option<Arc<HashSet<String>>>)>,
    pub(super) within: Option<super::organize::SavedOpen>,
    pub(super) waited: Option<HashSet<(String, String)>>,
    pub(super) scope: crate::manage::forwarding::Scope,
    /// The inbox tabs' sorter's generation (`Sorting::generation`), where
    /// it decides anything: tabs, or the Screener.
    pub(super) sorter: Option<u64>,
    /// Whether rows are sorted into tabs.
    pub(super) tabs: bool,
    /// The inbox's controls, where the Screener or VIPs decide anything.
    pub(super) control: Option<InboxControl>,
    pub(super) screening: bool,
    pub(super) vips: bool,
    pub(super) ranked: Option<super::list_sort::SortField>,
}

impl PassInputs {
    /// The search, with `sorter` for `category:`.
    pub(super) fn search(&self, sorter: Option<Arc<Sorter>>) -> Search {
        let accounts: Vec<crate::manage::model::Account> = self
            .accounts
            .iter()
            .map(
                |[id, email, name, nickname]| crate::manage::model::Account {
                    id: id.clone(),
                    email: email.clone(),
                    name: name.clone(),
                    nickname: nickname.clone(),
                    ..crate::manage::model::Account::new(crate::manage::model::Provider::Imap)
                },
            )
            .collect();
        Search::parse(&self.query)
            .with_kinds(self.kinds.clone())
            .with_accounts(&accounts)
            .with_sorter(sorter.filter(|_| self.tabs))
    }
    /// Whether `other` asks the same of the search part of verdicts (the
    /// search typed, what was found for it, the Quick Filter bar's text).
    pub(super) fn same_query(&self, other: &Self) -> bool {
        self.query == other.query
            && self.kinds == other.kinds
            && self.accounts == other.accounts
            && self.server == other.server
            && self.body == other.body
            && self.quick == other.quick
    }
    /// Whether `other` asks the same of the rest of verdicts.
    pub(super) fn same_rest(&self, other: &Self) -> bool {
        self.within == other.within
            && self.waited == other.waited
            && self.scope == other.scope
            && self.sorter == other.sorter
            && self.tabs == other.tabs
            && self.control == other.control
            && self.screening == other.screening
            && self.vips == other.vips
            && self.ranked == other.ranked
    }
    /// Whether a row may pass the search part, by its id and stored JSON,
    /// before it's parsed: what can't is passed over unread. Conservative:
    /// a row passes unless the search (or the Quick Filter bar's text)
    /// can't hold without text that is nowhere in its JSON
    /// (`Search::may_match_json`: words, `from:`, `subject:`…) and nothing
    /// was found for it (`TextHits::mentions`); with a server's results,
    /// only those. `search` is `search(..)`.
    pub(super) fn may_match(
        &self,
        search: &Search,
        words: &QueryWords,
        id: &str,
        data: &str,
    ) -> bool {
        let found = match &self.server {
            Some(ids) => ids.contains(id),
            None => {
                self.body.as_ref().is_some_and(|h| h.mentions(id)) || search.may_match_json(data)
            }
        };
        found
            && self.quick.as_ref().is_none_or(|(_, body)| {
                body.as_ref().is_some_and(|ids| ids.contains(id))
                    || words
                        .quick
                        .iter()
                        .all(|w| crate::manage::search::holds_text(data, w))
            })
    }
    /// The search part of a row not held, where what the list keeps of it
    /// (`entry`, as a `Mail` holding only that: `ListEntry::probe`) decides
    /// it: the search is decided by its marks, date, folder… alone
    /// (`Search::matches_listed`), and passes where the Quick Filter bar
    /// has no text, or fails. `None` where its row must be read: a
    /// server's results decide, or its words do.
    pub(super) fn query_of_listed(&self, search: &Search, entry: &Mail) -> Option<u8> {
        if self.server.is_some() {
            return None;
        }
        match search.matches_listed(entry)? {
            false => Some(0),
            true if self.quick.is_none() => Some(QUERY),
            true => None,
        }
    }
    /// The words `may_match` looks for: the Quick Filter bar's.
    pub(super) fn words(&self) -> QueryWords {
        let plain = |w: &String| !w.chars().any(|c| matches!(c, '"' | '\\') || c.is_control());
        QueryWords {
            quick: self
                .quick
                .as_ref()
                .map(|(criteria, _)| {
                    criteria
                        .words()
                        .iter()
                        .filter(|w| plain(w))
                        .cloned()
                        .collect()
                })
                .unwrap_or_default(),
        }
    }
    /// Every row of `rows`' search part (`Verdict::with_query`).
    pub(super) fn judge_query(
        &self,
        search: &Search,
        rows: &[impl crate::manage::model::Listing],
    ) -> Vec<u8> {
        self.pass(search, None, 0, 0).run_query(rows)
    }
    /// One row's verdict (`judge`), unranked: a list made ready a row at a
    /// time ranks them once all are read.
    pub(super) fn judge_one(
        &self,
        search: &Search,
        sorter: Option<&Sorter>,
        m: &Mail,
        epoch: u32,
        query_epoch: u32,
    ) -> Verdict {
        self.pass(search, sorter, epoch, query_epoch).judge(m)
    }
    /// Every row of `rows`' verdict, as pass `epoch` and search
    /// `query_epoch`, `search` being `search(sorter)`.
    pub(super) fn judge(
        &self,
        search: &Search,
        sorter: Option<&Sorter>,
        rows: &[impl crate::manage::model::Listing],
        epoch: u32,
        query_epoch: u32,
    ) -> Vec<Verdict> {
        self.pass(search, sorter, epoch, query_epoch).run(rows)
    }
    fn pass<'a>(
        &'a self,
        search: &'a Search,
        sorter: Option<&'a Sorter>,
        epoch: u32,
        query_epoch: u32,
    ) -> RowPass<'a> {
        let control = self.control.as_ref();
        RowPass {
            search,
            server: self.server.as_ref(),
            body: self.body.as_deref(),
            quick: self.quick.as_ref().map(|(criteria, body)| {
                (
                    criteria,
                    super::quick_filter::Lookup {
                        open: None,
                        contacts: None,
                        body: body.as_deref(),
                    },
                )
            }),
            within: self.within.as_ref(),
            waited: self.waited.as_ref(),
            scope: &self.scope,
            sorter: sorter.filter(|_| self.tabs),
            screening: match (control, sorter) {
                (Some(control), Some(sorter)) if self.screening => Some(Screening {
                    control,
                    known: &sorter.known,
                    sorted: &sorter.prefs,
                }),
                _ => None,
            },
            vips: control.filter(|_| self.vips),
            ranked: self.ranked,
            epoch,
            query_epoch,
        }
    }
}

/// The words the Quick Filter bar's text needs (`PassInputs::words`),
/// lowercase.
pub(super) struct QueryWords {
    quick: Vec<String>,
}

/// The row pass's state: the inputs its verdicts stand for, and the pass
/// working them out off the window's thread, where one is.
#[derive(Debug, Default)]
pub(super) struct Passes {
    pub(super) inputs: Option<PassInputs>,
    /// Bumped whenever the inputs change: verdicts of another are stale.
    pub(super) epoch: u32,
    /// Bumped whenever the search part's inputs change (and with `epoch`).
    pub(super) query_epoch: u32,
    /// Rows await a pass that can only run off the window's thread (their
    /// rows aren't all held).
    pub(super) wanted: bool,
    pub(super) running: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;

    /// A search passes over rows whose stored JSON can't match, unless
    /// something was found for them; the rest are read.
    #[test]
    fn rows_that_cannot_match_are_passed_over() {
        let inputs = PassInputs {
            query: "invoice march".into(),
            ..PassInputs::default()
        };
        let search = inputs.search(None);
        let words = inputs.words();
        let json = |subject: &str| format!("{{\"subject\":\"{subject}\"}}");
        let may =
            |i: &PassInputs, id: &str, data: &str| i.may_match(&i.search(None), &words, id, data);
        assert!(inputs.may_match(&search, &words, "a", &json("Your INVOICE for March")));
        assert!(!inputs.may_match(&search, &words, "b", &json("Your invoice")));
        // Found by a server: only what it found.
        let found = PassInputs {
            server: Some(HashSet::from(["b".to_owned()])),
            ..inputs.clone()
        };
        assert!(may(&found, "b", &json("nothing")));
        assert!(!may(&found, "a", &json("Your invoice for March")));
        // A search of no words passes everything.
        let none = PassInputs::default();
        assert!(may(&none, "c", &json("anything")));
        // Operators that look for text: what's nowhere in the JSON can't
        // match, and what's excluded can't be ruled out by its absence.
        let from = PassInputs {
            query: "from:alice is:unread".into(),
            ..PassInputs::default()
        };
        assert!(may(&from, "d", "{\"from\":\"Alice <a@x.org>\"}"));
        assert!(!may(&from, "e", "{\"from\":\"Bob <b@x.org>\"}"));
        let either = PassInputs {
            query: "from:alice OR subject:report".into(),
            ..PassInputs::default()
        };
        assert!(may(&either, "f", &json("The report")));
        assert!(!may(&either, "g", &json("Nothing here")));
        let not = PassInputs {
            query: "-from:alice".into(),
            ..PassInputs::default()
        };
        assert!(may(&not, "h", "{\"from\":\"Bob <b@x.org>\"}"));
        assert!(may(&not, "i", "{\"from\":\"Alice <a@x.org>\"}"));
        // Operators decided by flags aren't looked for in the JSON.
        let flags = PassInputs {
            query: "is:unread has:attachment".into(),
            ..PassInputs::default()
        };
        assert!(may(&flags, "j", &json("anything")));
    }

    /// A search decided by what the list keeps of every message (marks,
    /// folder, date…) is worked out without its row; one with words, or
    /// with a server's results, isn't.
    #[test]
    fn searches_of_marks_need_no_rows() {
        use crate::manage::model::{Folder, Mail};
        let unread = Mail {
            unread: true,
            folder: Folder::Inbox,
            ..Mail::default()
        };
        let read = Mail {
            unread: false,
            ..unread.clone()
        };
        let of = |query: &str| PassInputs {
            query: query.into(),
            ..PassInputs::default()
        };
        let decide = |i: &PassInputs, m: &Mail| i.query_of_listed(&i.search(None), m);
        let marks = of("is:unread folder:inbox");
        assert_eq!(decide(&marks, &unread), Some(QUERY));
        assert_eq!(decide(&marks, &read), Some(0));
        // Words decide where the marks don't rule it out.
        let words = of("is:unread invoice");
        assert_eq!(decide(&words, &unread), None);
        assert_eq!(decide(&words, &read), Some(0));
        // `OR` with a word: true by the marks alone.
        let either = of("is:unread OR invoice");
        assert_eq!(decide(&either, &unread), Some(QUERY));
        assert_eq!(decide(&either, &read), None);
        // The Quick Filter bar's text still needs the row where it may pass.
        let quick = PassInputs {
            quick: Some((super::super::quick_filter::Criteria::default(), None)),
            ..marks.clone()
        };
        assert_eq!(decide(&quick, &unread), None);
        assert_eq!(decide(&quick, &read), Some(0));
        let server = PassInputs {
            server: Some(HashSet::new()),
            ..marks
        };
        assert_eq!(decide(&server, &read), None);
    }

    /// Spread over threads or not, every row's answer comes back in its
    /// place.
    #[test]
    fn threaded_rows_answer_in_order() {
        for n in [0, 10, 8191, 8192, 8193, 30_001] {
            let rows: Vec<usize> = (0..n).collect();
            let found = map_rows(&rows, |&i| i % 3 == 0 && i % 97 == 7);
            let expected: Vec<bool> = rows.iter().map(|&i| i % 3 == 0 && i % 97 == 7).collect();
            assert_eq!(found, expected, "{n} rows");
        }
    }
}
