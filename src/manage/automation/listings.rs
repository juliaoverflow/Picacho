//! What programs discover before they ask for mail: how Picacho is now
//! (`status`), and the accounts, folders and workspaces they may name
//! (`accounts`, `folders`, `workspaces`), each list a page at a time
//! (`paging`). Every answer keeps to its request's `Gate`: accounts
//! programs don't see, and folders kept from them, are never listed, nor
//! named in a workspace.
#![cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
use super::*;
use crate::manage::model::{Account, Folder, Mailbox, Provider};
use crate::manage::workspaces::Workspaces;

fn internal(e: anyhow::Error) -> Reply {
    Reply::failed(Failure::Internal, format!("{e:#}"))
}

/// How Picacho is now, as `answerer` (the process answering) sees it: the
/// lock, the database's encryption and what programs may do, for anyone
/// the policy lets ask (it needs no tier, so a program refused something
/// can tell why); the accounts programs see, their unread mail and the
/// workspace on only where `gate` lets programs count mail.
pub fn status(store: &Store, gate: &Gate, answerer: Answerer) -> Result<Reply, Reply> {
    gate.admit(STATUS.scope)?;
    let lock = crate::manage::applock::LockSettings::load(store);
    let (accounts, unread, workspace) = if gate.admit(Scope::ReadMetadata).is_ok() {
        let all = store.accounts().map_err(internal)?;
        let seen = gate.accounts(&all).len();
        let total = match super::unread(store, gate, None)? {
            Reply::Unread(report) => report.total,
            _ => 0,
        };
        let workspace = Workspaces::load(store)
            .current()
            .map(|w| clean(w.name.trim()));
        (Some(seen), Some(total), workspace)
    } else {
        (None, None, None)
    };
    Ok(Reply::Status(StatusReport {
        version: env!("CARGO_PKG_VERSION").to_owned(),
        protocol: PROTOCOL,
        schema_version: SCHEMA_VERSION,
        answered_by: answerer,
        app_lock: lock.enabled(),
        locked: crate::manage::applock::locked_now(store),
        database_encrypted: store.encrypted(),
        scope: gate.scope(),
        paused: gate.paused(),
        blocked_by_policy: gate.blocked_by_policy().map(str::to_owned),
        accounts,
        unread,
        workspace,
    }))
}

/// The same from the widgets' snapshot, for the command line while
/// Picacho isn't running (it answers then, `Answerer::CommandLine`):
/// nothing changes meanwhile, so it says what the store would, without
/// opening it (and its keychain). `gate` is the snapshot's
/// (`Gate::from_snapshot`). `None` for a snapshot from before it says
/// enough (`SnapshotGate::status`).
pub fn status_from_snapshot(
    snapshot: &crate::manage::widgets::Snapshot,
    gate: &Gate,
) -> Option<Result<Reply, Reply>> {
    let said = snapshot.automation.as_ref()?.status.as_ref()?;
    if let Err(refused) = gate.admit(STATUS.scope) {
        return Some(Err(refused));
    }
    let (accounts, unread, workspace) = if gate.admit(Scope::ReadMetadata).is_ok() {
        let total = match super::unread_from_snapshot(snapshot, gate, None) {
            Ok(Reply::Unread(report)) => report.total,
            Ok(_) => 0,
            Err(refused) => return Some(Err(refused)),
        };
        let workspace = Some(clean(snapshot.workspace.trim())).filter(|w| !w.is_empty());
        (Some(said.accounts), Some(total), workspace)
    } else {
        (None, None, None)
    };
    Some(Ok(Reply::Status(StatusReport {
        version: env!("CARGO_PKG_VERSION").to_owned(),
        protocol: PROTOCOL,
        schema_version: SCHEMA_VERSION,
        answered_by: Answerer::CommandLine,
        app_lock: said.app_lock,
        // No window was unlocked in this process: locked while the lock is
        // on, as `applock::locked_now` says here.
        locked: said.app_lock,
        database_encrypted: said.database_encrypted,
        scope: gate.scope(),
        paused: gate.paused(),
        blocked_by_policy: gate.blocked_by_policy().map(str::to_owned),
        accounts,
        unread,
        workspace,
    })))
}

/// How Picacho reaches accounts of `provider`, as programs read it.
fn provider_name(provider: Provider) -> &'static str {
    match provider {
        Provider::Gmail => "gmail",
        Provider::Outlook => "outlook",
        Provider::Imap => "imap",
        Provider::Pop3 => "pop3",
        Provider::Proton => "proton",
        Provider::Jmap => "jmap",
        Provider::Ews => "ews",
        Provider::Tuta => "tuta",
    }
}

/// A page of the accounts programs see, in the sidebar's order. Only the
/// page's accounts have their unread mail counted.
pub fn accounts(store: &Store, gate: &Gate, asked: &ListRequest) -> Result<Reply, Reply> {
    gate.admit(ACCOUNTS.scope)?;
    let command = ACCOUNTS.command;
    let start = asked.start(command)?;
    let all = store.accounts().map_err(internal)?;
    let seen = gate.accounts(&all);
    let total = seen.len();
    let fingerprint = paging::fingerprint(&[command]);
    let (page, next_cursor, has_more) =
        paging::page_of(seen, &start, asked.limit, command, &fingerprint);
    let workspaces = Workspaces::load(store);
    let current = workspaces.current();
    let all_ids: Vec<String> = all.iter().map(|a| a.id.clone()).collect();
    let control = crate::manage::inbox_control::InboxControl::load(store);
    let zero_access = zero_access_accounts(&all);
    let inbox = Folder::Inbox.key();
    let mut accounts = Vec::with_capacity(page.len());
    for a in page {
        let unread = if gate.excludes_mailbox(&a.id, inbox) {
            None
        } else {
            Some(
                crate::manage::delivery::inbox_unread_with(store, &control, &a.id)
                    .map_err(internal)?,
            )
        };
        accounts.push(AccountInfo {
            id: a.id.clone(),
            email: clean(&a.email),
            name: clean(&label(a)),
            provider: provider_name(a.provider).to_owned(),
            shown: current.is_none_or(|w| w.shows_account_among(&a.id, &all_ids)),
            unread,
            zero_access: zero_access.contains(&a.id),
        });
    }
    Ok(Reply::Accounts {
        accounts,
        total,
        next_cursor,
        has_more,
    })
}

/// Every folder of `a` programs may look in, in the sidebar's order: the
/// standard ones, then the server's (as last listed, with the changes made
/// offline), but those kept from programs. `unread` holds the unread
/// counts by (account, mailbox key).
fn folders_of(
    gate: &Gate,
    store: &Store,
    a: &Account,
    unread: &std::collections::HashMap<(String, String), usize>,
) -> Vec<FolderInfo> {
    let count = |key: &str| {
        unread
            .get(&(a.id.clone(), key.to_owned()))
            .copied()
            .unwrap_or(0)
    };
    let email = clean(&a.email);
    let mut out = Vec::new();
    for folder in Folder::ALL {
        let key = folder.key();
        if gate.excludes_mailbox(&a.id, key) {
            continue;
        }
        out.push(FolderInfo {
            account: a.id.clone(),
            account_email: email.clone(),
            key: key.to_owned(),
            name: clean(folder.label()),
            kind: key.to_owned(),
            depth: 0,
            is_virtual: folder.is_virtual(),
            unread: (!folder.is_virtual()).then(|| count(key)),
        });
    }
    for remote in store.folders(&a.id) {
        let key = Mailbox::Remote(remote.name.clone()).key();
        if gate.excludes_mailbox(&a.id, &key) {
            continue;
        }
        let name = if remote.label.trim().is_empty() {
            &remote.name
        } else {
            &remote.label
        };
        out.push(FolderInfo {
            account: a.id.clone(),
            account_email: email.clone(),
            unread: Some(count(&key)),
            key: clean(&key),
            name: clean(name),
            kind: "folder".to_owned(),
            depth: remote.depth,
            is_virtual: false,
        });
    }
    out
}

/// A page of the folders programs may look in: every account's they see,
/// or the one `asked` names.
pub fn folders(store: &Store, gate: &Gate, asked: &FoldersRequest) -> Result<Reply, Reply> {
    gate.admit(FOLDERS.scope)?;
    let start = asked.start()?;
    let all = store.accounts().map_err(internal)?;
    let chosen: Vec<&Account> = match asked.account.as_deref() {
        Some(key) => vec![
            gate.find(&all, key)
                .ok_or_else(|| Reply::failed(Failure::NoSuchAccount, clean(key)))?,
        ],
        None => gate.accounts(&all),
    };
    // One look at the `unread` index for every folder's count.
    let unread = store.unread_counts().map_err(internal)?;
    let listed: Vec<FolderInfo> = chosen
        .into_iter()
        .flat_map(|a| folders_of(gate, store, a, &unread))
        .collect();
    let total = listed.len();
    let (folders, next_cursor, has_more) = paging::page_of(
        listed,
        &start,
        asked.limit,
        FOLDERS.command,
        &asked.fingerprint(),
    );
    Ok(Reply::Folders {
        folders,
        total,
        next_cursor,
        has_more,
    })
}

/// A page of the workspaces, in their order, each naming only the
/// accounts programs see.
pub fn workspaces(store: &Store, gate: &Gate, asked: &ListRequest) -> Result<Reply, Reply> {
    gate.admit(WORKSPACES.scope)?;
    let command = WORKSPACES.command;
    let start = asked.start(command)?;
    let all = store.accounts().map_err(internal)?;
    let all_ids: Vec<String> = all.iter().map(|a| a.id.clone()).collect();
    let seen: Vec<&Account> = gate.accounts(&all);
    let saved = Workspaces::load(store);
    let current = saved.current().map(|w| w.id.clone());
    let fingerprint = paging::fingerprint(&[command]);
    let (page, next_cursor, has_more) = paging::page_of(
        saved.list.iter().collect(),
        &start,
        asked.limit,
        command,
        &fingerprint,
    );
    let workspaces = page
        .into_iter()
        .map(|w| WorkspaceInfo {
            id: clean(&w.id),
            name: clean(w.name.trim()),
            current: current.as_deref() == Some(w.id.as_str()),
            all_accounts: w.accounts.is_none(),
            accounts: seen
                .iter()
                .filter(|a| w.shows_account_among(&a.id, &all_ids))
                .map(|a| a.id.clone())
                .collect(),
            scheduled: !w.schedule.is_empty(),
        })
        .collect();
    Ok(Reply::Workspaces {
        workspaces,
        total: saved.list.len(),
        next_cursor,
        has_more,
    })
}

#[cfg(test)]
#[path = "listings_tests.rs"]
mod tests;
