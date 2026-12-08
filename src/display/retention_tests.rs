//! Archiving by date and folder cleanup in the window: Settings → Rules &
//! Layout's cards (saved), a folder's Cleanup Rule… opening its editor, a
//! rule edited, saved and removed, and Clean Up Now removing mail.
use super::tests::{act, frame, open, store};
use super::*;
use crate::manage::backend::retention::{Granularity, PREFERENCE, RetentionSettings};
use retention::RetentionAction;
use std::prelude::v1::test;

/// A store with one POP3 account (its mail all here): five messages in
/// Trash, a month apart, the oldest starred.
fn store_with_trash() -> (Arc<Store>, String) {
    let store = store();
    let mut a = Account::new(Provider::Pop3);
    a.name = "Home".into();
    a.email = "home@example.com".into();
    store.save_account(&a).unwrap();
    let now = chrono::Utc::now().timestamp();
    let mails: Vec<Mail> = (0..5)
        .map(|i| Mail {
            id: format!("{}:pop:{i}", a.id),
            account: a.id.as_str().into(),
            folder: Folder::Trash,
            from: format!("p{i}@example.com").into(),
            subject: format!("Old {i}"),
            date: now - i64::from(i) * 30 * 86_400,
            starred: i == 4,
            message_id: format!("<old{i}@x>"),
            ..Mail::default()
        })
        .collect();
    store.save_messages(&mails).unwrap();
    (store, a.id)
}

fn saved(store: &Store) -> RetentionSettings {
    store.flush();
    serde_json::from_str(&store.preference(PREFERENCE).unwrap()).unwrap()
}

#[gpui::test]
fn archiving_and_closing_settings_are_saved(cx: &mut TestAppContext) {
    let (store, id) = store_with_trash();
    let (view, cx) = open(store.clone(), cx);
    cx.simulate_resize(size(px(1440.), px(1400.)));
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Organizing), cx);
    frame(cx);
    // Archiving's levels, closing's switches and a way to add a rule.
    for s in [
        "retention-granularity-0".to_owned(),
        format!("retention-exit-trash-{id}"),
        format!("retention-add-{id}-trash"),
    ] {
        assert!(cx.debug_bounds(s.clone().leak()).is_some(), "{s}");
    }
    // No rules: nothing to run now.
    assert!(cx.debug_bounds("retention-run-now").is_none());
    act(
        &view,
        Action::Retention(RetentionAction::SetGranularity(Granularity::Monthly)),
        cx,
    );
    act(
        &view,
        Action::Retention(RetentionAction::ToggleExit(id.clone(), Folder::Junk)),
        cx,
    );
    let s = saved(&store);
    assert_eq!(s.archive.granularity, Granularity::Monthly);
    assert!(s.exit_empty(&id).spam && !s.exit_empty(&id).trash);
    frame(cx);
    assert!(
        cx.debug_bounds(format!("retention-exit-spam-{id}").leak())
            .is_some()
    );
}

#[gpui::test]
fn a_folders_cleanup_rule_is_edited_saved_run_and_removed(cx: &mut TestAppContext) {
    let (store, id) = store_with_trash();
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
        let trash = labels(this.mailbox_entries(&id, Folder::Trash.into()));
        assert!(trash.iter().any(|l| l == "Cleanup Rule…"), "{trash:?}");
        let drafts = labels(this.mailbox_entries(&id, Folder::Drafts.into()));
        assert!(!drafts.iter().any(|l| l == "Cleanup Rule…"));
    });
    let trash = Mailbox::Standard(Folder::Trash);
    act(
        &view,
        Action::Retention(RetentionAction::Edit(id.clone(), trash.clone())),
        cx,
    );
    view.read_with(cx, |this, _| {
        assert!(this.modal == Some(Modal::Settings));
        assert_eq!(this.page, Page::Organizing);
        assert!(this.retention.draft.is_some());
    });
    frame(cx);
    assert!(cx.debug_bounds("retention-editor").is_some());
    act(
        &view,
        Action::Retention(RetentionAction::SetAge(Some(45))),
        cx,
    );
    act(&view, Action::Retention(RetentionAction::SaveDraft), cx);
    let s = saved(&store);
    assert_eq!(s.policy(&id, &trash).unwrap().older_than_days, Some(45));
    assert!(s.policy(&id, &trash).unwrap().spare_starred);
    frame(cx);
    assert!(cx.debug_bounds("retention-editor").is_none());
    assert!(cx.debug_bounds("retention-rule-0").is_some());

    // Clean Up Now: 60 and 90 days old go; 120, starred, stays.
    act(&view, Action::Retention(RetentionAction::RunNow), cx);
    cx.run_until_parked();
    let left = store.summaries(&id, Folder::Trash).unwrap();
    assert_eq!(left.len(), 3, "{left:?}");
    assert!(left.iter().any(|m| m.starred));
    view.read_with(cx, |this, _| {
        let p = this.retention.settings.policy(&id, &trash).unwrap();
        assert!(this.rule_status(p).contains("removed 2 messages"));
    });

    act(
        &view,
        Action::Retention(RetentionAction::Remove(id.clone(), trash.clone())),
        cx,
    );
    assert!(saved(&store).policies.is_empty());
}
