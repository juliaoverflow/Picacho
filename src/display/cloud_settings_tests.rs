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
