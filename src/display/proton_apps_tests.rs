//! A Proton account's security, Proton Drive and Proton Pass groups in its
//! Settings, and Tuta's calendar settings, as they show what was read.
use super::tests::{act, frame, open, store};
use super::*;
use crate::manage::backend::proton_apps::{DriveFolder, Kind, Listed, Opened, Place, Vault};
use crate::manage::backend::proton_security::SecurityPanel;
use crate::sync::proton::drive::browse::DriveEntry;
use crate::sync::proton::pass_items::Field;
use crate::sync::proton::security::{
    AddressKeys, KeyShown, SecurityShown, SignInEvent, SignedInSession,
};
use std::prelude::v1::test;

/// A selector made at run time, as `debug_bounds` takes them.
fn sel(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

fn proton_account(store: &Store) -> Account {
    let mut a = Account::new(crate::manage::model::Provider::Proton);
    a.email = "ana@proton.me".into();
    a.api = true;
    store.save_account(&a).unwrap();
    a
}

fn security() -> SecurityPanel {
    SecurityPanel {
        shown: SecurityShown {
            sentinel: Some(false),
            log_auth: 1,
            sessions: vec![
                SignedInSession {
                    uid: "mine".into(),
                    client: "Picacho".into(),
                    created: 1_700_000_000,
                    current: true,
                    revocable: true,
                },
                SignedInSession {
                    uid: "phone".into(),
                    client: "Proton Mail for Android".into(),
                    created: 1_700_000_100,
                    current: false,
                    revocable: true,
                },
            ],
            log: vec![SignInEvent {
                time: 1_700_000_200,
                what: "Login failed (password)",
                failed: true,
                ip: "192.0.2.1".into(),
                location: "Zurich".into(),
                device: "Linux".into(),
                app: String::new(),
                protection: String::new(),
            }],
            keys: vec![AddressKeys {
                id: "addr".into(),
                email: "ana@proton.me".into(),
                keys: vec![
                    KeyShown {
                        id: "k1".into(),
                        fingerprint: "ABCDEF".into(),
                        version: 4,
                        primary: true,
                        active: true,
                        compromised: false,
                        obsolete: false,
                        encrypts: true,
                    },
                    KeyShown {
                        id: "k2".into(),
                        fingerprint: "012345".into(),
                        version: 4,
                        primary: false,
                        active: true,
                        compromised: false,
                        obsolete: false,
                        encrypts: true,
                    },
                ],
            }],
            kt: true,
            two_factor: true,
        },
        kt_data: (crate::sync::proton::kt::data_taken(), true),
        audit: None,
    }
}

/// What was read shows: sessions (this one can't be signed out here),
/// the log, each address's keys (the primary one neither marked nor
/// deleted), Key Transparency's check, and the code field for an
/// account with an authenticator.
#[gpui::test]
fn security_shows_sessions_log_and_keys(cx: &mut gpui::TestAppContext) {
    let store = store();
    let a = proton_account(&store);
    let (view, cx) = open(store, cx);
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Account(a.id.clone())), cx);
    frame(cx);
    assert!(
        cx.debug_bounds(sel(format!("proton-security-load-{}", a.id)))
            .is_some()
    );
    assert!(
        cx.debug_bounds(sel(format!("proton-drive-load-{}", a.id)))
            .is_some()
    );
    assert!(
        cx.debug_bounds(sel(format!("proton-pass-load-{}", a.id)))
            .is_some()
    );
    view.update(cx, |this, _| {
        this.security_ui
            .panels
            .entry(a.id.clone())
            .or_default()
            .panel = Some(Ok(security()));
    });
    frame(cx);
    assert!(cx.debug_bounds("proton-revoke-0").is_none(), "this session");
    assert!(cx.debug_bounds("proton-revoke-1").is_some());
    assert!(
        cx.debug_bounds(sel(format!("proton-revoke-others-{}", a.id)))
            .is_some()
    );
    assert!(
        cx.debug_bounds(sel(format!("proton-log-clear-{}", a.id)))
            .is_some()
    );
    assert!(cx.debug_bounds("proton-key-copy-0-0").is_some());
    assert!(
        cx.debug_bounds("proton-key-delete-0-0").is_none(),
        "primary"
    );
    assert!(cx.debug_bounds("proton-key-delete-0-1").is_some());
    assert!(cx.debug_bounds("proton-key-primary-0-1").is_some());
    assert!(
        cx.debug_bounds(sel(format!("proton-kt-audit-{}", a.id)))
            .is_some()
    );
    assert!(
        cx.debug_bounds(sel(format!("proton-sentinel-{}", a.id)))
            .is_some()
    );
}

/// A folder lists its folders and files; opening a folder adds it to the
/// path, going back takes it off; renaming opens a field for the name.
#[gpui::test]
fn drive_browses_folders(cx: &mut gpui::TestAppContext) {
    let store = store();
    let a = proton_account(&store);
    let (view, cx) = open(store, cx);
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Account(a.id.clone())), cx);
    let entry = |id: &str, folder: bool| DriveEntry {
        place: Place {
            volume: "vol".into(),
            link: id.into(),
        },
        name: id.into(),
        folder,
        size: (!folder).then_some(2048),
        modified: 1_700_000_000,
    };
    view.update(cx, |this, _| {
        this.drive_ui
            .browsers
            .entry(a.id.clone())
            .or_default()
            .folder = Some(Ok(DriveFolder {
            place: Some(Place {
                volume: "vol".into(),
                link: "root".into(),
            }),
            entries: vec![entry("Photos", true), entry("report.pdf", false)],
            unreadable: 1,
            truncated: false,
        }));
    });
    frame(cx);
    assert!(cx.debug_bounds("proton-drive-open-0").is_some());
    assert!(
        cx.debug_bounds("proton-drive-download-0").is_none(),
        "a folder"
    );
    assert!(cx.debug_bounds("proton-drive-download-1").is_some());
    act(
        &view,
        Action::ProtonDrive(proton_drive::DriveAction::Rename(
            a.id.clone(),
            Some((
                Place {
                    volume: "vol".into(),
                    link: "report.pdf".into(),
                },
                "report.pdf".into(),
            )),
        )),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("proton-drive-save-name-1").is_some());
    // Picked to move: Move here offered in the folder shown.
    act(
        &view,
        Action::ProtonDrive(proton_drive::DriveAction::PickToMove(
            a.id.clone(),
            Place {
                volume: "vol".into(),
                link: "report.pdf".into(),
            },
        )),
        cx,
    );
    frame(cx);
    assert!(
        cx.debug_bounds(sel(format!("proton-drive-move-here-{}", a.id)))
            .is_some()
    );
    view.update(cx, |this, _| {
        let b = this.drive_ui.browsers.get_mut(&a.id).unwrap();
        b.path.push((
            Place {
                volume: "vol".into(),
                link: "photos".into(),
            },
            "Photos".into(),
        ));
        b.loading = true;
    });
    frame(cx);
    assert!(cx.debug_bounds("proton-drive-path-0").is_some());
    view.update(cx, |this, _| {
        let b = this.drive_ui.browsers.get_mut(&a.id).unwrap();
        b.loading = false;
        b.path.clear();
    });
    frame(cx);
    assert!(cx.debug_bounds("proton-drive-path-0").is_none());
}

/// Items list by title; opened, a secret stays hidden until shown, and a
/// login's one-time code is worked out here.
#[gpui::test]
fn pass_items_hide_secrets_until_shown(cx: &mut gpui::TestAppContext) {
    let store = store();
    let a = proton_account(&store);
    let (view, cx) = open(store, cx);
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Account(a.id.clone())), cx);
    let listed = Listed {
        vault: "v".into(),
        id: "i".into(),
        kind: Kind::Login,
        title: "Bank".into(),
        subtitle: "ana".into(),
        pinned: false,
        modified: 0,
    };
    view.update(cx, |this, _| {
        let p = this.pass_ui.panels.entry(a.id.clone()).or_default();
        p.items = Some(Ok((
            vec![Vault {
                id: "v".into(),
                name: "Personal".into(),
                writable: true,
            }],
            vec![listed.clone()],
        )));
        p.vault = Some("v".into());
        p.open = Some(("v".into(), "i".into()));
        p.opened = Some(Ok(Opened {
            listed,
            fields: vec![Field {
                name: "Password".into(),
                value: zeroize::Zeroizing::new("hunter2".into()),
                secret: true,
                key: Some("login.password".into()),
            }],
            note: Default::default(),
            urls: vec!["https://bank.example".into()],
            totp: Some(zeroize::Zeroizing::new(
                "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ".into(),
            )),
            files: vec![crate::sync::proton::pass_items::Attached {
                id: "f1".into(),
                name: "scan.pdf".into(),
                size: 2048,
            }],
            editable: true,
        }));
    });
    frame(cx);
    assert!(cx.debug_bounds("proton-pass-open-0").is_some());
    assert!(cx.debug_bounds("proton-pass-save-file-0").is_some());
    assert!(cx.debug_bounds("proton-pass-reveal-0").is_some());
    assert!(
        cx.debug_bounds(sel(format!("proton-pass-copy-code-{}", a.id)))
            .is_some()
    );
    act(
        &view,
        Action::ProtonPass(proton_pass::PassAction::Reveal(a.id.clone(), 0)),
        cx,
    );
    view.read_with(cx, |this, _| {
        assert_eq!(this.pass_ui.panels[&a.id].shown, [0]);
    });
    act(
        &view,
        Action::ProtonPass(proton_pass::PassAction::Edit(a.id.clone())),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("proton-pass-edit-field-0").is_some());
    view.read_with(cx, |this, _| assert_eq!(this.pass_ui.fields.len(), 1));
    act(
        &view,
        Action::ProtonPass(proton_pass::PassAction::CancelEdit(a.id.clone())),
        cx,
    );
    act(
        &view,
        Action::ProtonPass(proton_pass::PassAction::New(a.id.clone(), true)),
        cx,
    );
    view.read_with(cx, |this, _| {
        assert_eq!(this.pass_ui.fields.len(), 3, "a login's three")
    });
    frame(cx);
    assert!(
        cx.debug_bounds(sel(format!("proton-pass-save-{}", a.id)))
            .is_some()
    );
    act(
        &view,
        Action::ProtonPass(proton_pass::PassAction::Open(a.id.clone(), None)),
        cx,
    );
    view.read_with(cx, |this, _| {
        assert!(
            this.pass_ui.panels[&a.id].opened.is_none(),
            "secrets go when closed"
        );
    });
}

/// Settings → Calendar for Tuta offers subscribing and each calendar's
/// default reminders; a new event starts with its calendar's first.
#[gpui::test]
fn tuta_calendars_offer_subscriptions_and_default_reminders(cx: &mut gpui::TestAppContext) {
    use crate::sync::caldav::{Calendar, Server};
    let store = store();
    let mut a = Account::new(crate::manage::model::Provider::Tuta);
    a.email = "ana@tuta.com".into();
    store.save_account(&a).unwrap();
    for (key, value) in [
        (
            "calendar_server",
            serde_json::to_string(&Server {
                url: "https://app.tuta.com".into(),
                user: a.email.clone(),
                tuta_account: a.id.clone(),
                ..Default::default()
            })
            .unwrap(),
        ),
        (
            "calendars",
            serde_json::to_string(&[
                Calendar {
                    href: "tuta:own".into(),
                    name: "Work".into(),
                    writable: true,
                    default_alarms: vec![600, 86_400],
                    ..Default::default()
                },
                Calendar {
                    href: "tuta:feed".into(),
                    name: "Holidays".into(),
                    writable: false,
                    no_sharing: true,
                    subscribed_from: "https://example.org/h.ics".into(),
                    ..Default::default()
                },
            ])
            .unwrap(),
        ),
        ("calendar_default", "tuta:own".into()),
    ] {
        store.set_preference(key, &value).unwrap();
    }
    let (view, cx) = open(store, cx);
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Calendar), cx);
    frame(cx);
    assert!(cx.debug_bounds("tuta-subscribe").is_some());
    assert!(cx.debug_bounds("tuta-alarm-0-1").is_some());
    assert!(
        cx.debug_bounds("tuta-refresh-1").is_some(),
        "the subscribed one"
    );
    assert!(cx.debug_bounds("tuta-refresh-0").is_none());
    act(&view, Action::NewEvent, cx);
    view.read_with(cx, |this, _| assert_eq!(this.event_alarm, Some(600)));
}
