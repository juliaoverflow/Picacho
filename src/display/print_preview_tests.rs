//! The print preview: opened for one message or the selection, laid out
//! on pages, its choices kept, and closed letting go of its pages.
use super::tests::{act, frame, open, store};
use super::*;
use crate::manage::printing::{HeaderStyle, Paper, PrintOptions};
use std::prelude::v1::test;

/// Three messages in the list, read whole (no server to ask).
fn listed(cx: &mut TestAppContext) -> (Entity<MailApp>, &mut VisualTestContext, Vec<String>) {
    let store = store();
    let mut a = Account::new(Provider::Imap);
    a.name = "Work".into();
    a.email = "work@example.com".into();
    store.save_account(&a).unwrap();
    let (view, cx) = open(store, cx);
    let now = chrono::Utc::now().timestamp();
    let messages: Vec<Mail> = (1..=3)
        .map(|i| Mail {
            id: format!("{}:INBOX:1:{i}", a.id),
            account: a.id.as_str().into(),
            folder: Folder::Inbox,
            remote_folder: "INBOX".into(),
            uid: i,
            from: "ana@example.org".into(),
            sender: "Ana".into(),
            to: "work@example.com".into(),
            subject: format!("Report {i}"),
            body: Some(format!("Body of report {i}.\n").repeat(30 * i as usize)).into(),
            date: now - i as i64 * 3600,
            ..Mail::default()
        })
        .collect();
    let ids = messages.iter().map(|m| m.id.clone()).collect();
    view.update_in(cx, |this, _, cx| {
        this.messages = messages.into();
        cx.notify();
    });
    (view, cx, ids)
}

fn preview(
    view: &Entity<MailApp>,
    cx: &mut VisualTestContext,
) -> Entity<print_preview::PrintPreview> {
    view.read_with(cx, |this, _| {
        assert!(this.modal == Some(Modal::PrintPreview));
        this.print_preview.clone().expect("a print preview")
    })
}

#[gpui::test]
fn print_opens_the_preview_with_pages_and_keeps_its_choices(cx: &mut TestAppContext) {
    let (view, cx, ids) = listed(cx);
    act(
        &view,
        Action::Tools(tools::ToolAction::Print(ids[0].clone())),
        cx,
    );
    let shown = preview(&view, cx);
    cx.run_until_parked();
    let (total, drawn, drawing) = shown.read_with(cx, |p, _| p.state());
    assert!(!drawing);
    assert!(total >= 1 && drawn == total.min(print_preview::PREVIEW_PAGES));
    shown.read_with(cx, |p, _| {
        let source = p.source();
        assert_eq!(source.len(), 1);
        let first = source.listed(0).expect("a message");
        assert_eq!(first.mail.subject, "Report 1");
        assert_eq!(first.from, "Ana <ana@example.org>");
    });
    frame(cx);
    assert!(cx.debug_bounds("print-preview").is_some());
    assert!(cx.debug_bounds("print-page-0").is_some());
    assert!(cx.debug_bounds("print-print").is_some());
    assert!(cx.debug_bounds("print-save-html").is_some());
    // One message: no choice of new pages for each.
    assert!(cx.debug_bounds("print-new-page-each").is_none());

    // A choice made: laid out again, and kept for next time.
    let chosen = PrintOptions {
        paper: Paper::A5,
        landscape: true,
        header: HeaderStyle::Compact,
        scale: 150,
        ..PrintOptions::default()
    };
    shown.update(cx, |p, cx| p.set_options(chosen, cx));
    cx.run_until_parked();
    assert_eq!(shown.read_with(cx, |p, _| p.options()), chosen);
    let larger = shown.read_with(cx, |p, _| p.state().0);
    assert!(larger >= total, "A5 at 150% takes at least as many pages");
    view.read_with(cx, |this, _| {
        assert_eq!(this.print_options, chosen);
        this.backend.store.flush();
        assert_eq!(
            PrintOptions::parse(
                this.backend
                    .store
                    .preference(crate::manage::printing::PREFERENCE)
                    .as_deref()
            ),
            chosen
        );
    });

    // Closed: its pages are let go of.
    act(&view, Action::Close, cx);
    view.read_with(cx, |this, _| {
        assert!(this.modal.is_none());
        assert!(this.print_preview.is_none());
    });
    // Opened again, with the choices kept.
    act(
        &view,
        Action::Tools(tools::ToolAction::Print(ids[1].clone())),
        cx,
    );
    let again = preview(&view, cx);
    assert_eq!(again.read_with(cx, |p, _| p.options()), chosen);
}

#[gpui::test]
fn the_selection_prints_together_in_the_lists_order(cx: &mut TestAppContext) {
    let (view, cx, ids) = listed(cx);
    // Nothing selected: nothing to preview.
    act(&view, Action::Tools(tools::ToolAction::PrintSelection), cx);
    view.read_with(cx, |this, _| assert!(this.modal.is_none()));

    view.update_in(cx, |this, _, cx| {
        this.selection.insert(ids[2].clone());
        this.selection.insert(ids[0].clone());
        cx.notify();
    });
    act(&view, Action::Tools(tools::ToolAction::PrintSelection), cx);
    let shown = preview(&view, cx);
    cx.run_until_parked();
    shown.read_with(cx, |p, _| {
        let source = p.source();
        let subjects: Vec<String> = crate::manage::printing::listed(source.as_ref())
            .map(|i| i.mail.subject.clone())
            .collect();
        assert_eq!(subjects, ["Report 1", "Report 3"]);
    });
    let together = shown.read_with(cx, |p, _| p.state().0);
    frame(cx);
    assert!(cx.debug_bounds("print-new-page-each").is_some());
    // Each on a page of its own: at least one page each.
    let each = PrintOptions {
        new_page_each: true,
        ..view.read_with(cx, |this, _| this.print_options)
    };
    shown.update(cx, |p, cx| p.set_options(each, cx));
    cx.run_until_parked();
    let apart = shown.read_with(cx, |p, _| p.state().0);
    assert!(apart >= 2 && apart >= together);

    // The same messages from the preview event's own list.
    act(
        &view,
        Action::Tools(tools::ToolAction::PrintPreview(vec![
            ids[1].clone(),
            ids[1].clone(),
            "missing".into(),
        ])),
        cx,
    );
    let shown = preview(&view, cx);
    assert_eq!(shown.read_with(cx, |p, _| p.source().len()), 1);
}

/// A conversation prints whole, oldest first, a copy of a message once,
/// from any of its messages; a message alone has none to print.
#[gpui::test]
fn a_conversation_prints_whole_from_any_of_its_messages(cx: &mut TestAppContext) {
    let store = store();
    let mut a = Account::new(Provider::Imap);
    a.name = "Work".into();
    a.email = "work@example.com".into();
    store.save_account(&a).unwrap();
    let (view, cx) = open(store, cx);
    let now = chrono::Utc::now().timestamp();
    let mail = |uid: u32, folder: Folder, remote: &str, subject: &str, mid: &str, age: i64| Mail {
        id: format!("{}:{remote}:1:{uid}", a.id),
        account: a.id.as_str().into(),
        folder,
        remote_folder: remote.into(),
        uid,
        from: "ana@example.org".into(),
        to: "work@example.com".into(),
        subject: subject.into(),
        message_id: mid.into(),
        body: Some(format!("{subject} body.")).into(),
        date: now - age,
        ..Mail::default()
    };
    let messages = vec![
        mail(3, Folder::Inbox, "INBOX", "Re: Audit", "<c@x>", 1000),
        mail(1, Folder::Inbox, "INBOX", "Audit", "<a@x>", 3000),
        mail(2, Folder::Inbox, "INBOX", "Re: Audit", "<b@x>", 2000),
        // The same reply filed again elsewhere: printed once.
        mail(9, Folder::Archive, "Archive", "Re: Audit", "<b@x>", 2000),
        mail(4, Folder::Inbox, "INBOX", "Lunch", "<d@x>", 500),
    ];
    let ids: Vec<String> = messages.iter().map(|m| m.id.clone()).collect();
    view.update_in(cx, |this, _, cx| {
        this.messages = messages.into();
        this.list_revision += 1;
        cx.notify();
    });
    view.read_with(cx, |this, _| {
        let whole = this.conversation_ids(&ids[2]);
        assert_eq!(whole, [ids[1].clone(), ids[2].clone(), ids[0].clone()]);
        assert!(this.has_conversation(&this.messages[0]));
        assert!(!this.has_conversation(&this.messages[4]));
        assert_eq!(this.conversation_ids(&ids[4]), [ids[4].clone()]);
    });
    act(
        &view,
        Action::Tools(tools::ToolAction::PrintConversation(ids[2].clone())),
        cx,
    );
    let shown = preview(&view, cx);
    cx.run_until_parked();
    shown.read_with(cx, |p, _| {
        let source = p.source();
        let subjects: Vec<String> = crate::manage::printing::listed(source.as_ref())
            .map(|i| i.mail.subject.clone())
            .collect();
        assert_eq!(subjects, ["Audit", "Re: Audit", "Re: Audit"]);
        assert_eq!(
            crate::manage::printing::title_of(source.as_ref()),
            t!("print-conversation-title", subject = "Audit", count = 3)
        );
    });
    let (total, drawn, drawing) = shown.read_with(cx, |p, _| p.state());
    assert!(!drawing);
    // A contents page, then the messages.
    assert!(total >= 2 && drawn == total.min(print_preview::PREVIEW_PAGES));
    frame(cx);
    assert!(cx.debug_bounds("print-contents").is_some());
    assert!(cx.debug_bounds("print-archival").is_some());
    assert!(cx.debug_bounds("print-field-message-id").is_some());
}

/// Printing a conversation asks its server for the rest of it first; a
/// server that can't be reached leaves the messages here, said so.
#[gpui::test]
fn a_conversation_the_server_cant_complete_prints_what_is_here(cx: &mut TestAppContext) {
    let store = store();
    let mut a = Account::new(Provider::Imap);
    a.email = "work@example.com".into();
    // Nothing listens there: refused at once.
    a.incoming_host = "127.0.0.1".into();
    a.incoming_port = 1;
    store.save_account(&a).unwrap();
    let (view, cx) = open(store, cx);
    let now = chrono::Utc::now().timestamp();
    let messages: Vec<Mail> = (1..=2u32)
        .map(|i| {
            let mut m = Mail {
                id: format!("{}:INBOX:1:{i}", a.id),
                account: a.id.as_str().into(),
                folder: Folder::Inbox,
                remote_folder: "INBOX".into(),
                uid: i,
                from: "ana@example.org".into(),
                subject: if i == 1 {
                    "Plan".into()
                } else {
                    "Re: Plan".into()
                },
                message_id: format!("<p{i}@x>"),
                body: "Text.".into(),
                date: now - (10 - i as i64) * 60,
                ..Mail::default()
            };
            m.set_thread_id("oid:T42");
            m
        })
        .collect();
    let first = messages[0].id.clone();
    view.update_in(cx, |this, _, cx| {
        this.accounts = vec![a.clone()];
        this.messages = messages.into();
        this.list_revision += 1;
        cx.notify();
    });
    act(
        &view,
        Action::Tools(tools::ToolAction::PrintConversation(first)),
        cx,
    );
    cx.run_until_parked();
    let shown = preview(&view, cx);
    shown.read_with(cx, |p, _| {
        assert_eq!(p.source().len(), 2);
        assert_eq!(p.note(), Some(t!("print-conversation-not-completed")));
    });
    frame(cx);
    assert!(cx.debug_bounds("print-preview-note").is_some());
    // Asked again next time: the server may answer then.
    view.read_with(cx, |this, _| {
        assert!(!this.threads_completed.contains("oid:T42"));
    });
}
