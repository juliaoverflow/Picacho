//! DPoP (RFC 9449): tokens bound to a key that never leaves the device, so
//! a token copied off the wire or out of a server's logs is useless alone.
//!
//! Each sign-in that uses it gets its own P-256 key, kept with its tokens in
//! the keychain (`Secret::dpop_key`, `DavTokens::dpop_key`). Every token
//! request and every request a bound token goes with carries a proof
//! signed with it (§4): the method, the address without query or fragment,
//! the time, and for resources the token's hash (`ath`, §4.3). A server
//! that wants a nonce of its own in proofs says so with `use_dpop_nonce`
//! and a `DPoP-Nonce` header (§8, §9); the request is made once more with
//! it, and the latest nonce each server gave is kept for the next proofs.
//!
//! Only accounts whose tokens go over HTTP use it (JMAP, CalDAV and
//! CardDAV): IMAP's and SMTP's SASL have nowhere to put a proof.
use super::jose::{self, SigningKey};
use anyhow::Result;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use std::sync::Mutex;

/// The only algorithm proofs are signed with; servers list theirs
/// (`dpop_signing_alg_values_supported`, §5.1).
pub const ALG: &str = "ES256";
/// The most servers whose nonce is kept.
const MAX_NONCES: usize = 64;
/// The longest nonce taken (§8.1 allows any non-empty NQCHAR string).
const MAX_NONCE_LEN: usize = 512;
/// The longest kept key text: a P-256 key's PKCS #8 is ~140 bytes.
const MAX_KEY_TEXT: usize = 1024;

pub struct DpopKey(SigningKey);

impl std::fmt::Debug for DpopKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("DpopKey { .. }")
    }
}

impl DpopKey {
    pub fn generate() -> Result<Self> {
        Ok(Self(SigningKey::generate()?))
    }
    /// A key as kept (`to_text`); `None` for an empty or damaged one.
    pub fn from_text(text: &str) -> Option<Self> {
        if text.is_empty() || text.len() > MAX_KEY_TEXT {
            return None;
        }
        let der = zeroize::Zeroizing::new(URL_SAFE_NO_PAD.decode(text).ok()?);
        SigningKey::from_der(&der).ok().map(Self)
    }
    pub fn to_text(&self) -> Result<String> {
        Ok(URL_SAFE_NO_PAD.encode(&*self.0.to_der()?))
    }
    /// What `dpop_jkt` names to bind an authorization code to this key
    /// (§10): the JWK thumbprint (RFC 7638).
    pub fn thumbprint(&self) -> Result<String> {
        self.0.thumbprint()
    }
    /// A proof for `method` at `url`, for `token` where one goes with it,
    /// with the nonce the server last gave.
    pub fn proof(&self, method: &str, url: &url::Url, token: Option<&str>) -> Result<String> {
        let mut claims = serde_json::json!({
            "jti": jose::token_id(),
            "htm": method,
            "htu": htu(url),
            "iat": chrono::Utc::now().timestamp(),
        });
        if let Some(token) = token {
            claims["ath"] = URL_SAFE_NO_PAD
                .encode(openssl::sha::sha256(token.as_bytes()))
                .into();
        }
        if let Some(nonce) = nonce_for(url) {
            claims["nonce"] = nonce.into();
        }
        self.0.sign(
            serde_json::json!({ "typ": "dpop+jwt", "jwk": self.0.jwk()? }),
            &claims,
        )
    }
}

/// §4.2: the target URI without query and fragment.
fn htu(url: &url::Url) -> String {
    let mut url = url.clone();
    url.set_query(None);
    url.set_fragment(None);
    url.to_string()
}

/// Whether a server's listed algorithms include the one proofs use.
pub fn offered(algs: &[String]) -> bool {
    algs.iter().any(|a| a == ALG)
}

static NONCES: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());

fn nonce_for(url: &url::Url) -> Option<String> {
    let origin = url.origin().ascii_serialization();
    NONCES
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .find(|(o, _)| *o == origin)
        .map(|(_, n)| n.clone())
}

/// Keeps the nonce a server's answer gives (§8.2: any answer may).
pub fn note(url: &url::Url, headers: &reqwest::header::HeaderMap) {
    let Some(nonce) = headers.get("DPoP-Nonce").and_then(|v| v.to_str().ok()) else {
        return;
    };
    // NQCHAR (§8.1): visible ASCII but `"` and `\`.
    if nonce.is_empty()
        || nonce.len() > MAX_NONCE_LEN
        || !nonce
            .bytes()
            .all(|b| (0x21..=0x7e).contains(&b) && b != b'"' && b != b'\\')
    {
        return;
    }
    let origin = url.origin().ascii_serialization();
    let mut nonces = NONCES.lock().unwrap_or_else(|e| e.into_inner());
    nonces.retain(|(o, _)| *o != origin);
    if nonces.len() >= MAX_NONCES {
        nonces.remove(0);
    }
    nonces.push((origin, nonce.to_owned()));
}

/// Whether a resource's 401 asks for a proof with its nonce (§9).
pub fn wants_nonce(response: &reqwest::blocking::Response) -> bool {
    response.status() == reqwest::StatusCode::UNAUTHORIZED
        && response
            .headers()
            .get_all(reqwest::header::WWW_AUTHENTICATE)
            .iter()
            .filter_map(|v| v.to_str().ok())
            .any(|v| {
                v.get(..4).is_some_and(|s| s.eq_ignore_ascii_case("dpop"))
                    && v.contains("use_dpop_nonce")
            })
}

/// `request` with `token` as a DPoP-bound access token (§7.1) and its proof.
pub fn authorize(
    request: reqwest::blocking::RequestBuilder,
    key: &DpopKey,
    token: &str,
) -> reqwest::blocking::RequestBuilder {
    let (client, built) = request.build_split();
    let built = built.map(|mut r| {
        // A proof that can't be made goes without: the server refuses it.
        if let Ok(proof) = key.proof(r.method().as_str(), r.url(), Some(token))
            && let Ok(value) = reqwest::header::HeaderValue::from_str(&proof)
        {
            r.headers_mut().insert("DPoP", value);
        }
        if let Ok(value) = reqwest::header::HeaderValue::from_str(&format!("DPoP {token}")) {
            r.headers_mut()
                .insert(reqwest::header::AUTHORIZATION, value);
        }
        r
    });
    match built {
        Ok(r) => reqwest::blocking::RequestBuilder::from_parts(client, r),
        // The error shows when it's sent.
        Err(_) => client.get("invalid:"),
    }
}

/// Sends `request` with `token` (`authorize`), once more with the nonce a
/// server asks for; notes the nonce each answer gives.
pub fn send(
    request: reqwest::blocking::RequestBuilder,
    key: &DpopKey,
    token: &str,
) -> reqwest::Result<reqwest::blocking::Response> {
    let again = request.try_clone();
    let response = authorize(request, key, token).send()?;
    note(response.url(), response.headers());
    match again {
        Some(again) if wants_nonce(&response) => {
            let response = authorize(again, key, token).send()?;
            note(response.url(), response.headers());
            Ok(response)
        }
        _ => Ok(response),
    }
}

/// The most tokens whose key is remembered (`remember`).
const MAX_BOUND: usize = 64;
/// Bound tokens' keys, by the token's hash: a token handed on as text (a
/// DAV server's, through the calendar's and contacts' layers) finds its
/// key where it's sent (`key_for`).
static BOUND: Mutex<Vec<([u8; 32], String)>> = Mutex::new(Vec::new());

pub fn remember(token: &str, key: &str) {
    if key.is_empty() {
        return;
    }
    let hash = openssl::sha::sha256(token.as_bytes());
    let mut bound = BOUND.lock().unwrap_or_else(|e| e.into_inner());
    if bound.iter().any(|(h, _)| *h == hash) {
        return;
    }
    if bound.len() >= MAX_BOUND {
        bound.remove(0);
    }
    bound.push((hash, key.to_owned()));
}

/// The key `token` is bound to, if it was `remember`ed.
pub fn key_for(token: &str) -> Option<DpopKey> {
    let hash = openssl::sha::sha256(token.as_bytes());
    let bound = BOUND.lock().unwrap_or_else(|e| e.into_inner());
    let (_, key) = bound.iter().find(|(h, _)| *h == hash)?;
    DpopKey::from_text(key)
}

#[cfg(test)]
pub(crate) fn forget_nonces() {
    NONCES.lock().unwrap().clear();
}
