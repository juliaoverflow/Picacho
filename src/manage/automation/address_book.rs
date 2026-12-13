//! Contacts for other programs (`picacho contacts search`, `contacts
//! get`): the address book kept here (every contacts source's cards, as
//! the composer's suggestions and Contacts read them), read from the store
//! alone; nothing is fetched or asked of a directory for a program.
//!
//! They need `read_body`, aren't answered while Picacho is locked, and keep
//! to the request's `Gate`: a contacts source signed in as an account
//! programs don't see is left out, and so is a zero-access one (Proton,
//! Pinal Mail), whose cards are kept end-to-end encrypted on its server.
//! A card's photo is never given (`has_photo` says it has one), its note
//! has sign-in codes and secrets hidden (`Guard`), and every field is one
//! line (a note and addresses aside) and cut (`MAX_CONTACT_FIELD_CHARS`,
//! `MAX_CONTACT_LIST`, `MAX_CONTACT_NOTE_CHARS`, `MAX_GROUP_MEMBERS`).
#![cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
use super::calendars::pim_read_allowed;
use super::extracts::page_of;
use super::*;
use crate::manage::backend::Backend;
use crate::manage::backend::contacts::AddressBook;
use crate::sync::carddav::Card;
use std::collections::{HashMap, HashSet};

/// The backend `host` answers contacts with.
fn backend_of(host: &dyn Host) -> Result<&Backend, Reply> {
    host.backend()
        .ok_or_else(|| Reply::failed(Failure::Unavailable, ""))
}

/// The contacts sources programs see (ids, `""` for the first): this
/// computer's cards, and sources neither signed in as an account they
/// don't see nor zero access.
pub(super) fn sources_seen(backend: &Backend, gate: &Gate) -> HashSet<String> {
    backend
        .contacts_source_ids()
        .into_iter()
        .filter(|id| {
            backend.in_contacts_source(id, || match backend.contacts_server() {
                None => true,
                Some(server) => {
                    server.account().is_none_or(|a| gate.sees_account(a))
                        && server.proton_account.is_empty()
                        && server.pinal_account.is_empty()
                }
            })
        })
        .collect()
}

/// `text` as one line for programs, cut to `MAX_CONTACT_FIELD_CHARS`.
fn line(text: &str) -> String {
    reading::header(text)
        .0
        .chars()
        .take(MAX_CONTACT_FIELD_CHARS)
        .collect()
}

/// `list` as programs read it: each one line, the empty left out, at most
/// `most`.
fn lines(list: &[String], most: usize) -> Vec<String> {
    list.iter()
        .map(|t| line(t))
        .filter(|t| !t.is_empty())
        .take(most)
        .collect()
}

/// Where each card is: the address books, and each source's name.
struct Places {
    books: Vec<AddressBook>,
    labels: HashMap<String, String>,
}

impl Places {
    fn new(backend: &Backend, sources: &HashSet<String>) -> Self {
        Self {
            books: backend.address_book_list(),
            labels: sources
                .iter()
                .map(|id| (id.clone(), backend.contacts_source_label(id)))
                .collect(),
        }
    }

    /// The address book `card` of `source` is in, and its account.
    fn of(&self, source: &str, card: &Card) -> (String, String) {
        let book = Backend::book_of(&self.books, source, card)
            .map(|b| line(&b.name))
            .unwrap_or_default();
        let account = self.labels.get(source).map(|l| line(l)).unwrap_or_default();
        (book, account)
    }
}

/// `card` of `source` as a search lists it.
fn info(places: &Places, source: &str, card: &Card) -> ContactInfo {
    let (address_book, account) = places.of(source, card);
    ContactInfo {
        id: clean(&card.uid),
        name: line(&card.name),
        emails: lines(&card.emails, MAX_CONTACT_LIST),
        phones: lines(&card.phones, MAX_CONTACT_LIST),
        org: line(&card.org),
        title: line(&card.title),
        nicknames: lines(&card.nicknames, MAX_CONTACT_LIST),
        group: card.group,
        address_book,
        account,
    }
}

/// `card` of `source` as programs read it whole.
fn card_of(places: &Places, guard: &Guard, source: &str, card: &Card) -> ContactCard {
    let (address_book, account) = places.of(source, card);
    let (_, note) = guard.hide(&card.name, &card.note);
    ContactCard {
        id: clean(&card.uid),
        name: line(&card.name),
        kind: line(&card.kind),
        group: card.group,
        members: card
            .members
            .iter()
            .map(|m| clean(m))
            .filter(|m| !m.is_empty())
            .take(MAX_GROUP_MEMBERS)
            .collect(),
        emails: lines(&card.emails, MAX_CONTACT_LIST),
        phones: lines(&card.phones, MAX_CONTACT_LIST),
        org: line(&card.org),
        title: line(&card.title),
        nicknames: lines(&card.nicknames, MAX_CONTACT_LIST),
        pronouns: lines(&card.pronouns, MAX_CONTACT_LIST),
        addresses: lines(&card.addresses, MAX_CONTACT_LIST),
        birthday: line(&card.birthday),
        anniversary: line(&card.anniversary),
        urls: lines(&card.urls, MAX_CONTACT_LIST),
        impps: lines(&card.impps, MAX_CONTACT_LIST),
        related: card
            .related
            .iter()
            .map(|(kind, value)| RelatedInfo {
                kind: line(kind),
                value: line(value),
            })
            .filter(|r| !r.value.is_empty())
            .take(MAX_CONTACT_LIST)
            .collect(),
        note: crate::manage::summarize::text::clean(&clean_text(&note))
            .chars()
            .take(MAX_CONTACT_NOTE_CHARS)
            .collect(),
        has_photo: !card.photo.trim().is_empty(),
        address_book,
        account,
    }
}

/// The contacts programs see that `asked` finds, by name, a page at a
/// time.
pub fn contacts_search(
    host: &dyn Host,
    gate: &Gate,
    asked: &ContactsSearchRequest,
) -> Result<Reply, Reply> {
    pim_read_allowed(host.store(), gate, CONTACTS_SEARCH.scope)?;
    let backend = backend_of(host)?;
    let start = asked.start()?;
    let sources = sources_seen(backend, gate);
    let found = backend.find_contacts(&asked.query, |id| sources.contains(id));
    let places = Places::new(backend, &sources);
    let (contacts, next_cursor, has_more) = page_of(
        &found,
        &start,
        asked.limit,
        CONTACTS_SEARCH.command,
        &asked.fingerprint(),
        |(source, card)| info(&places, source, card),
    );
    Ok(Reply::Contacts {
        contacts,
        total: found.len(),
        next_cursor,
        has_more,
    })
}

/// What a dry run of `contacts get` checks: that programs may read the
/// contact now.
pub(super) fn plan_get(host: &dyn Host, gate: &Gate, asked: &ContactRequest) -> Result<(), Reply> {
    pim_read_allowed(host.store(), gate, CONTACTS_GET.scope)?;
    let backend = backend_of(host)?;
    let sources = sources_seen(backend, gate);
    backend
        .contact_in(&asked.id, |id| sources.contains(id))
        .map(drop)
        .ok_or_else(|| Reply::failed(Failure::NoSuchContact, clean(&asked.id)))
}

/// The contact `asked.id` names, where programs may read it.
pub fn contacts_get(host: &dyn Host, gate: &Gate, asked: &ContactRequest) -> Result<Reply, Reply> {
    let store = host.store();
    pim_read_allowed(store, gate, CONTACTS_GET.scope)?;
    let backend = backend_of(host)?;
    let sources = sources_seen(backend, gate);
    let (source, card) = backend
        .contact_in(&asked.id, |id| sources.contains(id))
        .ok_or_else(|| Reply::failed(Failure::NoSuchContact, clean(&asked.id)))?;
    let places = Places::new(backend, &sources);
    let guard = Guard::new(store, gate);
    Ok(Reply::Contact {
        contact: Box::new(card_of(&places, &guard, &source, &card)),
    })
}

#[cfg(test)]
#[path = "address_book_tests.rs"]
mod tests;
