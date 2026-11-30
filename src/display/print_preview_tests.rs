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
            account: a.id.clone(),
            folder: Folder::Inbox,
            remote_folder: "INBOX".into(),
            uid: i,
            from: "ana@example.org".into(),
            sender: "Ana".into(),
            to: "work@example.com".into(),
            subject: format!("Report {i}"),
            body: Some(format!("Body of report {i}.\n").repeat(30 * i as usize)),
            date: now - i as i64 * 3600,
            ..Mail::default()
        })
        .collect();
    let ids = messages.iter().map(|m| m.id.clone()).collect();
    view.update_in(cx, |this, _, cx| {
        this.messages = messages;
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
        let items = p.items();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].mail.subject, "Report 1");
        assert_eq!(items[0].from, "Ana <ana@example.org>");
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
        let subjects: Vec<String> = p.items().iter().map(|i| i.mail.subject.clone()).collect();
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
    assert_eq!(shown.read_with(cx, |p, _| p.items().len()), 1);
}
