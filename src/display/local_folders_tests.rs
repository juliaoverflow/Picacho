//! Local Folders in the window (`local_folders.rs`): the page, its
//! dialogs, and mail copied, moved, archived and restored through it.
use super::super::tests::{act, frame, open, store};
use super::*;
use crate::manage::backend::local_folders::FolderPath;
use std::prelude::v1::test;
use std::sync::atomic::AtomicBool;

const ONE: &[u8] = b"From: Ana <ana@example.org>\r\nTo: qa@example.com\r\nSubject: Quarterly report\r\nDate: Mon, 1 Jan 2024 10:00:00 +0000\r\nMessage-ID: <1@x>\r\n\r\nThe numbers are in.\r\n";
const TWO: &[u8] = b"From: Bo <bo@example.org>\r\nTo: qa@example.com\r\nSubject: Lunch\r\nDate: Tue, 2 Jan 2024 10:00:00 +0000\r\nMessage-ID: <2@x>\r\n\r\nNoon?\r\n";

/// A POP3 account (its mail on this computer, so nothing needs a server)
/// with two messages in its inbox, their sources saved.
fn seeded(
    cx: &mut TestAppContext,
) -> (Entity<MailApp>, &mut VisualTestContext, Arc<Store>, Account) {
    let store = store();
    let mut a = Account::new(Provider::Pop3);
    a.name = "QA".into();
    a.email = "qa@example.com".into();
    store.save_account(&a).unwrap();
    for (i, raw) in [ONE, TWO].into_iter().enumerate() {
        let id = format!("{}:pop:{i}", a.id);
        let m = crate::sync::mime::parse_message(raw, &a, &id, Folder::Inbox, "", 0).unwrap();
        // The row first: a source is kept for a message listed.
        store.save_messages(&[m]).unwrap();
        store.save_raw(&id, raw).unwrap();
    }
    let (view, cx) = open(store.clone(), cx);
    (view, cx, store, a)
}

fn inbox_ids(store: &Store, a: &Account) -> Vec<String> {
    let mut ids: Vec<String> = store
        .messages(&a.id, Mailbox::Standard(Folder::Inbox), 10)
        .unwrap()
        .into_iter()
        .map(|m| m.id)
        .collect();
    ids.sort();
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
fn local_folders_keep_mail_apart_from_its_account(cx: &mut TestAppContext) {
    let (view, cx, store, a) = seeded(cx);
    frame(cx);
    assert!(
        cx.debug_bounds("open-local-folders").is_some(),
        "in the sidebar"
    );
    act(
        &view,
        Action::Calendar(calendar_views::CalAction::Open(
            calendar_views::AppView::LocalFolders,
        )),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("local-folders-page").is_some());
    assert!(cx.debug_bounds("local-folders-empty").is_some(), "none yet");

    // A new folder, named in its dialog, opens on the page.
    act(&view, Action::Local(LocalAction::NewFolder(None)), cx);
    view.read_with(cx, |this, _| {
        assert!(matches!(
            this.modal,
            Some(Modal::Local(LocalModal::NewFolder {
                parent: None,
                then: None
            }))
        ))
    });
    frame(cx);
    assert!(cx.debug_bounds("local-new-folder").is_some());
    // A name that can't be a folder is refused in the dialog.
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.local_view.name, "a/b", w, cx)
    });
    act(&view, Action::Local(LocalAction::SaveName), cx);
    view.read_with(cx, |this, _| {
        assert!(this.modal.is_some() && this.error, "kept open, saying why")
    });
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.local_view.name, "Archive", w, cx)
    });
    act(&view, Action::Local(LocalAction::SaveName), cx);
    let archive = FolderPath::new(&["Archive"]).unwrap();
    view.read_with(cx, |this, _| assert!(this.modal.is_none()));
    let backend = view.read_with(cx, |this, _| this.backend.clone());
    assert_eq!(backend.local_folders().unwrap().len(), 1);

    // From the mail: a message's menu offers Local Folders.
    act(
        &view,
        Action::Calendar(calendar_views::CalAction::Close),
        cx,
    );
    let ids = inbox_ids(&store, &a);
    assert_eq!(ids.len(), 2);
    let menu = view.read_with(cx, |this, _| {
        labels(this.local_entries(&MoveTarget::Mail(ids.clone())))
    });
    assert_eq!(menu.len(), 2, "{menu:?}");
    let choices = view.read_with(cx, |this, _| labels(this.local_mail_entries(&ids, false)));
    assert!(choices.iter().any(|l| l == "Archive"), "{choices:?}");

    // Copied: kept in the account too.
    act(
        &view,
        Action::Local(LocalAction::CopyMail(ids.clone(), archive.clone(), false)),
        cx,
    );
    assert_eq!(backend.local_messages(&archive).unwrap().len(), 2);
    assert_eq!(inbox_ids(&store, &a).len(), 2);
    // Moved: not copied again, and gone from the account and the list.
    act(
        &view,
        Action::Local(LocalAction::CopyMail(ids.clone(), archive.clone(), true)),
        cx,
    );
    assert_eq!(backend.local_messages(&archive).unwrap().len(), 2);
    assert!(inbox_ids(&store, &a).is_empty());
    view.read_with(cx, |this, _| {
        assert!(this.messages.iter().all(|m| !ids.contains(&m.id)));
        assert!(this.local_view.job.is_none(), "done");
    });

    // On the page: the folder's messages, previewed.
    act(
        &view,
        Action::Calendar(calendar_views::CalAction::Open(
            calendar_views::AppView::LocalFolders,
        )),
        cx,
    );
    act(
        &view,
        Action::Local(LocalAction::OpenFolder(archive.clone())),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("local-message-0").is_some());
    assert!(cx.debug_bounds("local-message-1").is_some());
    let listed = backend.local_messages(&archive).unwrap();
    let uniques: Vec<String> = listed.iter().map(|m| m.unique.clone()).collect();
    act(
        &view,
        Action::Local(LocalAction::Focus(uniques[0].clone())),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("local-preview-mail").is_some());
    let entries = view.read_with(cx, |this, _| {
        labels(this.local_message_entries(&uniques[0]))
    });
    assert!(entries.iter().any(|l| l.contains("Account")), "{entries:?}");

    // Moved back to the account's inbox, leaving the folder.
    act(
        &view,
        Action::Local(LocalAction::Restore(
            uniques.clone(),
            a.id.clone(),
            Mailbox::Standard(Folder::Inbox),
            true,
        )),
        cx,
    );
    assert_eq!(inbox_ids(&store, &a).len(), 2);
    assert!(backend.local_messages(&archive).unwrap().is_empty());
    frame(cx);
    assert!(cx.debug_bounds("local-folders-no-messages").is_some());
}

#[gpui::test]
fn a_mailbox_archives_into_local_folders_from_its_menu(cx: &mut TestAppContext) {
    let (view, cx, store, a) = seeded(cx);
    let inbox = Mailbox::Standard(Folder::Inbox);
    let entries = view.read_with(cx, |this, _| {
        labels(this.mailbox_entries(&a.id, inbox.clone()))
    });
    assert!(
        entries
            .iter()
            .any(|l| l == t!("local-folders-archive-mailbox")),
        "{entries:?}"
    );
    act(
        &view,
        Action::Local(LocalAction::ArchiveMailbox(a.id.clone(), inbox.clone())),
        cx,
    );
    view.read_with(cx, |this, _| {
        assert!(matches!(
            this.modal,
            Some(Modal::Local(LocalModal::Archive))
        ))
    });
    frame(cx);
    assert!(cx.debug_bounds("local-archive").is_some());
    assert!(cx.debug_bounds("local-archive-remove").is_some());
    // Older than two years, and removed once saved.
    act(&view, Action::Local(LocalAction::ArchiveDays(730)), cx);
    act(&view, Action::Local(LocalAction::ArchiveRemove), cx);
    act(&view, Action::Local(LocalAction::ArchiveStart), cx);
    view.read_with(cx, |this, _| assert!(this.modal.is_none()));
    // Into a folder named after the account and the mailbox.
    let target = FolderPath::new(&["qa@example.com", "Inbox"]).unwrap();
    let backend = view.read_with(cx, |this, _| this.backend.clone());
    assert_eq!(backend.local_messages(&target).unwrap().len(), 2);
    assert!(inbox_ids(&store, &a).is_empty());

    // Starred is made of other mailboxes: archived, never removed.
    act(
        &view,
        Action::Local(LocalAction::ArchiveMailbox(
            a.id.clone(),
            Mailbox::Standard(Folder::Starred),
        )),
        cx,
    );
    act(&view, Action::Local(LocalAction::ArchiveRemove), cx);
    frame(cx);
    assert!(cx.debug_bounds("local-archive-remove").is_none());
}

const HTML: &[u8] = b"From: Cy <cy@example.org>\r\nTo: qa@example.com\r\nSubject: Newsletter\r\nDate: Wed, 3 Jan 2024 10:00:00 +0000\r\nMessage-ID: <3@x>\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=b\r\n\r\n--b\r\nContent-Type: text/html; charset=utf-8\r\n\r\n<p>Hello <b>there</b><img src=\"https://example.org/pixel.png\"></p>\r\n--b\r\nContent-Type: text/plain; name=notes.txt\r\nContent-Disposition: attachment; filename=notes.txt\r\n\r\nattached notes\r\n--b--\r\n";

/// The preview draws HTML as the reader does, remote content blocked
/// until allowed, and plain text on request; attachments are offered.
/// Deleting moves to the Trash, whose menu empties it.
#[gpui::test]
fn the_preview_draws_html_and_deleting_goes_to_the_trash(cx: &mut TestAppContext) {
    let (view, cx, _store, _a) = seeded(cx);
    let backend = view.read_with(cx, |this, _| this.backend.clone());
    let folder = backend.create_local_folder(None, "News").unwrap();
    let file = backend.store.path.join("news.eml");
    crate::sys::fs::write(&file, HTML).unwrap();
    backend
        .import_into_local(&[file], &folder, &AtomicBool::new(false))
        .unwrap();
    let unique = backend.local_messages(&folder).unwrap()[0].unique.clone();
    assert_eq!(
        backend.local_attachment(&folder, &unique, 1).unwrap(),
        b"attached notes"
    );
    act(
        &view,
        Action::Calendar(calendar_views::CalAction::Open(
            calendar_views::AppView::LocalFolders,
        )),
        cx,
    );
    act(
        &view,
        Action::Local(LocalAction::OpenFolder(folder.clone())),
        cx,
    );
    act(&view, Action::Local(LocalAction::Focus(unique.clone())), cx);
    frame(cx);
    assert!(cx.debug_bounds("local-preview-html-body").is_some());
    assert!(cx.debug_bounds("local-preview-remote").is_some(), "blocked");
    assert!(cx.debug_bounds("local-attachment-1").is_some());
    act(&view, Action::Local(LocalAction::AllowRemote), cx);
    frame(cx);
    assert!(cx.debug_bounds("local-preview-remote").is_none());
    act(&view, Action::Local(LocalAction::ToggleHtml), cx);
    frame(cx);
    assert!(cx.debug_bounds("local-preview-text").is_some());
    assert!(cx.debug_bounds("local-preview-html-body").is_none());

    // Deleted: into the Trash, at once.
    act(&view, Action::Local(LocalAction::Delete(vec![unique])), cx);
    assert!(backend.local_messages(&folder).unwrap().is_empty());
    let trash = backend.local_trash().unwrap();
    assert_eq!(backend.local_messages(&trash).unwrap().len(), 1);
    let menu = view.read_with(cx, |this, _| labels(this.local_folder_entries(&trash)));
    assert_eq!(menu.last().map(String::as_str), Some(t!("ui-empty-trash")));
    act(&view, Action::Local(LocalAction::EmptyTrash), cx);
    assert!(backend.local_messages(&trash).unwrap().is_empty());
    // The folder itself goes to the Trash too.
    act(
        &view,
        Action::Local(LocalAction::DeleteFolder(folder.clone())),
        cx,
    );
    let names: Vec<String> = backend
        .local_folders()
        .unwrap()
        .into_iter()
        .map(|f| f.path.key())
        .collect();
    assert_eq!(names, ["Trash", "Trash/News"]);
}

/// Shows Local Folders as on a phone or tablet of `width` by `height`, and
/// says which panes are drawn: the tree, the messages, the message.
fn touch_panes(
    width: f32,
    height: f32,
    view: &Entity<MailApp>,
    cx: &mut VisualTestContext,
) -> (bool, bool, bool) {
    view.update(cx, |this, cx| {
        this.mobile.on = true;
        this.mobile.fake_insets = Some(mobile::Insets::default());
        cx.notify();
    });
    cx.simulate_resize(size(px(width), px(height)));
    cx.run_until_parked();
    frame(cx);
    frame(cx);
    (
        cx.debug_bounds("local-folders-tree").is_some(),
        cx.debug_bounds("local-message-0").is_some(),
        cx.debug_bounds("local-preview").is_some(),
    )
}

/// A tablet keeps the folders beside the messages, and the message open
/// beside both where it has room; a phone shows one at a time, and Back
/// steps back through them before leaving.
#[gpui::test]
fn a_tablet_lays_local_folders_side_by_side(cx: &mut TestAppContext) {
    let (view, cx, store, a) = seeded(cx);
    let backend = view.read_with(cx, |this, _| this.backend.clone());
    let archive = backend.create_local_folder(None, "Archive").unwrap();
    act(
        &view,
        Action::Local(LocalAction::CopyMail(
            inbox_ids(&store, &a),
            archive.clone(),
            false,
        )),
        cx,
    );
    act(
        &view,
        Action::Calendar(calendar_views::CalAction::Open(
            calendar_views::AppView::LocalFolders,
        )),
        cx,
    );
    act(
        &view,
        Action::Local(LocalAction::OpenFolder(archive.clone())),
        cx,
    );
    let unique = backend.local_messages(&archive).unwrap()[0].unique.clone();
    act(&view, Action::Local(LocalAction::Focus(unique)), cx);

    // An iPad in landscape: all three.
    assert_eq!(touch_panes(1180., 820., &view, cx), (true, true, true));
    view.read_with(cx, |this, _| assert!(this.local_folders_back().is_none()));
    // Upright: the folders, beside the message that took the messages'
    // place; Back goes back to the messages, the folders staying.
    assert_eq!(touch_panes(820., 1180., &view, cx), (true, false, true));
    view.update_in(cx, |this, w, cx| this.close(w, cx));
    assert_eq!(touch_panes(820., 1180., &view, cx), (true, true, false));
    view.read_with(cx, |this, _| {
        assert_eq!(
            this.app_view,
            Some(calendar_views::AppView::LocalFolders),
            "still in Local Folders"
        );
        assert!(this.local_folders_back().is_none());
    });
    // A phone: one at a time, and Back from the messages to the folders.
    assert_eq!(touch_panes(390., 844., &view, cx), (false, true, false));
    view.update_in(cx, |this, w, cx| this.close(w, cx));
    assert_eq!(touch_panes(390., 844., &view, cx), (true, false, false));
    // Then out of Local Folders.
    view.update_in(cx, |this, w, cx| this.close(w, cx));
    view.read_with(cx, |this, _| assert_eq!(this.app_view, None));
}

#[test]
fn panes_follow_the_room_and_the_screen() {
    use super::local_folders::{Panes, panes};
    // A desktop window: all, or one at a time.
    assert_eq!(panes(1200., false), Panes::All);
    assert_eq!(panes(899., false), Panes::One);
    assert_eq!(panes(700., false), Panes::One);
    // A tablet keeps the folders beside the rest down to an iPad upright.
    assert_eq!(panes(1180., true), Panes::All);
    assert_eq!(panes(820., true), Panes::TreeBeside);
    assert_eq!(panes(600., true), Panes::TreeBeside);
    assert_eq!(panes(599., true), Panes::One);
    // A phone has no room (`Mobile::pane_room`).
    assert_eq!(panes(0., true), Panes::One);
}

/// A Maildir tree mbsync keeps, chosen as the location: taken as kept in
/// sync (the location menu says so, and turns it off), watched once read,
/// and what mbsync delivers there shows on the page once the tree settles.
#[gpui::test]
fn changes_another_app_makes_show_on_the_page(cx: &mut TestAppContext) {
    let (view, cx, store, _) = seeded(cx);
    let mail = store.path.join("Mail");
    for sub in ["cur", "new", "tmp"] {
        crate::sys::fs::create_dir_all(mail.join("INBOX").join(sub)).unwrap();
    }
    crate::sys::fs::write(mail.join("INBOX/.uidvalidity"), "1\n1\n").unwrap();
    crate::sys::fs::write(mail.join("INBOX/cur/1700000000.R1.host,U=1:2,S"), ONE).unwrap();
    let chosen = mail.clone();
    view.update(cx, |this, cx| this.set_local_location(Some(chosen), cx));
    cx.run_until_parked();
    act(
        &view,
        Action::Calendar(calendar_views::CalAction::Open(
            calendar_views::AppView::LocalFolders,
        )),
        cx,
    );
    let inbox = FolderPath::new(&["INBOX"]).unwrap();
    act(&view, Action::Local(LocalAction::OpenFolder(inbox)), cx);
    view.read_with(cx, |this, _| {
        let v = &this.local_view;
        assert!(v.synced && v.root_chosen);
        assert_eq!(v.messages.len(), 1);
        let watch = v.watch.as_ref().expect("watched once read");
        assert_eq!(watch.root(), crate::sys::fs::canonicalize(&mail).unwrap());
        let menu = this.local_location_entries();
        assert!(
            menu.iter().any(|e| matches!(
                e,
                Entry::Item { label, checked: true, .. }
                    if label.as_ref() == t!("local-folders-synced")
            )),
            "said in the location menu"
        );
    });

    // mbsync delivers: noticed (by the system, else by polling), and read
    // again once the tree has been quiet a moment.
    crate::sys::fs::write(mail.join("INBOX/new/1700000100.R2.host,U=2"), TWO).unwrap();
    let watch = view.read_with(cx, |this, _| this.local_view.watch.clone().unwrap());
    let deadline = web_time::Instant::now() + Duration::from_secs(10);
    while !watch.poll() && !watch.pending() && web_time::Instant::now() < deadline {
        crate::sys::thread::sleep(Duration::from_millis(50));
    }
    crate::sys::thread::sleep(crate::manage::local_watch::QUIET + Duration::from_millis(200));
    view.update(cx, |this, cx| this.local_watch_tick(cx));
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        assert_eq!(this.local_view.messages.len(), 2, "read again");
        assert!(this.local_view.messages.iter().any(|m| !m.read));
    });

    // Turned off from the menu.
    act(&view, Action::Local(LocalAction::ToggleSynced), cx);
    let backend = view.read_with(cx, |this, _| {
        assert!(!this.local_view.synced);
        this.backend.clone()
    });
    assert!(!backend.local_synced());
}
