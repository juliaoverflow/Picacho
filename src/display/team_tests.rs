//! Team inboxes in the window: a row's chip, the reader's panel with the
//! conversation's status, assignee and internal notes, and the team's
//! labels kept out of the person's own.
use super::team::TeamAction;
use super::tests::{act, frame, open, store};
use super::*;
use crate::manage::backend::team::{self, Status};
use std::prelude::v1::test;

#[gpui::test]
fn a_team_inbox_shows_status_assignee_and_notes(cx: &mut TestAppContext) {
    let store = store();
    let mut a = Account::new(Provider::Pop3);
    a.email = "support@example.org".into();
    store.save_account(&a).unwrap();
    let mut m = Mail {
        id: format!("{}:INBOX:1:1", a.id),
        account: a.id.as_str().into(),
        folder: Folder::Inbox,
        remote_folder: "INBOX".into(),
        from: "ana@example.se".into(),
        subject: "Refund".into(),
        message_id: "<refund@example.se>".into(),
        date: chrono::Utc::now().timestamp(),
        ..Mail::default()
    };
    m.set_labels(vec![
        "$TeamAssignee=bo@example.org".into(),
        "$TeamWaiting".into(),
        "$TeamReplying=cy@example.org".into(),
        "Work".into(),
    ]);
    // The folder's notes message, which the list leaves out.
    let mut notes = Mail {
        id: format!("{}:INBOX:1:2", a.id),
        subject: "Picacho: team notes".into(),
        message_id: "<note-1@example.org>".into(),
        ..m.clone()
    };
    notes.set_labels(vec!["$TeamNotes".into()]);
    store.save_messages(&[m.clone(), notes.clone()]).unwrap();
    let backend = Backend::new(store.clone());
    backend
        .set_team_folder(&a.id, &Mailbox::Standard(Folder::Inbox), true)
        .unwrap();
    let (view, cx) = open(store, cx);
    act(&view, Action::Select(m.id.clone()), cx);
    frame(cx);
    cx.run_until_parked();
    frame(cx);
    assert!(cx.debug_bounds("team-panel").is_some());
    let chip = format!("team-chip-{}", m.id);
    assert!(cx.debug_bounds(Box::leak(chip.into_boxed_str())).is_some());
    // The person's own label shows; the team's don't, as labels.
    assert!(cx.debug_bounds("reader-label-0").is_some());
    assert!(cx.debug_bounds("reader-label-1").is_none());
    // Cy's mark says nothing of when: it can be cleared.
    assert!(cx.debug_bounds("team-replying").is_some());
    assert!(cx.debug_bounds("team-replying-clear").is_some());
    view.read_with(cx, |this, _| {
        let state = this.team_state(&m);
        assert_eq!(state.status, Status::Waiting);
        assert_eq!(state.assignee.as_deref(), Some("bo@example.org"));
        assert!(this.in_team_folder(&m));
        let listed: Vec<&str> = this.visible.iter().map(|&i| this.messages.id(i)).collect();
        assert_eq!(listed, [m.id.as_str()]);
    });
    view.update_in(cx, |this, w, cx| {
        let input = this.team.note_input.clone();
        MailApp::set(&input, "Refund approved by Cy", w, cx);
    });
    act(&view, Action::Team(TeamAction::AddNote), cx);
    cx.run_until_parked();
    frame(cx);
    assert!(cx.debug_bounds("team-note-0").is_some());
    view.read_with(cx, |this, _| {
        let notes = this.backend.team_notes_here(&a.id, &team::thread_key(&m));
        assert_eq!(notes.len(), 1);
        assert_eq!(notes[0].text, "Refund approved by Cy");
        assert_eq!(notes[0].author, "support@example.org");
        // POP3 keeps no labels on a server: no team inbox offered.
        assert!(!this.takes_team(&a.id, &Mailbox::Standard(Folder::Inbox)));
    });
}
