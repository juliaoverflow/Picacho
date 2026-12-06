//! Pin to Top and conversations split or merged by hand, in the window:
//! pinned rows anchored above newer mail within the folder's limit, the
//! limit refusing one more, and the list menu's Split, Merge and Group
//! Automatically Again.
use super::organize::OrgAction;
use super::tests::{act, frame, open, store};
use super::*;
use std::prelude::v1::test;

/// A POP3 account (whose pins are kept on this computer, so nothing goes
/// to a server) whose inbox holds `mails`, newest first by date.
fn inbox_of(mails: Vec<Mail>) -> (Arc<Store>, String) {
    let store = store();
    let mut a = Account::new(Provider::Pop3);
    a.name = "Home".into();
    a.email = "home@example.com".into();
    store.save_account(&a).unwrap();
    let mails: Vec<Mail> = mails
        .into_iter()
        .map(|mut m| {
            m.account = a.id.clone();
            m.id = format!("{}:{}", a.id, m.id);
            m.folder = Folder::Inbox;
            m.remote_folder = "INBOX".into();
            m
        })
        .collect();
    store.save_messages(&mails).unwrap();
    (store, a.id)
}

fn mail(id: &str, subject: &str, date: i64) -> Mail {
    Mail {
        id: id.into(),
        subject: subject.into(),
        sender: format!("Sender {id}"),
        from: format!("{id}@example.com"),
        message_id: format!("<{id}@example.com>"),
        date,
        ..Mail::default()
    }
}

fn subjects(this: &MailApp) -> Vec<String> {
    this.visible
        .iter()
        .map(|&i| this.messages[i].subject.clone())
        .collect()
}

fn id_of(this: &MailApp, subject: &str) -> String {
    this.messages
        .iter()
        .find(|m| m.subject == subject)
        .unwrap()
        .id
        .clone()
}

fn offers(this: &MailApp, id: &str, wanted: fn(&OrgAction) -> bool) -> bool {
    let m = this.messages.iter().find(|m| m.id == id).unwrap();
    this.org_entries(m)
        .iter()
        .any(|e| matches!(e, Entry::Item { action: Action::Organize(a), .. } if wanted(a)))
}

/// Pinned mail stays above newer mail, independent of stars; a folder
/// holds its limit and says so when one more is pinned; unpinned, a
/// message goes back to its place.
#[gpui::test]
fn pinned_rows_are_anchored_within_the_folders_limit(cx: &mut TestAppContext) {
    let (store, account) = inbox_of(
        (1..=6)
            .map(|i| mail(&format!("m{i}"), &format!("Message {i}"), 1_700_000_000 + i))
            .collect(),
    );
    let (view, cx) = open(store.clone(), cx);
    cx.simulate_resize(size(px(1440.), px(900.)));
    act(
        &view,
        Action::OpenMailbox(account.clone(), Folder::Inbox.into()),
        cx,
    );
    act(&view, Action::Organize(OrgAction::SetPinLimit(2)), cx);
    let (oldest, older, old) = view.read_with(cx, |this, _| {
        assert_eq!(subjects(this)[0], "Message 6");
        (
            id_of(this, "Message 1"),
            id_of(this, "Message 2"),
            id_of(this, "Message 3"),
        )
    });
    act(
        &view,
        Action::Organize(OrgAction::TogglePin(oldest.clone())),
        cx,
    );
    act(
        &view,
        Action::Organize(OrgAction::TogglePin(older.clone())),
        cx,
    );
    view.read_with(cx, |this, _| {
        assert_eq!(
            subjects(this)[..3],
            ["Message 2", "Message 1", "Message 6"],
            "anchored above newer mail, in the list's order"
        );
        let m = this.messages.iter().find(|m| m.id == oldest).unwrap();
        assert!(this.org.is_pinned(m) && !m.starred, "apart from stars");
    });
    let mark: &'static str = Box::leak(format!("pin-mark-{oldest}").into_boxed_str());
    frame(cx);
    assert!(
        cx.debug_bounds(mark).is_some(),
        "the pin beside a pinned row"
    );
    // A third is refused: the folder holds two.
    act(
        &view,
        Action::Organize(OrgAction::TogglePin(old.clone())),
        cx,
    );
    view.read_with(cx, |this, _| {
        let m = this.messages.iter().find(|m| m.id == old).unwrap();
        assert!(!this.org.is_pinned(m));
        assert!(this.error, "{}", this.status);
        assert_eq!(subjects(this)[2], "Message 6");
    });
    // Kept on this computer, for the next launch.
    let saved = crate::manage::organize::Organizing::load(&store);
    let row = store.message(&oldest).unwrap().unwrap();
    assert!(saved.is_pinned(&row));
    assert_eq!(saved.pin_limit(), 2);
    // Unpinned: back in its place.
    act(
        &view,
        Action::Organize(OrgAction::TogglePin(oldest.clone())),
        cx,
    );
    view.read_with(cx, |this, _| {
        assert_eq!(subjects(this)[0], "Message 2");
        assert_eq!(subjects(this).last().unwrap(), "Message 1");
    });
    // Pinned past the limit elsewhere (a server's, or a larger limit
    // then): only the limit's worth is anchored, the rest in place.
    let third = store.message(&old).unwrap().unwrap();
    let first = store.message(&oldest).unwrap().unwrap();
    store.set_local_pins(&[third, first], true).unwrap();
    view.update(cx, |this, cx| {
        this.org.overlay.pins = Arc::new(crate::manage::pins::LocalPins::load(&this.backend.store));
        this.filter(cx);
        assert_eq!(subjects(this)[..3], ["Message 3", "Message 2", "Message 6"]);
        assert_eq!(subjects(this).last().unwrap(), "Message 1");
    });
}

/// Two alerts grouped by their subject are split apart from the list's
/// menu and grouped again; two conversations a mail app broke apart are
/// merged from the selection's menu.
#[gpui::test]
fn conversations_are_split_and_merged_from_the_menu(cx: &mut TestAppContext) {
    let (store, account) = inbox_of(vec![
        mail("a1", "Disk almost full", 1_700_000_001),
        mail("a2", "Re: Disk almost full", 1_700_000_002),
        mail("l1", "Lunch on Friday", 1_700_000_003),
        mail("l2", "sounds good", 1_700_000_004),
    ]);
    let (view, cx) = open(store.clone(), cx);
    act(
        &view,
        Action::OpenMailbox(account.clone(), Folder::Inbox.into()),
        cx,
    );
    view.update(cx, |this, cx| {
        this.org.threaded = true;
        this.filter(cx);
    });
    let (alert, lunch, reply) = view.read_with(cx, |this, _| {
        assert_eq!(this.visible.len(), 3, "{:?}", subjects(this));
        (
            id_of(this, "Re: Disk almost full"),
            id_of(this, "Lunch on Friday"),
            id_of(this, "sounds good"),
        )
    });
    // Split.
    view.read_with(cx, |this, _| {
        assert!(offers(this, &alert, |a| matches!(
            a,
            OrgAction::SplitThread(_)
        )));
        assert!(!offers(this, &alert, |a| matches!(
            a,
            OrgAction::RestoreThread(_)
        )));
    });
    act(
        &view,
        Action::Organize(OrgAction::SplitThread(alert.clone())),
        cx,
    );
    view.read_with(cx, |this, _| {
        assert_eq!(this.visible.len(), 4, "{:?}", subjects(this));
        assert!(this.thread_counts.is_empty());
        assert!(!this.error, "{}", this.status);
        assert!(offers(this, &alert, |a| matches!(
            a,
            OrgAction::RestoreThread(_)
        )));
    });
    assert!(
        !crate::manage::threading::ThreadOverrides::load(&store).is_empty(),
        "kept in the store"
    );
    // Grouped automatically again.
    act(
        &view,
        Action::Organize(OrgAction::RestoreThread(alert.clone())),
        cx,
    );
    view.read_with(cx, |this, _| assert_eq!(this.visible.len(), 3));
    assert!(crate::manage::threading::ThreadOverrides::load(&store).is_empty());
    // Merged from the selection.
    view.update(cx, |this, _| {
        this.selection = HashSet::from([lunch.clone(), reply.clone()]);
        assert!(offers(this, &lunch, |a| matches!(
            a,
            OrgAction::MergeThreads
        )));
    });
    act(&view, Action::Organize(OrgAction::MergeThreads), cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.visible.len(), 2, "{:?}", subjects(this));
        let row = this
            .visible
            .iter()
            .copied()
            .find(|&i| this.messages[i].id == reply)
            .unwrap();
        assert_eq!(this.thread_counts.get(&row), Some(&2));
        // The reader gathers the same conversation.
        let m = &this.messages[row];
        assert_eq!(
            super::thread::conversation(&this.messages, m, this.org.threads()).len(),
            2
        );
    });
    // A reopened window reads them back.
    let org = crate::manage::organize::Organizing::load(&store);
    let row = store.message(&lunch).unwrap().unwrap();
    assert!(org.threads().manual_of(&row).is_some());
}
