//! The Notes view: its sidebar entry, notes written, found, edited and
//! deleted, notebooks made, "Add to Notes" on a message, and a note on a
//! message kept for an account whose server keeps none itself.
use super::tests::{act, frame, open, store};
use super::*;
use std::prelude::v1::test;

fn items(cx: &mut VisualTestContext) -> usize {
    frame(cx);
    (0..50)
        .take_while(|i| {
            cx.debug_bounds(Box::leak(format!("notes-item-{i}").into_boxed_str()))
                .is_some()
        })
        .count()
}

fn type_in<M: gpui_base::input::InputModeKind>(
    view: &Entity<MailApp>,
    field: impl Fn(&MailApp) -> Entity<gpui_base::input::InputBaseState<M>>,
    text: &str,
    cx: &mut VisualTestContext,
) {
    let text = text.to_owned();
    view.update_in(cx, |this, w, cx| {
        let f = field(this);
        MailApp::set(&f, text, w, cx);
    });
}

#[gpui::test]
fn notes_are_written_found_edited_and_deleted(cx: &mut TestAppContext) {
    let store = store();
    let mut a = Account::new(Provider::Pop3);
    a.email = "ana@example.org".into();
    store.save_account(&a).unwrap();
    let (view, cx) = open(store, cx);
    frame(cx);
    assert!(cx.debug_bounds("open-notes").is_some(), "in the sidebar");
    act(
        &view,
        Action::Calendar(calendar_views::CalAction::Open(
            calendar_views::AppView::Notes,
        )),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("notes-title").is_some());
    assert_eq!(items(cx), 0);
    // A note written and saved: kept on this computer at once.
    act(&view, Action::Notes(notes::NoteAction::New), cx);
    frame(cx);
    assert!(cx.debug_bounds("notes-editor").is_some());
    type_in(&view, |this| this.notes.title.clone(), "Groceries", cx);
    view.update_in(cx, |this, w, cx| {
        this.notes
            .editor
            .update(cx, |r, cx| r.insert_text("Milk\nEggs", Some(w), cx))
    });
    type_in(&view, |this| this.notes.tags.clone(), "home, #weekly", cx);
    act(&view, Action::Notes(notes::NoteAction::Save), cx);
    assert_eq!(items(cx), 1);
    let (nb, uid) = view.read_with(cx, |this, _| {
        let n = this.backend.user_notes(None).remove(0);
        assert_eq!(n.journal.categories, ["home", "weekly"]);
        assert_eq!(
            crate::manage::note_links::plain(&n.journal.description),
            "Milk\nEggs"
        );
        (n.notebook, n.journal.uid)
    });
    // Found by its words.
    type_in(&view, |this| this.notes.search.clone(), "eggs", cx);
    assert_eq!(items(cx), 1);
    type_in(&view, |this| this.notes.search.clone(), "bread", cx);
    assert_eq!(items(cx), 0);
    assert!(cx.debug_bounds("notes-list").is_some());
    type_in(&view, |this| this.notes.search.clone(), "", cx);
    // Edited.
    act(
        &view,
        Action::Notes(notes::NoteAction::Edit(nb.clone(), uid.clone())),
        cx,
    );
    view.read_with(cx, |this, cx| {
        assert_eq!(this.notes.title.read(cx).value().as_ref(), "Groceries");
        assert_eq!(this.notes.tags.read(cx).value().as_ref(), "home, weekly");
    });
    type_in(
        &view,
        |this| this.notes.title.clone(),
        "Groceries (Sat)",
        cx,
    );
    act(&view, Action::Notes(notes::NoteAction::Save), cx);
    view.read_with(cx, |this, _| {
        assert_eq!(
            this.backend.user_note(&nb, &uid).unwrap().title(),
            "Groceries (Sat)"
        );
        assert!(this.notes.editing.is_none());
    });
    // Saved empty: asked for something.
    act(&view, Action::Notes(notes::NoteAction::New), cx);
    act(&view, Action::Notes(notes::NoteAction::Save), cx);
    view.read_with(cx, |this, _| {
        assert!(this.notes.error.is_some() && this.notes.editing.is_some())
    });
    act(&view, Action::Notes(notes::NoteAction::Cancel), cx);
    // A notebook made on this computer (the header's button), shown alone.
    frame(cx);
    let at = cx.debug_bounds("notes-new-notebook").unwrap().center();
    cx.simulate_click(at, Modifiers::none());
    frame(cx);
    assert!(cx.debug_bounds("notes-notebook-naming").is_some());
    type_in(&view, |this| this.notes.notebook_name.clone(), "Diary", cx);
    act(&view, Action::Notes(notes::NoteAction::SaveNotebook), cx);
    cx.run_until_parked();
    let diary = view.read_with(cx, |this, _| {
        this.backend
            .notebooks()
            .into_iter()
            .find(|nb| nb.name == "Diary")
            .expect("made")
            .id
    });
    act(
        &view,
        Action::Notes(notes::NoteAction::Notebook(Some(diary.clone()))),
        cx,
    );
    assert_eq!(items(cx), 0);
    assert!(cx.debug_bounds("notes-delete-notebook").is_some());
    act(&view, Action::Notes(notes::NoteAction::Notebook(None)), cx);
    // Deleted.
    act(&view, Action::Notes(notes::NoteAction::Delete(nb, uid)), cx);
    assert_eq!(items(cx), 0);
    // Notes on messages: shared unless turned off here.
    assert!(cx.debug_bounds("notes-share-message-notes").is_some());
    act(
        &view,
        Action::Notes(notes::NoteAction::ShareMessageNotes(false)),
        cx,
    );
    view.read_with(cx, |this, _| assert!(!this.backend.message_notes_shared()));
}

#[gpui::test]
fn messages_offer_add_to_notes_and_keep_notes_of_their_own(cx: &mut TestAppContext) {
    let store = store();
    let mut a = Account::new(Provider::Pop3);
    a.email = "ana@example.org".into();
    store.save_account(&a).unwrap();
    let m = Mail {
        id: format!("{}:INBOX:1:1", a.id),
        account: a.id.as_str().into(),
        folder: Folder::Inbox,
        from: "bo@example.se".into(),
        subject: "Invoice".into(),
        message_id: "<inv@example.se>".into(),
        date: chrono::Utc::now().timestamp(),
        ..Mail::default()
    };
    store.save_messages(std::slice::from_ref(&m)).unwrap();
    let (view, cx) = open(store, cx);
    view.read_with(cx, |this, _| {
        let offered = this.mail_entries_all(&m.id).iter().any(|e| {
            matches!(e, Entry::Item { action: Action::Notes(notes::NoteAction::FromMail(id, None)), .. } if *id == m.id)
        });
        assert!(offered, "Add to Notes is in the message's menu");
    });
    act(
        &view,
        Action::Notes(notes::NoteAction::FromMail(
            m.id.clone(),
            Some("Pay by Friday".into()),
        )),
        cx,
    );
    view.read_with(cx, |this, _| {
        let n = this.backend.user_notes(None).remove(0);
        assert_eq!(n.title(), "Invoice");
        assert!(n.journal.description.starts_with("Pay by Friday"));
        assert_eq!(n.journal.url, "mid:inv@example.se");
    });
    // A POP3 account's note on a message: kept on this computer, shown in
    // the reader and in the list's row.
    act(&view, Action::Select(m.id.clone()), cx);
    frame(cx);
    cx.run_until_parked();
    frame(cx);
    assert!(cx.debug_bounds("message-note-add").is_some());
    act(
        &view,
        Action::ServerExtras(server_extras::ExtraAction::EditNote(m.id.clone())),
        cx,
    );
    type_in(
        &view,
        |this| this.message_note_input.clone(),
        "Call Bo\nTuesday",
        cx,
    );
    act(
        &view,
        Action::ServerExtras(server_extras::ExtraAction::SaveNote),
        cx,
    );
    cx.run_until_parked();
    frame(cx);
    assert!(cx.debug_bounds("message-note").is_some());
    view.read_with(cx, |this, _| {
        assert_eq!(
            this.backend.message_note_here(&m.account, &m).as_deref(),
            Some("Call Bo\nTuesday")
        );
        assert!(this.has_message_note(&m));
    });
}
