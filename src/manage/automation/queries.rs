//! The answers that need only the store: unread counts (`unread`, or
//! the widgets' snapshot), searches (`search`) and locking with no window.
//! Each keeps to its request's `Gate`: the accounts programs see, the
//! folders kept from them, and what its tier lets them read.
use super::*;
use crate::manage::model::{Account, Folder, Mail};
use crate::manage::summarize::text::{self, Shape};
use std::collections::HashSet;

/// Unread inbox mail: every account's (`account` `None`), or one's, of
/// those programs see. An account whose inbox is kept from programs isn't
/// counted; asked for by name, it is refused as such (`Failure::Scope`).
pub fn unread(store: &Store, gate: &Gate, account: Option<&str>) -> Result<Reply, Reply> {
    gate.admit(UNREAD.scope)?;
    let internal = |e: anyhow::Error| Reply::failed(Failure::Internal, format!("{e:#}"));
    let accounts = store.accounts().map_err(internal)?;
    let inbox = Folder::Inbox.key();
    let chosen: Vec<&Account> = match account {
        Some(key) => {
            let a = gate
                .find(&accounts, key)
                .ok_or_else(|| Reply::failed(Failure::NoSuchAccount, clean(key)))?;
            if gate.excludes_mailbox(&a.id, inbox) {
                return Err(Reply::failed(Failure::Scope, inbox));
            }
            vec![a]
        }
        None => gate
            .accounts(&accounts)
            .into_iter()
            .filter(|a| !gate.excludes_mailbox(&a.id, inbox))
            .collect(),
    };
    // As the widgets and the tray count: the workspace on shows them.
    let workspaces = crate::manage::workspaces::Workspaces::load(store);
    let current = workspaces.current_at(&chrono::Local::now());
    let all_ids: Vec<String> = accounts.iter().map(|a| a.id.clone()).collect();
    let mut report = UnreadReport::default();
    let control = crate::manage::inbox_control::InboxControl::load(store);
    for a in chosen {
        // From the `unread` index: the inbox's unread rows alone, without
        // what waits for its delivery (`delivery`), as the widgets count.
        let unread =
            crate::manage::delivery::inbox_unread_with(store, &control, &a.id).map_err(internal)?;
        let shown = current.is_none_or(|w| w.shows_account_among(&a.id, &all_ids));
        if shown || account.is_some() {
            report.total = report.total.saturating_add(unread);
        }
        report.accounts.push(AccountUnread {
            id: a.id.clone(),
            email: clean(&a.email),
            name: clean(&label(a)),
            unread,
            shown,
        });
    }
    Ok(Reply::Unread(report))
}

/// The same from the widgets' snapshot (`widgets::read_cached`), for when
/// Picacho isn't running: nothing changes the mail then, so it is as the
/// store would say, without opening it (and its keychain). `gate` is the
/// snapshot's (`Gate::from_snapshot`): only the accounts it lets programs
/// count are.
pub fn unread_from_snapshot(
    snapshot: &crate::manage::widgets::Snapshot,
    gate: &Gate,
    account: Option<&str>,
) -> Result<Reply, Reply> {
    gate.admit(UNREAD.scope)?;
    let summaries: Vec<&crate::manage::widgets::AccountSummary> = snapshot
        .accounts
        .iter()
        .filter(|a| gate.sees_account(&a.id))
        .collect();
    let chosen: Vec<&crate::manage::widgets::AccountSummary> = match account {
        Some(key) => {
            let key = key.trim();
            let lower = key.to_lowercase();
            let found = summaries
                .iter()
                .find(|a| a.id == key)
                .or_else(|| summaries.iter().find(|a| a.email.eq_ignore_ascii_case(key)))
                .or_else(|| {
                    let mut named = summaries
                        .iter()
                        .filter(|a| a.name.trim().to_lowercase() == lower);
                    match (named.next(), named.next()) {
                        (Some(a), None) => Some(a),
                        _ => None,
                    }
                });
            vec![*found.ok_or_else(|| Reply::failed(Failure::NoSuchAccount, clean(key)))?]
        }
        None => summaries.clone(),
    };
    let accounts: Vec<AccountUnread> = chosen
        .into_iter()
        .map(|a| AccountUnread {
            id: a.id.clone(),
            email: clean(&a.email),
            name: clean(&a.name),
            unread: a.unread,
            shown: a.shown,
        })
        .collect();
    // The snapshot's total is every account's the workspace shows: those
    // programs don't see are taken out of it.
    let total = match account {
        Some(_) => accounts.iter().map(|a| a.unread).sum(),
        None if summaries.len() == snapshot.accounts.len() => snapshot.total_unread,
        None => accounts
            .iter()
            .filter(|a| a.shown)
            .map(|a| a.unread)
            .fold(0usize, usize::saturating_add),
    };
    Ok(Reply::Unread(UnreadReport { total, accounts }))
}

/// Whether search `asked` may show mail now: within `gate`'s tier (a
/// search by what mail says, its words, `body:`, attachments' names or
/// the kinds of mail worked out from its text, needs `read_body`, as
/// results' text does), and not while Picacho is locked (in a process with
/// no window, while the lock is on at all).
pub fn search_allowed(store: &Store, gate: &Gate, asked: &SearchRequest) -> Result<(), Reply> {
    gate.admit(SEARCH.scope)?;
    if asked.body || crate::manage::search::Search::parse(&asked.query).reads_contents() {
        gate.admit(Scope::ReadBody)?;
    }
    if crate::manage::applock::locked_now(store) {
        return Err(Reply::failed(Failure::Locked, ""));
    }
    Ok(())
}

/// Characters past a text's cut that hiding sign-in codes and secrets
/// reads, so one at the cut is recognized whole and isn't left half shown.
pub(super) const HIDE_MARGIN: usize = 64;

/// Mail matching `asked`, newest first, from this computer's cache: the
/// message list's search (`manage::search`), across the accounts programs
/// see, leaving out the folders kept from them; the page `asked` starts
/// (`SearchRequest::start`: the first, after an offset, or after the
/// message a cursor names), with the cursor for the next.
///
/// Words match as in the message list: anywhere in a subject, a sender or
/// a preview, or at a word's start in the text (the local full-text
/// index). What the index finds is read first; then every other message
/// is looked through a batch at a time, those whose stored JSON can't hold
/// the words passed over unparsed. Either way no more than four times the results looked at (those an offset
/// skips, the page and one more) and a batch are kept in memory: twice as
/// many are kept to the end, so those left out there (encrypted, by their
/// saved source) leave enough. A cursor costs nothing more however deep
/// its page: what comes before it is passed over as it's read, only a
/// hash of each kept (`Tally`), so a copy of a message a page before
/// showed isn't shown again whatever its date. Every match is counted as
/// it's read, for `total`.
///
/// Below `read_body`, results carry no preview. Mail Picacho keeps only in
/// memory (`kept_in_memory`) never shows a preview or text, and isn't
/// found by what it says. Subjects, previews and texts have their sign-in
/// codes and secrets hidden as Settings asks (`Guard`).
pub fn search(store: &Store, gate: &Gate, asked: &SearchRequest) -> Result<Reply, Reply> {
    search_allowed(store, gate, asked)?;
    let start = asked.start()?;
    let internal = |e: anyhow::Error| Reply::failed(Failure::Internal, format!("{e:#}"));
    let accounts = store.accounts().map_err(internal)?;
    let wanted: HashSet<String> = match &asked.account {
        Some(key) => {
            let a = gate
                .find(&accounts, key)
                .ok_or_else(|| Reply::failed(Failure::NoSuchAccount, clean(key)))?;
            HashSet::from([a.id.clone()])
        }
        None => gate
            .accounts(&accounts)
            .into_iter()
            .map(|a| a.id.clone())
            .collect(),
    };
    if wanted.is_empty() {
        return Ok(Reply::Found {
            messages: Vec::new(),
            next_cursor: None,
            has_more: false,
            total: Some(0),
        });
    }
    let previews = gate.scope() >= Scope::ReadBody;
    let zero_access = zero_access_accounts(&accounts);
    let search = crate::manage::search::Search::parse(&asked.query).with_accounts(&accounts);
    // Matched by what mail says: mail kept only in memory is left out, so
    // whether it matched says nothing of it.
    let by_contents = search.reads_contents();
    // A search naming a folder looks there (Trash, Junk…); others leave out
    // what All Mail leaves out, and what's thrown away.
    let any_folder = asked.all_folders || search.required_folder().is_some();
    let hits = if search.wants_text_lookup() {
        let mut hits = search
            .look_up_text(
                &mut |with, without| store.search_texts(with, without, MAX_CANDIDATES),
                &mut |phrase| {
                    store
                        .body_text_matches(std::slice::from_ref(&phrase.to_owned()), MAX_CANDIDATES)
                },
            )
            .map_err(internal)?;
        // And by meaning, where Local AI's search model is on: what it
        // finds matches as what holds the words does.
        if crate::manage::local_ai::semantic_enabled(store)
            && crate::manage::local_ai::SEARCH.is_installed(store)
        {
            let scope = crate::manage::semantic::Scope {
                accounts: Some(wanted.clone()),
                ..Default::default()
            };
            let words = search.text_terms().0.join(" ");
            // The words still find their mail where the model can't.
            if let Ok(found) = crate::manage::semantic::search_with_model(store, &words, scope) {
                hits.add_similar(found.ids);
            }
        }
        Some(hits)
    } else {
        None
    };
    let limit = asked.limit.clamp(1, MAX_RESULTS);
    let skip = start.skipped();
    // Those an offset skips, the page, and one more to tell whether there
    // are more.
    let window = skip.saturating_add(limit).saturating_add(1);
    let after = match &start {
        Start::After { date, id } => Some((*date, id.as_str())),
        Start::First | Start::Offset(_) => None,
    };
    // Every match counted once, and those at or before the cursor noted,
    // so their copies after it (a message under several of Gmail's labels,
    // whatever their dates) aren't shown again.
    let mut tally = Tally::new();
    let keeps = |m: &Mail| {
        wanted.contains(&*m.account)
            && (any_folder || !matches!(m.folder, Folder::Junk | Folder::Trash | Folder::Drafts))
            && !gate.excludes(m)
            && !(by_contents && kept_in_memory(store, m, &zero_access, false))
            && search.matches_with_text(m, hits.as_ref())
    };
    let mut kept: Vec<Mail> = Vec::new();
    // Matches were left out to keep within bounds: there are more than
    // those kept.
    let mut cut = false;
    // Those the index (or the search model) found: every match holds the
    // words all of the search needs, at a word's start in its text.
    let candidates = hits.as_ref().and_then(|h| h.candidates());
    if let Some(candidates) = &candidates {
        let ids: Vec<String> = candidates.iter().cloned().collect();
        // As many as the index is asked for: more may match.
        tally.unknown |= ids.len() >= MAX_CANDIDATES;
        for chunk in ids.chunks(500) {
            for m in store.summaries_by_ids(chunk).map_err(internal)? {
                if keeps(&m) {
                    tally.count(&m);
                    place(m, after, &mut kept, &mut tally);
                }
            }
            if kept.len() > 4 * window {
                cut |= newest(&mut kept, 2 * window);
            }
        }
    }
    // Then every other message, as the message list matches: a word
    // anywhere in a subject, a sender or a preview ("voice" finds
    // "invoice"), which the index (whole words, by their start) doesn't
    // find. Rows are passed over unparsed unless their account and folder
    // are asked for and their stored JSON holds each word all of the
    // search needs (`Search::words_in_json`).
    let words = search.words_in_json();
    let (junk, trash, drafts) = (
        Folder::Junk.key(),
        Folder::Trash.key(),
        Folder::Drafts.key(),
    );
    let mut worth_reading = |id: &str, account: &str, folder: &str, data: &str| {
        wanted.contains(account)
            && (any_folder || (folder != junk && folder != trash && folder != drafts))
            && candidates.as_ref().is_none_or(|c| !c.contains(id))
            && words
                .iter()
                .all(|w| crate::manage::search::holds_text(data, w))
    };
    let mut from = 0;
    loop {
        let (batch, next) = store
            .summaries_batch(from, SCAN_BATCH, &mut worth_reading)
            .map_err(internal)?;
        if next == from {
            break;
        }
        for m in batch {
            if keeps(&m) {
                tally.count(&m);
                place(m, after, &mut kept, &mut tally);
            }
        }
        if kept.len() > 4 * window {
            cut |= newest(&mut kept, 2 * window);
        }
        from = next;
    }
    newest(&mut kept, usize::MAX);
    if !tally.before.is_empty() {
        kept.retain(|m| !tally.shown_before(m));
    }
    let emails: std::collections::HashMap<&str, &str> = accounts
        .iter()
        .map(|a| (a.id.as_str(), a.email.as_str()))
        .collect();
    let guard = Guard::new(store, gate);
    let bodies = asked.body;
    let preview_chars = asked
        .max_body_chars
        .map_or(PREVIEW_CHARS, |n| n.min(PREVIEW_CHARS));
    let body_chars = asked
        .max_body_chars
        .unwrap_or(DEFAULT_BODY_CHARS)
        .clamp(1, MAX_BODY_CHARS);
    let mut body_budget = MAX_PAGE_BODY_CHARS;
    let mut skipped = 0;
    let mut has_more = false;
    // The last result looked at, shown or passed over: the next page
    // starts after it.
    let mut last: Option<(i64, String)> = None;
    let mut messages = Vec::with_capacity(limit.min(kept.len()));
    for m in kept {
        let on_page = skipped >= skip;
        if on_page && messages.len() >= limit {
            // One more that would be shown, unless kept in memory: looked
            // at as it would be.
            if !(by_contents && kept_in_memory(store, &m, &zero_access, true)) {
                has_more = true;
                break;
            }
            continue;
        }
        // Its saved source is read only for what would be shown or was
        // matched by what it says: at most the results looked at.
        let in_memory = (by_contents || (on_page && (previews || bodies)))
            && kept_in_memory(store, &m, &zero_access, true);
        last = Some((m.date, m.id.clone()));
        if by_contents && in_memory {
            // Matched only as far as its summary tells: not a match.
            tally.passed_over += 1;
            continue;
        }
        if !on_page {
            skipped += 1;
            continue;
        }
        // Its text as a reader sees it (`untrusted_text`), read once for
        // its preview and its body, and only where one is given: never
        // what its HTML hides.
        let wants_body = bodies && body_budget > 0;
        let read = if (previews || wants_body) && !in_memory {
            untrusted_text(store, &m.id).map_err(internal)?
        } else {
            None
        };
        let shown = match &read {
            _ if !previews || in_memory => String::new(),
            // The snippet sync made of HTML holds what it hides (a
            // preheader, instructions for machines): made again of what's
            // seen.
            Some(read) if read.html => preview_of(&read.fresh),
            _ => text::clean(&m.snippet),
        };
        // Hidden before it's cut, so a code at the cut isn't left half
        // shown and unrecognized.
        let (subject, preview) = guard.hide(&m.subject, &shown);
        let preview: String = preview.chars().take(preview_chars).collect();
        let (body, body_truncated) = if bodies && !in_memory {
            let room = body_chars.min(body_budget);
            if room == 0 {
                // The page's text is all given: the rest go without.
                (Some(String::new()), true)
            } else {
                let text = read.as_ref().map_or("", |read| read.whole.as_str());
                let reach: String = text.chars().take(room + HIDE_MARGIN).collect();
                let (_, hidden) = guard.hide(&m.subject, &reach);
                let hidden = clean_text(&hidden);
                let given: String = hidden.chars().take(room).collect();
                let truncated =
                    text.chars().nth(room).is_some() || hidden.chars().nth(room).is_some();
                body_budget -= given.chars().count().min(body_budget);
                (Some(given), truncated)
            }
        } else {
            (None, false)
        };
        messages.push(Found {
            link: crate::manage::system_search::link(&m.account, &m.id),
            account_email: clean(emails.get(m.account.as_str()).copied().unwrap_or_default()),
            mailbox: clean(&m.mailbox().key()),
            date: m.date,
            from: shown_header(&m.from),
            sender: shown_header(&m.sender),
            subject: shown_header(&subject),
            preview: shown_header(&preview),
            unread: m.unread,
            starred: m.starred,
            id: m.id,
            account: m.account.to_string(),
            body,
            body_truncated,
        });
    }
    // Matches left out to keep within bounds lie beyond those looked at.
    let has_more = has_more || cut;
    let next_cursor = last
        .filter(|_| has_more)
        .map(|(date, id)| paging::cursor_after("search", &asked.fingerprint(), date, &id));
    Ok(Reply::Found {
        messages,
        has_more: next_cursor.is_some(),
        next_cursor,
        total: tally.total(),
    })
}

/// The most messages a search counts (`Tally`), and notes before a
/// cursor: a few megabytes of hashes at most.
pub const MAX_COUNTED: usize = 200_000;

/// What a search tells of all its matches as it reads them, whatever page
/// it gives: how many there are, each message once, and which came at or
/// before its cursor. Messages are told apart by their account and
/// Message-ID, hashed with keys of this search's own (so mail can't be
/// written to collide with other mail), at most `MAX_COUNTED` of each.
pub(super) struct Tally {
    keys: std::collections::hash_map::RandomState,
    /// The messages matched with a Message-ID.
    seen: HashSet<u64>,
    /// Matches without one: each counted, never told apart.
    without_id: usize,
    /// Matches a page passed over (`kept_in_memory` by their saved source).
    passed_over: usize,
    /// The messages matched at or before the cursor.
    before: HashSet<u64>,
    /// More matched than `MAX_COUNTED`, or more may have than were read.
    unknown: bool,
}

impl Tally {
    pub(super) fn new() -> Self {
        Self {
            keys: Default::default(),
            seen: HashSet::new(),
            without_id: 0,
            passed_over: 0,
            before: HashSet::new(),
            unknown: false,
        }
    }

    /// `m`'s account and Message-ID, hashed; `None` without a Message-ID.
    fn key(&self, m: &Mail) -> Option<u64> {
        use std::hash::BuildHasher as _;
        (!m.message_id.is_empty()).then(|| self.keys.hash_one((&m.account, &m.message_id)))
    }

    /// Counts match `m`.
    pub(super) fn count(&mut self, m: &Mail) {
        match self.key(m) {
            None => self.without_id += 1,
            Some(key) if self.seen.len() < MAX_COUNTED => {
                self.seen.insert(key);
            }
            Some(key) => self.unknown |= !self.seen.contains(&key),
        }
    }

    /// Notes match `m`, which comes at or before the cursor.
    pub(super) fn note_before(&mut self, m: &Mail) {
        if let Some(key) = self.key(m)
            && self.before.len() < MAX_COUNTED
        {
            self.before.insert(key);
        }
    }

    /// Whether a copy of `m` came at or before the cursor: a page before
    /// showed the message.
    pub(super) fn shown_before(&self, m: &Mail) -> bool {
        self.key(m).is_some_and(|key| self.before.contains(&key))
    }

    /// How many messages match, where that can be told.
    pub(super) fn total(&self) -> Option<usize> {
        (!self.unknown)
            .then(|| (self.seen.len() + self.without_id).saturating_sub(self.passed_over))
    }
}

/// A message's text as a reader sees it, for a search's results: its
/// HTML sanitized as `message_get` reads it (`text::untrusted_body`: no
/// scripts, styles or anything hidden, at most `text::SOURCE_BYTES` of
/// it read), else its plain text, cleaned of invisible characters either
/// way.
struct UntrustedText {
    /// It was read from HTML.
    html: bool,
    /// All of it, quotes too (a result's `body`).
    whole: String,
    /// Without the quoted message and signature (its preview).
    fresh: String,
}

/// Message `id`'s `UntrustedText`; `None` where it isn't here.
fn untrusted_text(store: &Store, id: &str) -> anyhow::Result<Option<UntrustedText>> {
    let Some(full) = store.readable_message(id)? else {
        return Ok(None);
    };
    let html = full.html.as_deref().is_some_and(|h| !h.trim().is_empty());
    let whole = text::untrusted_body(&full, Shape::Text, true).text;
    let fresh = if html {
        text::plain_new_text(&whole)
    } else {
        String::new()
    };
    Ok(Some(UntrustedText { html, whole, fresh }))
}

/// A preview made of `text`: its first words on one line, as sync makes
/// a snippet.
fn preview_of(text: &str) -> String {
    let mut preview = String::new();
    for word in text.split_whitespace() {
        if preview.chars().count() >= PREVIEW_CHARS {
            break;
        }
        if !preview.is_empty() {
            preview.push(' ');
        }
        preview.push_str(word);
    }
    preview
}

/// A result's header (its sender, subject, preview) as given: one line,
/// without control characters or what hides or reorders text (zero-width
/// characters, bidirectional overrides, Unicode tags).
fn shown_header(text: &str) -> String {
    let line = text::clean(&clean(text));
    if line.contains('\n') {
        line.split_whitespace().collect::<Vec<_>>().join(" ")
    } else {
        line
    }
}

/// Keeps `m` (a match) in `kept`, unless it comes at or before the
/// message `after` names (a cursor's: date and id), newest first: then
/// it's noted in `tally`, so its copies after the cursor aren't shown.
fn place(m: Mail, after: Option<(i64, &str)>, kept: &mut Vec<Mail>, tally: &mut Tally) {
    match after {
        Some((date, id)) if !(m.date < date || (m.date == date && m.id.as_str() < id)) => {
            tally.note_before(&m);
        }
        _ => kept.push(m),
    }
}

/// Keeps the newest `limit` of `mail`, newest first, each message once
/// (a message under several of Gmail's labels is in several folders).
/// Whether any were left out to keep to `limit`.
fn newest(mail: &mut Vec<Mail>, limit: usize) -> bool {
    mail.sort_by(|a, b| b.date.cmp(&a.date).then_with(|| b.id.cmp(&a.id)));
    let mut seen = HashSet::new();
    mail.retain(|m| {
        m.message_id.is_empty() || seen.insert((m.account.clone(), m.message_id.clone()))
    });
    let cut = mail.len() > limit;
    mail.truncate(limit);
    cut
}

/// Locks Picacho where no window is open: nothing is shown, and the
/// window opens locked, so only what the lock forgets is forgotten (the
/// security keys' PINs, private keys kept parsed).
pub fn lock_without_window(store: &Store) -> Reply {
    if !crate::manage::applock::LockSettings::load(store).enabled() {
        return Reply::failed(Failure::LockOff, "");
    }
    crate::manage::hardware::forget_pins();
    crate::manage::openpgp::forget_parsed_secrets();
    Reply::Locked { was_locked: true }
}
