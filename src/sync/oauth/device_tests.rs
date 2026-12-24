use super::super::test_server::{json, serve};
use super::*;
use std::prelude::v1::test;
use std::sync::atomic::AtomicUsize;

fn public(id: &str) -> TokenClient<'_> {
    TokenClient {
        id,
        secret: "",
        auth: ClientAuth::Basic,
        issuer: "",
        keys: &mtls::UNKNOWN,
        dpop: None,
    }
}

/// §3.1-3.5: the code to show, then the tokens once the person allowed it
/// on the other device, asked for no faster than the server says.
#[test]
fn the_code_is_shown_and_the_tokens_come_once_allowed() {
    let polls = Arc::new(AtomicUsize::new(0));
    let counted = polls.clone();
    let (origin, server) = serve(3, move |r| {
        let form = r.form();
        if r.path == "/device" {
            assert_eq!(form["client_id"], "app");
            assert_eq!(form["scope"], "mail offline_access");
            assert_eq!(form["resource"], "https://mail.example.com");
            return json(
                200,
                serde_json::json!({
                    "device_code": "dc-1",
                    "user_code": "WDJB-MJHT",
                    "verification_uri": "https://id.example/device",
                    "verification_uri_complete": "https://id.example/device?user_code=WDJB-MJHT",
                    "expires_in": 600,
                    "interval": 1,
                }),
            );
        }
        assert_eq!(form["grant_type"], GRANT_TYPE);
        assert_eq!(form["device_code"], "dc-1");
        assert_eq!(form["resource"], "https://mail.example.com");
        assert_eq!(form["client_id"], "app");
        if counted.fetch_add(1, Ordering::SeqCst) == 0 {
            json(400, serde_json::json!({ "error": "authorization_pending" }))
        } else {
            json(
                200,
                serde_json::json!({ "access_token": "at", "refresh_token": "rt", "token_type": "Bearer" }),
            )
        }
    });
    let pending = start(
        &format!("{origin}/device"),
        &public("app"),
        "mail offline_access",
        "https://mail.example.com",
        None,
    )
    .unwrap();
    assert_eq!(pending.prompt.user_code, "WDJB-MJHT");
    assert_eq!(pending.prompt.verification_uri, "https://id.example/device");
    assert_eq!(
        pending.prompt.verification_uri_complete.as_deref(),
        Some("https://id.example/device?user_code=WDJB-MJHT")
    );
    assert_eq!(pending.interval, Duration::from_secs(1));
    let began = Instant::now();
    let (secret, _) = wait(
        &pending,
        &format!("{origin}/token"),
        "https://mail.example.com",
        &public("app"),
        &AtomicBool::new(false),
    )
    .unwrap();
    assert!(
        began.elapsed() >= Duration::from_secs(2),
        "one interval a poll"
    );
    assert_eq!(secret.access_token, "at");
    assert_eq!(secret.refresh_token, "rt");
    assert_eq!(polls.load(Ordering::SeqCst), 2);
    server.join().unwrap();
}

/// What a server wanted of the sign-in (RFC 9470) goes with the request
/// for a code.
#[test]
fn a_step_up_is_asked_for_on_the_other_device_too() {
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert(
        reqwest::header::WWW_AUTHENTICATE,
        r#"Bearer error="insufficient_user_authentication", acr_values="gold", max_age="60""#
            .parse()
            .unwrap(),
    );
    let holder = step_up::Holder::dav("device-test");
    step_up::used("device-token", holder.clone());
    step_up::refused("device-token", &headers).unwrap();
    let wanted = step_up::wanted(&holder);
    let (origin, server) = serve(1, |r| {
        let form = r.form();
        assert_eq!(form["acr_values"], "gold");
        assert_eq!(form["max_age"], "60");
        assert!(!form.contains_key("resource"));
        json(400, serde_json::json!({ "error": "invalid_request" }))
    });
    let asked = start(
        &format!("{origin}/device"),
        &public("app"),
        "mail",
        "",
        wanted.as_ref(),
    );
    assert!(asked.is_err());
    server.join().unwrap();
}

#[test]
fn declining_or_cancelling_ends_the_wait() {
    let (origin, server) = serve(1, |_| {
        json(400, serde_json::json!({ "error": "access_denied" }))
    });
    let pending = Pending {
        device_code: zeroize::Zeroizing::new("dc".into()),
        prompt: Prompt {
            user_code: "C".into(),
            verification_uri: "https://id.example/d".into(),
            verification_uri_complete: None,
            expires_at: 0,
        },
        interval: Duration::from_secs(1),
        deadline: Instant::now() + Duration::from_secs(60),
    };
    let declined = wait(
        &pending,
        &format!("{origin}/token"),
        "",
        &public("app"),
        &AtomicBool::new(false),
    )
    .unwrap_err();
    assert!(format!("{declined:#}").contains(t!("sync-oauth-sign-in-was-cancelled")));
    server.join().unwrap();
    // Cancelled before the next poll: nothing more is asked.
    let cancelled = wait(
        &pending,
        "http://127.0.0.1:9/token",
        "",
        &public("app"),
        &AtomicBool::new(true),
    );
    assert!(cancelled.is_err());
}

/// A code without a place to enter it, or a place that isn't a web
/// address, isn't shown.
#[test]
fn answers_without_a_usable_code_are_refused() {
    for answer in [
        serde_json::json!({ "device_code": "d", "user_code": "U" }),
        serde_json::json!({ "device_code": "d", "user_code": "U", "verification_uri": "javascript:alert(1)" }),
        serde_json::json!({ "device_code": "", "user_code": "U", "verification_uri": "https://id.example/d" }),
        serde_json::json!({ "device_code": "d", "user_code": "U\u{7}", "verification_uri": "https://id.example/d" }),
    ] {
        let (origin, server) = serve(1, move |_| json(200, answer.clone()));
        assert!(start(&format!("{origin}/device"), &public("app"), "", "", None).is_err());
        server.join().unwrap();
    }
}

/// Microsoft's accounts and those whose servers' metadata may say so are
/// offered it; Google's and service accounts aren't.
#[test]
fn which_accounts_are_offered_it() {
    let mut outlook = Account::new(Provider::Outlook);
    outlook.oauth = true;
    outlook.client_id = "app".into();
    assert!(offered(&outlook));
    let mut gmail = Account::new(Provider::Gmail);
    gmail.oauth = true;
    gmail.client_id = "app".into();
    assert!(!offered(&gmail));
    let mut jmap = Account::new(Provider::Jmap);
    jmap.oauth = true;
    assert!(offered(&jmap));
    let mut password = Account::new(Provider::Jmap);
    password.oauth = false;
    assert!(!offered(&password));
}
