//! Drafts for other programs (`picacho draft create`, `draft list`, `draft
//! update`, `draft delete`, `picacho open`): the draft-first way for an
//! agent to write mail. A program writes a draft (a reply with
//! `reply_to`, as Reply or Reply All would start it), reads it back,
//! changes or deletes it, and may hand it to the person
//! (`picacho open LINK`), who reviews it in the window and sends it there.
//! No operation sends: there is none, and what would schedule a draft or
//! put it in the Outbox is never written by a program.
//!
//! Each is done in the answering process through its `Backend`
//! (`Host::backend`), with no window opened for it: the draft is saved in
//! the store, and its copy reaches the server's Drafts folder at the
//! account's next draft sync. Only `open` shows the window.
//!
//! Drafts keep to the request's `Gate` as reading does: they need the
//! `triage_and_drafts` tier, aren't answered while Picacho is locked, and
//! a draft of an account programs don't see, or whose Drafts folder is
//! kept from them, is as one that isn't there (`Failure::NoSuchMessage`).
//! A reply needs a message programs may read; one kept only in memory
//! (encrypted end to end, a zero-access mailbox) is answered without its
//! quote, and a draft to be sent encrypted, or written in a zero-access
//! mailbox, never gives programs what it says (`BodyStatus::KeptInMemory`).
//! Sign-in codes and secrets are hidden in what programs read of a draft
//! (`Guard`), as in a message.
//!
//! Files a program attaches are copied among the draft's own files
//! (`Backend::keep_draft_files`), so a temporary file the program removes
//! afterwards still goes with the draft; those an update no longer names
//! are removed.
//!
//! A draft the person has before them is theirs: one open in a composer
//! (or deleted with Undo still offered), scheduled to send, in the Outbox
//! or being sent is refused as `Failure::DraftInUse` to change or delete.
#![cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
use super::queries::HIDE_MARGIN;
use super::*;
use crate::manage::backend::Backend;
use crate::manage::backend::headless_drafts::{Answering, DraftText};
use crate::manage::model::{Account, Draft, Folder};
use crate::manage::widgets::WidgetAction;
use std::collections::{HashMap, HashSet};

/// The link that opens draft `id` of `account` in the window
/// (`picacho open LINK`).
pub fn draft_link(account: &str, id: &str) -> String {
    WidgetAction::Draft {
        account: account.to_owned(),
        id: id.to_owned(),
    }
    .to_uri()
}

/// The account and draft `link` names, if it's a draft's link.
pub fn draft_of_link(link: &str) -> Option<(String, String)> {
    match WidgetAction::parse(link)? {
        WidgetAction::Draft { account, id } => Some((account, id)),
        _ => None,
    }
}

fn internal(e: anyhow::Error) -> Reply {
    Reply::failed(Failure::Internal, format!("{e:#}"))
}

/// Whether drafts may be written or read now: within `gate`'s tier
/// (`triage_and_drafts`), and not while Picacho is locked.
pub fn drafts_allowed(store: &Store, gate: &Gate) -> Result<(), Reply> {
    gate.admit(DRAFT_CREATE.scope)?;
    if crate::manage::applock::locked_now(store) {
        return Err(Reply::failed(Failure::Locked, ""));
    }
    Ok(())
}

/// Whether programs may reach `account`'s drafts: they see the account,
/// and its Drafts folder isn't kept from them.
fn drafts_seen(gate: &Gate, account: &str) -> bool {
    gate.sees_account(account) && !gate.excludes_mailbox(account, Folder::Drafts.key())
}

/// Draft `id`, where programs may reach it (`drafts_seen`); anything else
/// is as a draft that isn't there.
pub fn visible_draft(store: &Store, gate: &Gate, id: &str) -> Result<Draft, Reply> {
    let id = id.trim();
    let missing = || Reply::failed(Failure::NoSuchMessage, clean(id));
    let d = store.draft(id).map_err(internal)?.ok_or_else(missing)?;
    if !drafts_seen(gate, &d.account) {
        return Err(missing());
    }
    Ok(d)
}

/// The backend `host` answers drafts with.
fn backend_of(host: &dyn Host) -> Result<&Backend, Reply> {
    host.backend()
        .ok_or_else(|| Reply::failed(Failure::Unavailable, ""))
}

/// Where draft `d` is: being sent, scheduled (or in the Outbox), before
/// the person (`in_use`: open in a composer, or deleted with Undo still
/// offered), or waiting in Drafts.
fn state_of(backend: &Backend, d: &Draft, in_use: &HashSet<String>) -> DraftState {
    if backend.sending_scheduled(&d.id) {
        DraftState::Sending
    } else if d.send_at.is_some() || d.outbox.is_some() {
        DraftState::Scheduled
    } else if in_use.contains(&d.id) {
        DraftState::Open
    } else {
        DraftState::Editable
    }
}

/// Draft `d`, if a program may change or delete it now; otherwise the
/// reply saying why not. A window that couldn't say in time which
/// drafts it has open is answered as unavailable.
fn editable(host: &dyn Host, backend: &Backend, d: &Draft) -> Result<(), Reply> {
    let in_use = host
        .drafts_in_use()
        .ok_or_else(|| Reply::failed(Failure::Unavailable, ""))?;
    match state_of(backend, d, &in_use) {
        DraftState::Editable => Ok(()),
        DraftState::Open => Err(Reply::failed(Failure::DraftInUse, "open")),
        DraftState::Scheduled => Err(Reply::failed(Failure::DraftInUse, "scheduled")),
        DraftState::Sending => Err(Reply::failed(Failure::DraftInUse, "sending")),
    }
}

/// What turns drafts into what programs read: the accounts' addresses,
/// which mailboxes are zero access, and the `Guard`.
struct Shower<'a> {
    accounts: &'a [Account],
    zero_access: HashSet<String>,
    guard: Guard,
}

impl<'a> Shower<'a> {
    fn new(store: &Store, gate: &Gate, accounts: &'a [Account]) -> Self {
        Self {
            accounts,
            zero_access: zero_access_accounts(accounts),
            guard: Guard::new(store, gate),
        }
    }

    /// `d` as programs read it, in `state`: its text too within `room`
    /// characters where `room` is given (taken from it).
    fn show(&self, d: &Draft, state: DraftState, room: Option<&mut usize>) -> DraftInfo {
        let account = self.accounts.iter().find(|a| a.id == d.account);
        let kept = d.encrypt || d.smime || self.zero_access.contains(&d.account);
        let reach: String = d
            .body
            .split_whitespace()
            .flat_map(|w| [w, " "])
            .flat_map(str::chars)
            .take(PREVIEW_CHARS + HIDE_MARGIN)
            .collect();
        // Nor its subject: an encrypted message's is hidden as it's sent,
        // and an answer's is the original's, decrypted here.
        let (subject, preview) = if kept {
            (String::new(), String::new())
        } else {
            self.guard.hide(&d.subject, &reach)
        };
        let preview: String = preview.trim_end().chars().take(PREVIEW_CHARS).collect();
        let (body, body_truncated) = match room {
            Some(room) if !kept => {
                let reach: String = d.body.chars().take(*room + HIDE_MARGIN).collect();
                let (_, hidden) = self.guard.hide(&d.subject, &reach);
                let hidden = clean_text(&hidden);
                let given: String = hidden.chars().take(*room).collect();
                let truncated =
                    d.body.chars().nth(*room).is_some() || hidden.chars().nth(*room).is_some();
                *room -= given.chars().count().min(*room);
                (Some(given), truncated)
            }
            _ => (None, false),
        };
        DraftInfo {
            id: d.id.clone(),
            account: d.account.clone(),
            account_email: clean(account.map_or("", |a| a.email.as_str())),
            from: clean(&from_address(d, account)),
            to: clean(&d.to),
            cc: clean(&d.cc),
            bcc: clean(&d.bcc),
            subject: clean(&subject),
            preview: clean(&preview),
            body,
            body_truncated,
            body_status: if kept {
                BodyStatus::KeptInMemory
            } else {
                BodyStatus::Ok
            },
            attachments: d
                .attachments
                .iter()
                .take(MAX_ATTACHMENT_NAMES)
                .map(|p| {
                    let name = p
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    clean(&name).chars().take(MAX_ATTACHMENT_NAME).collect()
                })
                .collect(),
            replying_to: Some(d.original.clone()).filter(|o| !o.is_empty()),
            forwarding: d.forwarding,
            encrypt: d.encrypt || d.smime,
            send_at: d.send_at,
            state,
            untrusted_content: !d.original.is_empty(),
            link: draft_link(&d.account, &d.id),
        }
    }
}

/// The address draft `d` goes from: the alias it's sent as, else the
/// account's other address it names (with its plus tag), else the
/// account's.
fn from_address(d: &Draft, account: Option<&Account>) -> String {
    if !d.send_as.is_empty() {
        return d.send_as.clone();
    }
    let Some(a) = account else {
        return String::new();
    };
    let own = a
        .identities
        .iter()
        .find(|i| i.id == d.identity)
        .map_or(a.email.as_str(), |i| i.email.as_str());
    if d.plus_tag.is_empty() {
        return own.to_owned();
    }
    crate::manage::subaddress::tagged(own, &d.plus_tag).unwrap_or_else(|| own.to_owned())
}

/// What `draft_create` would write from: the account, and the message it
/// answers (with its text to quote), checked as doing it would check.
struct Planned {
    account: Account,
    answering: Option<(crate::manage::model::Mail, bool)>,
}

/// The account `asked` writes from, and the message it answers: one
/// programs may read, whose account is the one `from` names if it names
/// one; else the account `from` names, or the first programs see. Its
/// Drafts must not be kept from programs.
fn plan_create(store: &Store, gate: &Gate, asked: &DraftCreate) -> Result<Planned, Reply> {
    drafts_allowed(store, gate)?;
    let accounts = store.accounts().map_err(internal)?;
    let named = match asked.from.as_deref() {
        Some(key) => Some(
            gate.find(&accounts, key)
                .ok_or_else(|| Reply::failed(Failure::NoSuchAccount, clean(key)))?,
        ),
        None => None,
    };
    let (account, answering) = match &asked.reply_to {
        Some(id) => {
            let m = reading::visible_message(store, gate, id)?;
            let account = accounts
                .iter()
                .find(|a| a.id == m.account)
                .ok_or_else(|| Reply::failed(Failure::NoSuchMessage, clean(id)))?;
            // A reply goes from the account it came to.
            if named.is_some_and(|n| n.id != account.id) {
                return Err(Reply::failed(Failure::BadRequest, "from"));
            }
            (account, Some((m, asked.reply_all)))
        }
        None => (
            named
                .or_else(|| gate.accounts(&accounts).into_iter().next())
                .ok_or_else(|| Reply::failed(Failure::NoSuchAccount, ""))?,
            None,
        ),
    };
    if gate.excludes_mailbox(&account.id, Folder::Drafts.key()) {
        return Err(Reply::failed(Failure::Scope, Folder::Drafts.key()));
    }
    Ok(Planned {
        account: account.clone(),
        answering,
    })
}

/// What a dry run of a draft request checks: everything doing it would,
/// writing nothing.
pub(super) fn plan_draft(host: &dyn Host, gate: &Gate, request: &Request) -> Result<(), Reply> {
    let store = host.store();
    match request {
        Request::DraftCreate(d) => plan_create(store, gate, d).map(drop),
        Request::DraftList(l) => {
            drafts_allowed(store, gate)?;
            l.start()?;
            if let Some(key) = l.account.as_deref() {
                let accounts = store.accounts().map_err(internal)?;
                if gate.find(&accounts, key).is_none() {
                    return Err(Reply::failed(Failure::NoSuchAccount, clean(key)));
                }
            }
            Ok(())
        }
        Request::DraftUpdate(DraftUpdate { id, .. })
        | Request::DraftDelete(DraftRequest { id }) => {
            drafts_allowed(store, gate)?;
            let backend = backend_of(host)?;
            let d = visible_draft(store, gate, id)?;
            editable(host, backend, &d)
        }
        Request::Open(o) => linked_draft(store, gate, &o.link).map(drop),
        _ => Ok(()),
    }
}

/// A new draft, as `asked` says, saved in Drafts (never sent).
pub fn draft_create(host: &dyn Host, gate: &Gate, asked: DraftCreate) -> Result<Reply, Reply> {
    let store = host.store();
    let backend = backend_of(host)?;
    let Planned { account, answering } = plan_create(store, gate, &asked)?;
    let accounts = store.accounts().map_err(internal)?;
    let zero_access = zero_access_accounts(&accounts);
    // The quote comes from what's kept here, never fetched, and never
    // from mail kept only in memory.
    let quote = match &answering {
        Some((m, _)) if !kept_in_memory(store, m, &zero_access, true) => {
            store.readable_text(&m.id).map_err(internal)?
        }
        _ => None,
    };
    let text = DraftText {
        to: asked.to,
        cc: asked.cc,
        bcc: asked.bcc,
        subject: asked.subject,
        body: asked.body,
        attachments: asked.attachments,
    };
    let answer = answering.as_ref().map(|(mail, all)| Answering {
        mail,
        all: *all,
        quote,
    });
    let draft = backend
        .write_draft(&account, answer, text)
        .map_err(internal)?;
    if let Err(e) = store.save_draft(&draft) {
        // Its copies of the files go with it.
        backend.prune_draft_files(&draft.id);
        return Err(internal(e));
    }
    host.drafts_changed(&draft.account);
    let shower = Shower::new(store, gate, &accounts);
    let mut room = MAX_READ_CHARS;
    Ok(Reply::DraftCreated {
        draft: Box::new(shower.show(&draft, DraftState::Editable, Some(&mut room))),
    })
}

/// The drafts programs may reach (one account's, as `asked` names it),
/// newest saved first, a page at a time.
pub fn draft_list(host: &dyn Host, gate: &Gate, asked: &DraftListRequest) -> Result<Reply, Reply> {
    let store = host.store();
    let backend = backend_of(host)?;
    drafts_allowed(store, gate)?;
    let start = asked.start()?;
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
    let skip = start.skipped();
    let limit = asked.limit.clamp(1, MAX_LIST);
    // Ids alone are read for the count: only the page's drafts are read
    // whole.
    let mut seen: HashMap<String, bool> = HashMap::new();
    let mut total = 0;
    let mut page: Vec<String> = Vec::with_capacity(limit);
    store
        .each_draft_key(only.as_deref(), |id, account| {
            let visible = *seen
                .entry(account.to_owned())
                .or_insert_with(|| drafts_seen(gate, account));
            if visible {
                if total >= skip && page.len() < limit {
                    page.push(id.to_owned());
                }
                total += 1;
            }
            true
        })
        .map_err(internal)?;
    let in_use = host.drafts_in_use().unwrap_or_default();
    let shower = Shower::new(store, gate, &accounts);
    let mut budget = MAX_PAGE_BODY_CHARS;
    let mut drafts = Vec::with_capacity(page.len());
    for id in &page {
        // Discarded since it was counted: left out.
        let Some(d) = store.draft(id).map_err(internal)? else {
            continue;
        };
        let state = state_of(backend, &d, &in_use);
        // Texts asked for: each within `MAX_READ_CHARS`, the page's within
        // `MAX_PAGE_BODY_CHARS` (later ones cut shorter, or empty).
        let info = if asked.body {
            let mut room = budget.min(MAX_READ_CHARS);
            let before = room;
            let info = shower.show(&d, state, Some(&mut room));
            budget -= before - room;
            info
        } else {
            shower.show(&d, state, None)
        };
        drafts.push(info);
    }
    let end = skip + page.len();
    let has_more = total > end;
    let next_cursor = has_more.then(|| paging::cursor_at("draft_list", &asked.fingerprint(), end));
    Ok(Reply::Drafts {
        drafts,
        total,
        next_cursor,
        has_more,
    })
}

/// Draft `asked.id` changed as `asked` says, unless the person has it
/// before them; saved (never sent).
pub fn draft_update(host: &dyn Host, gate: &Gate, asked: DraftUpdate) -> Result<Reply, Reply> {
    let store = host.store();
    let backend = backend_of(host)?;
    drafts_allowed(store, gate)?;
    let d = visible_draft(store, gate, &asked.id)?;
    editable(host, backend, &d)?;
    let changed = if asked.is_empty() {
        d
    } else {
        let DraftUpdate {
            to,
            cc,
            bcc,
            subject,
            body,
            attachments,
            ..
        } = asked;
        // The files given, copied among the draft's own before it names
        // them; those it no longer names go once it's saved (or, failing,
        // the copies just made).
        let attachments = match attachments {
            Some(files) => Some(backend.keep_draft_files(&d.id, &files).map_err(internal)?),
            None => None,
        };
        let replaced = attachments.is_some();
        let rewritten = backend.rewrite_draft(&d.id, |d| {
            if let Some(to) = to {
                d.to = to.join(", ");
            }
            if let Some(cc) = cc {
                d.cc = cc.join(", ");
            }
            if let Some(bcc) = bcc {
                d.bcc = bcc.join(", ");
            }
            if let Some(subject) = subject {
                d.subject = subject;
            }
            if let Some(body) = body {
                // A program's text is plain: a formatted draft's HTML
                // would no longer be what it says.
                d.body = body;
                d.formatted = false;
                d.html.clear();
                d.html_source = false;
            }
            if let Some(files) = attachments {
                d.attachments = files;
            }
        });
        if replaced {
            backend.prune_draft_files(&d.id);
        }
        rewritten
            .map_err(internal)?
            .ok_or_else(|| Reply::failed(Failure::NoSuchMessage, clean(&d.id)))?
    };
    host.drafts_changed(&changed.account);
    let accounts = store.accounts().map_err(internal)?;
    let shower = Shower::new(store, gate, &accounts);
    let mut room = MAX_READ_CHARS;
    Ok(Reply::DraftUpdated {
        draft: Box::new(shower.show(&changed, DraftState::Editable, Some(&mut room))),
    })
}

/// Draft `asked.id` deleted here, and its copy on the server at the next
/// draft sync, unless the person has it before them.
pub fn draft_delete(host: &dyn Host, gate: &Gate, asked: &DraftRequest) -> Result<Reply, Reply> {
    let store = host.store();
    let backend = backend_of(host)?;
    drafts_allowed(store, gate)?;
    let d = visible_draft(store, gate, &asked.id)?;
    editable(host, backend, &d)?;
    backend.discard_draft(&d.id).map_err(internal)?;
    host.drafts_changed(&d.account);
    Ok(Reply::DraftDeleted {
        id: d.id,
        account: d.account,
    })
}

/// The draft `link` names, where programs may reach it.
fn linked_draft(store: &Store, gate: &Gate, link: &str) -> Result<Draft, Reply> {
    let (account, id) =
        draft_of_link(link).ok_or_else(|| Reply::failed(Failure::BadRequest, "link"))?;
    let d = visible_draft(store, gate, &id)?;
    if d.account != account {
        return Err(Reply::failed(Failure::NoSuchMessage, clean(&id)));
    }
    Ok(d)
}

/// Opens the draft `asked.link` names in the window for the person to
/// review (once Picacho is unlocked, which `non_interactive` refuses to
/// wait for).
pub fn open(host: &dyn Host, gate: &Gate, asked: &OpenRequest, non_interactive: bool) -> Reply {
    let store = host.store();
    let d = match linked_draft(store, gate, &asked.link) {
        Ok(d) => d,
        Err(reply) => return reply,
    };
    let locked = crate::manage::applock::locked_now(store);
    if non_interactive && locked {
        return Reply::failed(Failure::Locked, "");
    }
    // As the link names it, in the form the window takes.
    if host.open(draft_link(&d.account, &d.id)) {
        Reply::Opened {
            waits_for_unlock: locked,
        }
    } else {
        Reply::failed(Failure::Unavailable, "")
    }
}

#[cfg(test)]
#[path = "drafts_tests.rs"]
mod tests;
