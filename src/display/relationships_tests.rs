//! Contacts' Companies and Keep in Touch (`relationships.rs`).
use super::calendar_views::AppView;
use super::relationships::{ContactsTab, CrmAction};
use super::tests::{act, frame, open, store};
use super::*;
use std::prelude::v1::test;

const DAY: i64 = 86_400;

/// An account, Ana of Acme in the address book, her mail, and mail sent
/// to Bo at Acme's European domain 40 days ago.
fn acme() -> Arc<Store> {
    let store = store();
    let mut a = Account::new(Provider::Imap);
    a.email = "me@example.org".into();
    store.save_account(&a).unwrap();
    let card = crate::sync::carddav::Card {
        uid: "ana-1".into(),
        name: "Ana Ruiz".into(),
        emails: vec!["ana@acme.com".into()],
        org: "Acme".into(),
        ..Default::default()
    };
    store
        .set_preference("contacts", &serde_json::to_string(&[card]).unwrap())
        .unwrap();
    let now = chrono::Utc::now().timestamp();
    let mail = |id: &str, folder: Folder, from: &str, to: &str, date: i64| Mail {
        id: format!("{}:{id}", a.id),
        account: a.id.clone().into(),
        folder,
        remote_folder: if folder == Folder::Sent {
            "Sent"
        } else {
            "INBOX"
        }
        .into(),
        from: from.into(),
        sender: from.split('@').next().unwrap_or_default().into(),
        to: to.into(),
        subject: format!("About {id}"),
        snippet: format!("Notes on {id}"),
        message_id: format!("<{id}@example.org>"),
        date,
        ..Mail::default()
    };
    store
        .save_messages(&[
            mail(
                "plan",
                Folder::Inbox,
                "ana@acme.com",
                "me@example.org",
                now - DAY,
            ),
            mail(
                "quote",
                Folder::Sent,
                "me@example.org",
                "Bo <bo@eu.acme.com>",
                now - 40 * DAY,
            ),
            mail(
                "other",
                Folder::Inbox,
                "eve@elsewhere.org",
                "me@example.org",
                now,
            ),
        ])
        .unwrap();
    store
}

#[gpui::test]
fn a_company_page_has_its_people_and_mail(cx: &mut TestAppContext) {
    let (view, cx) = open(acme(), cx);
    act(
        &view,
        Action::Calendar(super::calendar_views::CalAction::Open(AppView::Contacts)),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("contacts-tabs").is_some());
    act(
        &view,
        Action::Crm(CrmAction::Tab(ContactsTab::Companies)),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("company-0").is_some());
    assert!(cx.debug_bounds("company-1").is_none());
    let acme = cx.debug_bounds("company-0").unwrap().center();
    cx.simulate_click(acme, Modifiers::none());
    cx.run_until_parked();
    frame(cx);
    assert!(cx.debug_bounds("company-page").is_some());
    view.read_with(cx, |this, _| {
        assert_eq!(this.crm.company.as_deref(), Some("acme.com"));
    });
    // Ana (in Contacts) first, then Bo from the mail; both conversations.
    assert!(cx.debug_bounds("company-person-0").is_some());
    assert!(cx.debug_bounds("company-person-1").is_some());
    assert!(cx.debug_bounds("company-person-2").is_none());
    assert!(cx.debug_bounds("company-thread-1").is_some());
    assert!(cx.debug_bounds("company-thread-2").is_none());
    act(&view, Action::Crm(CrmAction::CloseCompany), cx);
    frame(cx);
    assert!(cx.debug_bounds("company-page").is_none());
    assert!(cx.debug_bounds("company-0").is_some());
}

#[gpui::test]
fn keeping_in_touch_lists_who_is_due(cx: &mut TestAppContext) {
    let store = acme();
    let (view, cx) = open(store.clone(), cx);
    act(
        &view,
        Action::Crm(CrmAction::SetCadence(
            "Bo@eu.acme.com".into(),
            "Bo".into(),
            Some(30),
        )),
        cx,
    );
    act(
        &view,
        Action::Crm(CrmAction::SetCadence(
            "ana@acme.com".into(),
            "Ana".into(),
            Some(90),
        )),
        cx,
    );
    view.read_with(cx, |this, _| {
        assert_eq!(this.crm.cadence_of("bo@eu.acme.com"), Some(30));
        assert_eq!(this.crm.cadence_of("ana@acme.com"), Some(90));
    });
    // Tapping the notification opens the list.
    let tapped = crate::display::notify::Target {
        account: String::new(),
        mailbox: Folder::Inbox.into(),
        message: None,
        messages: Vec::new(),
        action: Some("keep-in-touch".into()),
        join: None,
        link: None,
        reminder: None,
    };
    assert!(tapped.opens_only());
    view.update_in(cx, |this, w, cx| this.open_notified(tapped, w, cx));
    cx.run_until_parked();
    frame(cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.app_view, Some(AppView::Contacts));
        assert_eq!(this.crm.tab, ContactsTab::KeepInTouch);
    });
    // Bo, written to 40 days ago, is due; Ana, never, isn't yet.
    assert!(cx.debug_bounds("keep-in-touch-0").is_some());
    assert!(cx.debug_bounds("keep-in-touch-snooze-0").is_some());
    assert!(cx.debug_bounds("keep-in-touch-1").is_some());
    assert!(cx.debug_bounds("keep-in-touch-snooze-1").is_none());
    act(
        &view,
        Action::Crm(CrmAction::Done("bo@eu.acme.com".into())),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("keep-in-touch-snooze-0").is_none());
    act(
        &view,
        Action::Crm(CrmAction::SetCadence(
            "ana@acme.com".into(),
            String::new(),
            None,
        )),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("keep-in-touch-1").is_none());
    let kept = store
        .preference(crate::manage::backend::relationships::PREFERENCE)
        .unwrap();
    assert!(kept.contains("bo@eu.acme.com") && !kept.contains("ana@acme.com"));
}

#[gpui::test]
fn the_contact_editor_keeps_in_touch_and_opens_the_company(cx: &mut TestAppContext) {
    let (view, cx) = open(acme(), cx);
    act(
        &view,
        Action::Calendar(super::calendar_views::CalAction::Open(AppView::Contacts)),
        cx,
    );
    act(&view, Action::EditContact("ana-1".into()), cx);
    frame(cx);
    assert!(cx.debug_bounds("contact-keep-in-touch").is_some());
    let monthly = cx.debug_bounds("contact-cadence-30").unwrap().center();
    cx.simulate_click(monthly, Modifiers::none());
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        assert_eq!(this.crm.cadence_of("ana@acme.com"), Some(30))
    });
    frame(cx);
    let company = cx.debug_bounds("contact-company-0").unwrap().center();
    cx.simulate_click(company, Modifiers::none());
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        assert_eq!(this.crm.company.as_deref(), Some("acme.com"))
    });
}

#[gpui::test]
fn changes_made_elsewhere_reach_the_window(cx: &mut TestAppContext) {
    let store = acme();
    let (view, cx) = open(store.clone(), cx);
    view.read_with(cx, |this, _| assert!(this.crm.cadences.is_empty()));
    // As the background monitor or Settings Sync would write it.
    let other = crate::manage::backend::Backend::new(store.clone());
    other
        .set_keep_in_touch("ana@acme.com", "Ana", Some(14))
        .unwrap();
    view.update(cx, |this, cx| this.keep_in_touch_tick(cx));
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        assert_eq!(this.crm.cadence_of("ana@acme.com"), Some(14))
    });
}
