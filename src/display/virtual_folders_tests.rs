//! Favorite folders pinned atop the sidebar, and virtual folders: saved
//! searches that look only in some folders.
use super::organize::OrgAction;
use super::tests::{act, frame, open, store};
use super::*;
use crate::manage::organize::{FolderRef, Organizing};
use std::prelude::v1::test;

const RECEIPTS: &str = "INBOX/Receipts";

fn org(action: OrgAction) -> Action {
    Action::Organize(action)
}

fn receipts() -> Mailbox {
    Mailbox::Remote(RECEIPTS.into())
}

/// Two accounts with the sample mail spread over their Inbox, Receipts
/// and Sent: (view, its context, the store, Work's id, Home's id).
fn foldered(
    cx: &mut TestAppContext,
) -> (
    Entity<MailApp>,
    &mut VisualTestContext,
    Arc<Store>,
    String,
    String,
) {
    let store = store();
    let mut ids = Vec::new();
    for (name, email) in [("Work", "work@example.com"), ("Home", "home@example.com")] {
        let mut a = Account::new(Provider::Imap);
        a.name = name.into();
        a.email = email.into();
        store.save_account(&a).unwrap();
        let mut mails = demo_mail();
        for (i, m) in mails.iter_mut().enumerate() {
            m.account = a.id.as_str().into();
            m.id = format!("{}:{}", a.id, m.id);
            match i % 4 {
                0 => {
                    m.folder = Folder::Other;
                    m.remote_folder = RECEIPTS.into();
                }
                1 => {
                    m.folder = Folder::Sent;
                    m.remote_folder = "Sent".into();
                }
                _ => {}
            }
        }
        store.save_messages(&mails).unwrap();
        store
            .save_folders(
                &a.id,
                &[RemoteFolder {
                    name: RECEIPTS.into(),
                    label: "Receipts".into(),
                    depth: 0,
                    nestable: true,
                    subscribed: None,
                }],
            )
            .unwrap();
        ids.push(a.id);
    }
    let (view, cx) = open(store.clone(), cx);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let home = ids.pop().unwrap();
    let work = ids.pop().unwrap();
    (view, cx, store, work, home)
}

/// The listed messages' ids, sorted.
fn listed(view: &Entity<MailApp>, cx: &mut VisualTestContext) -> Vec<String> {
    view.read_with(cx, |this, _| {
        let mut ids: Vec<String> = this
            .visible
            .iter()
            .map(|&i| this.messages[i].id.clone())
            .collect();
        ids.sort();
        ids
    })
}

/// The cached messages of `folders` that `keep` keeps, ids sorted.
fn cached(store: &Store, folders: &[FolderRef], keep: impl Fn(&Mail) -> bool) -> Vec<String> {
    let mut accounts: Vec<&str> = folders.iter().map(|f| f.account.as_str()).collect();
    accounts.dedup();
    let mut ids: Vec<String> = accounts
        .into_iter()
        .flat_map(|a| store.summaries(a, Folder::All).unwrap())
        .filter(|m| folders.iter().any(|f| f.holds(m)) && keep(m))
        .map(|m| m.id)
        .collect();
    ids.sort();
    ids.dedup();
    ids
}

fn labels(entries: Vec<Entry>) -> Vec<String> {
    entries
        .into_iter()
        .filter_map(|e| match e {
            Entry::Item { label, .. } => Some(label.to_string()),
            Entry::Separator => None,
        })
        .collect()
}

#[gpui::test]
fn favorites_are_pinned_above_the_accounts(cx: &mut TestAppContext) {
    let (view, cx, store, work, home) = foldered(cx);
    frame(cx);
    assert!(cx.debug_bounds("sidebar-favorites").is_none(), "none yet");

    // A folder's menu offers it.
    let menu = view.read_with(cx, |this, _| {
        labels(this.mailbox_entries(&work, receipts()))
    });
    assert!(menu.contains(&"Add to Favorites".to_owned()), "{menu:?}");
    assert_eq!(menu.last().map(String::as_str), Some("Delete Folder…"));

    act(
        &view,
        org(OrgAction::ToggleFavorite(work.clone(), receipts())),
        cx,
    );
    act(
        &view,
        org(OrgAction::ToggleFavorite(
            home.clone(),
            Folder::Inbox.into(),
        )),
        cx,
    );
    let menu = view.read_with(cx, |this, _| {
        labels(this.mailbox_entries(&work, receipts()))
    });
    assert!(
        menu.contains(&"Remove from Favorites".to_owned()),
        "{menu:?}"
    );
    assert_eq!(
        Organizing::load(&store).favorites,
        [
            FolderRef::new(work.clone(), receipts()),
            FolderRef::new(home.clone(), Folder::Inbox),
        ],
        "kept"
    );

    // Listed first, above the accounts' own folders.
    frame(cx);
    let first = cx.debug_bounds("favorite-0").expect("the first favorite");
    let second = cx.debug_bounds("favorite-1").expect("the second favorite");
    let inbox = cx
        .debug_bounds(Box::leak(format!("nav-{work}-inbox").into_boxed_str()))
        .expect("Work's inbox");
    assert!(first.top() < second.top() && second.top() < inbox.top());

    // Clicking one opens its folder.
    cx.simulate_click(first.center(), Modifiers::none());
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        assert_eq!(this.account.as_ref(), Some(&work));
        assert_eq!(this.mailbox(), receipts());
    });

    // They move, and go.
    act(&view, org(OrgAction::MoveFavorite(1, -1)), cx);
    view.read_with(cx, |this, _| {
        assert_eq!(
            this.org.favorites[0],
            FolderRef::new(home.clone(), Folder::Inbox)
        );
    });
    act(&view, org(OrgAction::RemoveFavorite(0)), cx);
    act(
        &view,
        org(OrgAction::ToggleFavorite(work.clone(), receipts())),
        cx,
    );
    assert!(Organizing::load(&store).favorites.is_empty());
    frame(cx);
    assert!(cx.debug_bounds("sidebar-favorites").is_none());
}

#[gpui::test]
fn virtual_folders_list_only_their_folders(cx: &mut TestAppContext) {
    let (view, cx, store, work, home) = foldered(cx);
    act(
        &view,
        Action::OpenMailbox(home.clone(), Folder::Inbox.into()),
        cx,
    );

    // From a folder's menu: the editor, that folder chosen.
    act(
        &view,
        org(OrgAction::NewVirtualFolder(Some((
            work.clone(),
            receipts(),
        )))),
        cx,
    );
    view.read_with(cx, |this, _| {
        assert_eq!(this.page, Page::Organizing);
        let draft = this.org_ui.vf.as_ref().expect("the editor");
        assert_eq!(draft.folders, [FolderRef::new(work.clone(), receipts())]);
    });
    frame(cx);
    assert!(cx.debug_bounds("virtual-folder-editor").is_some());
    // Without folders there's nothing to keep.
    act(
        &view,
        org(OrgAction::VirtualFolderToggle(FolderRef::new(
            work.clone(),
            receipts(),
        ))),
        cx,
    );
    act(&view, org(OrgAction::SaveVirtualFolder), cx);
    view.read_with(cx, |this, _| {
        assert!(this.org.saved_searches.is_empty());
        assert!(this.org_ui.vf.is_some(), "still being put together");
    });
    // Unread in Work's Receipts and Sent (Home's Inbox chosen, then not).
    let folders = vec![
        FolderRef::new(work.clone(), receipts()),
        FolderRef::new(work.clone(), Folder::Sent),
    ];
    for f in folders.iter().cloned().chain(std::iter::repeat_n(
        FolderRef::new(home.clone(), Folder::Inbox),
        2,
    )) {
        act(&view, org(OrgAction::VirtualFolderToggle(f)), cx);
    }
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.org_ui.vf_name, "Unread at work", w, cx);
        MailApp::set(&this.org_ui.vf_query, "is:unread", w, cx);
    });
    act(&view, org(OrgAction::SaveVirtualFolder), cx);
    // Counts are read again past the pause between one reading and the next.
    for _ in 0..3 {
        cx.executor().advance_clock(Duration::from_millis(500));
        cx.run_until_parked();
    }
    let unread = cached(&store, &folders, |m| m.unread);
    assert!(!unread.is_empty(), "the sample has unread mail there");
    view.read_with(cx, |this, _| {
        assert!(this.org_ui.vf.is_none());
        let s = &this.org.saved_searches[0];
        assert_eq!(
            (s.name.as_str(), s.query.as_str()),
            ("Unread at work", "is:unread")
        );
        assert_eq!(s.folders, folders);
        // Counted with the sidebar's other counts.
        assert_eq!(this.saved_search_count(s), unread.len());
    });
    assert_eq!(Organizing::load(&store).saved_searches[0].folders, folders);

    // In the sidebar, with its count.
    act(&view, Action::Close, cx);
    frame(cx);
    assert!(cx.debug_bounds("saved-search-0").is_some());

    // Opened: Work's mail alone, only those folders' unread.
    act(&view, org(OrgAction::OpenSavedSearch(0)), cx);
    view.read_with(cx, |this, cx| {
        assert_eq!(this.account.as_ref(), Some(&work));
        assert_eq!(this.folder, Folder::All);
        let results = this.local_results.as_ref().expect("its results");
        assert_eq!(results.saved.as_ref().unwrap().name, "Unread at work");
        assert_eq!(results.back, Some((home.clone(), Folder::Inbox.into())));
        assert_eq!(this.mailbox_label(), "Unread at work");
        assert_eq!(MailApp::value(&this.search, cx), "is:unread");
    });
    assert_eq!(listed(&view, cx), unread);

    // Back goes where it was opened from.
    act(&view, Action::CloseSearch, cx);
    view.read_with(cx, |this, _| {
        assert!(this.local_results.is_none());
        assert_eq!(this.account.as_ref(), Some(&home));
        assert_eq!(this.folder, Folder::Inbox);
    });

    // Changed in the editor: everything in them, renamed.
    act(&view, org(OrgAction::EditSavedSearch(0)), cx);
    view.update_in(cx, |this, w, cx| {
        assert_eq!(MailApp::value(&this.org_ui.vf_query, cx), "is:unread");
        MailApp::set(&this.org_ui.vf_name, "", w, cx);
        MailApp::set(&this.org_ui.vf_query, "", w, cx);
    });
    act(&view, org(OrgAction::SaveVirtualFolder), cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.org.saved_searches.len(), 1, "changed, not added");
        let s = &this.org.saved_searches[0];
        assert_eq!(s.name, "Receipts, Sent", "named for its folders");
        assert!(s.query.is_empty());
    });
}

#[gpui::test]
fn virtual_folders_span_accounts_and_keep_their_folders_when_searched(cx: &mut TestAppContext) {
    let (view, cx, store, work, home) = foldered(cx);
    let folders = vec![
        FolderRef::new(work.clone(), receipts()),
        FolderRef::new(home.clone(), receipts()),
    ];
    view.update(cx, |this, cx| {
        this.org
            .saved_searches
            .push(crate::manage::organize::SavedSearch {
                name: "All receipts".into(),
                query: String::new(),
                folders: folders.clone(),
            });
        this.save_org(cx);
    });
    act(&view, org(OrgAction::OpenSavedSearch(0)), cx);
    let everything = cached(&store, &folders, |_| true);
    view.read_with(cx, |this, cx| {
        assert_eq!(
            this.account.as_deref(),
            Some(ALL_MAIL),
            "both accounts' mail"
        );
        assert_eq!(MailApp::value(&this.search, cx), "", "no search to show");
    });
    assert_eq!(listed(&view, cx), everything);
    assert!(everything.iter().any(|id| id.starts_with(&work)));
    assert!(everything.iter().any(|id| id.starts_with(&home)));

    // A search in it looks only in its folders.
    act(&view, Action::SearchFor("is:unread".into()), cx);
    assert_eq!(listed(&view, cx), cached(&store, &folders, |m| m.unread));
    // In a tab of its own, it comes back after a restart, its folders kept.
    act(&view, Action::Tabs(tabs::TabAction::New(None)), cx);
    act(&view, Action::Tabs(tabs::TabAction::Switch(0)), cx);
    store.flush();
    {
        let (restarted, cx) = open(store.clone(), cx);
        cx.run_until_parked();
        restarted.read_with(cx, |this, cx| {
            let saved = this
                .local_results
                .as_ref()
                .and_then(|r| r.saved.as_ref())
                .expect("the virtual folder's results");
            assert_eq!(saved.name, "All receipts");
            assert_eq!(saved.folders.as_ref(), folders.as_slice());
            assert_eq!(MailApp::value(&this.search, cx), "is:unread");
        });
        assert_eq!(
            listed(&restarted, cx),
            cached(&store, &folders, |m| m.unread)
        );
    }
    // And saved, keeps them.
    act(&view, org(OrgAction::SaveSearch), cx);
    view.read_with(cx, |this, _| {
        let s = &this.org.saved_searches[1];
        assert_eq!(s.query, "is:unread");
        assert_eq!(s.folders, folders);
    });

    // Its folders gone, it can't be opened.
    view.update(cx, |this, _| this.folders.clear());
    act(&view, Action::CloseSearch, cx);
    act(&view, org(OrgAction::OpenSavedSearch(0)), cx);
    view.read_with(cx, |this, _| assert!(this.local_results.is_none()));

    // Removing one that's being edited leaves the editor with a new one.
    act(&view, org(OrgAction::EditSavedSearch(1)), cx);
    act(&view, org(OrgAction::RemoveSavedSearch(0)), cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.org_ui.vf.as_ref().unwrap().editing, Some(0));
    });
    act(&view, org(OrgAction::RemoveSavedSearch(0)), cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.org_ui.vf.as_ref().unwrap().editing, None);
        assert!(this.org.saved_searches.is_empty());
    });
}

/// A virtual folder reads only its folders from the cache, draws only on
/// their accounts (whatever the workspace shows), and Refresh fetches
/// those folders.
#[gpui::test]
fn virtual_folders_load_and_refresh_only_their_folders(cx: &mut TestAppContext) {
    let (view, cx, store, work, home) = foldered(cx);
    let folders = vec![
        FolderRef::new(work.clone(), receipts()),
        FolderRef::new(home.clone(), Folder::Sent),
    ];
    view.update(cx, |this, cx| {
        this.org
            .saved_searches
            .push(crate::manage::organize::SavedSearch {
                name: "Mixed".into(),
                query: String::new(),
                folders: folders.clone(),
            });
        this.save_org(cx);
    });
    act(&view, org(OrgAction::OpenSavedSearch(0)), cx);
    let everything = cached(&store, &folders, |_| true);
    view.read_with(cx, |this, _| {
        assert_eq!(this.account.as_deref(), Some(ALL_MAIL));
        assert_eq!(this.scope.accounts, [work.clone(), home.clone()]);
        let mut held: Vec<String> = this.messages.iter().map(|m| m.id.clone()).collect();
        held.sort();
        assert_eq!(held, everything, "nothing else was read");
        // Refresh fetches each chosen folder of each account.
        let a = |id: &str| this.accounts.iter().find(|a| a.id == id).unwrap().clone();
        assert_eq!(this.view_mailboxes(&a(&work)), [receipts()]);
        assert_eq!(
            this.view_mailboxes(&a(&home)),
            [Mailbox::Standard(Folder::Sent)]
        );
    });
    assert_eq!(listed(&view, cx), everything);

    // One account's folders: that account, its chosen folders alone.
    view.update(cx, |this, cx| {
        this.org
            .saved_searches
            .push(crate::manage::organize::SavedSearch {
                name: "Work's".into(),
                query: String::new(),
                folders: vec![
                    FolderRef::new(work.clone(), Folder::Inbox),
                    FolderRef::new(work.clone(), Folder::Starred),
                ],
            });
        this.save_org(cx);
    });
    act(&view, Action::CloseSearch, cx);
    act(&view, org(OrgAction::OpenSavedSearch(1)), cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.account.as_ref(), Some(&work));
        assert_eq!(this.scope.accounts, std::slice::from_ref(&work));
        assert!(
            this.messages
                .iter()
                .all(|m| m.account == work && (m.folder == Folder::Inbox || m.starred))
        );
        // Starred isn't fetched by itself over IMAP: the inbox, once.
        let a = this.accounts.iter().find(|a| a.id == work).unwrap().clone();
        assert_eq!(this.view_mailboxes(&a), [Mailbox::Standard(Folder::Inbox)]);
    });

    // Opening a mailbox leaves the virtual folder behind.
    act(
        &view,
        Action::OpenMailbox(home.clone(), Folder::Inbox.into()),
        cx,
    );
    view.read_with(cx, |this, _| {
        assert!(this.within.is_none());
        assert_eq!(this.scope.accounts, std::slice::from_ref(&home));
    });
}

/// Favorites and virtual folders synced from another device, whose
/// account ids differ, show this device's accounts' folders by address.
#[gpui::test]
fn favorites_from_another_device_find_accounts_by_address(cx: &mut TestAppContext) {
    let (view, cx, store, work, _home) = foldered(cx);
    // As another device wrote them.
    let elsewhere = r#"{"favorites":[{"account":"other-device-id","email":"work@example.com","mailbox":{"Remote":"INBOX/Receipts"}}],
        "saved_searches":[{"name":"Work's receipts","query":"","folders":[{"account":"other-device-id","email":"WORK@example.com","mailbox":{"Remote":"INBOX/Receipts"}}]}]}"#;
    store.set_preference("organizing", elsewhere).unwrap();
    store.flush();
    let (restarted, cx) = open(store.clone(), cx);
    cx.simulate_resize(size(px(1440.), px(900.)));
    restarted.read_with(cx, |this, _| {
        assert_eq!(
            this.org.favorites,
            [FolderRef::new(work.clone(), receipts())]
        );
        assert_eq!(
            this.org.saved_searches[0].folders,
            [FolderRef::new(work.clone(), receipts())]
        );
    });
    frame(cx);
    assert!(cx.debug_bounds("favorite-0").is_some(), "shown here");
    // Not written back by itself: each device keeps its own ids.
    assert!(Organizing::load(&store).favorites[0].account == "other-device-id");
    drop(view);
}

/// The collapsed sidebar keeps the favorites, as buttons above the
/// accounts that open their folders.
#[gpui::test]
fn favorites_show_in_the_collapsed_sidebar(cx: &mut TestAppContext) {
    let (view, cx, _store, work, _home) = foldered(cx);
    act(
        &view,
        org(OrgAction::ToggleFavorite(work.clone(), receipts())),
        cx,
    );
    act(&view, Action::ToggleSidebar, cx);
    view.read_with(cx, |this, _| assert!(this.sidebar_collapsed));
    // Past the folding, whose outgoing sidebar (timed by the real clock)
    // lies over the rail meanwhile.
    view.update(cx, |this, _| this.sidebar_since = None);
    frame(cx);
    let button = cx
        .debug_bounds("rail-favorite-0")
        .expect("the favorite's button");
    let end = cx
        .debug_bounds("rail-favorites-end")
        .expect("the rule after them");
    assert!(button.bottom() <= end.top());
    let account = cx
        .debug_bounds(Box::leak(format!("rail-account-{work}").into_boxed_str()))
        .expect("Work's button");
    assert!(end.top() < account.top());
    cx.simulate_click(button.center(), Modifiers::none());
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        assert_eq!(this.account.as_ref(), Some(&work));
        assert_eq!(this.mailbox(), receipts());
    });
}

/// A virtual folder taking in the inbox doesn't count inbox mail waiting
/// for its delivery (`manage::delivery`), as it doesn't list it; one of
/// other folders counts as before.
#[test]
fn waiting_inbox_mail_isnt_counted_in_virtual_folders() {
    let store = store();
    let now = chrono::Utc::now().timestamp();
    let row = |id: &str, folder: Folder, date: i64| Mail {
        id: id.into(),
        account: "a".into(),
        from: "x@shop.example".into(),
        folder,
        unread: true,
        date,
        ..Mail::default()
    };
    store
        .save_messages(&[
            row("a:old", Folder::Inbox, now - 7200),
            row("a:new", Folder::Inbox, now - 600),
            row("a:kept", Folder::Archive, now - 600),
        ])
        .unwrap();
    let scope = |mailbox: Folder| {
        vec![FolderRef {
            account: "a".into(),
            mailbox: mailbox.into(),
            email: String::new(),
        }]
    };
    let (inbox, all, archive) = (
        scope(Folder::Inbox),
        scope(Folder::All),
        scope(Folder::Archive),
    );
    let count = || {
        super::virtual_folders::count_unread(
            &store,
            vec![inbox.clone(), all.clone(), archive.clone()],
        )
    };
    let before = count();
    assert_eq!((before[&inbox], before[&all], before[&archive]), (2, 3, 1));
    // One delivery a day, two minutes from now; delivered by hand an hour
    // ago: the newer inbox message waits.
    let local = chrono::Local::now();
    let minute = chrono::Timelike::hour(&local) * 60 + chrono::Timelike::minute(&local);
    let mut control = crate::manage::inbox_control::InboxControl::default();
    control.delivery.set_enabled(true, 0);
    control.delivery.times = vec![((minute + 2) % (24 * 60)) as u16];
    control.delivery.deliver_now(now - 3600);
    control.save(&store);
    let after = count();
    assert_eq!((after[&inbox], after[&all], after[&archive]), (1, 2, 1));
}
