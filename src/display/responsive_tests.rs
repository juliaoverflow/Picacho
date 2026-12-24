//! Layout checks use GPUI's real layout engine at desktop and narrow sizes.
use super::tests::{act, frame, open, store, two_accounts};
use super::*;
use std::prelude::v1::test;

const SIZES: [(f32, f32); 8] = [
    (1440., 1000.),
    (1180., 700.),
    (960., 600.),
    (899., 600.),
    (700., 480.),
    (640., 480.),
    (480., 420.),
    (360., 320.),
];
fn resize(cx: &mut VisualTestContext, width: f32, height: f32) {
    cx.simulate_resize(size(px(width), px(height)));
    cx.run_until_parked();
    frame(cx);
}
fn bounds(cx: &mut VisualTestContext, name: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(name)
        .unwrap_or_else(|| panic!("{name} is missing"))
}
fn inside(inner: Bounds<Pixels>, outer: Bounds<Pixels>, description: &str) {
    let epsilon = px(1.);
    assert!(
        inner.left() >= outer.left() - epsilon
            && inner.right() <= outer.right() + epsilon
            && inner.top() >= outer.top() - epsilon
            && inner.bottom() <= outer.bottom() + epsilon,
        "{description}: {inner:?} outside {outer:?}"
    );
}
#[gpui::test]
fn settings_fit_short_and_narrow_windows_and_all_sync_choices_remain_reachable(
    cx: &mut TestAppContext,
) {
    let (view, cx, _) = two_accounts(cx);
    let id = view.read_with(cx, |this, _| this.accounts[0].id.clone());
    act(&view, Action::Settings, cx);
    for (width, height) in SIZES {
        resize(cx, width, height);
        let panel = bounds(cx, "modal-panel");
        inside(
            panel,
            Bounds::new(point(px(0.), px(0.)), size(px(width), px(height))),
            "settings dialog",
        );
        let close = bounds(cx, "modal-close");
        inside(close, panel, "close button");
        let page = bounds(cx, "settings-page");
        inside(page, panel, "scrollable settings page");
        assert!(
            page.size.width > px(200.) && page.size.height > px(80.),
            "{width}x{height}: {page:?}"
        );
        act(&view, Action::AccountSettings(id.clone()), cx);
        frame(cx);
        // Segments may wrap vertically, but never spill horizontally.
        for index in 0..6 {
            let selector = Box::leak(format!("refresh-{id}-{index}").into_boxed_str());
            let choice = bounds(cx, selector);
            assert!(
                choice.left() >= page.left() && choice.right() <= page.right(),
                "{width}x{height}: {choice:?} outside {page:?}"
            );
        }
        view.update_in(cx, |this, _, cx| {
            this.settings_scroll.scroll_to_bottom();
            cx.notify();
        });
        frame(cx);
        let remove = bounds(cx, Box::leak(format!("remove-{id}").into_boxed_str()));
        inside(
            remove,
            page,
            "account removal remains reachable after scrolling",
        );
        act(&view, Action::SettingsPage(Page::General), cx);
    }
}
#[gpui::test]
fn encrypted_reader_keeps_toolbar_and_password_controls_in_one_scrollable_pane(
    cx: &mut TestAppContext,
) {
    let (view, cx, _) = two_accounts(cx);
    view.update_in(cx, |this, _, cx| {
        let mut message = this.messages[0].clone();
        message.body = crate::manage::model::OptText::NONE;
        message.subject = "A long encrypted subject that must wrap across a narrow reader".into();
        message.sender = "A sender with a long display name".into();
        this.selected = Some(message.id.clone());
        this.locked.insert(message.account.to_string());
        this.messages.set(0, message);
        cx.notify();
    });
    for (width, height) in SIZES {
        resize(cx, width, height);
        let pane = bounds(cx, "reader-pane");
        inside(
            pane,
            Bounds::new(point(px(0.), px(0.)), size(px(width), px(height))),
            "reader pane",
        );
        assert!(pane.size.width >= px(280.), "reader was squeezed: {pane:?}");
        inside(bounds(cx, "reader-toolbar"), pane, "locked reader toolbar");
        let field = bounds(cx, "unlock-field");
        assert!(
            field.size.width >= px(200.)
                && field.left() >= pane.left()
                && field.right() <= pane.right(),
            "password field: {field:?} in {pane:?}"
        );
        view.update_in(cx, |this, _, cx| {
            this.reader_scroll.scroll_to_bottom();
            cx.notify();
        });
        frame(cx);
        inside(
            bounds(cx, "unlock-mail"),
            pane,
            "unlock action is reachable by scrolling",
        );
        if width < 900. {
            let expected_width = if width < 480. {
                width
            } else {
                width - SIDEBAR_RAIL
            };
            assert!((pane.size.width - px(expected_width)).abs() < px(1.));
            inside(bounds(cx, "reader-back"), pane, "back navigation");
        }
    }
    // Empty submissions give feedback next to the field and keep focus there.
    act(&view, Action::UnlockMail, cx);
    assert!(cx.debug_bounds("unlock-error").is_some());
    view.update_in(cx, |this, w, cx| {
        assert!(this.unlock_input.read(cx).focus_handle(cx).is_focused(w))
    });
    act(&view, Action::BackToList, cx);
    frame(cx);
    inside(
        bounds(cx, "message-list"),
        Bounds::new(point(px(0.), px(0.)), size(px(360.), px(320.))),
        "back to message list",
    );
    view.read_with(cx, |this, _| assert!(this.selected.is_none()));
}
#[gpui::test]
fn onboarding_and_add_account_can_scroll_at_minimum_window_size(cx: &mut TestAppContext) {
    let (view, cx) = open(store(), cx);
    resize(cx, 360., 320.);
    act(&view, Action::Start, cx);
    let service = bounds(cx, "service-Gmail");
    assert!(
        service.left() >= px(0.) && service.right() <= px(360.),
        "provider card: {service:?}"
    );
    act(&view, Action::ChooseService(Service::Other), cx);
    act(&view, Action::Manual, cx);
    // Every modal shares the same viewport width and height constraints.
    act(&view, Action::Finish, cx);
    act(&view, Action::Connect, cx);
    frame(cx);
    inside(
        bounds(cx, "modal-panel"),
        Bounds::new(point(px(0.), px(0.)), size(px(360.), px(320.))),
        "add account dialog",
    );
    inside(
        bounds(cx, "modal-close"),
        bounds(cx, "modal-panel"),
        "add account close action",
    );
}

#[gpui::test]
fn bulk_selection_and_compose_controls_fit_a_narrow_window(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    resize(cx, 360., 320.);
    act(&view, Action::SelectAll, cx);
    frame(cx);
    let list = bounds(cx, "message-list");
    inside(bounds(cx, "bulk-archive"), list, "bulk archive control");
    inside(bounds(cx, "select-done"), list, "clear selection control");
    act(&view, Action::StopSelecting, cx);
    view.update_in(cx, |this, w, cx| this.new_compose(0, w, cx));
    frame(cx);
    let panel = bounds(cx, "compose-panel");
    inside(
        panel,
        Bounds::new(point(px(0.), px(0.)), size(px(360.), px(320.))),
        "compose panel",
    );
    inside(bounds(cx, "compose-send"), panel, "send action");
    inside(bounds(cx, "compose-save"), panel, "save draft action");
    inside(bounds(cx, "compose-close"), panel, "close action");
}
#[gpui::test]
fn dragging_panes_keeps_the_list_readable_and_snaps_into_rails(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    resize(cx, 1440., 900.);
    let drag = |cx: &mut VisualTestContext, pane: Pane, from: f32, to: f32| {
        view.update(cx, |this, cx| {
            this.begin_resize(pane, from, cx);
            this.resize_to(to, cx);
            this.end_resize(cx);
        });
        frame(cx);
    };
    // Widening the sidebar and reader as far as possible leaves the list usable.
    drag(cx, Pane::Sidebar, 228., 2000.);
    drag(cx, Pane::Reader, 1000., -2000.);
    let list = bounds(cx, "message-list");
    assert!(list.size.width >= px(LIST_MIN - 1.), "{list:?}");
    view.read_with(cx, |this, _| {
        assert!(!this.sidebar_collapsed && !this.reader_collapsed);
    });
    // Dragging past half the smallest useful width snaps into the rail.
    let sidebar = bounds(cx, "sidebar").size.width;
    drag(cx, Pane::Sidebar, 300., 300. - f32::from(sidebar));
    let reader = view.read_with(cx, |this, _| this.reader_shown.get());
    drag(cx, Pane::Reader, 900., 900. + reader);
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        assert!(this.sidebar_collapsed && this.reader_collapsed);
    });
    assert!(cx.debug_bounds("reader-ribbon").is_some());
    // Dragging back out reopens a pane at its smallest useful width or more.
    drag(cx, Pane::Sidebar, 60., 400.);
    view.read_with(cx, |this, _| {
        assert!(!this.sidebar_collapsed);
        assert!(this.sidebar_width >= SIDEBAR_MIN);
    });
}
#[gpui::test]
fn opening_a_message_keeps_the_list_scroll_and_the_message_listed(cx: &mut TestAppContext) {
    let store = store();
    let mut a = Account::new(Provider::Imap);
    a.name = "Scroll".into();
    a.email = "scroll@example.com".into();
    store.save_account(&a).unwrap();
    let template = demo_mail().remove(0);
    let mails: Vec<Mail> = (0..80)
        .map(|i| Mail {
            id: format!("{}:INBOX:1:{i}", a.id),
            account: a.id.as_str().into(),
            folder: Folder::Inbox,
            unread: true,
            date: 1_800_000_000 - i * 60,
            ..template.clone()
        })
        .collect();
    store.save_messages(&mails).unwrap();
    let (view, cx) = open(store, cx);
    resize(cx, 1440., 900.);
    act(&view, Action::SetFilter(Filter::Unread), cx);
    let offset = point(px(0.), px(-ROW_HEIGHT * 30. - 20.));
    let opened = view.update(cx, |this, _| {
        assert_eq!(this.visible.len(), 80);
        this.list_scroll.0.borrow().base_handle.set_offset(offset);
        this.messages[this.visible[32]].id.clone()
    });
    frame(cx);
    // Opening reads the message; under the Unread filter it stays listed and
    // the list does not move.
    view.update(cx, |this, cx| {
        this.selected = Some(opened.clone());
        if let Some(mut m) = this.messages.find_mut(&opened) {
            m.unread = false;
        }
        this.filter(cx);
    });
    frame(cx);
    view.read_with(cx, |this, cx| {
        assert!(this.visible.iter().any(|i| this.messages[*i].id == opened));
        assert_eq!(this.list_scroll.0.borrow().base_handle.offset(), offset);
        let _ = cx;
    });
    // New mail arriving above keeps the same messages in view.
    view.update(cx, |this, cx| {
        let mut next = this.messages.reusable();
        next.insert(
            0,
            Mail {
                id: "new".into(),
                date: 1_900_000_000,
                ..next[0].clone().into()
            }
            .into(),
        );
        this.set_messages(next, cx);
    });
    view.read_with(cx, |this, _| {
        let y = this.list_scroll.0.borrow().base_handle.offset().y;
        assert_eq!(y, offset.y - px(ROW_HEIGHT));
    });
}
#[gpui::test]
fn typing_a_search_scrolls_the_list_to_the_top(cx: &mut TestAppContext) {
    let store = store();
    let mut a = Account::new(Provider::Imap);
    a.name = "Search".into();
    a.email = "search@example.com".into();
    store.save_account(&a).unwrap();
    let template = demo_mail().remove(0);
    let mails: Vec<Mail> = (0..80)
        .map(|i| Mail {
            id: format!("{}:INBOX:1:{i}", a.id),
            account: a.id.as_str().into(),
            folder: Folder::Inbox,
            date: 1_800_000_000 - i * 60,
            ..template.clone()
        })
        .collect();
    store.save_messages(&mails).unwrap();
    let (view, cx) = open(store, cx);
    resize(cx, 1440., 900.);
    view.update(cx, |this, _| {
        assert_eq!(this.visible.len(), 80);
        this.list_scroll
            .0
            .borrow()
            .base_handle
            .set_offset(point(px(0.), px(-ROW_HEIGHT * 30.)));
    });
    frame(cx);
    // Matches every message, so keeping the old place would be possible.
    let query = template.subject.chars().take(3).collect::<String>();
    view.update_in(cx, |this, w, cx| {
        let search = this.search.clone();
        search.update(cx, |s, cx| s.set_text(query.clone(), w, cx));
    });
    frame(cx);
    view.read_with(cx, |this, _| {
        assert!(!this.visible.is_empty());
        assert_eq!(this.list_scroll.0.borrow().base_handle.offset().y, px(0.));
    });
}
#[gpui::test]
fn app_password_sign_in_scrolls_only_when_it_does_not_fit(cx: &mut TestAppContext) {
    let (view, cx) = open(store(), cx);
    act(&view, Action::Start, cx);
    for service in [Service::Gmail, Service::Outlook, Service::Fastmail] {
        act(&view, Action::ChooseService(service), cx);
        // Everything in view: nothing to scroll into.
        resize(cx, 1280., 1000.);
        frame(cx);
        let max = view.read_with(cx, |this, _| this.onboarding_scroll.max_offset().y);
        assert_eq!(max, px(0.), "{service:?} scrolls in a tall window");
        // A short window scrolls just far enough to show the last control.
        resize(cx, 1280., 480.);
        frame(cx);
        let (max, body) = view.read_with(cx, |this, _| {
            (
                this.onboarding_scroll.max_offset().y,
                this.onboarding_scroll.bounds(),
            )
        });
        let actions = bounds(cx, "setup-actions");
        let overflow = actions.bottom() - body.bottom();
        assert!(max > px(0.), "{service:?} can't scroll in a short window");
        assert!(
            max >= overflow && max <= overflow + px(40.),
            "{service:?}: scrolls {max:?} for {overflow:?} of overflow"
        );
        act(&view, Action::SetupBack, cx);
    }
}

/// The background keeps none of the window's state: closing it frees the
/// whole view.
#[gpui::test]
fn closing_the_window_frees_the_app(cx: &mut TestAppContext) {
    let (view, vcx, _) = two_accounts(cx);
    let id = view.read_with(vcx, |this, _| this.messages[0].id.clone());
    act(&view, Action::Select(id), vcx);
    frame(vcx);
    let weak = view.downgrade();
    drop(view);
    vcx.update(|w, _| w.remove_window());
    vcx.run_until_parked();
    cx.run_until_parked();
    assert!(weak.upgrade().is_none(), "MailApp outlives its window");
}

#[gpui::test]
fn setup_offers_an_organizations_single_sign_on(cx: &mut TestAppContext) {
    let (view, cx) = open(store(), cx);
    act(&view, Action::Start, cx);
    act(&view, Action::ChooseService(Service::Other), cx);
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.form[EMAIL], "ana@example.edu", w, cx);
        this.step = Step::Credentials;
    });
    act(&view, Action::Manual, cx);
    frame(cx);
    // form-1: the password; form-10: the sign-in service (SSO_ISSUER).
    assert_eq!((PASSWORD, SSO_ISSUER), (1, 10));
    assert!(cx.debug_bounds("form-1").is_some());
    act(&view, Action::ToggleSetupSso, cx);
    frame(cx);
    // The password gives way to the sign-in service's fields.
    assert!(cx.debug_bounds("form-1").is_none());
    assert!(cx.debug_bounds("form-10").is_some());
    view.update_in(cx, |this, w, cx| {
        for (i, text) in [
            (IMAP_HOST, "imap.example.edu"),
            (IMAP_PORT, "993"),
            (SMTP_HOST, "smtp.example.edu"),
            (SMTP_PORT, "587"),
            (SSO_ISSUER, "https://login.example.edu/realms/mail/"),
        ] {
            MailApp::set(&this.form[i], text, w, cx);
        }
    });
    let a = view.read_with(cx, |this, cx| this.setup_account(cx));
    assert!(a.oauth && !a.kerberos);
    assert_eq!(
        a.sso.as_ref().unwrap().issuer,
        "https://login.example.edu/realms/mail"
    );
    assert!(a.validate().is_ok(), "{:?}", a.validate());
    // Kerberos and single sign-on exclude each other.
    act(&view, Action::ToggleSetupKerberos, cx);
    view.read_with(cx, |this, _| {
        assert!(this.setup_kerberos && !this.setup_sso)
    });
}

/// An issuer the address's domain names (RFC 7033) is offered, turned off,
/// where nothing better is known, and never for another address.
#[gpui::test]
fn setup_offers_the_issuer_the_domain_names(cx: &mut TestAppContext) {
    let (view, cx) = open(store(), cx);
    let found = crate::sync::discover::Settings {
        incoming_host: "imap.example.edu".into(),
        smtp_host: "smtp.example.edu".into(),
        ..Default::default()
    };
    const ANA: &str = "ana@example.edu";
    const ISSUER: &str = "https://login.example.edu/realms/mail";
    let issuer = |this: &MailApp, cx: &App| MailApp::value(&this.form[SSO_ISSUER], cx);
    act(&view, Action::Start, cx);
    act(&view, Action::ChooseService(Service::Other), cx);
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.form[EMAIL], ANA, w, cx);
        this.apply_settings(&found, w, cx);
        // Back at the address by the time the answer came.
        this.offer_issuer(ANA.into(), ISSUER.into(), w, cx);
        assert_eq!(issuer(this, cx), "");
        this.step = Step::Credentials;
        this.offer_issuer("bo@example.edu".into(), ISSUER.into(), w, cx);
        assert_eq!(issuer(this, cx), "");
        this.offer_issuer(ANA.into(), ISSUER.into(), w, cx);
    });
    frame(cx);
    // The password is still what's asked for, until the switch is on.
    assert!(cx.debug_bounds("form-1").is_some());
    let a = view.read_with(cx, |this, cx| this.setup_account(cx));
    assert!(!a.oauth && a.sso.is_none());
    act(&view, Action::ToggleSetupSso, cx);
    frame(cx);
    assert!(cx.debug_bounds("form-1").is_none());
    let a = view.read_with(cx, |this, cx| this.setup_account(cx));
    assert!(a.oauth);
    assert_eq!(a.sso.as_ref().unwrap().issuer, ISSUER);
    // The server settings show it too, with what it is.
    act(&view, Action::ToggleSetupSso, cx);
    assert!(cx.debug_bounds("setup-issuer-found").is_none());
    act(&view, Action::Manual, cx);
    frame(cx);
    assert!(cx.debug_bounds("setup-issuer-found").is_some());
    // A mailbox at a public provider has no organization.
    view.update_in(cx, |this, w, cx| {
        this.manual = false;
        this.setup_sso = false;
        MailApp::set(&this.form[SSO_ISSUER], "", w, cx);
        MailApp::set(&this.form[EMAIL], "ana@Yahoo.com", w, cx);
        this.offer_issuer("ana@Yahoo.com".into(), ISSUER.into(), w, cx);
        assert_eq!(issuer(this, cx), "");
        MailApp::set(&this.form[EMAIL], ANA, w, cx);
    });
    // What the domain's mail configuration says stands.
    let theirs = crate::sync::discover::Settings {
        sso: Some(crate::manage::model::Sso {
            issuer: "https://sso.example.edu".into(),
            scope: String::new(),
        }),
        ..found.clone()
    };
    view.update_in(cx, |this, w, cx| {
        this.apply_settings(&theirs, w, cx);
        assert_eq!(this.setup_issuer_for, None);
        this.offer_issuer(ANA.into(), ISSUER.into(), w, cx);
        assert_eq!(issuer(this, cx), "https://sso.example.edu");
        // Another address starts over.
        this.apply_settings(&found, w, cx);
        assert_eq!(issuer(this, cx), "");
    });
}

/// An organization's policy names the single sign-on for its domains: the
/// setup form takes it over what the domain's configuration found.
#[gpui::test]
fn setup_takes_the_organizations_single_sign_on_from_its_policy(cx: &mut TestAppContext) {
    use crate::manage::policy::{Policy, Sso, testing};
    let _policy = testing::set(Policy {
        sso: Some(Sso {
            domains: vec!["example.edu".into()],
            issuer: "https://login.example.edu/realms/mail".into(),
            client_id: "picacho-desktop".into(),
            scope: "openid email offline_access".into(),
        }),
        ..Policy::default()
    });
    let (view, cx) = open(store(), cx);
    let found = crate::sync::discover::Settings {
        incoming_host: "imap.example.edu".into(),
        smtp_host: "smtp.example.edu".into(),
        ..Default::default()
    };
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.form[EMAIL], "ana@Example.edu", w, cx);
        this.apply_settings(&found, w, cx);
    });
    view.read_with(cx, |this, cx| {
        assert!(this.setup_sso);
        assert_eq!(
            MailApp::value(&this.form[SSO_ISSUER], cx),
            "https://login.example.edu/realms/mail"
        );
        assert_eq!(
            MailApp::value(&this.form[SSO_CLIENT], cx),
            "picacho-desktop"
        );
        let a = this.setup_account(cx);
        assert!(a.oauth);
        assert_eq!(a.client_id, "picacho-desktop");
        assert_eq!(a.sso.as_ref().unwrap().scope, "openid email offline_access");
    });
    // Another domain is left as found.
    view.update_in(cx, |this, w, cx| {
        this.setup_sso = false;
        MailApp::set(&this.form[SSO_ISSUER], "", w, cx);
        MailApp::set(&this.form[EMAIL], "ana@other.example", w, cx);
        this.apply_settings(&found, w, cx);
    });
    view.read_with(cx, |this, _| assert!(!this.setup_sso));
}

/// Exchange Server with hybrid modern authentication: Microsoft Entra signs
/// in for the server, with Picacho's own registration unless one is given.
#[gpui::test]
fn exchange_setup_offers_the_organizations_sign_in(cx: &mut TestAppContext) {
    let (view, cx) = open(store(), cx);
    act(&view, Action::Start, cx);
    act(&view, Action::ChooseService(Service::Exchange), cx);
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.form[EMAIL], "ana@corp.example", w, cx);
        this.step = Step::Credentials;
    });
    frame(cx);
    assert!(cx.debug_bounds("form-1").is_some());
    act(&view, Action::ToggleSetupSso, cx);
    frame(cx);
    assert!(cx.debug_bounds("form-1").is_none());
    assert!(cx.debug_bounds("form-10").is_some());
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.form[IMAP_HOST], "mail.corp.example", w, cx);
        MailApp::set(
            &this.form[SSO_ISSUER],
            "https://login.microsoftonline.com/tenant/v2.0",
            w,
            cx,
        );
        MailApp::set(&this.form[SSO_CLIENT], "admin-app", w, cx);
    });
    let a = view.read_with(cx, |this, cx| this.setup_account(cx));
    assert!(a.ews() && a.oauth && !a.kerberos);
    assert_eq!(a.client_id, "admin-app");
    assert_eq!(
        a.sso_scope(),
        "https://mail.corp.example/EWS.AccessAsUser.All"
    );
    assert!(a.validate().is_ok(), "{:?}", a.validate());
}

/// A JMAP server's browser sign-in takes the client id an administrator
/// gave; its password sign-in has none.
#[gpui::test]
fn jmap_setup_takes_a_client_id_for_the_browser(cx: &mut TestAppContext) {
    let (view, cx) = open(store(), cx);
    act(&view, Action::Start, cx);
    act(&view, Action::ChooseService(Service::Other), cx);
    view.update_in(cx, |this, w, cx| {
        this.step = Step::Credentials;
        this.manual = true;
        MailApp::set(&this.form[EMAIL], "ana@corp.example", w, cx);
    });
    act(&view, Action::Protocol(Provider::Jmap), cx);
    frame(cx);
    assert!(cx.debug_bounds("form-11").is_some());
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.form[IMAP_HOST], "mail.corp.example", w, cx);
        // Filled in by the search for the address's servers, and not shown.
        MailApp::set(&this.form[SMTP_PORT], "465", w, cx);
        MailApp::set(&this.form[SSO_CLIENT], "admin-app", w, cx);
        let a = this.setup_account(cx);
        assert!(!a.oauth && a.client_id.is_empty());
        this.oauth = true;
        let a = this.setup_account(cx);
        assert!(a.oauth && a.sso.is_none());
        assert_eq!(a.client_id, "admin-app");
        assert!(a.validate().is_ok(), "{:?}", a.validate());
    });
}

/// Exchange's form takes the service the address's domain names once the
/// person turned the organization's sign-in on, or the policy's before it.
#[gpui::test]
fn exchange_setup_fills_in_the_issuer_the_domain_names(cx: &mut TestAppContext) {
    use crate::manage::policy::{Policy, Sso, testing};
    const ANA: &str = "ana@corp.example";
    const ISSUER: &str = "https://login.microsoftonline.com/tenant/v2.0";
    let issuer = |this: &MailApp, cx: &App| MailApp::value(&this.form[SSO_ISSUER], cx);
    let (view, cx) = open(store(), cx);
    act(&view, Action::Start, cx);
    act(&view, Action::ChooseService(Service::Exchange), cx);
    view.update_in(cx, |this, w, cx| {
        // No server made up of no address.
        assert_eq!(MailApp::value(&this.form[IMAP_HOST], cx), "");
        MailApp::set(&this.form[EMAIL], ANA, w, cx);
        // Not asked for.
        this.offer_issuer(ANA.into(), ISSUER.into(), w, cx);
        assert_eq!(issuer(this, cx), "");
    });
    act(&view, Action::ToggleSetupSso, cx);
    view.update_in(cx, |this, w, cx| {
        this.offer_issuer("bo@corp.example".into(), "https://b.example".into(), w, cx);
        assert_eq!(issuer(this, cx), "");
        this.offer_issuer(ANA.into(), ISSUER.into(), w, cx);
        assert_eq!(issuer(this, cx), ISSUER);
        assert!(this.setup_sso);
        // One that's there stays.
        this.offer_issuer(ANA.into(), "https://b.example".into(), w, cx);
        assert_eq!(issuer(this, cx), ISSUER);
        MailApp::set(&this.form[IMAP_HOST], "mail.corp.example", w, cx);
        let a = this.setup_account(cx);
        assert_eq!(a.sso.as_ref().unwrap().issuer, ISSUER);
        assert!(a.ews() && a.validate().is_ok(), "{:?}", a.validate());
        MailApp::set(&this.form[SSO_ISSUER], "", w, cx);
    });
    act(&view, Action::ToggleSetupSso, cx);
    let _policy = testing::set(Policy {
        sso: Some(Sso {
            domains: vec!["corp.example".into()],
            issuer: "https://login.corp.example".into(),
            client_id: "picacho".into(),
            scope: String::new(),
        }),
        ..Policy::default()
    });
    act(&view, Action::ToggleSetupSso, cx);
    view.read_with(cx, |this, cx| {
        assert_eq!(issuer(this, cx), "https://login.corp.example");
        assert_eq!(MailApp::value(&this.form[SSO_CLIENT], cx), "picacho");
    });
}

/// An API token or app password chosen instead of the browser: the
/// account is set up to sign in with it (no OAuth), to the service's own
/// servers, and the form asks for it by the service's name for it.
#[gpui::test]
fn tokens_chosen_instead_of_the_browser_sign_in_with_them(cx: &mut TestAppContext) {
    let (view, cx) = open(store(), cx);
    act(&view, Action::Start, cx);
    for (service, label) in [
        (Service::Fastmail, "API token"),
        (Service::Gmail, "App password"),
    ] {
        act(&view, Action::ChooseService(service), cx);
        view.update_in(cx, |this, w, cx| {
            // As in a build that signs in to it with the browser.
            this.setup_token = true;
            this.oauth = false;
            MailApp::set(&this.form[EMAIL], "ana@example.org", w, cx);
            assert!(this.sign_in().typed(), "{service:?} is typed now");
            let a = this.setup_account(cx);
            assert!(!a.oauth && a.client_id.is_empty(), "{service:?}: {a:?}");
            assert_eq!(a.service, service);
            match service {
                // JMAP, sending the token as Bearer (sync/jmap.rs).
                Service::Fastmail => assert_eq!(a.incoming_host, crate::sync::oauth::FASTMAIL_JMAP),
                _ => assert_eq!(a.incoming_host, "imap.gmail.com"),
            }
            assert_eq!(service.password_label(), label);
            // Back to the browser.
            this.setup_token = false;
            assert_eq!(this.sign_in(), service.sign_in());
        });
        act(&view, Action::SetupBack, cx);
    }
}

/// The services are rows of three equal cards; a shorter last row (Tuta and
/// Exchange) keeps the cards' width and is centered under the others.
#[gpui::test]
fn a_short_last_row_keeps_the_cards_width_centered(cx: &mut TestAppContext) {
    let (view, cx) = open(store(), cx);
    act(&view, Action::Start, cx);
    for (w, h) in [(1440., 1000.), (640., 480.), (360., 320.)] {
        resize(cx, w, h);
        let gmail = bounds(cx, "service-Gmail");
        let outlook = bounds(cx, "service-Outlook");
        let icloud = bounds(cx, "service-ICloud");
        let tuta = bounds(cx, "service-Tuta");
        let exchange = bounds(cx, "service-Exchange");
        for card in [tuta, exchange] {
            assert!(
                (card.size.width - gmail.size.width).abs() <= px(1.),
                "{w}: {card:?} is not as wide as Gmail {gmail:?}"
            );
        }
        let middle = (tuta.center().x + exchange.center().x) / 2.;
        assert!(
            (middle - outlook.center().x).abs() <= px(1.),
            "{w}: Tuta {tuta:?} and Exchange {exchange:?} aren't centered under {outlook:?}"
        );
        // The outer cards line up with the rows' edges.
        let fastmail = bounds(cx, "service-Fastmail");
        assert!((fastmail.left() - gmail.left()).abs() <= px(1.));
        assert!(icloud.right() > outlook.right());
    }
}

/// Switching between Proton Mail's Direct and Bridge sign-ins changes the
/// form in place: the step (and a phone's sheet) don't play their entrance
/// again.
#[gpui::test]
fn proton_tabs_change_the_form_without_replaying_the_step(cx: &mut TestAppContext) {
    let (view, cx) = open(store(), cx);
    act(&view, Action::Start, cx);
    act(&view, Action::ChooseService(Service::Proton), cx);
    let (anim, direct) = view.read_with(cx, |this, _| (this.anim, this.proton_direct));
    if !direct {
        return;
    }
    act(&view, Action::ProtonMode(Service::ProtonBridge), cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.service, Service::ProtonBridge);
        assert_eq!(this.anim, anim, "the step's entrance played again");
    });
    act(&view, Action::ProtonMode(Service::Proton), cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.service, Service::Proton);
        assert_eq!(this.anim, anim);
    });
}

/// A notice shows above the composers in the lower right corner, beside
/// them where there is room and above them where there isn't, instead of
/// under them, unseen.
#[gpui::test]
fn notices_show_beside_or_above_open_composers(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    for (w, h) in [(1440., 1000.), (700., 700.), (700., 1000.)] {
        resize(cx, w, h);
        view.update_in(cx, |this, w, cx| this.new_compose(0, w, cx));
        cx.run_until_parked();
        view.update(cx, |this, cx| this.notice("Archived", false, cx));
        frame(cx);
        let composer = bounds(cx, "compose-panel");
        let toast = bounds(cx, "notice-toast");
        // Beside the composer where there's room, else above it; in a
        // window too short for that, over it (drawn after it).
        if w > 1000. || h >= 1000. {
            assert!(
                !toast.intersects(&composer),
                "{w}: the notice {toast:?} is under the composer {composer:?}"
            );
        }
        inside(
            toast,
            Bounds::new(point(px(0.), px(0.)), size(px(w), px(h))),
            "notice",
        );
        view.update(cx, |this, cx| {
            for c in this.composers.clone() {
                this.close_composer(&c, cx);
            }
        });
    }
}
