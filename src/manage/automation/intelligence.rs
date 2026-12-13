//! What the extractors on the device made of a conversation or a day, read
//! for another program (`picacho summary get ID`, `picacho digest show`,
//! `picacho action-items extract ID`).
//!
//! Each is read-only, and nothing is fetched:
//!
//! - A summary is the one kept (`summarize::kept_for`: written in the
//!   reader, or as mail arrives) of the mail as the store has it now: its
//!   text prepared as the reader prepares it, and the summary given only
//!   where the fingerprint kept with it matches, so a message changed since
//!   (downloaded whole, another claiming its Message-ID) has none. A
//!   program never has one written: a model runs for seconds to minutes,
//!   and what it writes is the person's to ask for.
//! - A digest is one kept (`digest::kept`), never built for a program.
//! - Action items are read by rules (`action_items`) from the
//!   conversation's text as the store has it (`read_action_items`); they
//!   become tasks only where asked, through `tasks::action_items_add_tasks`,
//!   which needs `pim_write` too.
//!
//! All keep to the request's `Gate` as reading does: they need the
//! `read_body` tier, aren't answered while Picacho is locked, find no
//! message in an account or folder kept from programs
//! (`Failure::NoSuchMessage`), never give what mail kept only in memory
//! says (a conversation's summary is given only where every message it
//! summarizes is one programs may read, and a digest's lines only for such
//! messages), and hide sign-in codes and secrets as Settings asks
//! (`Guard`). Everything given was written from mail its senders wrote,
//! and says `untrusted_content`.
#![cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
use super::reading::{conversation_of, header};
use super::*;
use crate::manage::action_items;
use crate::manage::model::{Account, Mail};
use crate::manage::summarize::{self, cache::Subject, digest, sources, text};
use std::collections::{HashMap, HashSet};

fn internal(e: anyhow::Error) -> Reply {
    Reply::failed(Failure::Internal, format!("{e:#}"))
}

/// `text` as one line of display text: control and invisible characters
/// out, spaces run together, at most `MAX_EXTRACT_FIELD` characters.
pub(super) fn line_of(text: &str) -> String {
    header(text).0.chars().take(MAX_EXTRACT_FIELD).collect()
}

/// Whether programs may read what `m` says here: it is in an account they
/// see, not in a folder kept from them, not being sent, and not kept only
/// in memory (as listed: `zero_access`, ciphertext).
pub(super) fn readable_by_programs(
    store: &Store,
    gate: &Gate,
    m: &Mail,
    zero_access: &HashSet<String>,
) -> bool {
    !m.pending
        && gate.sees_account(&m.account)
        && !gate.excludes(m)
        && !kept_in_memory(store, m, zero_access, false)
}

/// The summary kept of the conversation message `asked.id` is in: the
/// conversation's (its first and newest messages, as the reader and
/// summaries written as mail arrives read them), where every message it
/// summarizes is one programs may read; else the message's own; each only
/// where it is of their text as the store has it now. Never written here:
/// `SummaryStatus::NotSummarized` where none is kept.
pub fn summary_get(store: &Store, gate: &Gate, asked: &ThreadRequest) -> Result<Reply, Reply> {
    summary_by(store, gate, asked, |subjects| {
        summarize::kept_for(store, subjects)
    })
}

/// `summary_get`, the summary kept of the first of the subjects it's
/// given found by `kept`.
pub(super) fn summary_by(
    store: &Store,
    gate: &Gate,
    asked: &ThreadRequest,
    kept: impl FnOnce(&[(Subject, [u8; 32])]) -> Option<summarize::KeptSummary>,
) -> Result<Reply, Reply> {
    reading_allowed(store, gate)?;
    let m = visible_message(store, gate, &asked.id)?;
    let mut info = SummaryInfo {
        id: m.id.clone(),
        status: SummaryStatus::NotSummarized,
        kind: None,
        text: None,
        service: None,
        messages: 0,
        untrusted_content: true,
    };
    let reply = |info: SummaryInfo| {
        Ok(Reply::ThreadSummary {
            summary: Box::new(info),
        })
    };
    if !summarize::enabled(store) {
        info.status = SummaryStatus::Off;
        return reply(info);
    }
    let accounts = store.accounts().map_err(internal)?;
    let zero_access = zero_access_accounts(&accounts);
    // Its saved source's start is read too: mail encrypted end to end is
    // kept only in memory, whatever its listing says.
    if reading::kept_only_in_memory(store, &m, &zero_access) {
        info.status = SummaryStatus::KeptInMemory;
        return reply(info);
    }
    let members = conversation_of(store, &m).map_err(internal)?;
    let read = sources::thread_reads(members);
    let mut subjects: Vec<(Subject, [u8; 32], SummaryKind, usize)> = Vec::with_capacity(2);
    if read.len() > 1
        && read.iter().all(|x| {
            readable_by_programs(store, gate, x, &zero_access)
                && !reading::kept_only_in_memory(store, x, &zero_access)
        })
        && let Some(mails) = with_text(store, &read)?
        && let Some((subject, prepared)) = Subject::thread(&mails).zip(text::thread(&mails))
    {
        let fingerprint = summarize::cache::fingerprint(&prepared);
        subjects.push((subject, fingerprint, SummaryKind::Thread, read.len()));
    }
    if let Some(mails) = with_text(store, std::slice::from_ref(&m))?
        && let Some(prepared) = text::message(&mails[0])
    {
        let fingerprint = summarize::cache::fingerprint(&prepared);
        subjects.push((
            Subject::message(&mails[0]),
            fingerprint,
            SummaryKind::Message,
            1,
        ));
    }
    let keys: Vec<(Subject, [u8; 32])> = subjects
        .iter()
        .map(|(subject, fingerprint, ..)| (subject.clone(), *fingerprint))
        .collect();
    let Some(kept) = kept(&keys) else {
        return reply(info);
    };
    // Kept in memory only: summarized from mail this process decrypted.
    if kept.memory_only {
        info.status = SummaryStatus::KeptInMemory;
        return reply(info);
    }
    let (_, _, kind, messages) = subjects[kept.subject];
    let guard = Guard::new(store, gate);
    let (_, hidden) = guard.hide(&m.subject, &kept.text);
    let cleaned = text::clean(&clean_text(&hidden));
    info.status = SummaryStatus::Ok;
    info.kind = Some(kind);
    info.text = Some(cleaned.chars().take(MAX_SUMMARY_CHARS).collect());
    info.service = Some(kept.service.id().to_owned());
    info.messages = messages;
    reply(info)
}

/// `mails` with their text as the reader has it here (`Store::message`:
/// as kept, decrypted nowhere, downloaded never), or `None` where one has
/// none: its summary can't be told to be of the mail as it is now, and the
/// reader shows none then either.
fn with_text(store: &Store, mails: &[Mail]) -> Result<Option<Vec<Mail>>, Reply> {
    let mut out = Vec::with_capacity(mails.len());
    for m in mails {
        let full = if sources::has_text(m) {
            m.clone()
        } else {
            match store.message(&m.id).map_err(internal)? {
                Some(full) if sources::has_text(&full) => full,
                _ => return Ok(None),
            }
        };
        out.push(full);
    }
    Ok(Some(out))
}

/// When an action item is due, as other programs read it: a day alone is
/// kept at midnight UTC (`action_items::Due`), so its date is UTC's, never
/// the day before where this computer is behind UTC.
fn due_info(due: &action_items::Due) -> DueInfo {
    let local = chrono::DateTime::from_timestamp(due.at, 0)
        .map(|d| {
            if due.all_day {
                d.format("%Y-%m-%d").to_string()
            } else {
                d.with_timezone(&chrono::Local)
                    .to_rfc3339_opts(chrono::SecondsFormat::Secs, false)
            }
        })
        .unwrap_or_default();
    DueInfo {
        at: due.at,
        all_day: due.all_day,
        local,
    }
}

/// A conversation's deadlines and action items, as `read_action_items`
/// read them.
pub(super) struct ReadItems {
    pub thread: ActionThread,
    /// As found, for tasks made of them: what mail says, not hidden.
    pub items: Vec<action_items::Item>,
    /// As programs read them, in the same order.
    pub shown: Vec<ActionItemInfo>,
}

/// The deadlines and action items in the conversation message `asked.id`
/// is in, as Extract Action Items finds them (`action_items`): its first
/// and newest messages programs may read, each as the store has it
/// (nothing downloaded; a message without its text is read by its
/// preview), but those kept only in memory. Nothing becomes a task here
/// (`tasks::action_items_add_tasks` adds them where asked).
pub fn action_items_extract(
    store: &Store,
    gate: &Gate,
    asked: &ActionItemsRequest,
) -> Result<Reply, Reply> {
    let read = read_action_items(store, gate, &asked.id)?;
    Ok(Reply::ActionItems {
        thread: read.thread,
        items: read.shown,
        tasks: None,
        untrusted_content: true,
    })
}

/// What `action_items_extract` reads of the conversation message `id` is
/// in: the items as found, and as programs read them (sign-in codes and
/// secrets hidden, one line each).
pub(super) fn read_action_items(store: &Store, gate: &Gate, id: &str) -> Result<ReadItems, Reply> {
    reading_allowed(store, gate)?;
    let m = visible_message(store, gate, id)?;
    let accounts = store.accounts().map_err(internal)?;
    let zero_access = zero_access_accounts(&accounts);
    let mut members = conversation_of(store, &m).map_err(internal)?;
    members.retain(|x| !x.pending && gate.sees_account(&x.account) && !gate.excludes(x));
    let total = members.len();
    let guard = Guard::new(store, gate);
    let first_subject = members.first().map_or(m.subject.as_str(), |x| &x.subject);
    let (subject, _) = guard.hide(first_subject, "");
    let read = sources::thread_reads(members);
    let emails: HashMap<&str, &str> = accounts
        .iter()
        .map(|a| (a.id.as_str(), a.email.as_str()))
        .collect();
    let mut thread = ActionThread {
        id: m.id.clone(),
        subject: header(&subject).0,
        total,
        read: read.len(),
        not_downloaded: 0,
        kept_in_memory: 0,
    };
    let mut texts: Vec<(Mail, String, bool)> = Vec::with_capacity(read.len());
    for x in read {
        // Its saved source's start is read too: mail encrypted end to end
        // is kept only in memory, whatever its listing says.
        if reading::kept_only_in_memory(store, &x, &zero_access) {
            thread.kept_in_memory += 1;
            continue;
        }
        let full = store
            .readable_message(&x.id)
            .map_err(internal)?
            .unwrap_or(x);
        if !sources::has_text(&full) {
            thread.not_downloaded += 1;
        }
        let new_text = action_items::new_text(&full);
        let mine = action_items::sent_by_person(&full, emails.get(full.account.as_str()).copied());
        texts.push((full, new_text, mine));
    }
    let read: Vec<(&Mail, &str, bool)> = texts
        .iter()
        .map(|(mail, text, mine)| (mail, text.as_str(), *mine))
        .collect();
    let items = action_items::in_mail(&read, &chrono::Local);
    let shown = items
        .iter()
        .map(|item| {
            let source = texts
                .iter()
                .find(|(mail, ..)| mail.message_id == item.message_id && mail.date == item.date)
                .map(|(mail, ..)| mail);
            let subject = source.map_or("", |mail| mail.subject.as_str());
            let (_, summary) = guard.hide(subject, &item.summary);
            let (_, sentence) = guard.hide(subject, &item.sentence);
            ActionItemInfo {
                summary: line_of(&summary),
                sentence: line_of(&sentence),
                due: item.due.as_ref().map(due_info),
                urgent: item.urgent,
                id: source.map(|mail| mail.id.clone()).unwrap_or_default(),
                message_id: line_of(&item.message_id),
                from: line_of(&item.from),
                date: item.date,
            }
        })
        .collect();
    Ok(ReadItems {
        thread,
        items,
        shown,
    })
}

/// A digest kept as `digest show` names it.
fn digest_ref(d: &digest::Kept, emails: &HashMap<&str, &str>) -> DigestRef {
    DigestRef {
        scope: d.id.scope.clone(),
        account_email: clean(emails.get(d.id.scope.as_str()).copied().unwrap_or_default()),
        day: d.id.day.format("%Y-%m-%d").to_string(),
        period: d.id.period,
        built: d.built,
        available: d.digest.as_ref().is_some_and(|x| !x.memory_only),
    }
}

/// The newest daily digest kept that keeps to `asked` (its inbox, day and
/// period) and programs may read: every inbox's or an account's they see,
/// and not kept only in memory (built from encrypted mail). Its lines
/// about mail programs may not read are left out, and then its overview
/// and counts, which take them in. With every digest kept that programs
/// may ask for. Never built here.
pub fn digest_show(store: &Store, gate: &Gate, asked: &DigestRequest) -> Result<Reply, Reply> {
    reading_allowed(store, gate)?;
    let accounts = store.accounts().map_err(internal)?;
    let scope = match asked.account.as_deref() {
        Some(key) => Some(
            gate.find(&accounts, key)
                .ok_or_else(|| Reply::failed(Failure::NoSuchAccount, clean(key)))?
                .id
                .clone(),
        ),
        None => None,
    };
    let day = match asked.day.as_deref() {
        Some(day) => Some(
            checks::digest_day(day.trim())
                .ok_or_else(|| Reply::failed(Failure::BadRequest, "day"))?,
        ),
        None => None,
    };
    let emails: HashMap<&str, &str> = accounts
        .iter()
        .map(|a| (a.id.as_str(), a.email.as_str()))
        .collect();
    let kept: Vec<digest::Kept> = digest::kept(store)
        .into_iter()
        .filter(|k| k.id.scope.is_empty() || gate.sees_account(&k.id.scope))
        .collect();
    let refs = kept.iter().map(|k| digest_ref(k, &emails)).collect();
    let chosen = kept
        .iter()
        .filter(|k| scope.as_deref().is_none_or(|s| k.id.scope == s))
        .filter(|k| day.is_none_or(|d| k.id.day == d))
        .filter(|k| asked.period.is_none_or(|p| k.id.period == p))
        .find_map(|k| k.digest.as_ref().filter(|d| !d.memory_only));
    let digest = match chosen {
        Some(d) => Some(Box::new(digest_info(store, gate, &accounts, d)?)),
        None => None,
    };
    Ok(Reply::Digest {
        digest,
        kept: refs,
        untrusted_content: true,
    })
}

/// `d` as programs may read it (`digest_show`).
fn digest_info(
    store: &Store,
    gate: &Gate,
    accounts: &[Account],
    d: &digest::Digest,
) -> Result<DigestInfo, Reply> {
    let zero_access = zero_access_accounts(accounts);
    let lists = [
        &d.needs_you,
        &d.primary,
        &d.transactions,
        &d.finance,
        &d.travel,
    ];
    // The messages its lines lead to, looked up once.
    let mut ids: Vec<String> = lists
        .iter()
        .flat_map(|l| l.iter())
        .filter(|i| gate.sees_account(&i.link.account))
        .map(|i| i.link.id.clone())
        .collect();
    ids.sort();
    ids.dedup();
    let readable: HashSet<String> = store
        .summaries_by_ids(&ids)
        .map_err(internal)?
        .into_iter()
        .filter(|m| readable_by_programs(store, gate, m, &zero_access))
        .map(|m| m.id)
        .collect();
    let guard = Guard::new(store, gate);
    let mut left_out = 0;
    let mut lines = |items: &[digest::Item]| -> Vec<DigestLine> {
        let mut out = Vec::with_capacity(items.len());
        for i in items {
            if i.link.account.is_empty()
                || !gate.sees_account(&i.link.account)
                || !readable.contains(&i.link.id)
            {
                left_out += 1;
                continue;
            }
            let (_, text) = guard.hide("", &i.text);
            out.push(DigestLine {
                text: line_of(&text),
                id: i.link.id.clone(),
                account: i.link.account.clone(),
                vip: i.vip,
                written: i.written,
                link: crate::manage::system_search::link(&i.link.account, &i.link.id),
            });
        }
        out
    };
    let needs_you = lines(&d.needs_you);
    let primary = lines(&d.primary);
    let transactions = lines(&d.transactions);
    let finance = lines(&d.finance);
    let travel = lines(&d.travel);
    // Its overview and counts take in every inbox it tells of: given only
    // where programs see all of them, and every line.
    let inbox = crate::manage::model::Folder::Inbox.key();
    let whole = left_out == 0
        && accounts
            .iter()
            .filter(|a| d.scope.is_empty() || a.id == d.scope)
            .all(|a| {
                gate.sees_account(&a.id)
                    && !gate.excludes_mailbox(&a.id, inbox)
                    && !zero_access.contains(&a.id)
            });
    let overview = whole
        .then(|| guard.hide("", &d.overview).1)
        .map(|o| line_of(&o))
        .filter(|o| !o.is_empty());
    let counts = if whole {
        d.counts
            .iter()
            .map(|(category, count)| CategoryCount {
                category: category.key().to_owned(),
                count: *count,
            })
            .collect()
    } else {
        Vec::new()
    };
    let account_email = accounts
        .iter()
        .find(|a| !d.scope.is_empty() && a.id == d.scope)
        .map(|a| clean(&a.email))
        .unwrap_or_default();
    Ok(DigestInfo {
        scope: d.scope.clone(),
        account_email,
        day: d.day.format("%Y-%m-%d").to_string(),
        period: d.period,
        built: d.built,
        until: d.until,
        overview,
        needs_you,
        primary,
        more_primary: d.more_primary,
        transactions,
        finance,
        travel,
        counts,
        written_by: d.service().map(|s| s.id().to_owned()),
        complete: d.complete,
        left_out,
    })
}

#[cfg(test)]
#[path = "intelligence_tests.rs"]
mod tests;
