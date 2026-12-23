//! What the command line asks of the window (`automation.rs`): checks it
//! waits for, locking, and new messages.
use super::tests::two_accounts;
use super::*;
use crate::manage::applock::{LockSettings, PasscodeHash};
use crate::manage::automation::{Cancel, Compose, Failure, Reply, SkipReason, SyncOutcome};
use std::prelude::v1::test;

/// A check is answered once each account's inbox check ends (a check
/// under way when it was asked runs again, and counts), with accounts
/// that can't sign in left alone and said so.
#[gpui::test]
fn checks_asked_for_are_answered_once_each_inbox_is_checked(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    let (work, home) = view.read_with(cx, |this, _| {
        (this.accounts[0].id.clone(), this.accounts[1].id.clone())
    });
    let inbox = Mailbox::from(Folder::Inbox).key();
    let (reply, answer) = std::sync::mpsc::sync_channel(1);
    view.update(cx, |this, cx| {
        // Home can't sign in (nor, here without servers, Work, which is
        // made to); Work's inbox is being checked already.
        this.account_issues.remove(&work);
        this.retrying.remove(&work);
        this.retrying.insert(home.clone());
        this.sync_requests.insert((work.clone(), inbox.clone()));
        this.cli_sync(None, reply, None, cx);
    });
    let early = answer.try_recv();
    assert!(early.is_err(), "waits for Work: {early:?}");
    // The check under way ends, and runs again for the command line.
    view.update(cx, |this, _| this.cli_inbox_checked(&work, None, 2, false));
    assert!(answer.try_recv().is_err(), "waits for the check run again");
    view.update(cx, |this, _| this.cli_inbox_checked(&work, None, 1, true));
    let Ok(Reply::Synced { accounts }) = answer.try_recv() else {
        panic!("answered");
    };
    assert_eq!(accounts.len(), 2);
    assert_eq!(accounts[0].id, work);
    assert_eq!(accounts[0].email, "work@example.com");
    assert_eq!(accounts[0].outcome, SyncOutcome::Checked { new: 3 });
    assert_eq!(
        accounts[1].outcome,
        SyncOutcome::Skipped {
            reason: SkipReason::NeedsAttention
        }
    );
    // One account, whose check fails: said, with why.
    let (reply, answer) = std::sync::mpsc::sync_channel(1);
    view.update(cx, |this, cx| {
        this.account_issues.remove(&work);
        this.cli_sync(Some(vec![work.clone()]), reply, None, cx);
        this.cli_inbox_checked(&work, Some("connection refused\u{1b}[2J".into()), 0, true);
    });
    let Ok(Reply::Synced { accounts }) = answer.try_recv() else {
        panic!("answered");
    };
    assert_eq!(
        accounts,
        vec![crate::manage::automation::AccountSync {
            id: work.clone(),
            email: "work@example.com".into(),
            name: "Work".into(),
            outcome: SyncOutcome::Failed {
                error: "connection refused [2J".into()
            },
        }]
    );
    view.read_with(cx, |this, _| assert!(this.cli_syncs.is_empty()));
    // Only accounts that can't be checked: answered at once.
    let (reply, answer) = std::sync::mpsc::sync_channel(1);
    view.update(cx, |this, cx| {
        this.cli_sync(Some(vec![home.clone()]), reply, None, cx)
    });
    assert!(matches!(answer.try_recv(), Ok(Reply::Synced { accounts }) if accounts.len() == 1));
}

/// A check asked for on a session hears of each account as it's done:
/// one that can't be checked at once, the rest as their inbox checks end,
/// ahead of the answer.
#[gpui::test]
fn checks_on_a_session_tell_each_account_as_it_is_done(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    let (work, home) = view.read_with(cx, |this, _| {
        (this.accounts[0].id.clone(), this.accounts[1].id.clone())
    });
    let told = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let each: crate::manage::automation::OnAccount = {
        let told = told.clone();
        std::sync::Arc::new(move |a| told.lock().unwrap().push(a))
    };
    let (reply, answer) = std::sync::mpsc::sync_channel(1);
    view.update(cx, |this, cx| {
        this.account_issues.remove(&work);
        this.retrying.remove(&work);
        this.retrying.insert(home.clone());
        this.cli_sync(None, reply, Some((each.clone(), Cancel::new())), cx);
    });
    {
        let told = told.lock().unwrap();
        assert_eq!(told.len(), 1, "{told:?}");
        assert_eq!(told[0].id, home);
    }
    assert!(answer.try_recv().is_err(), "waits for Work");
    // A pass that runs again tells nothing yet.
    view.update(cx, |this, _| this.cli_inbox_checked(&work, None, 2, false));
    assert_eq!(told.lock().unwrap().len(), 1);
    view.update(cx, |this, _| this.cli_inbox_checked(&work, None, 0, true));
    {
        let told = told.lock().unwrap();
        assert_eq!(told.len(), 2);
        assert_eq!(told[1].id, work);
        assert_eq!(told[1].outcome, SyncOutcome::Checked { new: 2 });
    }
    assert!(matches!(answer.try_recv(), Ok(Reply::Synced { accounts }) if accounts.len() == 2));
    // Cancelled while Work's check runs: forgotten, neither told nor
    // answered again.
    told.lock().unwrap().clear();
    let cancel = Cancel::new();
    let (reply, answer) = std::sync::mpsc::sync_channel(1);
    view.update(cx, |this, cx| {
        this.account_issues.remove(&work);
        this.cli_sync(
            Some(vec![work.clone()]),
            reply,
            Some((each.clone(), cancel.clone())),
            cx,
        );
    });
    cancel.cancel();
    view.update(cx, |this, _| this.cli_inbox_checked(&work, None, 1, true));
    assert!(told.lock().unwrap().is_empty());
    assert!(answer.try_recv().is_err());
    view.read_with(cx, |this, _| assert!(this.cli_syncs.is_empty()));
    // Cancelled before it's asked: nothing is started.
    let (reply, _answer) = std::sync::mpsc::sync_channel(1);
    view.update(cx, |this, cx| {
        this.cli_sync(None, reply, Some((each, cancel)), cx);
    });
    view.read_with(cx, |this, _| assert!(this.cli_syncs.is_empty()));
}

#[gpui::test]
fn locking_from_the_command_line_needs_the_lock_on(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    let reply = view.update_in(cx, |this, w, cx| this.cli_lock(w, cx));
    assert!(matches!(
        reply,
        Reply::Failed {
            error: Failure::LockOff,
            ..
        }
    ));
    view.read_with(cx, |this, _| assert!(!this.lock.locked));
    view.update(cx, |this, _| {
        this.lock.settings = LockSettings {
            passcode: Some(PasscodeHash::new("2468").unwrap()),
            ..LockSettings::default()
        };
    });
    let reply = view.update_in(cx, |this, w, cx| this.cli_lock(w, cx));
    assert_eq!(reply, Reply::Locked { was_locked: false });
    view.read_with(cx, |this, _| assert!(this.lock.locked));
    let reply = view.update_in(cx, |this, w, cx| this.cli_lock(w, cx));
    assert_eq!(reply, Reply::Locked { was_locked: true });
}

/// `picacho compose`: a new message from the account named, with its
/// recipients, subject, text and files.
#[gpui::test]
fn new_messages_from_the_command_line_open_with_their_files(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    let home = view.read_with(cx, |this, _| this.accounts[1].id.clone());
    let dir = crate::sys::temp_dir().join(format!("picacho-cli-compose-{}", uuid::Uuid::new_v4()));
    crate::sys::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("notes.txt");
    crate::sys::fs::write(&file, "notes").unwrap();
    let compose = Compose {
        from: Some("home@example.com".into()),
        to: vec!["ana@example.com".into(), "bo@example.com".into()],
        cc: vec!["cy@example.com".into()],
        subject: "Notes".into(),
        body: "See attached.".into(),
        attachments: vec![file.clone()],
        ..Compose::default()
    }
    .checked()
    .unwrap();
    view.update_in(cx, |this, w, cx| this.compose_from_cli(compose, w, cx));
    cx.run_until_parked();
    let composer = view.read_with(cx, |this, _| {
        this.composers.last().cloned().expect("opened")
    });
    let draft = composer.update(cx, |c, cx| c.snapshot(cx));
    assert_eq!(draft.account, home);
    assert_eq!(draft.to, "ana@example.com, bo@example.com");
    assert!(draft.cc.contains("cy@example.com"), "{}", draft.cc);
    assert_eq!(draft.subject, "Notes");
    assert!(draft.body.starts_with("See attached."), "{}", draft.body);
    // A copy among the draft's own files, made from the file as checked:
    // changing the original afterwards changes nothing that's sent.
    assert_eq!(draft.attachments.len(), 1);
    let copy = &draft.attachments[0];
    assert_ne!(copy, &crate::sys::fs::canonicalize(&file).unwrap());
    assert!(copy.ends_with("notes.txt"), "{copy:?}");
    crate::sys::fs::write(&file, "changed").unwrap();
    assert_eq!(crate::manage::sealed_files::read(copy).unwrap(), b"notes");
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

/// A draft a program wrote opens from its link (`picacho open`) in a
/// composer, and is then the person's: programs are told it's in use. A
/// link to a draft that isn't that account's opens Drafts instead.
#[gpui::test]
fn a_drafts_link_opens_it_for_the_person(cx: &mut TestAppContext) {
    use crate::manage::widgets::WidgetAction;
    let (view, cx, store) = two_accounts(cx);
    let (work, home) = view.read_with(cx, |this, _| {
        (this.accounts[0].id.clone(), this.accounts[1].id.clone())
    });
    let draft = Draft {
        id: "agent-1".into(),
        account: work.clone(),
        to: "bo@example.org".into(),
        subject: "From an agent".into(),
        body: "Hi Bo".into(),
        ..Draft::default()
    };
    store.save_draft(&draft).unwrap();
    view.read_with(cx, |this, cx| {
        assert!(!this.cli_drafts_in_use(cx).contains("agent-1"));
    });
    // Another account's link to it: Drafts, and no composer.
    view.update_in(cx, |this, w, cx| {
        this.open_widget_action(
            WidgetAction::Draft {
                account: home.clone(),
                id: "agent-1".into(),
            },
            w,
            cx,
        )
    });
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        assert!(this.composers.is_empty());
        assert_eq!(this.folder, Folder::Drafts);
        assert_eq!(this.account.as_deref(), Some(home.as_str()));
    });
    view.update_in(cx, |this, w, cx| {
        this.open_widget_action(
            WidgetAction::Draft {
                account: work.clone(),
                id: "agent-1".into(),
            },
            w,
            cx,
        )
    });
    cx.run_until_parked();
    view.read_with(cx, |this, cx| {
        assert_eq!(this.composers.len(), 1);
        assert_eq!(this.composers[0].read(cx).draft.subject, "From an agent");
        assert_eq!(this.account.as_deref(), Some(work.as_str()));
        assert!(this.cli_drafts_in_use(cx).contains("agent-1"));
    });
}
