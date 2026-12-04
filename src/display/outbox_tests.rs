//! The Outbox and folders' offline policies in the window: a message sent
//! offline saved in the Outbox (not handed back), the sidebar's line and
//! the dialog with its actions, the composer's banner, and a folder's
//! Offline Reading… opening its policy, edited and saved.
use super::tests::{act, frame, open, store, two_accounts};
use super::*;
use crate::manage::backend::outbox as queue;
use crate::manage::offline_policy::{self as policy, OfflinePolicies, Range};
use offline_policy::OfflineAction;
use outbox::OutboxAction;
use std::prelude::v1::test;

/// A message waiting in the Outbox of `account`, saved.
fn waiting(store: &Store, account: &str, id: &str, subject: &str) -> Draft {
    let mut d = Draft {
        id: id.into(),
        account: account.into(),
        to: "ana@example.com".into(),
        subject: subject.into(),
        body: "See you there".into(),
        ..Draft::default()
    };
    queue::put_in(&mut d, "no route to host", chrono::Utc::now().timestamp());
    store.save_draft(&d).unwrap();
    d
}

#[gpui::test]
fn a_message_sent_offline_waits_in_the_outbox(cx: &mut TestAppContext) {
    let (view, cx, store) = two_accounts(cx);
    view.update_in(cx, |this, w, cx| this.new_compose(0, w, cx));
    let composer = view.read_with(cx, |this, _| this.composers[0].clone());
    composer.update_in(cx, |c, w, cx| {
        c.fill("ana@example.com", "Offline plans", w, cx)
    });
    cx.run_until_parked();
    composer.update_in(cx, |c, w, cx| c.request_send(w, cx));
    cx.run_until_parked();
    let id = view.read_with(cx, |this, _| this.outbox[0].id);
    // Its try finds no connection.
    view.update(cx, |this, cx| {
        this.send_to_outbox(id, "no route to host".into(), cx)
    });
    cx.run_until_parked();
    let draft_id = composer.read_with(cx, |c, _| c.draft.id.clone());
    view.read_with(cx, |this, _| {
        assert!(this.outbox.is_empty(), "no longer being sent");
        assert!(this.composers.is_empty(), "not handed back to its composer");
        assert!(this.status.contains("Outbox"), "{}", this.status);
        assert!(
            this.scheduled_retry.contains_key(&draft_id),
            "tried again later"
        );
        assert_eq!(this.outbox_items.len(), 1);
    });
    store.flush();
    let saved = store.draft(&draft_id).unwrap().unwrap();
    assert_eq!(saved.subject, "Offline plans");
    let o = saved.outbox.clone().expect("in the Outbox");
    assert_eq!((o.attempts, o.waiting.as_str()), (1, "no route to host"));
    assert!(
        saved
            .send_at
            .is_some_and(|t| t <= chrono::Utc::now().timestamp())
    );
    // The undo delay running out finds nothing left to send.
    cx.executor().advance_clock(Duration::from_secs(30));
    cx.run_until_parked();
    view.read_with(cx, |this, _| assert!(this.outbox.is_empty()));
    // The sidebar says it waits.
    frame(cx);
    assert!(cx.debug_bounds("outbox-status").is_some());
    // A check of its account getting through tries it at once.
    let account = saved.account.clone();
    view.update(cx, |this, cx| {
        this.outbox_online(&account, cx);
        assert!(!this.scheduled_retry.contains_key(&draft_id));
    });
    cx.run_until_parked();
}

#[gpui::test]
fn the_outbox_dialog_moves_back_to_drafts_and_deletes(cx: &mut TestAppContext) {
    let (view, cx, store) = two_accounts(cx);
    cx.simulate_resize(size(px(1440.), px(1000.)));
    let account = view.read_with(cx, |this, _| this.accounts[0].id.clone());
    let first = waiting(&store, &account, "o1", "Lunch");
    let mut second = waiting(&store, &account, "o2", "Report");
    second.send_error = "550 no such user".into();
    store.save_draft(&second).unwrap();
    // Nothing is sent while the test runs: the account isn't reached.
    view.update(cx, |this, cx| this.load_outbox(cx));
    cx.run_until_parked();
    act(&view, Action::Outbox(OutboxAction::Show), cx);
    view.read_with(cx, |this, _| {
        assert!(this.modal == Some(Modal::Outbox));
        assert_eq!(this.outbox_items.len(), 2);
    });
    frame(cx);
    for s in ["outbox-item-0", "outbox-item-1", "outbox-send-all"] {
        assert!(cx.debug_bounds(s).is_some(), "{s}");
    }
    // A refused one says why.
    view.read_with(cx, |this, _| {
        let refused = this.outbox_items.iter().find(|d| d.id == "o2").unwrap();
        assert_eq!(
            queue::status(refused),
            Some(queue::Status::Failed("550 no such user".into()))
        );
    });
    act(
        &view,
        Action::Outbox(OutboxAction::ToDrafts(first.id.clone())),
        cx,
    );
    cx.run_until_parked();
    store.flush();
    let back = store.draft(&first.id).unwrap().unwrap();
    assert!(back.outbox.is_none() && back.send_at.is_none(), "{back:?}");
    act(
        &view,
        Action::Outbox(OutboxAction::Delete(second.id.clone())),
        cx,
    );
    cx.run_until_parked();
    store.flush();
    assert!(store.draft(&second.id).unwrap().is_none());
    view.read_with(cx, |this, _| assert!(this.outbox_items.is_empty()));
    frame(cx);
    assert!(cx.debug_bounds("outbox-status").is_none());
}

#[gpui::test]
fn an_outbox_message_opened_says_so_and_can_go_back_to_drafts(cx: &mut TestAppContext) {
    let (view, cx, store) = two_accounts(cx);
    let account = view.read_with(cx, |this, _| this.accounts[0].id.clone());
    let d = waiting(&store, &account, "o3", "Edit me");
    view.update(cx, |this, cx| this.load_outbox(cx));
    cx.run_until_parked();
    act(&view, Action::Outbox(OutboxAction::Edit(d.id.clone())), cx);
    view.read_with(cx, |this, cx| {
        assert_eq!(this.composers.len(), 1);
        assert!(this.composers[0].read(cx).draft.outbox.is_some());
    });
    frame(cx);
    assert!(cx.debug_bounds("compose-unschedule").is_some());
    // While open, it isn't sent.
    view.update(cx, |this, cx| this.send_due(cx));
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        assert!(!this.scheduled_sending.contains(&d.id))
    });
}

#[gpui::test]
fn a_folders_offline_policy_is_edited_and_saved(cx: &mut TestAppContext) {
    let store = store();
    let mut a = Account::new(Provider::Imap);
    a.name = "Work".into();
    a.email = "work@example.com".into();
    store.save_account(&a).unwrap();
    let id = a.id.clone();
    let (view, cx) = open(store.clone(), cx);
    cx.simulate_resize(size(px(1440.), px(1400.)));
    // The folder's menu offers it; Drafts' doesn't.
    view.read_with(cx, |this, _| {
        let labels = |entries: Vec<Entry>| -> Vec<String> {
            entries
                .into_iter()
                .filter_map(|e| match e {
                    Entry::Item { label, .. } => Some(label.to_string()),
                    Entry::Separator => None,
                })
                .collect()
        };
        let archive = labels(this.mailbox_entries(&id, Folder::Archive.into()));
        assert!(
            archive.iter().any(|l| l == "Offline Reading…"),
            "{archive:?}"
        );
        let drafts = labels(this.mailbox_entries(&id, Folder::Drafts.into()));
        assert!(!drafts.iter().any(|l| l == "Offline Reading…"));
    });
    let archive = Mailbox::Standard(Folder::Archive);
    act(
        &view,
        Action::OfflinePolicy(OfflineAction::Edit(id.clone(), archive.clone())),
        cx,
    );
    view.read_with(cx, |this, _| {
        assert!(this.modal == Some(Modal::Settings));
        assert_eq!(this.page, Page::Account(id.clone()));
        assert!(this.offline.draft.is_some());
    });
    frame(cx);
    assert!(cx.debug_bounds("offline-policy-editor").is_some());
    act(
        &view,
        Action::OfflinePolicy(OfflineAction::SetRange(Range::Days(90))),
        cx,
    );
    act(
        &view,
        Action::OfflinePolicy(OfflineAction::ToggleAttachments),
        cx,
    );
    act(&view, Action::OfflinePolicy(OfflineAction::ToggleTrim), cx);
    act(&view, Action::OfflinePolicy(OfflineAction::SaveDraft), cx);
    store.flush();
    let saved: OfflinePolicies =
        serde_json::from_str(&store.preference(policy::PREFERENCE).unwrap()).unwrap();
    let p = saved.policy(&id, &archive).unwrap();
    assert_eq!(p.range, Range::Days(90));
    assert!(p.attachments && p.trim);
    frame(cx);
    assert!(cx.debug_bounds("offline-policy-editor").is_none());
    assert!(cx.debug_bounds("offline-policy-0").is_some());
    act(
        &view,
        Action::OfflinePolicy(OfflineAction::Remove(id.clone(), archive.clone())),
        cx,
    );
    store.flush();
    let saved: OfflinePolicies =
        serde_json::from_str(&store.preference(policy::PREFERENCE).unwrap()).unwrap();
    assert!(saved.policy(&id, &archive).is_none());
}
