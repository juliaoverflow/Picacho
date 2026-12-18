//! A CalDAV or CardDAV server's DPoP-bound token (RFC 9449): found by the
//! token, sent with a proof, once more with the server's nonce.
use super::*;
use crate::sync::oauth::{
    dpop::{self, DpopKey},
    test_server::{Reply, serve},
};
use base64::Engine as _;
use std::prelude::v1::test;

#[test]
fn a_bound_token_goes_with_its_proof() {
    let key = DpopKey::generate().unwrap();
    dpop::remember("dav-bound", &key.to_text().unwrap());
    let (origin, server) = serve(2, |r| {
        assert_eq!(r.header("Authorization"), Some("DPoP dav-bound"));
        let proof = r.header("DPoP").expect("a proof");
        let part = proof.split('.').nth(1).unwrap();
        let claims: serde_json::Value = serde_json::from_slice(
            &base64::engine::general_purpose::URL_SAFE_NO_PAD
                .decode(part)
                .unwrap(),
        )
        .unwrap();
        assert_eq!(claims["htm"], "OPTIONS");
        if claims.get("nonce").is_none() {
            return Reply {
                status: 401,
                headers: vec![
                    ("WWW-Authenticate", r#"DPoP error="use_dpop_nonce""#.into()),
                    ("DPoP-Nonce", "dn-1".into()),
                ],
                body: String::new(),
            };
        }
        Reply {
            status: 200,
            headers: vec![("DAV", "1, calendar-access".into())],
            body: String::new(),
        }
    });
    let client = Client::with_token(
        "ana",
        "dav-bound",
        crate::sync::trust::Tls::new(native_tls::TlsConnector::new().unwrap()),
    )
    .unwrap();
    let url = url::Url::parse(&format!("{origin}/dav/")).unwrap();
    assert!(
        client
            .compliance(&url)
            .unwrap()
            .contains(&"calendar-access".to_owned())
    );
    server.join().unwrap();
    // A token without a key goes as Bearer, as before.
    let plain = Client::with_token(
        "ana",
        "not-bound",
        crate::sync::trust::Tls::new(native_tls::TlsConnector::new().unwrap()),
    )
    .unwrap();
    assert!(plain.dpop.is_none());
}
