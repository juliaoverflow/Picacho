//! Security keys as Tuta's second factor (§8.4), signed here rather than
//! by a browser at Tuta's web address.
//!
//! A browser only signs for the site it shows, so Tuta's apps open
//! `app.tuta.com` for a key (its relying party is `tuta.com`). A key itself
//! never sees the page: CTAP2 hands it the relying party's id and a hash of
//! the client data, so Picacho writes the client data Tuta's web app would
//! (`webauthn.get`, the challenge, `https://app.tuta.com`) and asks the key
//! (USB, NFC, a phone by QR code, Windows Hello) directly.
//!
//! A key is added the same way: Picacho asks it to make a credential for
//! `tuta.com` with the client data Tuta's web app would write
//! (`webauthn.create` at `https://app.tuta.com`), reads the credential's id
//! and P-256 public key from what the key returns (`read_registration`),
//! and Tuta keeps those as a WebAuthn second factor.
//!
//! Keys registered before WebAuthn (U2F) are named by their AppID URL
//! rather than a relying party; CTAP2 hashes that string the same way, so
//! it goes as the relying party's id. Only Tuta's own sites are ever signed
//! for, whatever the server names: a server or a man in the middle can't
//! get a signature for another site out of this. Keys registered at
//! different sites (tuta.com, tutanota.com) or of both kinds are asked for
//! in turn, as a request names one relying party.
use anyhow::{Result, anyhow, ensure};
use safe_email_bridge::auth::{Challenge, SecondFactorType};
use sha2::Digest;
use webauthn_rs_proto::{
    AllowCredentials, AttestationConveyancePreference, AuthenticatorSelectionCriteria,
    PubKeyCredParams, PublicKeyCredentialCreationOptions, PublicKeyCredentialDescriptor,
    PublicKeyCredentialRequestOptions, RelyingParty, ResidentKeyRequirement, User,
    UserVerificationPolicy, extensions::RequestAuthenticationExtensions,
};

/// The most keys taken from one challenge.
const MAX_KEYS: usize = 32;
/// The longest key handle or challenge taken.
const MAX_BYTES: usize = 1024;
/// The shortest challenge taken (Tuta's are 32 bytes).
const MIN_CHALLENGE: usize = 16;
/// The most requests made of one key (sites and kinds of key).
const MAX_REQUESTS: usize = 4;
/// How long a key is given, as Tuta's web app gives it.
const TIMEOUT_MS: u32 = 60_000;

/// A site Tuta's keys are registered for: its relying party, the page its
/// web app signs at, and the AppID its U2F keys were made under.
struct Site {
    rp_id: &'static str,
    origin: &'static str,
    appid: &'static str,
}

/// Tuta's sites, in the order its web app prefers them.
const SITES: [Site; 2] = [
    Site {
        rp_id: "tuta.com",
        origin: "https://app.tuta.com",
        appid: "https://tutanota.com/u2f-appid.json",
    },
    Site {
        rp_id: "tutanota.com",
        origin: "https://mail.tutanota.com",
        appid: "https://mail.tutanota.com/u2f-appid.json",
    },
];

/// What a key is asked to sign: the WebAuthn request (a U2F key's AppID in
/// its `appid` extension, the relying party being the site's), the page
/// the client data names, and that client data with its hash.
pub struct KeyRequest {
    pub options: PublicKeyCredentialRequestOptions,
    pub origin: String,
    pub client_data_json: Vec<u8>,
    pub client_data_hash: Vec<u8>,
}

/// Where a key named by `app_id` signs, for the API at `api_origin`: one of
/// Tuta's sites (its relying party, and the AppID where `app_id` is one),
/// or for a test deployment its own host or a domain above it.
fn site_of(app_id: &str, api_origin: &str) -> Option<(String, String, Option<String>)> {
    let app_id = app_id.trim();
    let tuta = api_origin == "https://app.tuta.com";
    if tuta {
        return SITES.iter().find_map(|s| {
            if app_id.eq_ignore_ascii_case(s.rp_id) {
                Some((s.rp_id.to_owned(), s.origin.to_owned(), None))
            } else if app_id == s.appid {
                Some((
                    s.rp_id.to_owned(),
                    s.origin.to_owned(),
                    Some(s.appid.to_owned()),
                ))
            } else {
                None
            }
        });
    }
    let host = url::Url::parse(api_origin)
        .ok()
        .filter(|u| u.scheme() == "https")
        .and_then(|u| u.host_str().map(str::to_ascii_lowercase))?;
    let under = |rp: &str| host == rp || host.ends_with(&format!(".{rp}"));
    if let Ok(url) = url::Url::parse(app_id) {
        let rp = url.host_str()?.to_ascii_lowercase();
        return (url.scheme() == "https" && crate::sync::mta_sts::is_domain(&rp) && under(&rp))
            .then(|| (host.clone(), api_origin.to_owned(), Some(app_id.to_owned())));
    }
    let rp = app_id.to_ascii_lowercase();
    (crate::sync::mta_sts::is_domain(&rp) && under(&rp)).then(|| (rp, api_origin.to_owned(), None))
}

/// The client data Tuta's web app hands a key to sign (WebAuthn §5.8.1).
pub fn client_data(challenge: &[u8], origin: &str) -> Vec<u8> {
    client_data_of("webauthn.get", challenge, origin)
}

fn client_data_of(kind: &str, challenge: &[u8], origin: &str) -> Vec<u8> {
    use base64::Engine;
    let challenge = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(challenge);
    serde_json::json!({
        "type": kind,
        "challenge": challenge,
        "origin": origin,
        "crossOrigin": false,
    })
    .to_string()
    .into_bytes()
}

/// A key a challenge names, where it signs, and that challenge.
#[derive(Clone)]
struct Found {
    rp: String,
    origin: String,
    appid: Option<String>,
    handle: Vec<u8>,
    challenge: Vec<u8>,
}
impl Found {
    /// Whether `other` is signed for alike: one request can ask for both.
    fn alike(&self, other: &Found) -> bool {
        self.rp == other.rp
            && self.origin == other.origin
            && self.appid == other.appid
            && self.challenge == other.challenge
    }
}

/// The requests for the keys of Tuta's second-factor `challenges`, against
/// the API at `api_origin`: one for each site and kind of key (WebAuthn,
/// U2F) that has any, in the order Tuta's web app tries them. A key is
/// asked with each in turn until one finds it (`fido::NotRegistered`).
pub fn key_requests(challenges: &[Challenge], api_origin: &str) -> Result<Vec<KeyRequest>> {
    let keyed = challenges.iter().filter(|c| {
        c.kind == SecondFactorType::WebAuthn as u64 || c.kind == SecondFactorType::U2f as u64
    });
    let mut found: Vec<Found> = Vec::new();
    for c in keyed {
        let Some(challenge) = c
            .u2f_challenge
            .as_ref()
            .filter(|ch| (MIN_CHALLENGE..=MAX_BYTES).contains(&ch.len()))
        else {
            continue;
        };
        for (handle, app_id) in c.keys.iter().take(MAX_KEYS) {
            if handle.is_empty() || handle.len() > MAX_BYTES {
                continue;
            }
            if let Some((rp, origin, appid)) = site_of(app_id, api_origin) {
                found.push(Found {
                    rp,
                    origin,
                    appid,
                    handle: handle.clone(),
                    challenge: challenge.clone(),
                });
            }
        }
    }
    // Each site's keys, the site Tuta's web app would open first, and
    // WebAuthn keys before U2F ones: a request names one relying party,
    // so keys of another are asked for in a request of their own.
    let rank = |f: &Found| {
        let site = SITES
            .iter()
            .position(|s| s.rp_id == f.rp)
            .unwrap_or(SITES.len());
        (site, f.appid.is_some())
    };
    found.sort_by_key(rank);
    let mut requests: Vec<KeyRequest> = Vec::new();
    let mut groups: Vec<Vec<Found>> = Vec::new();
    for f in found {
        match groups.iter_mut().find(|g| g[0].alike(&f)) {
            Some(g) if !g.iter().any(|k| k.handle == f.handle) => g.push(f),
            Some(_) => {}
            None => groups.push(vec![f]),
        }
    }
    for group in groups.into_iter().take(MAX_REQUESTS) {
        let allow_credentials: Vec<AllowCredentials> = group
            .iter()
            .map(|f| AllowCredentials {
                type_: "public-key".into(),
                id: f.handle.clone(),
                transports: None,
            })
            .collect();
        let Some(Found {
            rp,
            origin,
            appid,
            challenge,
            ..
        }) = group.into_iter().next()
        else {
            continue;
        };
        let client_data_json = client_data(&challenge, &origin);
        let client_data_hash = sha2::Sha256::digest(&client_data_json).to_vec();
        requests.push(KeyRequest {
            options: PublicKeyCredentialRequestOptions {
                challenge,
                timeout: Some(TIMEOUT_MS),
                rp_id: rp,
                allow_credentials,
                // As Tuta's web app asks: presence, no PIN.
                user_verification: UserVerificationPolicy::Discouraged_DO_NOT_USE,
                hints: None,
                extensions: appid.map(|appid| RequestAuthenticationExtensions {
                    appid: Some(appid),
                    uvm: None,
                    hmac_get_secret: None,
                }),
            },
            origin,
            client_data_json,
            client_data_hash,
        });
    }
    ensure!(
        !requests.is_empty(),
        t!("sync-tuta-no-security-key-picacho-can-use")
    );
    Ok(requests)
}

/// Whether `challenges` name a key Picacho can sign with.
pub fn has_usable_key(challenges: &[Challenge], api_origin: &str) -> bool {
    key_requests(challenges, api_origin).is_ok()
}

/// COSE's ES256 (ECDSA with P-256 and SHA-256), the one algorithm Tuta
/// keeps keys of (an uncompressed P-256 point).
const ES256: i64 = -7;
/// Most existing keys named so a key isn't registered twice.
const MAX_EXCLUDED: usize = 64;

/// What a key is asked to make: the request, the page its client data
/// names, and that client data's hash; `rp_id` is what Tuta keeps it for.
pub struct KeyCreation {
    pub options: PublicKeyCredentialCreationOptions,
    pub rp_id: String,
    pub origin: String,
    pub client_data_hash: Vec<u8>,
}

/// Where a new key is registered for the API at `api_origin`: Tuta's
/// first site, or for a test deployment its own host.
pub fn registration_site(api_origin: &str) -> Option<(String, String)> {
    if api_origin == "https://app.tuta.com" {
        let s = &SITES[0];
        return Some((s.rp_id.to_owned(), s.origin.to_owned()));
    }
    let host = url::Url::parse(api_origin)
        .ok()
        .filter(|u| u.scheme() == "https")
        .and_then(|u| u.host_str().map(str::to_ascii_lowercase))
        .filter(|h| crate::sync::mta_sts::is_domain(h))?;
    Some((host, api_origin.to_owned()))
}

/// The request for a new key for the user `user_id` (signing in as
/// `address`), leaving out the keys `existing` (their credential ids), as
/// Tuta's web app asks: ES256, presence without a PIN, not stored on the
/// key, no attestation.
pub fn creation_request(
    api_origin: &str,
    user_id: &str,
    address: &str,
    existing: &[Vec<u8>],
) -> Result<KeyCreation> {
    let (rp_id, origin) = registration_site(api_origin)
        .ok_or_else(|| anyhow!(t!("sync-tuta-no-security-key-picacho-can-use")))?;
    let challenge = safe_email_bridge::crypto::random_bytes(32);
    let client_data_json = client_data_of("webauthn.create", &challenge, &origin);
    let client_data_hash = sha2::Sha256::digest(&client_data_json).to_vec();
    let exclude: Vec<PublicKeyCredentialDescriptor> = existing
        .iter()
        .filter(|h| !h.is_empty() && h.len() <= MAX_BYTES)
        .take(MAX_EXCLUDED)
        .map(|h| PublicKeyCredentialDescriptor {
            type_: "public-key".into(),
            id: h.clone(),
            transports: None,
        })
        .collect();
    Ok(KeyCreation {
        options: PublicKeyCredentialCreationOptions {
            rp: RelyingParty {
                name: "Tuta".into(),
                id: rp_id.clone(),
            },
            user: User {
                id: user_id.as_bytes().to_vec(),
                name: address.to_owned(),
                display_name: address.to_owned(),
            },
            challenge,
            pub_key_cred_params: vec![PubKeyCredParams {
                alg: ES256,
                type_: "public-key".into(),
            }],
            timeout: Some(TIMEOUT_MS),
            exclude_credentials: (!exclude.is_empty()).then_some(exclude),
            authenticator_selection: Some(AuthenticatorSelectionCriteria {
                authenticator_attachment: None,
                resident_key: Some(ResidentKeyRequirement::Discouraged),
                require_resident_key: false,
                user_verification: UserVerificationPolicy::Discouraged_DO_NOT_USE,
            }),
            hints: None,
            attestation: Some(AttestationConveyancePreference::None),
            attestation_formats: None,
            extensions: None,
        },
        rp_id,
        origin,
        client_data_hash,
    })
}

/// A key just made: its credential id, and its public key as Tuta keeps
/// it, `0x04 ‖ x ‖ y`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewKey {
    pub handle: Vec<u8>,
    pub public_key: Vec<u8>,
}

/// Reads the credential a key made from its attestation object (WebAuthn
/// §6.5): its authenticator data for `rp_id`, the user present, with the
/// credential `credential_id` and an ES256 P-256 key. Its attestation
/// statement isn't checked: Tuta asks for none.
pub fn read_registration(
    attestation_object: &[u8],
    credential_id: &[u8],
    rp_id: &str,
) -> Result<NewKey> {
    use serde::Deserialize;
    use serde_cbor_2::Value;
    let bad = || anyhow!(t!("sync-fido-the-key-made-an-odd-credential"));
    let object: Value = serde_cbor_2::from_slice(attestation_object).map_err(|_| bad())?;
    let Value::Map(object) = object else {
        return Err(bad());
    };
    let Some(Value::Bytes(data)) = object.get(&Value::Text("authData".into())) else {
        return Err(bad());
    };
    // rpIdHash (32), flags (1), signCount (4), then the attested credential
    // data: AAGUID (16), the id's length (2), the id, its COSE key.
    ensure!(data.len() > 55, bad());
    ensure!(
        data[..32] == sha2::Sha256::digest(rp_id.as_bytes())[..],
        t!("sync-fido-the-key-made-a-credential-for-another-site")
    );
    let flags = data[32];
    const PRESENT: u8 = 0x01;
    const ATTESTED: u8 = 0x40;
    ensure!(flags & PRESENT != 0 && flags & ATTESTED != 0, bad());
    let id_len = usize::from(u16::from_be_bytes([data[53], data[54]]));
    let rest = &data[55..];
    ensure!(
        id_len > 0 && id_len <= MAX_BYTES && rest.len() > id_len,
        bad()
    );
    let (handle, key) = rest.split_at(id_len);
    ensure!(credential_id.is_empty() || credential_id == handle, bad());
    // Extensions may follow the key: only the key is read.
    let mut de = serde_cbor_2::Deserializer::from_slice(key);
    let Value::Map(cose) = Value::deserialize(&mut de).map_err(|_| bad())? else {
        return Err(bad());
    };
    let int = |k: i128| cose.get(&Value::Integer(k));
    let coordinate = |k: i128| match int(k) {
        Some(Value::Bytes(b)) if b.len() == 32 => Some(b.clone()),
        _ => None,
    };
    // RFC 9053 §7.1: kty 2 (EC2), alg -7, crv 1 (P-256).
    ensure!(
        int(1) == Some(&Value::Integer(2))
            && int(3) == Some(&Value::Integer(i128::from(ES256)))
            && int(-1) == Some(&Value::Integer(1)),
        t!("sync-fido-the-key-cant-make-the-kind-of")
    );
    let (Some(x), Some(y)) = (coordinate(-2), coordinate(-3)) else {
        return Err(bad());
    };
    let mut public_key = Vec::with_capacity(65);
    public_key.push(0x04);
    public_key.extend_from_slice(&x);
    public_key.extend_from_slice(&y);
    Ok(NewKey {
        handle: handle.to_vec(),
        public_key,
    })
}

/// The request to sign Tuta's challenges with the one key `handle`, as
/// `key_requests` makes the one naming it, for that key alone, to check a
/// key just added.
pub fn key_request_for(
    challenges: &[Challenge],
    api_origin: &str,
    handle: &[u8],
) -> Result<KeyRequest> {
    let mut request = key_requests(challenges, api_origin)?
        .into_iter()
        .find(|r| r.options.allow_credentials.iter().any(|c| c.id == handle))
        .ok_or_else(|| anyhow!(t!("sync-tuta-new-key-not-asked-for")))?;
    request.options.allow_credentials.retain(|c| c.id == handle);
    Ok(request)
}

#[cfg(test)]
#[path = "webauthn_tests.rs"]
mod tests;
