//! Settings → Storage in the window (`storage.rs`): the page measured and
//! drawn, one account's lists or every one's, and Strip from it asking,
//! rewriting the message (an account's, and one in Local Folders) and
//! bringing the page back measured again.
use super::tests::{act, frame, open, store};
use super::*;
use std::prelude::v1::test;
use storage::StorageAction;

const SMALL: &[u8] = b"From: Bo <bo@example.org>\r\nTo: qa@example.com\r\nSubject: Lunch\r\nDate: Tue, 2 Jan 2024 10:00:00 +0000\r\nMessage-ID: <lunch@x>\r\n\r\nNoon?\r\n";

/// A received message: text, then a PDF (about 17 KB) and a picture
/// attached.
fn with_files() -> Vec<u8> {
    let head: &[u8] = b"From: Ana <ana@example.org>\r\n\
To: qa@example.com\r\n\
Subject: The plan\r\n\
Date: Sat, 24 Oct 2026 10:00:00 +0000\r\n\
Message-ID: <plan@example.org>\r\n\
MIME-Version: 1.0\r\n\
Content-Type: multipart/mixed; boundary=\"b\"\r\n\
\r\n\
--b\r\n\
Content-Type: text/plain; charset=utf-8\r\n\
\r\n\
The plan is attached.\r\n\
--b\r\n\
Content-Type: application/pdf; name=\"plan.pdf\"\r\n\
Content-Disposition: attachment; filename=\"plan.pdf\"\r\n\
Content-Transfer-Encoding: base64\r\n\
\r\n\
JVBERi0xLjQKJcfsj6IKUExBTkRBVEFQTEFOREFUQVBMQU5EQVRBUExBTkRBVEFQTEFO\r\n";
    let tail: &[u8] = b"--b\r\n\
Content-Type: image/png; name=\"photo.png\"\r\n\
Content-Disposition: attachment; filename=\"photo.png\"\r\n\
Content-Transfer-Encoding: base64\r\n\
\r\n\
iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGA\r\n\
--b--\r\n";
    let mut raw = head.to_vec();
    for _ in 0..300 {
        raw.extend_from_slice(&[b'A'; 76]);
        raw.extend_from_slice(b"\r\n");
    }
    raw.extend_from_slice(tail);
    raw
}

/// A POP3 account (its mail kept here, so nothing needs a server) with a
/// short message and one with attachments, their sources saved: the
/// store, the account and the message with attachments' id.
fn seeded() -> (Arc<Store>, Account, String) {
    let store = store();
    let mut a = Account::new(Provider::Pop3);
    a.name = "QA".into();
    a.email = "qa@example.com".into();
    store.save_account(&a).unwrap();
    let mut big = String::new();
    let files = with_files();
    for (i, raw) in [SMALL, files.as_slice()].into_iter().enumerate() {
        let id = format!("{}:pop:{i}", a.id);
        let m = crate::sync::mime::parse_message(raw, &a, &id, Folder::Inbox, "", 0).unwrap();
        // The row first: a source is kept for a message listed.
        store.save_messages(&[m]).unwrap();
        store.save_raw(&id, raw).unwrap();
        big = id;
    }
    (store, a, big)
}

/// Settings → Storage, measured.
fn open_storage(view: &Entity<MailApp>, cx: &mut VisualTestContext) {
    cx.simulate_resize(size(px(1440.), px(3000.)));
    act(view, Action::Settings, cx);
    act(view, Action::SettingsPage(Page::Storage), cx);
    cx.run_until_parked();
    frame(cx);
}

/// Whether the open question, once confirmed, brings Settings back.
fn asks_then_resumes(this: &MailApp) -> bool {
    match &this.modal {
        Some(Modal::Confirm(confirm)) => matches!(
            &*confirm.action,
            Action::Storage(StorageAction::Resume(_, true))
        ),
        _ => false,
    }
}

#[gpui::test]
fn the_storage_page_shows_what_takes_room(cx: &mut TestAppContext) {
    let (store, a, _) = seeded();
    let (view, cx) = open(store.clone(), cx);
    open_storage(&view, cx);
    view.read_with(cx, |this, _| {
        assert!(!this.storage_ui.loading);
        let report = this.storage_ui.report.as_ref().expect("measured");
        assert_eq!(report.accounts.len(), 1);
        assert_eq!(report.accounts[0].here.messages, 2);
        assert_eq!(report.messages(None)[0].subject, "The plan");
    });
    for s in [
        "storage-page",
        "storage-refresh",
        "storage-device-bar",
        "storage-device-mail-db",
        "storage-device-local-folders",
        "storage-sender-0",
        "storage-sender-show-0",
        "storage-message-0",
        "storage-strip-message-0",
        "storage-detach-message-0",
        "storage-attachment-0",
        "storage-strip-attachment-0",
    ] {
        assert!(cx.debug_bounds(s).is_some(), "{s}");
    }
    // What the server says, where it does: deleted mail it still keeps,
    // and its largest mailboxes.
    view.update(cx, |this, _| {
        this.quotas.insert(
            a.id.clone(),
            Some(crate::sync::transport::Quota {
                used_kib: 4096,
                limit_kib: 10_240,
                deleted_kib: Some((1024, 0)),
                ..Default::default()
            }),
        );
        this.storage_ui.server_folders.insert(
            a.id.clone(),
            Some(vec![crate::manage::backend::storage::ServerFolder {
                name: "INBOX".into(),
                bytes: 3 * 1024 * 1024,
                deleted: None,
                deleted_bytes: None,
            }]),
        );
    });
    frame(cx);
    assert!(
        cx.debug_bounds(format!("storage-server-folders-{}", a.id).leak())
            .is_some()
    );
    // The short message has nothing to strip.
    assert!(cx.debug_bounds("storage-message-1").is_some());
    assert!(cx.debug_bounds("storage-strip-message-1").is_none());
    // Lists for one account, or for every one; not for one that isn't.
    act(
        &view,
        Action::Storage(StorageAction::Filter(Some(a.id.clone()))),
        cx,
    );
    view.read_with(cx, |this, _| {
        assert_eq!(this.storage_ui.filter.as_deref(), Some(a.id.as_str()))
    });
    act(
        &view,
        Action::Storage(StorageAction::Filter(Some("gone".into()))),
        cx,
    );
    view.read_with(cx, |this, _| assert!(this.storage_ui.filter.is_none()));
    // A sender's mail: Settings gives way to the search.
    act(
        &view,
        Action::Storage(StorageAction::ShowSender("ana@example.org".into())),
        cx,
    );
    view.read_with(cx, |this, cx| {
        assert!(this.modal.is_none());
        assert!(this.search_open);
        assert_eq!(MailApp::value(&this.search, cx), "from:ana@example.org");
    });
}

#[gpui::test]
fn strip_from_the_page_asks_rewrites_and_comes_back(cx: &mut TestAppContext) {
    let (store, _, big) = seeded();
    let (view, cx) = open(store.clone(), cx);
    open_storage(&view, cx);
    let pdf = view.read_with(cx, |this, _| {
        let report = this.storage_ui.report.as_ref().unwrap();
        report
            .attachments(None)
            .into_iter()
            .find(|x| x.name == "plan.pdf")
            .map(|x| x.index)
            .expect("listed")
    });
    act(
        &view,
        Action::Storage(StorageAction::Strip(big.clone(), Some(pdf), false)),
        cx,
    );
    view.read_with(cx, |this, _| assert!(asks_then_resumes(this)));
    // Nothing happens until it's confirmed.
    assert_eq!(store.raw(&big).unwrap().unwrap(), with_files());
    act(&view, Action::Confirmed, cx);
    cx.run_until_parked();
    let raw = store.raw(&big).unwrap().unwrap();
    assert!(memchr::memmem::find(&raw, b"text/x-moz-deleted").is_some());
    assert!(memchr::memmem::find(&raw, b"JVBERi0x").is_none());
    view.read_with(cx, |this, _| {
        assert!(this.modal == Some(Modal::Settings));
        assert_eq!(this.page, Page::Storage);
        // Measured again: the PDF is gone from the lists.
        let report = this.storage_ui.report.as_ref().unwrap();
        let names: Vec<&str> = report
            .attachments(None)
            .iter()
            .map(|x| x.name.as_str())
            .collect();
        assert_eq!(names, ["photo.png"]);
    });
}

#[gpui::test]
fn local_folders_messages_are_stripped_from_the_page(cx: &mut TestAppContext) {
    let (store, _, _) = seeded();
    let (view, cx) = open(store.clone(), cx);
    let backend = view.read_with(cx, |this, _| this.backend.clone());
    let folder = backend.create_local_folder(None, "Kept").unwrap();
    let dir = folder.dir(&backend.local_root());
    let outcome = backend
        .import_into_local(
            &[{
                let file = store.path.join("plan.eml");
                crate::sys::fs::write(&file, with_files()).unwrap();
                file
            }],
            &folder,
            &std::sync::atomic::AtomicBool::new(false),
        )
        .unwrap();
    assert_eq!(outcome.done, 1);
    open_storage(&view, cx);
    let unique = view.read_with(cx, |this, _| {
        let report = this.storage_ui.report.as_ref().unwrap();
        assert_eq!(report.local.len(), 1);
        assert!(report.local[0].attachments);
        report.local[0].unique.clone()
    });
    assert!(cx.debug_bounds("storage-local-0").is_some());
    assert!(cx.debug_bounds("storage-strip-local-0").is_some());
    let before: u64 = crate::sys::fs::read_dir(dir.join("cur"))
        .unwrap()
        .flatten()
        .map(|e| e.metadata().unwrap().len())
        .sum();
    act(
        &view,
        Action::Storage(StorageAction::StripLocal(
            folder.clone(),
            unique.clone(),
            false,
        )),
        cx,
    );
    view.read_with(cx, |this, _| assert!(asks_then_resumes(this)));
    act(&view, Action::Confirmed, cx);
    cx.run_until_parked();
    let source = backend.local_source(&folder, &unique).unwrap();
    assert!(memchr::memmem::find(&source, b"text/x-moz-deleted").is_some());
    let after: u64 = crate::sys::fs::read_dir(dir.join("cur"))
        .unwrap()
        .flatten()
        .map(|e| e.metadata().unwrap().len())
        .sum();
    assert!(after < before, "{after} < {before}");
    view.read_with(cx, |this, _| {
        assert!(this.modal == Some(Modal::Settings));
        let report = this.storage_ui.report.as_ref().unwrap();
        assert!(!report.local[0].attachments);
    });
}
