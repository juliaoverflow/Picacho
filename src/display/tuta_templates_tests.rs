//! A Tuta account's templates and knowledge base in its Settings.
use super::super::tests::{act, frame, open, store};
use super::*;
use crate::sync::tuta::templates::{Entry, Group, Template};
use std::prelude::v1::test;

fn sel(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

fn tuta_account(store: &Store) -> Account {
    let mut a = Account::new(Provider::Tuta);
    a.email = "ana@tuta.com".into();
    store.save_account(&a).unwrap();
    a
}

fn group(name: &str, owned: bool, writable: bool) -> Group {
    Group {
        group: format!("G-{name}"),
        name: name.into(),
        owned,
        writable,
        shares: owned,
        templates: vec![Template {
            id: "TL/t1".into(),
            title: "Thanks".into(),
            tag: "ty".into(),
            contents: vec![
                ("de".into(), "<p>Danke</p>".into()),
                ("en".into(), "<p>Thank you</p>".into()),
            ],
        }],
        entries: vec![Entry {
            id: "KL/e1".into(),
            title: "VPN".into(),
            description: "<b>How to</b>".into(),
            keywords: vec!["network".into(), "vpn".into()],
        }],
    }
}

fn read(groups: Vec<Group>) -> Arc<Kept> {
    Arc::new(Kept {
        read: 1,
        groups,
        ..Default::default()
    })
}

/// Before they're read there's only the button to read them; then each
/// group with its templates and entries, changeable where the account may.
#[gpui::test]
fn groups_show_with_what_may_be_done(cx: &mut gpui::TestAppContext) {
    let store = store();
    let a = tuta_account(&store);
    let (view, cx) = open(store, cx);
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Account(a.id.clone())), cx);
    frame(cx);
    assert!(
        cx.debug_bounds(sel(format!("tuta-templates-reload-{}", a.id)))
            .is_some()
    );
    assert!(
        cx.debug_bounds("tuta-tg-delete-0").is_none(),
        "not read yet"
    );

    view.update(cx, |this, _| {
        this.tuta_templates.read.insert(
            a.id.clone(),
            Ok(read(vec![
                group("Support", true, true),
                group("Sales", false, false),
            ])),
        );
    });
    frame(cx);
    assert!(cx.debug_bounds("tuta-tg-rename-0").is_some());
    assert!(cx.debug_bounds("tuta-tg-0-edit-t-0").is_some());
    assert!(cx.debug_bounds("tuta-tg-0-remove-e-0").is_some());
    assert!(cx.debug_bounds("tuta-tg-0-new-t").is_some());
    assert!(cx.debug_bounds("tuta-tg-delete-1").is_some(), "left");
    assert!(
        cx.debug_bounds("tuta-tg-rename-1").is_none(),
        "the owner's to name"
    );
    assert!(cx.debug_bounds("tuta-tg-1-edit-t-0").is_none(), "read only");
    assert!(cx.debug_bounds("tuta-tg-1-new-e").is_none());
    assert!(
        cx.debug_bounds(sel(format!("tuta-tg-add-{}", a.id)))
            .is_some()
    );
}

/// Editing a template fills the editor in the language shown (else its
/// first), another language is shown when asked, and an entry fills its
/// title, keywords and description.
#[gpui::test]
fn templates_and_entries_open_for_editing(cx: &mut gpui::TestAppContext) {
    let store = store();
    let a = tuta_account(&store);
    let (view, cx) = open(store, cx);
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Account(a.id.clone())), cx);
    view.update(cx, |this, _| {
        this.tuta_templates
            .read
            .insert(a.id.clone(), Ok(read(vec![group("Support", true, true)])));
    });
    let template = Editing::Template {
        account: a.id.clone(),
        group: "G-Support".into(),
        id: Some("TL/t1".into()),
    };
    act(
        &view,
        Action::TutaTemplates(TutaTemplatesAction::Edit(Some(template.clone()))),
        cx,
    );
    frame(cx);
    view.update(cx, |this, cx| {
        assert_eq!(this.tuta_templates.editing, Some(template.clone()));
        assert_eq!(MailApp::value(&this.tuta_templates.title, cx), "Thanks");
        assert_eq!(MailApp::value(&this.tuta_templates.tag, cx), "ty");
        assert_eq!(MailApp::value(&this.tuta_templates.language, cx), "en");
        assert_eq!(
            this.tuta_templates.text.read(cx).value().to_string(),
            "<p>Thank you</p>"
        );
    });
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.tuta_templates.language, "de", w, cx);
    });
    act(
        &view,
        Action::TutaTemplates(TutaTemplatesAction::ShowLanguage),
        cx,
    );
    view.update(cx, |this, cx| {
        assert_eq!(
            this.tuta_templates.text.read(cx).value().to_string(),
            "<p>Danke</p>"
        );
    });
    let entry = Editing::Entry {
        account: a.id.clone(),
        group: "G-Support".into(),
        id: Some("KL/e1".into()),
    };
    act(
        &view,
        Action::TutaTemplates(TutaTemplatesAction::Edit(Some(entry))),
        cx,
    );
    view.update(cx, |this, cx| {
        assert_eq!(MailApp::value(&this.tuta_templates.title, cx), "VPN");
        assert_eq!(
            MailApp::value(&this.tuta_templates.keywords, cx),
            "network, vpn"
        );
        assert_eq!(
            this.tuta_templates.text.read(cx).value().to_string(),
            "<b>How to</b>"
        );
    });
    act(
        &view,
        Action::TutaTemplates(TutaTemplatesAction::Edit(None)),
        cx,
    );
    view.update(cx, |this, _| assert_eq!(this.tuta_templates.editing, None));
}

/// A template without a title isn't sent to Tuta: the editor stays open.
#[gpui::test]
fn templates_are_checked_before_they_go(cx: &mut gpui::TestAppContext) {
    let store = store();
    let a = tuta_account(&store);
    let (view, cx) = open(store, cx);
    view.update(cx, |this, _| {
        this.tuta_templates
            .read
            .insert(a.id.clone(), Ok(read(vec![group("Support", true, true)])));
    });
    let new = Editing::Template {
        account: a.id.clone(),
        group: "G-Support".into(),
        id: None,
    };
    act(
        &view,
        Action::TutaTemplates(TutaTemplatesAction::Edit(Some(new.clone()))),
        cx,
    );
    act(&view, Action::TutaTemplates(TutaTemplatesAction::Save), cx);
    view.update(cx, |this, _| {
        assert_eq!(this.tuta_templates.editing, Some(new));
        assert!(this.tuta_templates.busy.is_empty(), "nothing asked of Tuta");
    });
}

/// Invitations to others' groups are answered here; a group the account
/// may share opens who it's shared with, each with their access, and an
/// address to invite.
#[gpui::test]
fn groups_are_shared_and_invitations_answered(cx: &mut gpui::TestAppContext) {
    use crate::manage::backend::calendar::tuta_calendars::CalendarInvitation;
    let store = store();
    let a = tuta_account(&store);
    let (view, cx) = open(store, cx);
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Account(a.id.clone())), cx);
    view.update(cx, |this, _| {
        this.tuta_templates.read.insert(
            a.id.clone(),
            Ok(Arc::new(Kept {
                read: 1,
                groups: vec![group("Support", true, true), group("Sales", false, false)],
                invitations: vec![CalendarInvitation {
                    id: "IL/i1".into(),
                    name: "Legal".into(),
                    from: "Bo".into(),
                    address: "bo@tuta.com".into(),
                    access: Access::Read,
                }],
            })),
        );
    });
    frame(cx);
    assert!(cx.debug_bounds("tuta-tg-accept-0").is_some());
    assert!(cx.debug_bounds("tuta-tg-decline-0").is_some());
    assert!(cx.debug_bounds("tuta-tg-share-0").is_some());
    assert!(
        cx.debug_bounds("tuta-tg-share-1").is_none(),
        "not the account's to share"
    );
    view.update(cx, |this, _| {
        this.tuta_templates.sharing = Some((a.id.clone(), "G-Support".into()));
        this.tuta_templates.shares.insert(
            (a.id.clone(), "G-Support".into()),
            Ok(vec![Share {
                principal: "tuta-user:u1".into(),
                name: "cy@tuta.com".into(),
                addresses: vec!["cy@tuta.com".into()],
                access: Access::ReadWrite,
            }]),
        );
    });
    frame(cx);
    assert!(cx.debug_bounds("tuta-tg-shared-0-0").is_some());
    assert!(cx.debug_bounds("tuta-tg-shared-0-remove").is_some());
    assert!(cx.debug_bounds("tuta-tg-invite-2").is_some());
    // Nothing typed: nothing asked of Tuta.
    act(
        &view,
        Action::TutaTemplates(TutaTemplatesAction::Invite(Access::Read)),
        cx,
    );
    view.update(cx, |this, _| assert!(this.tuta_templates.busy.is_empty()));
    act(
        &view,
        Action::TutaTemplates(TutaTemplatesAction::Share(a.id.clone(), None)),
        cx,
    );
    view.update(cx, |this, _| assert_eq!(this.tuta_templates.sharing, None));
}
