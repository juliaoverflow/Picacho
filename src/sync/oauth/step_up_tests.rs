//! Step-up authentication (RFC 9470): what's read from challenges, and
//! sign-ins against loopback servers that want more than the last one.
use super::super::test_server::{Reply, Request, json, serve};
use super::super::*;
use super::*;
use crate::manage::composing::{CloudKind, CloudStorage};
use crate::manage::outgoing::AccountCloud;
use std::collections::HashMap;
use std::prelude::v1::test;

fn headers(values: &[&str]) -> HeaderMap {
    let mut out = HeaderMap::new();
    for v in values {
        out.append(WWW_AUTHENTICATE, v.parse().unwrap());
    }
    out
}

fn read(values: &[&str]) -> Option<Vec<(&'static str, String)>> {
    let wanted = Requirements::read(&headers(values))?;
    Some(wanted.params().map(|(k, v)| (k, v.to_owned())).collect())
}

fn is_access(e: &anyhow::Error) -> bool {
    needs_sign_in(e) && e.downcast_ref::<AccessFailure>() == Some(&AccessFailure::Authentication)
}

fn asks_again(e: &anyhow::Error) -> bool {
    is_access(e) && e.to_string() == t!("sync-oauth-step-up-sign-in-again")
}

fn gave_up(e: &anyhow::Error) -> bool {
    is_access(e) && e.to_string() == t!("sync-oauth-step-up-still-refused")
}

#[test]
fn challenges_are_read_from_bearer_and_dpop() {
    // §3's two examples.
    assert_eq!(
        read(&[
            r#"Bearer error="insufficient_user_authentication", error_description="A different authentication level is required", acr_values="myACR""#
        ]),
        Some(vec![("acr_values", "myACR".into())])
    );
    assert_eq!(
        read(&[
            r#"Bearer error="insufficient_user_authentication", error_description="More recent authentication is required", max_age="5""#
        ]),
        Some(vec![("max_age", "5".into())])
    );
    // Both, max_age as a token, beside other schemes' challenges.
    assert_eq!(
        read(&[
            r#"Basic realm="a, b""#,
            r#"Digest nonce="n", DPoP algs="ES256", error="insufficient_user_authentication", max_age=0, acr_values="urn:x:gold silver", Basic realm="c""#,
        ]),
        Some(vec![
            ("acr_values", "urn:x:gold silver".into()),
            ("max_age", "0".into())
        ])
    );
    // Neither: signing in again is all there is to do.
    assert_eq!(
        read(&[r#"Bearer error="insufficient_user_authentication""#]),
        Some(Vec::new())
    );
    for other in [
        r#"Bearer error="invalid_token", acr_values="gold", max_age="5""#,
        r#"Bearer realm="insufficient_user_authentication""#,
        r#"Basic error="insufficient_user_authentication", acr_values="gold""#,
        r#"DPoP error="use_dpop_nonce""#,
        "Bearer",
        "",
    ] {
        assert_eq!(read(&[other]), None, "{other}");
    }
}

#[test]
fn malformed_and_oversized_values_are_left_out() {
    let challenge = |rest: &str| {
        read(&[&format!(
            r#"Bearer error="insufficient_user_authentication", {rest}"#
        )])
    };
    let long_digits = format!(r#"max_age="{}""#, "9".repeat(400));
    for bad in [
        r#"max_age="-1""#,
        r#"max_age="+5""#,
        r#"max_age="5.0""#,
        r#"max_age="5s""#,
        r#"max_age="""#,
        r#"max_age=" 5""#,
        r#"max_age="4294967296""#,
        &long_digits,
        // Given twice: neither is guessed at.
        r#"max_age="5", max_age="9""#,
        r#"acr_values="a", ACR_VALUES="b""#,
        r#"acr_values="""#,
        r#"acr_values="a\"b""#,
        "acr_values=\"a\tb\"",
        r#"acr_values="a\\b""#,
    ] {
        assert_eq!(challenge(bad), Some(Vec::new()), "{bad}");
    }
    // Written one way, however the server wrote it.
    assert_eq!(
        challenge(r#"max_age="0005""#),
        Some(vec![("max_age", "5".into())])
    );
    // Any one of the values will do (§3), so the usable ones are kept, in
    // order, up to a bound.
    let long = "x".repeat(MAX_ACR_LEN + 1);
    assert_eq!(
        challenge(&format!(r#"acr_values="a  {long} b""#)),
        Some(vec![("acr_values", "a b".into())])
    );
    let many: Vec<String> = (0..50).map(|i| format!("v{i}")).collect();
    assert_eq!(
        challenge(&format!(r#"acr_values="{}""#, many.join(" "))),
        Some(vec![("acr_values", many[..MAX_ACR_VALUES].join(" "))])
    );
    // An `&` or `#` stays inside its value in the address.
    let wanted = Requirements::read(&headers(&[
        r#"Bearer error="insufficient_user_authentication", acr_values="a&scope=all#x""#,
    ]))
    .unwrap();
    let mut url = url::Url::parse("https://id.example/a").unwrap();
    url.query_pairs_mut().extend_pairs(wanted.params());
    let sent: Vec<_> = url.query_pairs().into_owned().collect();
    assert_eq!(sent, [("acr_values".into(), "a&scope=all#x".into())]);
    // Not UTF-8, unterminated, or far too long.
    let mut odd = HeaderMap::new();
    odd.append(
        WWW_AUTHENTICATE,
        reqwest::header::HeaderValue::from_bytes(b"Bearer error=\"\xff\"").unwrap(),
    );
    assert!(Requirements::read(&odd).is_none());
    assert_eq!(read(&[r#"Bearer error="insufficient_user_auth"#]), None);
    assert_eq!(
        read(&[&format!(
            r#"Bearer error="insufficient_user_authentication", x="{}""#,
            "y".repeat(9000)
        )]),
        None
    );
}

fn holder(name: &str) -> Holder {
    Holder(format!("test {name}"))
}

fn step_up(rest: &str) -> HeaderMap {
    headers(&[&format!(
        r#"Bearer error="insufficient_user_authentication"{rest}"#
    )])
}

#[test]
fn a_sign_in_still_refused_isnt_asked_for_again() {
    let gold = step_up(r#", acr_values="gold""#);
    let mine = holder("loop");
    used("loop-1", mine.clone());
    assert!(asks_again(&refused("loop-1", &gold).unwrap()));
    let asked = wanted(&mine);
    assert!(asked.is_some());

    // Signed in asking for it: nothing is wanted, until refused again.
    signed_in("loop-2", mine.clone(), asked.clone());
    assert_eq!(wanted(&mine), None);
    assert!(gave_up(&refused("loop-2", &gold).unwrap()));
    // Renewed, it's the same sign-in.
    renewed("loop-2", "loop-3");
    used("loop-3", mine.clone());
    assert!(gave_up(&refused("loop-3", &gold).unwrap()));
    // A person who tries anyway asks for it again.
    assert_eq!(wanted(&mine), asked);
    // Something else is wanted: that's worth asking for.
    let silver = step_up(r#", acr_values="silver""#);
    assert!(asks_again(&refused("loop-3", &silver).unwrap()));
    // Another refusal is none of this.
    assert!(refused("loop-3", &headers(&[r#"Bearer error="invalid_token""#])).is_none());
}

#[test]
fn a_recent_enough_sign_in_can_grow_too_old_again() {
    let age = |seconds: u32| Requirements {
        max_age: Some((seconds, seconds.to_string())),
        ..Default::default()
    };
    let gold = Requirements {
        acr_values: "gold".into(),
        ..Default::default()
    };
    let secs = Duration::from_secs;
    assert!(age(300).cover(&age(300), secs(10)));
    assert!(!age(300).cover(&age(300), secs(301)));
    assert!(age(60).cover(&age(300), secs(10)));
    assert!(!age(300).cover(&age(60), secs(10)));
    // Not even the first requests can meet it.
    assert!(age(0).cover(&age(0), secs(2)));
    assert!(!gold.cover(&age(300), secs(0)));
    assert!(!age(300).cover(&gold, secs(0)));
    assert!(gold.cover(&gold, secs(1_000_000)));
    assert!(gold.cover(&Requirements::default(), secs(1)));
}

#[test]
fn tokens_are_told_apart_and_few_are_remembered() {
    let gold = step_up(r#", acr_values="gold""#);
    // A token nobody signed in for here: said, but nothing to note.
    assert!(asks_again(&refused("unknown", &gold).unwrap()));
    let (ana, bo) = (holder("ana"), holder("bo"));
    used("ana-1", ana.clone());
    used("bo-1", bo.clone());
    refused("ana-1", &gold).unwrap();
    assert!(wanted(&ana).is_some());
    assert_eq!(wanted(&bo), None);

    let mut list = Vec::new();
    for i in 0..MAX_KNOWN + 5 {
        keep(&mut list, i);
    }
    assert_eq!((list.len(), list[0]), (MAX_KNOWN, 5));

    let account = |email: &str| Account {
        email: email.into(),
        incoming_host: "jmap.example".into(),
        ..Account::new(Provider::Jmap)
    };
    // The account's id isn't part of it: an account being added has a new
    // one each time.
    assert_eq!(
        Holder::account(&account("Ana@example.com")),
        Holder::account(&account("ana@example.com"))
    );
    assert_ne!(
        Holder::account(&account("ana@example.com")),
        Holder::account(&account("bo@example.com"))
    );
}

/// §5: an authorization server that can't do it says so; the next sign-in
/// is an ordinary one.
#[test]
fn a_sign_in_service_that_cant_step_up_says_so() {
    let mine = holder("unmet");
    used("unmet-1", mine.clone());
    refused("unmet-1", &step_up(r#", acr_values="gold""#)).unwrap();
    // Closing the browser doesn't lose what's wanted.
    let closed = answered(&mine, Err(anyhow::anyhow!("closed")));
    assert!(closed.is_err() && wanted(&mine).is_some());
    let browser = Browser::new("127.0.0.1", "/").unwrap();
    let callback = url::Url::parse(&format!(
        "http://127.0.0.1/?state={}&error=unmet_authentication_requirements",
        browser.state
    ))
    .unwrap();
    let e = answered(&mine, browser.answer(&callback).unwrap()).unwrap_err();
    assert_eq!(e.to_string(), t!("sync-oauth-step-up-unmet"));
    assert_eq!(wanted(&mine), None);
}

fn tls() -> crate::sync::trust::Tls {
    crate::sync::trust::Tls::new(native_tls::TlsConnector::new().unwrap())
}

fn challenge(value: &str) -> Reply {
    Reply {
        status: 401,
        headers: vec![(
            "WWW-Authenticate",
            format!(r#"Bearer error="insufficient_user_authentication", {value}"#),
        )],
        body: String::new(),
    }
}

/// Every client that sends an account's token over HTTP says what's wanted.
#[test]
fn each_client_reports_the_challenge() {
    let gold = r#"acr_values="gold""#;
    let one = || serve(1, move |_| challenge(gold));
    let check = |token: &str, e: anyhow::Error| {
        assert!(asks_again(&e), "{token}: {e:#}");
        assert!(wanted(&holder(token)).is_some(), "{token}");
    };

    let (origin, server) = one();
    used("c-jmap", holder("c-jmap"));
    let refused = crate::sync::jmap::Session::open_token(
        &format!("{origin}/.well-known/jmap"),
        "c-jmap",
        None,
        "",
        tls(),
    );
    check("c-jmap", refused.err().unwrap());
    server.join().unwrap();

    let (origin, server) = one();
    used("c-rest", holder("c-rest"));
    let connector = native_tls::TlsConnector::new().unwrap();
    let rest = crate::sync::rest::Rest::new(&origin, "c-rest", "Test", connector).unwrap();
    check("c-rest", rest.get("/x").unwrap_err());
    server.join().unwrap();

    for (token, kind) in [
        ("c-drive", CloudKind::GoogleDrive),
        ("c-onedrive", CloudKind::OneDrive),
    ] {
        let (origin, server) = one();
        used(token, holder(token));
        let storage = CloudStorage {
            kind,
            ..Default::default()
        };
        let connector = native_tls::TlsConnector::new().unwrap();
        let cloud = AccountCloud::new(&storage, token, &origin, connector).unwrap();
        check(token, cloud.check().unwrap_err());
        server.join().unwrap();
    }

    let (origin, server) = one();
    used("c-dav", holder("c-dav"));
    let dav = crate::sync::dav::Client::with_token("ana", "c-dav", tls()).unwrap();
    let url = url::Url::parse(&format!("{origin}/dav/")).unwrap();
    check("c-dav", dav.compliance(&url).unwrap_err());
    // One request: a refused sign-in isn't retried.
    assert_eq!(server.join().unwrap().len(), 1);

    let (origin, server) = one();
    used("c-ews", holder("c-ews"));
    let ews = crate::sync::ews::Session::open(
        &format!("{origin}/EWS/Exchange.asmx"),
        "ana@example.com",
        crate::sync::ews::Auth::Bearer("c-ews".into()),
        tls(),
    )
    .unwrap();
    check("c-ews", ews.folders().err().unwrap());
    server.join().unwrap();

    let (origin, server) = one();
    used("c-socket", holder("c-socket"));
    let at = origin.strip_prefix("http://").unwrap();
    let stream = std::net::TcpStream::connect(at).unwrap();
    let refused = crate::sync::websocket::handshake(stream, at, "/ws", "jmap", "Bearer c-socket");
    check("c-socket", refused.err().unwrap());
    server.join().unwrap();
}

/// What was pushed (RFC 9126), for the test's browser to answer.
static PUSHED: Mutex<Option<serde_json::Value>> = Mutex::new(None);

fn claims(jws: &str) -> serde_json::Value {
    let part = jws.split('.').nth(1).unwrap();
    serde_json::from_slice(&URL_SAFE_NO_PAD.decode(part).unwrap()).unwrap()
}

fn allow(url: url::Url) {
    let query: HashMap<String, String> = url.query_pairs().into_owned().collect();
    assert!(!query.contains_key("acr_values") && query.contains_key("request_uri"));
    let pushed = PUSHED.lock().unwrap().clone().unwrap();
    let mut back = url::Url::parse(pushed["redirect_uri"].as_str().unwrap()).unwrap();
    back.query_pairs_mut()
        .append_pair("state", pushed["state"].as_str().unwrap())
        .append_pair("code", "c1");
    let _ = reqwest::blocking::get(back.as_str());
}

/// §2's whole flow, with an organization's sign-in that takes signed,
/// pushed requests (RFC 9101, RFC 9126): refused, signed in again asking
/// for what the server wants, and still refused without another round.
#[test]
fn signing_in_again_asks_for_what_the_server_wants() {
    let origin: Arc<Mutex<String>> = Arc::default();
    let named = origin.clone();
    let issued = std::sync::atomic::AtomicUsize::new(0);
    let respond = move |r: &Request| {
        let o = named.lock().unwrap().clone();
        match r.path.as_str() {
            "/.well-known/openid-configuration" => json(
                200,
                serde_json::json!({
                    "issuer": o,
                    "authorization_endpoint": format!("{o}/authorize"),
                    "token_endpoint": format!("{o}/token"),
                    "pushed_authorization_request_endpoint": format!("{o}/par"),
                    "require_pushed_authorization_requests": true,
                    "request_object_signing_alg_values_supported": ["RS256"],
                }),
            ),
            "/par" => {
                let form = r.form();
                assert!(
                    !form.contains_key("acr_values"),
                    "only in the signed request"
                );
                *PUSHED.lock().unwrap() = Some(claims(&form["request"]));
                json(
                    201,
                    serde_json::json!({ "request_uri": "urn:x:1", "expires_in": 60 }),
                )
            }
            "/token" => {
                let n = issued.fetch_add(1, Ordering::SeqCst);
                json(
                    200,
                    serde_json::json!({ "access_token": format!("flow-{n}"), "token_type": "Bearer", "refresh_token": "rt" }),
                )
            }
            _ => challenge(r#"acr_values="urn:x:mfa pwd", max_age="600""#),
        }
    };
    let (base, server) = serve(7, respond);
    *origin.lock().unwrap() = base.clone();

    let mut account = Account::new(Provider::Imap);
    account.oauth = true;
    account.email = "ana@step-up.example".into();
    account.client_id = "picacho".into();
    account.client_secret = String::from_utf8(
        openssl::rsa::Rsa::generate(2048)
            .unwrap()
            .private_key_to_pem()
            .unwrap(),
    )
    .unwrap();
    account.sso = Some(crate::manage::model::Sso {
        issuer: base.clone(),
        scope: String::new(),
    });
    let sign_in = || {
        let _turn = dav::BROWSER_TURN.lock().unwrap_or_else(|e| e.into_inner());
        *TEST_BROWSER.lock().unwrap() = Some(allow);
        let grant = authorize_with(&account, &[], Arc::new(AtomicBool::new(false)));
        *TEST_BROWSER.lock().unwrap() = None;
        let (secret, _) = redeem(&account, &grant.unwrap()).unwrap();
        (secret, PUSHED.lock().unwrap().take().unwrap())
    };
    let ask = |token: &str| {
        let connector = native_tls::TlsConnector::new().unwrap();
        crate::sync::rest::Rest::new(&base, token, "Test", connector)
            .unwrap()
            .get("/mail")
            .unwrap_err()
    };

    let (first, pushed) = sign_in();
    assert!(pushed.get("acr_values").is_none() && pushed.get("max_age").is_none());
    assert!(asks_again(&ask(&first.access_token)));
    let (second, pushed) = sign_in();
    assert_ne!(first.access_token, second.access_token);
    assert_eq!(pushed["acr_values"], "urn:x:mfa pwd");
    assert_eq!(pushed["max_age"], serde_json::json!(600));
    // Two refusals, and the server was asked once for each: no loop.
    assert!(gave_up(&ask(&second.access_token)));
    let paths: Vec<String> = server.join().unwrap().into_iter().map(|r| r.path).collect();
    assert_eq!(
        paths,
        [
            "/.well-known/openid-configuration",
            "/par",
            "/token",
            "/mail",
            "/par",
            "/token",
            "/mail"
        ]
    );
}

fn allow_stepped_up(url: url::Url) {
    let query: HashMap<String, String> = url.query_pairs().into_owned().collect();
    let right = query.get("max_age").map(String::as_str) == Some("300")
        && !query.contains_key("acr_values");
    let mut back = url::Url::parse(&query["redirect_uri"]).unwrap();
    back.query_pairs_mut()
        .append_pair("state", &query["state"])
        .append_pair(if right { "code" } else { "error" }, "c1");
    let _ = reqwest::blocking::get(back.as_str());
}

/// A CalDAV server whose tokens are exchanged for an account's (RFC 8693)
/// and that wants a more recent sign-in: another exchange would stand for
/// the same one, so the browser opens.
#[test]
fn a_dav_server_wanting_more_isnt_given_an_exchanged_token() {
    let origin: Arc<Mutex<String>> = Arc::default();
    let named = origin.clone();
    let (base, server) = serve(8, move |r| {
        let o = named.lock().unwrap().clone();
        match (r.method.as_str(), r.path.as_str()) {
            ("PROPFIND", _) => Reply {
                status: 401,
                headers: vec![(
                    "WWW-Authenticate",
                    format!(r#"Bearer resource_metadata="{o}/meta""#),
                )],
                body: String::new(),
            },
            (_, "/meta") => json(
                200,
                serde_json::json!({ "resource": o, "authorization_servers": [format!("{o}/as")] }),
            ),
            (_, "/as/.well-known/openid-configuration") => json(
                200,
                serde_json::json!({
                    "issuer": format!("{o}/as"),
                    "authorization_endpoint": format!("{o}/as/authorize"),
                    "token_endpoint": format!("{o}/as/token"),
                    "grant_types_supported": [token_exchange::GRANT_TYPE],
                }),
            ),
            (_, "/as/token") if r.form()["grant_type"] == token_exchange::GRANT_TYPE => json(
                200,
                serde_json::json!({
                    "access_token": "dav-exchanged", "token_type": "Bearer",
                    "issued_token_type": "urn:ietf:params:oauth:token-type:access_token",
                }),
            ),
            (_, "/as/token") => json(
                200,
                serde_json::json!({ "access_token": "dav-browser", "token_type": "Bearer" }),
            ),
            _ => challenge(r#"max_age="300""#),
        }
    });
    *origin.lock().unwrap() = base.clone();
    let subjects = |_: &str| {
        vec![token_exchange::Subject {
            account: "a".into(),
            access_token: "mail".into(),
            client_id: "picacho".into(),
            client_secret: String::new(),
            issuer: String::new(),
        }]
    };
    let sign_in = || {
        let cancel = Arc::new(AtomicBool::new(false));
        dav::sign_in(&base, "caldav", tls(), "app", "ana", &subjects, cancel)
    };
    let url = url::Url::parse(&base).unwrap();
    let refused = |token: &str| {
        crate::sync::dav::Client::with_token("ana", token, tls())
            .unwrap()
            .compliance(&url)
            .unwrap_err()
    };
    let tokens = sign_in().unwrap();
    assert_eq!(tokens.access_token, "dav-exchanged");
    assert!(asks_again(&refused(&tokens.access_token)));

    let _turn = dav::BROWSER_TURN.lock().unwrap_or_else(|e| e.into_inner());
    *TEST_BROWSER.lock().unwrap() = Some(allow_stepped_up);
    let tokens = sign_in();
    *TEST_BROWSER.lock().unwrap() = None;
    assert_eq!(tokens.unwrap().access_token, "dav-browser");
    server.join().unwrap();
}
