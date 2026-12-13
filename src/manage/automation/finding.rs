//! Search Everything for other programs (`picacho find`, the MCP tool
//! `find`): mail, attachments, events, tasks and contacts holding words,
//! ranked together as the window ranks them (`manage::everywhere`), from
//! what programs may read and nothing more. Messages only where `message
//! get` would give them, events only of calendars `calendar events` lists
//! with their text (never a zero-access calendar's), tasks of the lists
//! `tasks list` gives with their text, contacts of the address books
//! `contacts search` reads, never notes. One account asked for: its mail
//! alone. Sign-in codes and secrets are hidden as the request's tier asks.
//! Needs `read_body`; not while Picacho is locked.
use super::address_book::sources_seen;
use super::calendars::{backend_of, listed, shown_line};
use super::intelligence::readable_by_programs;
use super::tasks::readable_lists;
use super::*;
use crate::manage::everywhere::{self, Kind, Target};
use std::collections::HashSet;

fn internal(e: anyhow::Error) -> Reply {
    Reply::failed(Failure::Internal, format!("{e:#}"))
}

fn kind_of(kind: FoundKind) -> Kind {
    match kind {
        FoundKind::Message => Kind::Mail,
        FoundKind::Attachment => Kind::Attachment,
        FoundKind::Event => Kind::Event,
        FoundKind::Task => Kind::Task,
        FoundKind::Contact => Kind::Contact,
    }
}

/// What `asked` finds, as the module's notes say.
pub fn find(host: &dyn Host, gate: &Gate, asked: &FindRequest) -> Result<Reply, Reply> {
    let store = host.store();
    reading_allowed(store, gate)?;
    let backend = backend_of(host)?;
    let accounts = store.accounts().map_err(internal)?;
    let only = match asked.account.as_deref() {
        Some(key) => Some(
            gate.find(&accounts, key)
                .ok_or_else(|| Reply::failed(Failure::NoSuchAccount, clean(key)))?
                .id
                .clone(),
        ),
        None => None,
    };
    let zero_access = zero_access_accounts(&accounts);
    let keep = |m: &crate::manage::model::Mail| {
        only.as_deref().is_none_or(|a| *m.account == *a)
            && readable_by_programs(store, gate, m, &zero_access)
    };
    let wanted: Vec<FoundKind> = if asked.kinds.is_empty() {
        FoundKind::ALL.to_vec()
    } else {
        asked.kinds.clone()
    };
    let mut calendars: HashSet<String> = listed(backend, gate)
        .into_iter()
        .filter(|l| !l.zero_access)
        .map(|l| l.calendar.href)
        .collect();
    calendars.extend(readable_lists(backend, gate));
    let mut scope = everywhere::Scope::new(asked.limit.unwrap_or(DEFAULT_FIND).clamp(1, MAX_FIND));
    scope.kinds = wanted
        .iter()
        // One account's mail asked for: its mail alone.
        .filter(|k| only.is_none() || matches!(k, FoundKind::Message | FoundKind::Attachment))
        .map(|k| kind_of(*k))
        .collect();
    if scope.kinds.is_empty() {
        return Ok(Reply::Results {
            query: clean(&asked.query),
            results: Vec::new(),
            counts: FoundCounts::default(),
            untrusted_content: true,
        });
    }
    scope.messages = Some(&keep);
    scope.calendars = Some(calendars);
    scope.contact_sources = Some(sources_seen(backend, gate));
    let found = everywhere::search(backend, &asked.query, &scope).map_err(internal)?;
    let guard = Guard::new(store, gate);
    let line = |text: &str, most: usize| shown_line(text, most);
    let results = found
        .hits
        .iter()
        .filter_map(|h| {
            let kind = match h.kind {
                Kind::Mail => FoundKind::Message,
                Kind::Attachment => FoundKind::Attachment,
                Kind::Event => FoundKind::Event,
                Kind::Task => FoundKind::Task,
                Kind::Contact => FoundKind::Contact,
                // Never for programs.
                Kind::Note => return None,
            };
            let (title, snippet) = match kind {
                FoundKind::Message | FoundKind::Attachment => {
                    guard.hide(&h.title.text, &h.snippet.text)
                }
                _ => (h.title.text.clone(), h.snippet.text.clone()),
            };
            let mut item = FoundItem {
                kind,
                title: line(&title, MAX_EVENT_FIELD_CHARS),
                detail: line(&h.detail, MAX_EVENT_FIELD_CHARS),
                snippet: line(&snippet, MAX_FIND_SNIPPET_CHARS),
                date: (h.when > 0).then_some(h.when),
                all_day: h.all_day,
                id: None,
                part: None,
                uid: None,
                occurrence: None,
            };
            match &h.target {
                Target::Message { id, .. } => item.id = Some(id.clone()),
                Target::Attachment { mail, index } => {
                    item.id = Some(mail.id.clone());
                    item.part = mail.attachments().get(*index).map(|a| a.part);
                }
                Target::Event {
                    uid, occurrence, ..
                } => {
                    item.uid = Some(clean(uid));
                    item.occurrence = *occurrence;
                }
                Target::Task { uid } | Target::Contact { uid } => item.uid = Some(clean(uid)),
                Target::Note { .. } => return None,
            }
            Some(item)
        })
        .collect();
    let count = |k: Kind| found.count(k);
    Ok(Reply::Results {
        query: clean(&asked.query),
        results,
        counts: FoundCounts {
            messages: count(Kind::Mail),
            attachments: count(Kind::Attachment),
            events: count(Kind::Event),
            tasks: count(Kind::Task),
            contacts: count(Kind::Contact),
        },
        untrusted_content: true,
    })
}

#[cfg(test)]
#[path = "finding_tests.rs"]
mod tests;
