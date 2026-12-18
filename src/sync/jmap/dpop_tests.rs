//! A DPoP-bound access token (RFC 9449) at a JMAP server: sent with a
//! proof of the session's key, once more with the nonce it asks for.
use super::*;
use crate::sync::oauth::{
    dpop::DpopKey,
    test_server::{Reply, json, serve},
};
use base64::Engine as _;
use std::prelude::v1::test;

fn claims(proof: &str) -> Value {
    let part = proof.split('.').nth(1).unwrap();
    serde_json::from_slice(
        &base64::engine::general_purpose::URL_SAFE_NO_PAD
            .decode(part)
            .unwrap(),
    )
    .unwrap()
}

#[test]
fn a_bound_token_goes_with_its_proof_and_the_servers_nonce() {
    crate::sync::oauth::dpop::forget_nonces();
    let key = DpopKey::generate().unwrap();
    let thumbprint = key.thumbprint().unwrap();
    let (origin, server) = serve(3, move |r| {
        assert_eq!(r.header("Authorization"), Some("DPoP bound-token"));
        let proof = claims(r.header("DPoP").expect("a proof"));
        assert_eq!(
            proof["ath"],
            base64::engine::general_purpose::URL_SAFE_NO_PAD
                .encode(openssl::sha::sha256(b"bound-token"))
        );
        if proof.get("nonce").is_none() {
            return Reply {
                status: 401,
                headers: vec![
                    ("WWW-Authenticate", r#"DPoP error="use_dpop_nonce""#.into()),
                    ("DPoP-Nonce", "jn-1".into()),
                ],
                body: String::new(),
            };
        }
        if r.method == "GET" {
            assert!(
                proof["htu"]
                    .as_str()
                    .unwrap()
                    .ends_with("/.well-known/jmap")
            );
            let base = format!("http://{}", r.header("Host").unwrap());
            return json(
                200,
                json!({
                    "capabilities": { CORE: {}, MAIL: {}, WEBSOCKET: { "url": "wss://x.example/ws" } },
                    "accounts": { "u1": { "name": "ana@example.com", "accountCapabilities": { MAIL: {} } } },
                    "primaryAccounts": { MAIL: "u1" },
                    "username": "ana@example.com",
                    "apiUrl": format!("{base}/api"),
                    "state": "s1",
                }),
            );
        }
        assert_eq!(proof["htm"], "POST");
        let request: Value = serde_json::from_str(&r.body).unwrap();
        json(
            200,
            json!({ "methodResponses": [["Core/echo", request["methodCalls"][0][1], request["methodCalls"][0][2]]], "sessionState": "s1" }),
        )
    });
    let session = Session::open_token(
        &format!("{origin}/.well-known/jmap"),
        "bound-token",
        Some(DpopKey::from_text(&key.to_text().unwrap()).unwrap()),
        "",
        crate::sync::trust::Tls::new(native_tls::TlsConnector::new().unwrap()),
    )
    .unwrap();
    // A WebSocket's handshake can't carry a proof: requests go over HTTP.
    assert!(session.socket_url.is_empty());
    session.echo().unwrap();
    let seen = server.join().unwrap();
    assert_eq!(seen.len(), 3);
    assert_eq!(claims(seen[1].header("DPoP").unwrap())["nonce"], "jn-1");
    assert_eq!(
        DpopKey::from_text(&key.to_text().unwrap())
            .unwrap()
            .thumbprint()
            .unwrap(),
        thumbprint
    );
}
