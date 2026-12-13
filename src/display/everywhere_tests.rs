//! Search Everything in the window and the command palette, and notes
//! linking to what they're about (backlinks in the editors, Link To…).
use super::tests::{act, frame, open, store};
use super::*;
use crate::manage::backend::journal::NoteDraft;
use crate::manage::note_links;
use std::prelude::v1::test;
use std::time::Duration;

fn settle(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.executor().advance_clock(Duration::from_millis(400));
    cx.run_until_parked();
}

fn mail(id: &str, subject: &str, body: &str) -> Mail {
    Mail {
        id: id.into(),
        account: "a1".into(),
        folder: Folder::Inbox,
        from: "Ana <ana@example.org>".into(),
        message_id: format!("<{id}@example.org>"),
        subject: subject.into(),
        body: body.into(),
        date: chrono::Utc::now().timestamp(),
        ..Mail::default()
    }
}

fn account(store: &Store) {
    let mut a = Account::new(Provider::Pop3);
    a.id = "a1".into();
    a.email = "me@example.org".into();
    store.save_account(&a).unwrap();
}

#[gpui::test]
fn search_everything_lists_mail_and_notes_together(cx: &mut TestAppContext) {
    let store = store();
    account(&store);
    store
        .save_messages(&[mail("a1:1", "Wombat survey", "Counting wombats.")])
        .unwrap();
    let (view, cx) = open(store, cx);
    view.read_with(cx, |this, _| {
        this.backend
            .add_user_note(&NoteDraft {
                title: "Wombat plans".into(),
                body: "Ask about the **survey**".into(),
                ..Default::default()
            })
            .unwrap();
    });
    act(
        &view,
        Action::Everywhere(everywhere::EverywhereAction::Show(Some(
            "wombat survey".into(),
        ))),
        cx,
    );
    settle(cx);
    frame(cx);
    assert!(cx.debug_bounds("everywhere-results").is_some());
    assert!(cx.debug_bounds("everywhere-result-1").is_some());
    assert!(cx.debug_bounds("everywhere-kind-sticky-note").is_some());
    // Only notes; the note opens in the Notes view.
    act(
        &view,
        Action::Everywhere(everywhere::EverywhereAction::Kind(Some(
            crate::manage::everywhere::Kind::Note,
        ))),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("everywhere-result-1").is_none());
    act(
        &view,
        Action::Everywhere(everywhere::EverywhereAction::Open(0)),
        cx,
    );
    view.read_with(cx, |this, _| {
        assert_eq!(this.app_view, Some(calendar_views::AppView::Notes));
        assert!(this.notes.editing.is_some());
    });
}

#[gpui::test]
fn the_palette_lists_what_it_finds(cx: &mut TestAppContext) {
    let store = store();
    account(&store);
    store
        .save_messages(&[mail("a1:1", "Quarterly numbat report", "Numbats.")])
        .unwrap();
    let (view, cx) = open(store, cx);
    act(&view, Action::Palette(palette::PaletteAction::Toggle), cx);
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.palette.input, "numbat", w, cx)
    });
    settle(cx);
    view.read_with(cx, |this, _| {
        let titles: Vec<&str> = this
            .palette
            .found
            .iter()
            .map(|f| this.palette.items[f.item].title.as_ref())
            .collect();
        assert!(titles.contains(&"Quarterly numbat report"), "{titles:?}");
        assert!(
            titles
                .iter()
                .any(|t| t.contains("numbat") && t.contains('“')),
            "{titles:?}"
        );
    });
}

#[gpui::test]
fn notes_link_to_contacts_and_show_beside_them(cx: &mut TestAppContext) {
    let store = store();
    account(&store);
    let (view, cx) = open(store, cx);
    let uid = view.read_with(cx, |this, _| {
        let card = this
            .backend
            .save_contact(crate::sync::carddav::Card {
                uid: "c1".into(),
                name: "Quentin Okapi".into(),
                emails: vec!["quentin@example.org".into()],
                ..Default::default()
            })
            .unwrap();
        this.backend
            .add_user_note(&NoteDraft {
                title: "Call notes".into(),
                body: note_links::markdown_link("Quentin", &note_links::contact_url(&card.uid)),
                ..Default::default()
            })
            .unwrap();
        card.uid
    });
    // The contact's editor lists the note linking to it.
    act(&view, Action::EditContact(uid.clone()), cx);
    frame(cx);
    assert!(cx.debug_bounds("contact-linked-notes").is_some());
    assert!(cx.debug_bounds("contact-linked-note-0").is_some());
    // A new note about the contact links to it.
    act(
        &view,
        Action::Notes(notes::NoteAction::NewAbout(notes::About::Contact(
            uid.clone(),
        ))),
        cx,
    );
    settle(cx);
    view.read_with(cx, |this, cx| {
        assert!(this.notes.editing.is_some());
        let links = this.notes.editor.read(cx).links();
        assert_eq!(links.len(), 1);
        assert_eq!(links[0].1, note_links::contact_url(&uid));
    });
    // Link To… finds the other note and links it at the caret.
    act(&view, Action::Notes(notes::NoteAction::LinkTo(true)), cx);
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.notes.link_input, "call notes", w, cx)
    });
    settle(cx);
    frame(cx);
    assert!(cx.debug_bounds("notes-link-result-0").is_some());
    act(&view, Action::Notes(notes::NoteAction::PickLink(0)), cx);
    act(&view, Action::Notes(notes::NoteAction::Save), cx);
    view.read_with(cx, |this, _| {
        assert!(this.notes.editing.is_none());
        let saved = this
            .backend
            .user_notes(None)
            .into_iter()
            .find(|n| n.title() == "Quentin Okapi")
            .expect("saved");
        let to: Vec<note_links::Linked> = note_links::links_in(&saved.journal.description)
            .into_iter()
            .map(|l| l.to)
            .collect();
        assert!(
            to.contains(&note_links::Linked::Contact(uid.clone())),
            "{to:?}"
        );
        assert!(
            to.iter().any(|l| matches!(l, note_links::Linked::Note(_))),
            "{}",
            saved.journal.description
        );
    });
}

#[gpui::test]
fn titles_in_brackets_link_notes_and_start_new_ones(cx: &mut TestAppContext) {
    let store = store();
    account(&store);
    let (view, cx) = open(store, cx);
    frame(cx);
    assert!(
        cx.debug_bounds("open-search-everything").is_some(),
        "in the sidebar"
    );
    let budget = view.read_with(cx, |this, _| {
        this.backend
            .add_user_note(&NoteDraft {
                title: "Budget".into(),
                body: "Numbers".into(),
                ..Default::default()
            })
            .unwrap()
    });
    act(
        &view,
        Action::Calendar(calendar_views::CalAction::Open(
            calendar_views::AppView::Notes,
        )),
        cx,
    );
    act(&view, Action::Notes(notes::NoteAction::New), cx);
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.notes.title, "Plans", w, cx);
        this.notes.editor.update(cx, |r, cx| {
            r.insert_text("See [[budget]] and [[Ideas]]", Some(w), cx)
        });
    });
    frame(cx);
    assert!(cx.debug_bounds("notes-titled-0").is_some());
    assert!(cx.debug_bounds("notes-titled-1").is_some());
    // A title no note has starts one; the note being written is kept.
    act(
        &view,
        Action::Notes(notes::NoteAction::OpenTitled("Ideas".into())),
        cx,
    );
    view.read_with(cx, |this, cx| {
        assert_eq!(this.notes.title.read(cx).value().as_ref(), "Ideas");
        let index = &this.notes_shown().index;
        let linking: Vec<&str> = index
            .linking(&[note_links::Linked::Note(budget.journal.uid.clone())])
            .into_iter()
            .map(|n| n.title.as_str())
            .collect();
        assert_eq!(linking, ["Plans"]);
    });
    // A link ⌘/Ctrl-clicked in the text opens where it goes.
    view.update_in(cx, |this, w, cx| {
        this.note_editor_event(
            &rich_editor::RichEvent::OpenLink(note_links::note_url(&budget.journal.uid)),
            w,
            cx,
        )
    });
    cx.run_until_parked();
    view.read_with(cx, |this, cx| {
        assert_eq!(this.notes.title.read(cx).value().as_ref(), "Budget");
    });
}
