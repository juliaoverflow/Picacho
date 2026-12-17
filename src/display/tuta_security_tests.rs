//! A Tuta account's security in its Settings, as it shows what was read.
use super::super::tests::{act, frame, open, store};
use super::*;
use crate::sync::tuta::security::{Factor, SignedInSession};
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

fn security(recovery_code: bool) -> Security {
    Security {
        sessions: vec![
            SignedInSession {
                id: IdTuple::new("sessions", "mine"),
                client: "Picacho".into(),
                login_ms: 1_700_000_000_000,
                last_access_ms: 1_700_000_500_000,
                ip: None,
                this_one: true,
            },
            SignedInSession {
                id: IdTuple::new("sessions", "phone"),
                client: "Tuta Android".into(),
                login_ms: 1_700_000_000_000,
                last_access_ms: 1_700_000_400_000,
                ip: Some("192.0.2.1".into()),
                this_one: false,
            },
        ],
        factors: vec![Factor {
            id: IdTuple::new("factors", "f1"),
            kind: FactorKind::Authenticator,
            name: "Phone".into(),
        }],
        recovery_code,
        pending_rotations: 1,
    }
}

fn with_security(view: &Entity<MailApp>, a: &Account, s: Security, cx: &mut VisualTestContext) {
    view.update(cx, |this, _| {
        this.tuta_security
            .panels
            .entry(a.id.clone())
            .or_default()
            .security = Some(Ok(s));
    });
    // Rows far below what's shown aren't drawn: the group to the top.
    let top = sel(format!("tuta-security-load-{}", a.id));
    frame(cx);
    let b = cx.debug_bounds(top).expect(top);
    view.update(cx, |this, _| {
        let page = this.settings_scroll.bounds();
        let offset = this.settings_scroll.offset();
        let by = b.top() - page.top() - px(40.);
        this.settings_scroll
            .set_offset(point(offset.x, offset.y - by));
    });
    frame(cx);
}

/// Sessions show with Sign Out for all but Picacho's own, second factors
/// with Remove, the recovery code's buttons, and key rotation.
#[gpui::test]
fn security_shows_what_was_read(cx: &mut gpui::TestAppContext) {
    let store = store();
    let a = tuta_account(&store);
    let (view, cx) = open(store, cx);
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Account(a.id.clone())), cx);
    frame(cx);
    assert!(
        cx.debug_bounds(sel(format!("tuta-security-load-{}", a.id)))
            .is_some()
    );
    assert!(
        cx.debug_bounds("tuta-close-session-1").is_none(),
        "not read yet"
    );

    with_security(&view, &a, security(true), cx);
    assert!(
        cx.debug_bounds("tuta-close-session-0").is_none(),
        "this app"
    );
    assert!(cx.debug_bounds("tuta-close-session-1").is_some());
    assert!(
        cx.debug_bounds(sel(format!("tuta-close-others-{}", a.id)))
            .is_some()
    );
    assert!(cx.debug_bounds("tuta-remove-factor-0").is_some());
    assert!(
        cx.debug_bounds(sel(format!("tuta-renew-recovery-{}", a.id)))
            .is_some()
    );
    assert!(
        cx.debug_bounds(sel(format!("tuta-rotate-{}", a.id)))
            .is_some()
    );

    // Without a recovery code, there's one to make and none to renew.
    with_security(&view, &a, security(false), cx);
    assert!(
        cx.debug_bounds(sel(format!("tuta-show-recovery-{}", a.id)))
            .is_some()
    );
    assert!(
        cx.debug_bounds(sel(format!("tuta-renew-recovery-{}", a.id)))
            .is_none()
    );
}

/// A new authenticator shows its QR code, key and fields until cancelled;
/// a recovery code shown is hidden again, and not kept once hidden.
#[gpui::test]
fn authenticator_and_recovery_code_come_and_go(cx: &mut gpui::TestAppContext) {
    let store = store();
    let a = tuta_account(&store);
    let (view, cx) = open(store, cx);
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Account(a.id.clone())), cx);
    with_security(&view, &a, security(true), cx);

    let secret = vec![7u8; 16];
    view.update(cx, |this, _| {
        this.tuta_security.enrolling = Some((
            a.id.clone(),
            Enrolment {
                key: Zeroizing::new(crate::sync::tuta::security::grouped_key(&secret)),
                uri: Zeroizing::new(safe_email_bridge::crypto::totp::enrolment_uri(
                    "Tuta:ana@tuta.com",
                    &secret,
                )),
                secret: Zeroizing::new(secret.clone()),
            },
        ));
    });
    frame(cx);
    assert!(
        cx.debug_bounds(sel(format!("tuta-confirm-authenticator-{}", a.id)))
            .is_some()
    );
    assert!(
        cx.debug_bounds(sel(format!("tuta-add-authenticator-{}", a.id)))
            .is_none()
    );
    act(
        &view,
        Action::TutaSecurity(TutaSecurityAction::CancelAuthenticator),
        cx,
    );
    frame(cx);
    view.read_with(cx, |this, _| {
        assert!(this.tuta_security.enrolling.is_none())
    });
    assert!(
        cx.debug_bounds(sel(format!("tuta-add-authenticator-{}", a.id)))
            .is_some()
    );

    view.update(cx, |this, _| {
        this.tuta_security.recovery = Some((a.id.clone(), shown_recovery_code(&"ab".repeat(32))));
    });
    frame(cx);
    assert!(
        cx.debug_bounds(sel(format!("tuta-copy-recovery-{}", a.id)))
            .is_some()
    );
    assert!(
        cx.debug_bounds(sel(format!("tuta-show-recovery-{}", a.id)))
            .is_none()
    );
    act(
        &view,
        Action::TutaSecurity(TutaSecurityAction::HideRecovery),
        cx,
    );
    frame(cx);
    view.read_with(cx, |this, _| assert!(this.tuta_security.recovery.is_none()));
    assert!(
        cx.debug_bounds(sel(format!("tuta-copy-recovery-{}", a.id)))
            .is_none()
    );
}

fn own_key() -> OwnKey {
    OwnKey {
        address: "ana@tuta.com".into(),
        fingerprint: "0123456789abcdef".repeat(4),
        version: 0,
        qr: r#"{"mailAddress":"ana@tuta.com","fingerprint":"0123"}"#.into(),
    }
}

fn contact(address: &str, trust: Trust, changed: bool) -> TrustedContact {
    TrustedContact {
        address: address.into(),
        fingerprint: "ab".repeat(32),
        trust,
        changed,
    }
}

/// Brings the key verification rows, below the rest, into view.
fn to_keys(view: &Entity<MailApp>, a: &Account, cx: &mut VisualTestContext) {
    let rotate = sel(format!("tuta-rotate-{}", a.id));
    let b = cx.debug_bounds(rotate).expect(rotate);
    view.update(cx, |this, _| {
        let page = this.settings_scroll.bounds();
        let offset = this.settings_scroll.offset();
        let by = b.top() - page.top() - px(20.);
        this.settings_scroll
            .set_offset(point(offset.x, offset.y - by));
    });
    frame(cx);
}

/// The account's fingerprint shows with its QR code on request; contacts'
/// keys show how they're trusted, a changed one with Accept; a key looked
/// up shows Tuta's fingerprint to compare, until hidden.
#[gpui::test]
fn keys_show_what_was_read(cx: &mut gpui::TestAppContext) {
    let store = store();
    let a = tuta_account(&store);
    let (view, cx) = open(store, cx);
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Account(a.id.clone())), cx);
    view.update(cx, |this, _| {
        let p = this.tuta_security.panels.entry(a.id.clone()).or_default();
        p.own_key = Some(Ok(Some(own_key())));
        p.contacts = Some(Ok(vec![
            contact("bo@tuta.com", Trust::FirstUse, true),
            contact("cy@tuta.com", Trust::Verified, false),
        ]));
    });
    with_security(&view, &a, security(true), cx);
    to_keys(&view, &a, cx);

    let qr = sel(format!("tuta-own-qr-code-{}", a.id));
    assert!(
        cx.debug_bounds(sel(format!("tuta-copy-fingerprint-{}", a.id)))
            .is_some()
    );
    assert!(cx.debug_bounds(qr).is_none(), "shown on request");
    act(
        &view,
        Action::TutaSecurity(TutaSecurityAction::ToggleOwnQr(a.id.clone(), own_key().qr)),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds(qr).is_some());
    act(
        &view,
        Action::TutaSecurity(TutaSecurityAction::ToggleOwnQr(a.id.clone(), own_key().qr)),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds(qr).is_none());

    assert!(cx.debug_bounds("tuta-trusted-0").is_some());
    assert!(cx.debug_bounds("tuta-accept-0").is_some(), "changed");
    assert!(cx.debug_bounds("tuta-accept-1").is_none());
    assert!(cx.debug_bounds("tuta-forget-1").is_some());
    assert!(
        cx.debug_bounds(sel(format!("tuta-check-contacts-{}", a.id)))
            .is_some()
    );

    view.update(cx, |this, _| {
        this.tuta_security.panels.get_mut(&a.id).unwrap().looked_up = Some(ContactKey {
            address: "bo@tuta.com".into(),
            current: Some("cd".repeat(32)),
            trusted: Some(("ab".repeat(32), Trust::FirstUse)),
        });
    });
    frame(cx);
    assert!(cx.debug_bounds("tuta-looked-up").is_some());
    assert!(cx.debug_bounds("tuta-verify-contact").is_some());
    assert!(cx.debug_bounds("tuta-accept-looked-up").is_some());
    act(
        &view,
        Action::TutaSecurity(TutaSecurityAction::CloseLookUp(a.id.clone())),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("tuta-looked-up").is_none());

    // A shared mailbox's key shows with its own code; one without says so.
    view.update(cx, |this, _| {
        let p = this.tuta_security.panels.get_mut(&a.id).unwrap();
        p.shared_keys = vec![
            SharedKey {
                name: "Team".into(),
                key: Ok(Some(OwnKey {
                    address: "team@tuta.com".into(),
                    qr: r#"{"mailAddress":"team@tuta.com","fingerprint":"ab"}"#.into(),
                    ..own_key()
                })),
            },
            SharedKey {
                name: "Old".into(),
                key: Ok(None),
            },
        ];
    });
    frame(cx);
    let team_qr = sel(format!("tuta-own-qr-code-{}-0", a.id));
    assert!(
        cx.debug_bounds(sel(format!("tuta-copy-fingerprint-{}-0", a.id)))
            .is_some()
    );
    act(
        &view,
        Action::TutaSecurity(TutaSecurityAction::ToggleOwnQr(
            a.id.clone(),
            r#"{"mailAddress":"team@tuta.com","fingerprint":"ab"}"#.into(),
        )),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds(team_qr).is_some());
    assert!(cx.debug_bounds(qr).is_none(), "one code at a time");
    // A code that isn't one of the account's keys isn't drawn.
    act(
        &view,
        Action::TutaSecurity(TutaSecurityAction::ToggleOwnQr(
            a.id.clone(),
            "something else".into(),
        )),
        cx,
    );
    view.read_with(cx, |this, _| {
        assert!(this.tuta_security.panels[&a.id].own_qr.is_none())
    });

    // An account from before identity keys: one to make.
    view.update(cx, |this, _| {
        let p = this.tuta_security.panels.get_mut(&a.id).unwrap();
        p.own_key = Some(Ok(None));
    });
    frame(cx);
    assert!(
        cx.debug_bounds(sel(format!("tuta-make-own-key-{}", a.id)))
            .is_some()
    );
}

/// A Tuta message whose sender TutaCrypt couldn't prove is warned of; one
/// it proved, or another account's, isn't.
#[gpui::test]
fn unproven_senders_are_warned_of(cx: &mut gpui::TestAppContext) {
    let store = store();
    let a = tuta_account(&store);
    let mut imap = Account::new(Provider::Imap);
    imap.email = "ana@example.org".into();
    store.save_account(&imap).unwrap();
    let (view, cx) = open(store, cx);
    let mail = |account: &Account, auth| {
        let mut m = Mail {
            id: format!("{}:tuta:L/E", account.id),
            account: account.id.as_str().into(),
            from: "Bo <bo@tuta.com>".into(),
            ..Default::default()
        };
        m.set_encryption_auth(auth);
        m
    };
    let shown = |m: Mail, cx: &mut VisualTestContext| {
        view.update(cx, |this, cx| this.tuta_auth_banner(&m, cx).is_some())
    };
    assert!(shown(mail(&a, Some(EncryptionAuth::Failed)), cx));
    assert!(shown(mail(&a, Some(EncryptionAuth::Downgraded)), cx));
    assert!(!shown(mail(&a, Some(EncryptionAuth::Verified)), cx));
    assert!(!shown(mail(&a, Some(EncryptionAuth::VerifiedByYou)), cx));
    assert!(!shown(mail(&a, Some(EncryptionAuth::NotProven)), cx));
    assert!(!shown(mail(&a, None), cx));
    assert!(!shown(mail(&imap, Some(EncryptionAuth::Failed)), cx));
}

#[test]
fn key_codes_checked_say_what_they_found() {
    let (text, error) = scanned_notice(&Scanned::Verified("bo@tuta.com".into()));
    assert!(text.contains("bo@tuta.com") && !error);
    assert!(scanned_notice(&Scanned::Malformed).1);
    assert!(scanned_notice(&Scanned::NoKey("bo@tuta.com".into())).1);
    let (text, error) = scanned_notice(&Scanned::Mismatch("bo@tuta.com".into()));
    assert!(text.contains("bo@tuta.com") && error);
}

/// Two-step sign-in offers a security key (and what else this system can
/// use for Tuta's site); a key that asked for its PIN gets a PIN field;
/// while a key is waited for, it says so with Cancel, which stops the wait.
#[gpui::test]
fn security_keys_are_offered_and_waited_for(cx: &mut gpui::TestAppContext) {
    let store = store();
    let a = tuta_account(&store);
    let (view, cx) = open(store, cx);
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Account(a.id.clone())), cx);
    with_security(&view, &a, security(true), cx);
    let offered = KeyMethod::offered_for_site().len();
    assert!(offered > 0);
    for i in 0..offered {
        assert!(
            cx.debug_bounds(sel(format!("tuta-add-key-{i}-{}", a.id)))
                .is_some()
        );
    }
    assert!(
        cx.debug_bounds(sel(format!("tuta-key-pin-{}", a.id)))
            .is_none()
    );

    // Without the password, nothing is asked of a key.
    act(
        &view,
        Action::TutaSecurity(TutaSecurityAction::AddSecurityKey(
            a.id.clone(),
            KeyMethod::SecurityKey,
        )),
        cx,
    );
    view.read_with(cx, |this, _| {
        assert!(this.tuta_security.adding_key.is_none())
    });

    view.update(cx, |this, _| {
        this.tuta_security.needs_pin = Some(a.id.clone())
    });
    frame(cx);
    assert!(
        cx.debug_bounds(sel(format!("tuta-key-pin-{}", a.id)))
            .is_some()
    );

    let cancel = Arc::new(AtomicBool::new(false));
    view.update(cx, |this, _| {
        this.tuta_security.adding_key = Some(AddingKey {
            account: a.id.clone(),
            prompt: Default::default(),
            shown: KeyPrompt::Touch,
            cancel: cancel.clone(),
        });
    });
    frame(cx);
    assert!(
        cx.debug_bounds(sel(format!("tuta-adding-key-{}", a.id)))
            .is_some()
    );
    assert!(
        cx.debug_bounds(sel(format!("tuta-add-key-0-{}", a.id)))
            .is_none()
    );
    act(
        &view,
        Action::TutaSecurity(TutaSecurityAction::CancelSecurityKey),
        cx,
    );
    assert!(cancel.load(Ordering::Relaxed));
}
