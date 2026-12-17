//! Settings → Composing → Large attachments with Tuta Drive.
use super::super::tests::{act, frame, two_accounts};
use super::*;
use crate::manage::composing::CloudKind;
use std::prelude::v1::test;

/// Tuta Drive is offered with a Tuta account, its link password asked for
/// only once links need one, and saving refuses links that need a password
/// none was typed for.
#[gpui::test]
fn tuta_drive_links_can_need_a_password(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    view.update(cx, |this, _| this.accounts[0].provider = Provider::Tuta);
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Composing), cx);
    act(
        &view,
        Action::Cloud(CloudAction::Kind(CloudKind::TutaDrive)),
        cx,
    );
    frame(cx);
    let tuta = view.read_with(cx, |this, _| this.accounts[0].id.clone());
    view.read_with(cx, |this, _| assert_eq!(this.cloud.account, tuta));
    assert!(cx.debug_bounds("cloud-link-password-on").is_some());
    assert!(cx.debug_bounds("cloud-link-password").is_none());

    act(&view, Action::Cloud(CloudAction::LinkPassword(true)), cx);
    frame(cx);
    assert!(cx.debug_bounds("cloud-link-password").is_some());
    let typed = view.read_with(cx, |this, cx| this.typed_cloud(cx));
    assert!(typed.link_password);
    assert_eq!(typed.expire_days, 0);

    // On without a password typed (and none kept): not saved.
    act(&view, Action::Cloud(CloudAction::Save), cx);
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        assert!(this.error);
        assert_eq!(this.status, t!("cloud-settings-needs-link-password"));
        assert_ne!(this.compose_options.cloud.kind, CloudKind::TutaDrive);
        assert!(!this.cloud.connecting);
    });

    // Another storage never carries the switch.
    act(
        &view,
        Action::Cloud(CloudAction::Kind(CloudKind::ProtonDrive)),
        cx,
    );
    let typed = view.read_with(cx, |this, cx| this.typed_cloud(cx));
    assert!(!typed.link_password);
}

/// With Tuta Drive set up, the links sent are listed with what can be done
/// to each: copied, given another end, a password added where links need
/// one, or ended.
#[gpui::test]
fn tuta_drive_links_sent_are_listed(cx: &mut TestAppContext) {
    use crate::sync::tuta::drive::SharedLink;
    let (view, cx, _) = two_accounts(cx);
    view.update(cx, |this, cx| {
        this.accounts[0].provider = Provider::Tuta;
        let mut options = this.compose_options.clone();
        options.cloud = crate::manage::composing::CloudStorage {
            kind: CloudKind::TutaDrive,
            account: this.accounts[0].id.clone(),
            link_password: true,
            ..Default::default()
        };
        this.save_compose_options(options, cx);
        this.cloud.kind = CloudKind::TutaDrive;
    });
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Composing), cx);
    frame(cx);
    assert!(cx.debug_bounds("cloud-links-load").is_some());
    assert!(
        cx.debug_bounds("cloud-link-copy-0").is_none(),
        "not read yet"
    );
    let link = |file: &str, protected: bool| SharedLink {
        file: file.into(),
        name: format!("{file}.pdf"),
        size: 30 << 20,
        folder: "2026-12-16-0a1b2c3d".into(),
        created_ms: 1_797_000_000_000,
        expires_ms: protected.then_some(1_799_000_000_000),
        protected,
    };
    view.update(cx, |this, _| {
        this.cloud.links = Some(vec![link("l/open", false), link("l/locked", true)])
    });
    frame(cx);
    for selector in [
        "cloud-link-copy-0",
        "cloud-link-end-0",
        "cloud-link-protect-0",
        "cloud-link-stop-0",
        "cloud-link-unprotect-1",
    ] {
        assert!(cx.debug_bounds(selector).is_some(), "{selector}");
    }
    assert!(cx.debug_bounds("cloud-link-protect-1").is_none());
    view.update(cx, |this, _| this.cloud.links = Some(Vec::new()));
    frame(cx);
    assert!(cx.debug_bounds("cloud-link-copy-0").is_none());
}
