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
//! Keys registered before WebAuthn (U2F) are named by their AppID URL
//! rather than a relying party; CTAP2 hashes that string the same way, so
//! it goes as the relying party's id. Only Tuta's own sites are ever signed
//! for, whatever the server names: a server or a man in the middle can't
//! get a signature for another site out of this.
use anyhow::{Result, anyhow, ensure};
use safe_email_bridge::auth::{Challenge, SecondFactorType};
use sha2::Digest;
use webauthn_rs_proto::{
    AllowCredentials, PublicKeyCredentialRequestOptions, UserVerificationPolicy,
    extensions::RequestAuthenticationExtensions,
};

/// The most keys taken from one challenge.
const MAX_KEYS: usize = 32;
/// The longest key handle or challenge taken.
const MAX_BYTES: usize = 1024;
/// The shortest challenge taken (Tuta's are 32 bytes).
const MIN_CHALLENGE: usize = 16;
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

/// The client data Tuta's web app hands a key (WebAuthn §5.8.1).
pub fn client_data(challenge: &[u8], origin: &str) -> Vec<u8> {
    use base64::Engine;
    let challenge = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(challenge);
    serde_json::json!({
        "type": "webauthn.get",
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

/// The request for the keys of Tuta's second-factor `challenges`, against
/// the API at `api_origin`: those of the first site (as Tuta's web app
/// orders them) that has any.
pub fn key_request(challenges: &[Challenge], api_origin: &str) -> Result<KeyRequest> {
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
    // The first site Tuta's web app would open, and its WebAuthn keys
    // before its U2F ones (a request names one relying party).
    let rank = |rp: &str, appid: &Option<String>| {
        let site = SITES
            .iter()
            .position(|s| s.rp_id == rp)
            .unwrap_or(SITES.len());
        (site, appid.is_some())
    };
    let first = found
        .iter()
        .min_by_key(|f| rank(&f.rp, &f.appid))
        .cloned()
        .ok_or_else(|| anyhow!(t!("sync-tuta-no-security-key-picacho-can-use")))?;
    let allow_credentials: Vec<AllowCredentials> = found
        .iter()
        .filter(|f| f.alike(&first))
        .map(|f| AllowCredentials {
            type_: "public-key".into(),
            id: f.handle.clone(),
            transports: None,
        })
        .collect();
    let Found {
        rp,
        origin,
        appid,
        challenge,
        ..
    } = first;
    ensure!(
        !allow_credentials.is_empty(),
        t!("sync-tuta-no-security-key-picacho-can-use")
    );
    let client_data_json = client_data(&challenge, &origin);
    let client_data_hash = sha2::Sha256::digest(&client_data_json).to_vec();
    Ok(KeyRequest {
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
    })
}

/// Whether `challenges` name a key Picacho can sign with.
pub fn has_usable_key(challenges: &[Challenge], api_origin: &str) -> bool {
    key_request(challenges, api_origin).is_ok()
}

#[cfg(test)]
#[path = "webauthn_tests.rs"]
mod tests;
