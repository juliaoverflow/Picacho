//! The attachment browser (`attachments.rs`) and the reader's contact
//! panel (`contact_panel.rs`).
use super::attachments::LibAction;
use super::contact_panel::PanelAction;
use super::tests::{act, frame, two_accounts};
use super::*;
use std::prelude::v1::test;

fn file(name: &str, mime: &str, size: usize, part: usize) -> Attachment {
    Attachment {
        name: name.into(),
        size,
        mime: mime.into(),
        part,
        section: String::new(),
        encoding: String::new(),
    }
}

/// A received message from `from` with `files` attached.
fn with_files(account: &str, id: &str, from: &str, date: i64, files: Vec<Attachment>) -> Mail {
    let mut m = Mail {
        id: format!("{account}:{id}"),
        account: account.into(),
        folder: Folder::Inbox,
        remote_folder: "INBOX".into(),
        from: from.into(),
        sender: from.split('@').next().unwrap_or_default().into(),
        to: "work@example.com".into(),
        subject: format!("About {id}"),
        snippet: format!("Files for {id}"),
        date,
        body: Some(format!("Files for {id}")).into(),
        message_id: format!("<{id}@{account}.example.com>"),
        has_attachments: true,
        ..Mail::default()
    };
    m.set_attachments(files);
    m
}

fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

/// How many attachment rows are drawn.
fn rows(cx: &mut VisualTestContext) -> usize {
    frame(cx);
    (0..50)
        .take_while(|i| {
            cx.debug_bounds(leak(format!("attachment-row-{i}")))
                .is_some()
        })
        .count()
}

/// Mail with attachments in both accounts: Ana's (an invoice and a photo,
/// and a report later), Bo's (minutes), and one in the second account.
fn seeded(
    cx: &mut TestAppContext,
) -> (
    Entity<MailApp>,
    &mut VisualTestContext,
    Arc<Store>,
    String,
    String,
) {
    let (view, cx, store) = two_accounts(cx);
    let (first, second) = view.read_with(cx, |this, _| {
        (this.accounts[0].id.clone(), this.accounts[1].id.clone())
    });
    let now = chrono::Utc::now().timestamp();
    store
        .save_messages(&[
            with_files(
                &first,
                "invoice",
                "ana@example.com",
                now - 300,
                vec![
                    file("Invoice-0042.pdf", "application/pdf", 40_000, 1),
                    file("photo.png", "image/png", 2_000, 2),
                ],
            ),
            with_files(
                &first,
                "minutes",
                "bo@example.com",
                now - 200,
                vec![file("minutes.docx", "", 9_000, 1)],
            ),
            with_files(
                &first,
                "report",
                "ana@example.com",
                now - 100,
                vec![file("q3.csv", "text/csv", 500, 1)],
            ),
            with_files(
                &second,
                "home",
                "cy@example.com",
                now - 50,
                vec![file("lease.pdf", "application/pdf", 70_000, 1)],
            ),
        ])
        .unwrap();
    (view, cx, store, first, second)
}

#[gpui::test]
fn the_attachment_browser_lists_filters_sorts_and_picks(cx: &mut TestAppContext) {
    let (view, cx, _store, first, second) = seeded(cx);
    frame(cx);
    assert!(
        cx.debug_bounds("open-attachments").is_some(),
        "in the sidebar"
    );
    // From the sidebar: the account open, or All Accounts.
    act(
        &view,
        Action::Calendar(calendar_views::CalAction::Open(
            calendar_views::AppView::Attachments,
        )),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("attachments-page").is_some());
    // Every account's.
    act(
        &view,
        Action::Attachments(LibAction::Open {
            account: ALL_MAIL.into(),
            mailbox: None,
            person: None,
        }),
        cx,
    );
    view.read_with(cx, |this, _| {
        assert_eq!(this.app_view, Some(calendar_views::AppView::Attachments))
    });
    assert_eq!(rows(cx), 5);
    // One account's.
    act(
        &view,
        Action::Attachments(LibAction::Open {
            account: second.clone(),
            mailbox: None,
            person: None,
        }),
        cx,
    );
    assert_eq!(rows(cx), 1);
    act(
        &view,
        Action::Attachments(LibAction::Open {
            account: first.clone(),
            mailbox: None,
            person: None,
        }),
        cx,
    );
    assert_eq!(rows(cx), 4);
    // By kind.
    act(
        &view,
        Action::Attachments(LibAction::Kind(Some(crate::manage::attachments::Kind::Pdf))),
        cx,
    );
    assert_eq!(rows(cx), 1);
    frame(cx);
    assert!(cx.debug_bounds("attachments-kind-pdf").is_some());
    act(&view, Action::Attachments(LibAction::Kind(None)), cx);
    // By words in names and senders.
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.library.search, "ana", w, cx)
    });
    cx.run_until_parked();
    assert_eq!(rows(cx), 3);
    // In a name, and in the subject of the message both files came with.
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.library.search, "invoice", w, cx)
    });
    cx.run_until_parked();
    assert_eq!(rows(cx), 2);
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.library.search, "0042", w, cx)
    });
    cx.run_until_parked();
    assert_eq!(rows(cx), 1);
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.library.search, "", w, cx)
    });
    cx.run_until_parked();
    // Largest first.
    act(
        &view,
        Action::Attachments(LibAction::Sort(crate::manage::attachments::Sort::Largest)),
        cx,
    );
    let names = |view: &Entity<MailApp>, cx: &mut VisualTestContext| {
        view.read_with(cx, |this, _| this.library_shown_names())
    };
    assert_eq!(
        names(&view, cx),
        ["Invoice-0042.pdf", "minutes.docx", "photo.png", "q3.csv"]
    );
    // Picked, then filtered: only what is shown stays picked.
    act(&view, Action::Attachments(LibAction::PickAll), cx);
    view.read_with(cx, |this, _| assert_eq!(this.library_picked(), 4));
    frame(cx);
    assert!(cx.debug_bounds("attachments-save-picked").is_some());
    act(
        &view,
        Action::Attachments(LibAction::Kind(Some(
            crate::manage::attachments::Kind::Image,
        ))),
        cx,
    );
    view.read_with(cx, |this, _| assert_eq!(this.library_picked(), 1));
    act(&view, Action::Attachments(LibAction::PickNone), cx);
    view.read_with(cx, |this, _| assert_eq!(this.library_picked(), 0));
    act(&view, Action::Attachments(LibAction::Kind(None)), cx);
    // One person's: from the contact panel.
    act(
        &view,
        Action::Attachments(LibAction::Open {
            account: ALL_MAIL.into(),
            mailbox: None,
            person: Some("Ana@example.com".into()),
        }),
        cx,
    );
    assert_eq!(rows(cx), 3);
    frame(cx);
    assert!(cx.debug_bounds("attachments-person").is_some());
    act(&view, Action::Attachments(LibAction::ClearPerson), cx);
    assert_eq!(rows(cx), 5);
    // Back to mail.
    act(
        &view,
        Action::Calendar(calendar_views::CalAction::Close),
        cx,
    );
    view.read_with(cx, |this, _| assert!(this.app_view.is_none()));
}

#[gpui::test]
fn a_mailboxs_menu_browses_its_attachments_and_a_preview_opens_its_message(
    cx: &mut TestAppContext,
) {
    let (view, cx, _store, first, _) = seeded(cx);
    let entries = view.read_with(cx, |this, _| {
        this.mailbox_entries(&first, Folder::Inbox.into())
    });
    let browse = entries
        .into_iter()
        .find_map(|e| match e {
            Entry::Item {
                action: action @ Action::Attachments(LibAction::Open { .. }),
                ..
            } => Some(action),
            _ => None,
        })
        .expect("Browse Attachments in the mailbox's menu");
    act(&view, browse, cx);
    assert_eq!(rows(cx), 4);
    frame(cx);
    assert!(
        cx.debug_bounds("attachments-every-mailbox").is_some(),
        "only the inbox's, and a way to every mailbox"
    );
    // A file without a preview: said so, with what can be done with it.
    let item = view.read_with(cx, |this, _| this.library_item("minutes.docx"));
    act(
        &view,
        Action::Attachments(LibAction::Focus(item.clone())),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("attachment-preview").is_some());
    assert!(cx.debug_bounds("attachment-preview-open").is_some());
    // Its message, in its mailbox.
    act(
        &view,
        Action::Attachments(LibAction::ShowMessage(item.clone())),
        cx,
    );
    view.read_with(cx, |this, _| {
        assert!(this.app_view.is_none());
        assert_eq!(this.selected.as_deref(), Some(item.mail.id.as_str()));
    });
}

#[gpui::test]
fn the_browser_finds_attachments_by_what_they_say(cx: &mut TestAppContext) {
    let (view, cx, store, first, _) = seeded(cx);
    // The report's CSV, downloaded and read into the index.
    let raw = "From: ana@example.com\r\nSubject: About report\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=b\r\n\r\n--b\r\nContent-Type: text/plain\r\n\r\nFiles.\r\n--b\r\nContent-Type: text/csv; name=\"q3.csv\"\r\nContent-Disposition: attachment; filename=\"q3.csv\"\r\n\r\nregion,revenue\r\nPatagonia,1200\r\n--b--\r\n";
    store
        .save_raw(&format!("{first}:report"), raw.as_bytes())
        .unwrap();
    let mut at = String::new();
    while store.index_attachments(&mut at, 10).unwrap() > 0 {}
    act(
        &view,
        Action::Attachments(LibAction::Open {
            account: ALL_MAIL.into(),
            mailbox: None,
            person: None,
        }),
        cx,
    );
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.library.search, "patagonia", w, cx)
    });
    cx.run_until_parked();
    // Nothing named so: found once typing pauses and the index answers.
    cx.executor().advance_clock(Duration::from_millis(400));
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        assert_eq!(this.library_shown_names(), ["q3.csv"])
    });
    // Its text, previewed.
    let item = view.read_with(cx, |this, _| this.library_item("q3.csv"));
    act(&view, Action::Attachments(LibAction::Focus(item)), cx);
    frame(cx);
    assert!(cx.debug_bounds("attachment-preview-text").is_some());
}

#[gpui::test]
fn the_contact_panel_shows_the_person_their_mail_files_and_card(cx: &mut TestAppContext) {
    let (view, cx, store, first, _) = seeded(cx);
    let card = crate::sync::carddav::Card {
        uid: "ana-1".into(),
        name: "Ana Silva".into(),
        emails: vec!["ana@example.com".into()],
        phones: vec!["+1 555 0100".into()],
        org: "Example Co".into(),
        ..Default::default()
    };
    store
        .set_preference("contacts", &serde_json::to_string(&[card]).unwrap())
        .unwrap();
    view.update_in(cx, |this, w, cx| {
        this.open_mailbox(Some(first.clone()), Folder::Inbox.into(), w, cx)
    });
    cx.run_until_parked();
    act(&view, Action::Select(format!("{first}:report")), cx);
    frame(cx);
    assert!(
        cx.debug_bounds("contact-panel-toggle").is_some(),
        "in the reader's toolbar"
    );
    assert!(
        cx.debug_bounds("contact-panel").is_none(),
        "closed at first"
    );
    act(&view, Action::ContactPanel(PanelAction::Toggle), cx);
    frame(cx);
    cx.run_until_parked();
    // Read once the message has stayed selected a moment.
    view.read_with(cx, |this, _| {
        assert!(this.contact_panel_person().is_none(), "not read at once")
    });
    cx.executor().advance_clock(Duration::from_millis(200));
    cx.run_until_parked();
    frame(cx);
    assert!(cx.debug_bounds("contact-panel").is_some());
    view.read_with(cx, |this, _| {
        let p = this.contact_panel_person().expect("Ana, read");
        assert_eq!(p.name, "Ana Silva");
        // Her other mail (not the one open), and its attachments.
        assert_eq!(
            p.recent
                .iter()
                .map(|m| m.subject.as_str())
                .collect::<Vec<_>>(),
            ["About invoice"]
        );
        assert_eq!(
            p.attachments
                .iter()
                .map(|i| i.attachment().name.as_str())
                .collect::<Vec<_>>(),
            ["Invoice-0042.pdf", "photo.png"]
        );
        assert!(p.events.is_empty());
    });
    assert!(cx.debug_bounds("contact-panel-mail-0").is_some());
    assert!(cx.debug_bounds("contact-panel-attachment-1").is_some());
    assert!(cx.debug_bounds("contact-panel-browse").is_some());
    // Her company's page, and how often to keep in touch.
    assert!(cx.debug_bounds("contact-panel-company").is_some());
    assert!(cx.debug_bounds("contact-panel-last-written").is_some());
    assert!(cx.debug_bounds("contact-panel-cadence-30").is_some());
    // Kept open for the next message, and the person follows it.
    act(&view, Action::Select(format!("{first}:minutes")), cx);
    frame(cx);
    cx.run_until_parked();
    cx.executor().advance_clock(Duration::from_millis(200));
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        let p = this.contact_panel_person().expect("Bo, read");
        assert_eq!(p.address, "bo@example.com");
        assert!(p.card.is_none());
    });
    // Closed again, and remembered.
    act(&view, Action::ContactPanel(PanelAction::Toggle), cx);
    frame(cx);
    assert!(cx.debug_bounds("contact-panel").is_none());
    store.flush();
    assert_eq!(store.preference("contact_panel").as_deref(), Some("0"));
}

/// What a sender's signature says is offered in the panel: Add Contact
/// saves it at once (and then nothing is offered), Review opens it in the
/// editor, and Dismiss hides it.
#[gpui::test]
fn the_contact_panel_offers_the_contact_in_a_signature(cx: &mut TestAppContext) {
    let (view, cx, store, first, _) = seeded(cx);
    let now = chrono::Utc::now().timestamp();
    let signed = |id: &str, from: &str, body: &str| Mail {
        has_attachments: false,
        body: body.into(),
        ..with_files(&first, id, from, now - 10, vec![])
    };
    store
        .save_messages(&[
            signed(
                "signed",
                "ana@example.com",
                "See you then.\n\n-- \nAna Silva\nHead of Research\nT: +1 555 010 0199\n",
            ),
            signed(
                "bo-signed",
                "bo@example.com",
                "Thanks,\nBo Berg\nCFO, Example Corp\n",
            ),
        ])
        .unwrap();
    view.update_in(cx, |this, w, cx| {
        this.open_mailbox(Some(first.clone()), Folder::Inbox.into(), w, cx)
    });
    cx.run_until_parked();
    // Drawn, then read once the message has stayed selected a moment.
    let read = |cx: &mut VisualTestContext| {
        frame(cx);
        cx.run_until_parked();
        cx.executor().advance_clock(Duration::from_millis(200));
        cx.run_until_parked();
        frame(cx);
    };
    act(&view, Action::Select(format!("{first}:signed")), cx);
    act(&view, Action::ContactPanel(PanelAction::Toggle), cx);
    read(cx);
    view.read_with(cx, |this, _| {
        let p = this.contact_panel_person().expect("Ana, read");
        let s = p.suggestion.as_ref().expect("her signature");
        assert!(!s.updates());
        assert_eq!(s.title.as_deref(), Some("Head of Research"));
        assert_eq!(s.phones, ["+1 555 010 0199"]);
    });
    view.read_with(cx, |this, _| {
        // Read with its text: not again.
        assert!(!this.contact_panel_stale(&format!("{first}:signed"), true));
    });
    assert!(cx.debug_bounds("contact-panel-signature").is_some());
    assert!(
        cx.debug_bounds("contact-panel-card").is_none(),
        "Review stands for an empty Add to Contacts"
    );
    // Review: the editor, filled in.
    act(
        &view,
        Action::ContactPanel(PanelAction::ReviewSignature),
        cx,
    );
    view.update_in(cx, |this, _, cx| {
        assert_eq!(this.contact_editing.as_deref(), Some(""), "a new card");
        assert_eq!(
            this.contact_title.read(cx).value().as_ref(),
            "Head of Research"
        );
        assert_eq!(this.contact_name.read(cx).value().as_ref(), "Ana Silva");
        this.contact_editing = None;
    });
    read(cx);
    // Add Contact: saved at once, then nothing more to offer.
    act(&view, Action::ContactPanel(PanelAction::ApplySignature), cx);
    cx.run_until_parked();
    read(cx);
    view.read_with(cx, |this, _| {
        let cards = this.backend.contacts();
        assert_eq!(cards.len(), 1);
        assert_eq!(cards[0].name, "Ana Silva");
        assert_eq!(cards[0].emails, ["ana@example.com"]);
        assert_eq!(cards[0].title, "Head of Research");
        assert_eq!(cards[0].phones, ["+1 555 010 0199"]);
        let p = this.contact_panel_person().expect("Ana, read again");
        assert!(p.card.is_some());
        assert!(p.suggestion.is_none(), "{:?}", p.suggestion);
    });
    assert!(cx.debug_bounds("contact-panel-signature").is_none());
    // Bo's, dismissed.
    act(&view, Action::Select(format!("{first}:bo-signed")), cx);
    read(cx);
    assert!(cx.debug_bounds("contact-panel-signature").is_some());
    act(
        &view,
        Action::ContactPanel(PanelAction::DismissSignature),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("contact-panel-signature").is_none());
}

/// Ana's message with her signature, in the first account, for the
/// banner's tests.
fn with_signature(cx: &mut TestAppContext) -> (Entity<MailApp>, &mut VisualTestContext, String) {
    let (view, cx, store, first, _) = seeded(cx);
    let now = chrono::Utc::now().timestamp();
    store
        .save_messages(&[Mail {
            has_attachments: false,
            body: crate::manage::model::OptText::from(Some(
                "See you then.\n\n-- \nAna Silva\nHead of Research\nT: +1 555 010 0199\n".into(),
            )),
            ..with_files(&first, "signed", "ana@example.com", now - 10, vec![])
        }])
        .unwrap();
    view.update_in(cx, |this, w, cx| {
        this.open_mailbox(Some(first.clone()), Folder::Inbox.into(), w, cx)
    });
    cx.run_until_parked();
    (view, cx, first)
}

/// Drawn, then read once the message has stayed selected a moment.
fn settled(cx: &mut VisualTestContext) {
    for _ in 0..2 {
        frame(cx);
        cx.run_until_parked();
        cx.executor().advance_clock(Duration::from_millis(400));
        cx.run_until_parked();
    }
    frame(cx);
}

/// A phone has no contact panel: the signature's suggestion is a banner
/// over the email, whose buttons take a fingertip, and Add Contact saves.
#[gpui::test]
fn a_phone_shows_the_signature_as_a_banner(cx: &mut TestAppContext) {
    let (view, cx, first) = with_signature(cx);
    view.update(cx, |this, cx| {
        this.mobile.on = true;
        cx.notify();
    });
    cx.simulate_resize(size(px(390.), px(844.)));
    act(&view, Action::Select(format!("{first}:signed")), cx);
    settled(cx);
    assert!(cx.debug_bounds("contact-panel").is_none(), "no panel");
    let apply = cx
        .debug_bounds("signature-banner-apply")
        .expect("the banner's Add Contact");
    assert!(cx.debug_bounds("signature-banner").is_some());
    assert!(
        apply.size.height >= px(super::mobile::TOUCH - 0.5),
        "{apply:?}"
    );
    act(&view, Action::ContactPanel(PanelAction::ApplySignature), cx);
    settled(cx);
    view.read_with(cx, |this, _| {
        let cards = this.backend.contacts();
        assert_eq!(cards.len(), 1);
        assert_eq!(cards[0].title, "Head of Research");
    });
    assert!(
        cx.debug_bounds("signature-banner").is_none(),
        "nothing more"
    );
}

/// On a desktop the panel shows the suggestion; with the reader alone in a
/// narrow window, the panel has no room and the banner shows it instead.
#[gpui::test]
fn a_narrow_window_shows_the_signature_as_a_banner(cx: &mut TestAppContext) {
    let (view, cx, first) = with_signature(cx);
    act(&view, Action::Select(format!("{first}:signed")), cx);
    act(&view, Action::ContactPanel(PanelAction::Toggle), cx);
    settled(cx);
    assert!(cx.debug_bounds("contact-panel-signature").is_some());
    assert!(cx.debug_bounds("signature-banner").is_none(), "the panel's");
    cx.simulate_resize(size(px(640.), px(600.)));
    settled(cx);
    assert!(cx.debug_bounds("contact-panel").is_none());
    assert!(cx.debug_bounds("signature-banner").is_some());
    // Dismissed: gone from both.
    act(
        &view,
        Action::ContactPanel(PanelAction::DismissSignature),
        cx,
    );
    settled(cx);
    assert!(cx.debug_bounds("signature-banner").is_none());
    // The panel closed by choice: no banner either.
    act(&view, Action::ContactPanel(PanelAction::Toggle), cx);
    view.update(cx, |this, _| this.contact_panel_undismiss());
    settled(cx);
    assert!(cx.debug_bounds("signature-banner").is_none());
}

/// The panel stays inside the reader at every desktop size: beside the
/// email where there's room, over its right edge where there isn't, and
/// not at all where the reader is alone in the window. The browser fits
/// too, its preview beside the list or in its place.
#[gpui::test]
fn the_panel_and_the_browser_fit_every_window_size(cx: &mut TestAppContext) {
    let (view, cx, _store, first, _) = seeded(cx);
    let inside = |inner: Bounds<Pixels>, outer: Bounds<Pixels>, what: &str| {
        let e = px(1.);
        assert!(
            inner.left() >= outer.left() - e
                && inner.right() <= outer.right() + e
                && inner.top() >= outer.top() - e
                && inner.bottom() <= outer.bottom() + e,
            "{what}: {inner:?} outside {outer:?}"
        );
    };
    view.update_in(cx, |this, w, cx| {
        this.open_mailbox(Some(first.clone()), Folder::Inbox.into(), w, cx)
    });
    cx.run_until_parked();
    act(&view, Action::Select(format!("{first}:report")), cx);
    act(&view, Action::ContactPanel(PanelAction::Toggle), cx);
    for (width, height) in [
        (1440., 1000.),
        (1180., 700.),
        (960., 600.),
        (899., 600.),
        (640., 480.),
    ] {
        cx.simulate_resize(size(px(width), px(height)));
        cx.run_until_parked();
        frame(cx);
        let panel = cx.debug_bounds("contact-panel");
        if width < 900. {
            assert!(
                panel.is_none(),
                "{width}: the reader is alone; no room for the panel"
            );
            continue;
        }
        let panel = panel.unwrap_or_else(|| panic!("{width}: the panel is missing"));
        let reader = cx.debug_bounds("reader-pane").expect("reader");
        inside(
            panel,
            reader,
            &format!("{width}×{height}: panel in the reader"),
        );
    }
    act(
        &view,
        Action::Attachments(LibAction::Open {
            account: ALL_MAIL.into(),
            mailbox: None,
            person: None,
        }),
        cx,
    );
    let item = view.read_with(cx, |this, _| this.library_item("minutes.docx"));
    act(&view, Action::Attachments(LibAction::Focus(item)), cx);
    for (width, height) in [(1440., 1000.), (960., 600.), (640., 480.), (360., 320.)] {
        cx.simulate_resize(size(px(width), px(height)));
        cx.run_until_parked();
        frame(cx);
        let page = cx.debug_bounds("attachments-page").expect("the browser");
        let window = Bounds::new(point(px(0.), px(0.)), size(px(width), px(height)));
        inside(
            page,
            window,
            &format!("{width}×{height}: the browser in the window"),
        );
        let preview = cx.debug_bounds("attachment-preview").expect("the preview");
        inside(
            preview,
            page,
            &format!("{width}×{height}: the preview in the browser"),
        );
        // Side by side when wide (960 less the sidebar's rail is room
        // enough); the preview alone when narrow.
        assert_eq!(
            cx.debug_bounds("attachment-row-0").is_some(),
            width >= 960.,
            "{width}"
        );
    }
}

/// ⌥⌘I (Ctrl+Alt+I) opens and closes the contact panel, and its button
/// says so.
#[gpui::test]
fn a_shortcut_toggles_the_contact_panel(cx: &mut TestAppContext) {
    let (view, cx, _store, first, _) = seeded(cx);
    view.update_in(cx, |this, w, cx| {
        this.open_mailbox(Some(first.clone()), Folder::Inbox.into(), w, cx)
    });
    cx.run_until_parked();
    act(&view, Action::Select(format!("{first}:report")), cx);
    cx.update(|_, cx| {
        let bindings = super::app_bindings(cx);
        cx.bind_keys(bindings);
    });
    view.read_with(cx, |_, cx| {
        let keys = shortcuts::current("toggle-contact-panel", cx).expect("bound by default");
        assert!(keys.to_lowercase().contains('i'), "{keys}");
    });
    view.update_in(cx, |this, w, cx| w.focus(&this.focus, cx));
    cx.simulate_keystrokes("secondary-alt-i");
    cx.run_until_parked();
    view.read_with(cx, |this, _| assert!(this.contact_panel.open));
    frame(cx);
    assert!(cx.debug_bounds("contact-panel").is_some());
    cx.simulate_keystrokes("secondary-alt-i");
    cx.run_until_parked();
    view.read_with(cx, |this, _| assert!(!this.contact_panel.open));
}

/// ⌥⌘A (Ctrl+Alt+A) opens the attachment browser, and again goes back to
/// mail.
#[gpui::test]
fn a_shortcut_opens_the_attachment_browser(cx: &mut TestAppContext) {
    let (view, cx, _store, _, _) = seeded(cx);
    cx.update(|_, cx| {
        let bindings = super::app_bindings(cx);
        cx.bind_keys(bindings);
    });
    view.update_in(cx, |this, w, cx| w.focus(&this.focus, cx));
    cx.simulate_keystrokes("secondary-alt-a");
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        assert_eq!(this.app_view, Some(calendar_views::AppView::Attachments))
    });
    assert!(rows(cx) > 0);
    cx.simulate_keystrokes("secondary-alt-a");
    cx.run_until_parked();
    view.read_with(cx, |this, _| assert!(this.app_view.is_none()));
}

/// The labels of a menu's entries.
fn entry_labels(entries: Vec<Entry>) -> Vec<String> {
    entries
        .into_iter()
        .filter_map(|e| match e {
            Entry::Item { label, .. } => Some(label.to_string()),
            Entry::Separator => None,
        })
        .collect()
}

/// Delete Attachment: offered for received mail with attachments (not
/// drafts), asked first, naming what goes; then the message is shown
/// again without it, and the room it freed said.
#[gpui::test]
fn deleting_an_attachment_asks_then_shows_the_message_without_it(cx: &mut TestAppContext) {
    const RAW: &[u8] = b"From: Ana <ana@example.org>\r\nTo: home@example.com\r\nSubject: The plan\r\nDate: Sat, 24 Oct 2026 10:00:00 +0000\r\nMessage-ID: <plan@example.org>\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=b\r\n\r\n--b\r\nContent-Type: text/plain\r\n\r\nThe plan is attached.\r\n--b\r\nContent-Type: application/pdf; name=plan.pdf\r\nContent-Disposition: attachment; filename=plan.pdf\r\nContent-Transfer-Encoding: base64\r\n\r\nJVBERi0xLjQKJcfsj6IKUExBTkRBVEFQTEFOREFUQVBMQU5EQVRBUExBTkRBVEFQTEFO\r\n--b\r\nContent-Type: image/png; name=photo.png\r\nContent-Disposition: attachment; filename=photo.png\r\nContent-Transfer-Encoding: base64\r\n\r\niVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJ\r\n--b--\r\n";
    let store = super::tests::store();
    let mut a = Account::new(Provider::Pop3);
    a.name = "Home".into();
    a.email = "home@example.com".into();
    store.save_account(&a).unwrap();
    let id = format!("{}:pop:u1", a.id);
    let m = crate::sync::mime::parse_message(RAW, &a, &id, Folder::Inbox, "INBOX", 0).unwrap();
    assert_eq!(m.attachments().len(), 2);
    store.save_messages(std::slice::from_ref(&m)).unwrap();
    store.save_raw(&id, RAW).unwrap();
    let mut draft = m.clone();
    draft.id = format!("{}:pop:d1", a.id);
    draft.folder = Folder::Drafts;
    store.save_messages(std::slice::from_ref(&draft)).unwrap();
    let (view, cx) = super::tests::open(store.clone(), cx);
    view.update(cx, |this, cx| {
        this.load_generation += 1;
        this.messages = vec![m.clone(), draft.clone()].into();
        this.filter(cx);
    });
    view.read_with(cx, |this, _| {
        let offered = entry_labels(this.mail_entries_all(&id));
        assert!(
            offered.contains(&"Delete Attachments…".to_owned()),
            "{offered:?}"
        );
        assert!(
            offered.contains(&"Detach Attachments…".to_owned()),
            "{offered:?}"
        );
        let offered = entry_labels(this.mail_entries_all(&draft.id));
        assert!(
            !offered.contains(&"Delete Attachments…".to_owned()),
            "{offered:?}"
        );
    });
    // Asked first, naming the attachment; nothing changes until confirmed.
    act(&view, Action::DeleteAttachments(id.clone(), Some(0)), cx);
    view.read_with(cx, |this, _| match &this.modal {
        Some(Modal::Confirm(confirm)) => {
            assert_eq!(confirm.title, "Delete this attachment?");
            assert!(confirm.body.contains("“plan.pdf”"), "{}", confirm.body);
            assert!(!confirm.body.contains("photo.png"), "{}", confirm.body);
        }
        _ => panic!("not asked"),
    });
    assert_eq!(store.raw(&id).unwrap().as_deref(), Some(RAW));
    act(&view, Action::Confirmed, cx);
    view.read_with(cx, |this, _| {
        assert!(!this.error, "{}", this.status);
        // Smaller than the note left in its place: no room to speak of.
        assert_eq!(this.status, "Deleted 1 attachment");
    });
    let row = store.message(&id).unwrap().expect("kept, rewritten");
    let names: Vec<&str> = row.attachments().iter().map(|x| x.name.as_str()).collect();
    assert_eq!(names, ["photo.png"]);
    let raw = store.raw(&id).unwrap().unwrap();
    assert!(!String::from_utf8_lossy(&raw).contains("JVBERi0x"));
    // A draft's are changed in the composer: refused, and said why.
    act(&view, Action::DeleteAttachments(draft.id.clone(), None), cx);
    view.read_with(cx, |this, _| {
        assert!(this.modal.is_none());
        assert!(
            this.error && this.status.contains("composer"),
            "{}",
            this.status
        );
    });
}

/// On a tablet the preview goes beside the list (narrower upright); on a
/// phone it takes the list's place, and Back goes back to the list before
/// leaving the browser.
#[gpui::test]
fn a_tablet_previews_attachments_beside_the_list(cx: &mut TestAppContext) {
    let (view, cx, _store, _, _) = seeded(cx);
    view.update(cx, |this, cx| {
        this.mobile.on = true;
        this.mobile.fake_insets = Some(mobile::Insets::default());
        cx.notify();
    });
    act(
        &view,
        Action::Attachments(LibAction::Open {
            account: ALL_MAIL.into(),
            mailbox: None,
            person: None,
        }),
        cx,
    );
    let item = view.read_with(cx, |this, _| this.library_item("minutes.docx"));
    act(&view, Action::Attachments(LibAction::Focus(item)), cx);
    // An iPad in landscape, an iPad mini upright, a phone.
    for (width, height, beside) in [
        (1180., 820., Some(380.)),
        (744., 1133., Some(300.)),
        (390., 844., None),
    ] {
        cx.simulate_resize(size(px(width), px(height)));
        cx.run_until_parked();
        frame(cx);
        frame(cx);
        let preview = cx.debug_bounds("attachment-preview").expect("the preview");
        assert_eq!(
            cx.debug_bounds("attachment-row-0").is_some(),
            beside.is_some(),
            "{width}×{height}"
        );
        if let Some(beside) = beside {
            assert!(
                // Less its border.
                (f32::from(preview.size.width) - beside).abs() <= 1.5,
                "{width}×{height}: {preview:?}"
            );
        }
        view.read_with(cx, |this, _| {
            assert_eq!(this.attachments_back().is_some(), beside.is_none())
        });
    }
    // Back on the phone: the list again, still in the browser.
    view.update_in(cx, |this, w, cx| this.close(w, cx));
    frame(cx);
    assert!(cx.debug_bounds("attachment-row-0").is_some());
    view.read_with(cx, |this, _| {
        assert_eq!(this.app_view, Some(calendar_views::AppView::Attachments));
        assert!(this.attachments_back().is_none());
    });
    // Then out of it.
    view.update_in(cx, |this, w, cx| this.close(w, cx));
    view.read_with(cx, |this, _| assert_eq!(this.app_view, None));
}

#[test]
fn the_preview_goes_beside_the_list_where_there_is_room() {
    use super::attachments::preview_beside;
    assert_eq!(preview_beside(1000., false), Some(380.));
    assert_eq!(preview_beside(820., false), Some(380.));
    assert_eq!(preview_beside(744., false), None);
    assert_eq!(preview_beside(820., true), Some(380.));
    assert_eq!(preview_beside(744., true), Some(300.));
    assert_eq!(preview_beside(680., true), Some(300.));
    assert_eq!(preview_beside(679., true), None);
    assert_eq!(preview_beside(0., true), None);
}
