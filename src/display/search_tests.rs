//! The search field: a search naming another folder (`in:sent`,
//! `folder:receipts`) offers to look there, and goes there keeping the
//! search.
use super::organize::OrgAction;
use super::tests::{act, frame, two_accounts};
use super::*;
use std::prelude::v1::test;

#[gpui::test]
fn a_search_naming_another_folder_looks_there(cx: &mut TestAppContext) {
    let (view, cx, _store) = two_accounts(cx);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let home = view.read_with(cx, |this, _| this.accounts[1].id.clone());
    act(
        &view,
        Action::OpenMailbox(home.clone(), Folder::Inbox.into()),
        cx,
    );
    cx.run_until_parked();

    // Typed in the Inbox: Sent holds what it finds.
    act(&view, Action::SearchFor("in:sent plans".into()), cx);
    cx.run_until_parked();
    frame(cx);
    view.read_with(cx, |this, cx| {
        let query = MailApp::value(&this.search, cx);
        assert_eq!(this.searched_mailbox(&query), Some(Folder::Sent.into()));
    });
    assert!(cx.debug_bounds("search-named-folder").is_some());
    act(&view, Action::Organize(OrgAction::SearchInNamedFolder), cx);
    cx.run_until_parked();
    view.read_with(cx, |this, cx| {
        assert_eq!(this.account.as_ref(), Some(&home));
        assert_eq!(this.folder, Folder::Sent);
        assert_eq!(MailApp::value(&this.search, cx), "in:sent plans");
        // There already: nothing more to offer.
        assert_eq!(this.searched_mailbox("in:sent plans"), None);
        // A server folder, by the last part of its name.
        assert_eq!(
            this.searched_mailbox("folder:receipts"),
            Some(Mailbox::Remote("INBOX/Receipts".into()))
        );
        // One folder or another, or none: the list decides.
        assert_eq!(this.searched_mailbox("in:inbox OR in:trash"), None);
        assert_eq!(this.searched_mailbox("folder:nowhere"), None);
    });
    frame(cx);
    assert!(cx.debug_bounds("search-named-folder").is_none());

    // All Mail holds every folder already.
    act(&view, Action::OpenMailbox(home, Folder::All.into()), cx);
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        assert_eq!(this.searched_mailbox("in:sent"), None);
    });
}
