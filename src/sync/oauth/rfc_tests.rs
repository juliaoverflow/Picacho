//! DPoP (RFC 9449), JWT assertions (RFC 7523) and pushed authorization
//! requests (RFC 9126), against loopback servers.
use super::test_server::{Reply, json, serve};
use super::*;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use std::prelude::v1::test;

fn part(jws: &str, i: usize) -> serde_json::Value {
    let p = jws.split('.').nth(i).unwrap();
    serde_json::from_slice(&URL_SAFE_NO_PAD.decode(p).unwrap()).unwrap()
}

fn rsa_pem() -> String {
    let key = openssl::rsa::Rsa::generate(2048).unwrap();
    String::from_utf8(key.private_key_to_pem().unwrap()).unwrap()
}

/// A P-256 key and a self-signed certificate for it, in one PEM text.
fn key_and_certificate() -> (String, Vec<u8>) {
    use openssl::{
        asn1::Asn1Time, ec::EcGroup, ec::EcKey, hash::MessageDigest, nid::Nid, pkey::PKey,
        x509::X509,
    };
    let group = EcGroup::from_curve_name(Nid::X9_62_PRIME256V1).unwrap();
    let key = PKey::from_ec_key(EcKey::generate(&group).unwrap()).unwrap();
    let mut cert = X509::builder().unwrap();
    cert.set_pubkey(&key).unwrap();
    cert.set_not_before(&Asn1Time::days_from_now(0).unwrap())
        .unwrap();
    cert.set_not_after(&Asn1Time::days_from_now(1).unwrap())
        .unwrap();
    cert.sign(&key, MessageDigest::sha256()).unwrap();
    let cert = cert.build();
    let pem = format!(
        "{}{}",
        String::from_utf8(key.private_key_to_pem_pkcs8().unwrap()).unwrap(),
        String::from_utf8(cert.to_pem().unwrap()).unwrap()
    );
    (pem, cert.digest(MessageDigest::sha256()).unwrap().to_vec())
}

#[test]
fn signed_tokens_verify_with_their_keys() {
    let ec = jose::SigningKey::generate().unwrap();
    let claims = serde_json::json!({ "a": 1 });
    let jws = ec
        .sign(serde_json::json!({ "typ": "JWT" }), &claims)
        .unwrap();
    assert_eq!(part(&jws, 0)["alg"], "ES256");
    assert_eq!(part(&jws, 1), claims);
    assert!(jose::verifies(&jws, &ec.jwk().unwrap()));
    // Kept and read back, the same key.
    let again = jose::SigningKey::from_der(&ec.to_der().unwrap()).unwrap();
    assert_eq!(again.thumbprint().unwrap(), ec.thumbprint().unwrap());

    let rsa = jose::SigningKey::from_pem(rsa_pem().as_bytes()).unwrap();
    let jws = rsa.sign(serde_json::json!({}), &claims).unwrap();
    assert_eq!(part(&jws, 0)["alg"], "RS256");
    assert!(jose::verifies(&jws, &rsa.jwk().unwrap()));
    // RFC 7638 §3: the required members, sorted, without whitespace.
    let jwk = rsa.jwk().unwrap();
    let canonical = format!(
        r#"{{"e":"{}","kty":"RSA","n":"{}"}}"#,
        jwk["e"].as_str().unwrap(),
        jwk["n"].as_str().unwrap()
    );
    assert_eq!(
        rsa.thumbprint().unwrap(),
        URL_SAFE_NO_PAD.encode(openssl::sha::sha256(canonical.as_bytes()))
    );
    // Short RSA keys and other curves are refused.
    let short = openssl::rsa::Rsa::generate(1024).unwrap();
    assert!(jose::SigningKey::from_pem(&short.private_key_to_pem().unwrap()).is_err());
    assert!(jose::SigningKey::from_pem(b"not a key").is_err());
}

#[test]
fn dpop_proofs_name_the_request_and_the_token() {
    dpop::forget_nonces();
    let key = dpop::DpopKey::generate().unwrap();
    let kept = dpop::DpopKey::from_text(&key.to_text().unwrap()).unwrap();
    assert_eq!(kept.thumbprint().unwrap(), key.thumbprint().unwrap());
    assert!(dpop::DpopKey::from_text("").is_none());
    assert!(dpop::DpopKey::from_text("!!").is_none());

    let url = url::Url::parse("https://jmap.example/api/?a=b#c").unwrap();
    let proof = key.proof("POST", &url, Some("tok")).unwrap();
    let (header, claims) = (part(&proof, 0), part(&proof, 1));
    assert_eq!(header["typ"], "dpop+jwt");
    assert_eq!(header["alg"], "ES256");
    assert_eq!(header["jwk"]["kty"], "EC");
    assert!(header["jwk"].get("d").is_none(), "no private part");
    assert_eq!(claims["htm"], "POST");
    assert_eq!(claims["htu"], "https://jmap.example/api/");
    assert_eq!(
        claims["ath"],
        URL_SAFE_NO_PAD.encode(openssl::sha::sha256(b"tok"))
    );
    assert!(claims["jti"].as_str().is_some_and(|j| j.len() >= 16));
    assert!(claims.get("nonce").is_none());
    assert!(jose::verifies(&proof, &header["jwk"]));
    // Two proofs never share a jti (§11.1).
    let other = key.proof("POST", &url, Some("tok")).unwrap();
    assert_ne!(part(&other, 1)["jti"], claims["jti"]);

    // A server's nonce goes in later proofs to it, and only to it.
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert("DPoP-Nonce", "n-1".parse().unwrap());
    dpop::note(&url, &headers);
    assert_eq!(
        part(&key.proof("GET", &url, None).unwrap(), 1)["nonce"],
        "n-1"
    );
    let elsewhere = url::Url::parse("https://other.example/").unwrap();
    assert!(
        part(&key.proof("GET", &elsewhere, None).unwrap(), 1)
            .get("nonce")
            .is_none()
    );
    // Bound tokens find their key again by the token.
    dpop::remember("bound-token", &key.to_text().unwrap());
    assert_eq!(
        dpop::key_for("bound-token").unwrap().thumbprint().unwrap(),
        key.thumbprint().unwrap()
    );
    assert!(dpop::key_for("another").is_none());
}

/// §8: the token endpoint's nonce, asked for once, and a DPoP-bound
/// token taken only where a proof was sent.
#[test]
fn token_requests_carry_proofs_and_take_the_servers_nonce() {
    let key = dpop::DpopKey::generate().unwrap();
    let (origin, server) = serve(2, |r| {
        let proof = r.header("DPoP").unwrap_or_default().to_owned();
        if part(&proof, 1).get("nonce").is_none() {
            return Reply {
                status: 400,
                headers: vec![("DPoP-Nonce", "server-nonce".into())],
                body: r#"{"error":"use_dpop_nonce"}"#.into(),
            };
        }
        json(
            200,
            serde_json::json!({
                "access_token": "at", "token_type": "DPoP",
                "refresh_token": "rt", "expires_in": 60,
            }),
        )
    });
    let client = TokenClient {
        id: "app",
        secret: "",
        auth: ClientAuth::Basic,
        issuer: "",
        keys: &mtls::UNKNOWN,
        dpop: Some(&key),
    };
    let (secret, _) = exchange(&format!("{origin}/token"), &[("grant_type", "x")], &client)
        .expect("issued after the nonce");
    assert!(secret.dpop);
    let seen = server.join().unwrap();
    let proof = seen[1].header("DPoP").unwrap();
    let claims = part(proof, 1);
    assert_eq!(claims["nonce"], "server-nonce");
    assert_eq!(claims["htm"], "POST");
    assert_eq!(claims["htu"], format!("{origin}/token"));
    assert!(
        claims.get("ath").is_none(),
        "no token at the token endpoint"
    );

    // Issued as Bearer: sent as one, though the refresh token is bound.
    let (origin, server) = serve(1, |_| {
        json(
            200,
            serde_json::json!({ "access_token": "at", "token_type": "Bearer" }),
        )
    });
    let (secret, _) = exchange(&format!("{origin}/token"), &[], &client).unwrap();
    assert!(!secret.dpop);
    server.join().unwrap();
}

#[test]
fn metadata_names_device_par_and_dpop() {
    let m = parse_metadata(&serde_json::json!({
        "issuer": "https://id.example",
        "authorization_endpoint": "https://id.example/a",
        "token_endpoint": "https://id.example/t",
        "device_authorization_endpoint": "https://id.example/device",
        "pushed_authorization_request_endpoint": "https://id.example/par",
        "require_pushed_authorization_requests": true,
        "dpop_signing_alg_values_supported": ["RS256", "ES256"],
    }))
    .unwrap();
    assert_eq!(
        m.device_authorization.as_deref(),
        Some("https://id.example/device")
    );
    assert_eq!(m.par.as_deref(), Some("https://id.example/par"));
    assert!(m.require_par);
    assert!(dpop::offered(&m.dpop_algs));
    let plain = parse_metadata(&serde_json::json!({
        "issuer": "https://id.example",
        "authorization_endpoint": "https://id.example/a",
        "token_endpoint": "https://id.example/t",
    }))
    .unwrap();
    assert_eq!(plain.par, None);
    assert!(!plain.require_par);
    assert!(!dpop::offered(&plain.dpop_algs));
}

/// RFC 9126: the request goes to the server first, and the browser gets
/// only its reference; a server that doesn't take it gets the request in
/// the address, unless it requires pushing.
#[test]
fn authorization_requests_are_pushed_where_the_server_takes_them() {
    let (origin, server) = serve(1, |r| {
        assert_eq!(r.method, "POST");
        let form = r.form();
        assert_eq!(form["client_id"], "app");
        assert_eq!(form["state"], "s1");
        assert_eq!(form["code_challenge_method"], "S256");
        json(
            201,
            serde_json::json!({ "request_uri": "urn:ietf:params:oauth:request_uri:abc", "expires_in": 60 }),
        )
    });
    let mut metadata = Metadata {
        authorization: "https://id.example/authorize".into(),
        par: Some(format!("{origin}/par")),
        ..Default::default()
    };
    let client = TokenClient {
        id: "app",
        secret: "",
        auth: ClientAuth::Basic,
        issuer: "",
        keys: &mtls::UNKNOWN,
        dpop: None,
    };
    let params = [("state", "s1"), ("code_challenge_method", "S256")];
    let url = authorization_url(&metadata, &params, &client).unwrap();
    let query: Vec<(String, String)> = url.query_pairs().into_owned().collect();
    assert_eq!(
        query,
        [
            ("client_id".to_owned(), "app".to_owned()),
            (
                "request_uri".to_owned(),
                "urn:ietf:params:oauth:request_uri:abc".to_owned()
            )
        ]
    );
    server.join().unwrap();

    // Refused: the request in the address instead, or not at all.
    let refuse = || {
        serve(1, |_| {
            json(400, serde_json::json!({ "error": "invalid_request" }))
        })
    };
    let (origin, server) = refuse();
    metadata.par = Some(format!("{origin}/par"));
    let url = authorization_url(&metadata, &params, &client).unwrap();
    assert!(url.query_pairs().any(|(k, v)| k == "state" && v == "s1"));
    server.join().unwrap();
    let (origin, server) = refuse();
    metadata.par = Some(format!("{origin}/par"));
    metadata.require_par = true;
    assert!(authorization_url(&metadata, &params, &client).is_err());
    server.join().unwrap();
}

#[test]
fn key_files_are_told_from_secrets() {
    use assertion::Credential;
    assert_eq!(Credential::of(""), Credential::None);
    assert_eq!(Credential::of("GOCSPX-secret"), Credential::Secret);
    assert_eq!(Credential::of(&rsa_pem()), Credential::Key);
    let service = serde_json::json!({
        "type": "service_account",
        "client_email": "robot@project.iam.gserviceaccount.com",
        "private_key": rsa_pem(),
        "token_uri": "https://oauth2.googleapis.com/token",
    })
    .to_string();
    assert_eq!(Credential::of(&service), Credential::ServiceAccount);
    assert_eq!(Credential::of(r#"{"type":"other"}"#), Credential::Secret);
}

/// RFC 7523 §2.2: a private key authenticates the client with a JWT for
/// the server, naming its certificate; the key itself is never sent.
#[test]
fn a_private_key_signs_the_clients_assertion() {
    let (pem, sha256) = key_and_certificate();
    let client = TokenClient {
        id: "app-id",
        secret: &pem,
        auth: ClientAuth::Basic,
        issuer: "https://id.example/tenant/",
        keys: &mtls::UNKNOWN,
        dpop: None,
    };
    let request = token_request(
        &mtls::Way::InRequest,
        "https://id.example/token",
        &[("grant_type", "refresh_token")],
        &client,
    )
    .unwrap()
    .build()
    .unwrap();
    assert!(request.headers().get("authorization").is_none());
    let body = String::from_utf8(request.body().unwrap().as_bytes().unwrap().to_vec()).unwrap();
    let form: std::collections::HashMap<String, String> =
        url::form_urlencoded::parse(body.as_bytes())
            .into_owned()
            .collect();
    assert!(!body.contains("PRIVATE"), "the key stays here");
    assert!(!form.contains_key("client_secret"));
    assert_eq!(form["client_id"], "app-id");
    assert_eq!(
        form["client_assertion_type"],
        "urn:ietf:params:oauth:client-assertion-type:jwt-bearer"
    );
    let jwt = &form["client_assertion"];
    let (header, claims) = (part(jwt, 0), part(jwt, 1));
    assert_eq!(header["alg"], "ES256");
    assert_eq!(header["x5t#S256"], URL_SAFE_NO_PAD.encode(&sha256));
    assert!(header["x5t"].is_string());
    assert_eq!(claims["iss"], "app-id");
    assert_eq!(claims["sub"], "app-id");
    // RFC 10070 §4: the issuer as its metadata has it, alone and as text.
    assert_eq!(header["typ"], "client-authentication+jwt");
    assert_eq!(claims["aud"], "https://id.example/tenant/");
    let (iat, exp) = (
        claims["iat"].as_i64().unwrap(),
        claims["exp"].as_i64().unwrap(),
    );
    assert!(exp > iat && exp - iat <= 300);
}

/// RFC 10070 §4, §5: whichever endpoint an assertion goes to, it's for the
/// issuer; none is made where the issuer isn't known.
#[test]
fn every_client_assertion_is_for_the_issuer() {
    let pem = rsa_pem();
    let (origin, server) = serve(4, |r| {
        let assertion = r.form()["client_assertion"].clone();
        assert_eq!(part(&assertion, 0)["typ"], "client-authentication+jwt");
        assert_eq!(part(&assertion, 1)["aud"], "https://id.example");
        match r.path.as_str() {
            "/par" => json(
                201,
                serde_json::json!({ "request_uri": "urn:example:1", "expires_in": 60 }),
            ),
            _ => json(
                200,
                serde_json::json!({
                    "access_token": "at", "token_type": "Bearer",
                    "issued_token_type": "urn:ietf:params:oauth:token-type:access_token",
                }),
            ),
        }
    });
    let metadata = Metadata {
        authorization: "https://id.example/authorize".into(),
        par: Some(format!("{origin}/par")),
        require_par: true,
        issuer: Some("https://id.example".into()),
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
    authorization_url(&metadata, &[("state", "s1")], &client).unwrap();
    exchange(&format!("{origin}/token"), &[("code", "c")], &client).unwrap();
    // A device's request for a code goes the same way.
    ask_token(&format!("{origin}/device"), &[("scope", "mail")], &client).unwrap();
    token_exchange::exchange_for(
        &format!("{origin}/exchange"),
        "https://id.example",
        (ClientAuth::Basic, &mtls::UNKNOWN),
        &token_exchange::Subject {
            account: "a".into(),
            access_token: "mail".into(),
            client_id: "app".into(),
            client_secret: pem.clone(),
            issuer: "https://id.example".into(),
        },
        None,
        "",
    )
    .unwrap();
    server.join().unwrap();

    let unknown = TokenClient {
        issuer: "",
        ..client
    };
    assert!(exchange("https://id.example/token", &[], &unknown).is_err());
}

/// Microsoft Entra and Okta document the endpoint as the audience: they
/// get it, typed as before RFC 10070, and only for endpoints of their own.
#[test]
fn entra_and_okta_get_the_audience_they_document() {
    let key = assertion::ClientKey::parse(&rsa_pem()).unwrap();
    let made = |issuer: &str, endpoint: &str| {
        let jwt = key.assertion("app", issuer, endpoint).unwrap();
        let text = |i, name: &str| part(&jwt, i)[name].as_str().unwrap().to_owned();
        (text(0, "typ"), text(1, "aud"))
    };
    for (issuer, endpoint) in [
        (
            "https://login.microsoftonline.com/72f988bf/v2.0",
            "https://login.microsoftonline.com/72f988bf/oauth2/v2.0/token",
        ),
        (
            "https://sts.windows.net/72f988bf/",
            "https://login.microsoftonline.com/72f988bf/oauth2/token",
        ),
        (
            "https://login.microsoftonline.us/72f988bf/v2.0",
            "https://login.microsoftonline.us/72f988bf/oauth2/v2.0/token",
        ),
        (
            "https://acme.okta.com/oauth2/default",
            "https://acme.okta.com/oauth2/default/v1/token",
        ),
    ] {
        assert_eq!(
            made(issuer, endpoint),
            ("JWT".to_owned(), endpoint.to_owned())
        );
    }
    // Another server naming their endpoints as its own (the attack RFC 10070
    // is about), one organization's another's, and lookalikes.
    for (issuer, endpoint) in [
        (
            "https://evil.example",
            "https://login.microsoftonline.com/72f988bf/oauth2/v2.0/token",
        ),
        ("https://evil.okta.com", "https://acme.okta.com/v1/token"),
        (
            "https://login.microsoftonline.com/72f988bf/v2.0",
            "https://evil.example/token",
        ),
        ("https://notokta.com", "https://notokta.com/v1/token"),
        (
            "https://login.microsoftonline.com.evil.example",
            "https://login.microsoftonline.com.evil.example/token",
        ),
        (
            "https://id.example/realms/staff",
            "https://id.example/realms/staff/protocol/openid-connect/token",
        ),
    ] {
        assert_eq!(
            made(issuer, endpoint),
            ("client-authentication+jwt".to_owned(), issuer.to_owned())
        );
    }
}

/// RFC 7523 §2.1: a service account's grant names the address it acts
/// for, and is signed again for each renewal; there's no refresh token.
#[test]
fn a_service_account_signs_in_and_renews_without_a_browser() {
    let pem = rsa_pem();
    let public = jose::SigningKey::from_pem(pem.as_bytes())
        .unwrap()
        .jwk()
        .unwrap();
    let (origin, server) = serve(2, move |r| {
        let form = r.form();
        assert_eq!(
            form["grant_type"],
            "urn:ietf:params:oauth:grant-type:jwt-bearer"
        );
        assert!(jose::verifies(&form["assertion"], &public));
        json(
            200,
            serde_json::json!({ "access_token": "sa-token", "token_type": "Bearer", "expires_in": 3600 }),
        )
    });
    let key_file = serde_json::json!({
        "type": "service_account",
        "client_email": "robot@project.iam.gserviceaccount.com",
        "private_key_id": "kid-1",
        "private_key": pem,
        "token_uri": format!("{origin}/token"),
    })
    .to_string();
    let mut account = Account::new(Provider::Gmail);
    account.oauth = true;
    account.email = "ana@example.com".into();
    account.client_secret = key_file.clone();
    assert!(assertion::uses_service_account(&account));
    let grant = assertion::authorize(&account, &[GOOGLE_CALENDAR]).unwrap();
    assert_eq!(grant.client_id, "robot@project.iam.gserviceaccount.com");
    let (mut secret, who) = redeem(&account, &grant).unwrap();
    assert_eq!(secret.access_token, "sa-token");
    assert!(secret.refresh_token.is_empty());
    assert_eq!(who.email, "ana@example.com");
    assert_eq!(secret.extra_scopes, GOOGLE_CALENDAR);
    // Renewed by signing again.
    secret.expires_at = 0;
    assert!(refresh(&account, &mut secret).unwrap());
    let seen = server.join().unwrap();
    for request in &seen {
        let jwt = &request.form()["assertion"];
        let (header, claims) = (part(jwt, 0), part(jwt, 1));
        assert_eq!(header["kid"], "kid-1");
        // A grant, not a client's assertion: as Google documents it.
        assert_eq!(header["typ"], "JWT");
        assert_eq!(claims["iss"], "robot@project.iam.gserviceaccount.com");
        assert_eq!(claims["sub"], "ana@example.com");
        assert_eq!(claims["aud"], format!("{origin}/token"));
        let scope = claims["scope"].as_str().unwrap();
        assert!(scope.contains("https://mail.google.com/"));
        assert!(scope.contains(GOOGLE_CALENDAR));
        assert!(!scope.contains("openid"));
    }
    // Only for Google accounts, and only with an address to act for.
    let mut outlook = account.clone();
    outlook.provider = Provider::Outlook;
    assert!(assertion::authorize(&outlook, &[]).is_err());
    let mut nobody = account;
    nobody.email.clear();
    assert!(assertion::authorize(&nobody, &[]).is_err());
}

/// Revoking with a key never sends the key as a secret.
#[test]
fn revoking_with_a_key_sends_an_assertion() {
    let (pem, _) = key_and_certificate();
    let (origin, server) = serve(1, |r| {
        let form = r.form();
        assert!(!form.contains_key("client_secret"));
        assert_eq!(
            part(&form["client_assertion"], 1)["aud"],
            "https://id.example"
        );
        assert_eq!(form["token"], "rt");
        json(200, serde_json::json!({}))
    });
    revoke(
        &Revocation {
            endpoint: format!("{origin}/revoke"),
            issuer: "https://id.example".into(),
            ..Default::default()
        },
        "app",
        &Secret {
            refresh_token: "rt".into(),
            client_secret: pem,
            ..Default::default()
        },
    )
    .unwrap();
    server.join().unwrap();
}
