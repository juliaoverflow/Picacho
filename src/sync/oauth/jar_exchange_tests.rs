//! JWT-secured authorization requests (RFC 9101) and token exchange
//! (RFC 8693), against loopback servers.
use super::test_server::{json, serve};
use super::*;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use std::prelude::v1::test;

fn part(jws: &str, i: usize) -> serde_json::Value {
    let p = jws.split('.').nth(i).unwrap();
    serde_json::from_slice(&URL_SAFE_NO_PAD.decode(p).unwrap()).unwrap()
}

fn ec_pem() -> String {
    let key = jose::SigningKey::generate().unwrap();
    let der = key.to_der().unwrap();
    let pkey = openssl::pkey::PKey::private_key_from_pkcs8(&der).unwrap();
    String::from_utf8(pkey.private_key_to_pem_pkcs8().unwrap()).unwrap()
}

fn public_jwk(pem: &str) -> serde_json::Value {
    jose::SigningKey::from_pem(pem.as_bytes())
        .unwrap()
        .jwk()
        .unwrap()
}

const PARAMS: [(&str, &str); 4] = [
    ("response_type", "code"),
    ("scope", "openid email"),
    ("state", "s1"),
    ("code_challenge_method", "S256"),
];

#[test]
fn metadata_names_signed_requests_and_token_exchange() {
    let m = parse_metadata(&serde_json::json!({
        "issuer": "https://id.example",
        "authorization_endpoint": "https://id.example/a",
        "token_endpoint": "https://id.example/t",
        "request_object_signing_alg_values_supported": ["RS256", "ES256"],
        "require_signed_request_object": true,
        "grant_types_supported": ["authorization_code", token_exchange::GRANT_TYPE],
    }))
    .unwrap();
    assert_eq!(m.request_object_algs, ["RS256", "ES256"]);
    assert!(m.require_signed_request);
    assert!(m.token_exchange);
    let plain = parse_metadata(&serde_json::json!({
        "authorization_endpoint": "https://id.example/a",
        "token_endpoint": "https://id.example/t",
    }))
    .unwrap();
    assert!(plain.request_object_algs.is_empty());
    assert!(!plain.require_signed_request && !plain.token_exchange);
}

/// RFC 9101 §5: the address carries the client and the signed request,
/// and OpenID Connect's response type and scope; nothing else of it.
#[test]
fn a_client_with_a_key_signs_its_authorization_request() {
    let pem = ec_pem();
    let metadata = Metadata {
        authorization: "https://id.example/authorize".into(),
        issuer: Some("https://id.example".into()),
        request_object_algs: vec!["ES256".into()],
        ..Default::default()
    };
    let client = TokenClient {
        id: "app",
        secret: &pem,
        auth: ClientAuth::Basic,
        issuer: "",
        keys: &mtls::UNKNOWN,
        dpop: None,
    };
    let url = authorization_url(&metadata, &PARAMS, &client).unwrap();
    let query: std::collections::HashMap<String, String> = url.query_pairs().into_owned().collect();
    assert_eq!(query["client_id"], "app");
    assert_eq!(query["response_type"], "code");
    assert_eq!(query["scope"], "openid email");
    assert!(!query.contains_key("state"));
    assert!(!url.as_str().contains("PRIVATE"));
    let object = &query["request"];
    assert!(jose::verifies(object, &public_jwk(&pem)));
    let (header, claims) = (part(object, 0), part(object, 1));
    assert_eq!(header["typ"], jar::TYPE);
    assert_eq!(header["alg"], "ES256");
    assert_eq!(claims["iss"], "app");
    assert_eq!(claims["client_id"], "app");
    assert_eq!(claims["aud"], "https://id.example");
    assert_eq!(claims["state"], "s1");
    assert_eq!(claims["code_challenge_method"], "S256");
    assert!(claims["exp"].as_i64() > claims["iat"].as_i64());

    // A server that lists other algorithms gets the request as it is.
    let rs_only = Metadata {
        request_object_algs: vec!["RS256".into()],
        ..metadata.clone()
    };
    let url = authorization_url(&rs_only, &PARAMS, &client).unwrap();
    assert!(url.query_pairs().any(|(k, v)| k == "state" && v == "s1"));
    assert!(!url.query_pairs().any(|(k, _)| k == "request"));
}

/// RFC 9101 §4: a number among the parameters is a JSON number.
#[test]
fn a_signed_requests_max_age_is_a_number() {
    let pem = ec_pem();
    let metadata = Metadata {
        authorization: "https://id.example/authorize".into(),
        issuer: Some("https://id.example".into()),
        request_object_algs: vec!["ES256".into()],
        ..Default::default()
    };
    let client = TokenClient {
        id: "app",
        secret: &pem,
        auth: ClientAuth::Basic,
        issuer: "https://id.example",
        keys: &mtls::UNKNOWN,
        dpop: None,
    };
    let params = [("acr_values", "gold silver"), ("max_age", "300")];
    let url = authorization_url(&metadata, &params, &client).unwrap();
    let (_, object) = url.query_pairs().find(|(k, _)| k == "request").unwrap();
    let claims = part(&object, 1);
    assert_eq!(claims["max_age"], serde_json::json!(300));
    assert_eq!(claims["acr_values"], "gold silver");
}

/// RFC 9126 §3 with RFC 9101: the signed request is what's pushed.
#[test]
fn a_signed_request_is_pushed() {
    let pem = ec_pem();
    let public = public_jwk(&pem);
    let (origin, server) = serve(1, move |r| {
        let form = r.form();
        assert!(!form.contains_key("state"));
        assert!(form.contains_key("client_assertion"));
        assert!(jose::verifies(&form["request"], &public));
        assert_eq!(part(&form["request"], 1)["state"], "s1");
        json(
            201,
            serde_json::json!({ "request_uri": "urn:ietf:params:oauth:request_uri:jar", "expires_in": 60 }),
        )
    });
    let metadata = Metadata {
        authorization: "https://id.example/authorize".into(),
        par: Some(format!("{origin}/par")),
        require_signed_request: true,
        ..Default::default()
    };
    let client = TokenClient {
        id: "app",
        secret: &pem,
        auth: ClientAuth::Basic,
        issuer: "https://id.example",
        keys: &mtls::UNKNOWN,
        dpop: None,
    };
    let url = authorization_url(&metadata, &PARAMS, &client).unwrap();
    assert!(
        url.query_pairs()
            .any(|(k, v)| k == "request_uri" && v.ends_with(":jar"))
    );
    server.join().unwrap();
}

/// §10.5: a server that takes only signed requests gets none unsigned.
#[test]
fn signed_requests_required_need_a_key() {
    let metadata = Metadata {
        authorization: "https://id.example/authorize".into(),
        require_signed_request: true,
        request_object_algs: vec!["ES256".into()],
        ..Default::default()
    };
    for secret in ["", "a-secret"] {
        let client = TokenClient {
            id: "app",
            secret,
            auth: ClientAuth::Basic,
            issuer: "",
            keys: &mtls::UNKNOWN,
            dpop: None,
        };
        assert!(authorization_url(&metadata, &PARAMS, &client).is_err());
    }
}

fn subject() -> token_exchange::Subject {
    token_exchange::Subject {
        account: "acct-1".into(),
        access_token: "mail-token".into(),
        client_id: "picacho".into(),
        client_secret: String::new(),
        issuer: "https://id.example".into(),
    }
}

/// RFC 8693 §2.1: the account's token is the subject, for the resource
/// and scope; only an access token is taken back (§2.2.1).
#[test]
fn an_accounts_token_is_exchanged_for_a_dav_servers() {
    let (origin, server) = serve(2, |r| {
        let form = r.form();
        assert_eq!(form["grant_type"], token_exchange::GRANT_TYPE);
        assert_eq!(form["subject_token"], "mail-token");
        assert_eq!(
            form["subject_token_type"],
            "urn:ietf:params:oauth:token-type:access_token"
        );
        assert_eq!(form["resource"], "https://dav.example/dav");
        assert_eq!(form["scope"], "calendars");
        assert_eq!(form["client_id"], "picacho");
        let issued = if r.path.ends_with("/wrong") {
            "urn:ietf:params:oauth:token-type:refresh_token"
        } else {
            "urn:ietf:params:oauth:token-type:access_token"
        };
        json(
            200,
            serde_json::json!({
                "access_token": "dav-token",
                "issued_token_type": issued,
                "token_type": "Bearer",
                "expires_in": 600,
            }),
        )
    });
    let found = dav::DavSignIn {
        metadata: Metadata {
            token: format!("{origin}/token"),
            issuer: Some("https://id.example/".into()),
            token_exchange: true,
            ..Default::default()
        },
        scopes: vec!["calendars".into()],
        resource: Some("https://dav.example/dav".into()),
    };
    let asked = std::cell::RefCell::new(Vec::new());
    let subjects = |issuer: &str| {
        asked.borrow_mut().push(issuer.to_owned());
        vec![subject()]
    };
    let tokens = dav::exchanged(&found, &subjects).unwrap();
    assert_eq!(asked.borrow().as_slice(), ["https://id.example/"]);
    assert_eq!(tokens.access_token, "dav-token");
    assert_eq!(tokens.exchanged_from, "acct-1");
    assert_eq!(tokens.client_id, "picacho");
    assert_eq!(tokens.resource, "https://dav.example/dav");

    // Something other than an access token isn't kept.
    let wrong = token_exchange::exchange_for(
        &format!("{origin}/wrong"),
        "https://id.example/",
        (ClientAuth::Basic, &mtls::UNKNOWN),
        &subject(),
        Some("https://dav.example/dav"),
        "calendars",
    );
    assert!(wrong.is_err());
    server.join().unwrap();

    // A server that doesn't exchange tokens isn't asked to.
    let mut plain = found.clone();
    plain.metadata.token_exchange = false;
    assert!(dav::exchanged(&plain, &|_| vec![subject()]).is_none());
}

/// Tokens exchanged without a refresh token are exchanged again once
/// they expire.
#[test]
fn exchanged_tokens_are_exchanged_again() {
    let (origin, server) = serve(1, |r| {
        assert_eq!(r.form()["subject_token"], "mail-token");
        json(
            200,
            serde_json::json!({
                "access_token": "dav-token-2",
                "issued_token_type": "urn:ietf:params:oauth:token-type:access_token",
                "token_type": "Bearer",
            }),
        )
    });
    let mut tokens = dav::DavTokens {
        access_token: "dav-token".into(),
        token_endpoint: format!("{origin}/token"),
        client_id: "picacho".into(),
        resource: "https://dav.example/dav".into(),
        exchanged_from: "acct-1".into(),
        scope: "calendars".into(),
        ..Default::default()
    };
    assert!(dav::renew_exchanged(&mut tokens, &subject()).unwrap());
    assert_eq!(tokens.access_token, "dav-token-2");
    assert_eq!(tokens.exchanged_from, "acct-1");
    assert!(!tokens.expiring(chrono::Utc::now().timestamp()));
    server.join().unwrap();
}

#[test]
fn issuers_match_with_or_without_a_trailing_slash() {
    assert!(token_exchange::same_issuer(
        "https://id.example/realms/a/",
        "https://id.example/realms/a"
    ));
    assert!(!token_exchange::same_issuer(
        "https://id.example/realms/a",
        "https://id.example/realms/b"
    ));
}
