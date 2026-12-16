use super::*;
use protected_email_bridge::api::types::address_type;

#[test]
fn encryption_is_changed_only_where_proton_lets_it() {
    let byoe = protected_email_bridge::mobile::core::ADDRESS_FLAG_BYOE;
    // Proton's own and premium addresses: always encrypted.
    assert_eq!(
        encryption_toggle(address_type::ORIGINAL, 0, true, true),
        None
    );
    assert_eq!(
        encryption_toggle(address_type::PREMIUM, 0, true, true),
        None
    );
    // A custom domain whose mail reaches Proton: always encrypted.
    assert_eq!(encryption_toggle(address_type::CUSTOM, 0, true, true), None);
    // Its mail elsewhere: may be turned off on a paid plan, back on always.
    assert_eq!(
        encryption_toggle(address_type::CUSTOM, 0, false, true),
        Some(true)
    );
    assert_eq!(
        encryption_toggle(address_type::CUSTOM, 0, false, false),
        None
    );
    assert_eq!(
        encryption_toggle(address_type::CUSTOM, FLAG_DISABLE_E2EE, false, false),
        Some(false)
    );
    // An address elsewhere that signs in to Proton: off on a paid plan,
    // not when brought with its mail; never back on.
    assert_eq!(
        encryption_toggle(address_type::EXTERNAL, 0, false, true),
        Some(true)
    );
    assert_eq!(
        encryption_toggle(address_type::EXTERNAL, byoe, false, true),
        None
    );
    assert_eq!(
        encryption_toggle(address_type::EXTERNAL, FLAG_DISABLE_E2EE, false, true),
        None
    );
    // An alias that was turned off somehow: back on.
    assert_eq!(
        encryption_toggle(address_type::ALIAS, FLAG_DISABLE_E2EE, true, false),
        Some(false)
    );
}

#[test]
fn the_sign_in_log_reads_protons_entries() {
    let logs: Vec<security::AuthLog> = serde_json::from_value(serde_json::json!([
        {"Time": 1700000000, "Event": 1, "IP": " 192.0.2.1 ", "Location": "Zurich",
         "Device": "Linux", "AppVersion": "web-mail@5", "Protection": 5,
         "ProtectionDesc": "Sentinel: safe"},
        {"Time": 1700000100, "Event": 0, "IP": "", "Device": "Android"},
        {"Time": 1700000200, "Event": 999}
    ]))
    .unwrap();
    let shown: Vec<SignInEvent> = logs.iter().map(event_of).collect();
    assert_eq!(shown[0].what, security::auth_event_name(1));
    assert!(!shown[0].failed);
    assert_eq!(shown[0].ip, "192.0.2.1");
    assert_eq!(shown[0].location, "Zurich");
    assert_eq!(shown[0].protection, "Sentinel: safe");
    assert!(shown[1].failed && shown[1].location.is_empty());
    assert_eq!(
        shown[2].what, "Account event",
        "unknown codes said generically"
    );
}

#[test]
fn sessions_name_their_app_and_this_one() {
    let s: protected_email_bridge::api::types::SessionInfo =
        serde_json::from_value(serde_json::json!({
            "UID": "u1", "CreateTime": 5, "ClientID": "android-mail", "Revocable": 1,
            "LocalizedClientName": ""
        }))
        .unwrap();
    let shown = session_of(&s, "u1");
    assert_eq!(shown.client, "android-mail");
    assert!(shown.current && shown.revocable);
    assert!(!session_of(&s, "u2").current);
}

#[test]
fn keys_show_their_flags() {
    let raw: Key = serde_json::from_value(serde_json::json!({
        "ID": "k1", "PrivateKey": "", "Primary": 1, "Active": 1,
        "Flags": key_flags::NOT_OBSOLETE | key_flags::NO_ENCRYPT,
        "Fingerprint": "abcd"
    }))
    .unwrap();
    let shown = key_shown(&raw, None);
    assert_eq!(shown.fingerprint, "ABCD");
    assert!(shown.primary && shown.active && shown.compromised && !shown.obsolete);
    assert!(!shown.encrypts);
}

#[test]
fn a_change_says_what_it_wanted() {
    let refusal = || {
        ProtonError::Api(protected_email_bridge::error::ApiError {
            status: 403,
            code: 9101,
            message: "scope".into(),
            details: None,
        })
    };
    let prompt = Prompt::new(Reauth::default());
    assert_eq!(
        refused(&prompt, refusal()).to_string(),
        t!("sync-proton-security-needs-password")
    );
    let prompt = Prompt::new(Reauth {
        password: Zeroizing::new("secret".into()),
        code: String::new(),
    });
    prompt.wrong.store(true, Ordering::Release);
    assert_eq!(
        refused(&prompt, refusal()).to_string(),
        t!("sync-proton-security-wrong-password")
    );
    let prompt = Prompt::new(Reauth::default());
    prompt.no_code.store(true, Ordering::Release);
    assert_eq!(
        refused(&prompt, refusal()).to_string(),
        t!("sync-proton-security-needs-code")
    );
}

#[test]
fn the_prompt_gives_the_password_once_and_the_code_where_asked() {
    let prompt = Prompt::new(Reauth {
        password: Zeroizing::new("secret".into()),
        code: "123 456".into(),
    });
    let rt = super::super::runtime();
    let first = rt.block_on(prompt.password(Scope::Password, false));
    assert_eq!(first.as_deref().map(|p| p.as_slice()), Some(&b"secret"[..]));
    assert!(
        rt.block_on(prompt.password(Scope::Password, true))
            .is_none()
    );
    assert!(prompt.wrong.load(Ordering::Acquire));
    let info: TwoFactorInfo = serde_json::from_value(serde_json::json!({"Enabled": 1})).unwrap();
    let code = rt.block_on(prompt.second_factor(info)).unwrap();
    assert_eq!(code.totp.as_deref(), Some("123456"));
    let fido_only: TwoFactorInfo =
        serde_json::from_value(serde_json::json!({"Enabled": 2})).unwrap();
    assert!(rt.block_on(prompt.second_factor(fido_only)).is_none());
    assert!(format!("{:?}", prompt.reauth).find("secret").is_none());
}

#[test]
fn only_an_active_v6_key_counts_as_post_quantum() {
    let key = |version, active| KeyShown {
        id: "k".into(),
        fingerprint: String::new(),
        version,
        primary: true,
        active,
        compromised: false,
        obsolete: false,
        encrypts: true,
    };
    let address = |keys| AddressKeys {
        id: "a".into(),
        email: "a@proton.me".into(),
        keys,
    };
    let keys = [
        address(vec![key(4, true), key(6, true)]),
        address(vec![key(4, true), key(6, false)]),
        address(vec![key(4, true)]),
    ];
    assert_eq!(without_v6(&keys), 2);
    assert_eq!(without_v6(&[]), 0);
}
