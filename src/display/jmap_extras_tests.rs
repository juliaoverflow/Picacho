//! What JMAP servers add, in the window: a server search's matches marked
//! in its result rows, and a sending identity's Reply-To, Bcc and
//! signatures edited.
use super::tests::{act, frame, two_accounts};
use super::*;
use std::prelude::v1::test;

#[gpui::test]
fn server_search_matches_are_marked_in_their_rows(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    let work = view.read_with(cx, |this, _| this.accounts[0].id.clone());
    act(
        &view,
        Action::OpenMailbox(work.clone(), Folder::Inbox.into()),
        cx,
    );
    let (m, snippet) = view.update_in(cx, |this, _, cx| {
        let m = this.messages[0].to_mail();
        let subject = crate::sync::jmap::Marked {
            text: m.subject.clone(),
            marks: std::iter::once(0..m.subject.len().min(3)).collect(),
        };
        let snippet = crate::sync::jmap::SearchSnippet {
            subject: Some(subject),
            preview: Some(crate::sync::jmap::Marked::parse(
                "…the <mark>plan</mark> for &amp; more",
            )),
        };
        this.search_open = true;
        this.server_search = Some(later::ServerSearch {
            account: work.clone(),
            mailbox: Folder::Inbox.into(),
            query: "plan".into(),
            filter: None,
            running: false,
            ids: [m.id.clone()].into_iter().collect(),
            total: 1,
            error: None,
            snippets: [(m.id.clone(), snippet.clone())].into_iter().collect(),
        });
        cx.notify();
        (m, snippet)
    });
    frame(cx);
    view.read_with(cx, |this, _| {
        let found = this
            .server_snippet(&m)
            .expect("the row has the server's marks");
        assert_eq!(found, &snippet);
        assert!(
            this.marked_text(&m, found.preview.as_ref().unwrap())
                .is_some()
        );
        // Marks that don't fall on the text are left out, not drawn wrong.
        let odd = crate::sync::jmap::Marked {
            text: "é".into(),
            marks: vec![1..2, 0..9],
        };
        assert!(this.marked_text(&m, &odd).is_some());
    });
    // Once the search bar closes, the rows are as they were.
    view.update_in(cx, |this, _, _| this.search_open = false);
    view.read_with(cx, |this, _| assert!(this.server_snippet(&m).is_none()));
}

#[gpui::test]
fn server_identities_edit_their_reply_to_bcc_and_signatures(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    let work = view.read_with(cx, |this, _| this.accounts[0].id.clone());
    let identity: crate::sync::jmap::Identity = serde_json::from_value(serde_json::json!({
        "id": "id1", "email": "work@example.com", "name": "Work",
        "replyTo": [{ "name": "Desk", "email": "desk@example.com" }],
        "textSignature": "-- \nWork", "htmlSignature": "<p>Work</p>",
    }))
    .unwrap();
    view.update_in(cx, |this, _, _| {
        this.server_identities = Some(jmap_extras::ServerIdentities {
            account: work.clone(),
            list: vec![identity],
            error: None,
        });
    });
    act(
        &view,
        Action::EditServerIdentity(work.clone(), "id1".into()),
        cx,
    );
    view.read_with(cx, |this, cx| {
        let editor = this.server_identity_editor.as_ref().expect("open");
        assert_eq!(
            MailApp::value(&editor.reply_to, cx),
            "Desk <desk@example.com>"
        );
        assert_eq!(MailApp::value(&editor.text_signature, cx), "-- \nWork");
        assert_eq!(MailApp::value(&editor.html_signature, cx), "<p>Work</p>");
        assert_eq!(MailApp::value(&editor.bcc, cx), "");
    });
    // An address that can't be read is said, and the editor stays.
    view.update_in(cx, |this, w, cx| {
        let editor = this.server_identity_editor.as_ref().unwrap();
        MailApp::set(&editor.bcc, "not an address", w, cx);
    });
    act(&view, Action::SaveServerIdentity, cx);
    view.read_with(cx, |this, _| {
        assert!(this.server_identity_editor.is_some());
        assert!(
            this.server_identities
                .as_ref()
                .is_some_and(|s| s.error.is_some())
        );
    });
    act(&view, Action::CloseServerIdentity, cx);
    view.read_with(cx, |this, _| assert!(this.server_identity_editor.is_none()));
}
