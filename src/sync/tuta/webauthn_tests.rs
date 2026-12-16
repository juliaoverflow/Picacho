use super::*;

const TUTA: &str = "https://app.tuta.com";

fn challenge(kind: SecondFactorType, keys: &[(&[u8], &str)]) -> Challenge {
    Challenge {
        kind: kind as u64,
        u2f_challenge: Some(vec![7; 32]),
        keys: keys
            .iter()
            .map(|(h, a)| (h.to_vec(), (*a).to_owned()))
            .collect(),
    }
}

/// A key registered at tuta.com signs for tuta.com, with the client data
/// Tuta's web app at app.tuta.com writes, hashed.
#[test]
fn tuta_keys_sign_as_tutas_web_app() {
    let c = challenge(SecondFactorType::WebAuthn, &[(b"key-1", "tuta.com")]);
    let r = key_request(&[c], TUTA).unwrap();
    assert_eq!(r.options.rp_id, "tuta.com");
    assert_eq!(r.origin, "https://app.tuta.com");
    assert!(r.options.extensions.is_none());
    let id: &[u8] = r.options.allow_credentials[0].id.as_ref();
    assert_eq!(id, b"key-1");
    let data: serde_json::Value = serde_json::from_slice(&r.client_data_json).unwrap();
    assert_eq!(data["type"], "webauthn.get");
    assert_eq!(data["origin"], "https://app.tuta.com");
    assert_eq!(data["crossOrigin"], false);
    assert_eq!(
        data["challenge"],
        "BwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwc"
    );
    assert_eq!(
        r.client_data_hash,
        sha2::Sha256::digest(&r.client_data_json).to_vec()
    );
    assert!(has_usable_key(
        &[challenge(SecondFactorType::WebAuthn, &[(b"k", "tuta.com")])],
        TUTA
    ));
}

/// U2F keys keep their AppID, at the site it belongs to; tuta.com's keys
/// go first, and only one site's keys are asked for at once.
#[test]
fn old_keys_and_old_sites() {
    let u2f = challenge(
        SecondFactorType::U2f,
        &[(b"old", "https://tutanota.com/u2f-appid.json")],
    );
    let r = key_request(std::slice::from_ref(&u2f), TUTA).unwrap();
    assert_eq!(r.options.rp_id, "tuta.com");
    assert_eq!(
        r.options.extensions.unwrap().appid.as_deref(),
        Some("https://tutanota.com/u2f-appid.json")
    );
    let legacy = challenge(SecondFactorType::WebAuthn, &[(b"legacy", "tutanota.com")]);
    let r = key_request(std::slice::from_ref(&legacy), TUTA).unwrap();
    assert_eq!(r.options.rp_id, "tutanota.com");
    assert_eq!(r.origin, "https://mail.tutanota.com");
    let both = challenge(
        SecondFactorType::WebAuthn,
        &[
            (b"legacy", "tutanota.com"),
            (b"new", "tuta.com"),
            (b"other-new", "TUTA.com"),
        ],
    );
    let r = key_request(&[both, u2f], TUTA).unwrap();
    assert_eq!(r.options.rp_id, "tuta.com");
    assert!(r.options.extensions.is_none());
    let ids: Vec<&[u8]> = r
        .options
        .allow_credentials
        .iter()
        .map(|c| c.id.as_ref())
        .collect();
    assert_eq!(ids, [b"new".as_slice(), b"other-new".as_slice()]);
}

/// Nothing is signed for another site, whatever the server names, nor for
/// a challenge that's no challenge.
#[test]
fn only_tutas_sites_are_signed_for() {
    for app_id in [
        "google.com",
        "evil.tuta.com.example",
        "https://evil.example/u2f-appid.json",
        "",
        "tuta.com/../google.com",
    ] {
        let c = challenge(SecondFactorType::WebAuthn, &[(b"k", app_id)]);
        assert!(key_request(&[c], TUTA).is_err(), "{app_id}");
    }
    let mut short = challenge(SecondFactorType::WebAuthn, &[(b"k", "tuta.com")]);
    short.u2f_challenge = Some(vec![1; 4]);
    assert!(key_request(&[short], TUTA).is_err());
    let mut none = challenge(SecondFactorType::WebAuthn, &[(b"k", "tuta.com")]);
    none.u2f_challenge = None;
    assert!(key_request(&[none], TUTA).is_err());
    let totp = challenge(SecondFactorType::Totp, &[(b"k", "tuta.com")]);
    assert!(key_request(&[totp], TUTA).is_err());
    let long = vec![0u8; MAX_BYTES + 1];
    let c = challenge(SecondFactorType::WebAuthn, &[(&long, "tuta.com")]);
    assert!(key_request(&[c], TUTA).is_err());
    assert!(!has_usable_key(&[], TUTA));
}

/// A test deployment signs for its own host, or a domain above it, at its
/// own address, and never over plain HTTP.
#[test]
fn test_deployments_sign_for_themselves() {
    let api = "https://mail.test.example";
    let c = challenge(SecondFactorType::WebAuthn, &[(b"k", "test.example")]);
    let r = key_request(std::slice::from_ref(&c), api).unwrap();
    assert_eq!(
        (r.options.rp_id.as_str(), r.origin.as_str()),
        ("test.example", api)
    );
    assert!(key_request(std::slice::from_ref(&c), "http://mail.test.example").is_err());
    let elsewhere = challenge(SecondFactorType::WebAuthn, &[(b"k", "tuta.com")]);
    assert!(key_request(&[elsewhere], api).is_err());
    let u2f = challenge(
        SecondFactorType::U2f,
        &[(b"k", "https://test.example/u2f-appid.json")],
    );
    let r = key_request(&[u2f], api).unwrap();
    assert_eq!(r.options.rp_id, "mail.test.example");
    assert_eq!(
        r.options.extensions.unwrap().appid.as_deref(),
        Some("https://test.example/u2f-appid.json")
    );
}
