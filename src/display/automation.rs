//! What the command line asks of the window (`manage::automation`): a
//! check of the accounts' inboxes it waits for (`picacho sync`), locking
//! (`picacho lock`), new messages (`picacho compose`), and, for drafts
//! programs write without the window (`picacho draft …`), which drafts the
//! person has before them and showing those that changed, and, for mail
//! programs triage (`picacho message mark|move|archive|trash|snooze|undo`),
//! showing it as it is now. Unread counts, searches, drafts and triage
//! themselves need only the store and the backend, and are answered off
//! this thread (`shell`).
//!
//! A check asked for on a session (`instance`) hears of each account as
//! its inbox check ends (`CliSync::each`), ahead of the answer.
use super::*;
use crate::manage::automation::{
    self as auto, AccountSync, Cancel, Compose, Failure, OnAccount, Reply, SkipReason, SyncOutcome,
};
use std::sync::mpsc::SyncSender;

/// A check the command line waits for.
pub(super) struct CliSync {
    /// Accounts whose inbox is still being checked, with the new mail
    /// found so far (a check run again adds to it).
    pending: HashMap<String, usize>,
    done: Vec<AccountSync>,
    reply: SyncSender<Reply>,
    /// Told of each account as it's done (it never blocks: the session's
    /// queue), where the check was asked for on a session.
    each: Option<OnAccount>,
    /// Cancelled, it's forgotten: neither told nor answered again.
    cancel: Option<Cancel>,
}

impl CliSync {
    /// Account `a` is done, as `outcome` says: kept for the answer, and
    /// told to the session waiting for it.
    /// Whether the session that asked for it cancelled it.
    fn cancelled(&self) -> bool {
        self.cancel.as_ref().is_some_and(Cancel::is_cancelled)
    }

    fn finish(&mut self, a: &Account, outcome: SyncOutcome) {
        let done = AccountSync::new(a, outcome);
        if let Some(each) = &self.each {
            each(done.clone());
        }
        self.done.push(done);
    }
}

#[cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
impl MailApp {
    /// Checks the inboxes of the accounts `ids` (all of them for `None`)
    /// as Refresh would, answering `reply` once each is checked. Accounts
    /// that can't sign in aren't tried again from here (checking them
    /// unasked could get them locked out): they wait for the window.
    /// `watched`: who hears of every account as it's done, and what
    /// cancels the check (then forgotten; nothing is started for one
    /// cancelled already).
    pub(super) fn cli_sync(
        &mut self,
        ids: Option<Vec<String>>,
        reply: SyncSender<Reply>,
        watched: Option<(OnAccount, Cancel)>,
        cx: &mut Context<Self>,
    ) {
        let (each, cancel) = watched.unzip();
        if cancel.as_ref().is_some_and(Cancel::is_cancelled) {
            return;
        }
        let targets: Vec<Account> = self
            .accounts
            .iter()
            .filter(|a| ids.as_ref().is_none_or(|ids| ids.contains(&a.id)))
            .cloned()
            .collect();
        let mut sync = CliSync {
            pending: HashMap::new(),
            done: Vec::new(),
            reply,
            each,
            cancel,
        };
        for a in targets {
            let skipped = if self.account_blocked(&a.id) {
                Some(SkipReason::NeedsAttention)
            } else if self.backend.throttled_until(&a.id).is_some() {
                Some(SkipReason::Throttled)
            } else {
                None
            };
            if let Some(reason) = skipped {
                sync.finish(&a, SyncOutcome::Skipped { reason });
                continue;
            }
            sync.pending.insert(a.id.clone(), 0);
            self.sync_mailbox(a, Folder::Inbox.into(), SYNC_WINDOW, cx);
        }
        if sync.pending.is_empty() {
            self.cli_sync_done(sync);
        } else {
            self.cli_syncs.push(sync);
        }
        cx.notify();
    }

    /// An inbox check of account `id` ended (`ends`; else it runs again,
    /// and the check ends with that one), having failed with `failure` or
    /// found `arrived` new messages: answers the command line's checks
    /// that waited only for it.
    pub(super) fn cli_inbox_checked(
        &mut self,
        id: &str,
        failure: Option<String>,
        arrived: usize,
        ends: bool,
    ) {
        if self.cli_syncs.is_empty() {
            return;
        }
        let account = self.accounts.iter().find(|a| a.id == id).cloned();
        let present: HashSet<String> = self.accounts.iter().map(|a| a.id.clone()).collect();
        let mut finished = Vec::new();
        self.cli_syncs.retain_mut(|sync| {
            // Cancelled: forgotten.
            if sync.cancelled() {
                return false;
            }
            // Accounts removed meanwhile aren't waited for.
            sync.pending.retain(|id, _| present.contains(id));
            if let Some(found) = sync.pending.get_mut(id) {
                *found += arrived;
                if ends {
                    let new = sync.pending.remove(id).unwrap_or_default();
                    let outcome = match &failure {
                        Some(e) => SyncOutcome::Failed {
                            error: auto::clean(e),
                        },
                        None => SyncOutcome::Checked { new },
                    };
                    if let Some(a) = &account {
                        sync.finish(a, outcome);
                    }
                }
            }
            if sync.pending.is_empty() {
                finished.push(CliSync {
                    pending: HashMap::new(),
                    done: std::mem::take(&mut sync.done),
                    reply: sync.reply.clone(),
                    each: sync.each.take(),
                    cancel: sync.cancel.take(),
                });
                false
            } else {
                true
            }
        });
        for sync in finished {
            self.cli_sync_done(sync);
        }
    }

    /// Answers a check: its accounts in the sidebar's order.
    fn cli_sync_done(&self, mut sync: CliSync) {
        let place = |id: &str| {
            self.accounts
                .iter()
                .position(|a| a.id == id)
                .unwrap_or(usize::MAX)
        };
        sync.done.sort_by_key(|a| place(&a.id));
        // The command line may have stopped waiting.
        let _ = sync.reply.try_send(Reply::Synced {
            accounts: sync.done,
        });
    }

    /// The drafts the person has before them, which programs may not
    /// change or delete (`picacho draft update`, `draft delete`): open in a
    /// composer (or waiting out Send's undo delay), deleted with Undo still
    /// offered, or a scheduled one being sent from here.
    pub(super) fn cli_drafts_in_use(&self, cx: &App) -> HashSet<String> {
        self.composers
            .iter()
            .map(|c| c.read(cx).draft.id.clone())
            .chain(
                self.outbox
                    .iter()
                    .map(|o| o.composer.read(cx).draft.id.clone()),
            )
            .chain(self.discarding.iter().cloned())
            .chain(self.scheduled_sending.iter().cloned())
            .collect()
    }

    /// A program added or changed an event (`picacho calendar event …`):
    /// the calendar and agenda draw it as it is now (they read the events
    /// saved as they draw).
    pub(super) fn cli_calendar_changed(&mut self, cx: &mut Context<Self>) {
        cx.notify();
    }

    /// A program wrote, changed or deleted one of `account`'s drafts: the
    /// Drafts list shows it, and it goes to the server's Drafts folder.
    pub(super) fn cli_drafts_changed(&mut self, account: &str, cx: &mut Context<Self>) {
        self.refresh_drafts(cx);
        self.sync_drafts_soon(account, cx);
    }

    /// A program marked, moved or snoozed some of `accounts`' mail, or
    /// put it back (`picacho message …`): the lists, counts, snoozed times
    /// and folders (snoozing may have made Picacho's) show it as it is now.
    pub(super) fn cli_mail_changed(&mut self, accounts: &[String], cx: &mut Context<Self>) {
        let known: Vec<String> = accounts
            .iter()
            .filter(|id| self.accounts.iter().any(|a| &a.id == *id))
            .cloned()
            .collect();
        if known.is_empty() {
            return;
        }
        for account in &known {
            self.snoozed
                .insert(account.clone(), self.backend.snoozed(account));
            self.folders
                .insert(account.clone(), self.backend.store.folders(account));
        }
        if known.iter().any(|id| self.shows(id)) {
            self.reload_cached(cx);
        }
        self.refresh_counts(cx);
        self.views_changed(cx);
        cx.notify();
    }

    /// Locks Picacho, as Lock Now does (`picacho lock`).
    pub(super) fn cli_lock(&mut self, w: &mut Window, cx: &mut Context<Self>) -> Reply {
        if !self.lock.settings.enabled() {
            return Reply::failed(Failure::LockOff, "");
        }
        let was_locked = self.lock.locked;
        if !was_locked {
            self.lock_now(w, cx);
        }
        Reply::Locked { was_locked }
    }

    /// A new message the command line asked for (`picacho compose`): from
    /// the account it names (its inbox opened, as a widget's Compose
    /// does), with its recipients, subject, text and files. The files are
    /// copied among the draft's own off the window's thread
    /// (`Backend::keep_draft_files`: each opened under the rules for
    /// programs' paths and copied from what was opened), so what's sent is
    /// what was checked, whatever becomes of the originals.
    pub(super) fn compose_from_cli(&mut self, c: Compose, w: &mut Window, cx: &mut Context<Self>) {
        if let Some(id) = c
            .from
            .as_deref()
            .and_then(|key| auto::find_account(&self.accounts, key))
            .map(|a| a.id.clone())
            && self.account.as_deref() != Some(id.as_str())
        {
            self.open_mailbox(Some(id), Folder::Inbox.into(), w, cx);
        }
        let before = self.composers.len();
        self.compose_link(
            super::links::Mailto {
                to: c.to.join(", "),
                cc: c.cc.join(", "),
                bcc: c.bcc.join(", "),
                subject: c.subject,
                body: c.body,
                ..Default::default()
            },
            w,
            cx,
        );
        // None when no composer could open (still setting up an account).
        if self.composers.len() > before
            && !c.attachments.is_empty()
            && let Some(composer) = self.composers.last().cloned()
        {
            let draft = composer.read(cx).draft.id.clone();
            let composer = composer.downgrade();
            let files = c.attachments;
            self.task(
                cx,
                move |b| b.keep_draft_files(&draft, &files),
                move |this, kept, cx| match kept {
                    Ok(kept) => {
                        let _ = composer.update(cx, |composer, cx| composer.add_files(kept, cx));
                    }
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                },
            );
        }
    }
}
