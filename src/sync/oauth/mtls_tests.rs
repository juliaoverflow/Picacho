//! Mutual TLS (RFC 8705) against loopback servers that ask for a
//! certificate.
use super::super::test_server::{Reply, Request, TlsServer, json, serve};
use super::*;
use openssl::hash::MessageDigest;
use std::prelude::v1::test;

/// A key and its self-signed certificate in one PEM text, and the
/// certificate's thumbprint.
fn registration(name: &str) -> (String, String) {
    let (cert, key) = crate::sync::client_tls::tests::made(name, 30);
    let pem = [
        key.private_key_to_pem_pkcs8().unwrap(),
        cert.to_pem().unwrap(),
    ]
    .concat();
    let thumbprint = URL_SAFE_NO_PAD.encode(cert.digest(MessageDigest::sha256()).unwrap());
    (String::from_utf8(pem).unwrap(), thumbprint)
}

/// Metadata of an authorization server at `origin` with these methods, and
/// aliases under `/mtls`.
fn metadata(origin: &str, methods: &[&str], bound: bool) -> Metadata {
    parse_metadata(&serde_json::json!({
        "issuer": origin,
        "authorization_endpoint": format!("{origin}/authorize"),
        "token_endpoint": format!("{origin}/token"),
        "revocation_endpoint": format!("{origin}/revoke"),
        "pushed_authorization_request_endpoint": format!("{origin}/par"),
        "device_authorization_endpoint": format!("{origin}/device"),
        "token_endpoint_auth_methods_supported": methods,
        "tls_client_certificate_bound_access_tokens": bound,
        "mtls_endpoint_aliases": {
            "token_endpoint": format!("{origin}/mtls/token"),
            "revocation_endpoint": format!("{origin}/mtls/revoke"),
            "pushed_authorization_request_endpoint": format!("{origin}/mtls/par"),
        },
    }))
    .unwrap()
}

fn client<'a>(metadata: &'a Metadata, id: &'a str, pem: &'a str) -> TokenClient<'a> {
    TokenClient {
        id,
        secret: pem,
        auth: ClientAuth::Basic,
        issuer: metadata.issuer.as_deref().unwrap(),
        keys: &metadata.keys,
        dpop: None,
    }
}

fn issue(token: &str) -> Reply {
    json(
        200,
        serde_json::json!({ "access_token": token, "token_type": "Bearer" }),
    )
}

/// A JWT access token with these claims.
fn jwt(claims: serde_json::Value) -> String {
    let encode = |v: serde_json::Value| URL_SAFE_NO_PAD.encode(v.to_string());
    format!(
        "{}.{}.c2ln",
        encode(serde_json::json!({ "alg": "ES256", "typ": "at+jwt" })),
        encode(claims)
    )
}

/// RFC 8705 §5's example document.
#[test]
fn metadata_names_mutual_tls_as_in_the_rfc() {
    let m = parse_metadata(&serde_json::json!({
        "issuer": "https://server.example.com",
        "authorization_endpoint": "https://server.example.com/authz",
        "token_endpoint": "https://server.example.com/token",
        "introspection_endpoint": "https://server.example.com/introspect",
        "revocation_endpoint": "https://server.example.com/revo",
        "jwks_uri": "https://server.example.com/jwks",
        "response_types_supported": ["code"],
        "response_modes_supported": ["fragment", "query", "form_post"],
        "grant_types_supported": ["authorization_code", "refresh_token"],
        "token_endpoint_auth_methods_supported":
            ["tls_client_auth", "client_secret_basic", "none"],
        "tls_client_certificate_bound_access_tokens": true,
        "mtls_endpoint_aliases": {
            "token_endpoint": "https://mtls.example.com/token",
            "revocation_endpoint": "https://mtls.example.com/revo",
            "introspection_endpoint": "https://mtls.example.com/introspect",
        },
    }))
    .unwrap();
    assert!(m.keys.certificate && m.keys.bound_tokens && !m.keys.assertion);
    assert_eq!(m.keys.alias(&m.token), "https://mtls.example.com/token");
    assert_eq!(
        m.keys.alias("https://server.example.com/revo"),
        "https://mtls.example.com/revo"
    );
    // One without an alias stays where it is.
    assert_eq!(
        m.keys.alias("https://server.example.com/par"),
        "https://server.example.com/par"
    );
    // A public client signs in as ever.
    assert_eq!(m.client_auth, ClientAuth::Basic);
}

/// §2: every request the client authenticates carries its id alone, over a
/// connection that showed the certificate, at the endpoint's alias.
#[test]
fn a_certificate_authenticates_every_request() {
    let (pem, thumbprint) = registration("Picacho at Example");
    let server = TlsServer::start(|r| match r.path.as_str() {
        "/mtls/par" => json(201, serde_json::json!({ "request_uri": "urn:example:1" })),
        "/mtls/token" => issue("opaque"),
        _ => json(200, serde_json::json!({})),
    });
    let mut m = metadata(&server.origin, &["self_signed_tls_client_auth"], false);
    m.require_par = true;
    let client = client(&m, "app", &pem);
    authorization_url(&m, &[("state", "s1")], &client).unwrap();
    let (secret, _) = exchange(&m.token, &[("code", "c1")], &client).unwrap();
    assert!(!secret.certificate_bound, "the server doesn't bind tokens");
    ask_token(m.device_authorization.as_deref().unwrap(), &[], &client).unwrap();
    revoke(
        &Revocation {
            endpoint: m.revocation.clone().unwrap(),
            issuer: m.issuer.clone().unwrap(),
            keys: m.keys.clone(),
        },
        "app",
        &Secret {
            refresh_token: "rt".into(),
            client_secret: pem.clone(),
            ..Default::default()
        },
    )
    .unwrap();
    let seen = server.seen();
    let paths: Vec<&str> = seen.iter().map(|s| s.request.path.as_str()).collect();
    assert_eq!(
        paths,
        ["/mtls/par", "/mtls/token", "/device", "/mtls/revoke"]
    );
    for s in &seen {
        assert_eq!(s.shown, std::slice::from_ref(&thumbprint));
        let form = s.request.form();
        assert_eq!(form["client_id"], "app");
        assert!(!form.contains_key("client_assertion") && !form.contains_key("client_secret"));
        assert!(s.request.header("authorization").is_none());
        assert!(!s.request.body.contains("PRIVATE"));
    }
}

/// §2.1: with a certificate an authority issued, its chain is shown too,
/// the client's own first, whatever the file's order.
#[test]
fn the_whole_chain_is_shown() {
    let (leaf, leaf_thumb) = registration("leaf");
    let (other, other_thumb) = registration("authority");
    let split = |pem: &str| {
        let at = pem.find("-----BEGIN CERTIFICATE").unwrap();
        (pem[..at].to_owned(), pem[at..].to_owned())
    };
    let ((key, own), (_, authority)) = (split(&leaf), split(&other));
    let pem = format!("{authority}{own}{key}");
    let server = TlsServer::start(|_| issue("opaque"));
    let m = metadata(&server.origin, &["tls_client_auth"], false);
    exchange(&m.token, &[], &client(&m, "app", &pem)).unwrap();
    assert_eq!(server.seen()[0].shown, [leaf_thumb, other_thumb]);
}

/// §3.1: a token is bound where its `cnf` names the certificate shown, or
/// where it can't be read and the server says it binds them.
#[test]
fn bound_tokens_are_told_by_their_confirmation() {
    let (pem, thumbprint) = registration("bound");
    // Figure 2's claims.
    let claims = |x5t: Option<&str>| {
        let mut claims = serde_json::json!({
            "iss": "https://server.example.com",
            "sub": "ty.webb@example.com",
            "exp": 1493726400,
            "nbf": 1493722800,
        });
        if let Some(x5t) = x5t {
            claims["cnf"] = serde_json::json!({ "x5t#S256": x5t });
        }
        jwt(claims)
    };
    let issued_with = |token: String, server_binds: bool| {
        let server = TlsServer::start(move |_| issue(&token));
        let m = metadata(&server.origin, &["tls_client_auth"], server_binds);
        exchange(&m.token, &[], &client(&m, "app", &pem)).map(|(s, _)| s.certificate_bound)
    };
    for server_binds in [false, true] {
        assert!(issued_with(claims(Some(&thumbprint)), server_binds).unwrap());
        assert!(!issued_with(claims(None), server_binds).unwrap());
        // Another's: of no use here.
        let other = "bwcK0esc3ACC3DB2Y5_lESsXE8o9ltc05O89jdN-dg2";
        assert!(issued_with(claims(Some(other)), server_binds).is_err());
        assert_eq!(
            issued_with("opaque".into(), server_binds).unwrap(),
            server_binds
        );
    }
}

/// An authorization server that knows its client by one way only.
fn takes(certificate: bool) -> TlsServer {
    TlsServer::start(move |r: &Request| {
        let asserted = r.form().contains_key("client_assertion");
        if asserted == certificate {
            return json(401, serde_json::json!({ "error": "invalid_client" }));
        }
        issue("opaque")
    })
}

/// A server that lists both ways gets the assertion first, as before, and
/// the certificate only once it refuses that; then it's remembered.
#[test]
fn the_certificate_stands_in_where_an_assertion_is_refused() {
    let both = ["private_key_jwt", "tls_client_auth"];
    let (pem, _) = registration("either");
    // The assertion taken, over plain loopback: no certificate could be.
    let (origin, server) = serve(1, |r| {
        assert!(r.form().contains_key("client_assertion"));
        issue("opaque")
    });
    let m = metadata(&origin, &both, true);
    let (secret, _) = exchange(&m.token, &[], &client(&m, "app", &pem)).unwrap();
    assert!(!secret.certificate_bound);
    server.join().unwrap();

    // Refused, and the alias takes the certificate.
    let (origin, server) = serve(1, |r| {
        assert_eq!(r.path, "/token");
        json(401, serde_json::json!({ "error": "invalid_client" }))
    });
    let secure = takes(true);
    let mut m = metadata(&origin, &both, true);
    m.keys.aliases = vec![(m.token.clone(), format!("{}/token", secure.origin))];
    for _ in 0..2 {
        let (secret, _) = exchange(&m.token, &[], &client(&m, "app", &pem)).unwrap();
        assert!(secret.certificate_bound);
    }
    server.join().unwrap();
    assert_eq!(secure.seen().len(), 2);

    // Neither: the assertion's refusal, and nothing remembered.
    let (origin, server) = serve(2, |_| {
        json(401, serde_json::json!({ "error": "invalid_client" }))
    });
    let neither = takes(false);
    let mut m = metadata(&origin, &both, true);
    m.keys.aliases = vec![(m.token.clone(), format!("{}/token", neither.origin))];
    for _ in 0..2 {
        assert!(exchange(&m.token, &[], &client(&m, "app", &pem)).is_err());
    }
    server.join().unwrap();
    assert_eq!(neither.seen().len(), 2);

    // A refused code isn't asked about again.
    let (origin, server) = serve(1, |_| {
        json(400, serde_json::json!({ "error": "invalid_grant" }))
    });
    let m = metadata(&origin, &both, true);
    assert!(exchange(&m.token, &[], &client(&m, "app", &pem)).is_err());
    server.join().unwrap();
}

/// A client registered anew with the other way isn't kept out until Picacho
/// restarts.
#[test]
fn what_worked_is_tried_again_the_other_way() {
    let (pem, _) = registration("registered anew");
    let by_certificate = Arc::new(AtomicBool::new(true));
    let now = by_certificate.clone();
    let server = TlsServer::start(move |r| {
        let asserted = r.path == "/token";
        if asserted == now.load(Ordering::SeqCst) {
            return json(400, serde_json::json!({ "error": "unauthorized_client" }));
        }
        issue("opaque")
    });
    let m = metadata(
        &server.origin,
        &["private_key_jwt", "tls_client_auth"],
        false,
    );
    let who = client(&m, "anew", &pem);
    // The assertion goes over the usual client, which needs plain loopback.
    let ask = |way: &Way| match way {
        Way::InRequest => {
            let shown = Way::Certificate(Presented::of(&ClientKey::parse(&pem)?)?);
            let response = shown.http()?.post(&m.token).send()?;
            Ok(TokenAnswer {
                status: response.status(),
                value: bounded_json(response)?,
                shown: None,
            })
        }
        way => ask_token_by(way, &m.token, &[], &who),
    };
    let asked = || {
        let answer = authenticated(&who, ask).unwrap();
        let paths: Vec<String> = server.seen().into_iter().map(|s| s.request.path).collect();
        (answer.status.is_success(), paths.join(" "))
    };
    assert_eq!(asked(), (true, "/token /mtls/token".into()));
    assert_eq!(asked(), (true, "/mtls/token".into()));
    by_certificate.store(false, Ordering::SeqCst);
    assert_eq!(asked(), (true, "/mtls/token /token".into()));
    assert_eq!(asked(), (true, "/token".into()));
}

/// Without a certificate beside the key, or where the server doesn't list
/// mutual TLS, the key signs as before.
#[test]
fn a_key_alone_signs_an_assertion() {
    let (pem, _) = registration("alone");
    let key_only = &pem[..pem.find("-----BEGIN CERTIFICATE").unwrap()];
    for (secret, methods) in [
        (key_only, &["tls_client_auth"][..]),
        (pem.as_str(), &["client_secret_basic"][..]),
        (pem.as_str(), &[][..]),
    ] {
        let (origin, server) = serve(1, |r| {
            assert_eq!(r.path, "/token");
            assert!(r.form().contains_key("client_assertion"));
            issue("opaque")
        });
        let m = metadata(&origin, methods, true);
        let (issued, _) = exchange(&m.token, &[], &client(&m, "app", secret)).unwrap();
        assert!(!issued.certificate_bound);
        server.join().unwrap();
    }
}

/// The certificate isn't taken to another origin by a redirect, nor shown
/// to a server that doesn't verify.
#[test]
fn the_certificate_goes_nowhere_else() {
    let (pem, _) = registration("stays");
    let elsewhere = TlsServer::start(|_| issue("stolen"));
    let to = format!("{}/token", elsewhere.origin);
    let server = TlsServer::start(move |_| Reply {
        status: 307,
        headers: vec![("Location", to.clone())],
        body: "{}".into(),
    });
    let m = metadata(&server.origin, &["tls_client_auth"], true);
    assert!(exchange(&m.token, &[("code", "c1")], &client(&m, "app", &pem)).is_err());
    assert_eq!(server.seen().len(), 1);
    assert!(elsewhere.seen().is_empty());

    // The same server by a name its certificate doesn't have.
    let named = server.origin.replace("127.0.0.1", "localhost");
    let m = metadata(&named, &["tls_client_auth"], true);
    assert!(exchange(&m.token, &[], &client(&m, "app", &pem)).is_err());
    assert!(server.seen().is_empty());
}

/// An account's renewal, and the servers its token goes to: a bound token
/// takes the certificate along, one that isn't doesn't.
#[test]
fn renewed_tokens_say_whether_they_are_bound() {
    let (pem, thumbprint) = registration("renewed");
    let token = jwt(serde_json::json!({ "cnf": { "x5t#S256": thumbprint } }));
    let origin: Arc<Mutex<String>> = Arc::default();
    let named = origin.clone();
    let issued = token.clone();
    let secure = TlsServer::start(move |r| {
        if r.path == "/token" {
            assert_eq!(r.form()["grant_type"], "refresh_token");
        }
        issue(&issued)
    });
    let alias = format!("{}/token", secure.origin);
    let (issuer, discovery) = serve(1, move |_| {
        let o = named.lock().unwrap().clone();
        json(
            200,
            serde_json::json!({
                "issuer": o,
                "authorization_endpoint": format!("{o}/authorize"),
                "token_endpoint": format!("{o}/token"),
                "token_endpoint_auth_methods_supported": ["tls_client_auth"],
                "mtls_endpoint_aliases": { "token_endpoint": alias },
            }),
        )
    });
    *origin.lock().unwrap() = issuer.clone();
    let mut account = Account::new(Provider::Ews);
    account.oauth = true;
    account.client_id = "app".into();
    account.sso = Some(crate::manage::model::Sso {
        issuer,
        scope: String::new(),
    });
    let mut secret = Secret {
        access_token: "old".into(),
        refresh_token: "rt".into(),
        client_secret: pem.clone(),
        ..Default::default()
    };
    assert!(bound(&secret).unwrap().is_none());
    assert!(refresh(&account, &mut secret).unwrap());
    discovery.join().unwrap();
    assert!(secret.certificate_bound);
    assert!(bound(&secret).unwrap().is_some());
    let kept: Secret = serde_json::from_str(&serde_json::to_string(&secret).unwrap()).unwrap();
    assert!(kept.certificate_bound);
    secure.seen();

    // A CalDAV server's, exchanged for the account's: found by the token.
    assert!(certificate_for(&token).is_none());
    let tokens = dav::DavTokens {
        access_token: token.clone(),
        certificate_bound: true,
        ..Default::default()
    };
    tokens.bind_as(&pem).unwrap();
    let tls = crate::sync::trust::Tls::new(crate::sync::trust::connector().unwrap());
    let calendar = crate::sync::dav::Client::with_token("", &token, tls).unwrap();
    let at = url::Url::parse(&format!("{}/dav/", secure.origin)).unwrap();
    let _ = calendar.compliance(&at);
    let seen = secure.seen();
    assert_eq!(seen[0].shown, [thumbprint]);
    assert_eq!(
        seen[0].request.header("authorization"),
        Some(format!("Bearer {token}").as_str())
    );
}
