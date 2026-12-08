//! Conversations split or merged by hand, for when grouping by headers and
//! servers goes wrong: a mail app that breaks In-Reply-To leaves a reply on
//! its own (merge it back), and two unrelated alerts that share a subject
//! are put together by subject, or by a server that threads by subject as
//! Gmail does (split one off).
//!
//! Each override puts one message (by its Message-ID, so every copy of it
//! under other folders or labels goes too; by its row's id where it has
//! none) in a manual conversation, `MANUAL` and a random id. A manual
//! conversation holds just the messages put in it, and the mail that
//! replies to them (the nearest of a message's References put in one
//! decides, `ThreadOverrides::thread_of`), so later replies follow; every
//! other rule (`conversation::belongs`) leaves it alone. Kept only in the
//! store (`store_pins.rs`'s `thread_overrides`), never sent to a server:
//! another mail app groups as it always did.
#[cfg(test)]
use crate::manage::conversation::Facted;
use crate::manage::conversation::{Threaded, conversation_of, referenced};
use crate::manage::model::Mail;
use crate::manage::store::{Store, ThreadOverrideRow};
use anyhow::{Result, ensure};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// What a manual conversation's name starts with, which no server's
/// thread id does (theirs are `gm:`, `oid:`, `t:`, `jmap:`, `graph:`,
/// `ews:`, `za:` or Proton's own, without a colon).
pub const MANUAL: &str = "manual:";
/// An override keyed by the message's Message-ID, without angle brackets.
pub const KIND_MESSAGE_ID: u8 = 0;
/// An override keyed by the message's row id (no Message-ID).
pub const KIND_ROW: u8 = 1;
/// The most messages one split or merge puts in a conversation.
pub const MOST_MOVED: usize = 1_000;
/// The most messages picked for one merge (each one's conversation is
/// worked out over the list).
pub const MOST_PICKS: usize = 50;

/// Whether `thread` (as `ThreadOverrides::thread_of` gives it) is a
/// conversation split or merged by hand.
pub fn is_manual(thread: &str) -> bool {
    thread.starts_with(MANUAL)
}

/// A Message-ID as overrides key it: trimmed, without angle brackets, as
/// `conversation::referenced` gives References' ids.
fn message_key(message_id: &str) -> &str {
    message_id.trim().trim_matches(|c| c == '<' || c == '>')
}

/// How an override names `m`: (kind, key).
pub fn key_of(m: &Mail) -> (u8, String) {
    let id = message_key(&m.message_id);
    if id.is_empty() {
        (KIND_ROW, m.id.clone())
    } else {
        (KIND_MESSAGE_ID, id.to_owned())
    }
}

/// A new manual conversation's name.
pub fn new_group() -> String {
    format!("{MANUAL}{}", uuid::Uuid::new_v4().simple())
}

/// Every account's overrides, as read from the store, for looking up as
/// messages are grouped: by account, then by key.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ThreadOverrides {
    accounts: HashMap<String, Overrides>,
}
/// One account's overrides.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Overrides {
    by_message_id: HashMap<String, Arc<str>>,
    by_row: HashMap<String, Arc<str>>,
    /// `by_message_id` by each Message-ID's `conversation::message_key`,
    /// for lists that hold keys rather than headers (`thread_key`). Made
    /// again whenever `by_message_id` changes (`rehash`).
    by_message_key: HashMap<u64, Arc<str>>,
}
impl Overrides {
    fn explicit(&self, m: &Mail) -> Option<&str> {
        let id = message_key(&m.message_id);
        let found = if id.is_empty() {
            self.by_row.get(&m.id)
        } else {
            self.by_message_id.get(id)
        };
        found.map(|g| &**g)
    }
    fn put(&mut self, kind: u8, key: String, group: Arc<str>) {
        match kind {
            KIND_MESSAGE_ID => {
                self.by_message_key.insert(
                    crate::manage::conversation::message_key(&key),
                    group.clone(),
                );
                self.by_message_id.insert(key, group)
            }
            _ => self.by_row.insert(key, group),
        };
    }
    fn rehash(&mut self) {
        self.by_message_key = self
            .by_message_id
            .iter()
            .map(|(k, g)| (crate::manage::conversation::message_key(k), g.clone()))
            .collect();
    }
    fn is_empty(&self) -> bool {
        self.by_message_id.is_empty() && self.by_row.is_empty()
    }
}

impl ThreadOverrides {
    /// What the store keeps; none where it can't be read (grouping goes
    /// on as headers and servers say).
    pub fn load(store: &Store) -> Self {
        match store.thread_override_rows() {
            Ok(rows) => Self::from_rows(rows),
            Err(e) => {
                eprintln!("Picacho: couldn't read conversations split or merged: {e:#}");
                Self::default()
            }
        }
    }
    pub fn from_rows(rows: impl IntoIterator<Item = ThreadOverrideRow>) -> Self {
        let mut out = Self::default();
        // One allocation per conversation, however many messages it holds.
        let mut names: HashMap<String, Arc<str>> = HashMap::new();
        for r in rows {
            if !is_manual(&r.group) {
                continue;
            }
            let group = names
                .entry(r.group.clone())
                .or_insert_with(|| Arc::from(r.group.as_str()))
                .clone();
            out.accounts
                .entry(r.account)
                .or_default()
                .put(r.kind, r.key, group);
        }
        out
    }
    pub fn is_empty(&self) -> bool {
        self.accounts.is_empty()
    }
    /// `m`'s thread for grouping: the manual conversation it was put in;
    /// else the one the nearest message it replies to was put in (its
    /// References, last first), so replies follow; else the server's
    /// thread id (empty where none).
    pub fn thread_of<'a>(&'a self, m: &'a Mail) -> &'a str {
        if self.accounts.is_empty() {
            return m.thread_id();
        }
        let Some(o) = self.accounts.get(&*m.account) else {
            return m.thread_id();
        };
        if let Some(g) = o.explicit(m) {
            return g;
        }
        if !o.by_message_id.is_empty() {
            for r in referenced(m.references()).rev() {
                if let Some(g) = o.by_message_id.get(r) {
                    return g;
                }
            }
        }
        m.thread_id()
    }
    /// The manual conversation `m` is in (put there or replying to one).
    /// `thread_of`, for a message as a list holds it: by its account, row
    /// id and `ThreadFacts`.
    pub fn thread_key(
        &self,
        account: &str,
        row: &str,
        facts: &crate::manage::conversation::ThreadFacts,
    ) -> crate::manage::conversation::ThreadKey {
        match self.group_of(account, row, facts) {
            Some(g) => crate::manage::conversation::ThreadKey::of(g),
            None => facts.server,
        }
    }
    /// The manual conversation a message is in (`manual_of`), by its
    /// account, row id and `ThreadFacts`.
    pub fn group_of(
        &self,
        account: &str,
        row: &str,
        facts: &crate::manage::conversation::ThreadFacts,
    ) -> Option<&str> {
        let o = self.accounts.get(account)?;
        let explicit = if facts.message == 0 {
            o.by_row.get(row)
        } else {
            o.by_message_key.get(&facts.message)
        };
        if let Some(g) = explicit {
            return Some(g);
        }
        facts
            .references
            .iter()
            .rev()
            .find_map(|r| o.by_message_key.get(r))
            .map(|g| &**g)
    }
    pub fn manual_of<'a>(&'a self, m: &'a Mail) -> Option<&'a str> {
        Some(self.thread_of(m)).filter(|t| is_manual(t))
    }
    /// Takes `plan` in, as the store does (`Store::save_thread_overrides`),
    /// so the list regroups before the store is written.
    pub fn apply(&mut self, plan: &Plan) {
        let group: Arc<str> = Arc::from(plan.group.as_str());
        let o = self.accounts.entry(plan.account.clone()).or_default();
        if !plan.absorbed.is_empty() {
            let absorbed: HashSet<&str> = plan.absorbed.iter().map(String::as_str).collect();
            for g in o.by_message_id.values_mut().chain(o.by_row.values_mut()) {
                if absorbed.contains(&**g) {
                    *g = group.clone();
                }
            }
        }
        for (kind, key) in &plan.keys {
            o.put(*kind, key.clone(), group.clone());
        }
        o.rehash();
    }
    /// Forgets `account`'s manual conversation `group`, as the store does
    /// (`Store::forget_thread_group`).
    pub fn forget(&mut self, account: &str, group: &str) {
        let Some(o) = self.accounts.get_mut(account) else {
            return;
        };
        o.by_message_id.retain(|_, g| &**g != group);
        o.by_row.retain(|_, g| &**g != group);
        o.rehash();
        if o.is_empty() {
            self.accounts.remove(account);
        }
    }
}

/// What a split or merge writes: `keys` ((kind, key), `key_of`) of
/// `account`'s messages put in the manual conversation `group`, and the
/// manual conversations `absorbed` into it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    pub account: String,
    pub group: String,
    pub keys: Vec<(u8, String)>,
    pub absorbed: Vec<String>,
}
impl Plan {
    /// Writes it to the store.
    pub fn save(&self, store: &Store) -> Result<()> {
        store.save_thread_overrides(&self.account, &self.group, &self.keys, &self.absorbed)
    }
}

/// How many messages `rows` are, each copy of one (the same Message-ID
/// under other folders or labels) counted once.
fn distinct<T: Threaded>(messages: &[T], rows: impl IntoIterator<Item = usize>) -> usize {
    let mut keys: HashSet<(u64, &str)> = HashSet::new();
    rows.into_iter()
        .filter(|&i| keys.insert(identity(&messages[i])))
        .count()
}

/// What tells a message from its copies under other folders or labels:
/// its Message-ID, else its row.
fn identity(x: &impl Threaded) -> (u64, &str) {
    match x.thread_facts().message {
        0 => (0, x.thread_row()),
        key => (key, ""),
    }
}

/// Splits `messages[at]` off its conversation, with the replies to it in
/// that conversation (by References), into a conversation of their own.
/// Refused where it is alone already, or where every other message of
/// the conversation replies to it (it starts the conversation: the
/// message that doesn't belong is split instead).
#[cfg(test)]
pub fn plan_split(
    messages: &[impl crate::manage::model::Listing],
    at: usize,
    ov: &ThreadOverrides,
) -> Result<Plan> {
    plan_split_of(&Facted::all(messages), at, ov, |i| {
        Some(key_of(&messages[i]))
    })
}

/// `plan_split`, among messages as a list holds them: `key` gives a
/// message's override key (`key_of`), from its row.
pub fn plan_split_of<T: Threaded>(
    messages: &[T],
    at: usize,
    ov: &ThreadOverrides,
    key: impl Fn(usize) -> Option<(u8, String)>,
) -> Result<Plan> {
    let m = messages
        .get(at)
        .filter(|m| !m.thread_pending())
        .ok_or_else(|| anyhow::anyhow!(t!("threading-cant-change-conversation")))?;
    let members = conversation_of(messages, m, ov);
    let whole = distinct(messages, members.iter().copied());
    ensure!(whole > 1, t!("threading-already-alone"));
    // `m` and what replies to it, and to those, within the conversation:
    // which members name each Message-ID in their References, once, then
    // followed from `m` (each member taken once: linear in the
    // conversation's references).
    let mut replies: HashMap<u64, Vec<usize>> = HashMap::new();
    let mut copies: HashMap<u64, Vec<usize>> = HashMap::new();
    for &i in &members {
        let facts = messages[i].thread_facts();
        for &r in &facts.references {
            replies.entry(r).or_default().push(i);
        }
        if facts.message != 0 {
            copies.entry(facts.message).or_default().push(i);
        }
    }
    let mut split: HashSet<usize> = HashSet::new();
    let mut next: Vec<usize> = Vec::new();
    let root = m.thread_facts().message;
    match copies.get(&root).filter(|_| root != 0) {
        Some(same) => next.extend(same),
        None => next.extend(
            members
                .iter()
                .copied()
                .filter(|&i| messages[i].thread_row() == m.thread_row()),
        ),
    }
    while let Some(i) = next.pop() {
        if !split.insert(i) {
            continue;
        }
        let id = messages[i].thread_facts().message;
        if id == 0 {
            continue;
        }
        // Its other copies, and the messages replying to it.
        for list in [copies.get(&id), replies.get(&id)].into_iter().flatten() {
            next.extend(list.iter().copied().filter(|j| !split.contains(j)));
        }
    }
    let moved = distinct(messages, split.iter().copied());
    ensure!(moved < whole, t!("threading-starts-the-conversation"));
    ensure!(moved <= MOST_MOVED, t!("threading-conversation-too-long"));
    let mut keys = split
        .into_iter()
        .map(&key)
        .collect::<Option<Vec<(u8, String)>>>()
        .ok_or_else(|| anyhow::anyhow!(t!("threading-cant-change-conversation")))?;
    keys.sort();
    keys.dedup();
    Ok(Plan {
        account: m.thread_account().to_owned(),
        group: new_group(),
        keys,
        absorbed: Vec::new(),
    })
}

/// Merges the conversations of `picked` (indexes into `messages`, of one
/// account) into one: the first manual conversation among them where one
/// is (the first picked first), else a new one. Refused where they're one
/// conversation already, or of several accounts.
#[cfg(test)]
pub fn plan_merge(
    messages: &[impl crate::manage::model::Listing],
    picked: &[usize],
    ov: &ThreadOverrides,
) -> Result<Plan> {
    plan_merge_of(&Facted::all(messages), picked, ov, |i| {
        Some(key_of(&messages[i]))
    })
}

/// `plan_merge`, among messages as a list holds them: `key` gives a
/// message's override key (`key_of`), from its row.
pub fn plan_merge_of<T: Threaded>(
    messages: &[T],
    picked: &[usize],
    ov: &ThreadOverrides,
    key: impl Fn(usize) -> Option<(u8, String)>,
) -> Result<Plan> {
    let picked: Vec<usize> = picked
        .iter()
        .copied()
        .filter(|&i| messages.get(i).is_some_and(|m| !m.thread_pending()))
        .collect();
    let Some(&first) = picked.first() else {
        anyhow::bail!(t!("threading-cant-change-conversation"));
    };
    ensure!(
        picked.len() <= MOST_PICKS,
        t!("threading-conversation-too-long")
    );
    let account = messages[first].thread_account();
    ensure!(
        picked
            .iter()
            .all(|&i| messages[i].thread_account() == account),
        t!("threading-merge-one-account")
    );
    let mut conversations: Vec<Vec<usize>> = Vec::new();
    let mut taken: HashSet<usize> = HashSet::new();
    for &p in &picked {
        if taken.contains(&p) {
            continue;
        }
        let rows = conversation_of(messages, &messages[p], ov);
        taken.extend(rows.iter().copied());
        if taken.len() > MOST_MOVED * 2 {
            anyhow::bail!(t!("threading-conversation-too-long"));
        }
        conversations.push(rows);
    }
    ensure!(
        conversations.len() > 1,
        t!("threading-already-one-conversation")
    );
    ensure!(
        distinct(messages, taken.iter().copied()) <= MOST_MOVED,
        t!("threading-conversation-too-long")
    );
    let group_of = |i: usize| {
        let x = &messages[i];
        ov.group_of(x.thread_account(), x.thread_row(), x.thread_facts())
    };
    let group = conversations
        .iter()
        .flatten()
        .find_map(|&i| group_of(i))
        .map(str::to_owned)
        .unwrap_or_else(new_group);
    let mut absorbed: Vec<String> = taken
        .iter()
        .filter_map(|&i| group_of(i))
        .filter(|g| *g != group)
        .map(str::to_owned)
        .collect();
    absorbed.sort();
    absorbed.dedup();
    // Only messages not already in it: not those put there or replying to
    // one (themselves or through what they reply to), nor those of the
    // conversations absorbed, whose overrides move to it.
    let mut keys = taken
        .iter()
        .filter(|&&i| group_of(i).is_none_or(|g| g != group && !absorbed.iter().any(|a| a == g)))
        .map(|&i| key(i))
        .collect::<Option<Vec<(u8, String)>>>()
        .ok_or_else(|| anyhow::anyhow!(t!("threading-cant-change-conversation")))?;
    keys.sort();
    keys.dedup();
    Ok(Plan {
        account: account.to_owned(),
        group,
        keys,
        absorbed,
    })
}

/// Whether merging `picked` would join conversations, as far as told
/// cheaply (for offering it in a menu): a few messages of one account, not
/// all in the first one's conversation. `plan_merge` decides.
#[cfg(test)]
pub fn mergeable(
    messages: &[impl crate::manage::model::Listing],
    picked: &[usize],
    ov: &ThreadOverrides,
) -> bool {
    mergeable_of(&Facted::all(messages), picked, ov)
}

/// `mergeable`, among messages as a list holds them.
pub fn mergeable_of<T: Threaded>(messages: &[T], picked: &[usize], ov: &ThreadOverrides) -> bool {
    let Some(&first) = picked.first() else {
        return false;
    };
    let Some(m) = messages.get(first).filter(|m| !m.thread_pending()) else {
        return false;
    };
    if picked.len() < 2
        || picked.len() > MOST_PICKS
        || picked.iter().any(|&i| {
            messages
                .get(i)
                .is_none_or(|x| x.thread_pending() || x.thread_account() != m.thread_account())
        })
    {
        return false;
    }
    let together: HashSet<usize> = conversation_of(messages, m, ov).into_iter().collect();
    picked.iter().any(|i| !together.contains(i))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manage::conversation::conversation;

    fn mail(id: &str, subject: &str, refs: &str, date: i64) -> Mail {
        let mut m = Mail {
            id: id.into(),
            account: "a".into(),
            subject: subject.into(),
            message_id: format!("<{id}@x>"),
            date,
            ..Mail::default()
        };
        m.set_references(refs);
        m
    }
    fn ids(messages: &[impl crate::manage::model::Listing], rows: &[usize]) -> Vec<String> {
        rows.iter().map(|&i| messages[i].id.clone()).collect()
    }

    /// Two alerts Gmail threaded together by their subject are split
    /// apart; the one left keeps the rest, and a reply to the one split off
    /// follows it.
    #[test]
    fn alerts_sharing_a_subject_are_split() {
        let mut first = mail("1", "Disk almost full", "", 1);
        first.set_thread_id("gm:9");
        let mut second = mail("2", "Disk almost full", "", 2);
        second.set_thread_id("gm:9");
        let mut third = mail("3", "Disk almost full", "", 3);
        third.set_thread_id("gm:9");
        let messages = vec![first, second, third];
        let none = ThreadOverrides::default();
        assert_eq!(
            conversation(&crate::manage::model::refs(&messages), &messages[1], &none).len(),
            3
        );
        let plan = plan_split(&crate::manage::model::refs(&messages), 1, &none).unwrap();
        assert_eq!(plan.keys, [(KIND_MESSAGE_ID, "2@x".to_owned())]);
        let mut ov = ThreadOverrides::default();
        ov.apply(&plan);
        assert_eq!(
            ids(
                &crate::manage::model::refs(&messages),
                &conversation(&crate::manage::model::refs(&messages), &messages[1], &ov)
            ),
            ["2"]
        );
        assert_eq!(
            ids(
                &crate::manage::model::refs(&messages),
                &conversation(&crate::manage::model::refs(&messages), &messages[0], &ov)
            ),
            ["1", "3"]
        );
        // A reply to the alert split off goes with it, though Gmail
        // threads it with the rest.
        let mut reply = mail("4", "Re: Disk almost full", "<2@x>", 4);
        reply.set_thread_id("gm:9");
        let mut with_reply = messages.clone();
        with_reply.push(reply);
        assert_eq!(
            ids(
                &crate::manage::model::refs(&with_reply),
                &conversation(
                    &crate::manage::model::refs(&with_reply),
                    &with_reply[3],
                    &ov
                )
            ),
            ["2", "4"]
        );
        // Undone: one conversation again.
        ov.forget("a", &plan.group);
        assert!(ov.is_empty());
        assert_eq!(
            conversation(
                &crate::manage::model::refs(&with_reply),
                &with_reply[0],
                &ov
            )
            .len(),
            4
        );
    }

    /// A reply whose mail app dropped In-Reply-To and changed the subject
    /// is merged back in; later replies to it follow.
    #[test]
    fn a_broken_reply_is_merged_back() {
        let messages = vec![
            mail("1", "Lunch on Friday", "", 1),
            mail("2", "Re: Lunch on Friday", "<1@x>", 2),
            mail("3", "sounds good", "", 3),
        ];
        let none = ThreadOverrides::default();
        assert_eq!(
            conversation(&crate::manage::model::refs(&messages), &messages[2], &none).len(),
            1
        );
        let plan = plan_merge(&crate::manage::model::refs(&messages), &[0, 2], &none).unwrap();
        assert!(is_manual(&plan.group));
        assert_eq!(plan.keys.len(), 3);
        let mut ov = ThreadOverrides::default();
        ov.apply(&plan);
        assert_eq!(
            ids(
                &crate::manage::model::refs(&messages),
                &conversation(&crate::manage::model::refs(&messages), &messages[2], &ov)
            ),
            ["1", "2", "3"]
        );
        // Merging them again: one conversation already.
        assert!(plan_merge(&crate::manage::model::refs(&messages), &[0, 2], &ov).is_err());
        assert!(!mergeable(
            &crate::manage::model::refs(&messages),
            &[0, 2],
            &ov
        ));
        assert!(mergeable(
            &crate::manage::model::refs(&messages),
            &[0, 2],
            &none
        ));
        // A later reply to the merged message joins.
        let mut more = messages.clone();
        more.push(mail("4", "Re: sounds good", "<3@x>", 4));
        assert_eq!(
            conversation(&crate::manage::model::refs(&more), &more[0], &ov).len(),
            4
        );
        // Another conversation merged in joins the same manual one.
        more.push(mail("5", "Dinner instead?", "", 5));
        let again = plan_merge(&crate::manage::model::refs(&more), &[4, 0], &ov).unwrap();
        assert_eq!(again.group, plan.group);
        assert_eq!(again.keys, [(KIND_MESSAGE_ID, "5@x".to_owned())]);
    }

    /// Two manual conversations merged become one, the first's.
    #[test]
    fn manual_conversations_are_absorbed() {
        let messages = vec![
            mail("1", "Alpha", "", 1),
            mail("2", "Beta", "", 2),
            mail("3", "Gamma", "", 3),
            mail("4", "Delta", "", 4),
        ];
        let mut ov = ThreadOverrides::default();
        let ab = plan_merge(&crate::manage::model::refs(&messages), &[0, 1], &ov).unwrap();
        ov.apply(&ab);
        let cd = plan_merge(&crate::manage::model::refs(&messages), &[2, 3], &ov).unwrap();
        ov.apply(&cd);
        let all = plan_merge(&crate::manage::model::refs(&messages), &[2, 0], &ov).unwrap();
        assert_eq!(all.group, cd.group, "the first picked's");
        assert_eq!(all.absorbed, std::slice::from_ref(&ab.group));
        assert!(all.keys.is_empty(), "absorbed, not written again");
        ov.apply(&all);
        assert_eq!(
            conversation(&crate::manage::model::refs(&messages), &messages[0], &ov).len(),
            4
        );
    }

    /// The message that starts a conversation can't be split off its own
    /// replies, nor a message on its own; other accounts' mail can't be
    /// merged in.
    #[test]
    fn refusals() {
        let mut messages = vec![
            mail("1", "Plans", "", 1),
            mail("2", "Re: Plans", "<1@x>", 2),
        ];
        let none = ThreadOverrides::default();
        assert!(plan_split(&crate::manage::model::refs(&messages), 0, &none).is_err());
        assert!(plan_split(&crate::manage::model::refs(&messages), 1, &none).is_ok());
        messages.push(mail("3", "Other", "", 3));
        assert!(plan_split(&crate::manage::model::refs(&messages), 2, &none).is_err());
        messages[2].account = "b".into();
        assert!(plan_merge(&crate::manage::model::refs(&messages), &[0, 2], &none).is_err());
        assert!(plan_merge(&crate::manage::model::refs(&messages), &[], &none).is_err());
    }

    /// Overrides read from the store look up by Message-ID, or by row id
    /// for mail without one; anything not manual is ignored.
    #[test]
    fn overrides_read_from_rows() {
        let row = |kind, key: &str, group: &str| ThreadOverrideRow {
            account: "a".into(),
            kind,
            key: key.into(),
            group: group.into(),
        };
        let ov = ThreadOverrides::from_rows([
            row(KIND_MESSAGE_ID, "1@x", "manual:x"),
            row(KIND_ROW, "a:raw", "manual:x"),
            row(KIND_MESSAGE_ID, "2@x", "gm:1"),
        ]);
        let m = mail("1", "S", "", 1);
        assert_eq!(ov.thread_of(&m), "manual:x");
        let mut bare = mail("raw", "S", "", 1);
        bare.id = "a:raw".into();
        bare.message_id.clear();
        assert_eq!(ov.thread_of(&bare), "manual:x");
        let other = mail("2", "S", "", 1);
        assert_eq!(ov.thread_of(&other), "");
        // Another account's message with the same Message-ID isn't.
        let mut elsewhere = mail("1", "S", "", 1);
        elsewhere.account = "b".into();
        assert_eq!(ov.thread_of(&elsewhere), "");
    }
}
