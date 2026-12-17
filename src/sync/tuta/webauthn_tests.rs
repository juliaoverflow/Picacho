use super::*;

/// The first request made of a key.
fn first(challenges: &[Challenge], api: &str) -> Result<KeyRequest> {
    key_requests(challenges, api).map(|mut r| r.remove(0))
}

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
    let r = first(&[c], TUTA).unwrap();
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
    let r = first(std::slice::from_ref(&u2f), TUTA).unwrap();
    assert_eq!(r.options.rp_id, "tuta.com");
    assert_eq!(
        r.options.extensions.unwrap().appid.as_deref(),
        Some("https://tutanota.com/u2f-appid.json")
    );
    let legacy = challenge(SecondFactorType::WebAuthn, &[(b"legacy", "tutanota.com")]);
    let r = first(std::slice::from_ref(&legacy), TUTA).unwrap();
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
    let requests = key_requests(&[both, u2f], TUTA).unwrap();
    // tuta.com's WebAuthn keys, then its U2F key, then tutanota.com's.
    let sites: Vec<(&str, bool)> = requests
        .iter()
        .map(|r| (r.options.rp_id.as_str(), r.options.extensions.is_some()))
        .collect();
    assert_eq!(
        sites,
        [
            ("tuta.com", false),
            ("tuta.com", true),
            ("tutanota.com", false)
        ]
    );
    let ids: Vec<&[u8]> = requests[0]
        .options
        .allow_credentials
        .iter()
        .map(|c| c.id.as_ref())
        .collect();
    assert_eq!(ids, [b"new".as_slice(), b"other-new".as_slice()]);
    assert_eq!(requests[2].origin, "https://mail.tutanota.com");
    let legacy_ids: Vec<&[u8]> = requests[2]
        .options
        .allow_credentials
        .iter()
        .map(|c| c.id.as_ref())
        .collect();
    assert_eq!(legacy_ids, [b"legacy".as_slice()]);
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
        assert!(first(&[c], TUTA).is_err(), "{app_id}");
    }
    let mut short = challenge(SecondFactorType::WebAuthn, &[(b"k", "tuta.com")]);
    short.u2f_challenge = Some(vec![1; 4]);
    assert!(first(&[short], TUTA).is_err());
    let mut none = challenge(SecondFactorType::WebAuthn, &[(b"k", "tuta.com")]);
    none.u2f_challenge = None;
    assert!(first(&[none], TUTA).is_err());
    let totp = challenge(SecondFactorType::Totp, &[(b"k", "tuta.com")]);
    assert!(first(&[totp], TUTA).is_err());
    let long = vec![0u8; MAX_BYTES + 1];
    let c = challenge(SecondFactorType::WebAuthn, &[(&long, "tuta.com")]);
    assert!(first(&[c], TUTA).is_err());
    assert!(!has_usable_key(&[], TUTA));
}

/// A test deployment signs for its own host, or a domain above it, at its
/// own address, and never over plain HTTP.
#[test]
fn test_deployments_sign_for_themselves() {
    let api = "https://mail.test.example";
    let c = challenge(SecondFactorType::WebAuthn, &[(b"k", "test.example")]);
    let r = first(std::slice::from_ref(&c), api).unwrap();
    assert_eq!(
        (r.options.rp_id.as_str(), r.origin.as_str()),
        ("test.example", api)
    );
    assert!(first(std::slice::from_ref(&c), "http://mail.test.example").is_err());
    let elsewhere = challenge(SecondFactorType::WebAuthn, &[(b"k", "tuta.com")]);
    assert!(first(&[elsewhere], api).is_err());
    let u2f = challenge(
        SecondFactorType::U2f,
        &[(b"k", "https://test.example/u2f-appid.json")],
    );
    let r = first(&[u2f], api).unwrap();
    assert_eq!(r.options.rp_id, "mail.test.example");
    assert_eq!(
        r.options.extensions.unwrap().appid.as_deref(),
        Some("https://test.example/u2f-appid.json")
    );
}

/// A new key is asked for as Tuta's web app asks: for tuta.com, with
/// `webauthn.create` client data at app.tuta.com, ES256 alone, no PIN, not
/// stored on the key, no attestation, and not one already added.
#[test]
fn new_keys_are_made_for_tuta_com() {
    let r = creation_request(
        TUTA,
        "user-1",
        "ana@tuta.com",
        &[b"old".to_vec(), Vec::new()],
    )
    .unwrap();
    assert_eq!(
        (r.rp_id.as_str(), r.origin.as_str()),
        ("tuta.com", "https://app.tuta.com")
    );
    assert_eq!(r.options.rp.id, "tuta.com");
    assert_eq!(r.options.user.id, b"user-1");
    assert_eq!(r.options.user.name, "ana@tuta.com");
    assert_eq!(r.options.challenge.len(), 32);
    assert_eq!(r.options.pub_key_cred_params.len(), 1);
    assert_eq!(r.options.pub_key_cred_params[0].alg, -7);
    let excluded = r.options.exclude_credentials.as_ref().unwrap();
    assert_eq!(excluded.len(), 1, "an empty id isn't one");
    assert_eq!(excluded[0].id, b"old");
    let selection = r.options.authenticator_selection.as_ref().unwrap();
    assert_eq!(
        selection.resident_key,
        Some(ResidentKeyRequirement::Discouraged)
    );
    assert_eq!(
        selection.user_verification,
        UserVerificationPolicy::Discouraged_DO_NOT_USE
    );
    assert!(matches!(
        r.options.attestation,
        Some(AttestationConveyancePreference::None)
    ));
    let json = client_data_of("webauthn.create", &r.options.challenge, &r.origin);
    let data: serde_json::Value = serde_json::from_slice(&json).unwrap();
    assert_eq!(data["type"], "webauthn.create");
    assert_eq!(data["origin"], "https://app.tuta.com");
    assert_eq!(r.client_data_hash, sha2::Sha256::digest(&json).to_vec());
    // Each request its own challenge.
    let again = creation_request(TUTA, "user-1", "ana@tuta.com", &[]).unwrap();
    assert_ne!(again.options.challenge, r.options.challenge);
    assert!(again.options.exclude_credentials.is_none());
}

#[test]
fn test_deployments_register_for_their_own_host() {
    assert_eq!(
        registration_site("https://tuta.test.example"),
        Some((
            "tuta.test.example".into(),
            "https://tuta.test.example".into()
        ))
    );
    assert_eq!(registration_site("http://tuta.test.example"), None);
    assert_eq!(registration_site("not a url"), None);
}

/// Authenticator data for `rp`: flags, then the credential `id` and `key`
/// (COSE), then `after`.
fn auth_data(rp: &str, flags: u8, id: &[u8], key: &serde_cbor_2::Value, after: &[u8]) -> Vec<u8> {
    let mut data = sha2::Sha256::digest(rp.as_bytes()).to_vec();
    data.push(flags);
    data.extend([0, 0, 0, 5]);
    data.extend([0; 16]);
    data.extend((id.len() as u16).to_be_bytes());
    data.extend(id);
    data.extend(serde_cbor_2::to_vec(key).unwrap());
    data.extend(after);
    data
}
fn cose(kty: i128, alg: i128, crv: i128, x: usize) -> serde_cbor_2::Value {
    use serde_cbor_2::Value;
    Value::Map(
        [
            (Value::Integer(1), Value::Integer(kty)),
            (Value::Integer(3), Value::Integer(alg)),
            (Value::Integer(-1), Value::Integer(crv)),
            (Value::Integer(-2), Value::Bytes(vec![1; x])),
            (Value::Integer(-3), Value::Bytes(vec![2; 32])),
        ]
        .into_iter()
        .collect(),
    )
}
fn attestation(data: Vec<u8>) -> Vec<u8> {
    use serde_cbor_2::Value;
    serde_cbor_2::to_vec(&Value::Map(
        [
            (Value::Text("fmt".into()), Value::Text("none".into())),
            (
                Value::Text("attStmt".into()),
                Value::Map(Default::default()),
            ),
            (Value::Text("authData".into()), Value::Bytes(data)),
        ]
        .into_iter()
        .collect(),
    ))
    .unwrap()
}

/// A key made reads as its credential id and `0x04 ‖ x ‖ y`; one for
/// another site, of another kind, without the user's touch, or with
/// another id than it said is refused.
#[test]
fn registrations_read_as_tuta_keeps_keys() {
    let good = cose(2, -7, 1, 32);
    let obj = attestation(auth_data("tuta.com", 0x41, b"cred", &good, &[]));
    let key = read_registration(&obj, b"cred", "tuta.com").unwrap();
    assert_eq!(key.handle, b"cred");
    assert_eq!(key.public_key.len(), 65);
    assert_eq!(key.public_key[0], 0x04);
    assert_eq!(&key.public_key[1..33], &[1; 32]);
    assert_eq!(&key.public_key[33..], &[2; 32]);
    // Extensions after the key (flag 0x80) are left alone.
    let ext = serde_cbor_2::to_vec(&serde_cbor_2::Value::Map(Default::default())).unwrap();
    let with_ext = attestation(auth_data("tuta.com", 0xc1, b"cred", &good, &ext));
    assert_eq!(
        read_registration(&with_ext, b"cred", "tuta.com").unwrap(),
        key
    );
    // The id the key gave alone, where none came apart.
    assert_eq!(read_registration(&obj, b"", "tuta.com").unwrap(), key);

    assert!(read_registration(&obj, b"cred", "evil.example").is_err());
    assert!(read_registration(&obj, b"other", "tuta.com").is_err());
    for refused in [
        attestation(auth_data("tuta.com", 0x40, b"cred", &good, &[])),
        attestation(auth_data("tuta.com", 0x01, b"cred", &good, &[])),
        attestation(auth_data(
            "tuta.com",
            0x41,
            b"cred",
            &cose(1, -8, 6, 32),
            &[],
        )),
        attestation(auth_data(
            "tuta.com",
            0x41,
            b"cred",
            &cose(2, -7, 2, 32),
            &[],
        )),
        attestation(auth_data(
            "tuta.com",
            0x41,
            b"cred",
            &cose(2, -7, 1, 31),
            &[],
        )),
        attestation(auth_data("tuta.com", 0x41, b"", &good, &[])),
        attestation(vec![0; 40]),
        b"not cbor".to_vec(),
        Vec::new(),
    ] {
        assert!(read_registration(&refused, b"", "tuta.com").is_err());
    }
}

/// A key just added is checked by signing for it alone.
#[test]
fn a_new_key_is_signed_with_alone() {
    let c = challenge(
        SecondFactorType::WebAuthn,
        &[(b"old", "tuta.com"), (b"new", "tuta.com")],
    );
    let r = key_request_for(std::slice::from_ref(&c), TUTA, b"new").unwrap();
    let ids: Vec<&[u8]> = r
        .options
        .allow_credentials
        .iter()
        .map(|k| k.id.as_ref())
        .collect();
    assert_eq!(ids, [b"new".as_slice()]);
    assert!(key_request_for(&[c], TUTA, b"missing").is_err());
}
