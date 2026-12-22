//! Edwards-curve keys in JOSE (RFC 8037) by their RFC 9864 names.
use super::test_server::{json, serve};
use super::*;
use openssl::pkey::{Id, PKey};
use std::prelude::v1::test;

fn part(jws: &str, i: usize) -> serde_json::Value {
    let p = jws.split('.').nth(i).unwrap();
    serde_json::from_slice(&URL_SAFE_NO_PAD.decode(p).unwrap()).unwrap()
}

/// RFC 8037 Appendix A.1's key.
fn rfc_key() -> jose::SigningKey {
    let d = URL_SAFE_NO_PAD
        .decode("nWGxne_9WmC6hEr0kuwsxERJxWl7MmkZcDusAxyuf2A")
        .unwrap();
    let key = PKey::private_key_from_raw_bytes(&d, Id::ED25519).unwrap();
    jose::SigningKey::from_der(&key.private_key_to_pkcs8().unwrap()).unwrap()
}

fn pem(id: Id) -> String {
    let key = match id {
        Id::ED448 => PKey::generate_ed448(),
        _ => PKey::generate_ed25519(),
    };
    String::from_utf8(key.unwrap().private_key_to_pem_pkcs8().unwrap()).unwrap()
}

/// RFC 8037 Appendix A.2 to A.4.
#[test]
fn ed25519_keys_match_rfc_8037s_examples() {
    let key = rfc_key();
    assert_eq!(
        key.jwk().unwrap(),
        serde_json::json!({
            "kty": "OKP",
            "crv": "Ed25519",
            "x": "11qYAYKxCrfVS_7TyWQHOg7hcvPapiMlrwIaaPcHURo",
        })
    );
    assert_eq!(
        key.thumbprint().unwrap(),
        "kPrK_qmxVWaYVA9wwBF6Iuo3vVzz7TxHCTwXBygrS4k"
    );
    let input = "eyJhbGciOiJFZERTQSJ9.RXhhbXBsZSBvZiBFZDI1NTE5IHNpZ25pbmc";
    assert_eq!(
        URL_SAFE_NO_PAD.encode(key.signature(input.as_bytes()).unwrap()),
        "hgyY0il_MGCjP0JzlnLWG1PPOt7-09PGcvMg3AIbQR6dWbhijcNR4ki4iylGjg5BhVsPt9g7sVvpAr_MuM0KAg"
    );
}

/// RFC 9864 §2.2: each curve by its own name, never `EdDSA`.
#[test]
fn edwards_keys_sign_by_their_own_names() {
    for (id, name, x) in [(Id::ED25519, "Ed25519", 32), (Id::ED448, "Ed448", 57)] {
        let key = jose::SigningKey::from_pem(pem(id).as_bytes()).unwrap();
        let jws = key
            .sign(serde_json::json!({}), &serde_json::json!({ "a": 1 }))
            .unwrap();
        assert_eq!(part(&jws, 0)["alg"], name);
        let jwk = key.jwk().unwrap();
        assert_eq!(jwk["crv"], name);
        let public = URL_SAFE_NO_PAD.decode(jwk["x"].as_str().unwrap()).unwrap();
        assert_eq!(public.len(), x);
        assert!(jose::verifies(&jws, &jwk));
        let canonical = serde_json::to_string(&jwk).unwrap();
        assert_eq!(
            key.thumbprint().unwrap(),
            URL_SAFE_NO_PAD.encode(openssl::sha::sha256(canonical.as_bytes()))
        );
    }
    // A key agreement key can't sign.
    let x25519 = PKey::generate_x25519().unwrap();
    assert!(jose::SigningKey::from_pem(&x25519.private_key_to_pem_pkcs8().unwrap()).is_err());
}

fn metadata(origin: &str, algs: serde_json::Value) -> Metadata {
    parse_metadata(&serde_json::json!({
        "issuer": "https://id.example",
        "authorization_endpoint": "https://id.example/a",
        "token_endpoint": format!("{origin}/token"),
        "token_endpoint_auth_methods_supported": ["private_key_jwt"],
        "token_endpoint_auth_signing_alg_values_supported": algs,
        "request_object_signing_alg_values_supported": algs,
        "dpop_signing_alg_values_supported": algs,
    }))
    .unwrap()
}

/// A server listing only `EdDSA` doesn't say which curve, nor that it knows
/// the new names: an Edwards key isn't tried there.
#[test]
fn edwards_keys_go_only_where_their_own_name_is_listed() {
    let pem = pem(Id::ED25519);
    let ask = |metadata: &Metadata| {
        let client = TokenClient {
            id: "app",
            secret: &pem,
            auth: ClientAuth::Basic,
            issuer: "https://id.example",
            keys: &metadata.keys,
            dpop: None,
        };
        let signed = authorization_url(metadata, &[("state", "s1")], &client)
            .unwrap()
            .query_pairs()
            .any(|(k, _)| k == "request");
        let answer = exchange(&metadata.token, &[("code", "c")], &client);
        (signed, answer.map(drop).map_err(|e| e.to_string()))
    };
    for listed in [
        serde_json::json!(["RS256", "EdDSA"]),
        serde_json::json!(["Ed448", "ed25519"]),
    ] {
        // Nothing is sent: no server listens here.
        let (signed, answer) = ask(&metadata("http://127.0.0.1:9", listed));
        assert!(!signed);
        assert!(answer.unwrap_err().contains("Ed25519"));
    }
    let (origin, server) = serve(2, |r| {
        assert_eq!(part(&r.form()["client_assertion"], 0)["alg"], "Ed25519");
        json(
            200,
            serde_json::json!({ "access_token": "at", "token_type": "Bearer" }),
        )
    });
    // Listed past the first few; or not said.
    let mut many: Vec<String> = (0..20).map(|i| format!("X{i}")).collect();
    many.push("Ed25519".into());
    let (signed, answer) = ask(&metadata(&origin, serde_json::json!(many)));
    assert!(signed && answer.is_ok(), "{answer:?}");
    let (signed, answer) = ask(&metadata(&origin, serde_json::Value::Null));
    assert!(!signed && answer.is_ok(), "{answer:?}");
    server.join().unwrap();
}

/// Proofs are still ES256's, whatever Edwards names a server lists.
#[test]
fn dpop_proofs_stay_es256() {
    let listed = |algs| metadata("http://127.0.0.1:9", algs).dpop_algs;
    assert!(!dpop::offered(&listed(serde_json::json!([
        "EdDSA", "Ed25519"
    ]))));
    assert!(dpop::offered(&listed(serde_json::json!([
        "Ed25519", "ES256"
    ]))));
}
