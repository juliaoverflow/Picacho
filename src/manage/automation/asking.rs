//! Ask Your Inbox for other programs (`picacho ask`, the MCP tool `ask`): a
//! question answered as the window answers it (`manage::ask`), from what
//! programs may read and nothing more. Messages only where `message get`
//! would give them (an account programs see, a folder not kept from them,
//! never what's kept only in memory), events only of calendars `calendar
//! events` lists with their text (never a zero-access calendar's), never
//! notes, which programs aren't given. Sign-in codes and secrets are
//! hidden before a model reads anything, and again in the answer as the
//! request's tier asks. Needs `read_body`, isn't answered while Picacho is
//! locked, and marks its answer `untrusted_content`: a model wrote it from
//! mail its senders wrote.
//!
//! Nothing is downloaded and no model is downloaded for it. A program
//! cancelling (`Cancel`) stops the model.
use super::calendars::{backend_of, listed};
use super::intelligence::readable_by_programs;
use super::*;
use crate::manage::ask::{self, Target, Within};
use std::collections::HashSet;

fn internal(e: anyhow::Error) -> Reply {
    Reply::failed(Failure::Internal, format!("{e:#}"))
}

/// The answer to `asked`, as the module's notes say.
pub fn ask_inbox(
    host: &dyn Host,
    gate: &Gate,
    asked: &AskRequest,
    watch: &Watch,
) -> Result<Reply, Reply> {
    let store = host.store();
    reading_allowed(store, gate)?;
    let backend = backend_of(host)?;
    let mut info = AnswerInfo {
        question: clean(&asked.question),
        untrusted_content: true,
        ..AnswerInfo::default()
    };
    let reply = |info: AnswerInfo| {
        Ok(Reply::Answer {
            answer: Box::new(info),
        })
    };
    if !ask::enabled(store) {
        info.status = AnswerStatus::Off;
        return reply(info);
    }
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
    let calendars: HashSet<String> = listed(backend, gate)
        .into_iter()
        .filter(|l| !l.zero_access)
        .map(|l| l.calendar.href)
        .collect();
    let within = Within {
        messages: Some(Box::new(|m| {
            only.as_deref().is_none_or(|a| *m.account == *a)
                && readable_by_programs(store, gate, m, &zero_access)
        })),
        // One account's mail asked for: its mail alone.
        calendars: Some(if only.is_some() {
            HashSet::new()
        } else {
            calendars
        }),
        notes: false,
        private: false,
    };
    let answer = match ask::ask(
        backend,
        &asked.question,
        &within,
        watch.cancel().flag(),
        &|_| {},
    ) {
        Ok(answer) => answer,
        Err(e) if e.is::<ask::NoModel>() => {
            info.status = AnswerStatus::NoModel;
            return reply(info);
        }
        Err(e) if crate::manage::summarize::stopped(&e) => {
            return Err(Reply::failed(Failure::Cancelled, ""));
        }
        Err(e) => return Err(Reply::failed(Failure::Unavailable, format!("{e:#}"))),
    };
    if answer.nothing_found {
        info.status = AnswerStatus::NothingFound;
        return reply(info);
    }
    let guard = Guard::new(store, gate);
    let (_, hidden) = guard.hide("", &answer.text);
    let text: String = crate::manage::summarize::text::clean(&clean_text(&hidden))
        .chars()
        .take(MAX_ANSWER_CHARS)
        .collect();
    info.text = Some(text);
    info.grounded = answer.grounded;
    info.read = answer.read;
    info.model = Some(line_of(&answer.engine));
    info.sources = answer
        .sources
        .iter()
        .take(MAX_ANSWER_SOURCES)
        .enumerate()
        .filter_map(|(i, s)| {
            let (title, _) = guard.hide(&s.title, "");
            let mut source = AnswerSource {
                number: i + 1,
                kind: AnswerSourceKind::Message,
                title: line_of(&title),
                who: line_of(&s.who),
                date: s.date,
                id: None,
                part: None,
                page: None,
                uid: None,
            };
            match &s.target {
                Target::Message { id, .. } => source.id = Some(id.clone()),
                Target::Attachment { mail, index, page } => {
                    source.kind = AnswerSourceKind::Attachment;
                    source.id = Some(mail.id.clone());
                    source.part = mail.attachments().get(*index).map(|a| a.part);
                    source.page = page.map(|p| p + 1);
                }
                Target::Event { uid, .. } => {
                    source.kind = AnswerSourceKind::Event;
                    source.uid = Some(clean(uid));
                }
                // Never read for programs.
                Target::Note { .. } => return None,
            }
            Some(source)
        })
        .collect();
    reply(info)
}

#[cfg(test)]
#[path = "asking_tests.rs"]
mod tests;
